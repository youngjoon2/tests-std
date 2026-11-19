//! Background Studio calculation with one running job and one replaceable latest input.
//! GPUI public task APIs: zed e8bc16acee5ae1937600d571d441c4b5d7b0d288,
//! crates/gpui/src/{app/context.rs,executor.rs}, Apache-2.0. No source copied.

use crate::revision::{Freshness, RevisionStamp};
use gpui::{Context, Task};
use hbs_catalog::Catalog;
use hbs_doc::Document;
use hbs_plan::{Analysis, calculate_analysis};
use std::sync::Arc;

/// Identity of the supplied catalog generation, independent of supplier version strings.
#[derive(Clone, Debug)]
pub struct CatalogGeneration(Arc<()>);

impl CatalogGeneration {
    fn new() -> Self {
        Self(Arc::new(()))
    }
}

impl PartialEq for CatalogGeneration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for CatalogGeneration {}

/// The original calculation result and the exact identity of both inputs.
#[derive(Clone, Debug)]
pub struct DerivedResult {
    pub stamp: RevisionStamp,
    pub catalog_generation: CatalogGeneration,
    pub analysis: Arc<Analysis>,
}

#[derive(Clone)]
struct Input {
    stamp: RevisionStamp,
    document: Arc<Document>,
    catalog: Option<Arc<Catalog>>,
    catalog_generation: CatalogGeneration,
}

/// Observe this entity separately from the open document. Reading its prepared result is cheap.
/// Catalogs are immutable snapshots: pass the same Arc to preserve a supplied generation;
/// supplying a different Arc (even with identical version strings) creates a new generation.
pub struct DerivedModel {
    input: Input,
    available: bool,
    last_applied: Option<DerivedResult>,
    task: Option<Task<()>>,
    #[cfg(test)]
    pause_next: Option<futures::channel::oneshot::Receiver<()>>,
    #[cfg(test)]
    calculations_started: usize,
    #[cfg(test)]
    calculations_applied: usize,
}

impl DerivedModel {
    pub fn new(
        stamp: RevisionStamp,
        document: Arc<Document>,
        catalog: Option<Arc<Catalog>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut model = Self {
            available: true,
            input: Input {
                stamp,
                document,
                catalog,
                catalog_generation: CatalogGeneration::new(),
            },
            last_applied: None,
            task: None,
            #[cfg(test)]
            pause_next: None,
            #[cfg(test)]
            calculations_started: 0,
            #[cfg(test)]
            calculations_applied: 0,
        };
        model.start(cx);
        model
    }

    /// Replace the desired input. While calculating, intermediate revisions are not queued.
    pub fn update_input(
        &mut self,
        stamp: RevisionStamp,
        document: Arc<Document>,
        catalog: Option<Arc<Catalog>>,
        cx: &mut Context<Self>,
    ) {
        let same_catalog = match (&self.input.catalog, &catalog) {
            (None, None) => true,
            (Some(previous), Some(current)) => Arc::ptr_eq(previous, current),
            _ => false,
        };
        if self.available && self.input.stamp == stamp && same_catalog {
            return;
        }
        self.available = true;
        let catalog_generation = if same_catalog {
            self.input.catalog_generation.clone()
        } else {
            CatalogGeneration::new()
        };
        let previous = std::mem::replace(
            &mut self.input,
            Input {
                stamp,
                document,
                catalog,
                catalog_generation,
            },
        );
        // Releasing the last snapshot can traverse its document/catalog allocations.
        cx.background_executor()
            .spawn(async move { drop(previous) })
            .detach();
        if self.task.is_none() {
            self.start(cx);
        }
        cx.notify();
    }

    pub fn input_stamp(&self) -> &RevisionStamp {
        &self.input.stamp
    }

    /// No current planning input. Keep the last result only as stale evidence.
    /// Initially invalid authoring documents do not create a DerivedModel at all.
    pub fn suspend(&mut self, cx: &mut Context<Self>) {
        self.available = false;
        cx.notify();
    }

    pub fn has_input(&self) -> bool {
        self.available
    }

    pub fn catalog_generation(&self) -> &CatalogGeneration {
        &self.input.catalog_generation
    }

    pub fn is_updating(&self) -> bool {
        self.task.is_some()
    }

    /// None means no calculation has yet been applied; it is not an empty plan.
    pub fn last_applied(&self) -> Option<&DerivedResult> {
        self.last_applied.as_ref()
    }

