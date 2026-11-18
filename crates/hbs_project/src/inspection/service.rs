use super::*;
use crate::{
    authoring::OpenAuthoring, revision::Freshness, run_service::RunService, service::OpenDocument,
};
use futures::future::BoxFuture;
use gpui::{App, Context, Entity, Subscription};
use std::collections::HashMap;

/// Implementations are invoked and polled on the background executor. A request
/// returns as soon as it is sent; its response never borrows the backend/model.
pub trait InspectionBackend: Send + Sync + 'static {
    fn availability(
        &self,
        target: InspectionTarget,
    ) -> BoxFuture<'static, Result<(), InspectionUnavailable>>;
    fn request(
        &self,
        target: InspectionTarget,
        knowledge: Option<Arc<LoadedKnowledge>>,
    ) -> BoxFuture<'static, Result<PendingInspection, InspectionUnavailable>>;
}

#[derive(Clone)]
pub enum InspectionDocument {
    Csv(Entity<OpenDocument>),
    Authoring(Entity<OpenAuthoring>),
}
impl InspectionDocument {
    fn target(&self, cx: &App) -> InspectionTarget {
        match self {
            Self::Csv(value) => InspectionTarget::Csv(value.read(cx).snapshot().clone()),
            Self::Authoring(value) => {
                InspectionTarget::Authoring(value.read(cx).snapshot().clone())
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum InspectionAvailability {
    Checking,
    Available,
    Unavailable(InspectionUnavailable),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectionPhase {
    Idle,
    InProgress,
    Result,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct InspectionState {
    pub availability: InspectionAvailability,
    pub in_progress: bool,
    pub requested: Option<RevisionStamp>,
    pub result: Option<Arc<RevisionBound<InspectionResult>>>,
    pub freshness: Option<Freshness>,
    mapping: Option<RevisionBound<Arc<InspectionLinks>>>,
}
impl InspectionState {
    pub fn phase(&self) -> InspectionPhase {
        if self.in_progress {
            InspectionPhase::InProgress
        } else {
            match &self.result {
                None => InspectionPhase::Idle,
                Some(value) if value.value.unknown() => InspectionPhase::Unknown,
                Some(_) => InspectionPhase::Result,
            }
        }
    }
    /// IDs are valid only for this exact current snapshot. A notification is not
    /// a revision fence; consumers pass the document's stamp when reading IDs.
    pub fn current_links(&self, current: &RevisionStamp) -> Option<&InspectionLinks> {
        self.mapping
            .as_ref()
            .filter(|value| value.freshness(current) == Freshness::Current)
            .map(|value| value.value.as_ref())
    }
}

struct Entry {
    document: InspectionDocument,
    state: InspectionState,
    generation: Arc<()>,
    refresh: Option<Task<()>>,
    linking: Option<Task<()>>,
    completion: Option<Task<()>>,
    _observation: Subscription,
}

/// Separate from DerivedModel/Studio inspection. One entry (last result and one
/// flight) per document identity. Explicit untrack releases a closed document.
pub struct InspectionService {
    backend: Arc<dyn InspectionBackend>,
    knowledge: Option<Arc<LoadedKnowledge>>,
    entries: HashMap<DocumentId, Entry>,
    _run_observation: Option<Subscription>,
}

impl InspectionService {
    pub(crate) fn for_run(
        backend: Arc<dyn InspectionBackend>,
        run: &Entity<RunService>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut service = Self::with_backend(backend, cx);
        service._run_observation = Some(cx.observe(run, |service, _, cx| {
            let ids = service.entries.keys().cloned().collect::<Vec<_>>();
            for id in ids {
                service.refresh(&id, cx);
            }
        }));
        service
    }

    /// Public process-free consumer seam. No production session is created here.
    pub fn with_backend(backend: Arc<dyn InspectionBackend>, cx: &mut Context<Self>) -> Self {
        cx.on_release(|service, cx| {
            let knowledge = service.knowledge.take();
            cx.background_executor()
                .spawn(async move { drop(knowledge) })
                .detach();
            let entries = std::mem::take(&mut service.entries);
            for (_, entry) in entries {
                let state = (entry.state, entry.refresh, entry.linking, entry.completion);
                cx.background_executor()
                    .spawn(async move { drop(state) })
                    .detach();
            }
        })
        .detach();
        Self {
            backend,
            knowledge: None,
            entries: HashMap::new(),
            _run_observation: None,
        }
    }

    /// Assembly forwards the knowledge supply's current loaded value (or None).
    /// Existing results and requests retain the assessment made when sent.
    pub fn set_knowledge(
        &mut self,
        knowledge: Option<Arc<LoadedKnowledge>>,
        cx: &mut Context<Self>,
    ) {
        let retired = std::mem::replace(&mut self.knowledge, knowledge);
        cx.background_executor()
            .spawn(async move { drop(retired) })
            .detach();
    }

    /// Current supplied knowledge, distinct from a previous result's assessment.
    pub fn knowledge(&self) -> Option<&Arc<LoadedKnowledge>> {
        self.knowledge.as_ref()
    }

    pub fn track(&mut self, document: InspectionDocument, cx: &mut Context<Self>) -> DocumentId {
        let id = document.target(cx).document_id().clone();
        if self.entries.contains_key(&id) {
            return id;
        }
        let observed_id = id.clone();
        let observation = match &document {
            InspectionDocument::Csv(entity) => cx.observe(entity, move |service, _, cx| {
                service.refresh(&observed_id, cx)
            }),
            InspectionDocument::Authoring(entity) => cx.observe(entity, move |service, _, cx| {
                service.refresh(&observed_id, cx)
            }),
        };
        self.entries.insert(
            id.clone(),
            Entry {
                document,
                state: InspectionState {
                    availability: InspectionAvailability::Checking,
                    in_progress: false,
                    requested: None,
                    result: None,
                    freshness: None,
                    mapping: None,
                },
                generation: Arc::new(()),
                refresh: None,
                linking: None,
                completion: None,
                _observation: observation,
            },
        );
        self.refresh(&id, cx);
        id
    }

    pub fn untrack(&mut self, id: &DocumentId, cx: &mut Context<Self>) {
        if let Some(entry) = self.entries.remove(id) {
            let state = (entry.state, entry.refresh, entry.linking, entry.completion);
            cx.background_executor()
                .spawn(async move { drop(state) })
                .detach();
            cx.notify();
        }
    }

    pub fn state(&self, id: &DocumentId) -> Option<&InspectionState> {
        self.entries.get(id).map(|entry| &entry.state)
    }

    /// Also use after an explicit disk refresh or injected backend state change.
    pub fn refresh(&mut self, id: &DocumentId, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.get_mut(id) else {
            return;
        };
        let target = entry.document.target(cx);
        entry.generation = Arc::new(());
        entry.state.freshness = entry.state.result.as_ref().map(|result| {
            target
                .current()
                .map_or(Freshness::Stale, |(stamp, _)| result.freshness(&stamp))
        });
        let retired = entry.state.mapping.take();
        cx.background_executor()
            .spawn(async move { drop(retired) })
            .detach();
        let availability = if entry.state.in_progress {
            InspectionAvailability::Unavailable(InspectionUnavailable::InProgress)
        } else {
            InspectionAvailability::Checking
        };
        replace_availability(&mut entry.state, availability, cx);
        self.reconcile(id, cx);
        self.relink(id, cx);
        cx.notify();
    }

    fn reconcile(&mut self, id: &DocumentId, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.get_mut(id) else {
            return;
        };
        if entry.refresh.is_some() {
            return;
        }
        let target = entry.document.target(cx);
        let generation = entry.generation.clone();
        let backend = self.backend.clone();
        let prepared = cx
            .background_executor()
            .spawn(async move { backend.availability(target).await });
        let id = id.clone();
        entry.refresh = Some(cx.spawn(async move |entity, cx| {
            let available = prepared.await;
            let _ = entity.update(cx, |service, cx| {
                let Some(entry) = service.entries.get_mut(&id) else {
                    return;
                };
                entry.refresh = None;
                if !Arc::ptr_eq(&entry.generation, &generation) {
                    cx.background_executor()
                        .spawn(async move { drop(available) })
                        .detach();
                    service.reconcile(&id, cx);
                    return;
                }
                if !entry.state.in_progress {
                    let availability = match available {
                        Ok(()) => InspectionAvailability::Available,
                        Err(error) => InspectionAvailability::Unavailable(error),
                    };
                    replace_availability(&mut entry.state, availability, cx);
                }
                cx.notify();
            });
        }));
    }

    // No dependency on the run queue: a job waiting for a response must not
    // delay either the inspection result or its links into the current snapshot.
    fn relink(&mut self, id: &DocumentId, cx: &mut Context<Self>) {
        let Some(entry) = self.entries.get_mut(id) else {
            return;
        };
        if entry.linking.is_some() {
            return;
        }
        let target = entry.document.target(cx);
        let generation = entry.generation.clone();
        let result = entry.state.result.clone();
        let executor = cx.background_executor().clone();
        let prepared = executor.clone().spawn(async move {
            if let (Some(result), Some((stamp, document))) = (result, target.current()) {
                let value = &result.value;
                Some(RevisionBound::new(
                    stamp,
                    Arc::new(
                        link_inspection(
                            &executor,
                            InspectionLinkRequest {
                                saved_bytes: value.source.bytes.clone(),
                                response: value.links.original.clone(),
                                availability: value.support.availability().cloned(),
                                current: Some(document),
                            },
                        )
                        .await,
                    ),
                ))
            } else {
                None
            }
        });
        let id = id.clone();
        entry.linking = Some(cx.spawn(async move |entity, cx| {
            let mapping = prepared.await;
            let _ = entity.update(cx, |service, cx| {
                let Some(entry) = service.entries.get_mut(&id) else {
                    return;
                };
                entry.linking = None;
                if !Arc::ptr_eq(&entry.generation, &generation) {
                    cx.background_executor()
                        .spawn(async move {
                            drop(mapping);
                        })
                        .detach();
                    service.relink(&id, cx);
                    return;
                }
                let retired = std::mem::replace(&mut entry.state.mapping, mapping);
                cx.background_executor()
                    .spawn(async move { drop(retired) })
                    .detach();
                cx.notify();
            });
        }));
    }

    /// Explicit inspect only. For "save then inspect", first submit Save on the
    /// document, await its successful receipt, then invoke this with current state.
    pub fn request(
        &mut self,
        id: &DocumentId,
        cx: &mut Context<Self>,
    ) -> Result<(), InspectionUnavailable> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or(InspectionUnavailable::NotTracked)?;
        if entry.state.in_progress {
            return Err(InspectionUnavailable::InProgress);
        }
        let target = entry.document.target(cx);
        entry.state.in_progress = true;
        entry.state.requested = target.current().map(|(stamp, _)| stamp);
        replace_availability(
            &mut entry.state,
            InspectionAvailability::Unavailable(InspectionUnavailable::InProgress),
            cx,
        );
        let backend = self.backend.clone();
        let knowledge = self.knowledge.clone();
        let executor = cx.background_executor().clone();
        let completed = executor.clone().spawn(async move {
            let pending = backend.request(target, knowledge).await?;
            Ok::<_, InspectionUnavailable>(Arc::new(pending.complete(&executor).await))
        });
        let id = id.clone();
        entry.completion = Some(cx.spawn(async move |entity, cx| {
            let result = completed.await;
            let _ = entity.update(cx, |service, cx| {
                let Some(entry) = service.entries.get_mut(&id) else {
                    return;
                };
                entry.completion = None;
                entry.state.in_progress = false;
                match result {
                    Ok(value) => {
                        let retired = entry.state.result.replace(value);
                        cx.background_executor()
                            .spawn(async move { drop(retired) })
                            .detach();
                        service.refresh(&id, cx);
                    }
                    Err(error) => {
                        // Invalidate an older preflight so it cannot hide this rejection.
                        entry.generation = Arc::new(());
                        replace_availability(
                            &mut entry.state,
                            InspectionAvailability::Unavailable(error),
                            cx,
                        );
                        cx.notify();
                    }
                }
            });
        }));
        cx.notify();
        Ok(())
    }
}

fn replace_availability(
    state: &mut InspectionState,
    value: InspectionAvailability,
    cx: &Context<InspectionService>,
) {
    let retired = std::mem::replace(&mut state.availability, value);
    cx.background_executor()
        .spawn(async move { drop(retired) })
        .detach();
}
