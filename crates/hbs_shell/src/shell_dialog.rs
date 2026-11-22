//! The registrant's dialog (contract 55; `hbs_shell.md` 55.5): the sixth overlay layer, a
//! view of the registrant in the box of the kit's `overlay_layer`.
//!
//! A child module of `shell`, so it reads the shell's private fields. The dialog is one overlay
//! among the others: it obeys the one-layer rule and never blocks a root-level key (46.6,
//! 48.3). The shell does not know what the dialog asks and never closes it by itself.

use super::{Layer, LayerKind, Shell};
use crate::{DialogId, ShellError};
use gpui::{Context, Entity, Focusable, Render, Window};

impl Shell {
    /// Shows `view` as the registrant's dialog `id` on the overlay layer, in the box of the
    /// kit's `overlay_layer`, with focus in the view (55.5). While another overlay is shown it
    /// is `OverlayOpen` and nothing changes. The shell never closes the dialog by itself: a
    /// press outside it does nothing and the keys inside it are the view's.
    pub fn open_dialog<V: Render + Focusable>(
        &mut self,
        id: DialogId,
        view: Entity<V>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        let focus = view.focus_handle(cx);
        self.open_layer(
            LayerKind::Dialog {
                id,
                view: view.into(),
            },
            None,
            focus,
            window,
            cx,
        );
        Ok(())
    }

    /// Closes the registrant's dialog `id`; focus goes back as when any overlay closes
    /// (46.6, 55.5). A dialog `id` that is not shown is `DialogNotShown` and nothing changes:
    /// also while another overlay or a dialog with another id is shown.
    pub fn close_dialog(
        &mut self,
        id: &DialogId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Dialog { id: shown, .. },
                ..
            }) if shown == id => {
                self.close_layer(window, cx);
                Ok(())
            }
            _ => Err(ShellError::DialogNotShown(id.clone())),
        }
    }
}
