//! A registrant's own question on the overlay layer (contract 48; S2-CG plan 6.2, 6.3 item
//! 7): a kit `Modal` from a validated `ModalSpec`, answered with the registrant's id.
//!
//! A child module of `shell`. The rules are `hbs_shell.md` 48.7: the question is one overlay
//! among the others, so it obeys the one-layer rule and never blocks a root-level key. The
//! shell does not know what the question means.
//
// The modal and its layer are kit parts (`hbs_ui.md` 46.19); the gpui calls are the
// subscription and focus API of the Apache-2.0 sources listed in ../NOTICE.md.

use super::{Layer, LayerKind, Shell};
use crate::{PromptEvent, ShellError};
use gpui::{AppContext, Context, Entity, EventEmitter, Focusable, SharedString, Window};
use hbs_ui::modal::{Modal, ModalChosen, ModalSpec};

impl EventEmitter<PromptEvent> for Shell {}

impl Shell {
    /// Shows the question `spec` on the overlay layer with focus on its initial answer and
    /// reports the answer as `PromptEvent::Answered { id, choice }` after it closed and focus
    /// went back (48.7). A press outside it chooses nothing. While another overlay is shown it
    /// is `OverlayOpen` and nothing changes.
    pub fn open_prompt(
        &mut self,
        id: impl Into<SharedString>,
        spec: ModalSpec,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        let id = id.into();
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        self.open_prompt_modal(id, modal, window, cx)
    }
    /// A registrant may include revision-bound evidence and input controls in the question.
    pub fn open_prompt_modal(
        &mut self,
        id: impl Into<SharedString>,
        modal: Entity<Modal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        let id = id.into();
        let events = cx.subscribe_in(&modal, window, Self::prompt_chosen);
        let focus = modal.focus_handle(cx);
        self.open_layer(
            LayerKind::Prompt { id, modal },
            Some(events),
            focus,
            window,
            cx,
        );
        Ok(())
    }

    /// An answer of the shown question (`enter`, `space`, a press, or `escape` for the spec's
    /// cancel answer): the question closes, focus goes back (46.6), then `Answered`.
    fn prompt_chosen(
        &mut self,
        modal: &Entity<Modal>,
        event: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = match &self.layer {
            Some(Layer {
                kind: LayerKind::Prompt { id, modal: shown },
                ..
            }) if shown == modal => id.clone(),
            _ => return,
        };
        self.close_layer(window, cx);
        cx.emit(PromptEvent::Answered {
            id,
            choice: event.index,
        });
    }
}
