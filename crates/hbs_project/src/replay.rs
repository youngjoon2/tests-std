//! Project-owned plan replay and editor-lineage breakpoints. No IO or timers.
//! Positions are independent of the project's shared selection.
use crate::{
    derived::{CatalogGeneration, DerivedResult},
    revision::{DocumentId, RevisionStamp},
    service::DocumentSnapshot,
    workspace::Workspace,
};
use gpui::{App, Context, Entity, Task};
use hbs_doc::{Document, RowId};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

mod prepare;
mod types;
pub use types::*;

struct DocumentState {
    breakpoints: DocumentBreakpoints,
    document: Arc<Document>,
    catalog_generation: CatalogGeneration,
}

struct Active {
    session: hbs_debug::Session,
    snapshot: ReplaySnapshot,
}
impl Active {
    fn refresh(&mut self) {
        self.snapshot.state = match self.session.state() {
            hbs_debug::SessionState::Stopped => SessionState::Stopped,
            _ => SessionState::Paused,
        };
        self.snapshot.position = prepare::position(self.session.position(), &self.snapshot.data);
        self.snapshot.operations = Operation::ALL.map(|op| {
            (
                op,
                prepare::availability(
                    &self.session,
                    &self.snapshot.data,
                    self.snapshot.stale_reason.is_some(),
                    op,
                ),
            )
        });
    }
}

#[derive(Default)]
pub struct ReplayModel {
    documents: HashMap<DocumentId, DocumentState>,
    active: Option<Active>,
    starting: Option<Starting>,
    starting_breakpoints: hbs_debug::Breakpoints,
    starting_breakpoints_changed: bool,
    start_error: Option<StartError>,
    start_token: Option<Arc<()>>,
    task: Option<Task<()>>,
    #[cfg(test)]
    pause_start: Option<futures::channel::oneshot::Receiver<()>>,
}

/// Read-only eligibility, also usable when no project/replay entity exists.
pub fn start_availability(workspace: &Workspace, cx: &App) -> Result<(), StartError> {
    current_input(workspace, cx).map(|_| ())
}

fn current_input(
    workspace: &Workspace,
    cx: &App,
) -> Result<(Entity<ReplayModel>, DerivedResult), StartError> {
    let project = workspace
        .project()
        .ok_or_else(|| StartError::new(StartErrorKind::NoProject))?
        .read(cx);
    let document = workspace
        .visible()
        .filter(|document| project.documents().contains(document))
        .ok_or_else(|| StartError::new(StartErrorKind::NoDocument))?
        .read(cx);
    if crate::authoring::is_authoring(document.snapshot().disk.path()) {
        return Err(StartError::new(StartErrorKind::AuthoringDocument));
    }
    let derived = document.derived().read(cx);
    Ok((
        project.replay().clone(),
        current_plan(&document.snapshot().stamp, derived)?,
    ))
}

fn current_plan(
    stamp: &RevisionStamp,
    derived: &crate::derived::DerivedModel,
) -> Result<DerivedResult, StartError> {
    let result = derived
        .last_applied()
        .ok_or_else(|| StartError::new(StartErrorKind::NoPlan))?;
    if !derived.has_input()
        || &result.stamp != stamp
        || &result.catalog_generation != derived.catalog_generation()
    {
        return Err(StartError::new(StartErrorKind::PlanUpdating));
    }
    Ok(result.clone())
}

/// One explicit action replaces the previous replay. It never writes documents,
/// selection, or breakpoint sets. Invalid eligibility leaves the old replay intact.
pub fn start(workspace: &Entity<Workspace>, cx: &mut App) -> Result<(), StartError> {
    let (model, input) = match current_input(workspace.read(cx), cx) {
        Ok(value) => value,
        Err(error) => {
            if let Some(project) = workspace.read(cx).project() {
                let model = project.read(cx).replay().clone();
                model.update(cx, |model, cx| {
                    model.start_error = Some(error.clone());
                    cx.notify();
                });
            }
            return Err(error);
        }
    };
    let generation = workspace.read(cx).project_generation().clone();
    let workspace = workspace.downgrade();
    model.update(cx, |model, cx| {
        let retired = model.active.take();
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        let token = Arc::new(());
        model.start_token = Some(token.clone());
        model.start_error = None;
        model.starting = Some(Starting {
            stamp: input.stamp.clone(),
            catalog_generation: input.catalog_generation.clone(),
            stale_reason: None,
        });
        // Project registers the document before it can become visible.
        let breakpoints = model.documents[input.stamp.document_id()]
            .breakpoints
            .values
            .clone();
        model.starting_breakpoints = breakpoints.clone();
        model.starting_breakpoints_changed = false;
        #[cfg(test)]
        let pause = model.pause_start.take();
        let calculation = cx.background_executor().spawn(async move {
            #[cfg(test)]
            if let Some(pause) = pause {
                let _ = pause.await;
            }
            prepare::prepare(input, breakpoints)
        });
        model.task = Some(cx.spawn(async move |this, cx| {
            let prepared = calculation.await;
            let still_current = workspace.upgrade().is_some_and(|workspace| {
                workspace.read_with(cx, |workspace, _| {
                    workspace.project_generation() == &generation
                })
            });
            if let Some(entity) = this.upgrade() {
                entity.update(cx, |model, cx| {
                    if model
                        .start_token
                        .as_ref()
                        .is_some_and(|current| Arc::ptr_eq(current, &token))
                    {
                        if still_current {
                            model.finish(prepared, cx);
                        } else {
                            model.starting = None;
                            let breakpoints = std::mem::take(&mut model.starting_breakpoints);
                            model.start_token = None;
                            model.task = None;
                            cx.background_executor()
                                .spawn(async move {
                                    drop((prepared, breakpoints));
                                })
                                .detach();
                            cx.notify();
                        }
                    } else {
                        cx.background_executor()
                            .spawn(async move {
                                drop(prepared);
                            })
                            .detach();
                    }
                });
            } else {
                cx.background_executor()
                    .spawn(async move {
                        drop(prepared);
                    })
                    .detach();
            }
        }));
        cx.notify();
    });
    Ok(())
}

