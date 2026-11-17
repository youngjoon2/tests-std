use super::*;
use crate::{
    derived::CatalogGeneration,
    slots::{SlotCommand, SlotError, SlotPreviewId, SlotPreviewStatus},
};

#[derive(Debug)]
pub struct AuthoringSlotPreviewState {
    pub id: SlotPreviewId,
    pub stamp: SourceStamp,
    /// None before any valid generated plan/DerivedModel has existed.
    pub catalog_generation: Option<CatalogGeneration>,
    pub status: SlotPreviewStatus,
}
struct Input {
    id: SlotPreviewId,
    snapshot: AuthoringSnapshot,
    catalog: Option<Arc<Catalog>>,
    generation: Option<CatalogGeneration>,
    command: SlotCommand,
    stale: bool,
}
#[derive(Default)]
pub(super) struct SlotPreviews {
    state: Option<AuthoringSlotPreviewState>,
    pending: Option<Input>,
    task: Option<Task<()>>,
    #[cfg(test)]
    pub(super) pause_next: Option<oneshot::Receiver<()>>,
}
impl OpenAuthoring {
    pub fn slot_preview(&self) -> Option<&AuthoringSlotPreviewState> {
        self.slots.state.as_ref()
    }
    pub fn slot_preview_freshness(&self, cx: &gpui::App) -> Option<Freshness> {
        self.slots.state.as_ref().map(|state| {
            let generation = self
                .derived
                .as_ref()
                .map(|derived| derived.read(cx).catalog_generation());
            if state.catalog_generation.as_ref() != generation {
                Freshness::Stale
            } else {
                state.stamp.freshness(&self.snapshot.stamp)
            }
        })
    }
    pub fn request_slot_preview(
        &mut self,
        base: SourceStamp,
        command: SlotCommand,
        cx: &mut Context<Self>,
    ) -> SlotPreviewId {
        let id = SlotPreviewId::new();
        let generation = self
            .derived
            .as_ref()
            .map(|derived| derived.read(cx).catalog_generation().clone());
        let input = Input {
            id: id.clone(),
            snapshot: self.snapshot.clone(),
            catalog: self.catalog.clone(),
            generation: generation.clone(),
            command,
            stale: base != self.snapshot.stamp,
        };
        let retired = self.slots.state.replace(AuthoringSlotPreviewState {
            id: id.clone(),
            stamp: base,
            catalog_generation: generation,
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
            } else if let Err(error) = &input.snapshot.plan {
                Err(SlotError::AuthoringPlan(error.clone()))
            } else if let Some(generation) = input.generation {
                super::super::slot_edits::prepare(
                    &input.snapshot,
                    generation,
                    input.catalog.as_deref(),
                    &input.command,
                )
                .map(Arc::new)
            } else {
                Err(SlotError::SourceCorrespondence)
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
    pub fn apply_slot_preview(
        &mut self,
        id: &SlotPreviewId,
        cx: &mut Context<Self>,
    ) -> Result<AuthoringOperation, SlotError> {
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
