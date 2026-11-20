//! Closing the window (contract 48; S2-CG plan 6.2, 6.3 item 6): the should-close callback,
//! the confirmation while tabs are dirty, and the pending close after `모두 저장` with the
//! registrant's two reports.
//!
//! A child module of `shell`. The rules are `hbs_shell.md` 48.6. Package S2-G4 adds the
//! should-close callback, the confirmation and the pending close (48.16); until then no close
//! can be pending, so the two reports only check the id.

use super::Shell;
use crate::{ShellError, TabError, TabId, WindowEvent};
use gpui::{Context, EventEmitter, Window};

impl EventEmitter<WindowEvent> for Shell {}

impl Shell {
    /// Asks to close the window, as its close button does (48.6): with no dirty tab the close
    /// is confirmed at once; with dirty tabs the window-close confirmation is shown. A close
    /// that is pending is `ClosePending`; with dirty tabs and another overlay shown it is
    /// `OverlayOpen`. The shell never closes the window itself.
    pub fn request_close_window(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }

    /// The registrant's report that the bytes of the tab `id` were written after a
    /// `SaveRequested` (48.6). During a pending close it counts for the close; at any other
    /// time it changes nothing. A tab that is not open is `UnknownTab`.
    pub fn report_saved(&mut self, id: &TabId, _cx: &mut Context<Self>) -> Result<(), TabError> {
        self.position(id)
            .map(|_| ())
            .ok_or_else(|| TabError::UnknownTab(id.clone()))
    }

    /// The registrant's report that a `SaveRequested` of the tab `id` ended without writing:
    /// a failed save of any kind, or a refused one (48.6). During a pending close it ends the
    /// close with `CloseCancelled { SaveFailed }`; at any other time it changes nothing. A tab
    /// that is not open is `UnknownTab`.
    pub fn report_save_failed(
        &mut self,
        id: &TabId,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        self.position(id)
            .map(|_| ())
            .ok_or_else(|| TabError::UnknownTab(id.clone()))
    }
}