impl ReplayModel {
    pub fn snapshot(&self) -> Option<&ReplaySnapshot> {
        self.active.as_ref().map(|active| &active.snapshot)
    }
    pub fn debug_location(&self) -> Option<DebugLocation<'_>> {
        self.snapshot().map(ReplaySnapshot::debug_location)
    }
    pub fn starting(&self) -> Option<&Starting> {
        self.starting.as_ref()
    }
    pub fn start_error(&self) -> Option<&StartError> {
        self.start_error.as_ref()
    }
    pub fn breakpoints(&self, document: &DocumentId) -> Option<&DocumentBreakpoints> {
        self.documents.get(document).map(|doc| &doc.breakpoints)
    }

    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable> {
        if let Some(active) = &self.active {
            prepare::availability(
                &active.session,
                &active.snapshot.data,
                active.snapshot.stale_reason.is_some(),
                operation,
            )
        } else {
            Err(Unavailable::new(if self.starting.is_some() {
                UnavailableKind::Starting
            } else {
                UnavailableKind::NoSession
            }))
        }
    }

    /// Unavailable operations do not alter the position, state, last result or publication.
    pub fn execute(
        &mut self,
        operation: Operation,
        cx: &mut Context<Self>,
    ) -> Result<(), Unavailable> {
        self.availability(operation)?;
        let Some(active) = &mut self.active else {
            return Err(Unavailable::new(UnavailableKind::NoSession));
        };
        let result = active.session.execute(operation.backend());
        let outcome = match result.outcome {
            hbs_debug::OperationOutcome::Moved { .. } => Outcome::Moved,
            hbs_debug::OperationOutcome::Stopped => Outcome::Stopped,
            _ => unreachable!("available replay operation moves or stops"),
        };
        let hit_breakpoints = match result.outcome {
            hbs_debug::OperationOutcome::Moved { hit_breakpoints } => Arc::from(hit_breakpoints),
            _ => Arc::from([]),
        };
        let result = OperationResult {
            operation,
            outcome,
            position: prepare::position(result.position, &active.snapshot.data),
            hit_breakpoints,
            skipped_slots: result
                .skipped_slots
                .iter()
                .filter_map(|slot| active.snapshot.data.slot(slot.key).cloned())
                .collect(),
        };
        active.snapshot.last_operation = Some(result);
        active.refresh();
        cx.notify();
        Ok(())
    }

    /// The row must exist in this exact current published snapshot. Deleted IDs
    /// already in the set stay there across edit/undo/redo until explicitly removed.
    pub fn set_breakpoint(
        &mut self,
        stamp: &RevisionStamp,
        row: RowId,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), BreakpointError> {
        let doc = self
            .documents
            .get_mut(stamp.document_id())
            .ok_or(BreakpointError::DocumentClosed)?;
        if &doc.breakpoints.stamp != stamp {
            return Err(BreakpointError::StaleStamp);
        }
        if enabled && doc.document.row(row).is_none() {
            return Err(BreakpointError::RowAbsent);
        }
        if doc.breakpoints.rows().contains(&row) == enabled {
            return Ok(());
        }
        doc.breakpoints.values.set(row, enabled);
        if let Some(starting) = &self.starting
            && starting.stamp.document_id() == stamp.document_id()
            && starting.stamp.editor_id() == stamp.editor_id()
        {
            self.starting_breakpoints.set(row, enabled);
            self.starting_breakpoints_changed = true;
        }
        if let Some(active) = &mut self.active
            && active.snapshot.stamp.document_id() == stamp.document_id()
            && active.snapshot.stamp.editor_id() == stamp.editor_id()
        {
            active.session.replace_breakpoints(&doc.breakpoints.values);
            active.snapshot.breakpoints =
                prepare::resolutions(&active.session, &active.snapshot.data);
        }
        cx.notify();
        Ok(())
    }

    pub(crate) fn open_document(
        &mut self,
        snapshot: &DocumentSnapshot,
        catalog_generation: CatalogGeneration,
    ) {
        self.documents.insert(
            snapshot.stamp.document_id().clone(),
            DocumentState {
                breakpoints: DocumentBreakpoints {
                    stamp: snapshot.stamp.clone(),
                    reset: None,
                    values: hbs_debug::Breakpoints::default(),
                },
                document: snapshot.document.clone(),
                catalog_generation,
            },
        );
    }

    // Called synchronously with each document publication and catalog input update.
    // It deliberately does not wait for derived analysis, or compare catalog contents.
    pub(crate) fn observe_document(
        &mut self,
        snapshot: &DocumentSnapshot,
        generation: CatalogGeneration,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.documents.get_mut(snapshot.stamp.document_id()) else {
            return;
        };
        if doc.breakpoints.stamp == snapshot.stamp && doc.catalog_generation == generation {
            return;
        }
        let previous = doc.breakpoints.stamp.clone();
        if previous.editor_id() != snapshot.stamp.editor_id() {
            let values = std::mem::take(&mut doc.breakpoints.values);
            doc.breakpoints.reset = Some(BreakpointReset {
                previous_stamp: previous,
                count: values.rows().len(),
            });
            cx.background_executor()
                .spawn(async move {
                    drop(values);
                })
                .detach();
        }
        doc.breakpoints.stamp = snapshot.stamp.clone();
        doc.catalog_generation = generation.clone();
        let retired = std::mem::replace(&mut doc.document, snapshot.document.clone());
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        if let Some(starting) = &mut self.starting {
            mark_stale(
                &starting.stamp,
                &starting.catalog_generation,
                &snapshot.stamp,
                &generation,
                &mut starting.stale_reason,
            );
        }
        if let Some(active) = &mut self.active {
            let s = &mut active.snapshot;
            mark_stale(
                &s.stamp,
                &s.catalog_generation,
                &snapshot.stamp,
                &generation,
                &mut s.stale_reason,
            );
            active.refresh();
        }
        cx.notify();
    }

    pub(crate) fn close_document(&mut self, document: &DocumentId, cx: &mut Context<Self>) {
        let removed = self.documents.remove(document);
        if removed.is_none() {
            return;
        }
        cx.background_executor()
            .spawn(async move {
                drop(removed);
            })
            .detach();
        if let Some(starting) = &mut self.starting
            && starting.stamp.document_id() == document
        {
            starting.stale_reason = Some(StaleReason::DocumentClosed);
        }
        if let Some(active) = &mut self.active
            && active.snapshot.stamp.document_id() == document
        {
            active.snapshot.stale_reason = Some(StaleReason::DocumentClosed);
            active.refresh();
        }
        cx.notify();
    }

    fn finish(&mut self, prepared: Result<Active, StartError>, cx: &mut Context<Self>) {
        self.task = None;
        self.start_token = None;
        let Some(starting) = self.starting.take() else {
            return;
        };
        let breakpoints = std::mem::take(&mut self.starting_breakpoints);
        let breakpoints_changed = std::mem::take(&mut self.starting_breakpoints_changed);
        match prepared {
            Err(error) => self.start_error = Some(error),
            Ok(mut active) => {
                // Preserve toggles in the captured lineage, including those made
                // before a reload/close while indexing was still in progress.
                if breakpoints_changed {
                    active.session.replace_breakpoints(&breakpoints);
                    active.snapshot.breakpoints =
                        prepare::resolutions(&active.session, &active.snapshot.data);
                }
                active.snapshot.stale_reason = starting.stale_reason;
                if active.snapshot.stale_reason.is_some() {
                    active.refresh();
                }
                self.active = Some(active);
            }
        }
        cx.notify();
    }
}

fn mark_stale(
    origin: &RevisionStamp,
    catalog: &CatalogGeneration,
    current: &RevisionStamp,
    generation: &CatalogGeneration,
    stale: &mut Option<StaleReason>,
) {
    if origin.document_id() != current.document_id() || stale.is_some() {
        return;
    }
    *stale = if origin.editor_id() != current.editor_id() {
        Some(StaleReason::EditorReplaced)
    } else if origin != current {
        Some(StaleReason::DocumentChanged)
    } else if catalog != generation {
        Some(StaleReason::CatalogChanged)
    } else {
        None
    };
}

#[cfg(test)]
mod tests;
