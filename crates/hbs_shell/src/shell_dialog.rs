//! The registrant's dialog (contract 55; `hbs_shell.md` 55.5): the sixth overlay layer, a
//! view of the registrant in the box of the kit's `overlay_layer`.
//!
//! A child module of `shell`, so it reads the shell's private fields. Row a0 of contract 55
//! wrote the surface; the bodies come with package S3-GS (55.9).

use super::Shell;
use crate::{DialogId, ShellError};
use gpui::{Context, Entity, Focusable, Render, Window};

impl Shell {
    /// Shows `view` as the registrant's dialog `id` on the overlay layer, in the box of the
    /// kit's `overlay_layer`, with focus in the view (55.5). While another overlay is shown it
    /// is `OverlayOpen` and nothing changes. The shell never closes the dialog by itself.
    pub fn open_dialog<V: Render + Focusable>(
        &mut self,
        _id: DialogId,
        _view: Entity<V>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }

    /// Closes the registrant's dialog `id`; focus goes back as when any overlay closes
    /// (46.6, 55.5). A dialog `id` that is not shown is `DialogNotShown` and nothing changes.
    pub fn close_dialog(
        &mut self,
        _id: &DialogId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }
}