    /// Includes catalog identity as well as the common document freshness rule.
    pub fn last_freshness(&self) -> Option<Freshness> {
        self.last_applied.as_ref().map(|result| {
            if self.available && result.catalog_generation == self.input.catalog_generation {
                result.stamp.freshness(&self.input.stamp)
            } else {
                Freshness::Stale
            }
        })
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if !self.available {
            return;
        }
        let input = self.input.clone();
        #[cfg(test)]
        let pause = self.pause_next.take();
        #[cfg(test)]
        {
            self.calculations_started += 1;
        }
        let calculation = cx.background_executor().spawn(async move {
            #[cfg(test)]
            if let Some(pause) = pause {
                let _ = pause.await;
            }
            let analysis = Arc::new(calculate_analysis(
                &input.document,
                input.catalog.as_deref(),
            ));
            DerivedResult {
                stamp: input.stamp,
                catalog_generation: input.catalog_generation,
                analysis,
            }
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = calculation.await;
            if let Some(entity) = this.upgrade() {
                entity.update(cx, |model, cx| model.finish(result, cx));
            } else {
                // A released consumer must not leave its large completed value to foreground drop.
                cx.background_executor()
                    .spawn(async move { drop(result) })
                    .detach();
            }
        }));
    }

    fn finish(&mut self, result: DerivedResult, cx: &mut Context<Self>) {
        self.task = None;
        if self.available
            && result.stamp.freshness(&self.input.stamp) == Freshness::Current
            && result.catalog_generation == self.input.catalog_generation
        {
            let previous = self.last_applied.replace(result);
            cx.background_executor()
                .spawn(async move { drop(previous) })
                .detach();
            #[cfg(test)]
            {
                self.calculations_applied += 1;
            }
            cx.notify();
        } else {
            // The last applied result remains visible while only the newest input is retried.
            cx.background_executor()
                .spawn(async move { drop(result) })
                .detach();
            self.start(cx);
            // A suspended input has no replacement job; observers must still see
            // the old running task become idle when it completes.
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::revision::{DocumentId, EditorId};
    use futures::channel::oneshot;
    use gpui::{AppContext, TestAppContext};
    use hbs_catalog::{Command, CommandKind, Evidence, Knowledge, Versions};
    use hbs_doc::{Column, Edit, Editor};
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn suspended_input_discards_inflight_result_and_notifies_idle_without_empty_analysis() {
        let mut cx = TestAppContext::single();
        let mut editor = document();
        let initial = stamp(&editor, None);
        let model = cx.new(|cx| DerivedModel::new(initial.clone(), editor.snapshot(), None, cx));
        cx.run_until_parked();
        let (release, pause) = oneshot::channel();
        editor
            .apply(&[Edit::SetCell {
                row: editor.document().rows()[0].id,
                column: Column::Description,
                value: "changed".into(),
            }])
            .unwrap();
        let newer = stamp(&editor, Some(&initial));
        let notifications = Rc::new(RefCell::new(Vec::new()));
        let log = notifications.clone();
        let _subscription = cx.update(|cx| {
            cx.observe(&model, move |model, cx| {
                let model = model.read(cx);
                log.borrow_mut().push((
                    model.has_input(),
                    model.is_updating(),
                    model.last_freshness(),
                ));
            })
        });
        model.update(&mut cx, |model, cx| {
            model.pause_next = Some(pause);
            model.update_input(newer, editor.snapshot(), None, cx);
        });
        cx.run_until_parked();
        model.update(&mut cx, |model, cx| model.suspend(cx));
        cx.run_until_parked();
        release.send(()).unwrap();
        cx.run_until_parked();
        cx.read(|cx| {
            let model = model.read(cx);
            assert!(!model.has_input());
            assert!(!model.is_updating());
            assert_eq!(model.last_applied().unwrap().stamp, initial);
            assert_eq!(model.last_freshness(), Some(Freshness::Stale));
            assert_eq!(model.calculations_applied, 1);
        });
        assert!(
            notifications
                .borrow()
                .contains(&(false, false, Some(Freshness::Stale)))
        );
    }

    fn stamp(editor: &Editor, previous: Option<&RevisionStamp>) -> RevisionStamp {
        RevisionStamp::new(
            previous.map_or_else(DocumentId::new, |stamp| stamp.document_id().clone()),
            previous.map_or_else(EditorId::new, |stamp| stamp.editor_id().clone()),
            editor.revision(),
        )
    }

    fn document() -> Editor {
        Editor::new(Document::from_text(
            "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeWait,waitTime=5,0,fake\n",
        ))
    }

    fn catalog(kind: CommandKind) -> Arc<Catalog> {
        let mut command = Command::new("FakeWait", Evidence::Confirmed);
        command.kind = Knowledge::known(kind);
        Arc::new(Catalog::new(
            Versions {
                runner: Knowledge::NotProvided,
                catalog: Knowledge::NotProvided,
                kb: Knowledge::NotProvided,
            },
            vec![command],
        ))
    }

    #[test]
    fn calculation_matches_public_analysis_and_notifies_prepared_revision() {
        let mut cx = TestAppContext::single();
        let editor = document();
        let initial = stamp(&editor, None);
        let model = cx.new(|cx| DerivedModel::new(initial.clone(), editor.snapshot(), None, cx));
        let notifications = Rc::new(RefCell::new(Vec::new()));
        let recorded = notifications.clone();
        let _subscription = cx.update(|cx| {
            cx.observe(&model, move |model, cx| {
                let model = model.read(cx);
                recorded.borrow_mut().push((
                    model.input_stamp().clone(),
                    model.is_updating(),
                    model.last_freshness(),
                ));
            })
        });
        // T061 decisions 6 and 10: initially absent, then the unchanged public analysis result.
        model.read_with(&cx, |model, _| {
            assert!(model.is_updating());
            assert!(model.last_applied().is_none());
        });
        cx.run_until_parked();
        model.read_with(&cx, |model, _| {
            assert!(!model.is_updating());
            assert_eq!(model.last_freshness(), Some(Freshness::Current));
            assert_eq!(
                *model.last_applied().unwrap().analysis,
                calculate_analysis(editor.document(), None)
            );
        });
        assert!(
            notifications
                .borrow()
                .contains(&(initial, false, Some(Freshness::Current)))
        );
    }

    #[test]
    fn paused_calculation_discards_old_revision_and_coalesces_all_intermediate_edits() {
        let mut cx = TestAppContext::single();
        let mut editor = document();
        let initial = stamp(&editor, None);
        let model = cx.new(|cx| DerivedModel::new(initial.clone(), editor.snapshot(), None, cx));
        cx.run_until_parked();
        let (release, pause) = oneshot::channel();
        model.update(&mut cx, |model, _| model.pause_next = Some(pause));
        let row = editor.document().rows()[0].id;
        for value in ["first", "second", "third"] {
            editor
                .apply(&[Edit::SetCell {
                    row,
                    column: Column::Description,
                    value: value.into(),
                }])
                .unwrap();
            model.update(&mut cx, |model, cx| {
                model.update_input(stamp(&editor, Some(&initial)), editor.snapshot(), None, cx);
            });
        }
        cx.run_until_parked();
        // T061 decision 6: one held job, no per-revision queue, old applied result still visible.
        model.read_with(&cx, |model, _| {
            assert!(model.is_updating());
            assert_eq!(model.calculations_started, 2);
            assert_eq!(model.calculations_applied, 1);
            assert_eq!(model.last_applied().unwrap().stamp, initial);
            assert_eq!(model.last_freshness(), Some(Freshness::Stale));
        });
        release.send(()).unwrap();
        cx.run_until_parked();
        model.read_with(&cx, |model, _| {
            assert!(!model.is_updating());
            assert_eq!(model.calculations_started, 3);
            assert_eq!(model.calculations_applied, 2);
            assert_eq!(
                model.last_applied().unwrap().stamp,
                stamp(&editor, Some(&initial))
            );
            assert_eq!(
                *model.last_applied().unwrap().analysis,
                calculate_analysis(editor.document(), None)
            );
        });
    }

    #[test]
    fn catalog_changes_win_without_document_revision_change_and_none_stays_distinct() {
        let mut cx = TestAppContext::single();
        let editor = document();
        let initial = stamp(&editor, None);
        let model = cx.new(|cx| DerivedModel::new(initial.clone(), editor.snapshot(), None, cx));
        cx.run_until_parked();
        let (release, pause) = oneshot::channel();
        model.update(&mut cx, |model, _| model.pause_next = Some(pause));
        let earlier = catalog(CommandKind::Action);
        let latest = catalog(CommandKind::Wait);
        for catalog in [earlier, latest.clone()] {
            model.update(&mut cx, |model, cx| {
                model.update_input(initial.clone(), editor.snapshot(), Some(catalog), cx);
            });
        }
        cx.run_until_parked();
        // T061 decisions 6 and 7: supplied catalog identity participates even at one revision.
        model.read_with(&cx, |model, _| {
            assert_eq!(model.last_applied().unwrap().stamp, initial);
            assert_eq!(model.last_freshness(), Some(Freshness::Stale));
            assert!(
                model
                    .last_applied()
                    .unwrap()
                    .analysis
                    .plan
                    .inputs
                    .catalog
                    .is_none()
            );
            assert_eq!(model.calculations_started, 2);
        });
        release.send(()).unwrap();
        cx.run_until_parked();
        model.read_with(&cx, |model, _| {
            assert_eq!(model.calculations_started, 3);
            assert_eq!(model.calculations_applied, 2);
            assert_eq!(
                *model.last_applied().unwrap().analysis,
                calculate_analysis(editor.document(), Some(&latest))
            );
            assert_eq!(model.last_freshness(), Some(Freshness::Current));
        });
        model.update(&mut cx, |model, cx| {
            model.update_input(initial.clone(), editor.snapshot(), Some(latest), cx);
        });
        cx.run_until_parked();
        model.read_with(&cx, |model, _| assert_eq!(model.calculations_started, 3));
        model.update(&mut cx, |model, cx| {
            model.update_input(initial, editor.snapshot(), None, cx);
        });
        cx.run_until_parked();
        model.read_with(&cx, |model, _| {
            assert_eq!(model.calculations_started, 4);
            assert_eq!(
                *model.last_applied().unwrap().analysis,
                calculate_analysis(editor.document(), None)
            );
        });
    }
}
