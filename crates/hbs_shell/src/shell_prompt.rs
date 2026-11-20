//! A registrant's own question on the overlay layer (contract 48; S2-CG plan 6.2, 6.3 item
//! 7): a kit `Modal` from a validated `ModalSpec`, answered with the registrant's id.
//!
//! A child module of `shell`. The rules are `hbs_shell.md` 48.7; the body of `open_prompt`
//! comes with package S2-G4 (48.16).

use super::Shell;
use crate::{PromptEvent, ShellError};
use gpui::{Context, EventEmitter, SharedString, Window};
use hbs_ui::modal::ModalSpec;

impl EventEmitter<PromptEvent> for Shell {}

impl Shell {
    /// Shows the question `spec` on the overlay layer with focus on its initial answer and
    /// reports the answer as `PromptEvent::Answered { id, choice }` after it closed (48.7).
    /// While another overlay is shown it is `OverlayOpen`.
    pub fn open_prompt(
        &mut self,
        _id: impl Into<SharedString>,
        _spec: ModalSpec,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }
}
