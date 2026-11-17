use super::*;
use crate::{
    derived::CatalogGeneration,
    slots::{SlotCommand, SlotError, SlotPreviewId, SlotPreviewState, SlotPreviewStatus, prepare},
};

struct Input {
    id: SlotPreviewId,
    stamp: RevisionStamp,
    document: Arc<Document>,
    catalog: Option<Arc<Catalog>>,
    catalog_generation: CatalogGeneration,
    command: SlotCommand,
    stale: bool,
}

#[derive(Default)]
pub(super) struct SlotPreviews {
    state: Option<SlotPreviewState>,
    pending: Option<Input>,
    task: Option<Task<()>>,
    #[cfg(test)]
    pub(super) pause_next: Option<oneshot::Receiver<()>>,
}

impl OpenDocument {
    pub fn slot_preview(&self) -> Option<&SlotPreviewState> {
        self.slots.state.as_ref()
    }

    /// The same document stamp AND the same DerivedModel catalog generation are required.
    pub fn slot_preview_freshness(&self, cx: &gpui::App) -> Option<Freshness> {
        self.slots.state.as_ref().map(|state| {
            if state.catalog_generation != *self.derived.read(cx).catalog_generation() {
                Freshness::Stale
            } else {
                state.stamp.freshness(&self.snapshot.stamp)
            }
        })
    }

    /// Capture the displayed coordinates explicitly. Replacing a request never retargets them.
    /// One calculation runs at a time, with at most one replaceable pending request.
    pub fn request_slot_preview(
        &mut self,
        base: RevisionStamp,
        command: SlotCommand,
        cx: &mut Context<Self>,
    ) -> SlotPreviewId {
        let id = SlotPreviewId::new();
        let catalog_generation = self.derived.read(cx).catalog_generation().clone();
        let input = Input {
            id: id.clone(),
            stale: base.freshness(&self.snapshot.stamp) != Freshness::Current,
            stamp: base.clone(),
            document: self.snapshot.document.clone(),
            catalog: self.catalog.clone(),
            catalog_generation: catalog_generation.clone(),
            command,
        };
        let retired = self.slots.state.replace(SlotPreviewState {
            id: id.clone(),
            stamp: base,
            catalog_generation,
            status: SlotPreviewStatus::Calculating,
        });
        let pending = self.slots.pending.replace(input);
        cx.background_executor()
            .spawn(async move {
                drop((retired, pending));
            })
            .detach();
        self.start_slot_preview(cx);
        cx.notify();
        id
    }

    fn start_slot_preview(&mut self, cx: &mut Context<Self>) {
        if self.slots.task.is_some() {
            return;
        }
        let Some(input) = self.slots.pending.take() else {
            return;
        };
        #[cfg(test)]
        let pause = self.slots.pause_next.take();
        let calculation = cx.background_executor().spawn(async move {
            #[cfg(test)]
            if let Some(pause) = pause {
                let _ = pause.await;
            }
            let result = if input.stale {
                Err(SlotError::Stale)
            } else {
                prepare(
                    &input.document,
                    input.stamp,
                    input.catalog_generation,
                    input.catalog.as_deref(),
                    &input.command,
                )
                .map(Arc::new)
            };
            (input.id, result)
        });
        self.slots.task = Some(cx.spawn(async move |entity, cx| {
            let (id, result) = calculation.await;
            if let Some(entity) = entity.upgrade() {
                entity.update(cx, |this, cx| {
                    this.slots.task = None;
                    if let Some(state) = &mut this.slots.state
                        && state.id == id
                    {
                        state.status = match result {
                            Ok(preview) => SlotPreviewStatus::Ready(preview),
                            Err(error) => SlotPreviewStatus::Failed(error),
                        };
                        cx.notify();
                    } else {
                        cx.background_executor()
                            .spawn(async move {
                                drop(result);
                            })
                            .detach();
                    }
                    this.start_slot_preview(cx);
                });
            } else {
                cx.background_executor()
                    .spawn(async move {
                        drop(result);
                    })
                    .detach();
            }
        }));
    }

    /// Accept only the latest ready preview, once. Catalog/current-request checks occur at
    /// submission; the existing worker rechecks the document stamp after all preceding edits.
    pub fn apply_slot_preview(
        &mut self,
        id: &SlotPreviewId,
        cx: &mut Context<Self>,
    ) -> Result<Operation, SlotError> {
        let state = self.slots.state.as_ref().ok_or(SlotError::NotReady)?;
        if state.id != *id {
            return Err(SlotError::Superseded);
        }
        if self.slot_preview_freshness(cx) != Some(Freshness::Current) {
            return Err(SlotError::Stale);
        }
        let preview = match &state.status {
            SlotPreviewStatus::Ready(preview) => preview.clone(),
            SlotPreviewStatus::Submitted(_) => return Err(SlotError::AlreadySubmitted),
            SlotPreviewStatus::Failed(error) => return Err(error.clone()),
            SlotPreviewStatus::Calculating => return Err(SlotError::NotReady),
        };
        let operation = self.enqueue(QueuedCommand::Slot(preview.clone()));
        if let Some(state) = &mut self.slots.state {
            state.status = SlotPreviewStatus::Submitted(preview);
        }
        cx.notify();
        Ok(operation)
    }
}
