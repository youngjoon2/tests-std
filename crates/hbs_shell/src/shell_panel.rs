//! Showing a registered panel (contract 55; `hbs_shell.md` 55.6): the assembly makes a
//! registered panel the active one of its region and shows it.
//!
//! A child module of `shell`, so it reads the shell's private fields. Row a0 of contract 55
//! wrote the surface; the body comes with package S3-GS (55.9).

use super::Shell;
use crate::ShellError;
use gpui::{Context, Window};

impl Shell {
    /// Opens the region of the registered panel `id` when it is closed, makes the panel the
    /// active entry of its region and, with `focus`, moves focus to that region (55.6). An id
    /// no panel has is `UnknownPanel`; while an overlay is shown it is `OverlayOpen`. Nothing
    /// changes on an error. The assembly is the only caller (contract 4, `interfaces.md` 4.4).
    pub fn activate_panel(
        &mut self,
        _id: &str,
        _focus: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }
}
