//! The subviews of a document tab (contract 55; `hbs_shell.md` 55.4): choosing the subview a
//! tab shows and reading which one it shows.
//!
//! A child module of `shell`, so it reads the shell's private fields. Row a0 of contract 55
//! wrote the surface; the bodies come with package S3-GS (55.9). Until then no tab with
//! subviews opens (`open_tab` answers `NotInThisStage`), so no open tab has a subview.

use super::Shell;
use crate::{SubviewId, TabError, TabId};
use gpui::{Context, Window};

impl Shell {
    /// Makes `subview` the subview the open tab `tab` shows, moves focus to it and then emits
    /// `TabEvent::SubviewChanged` (55.4); a tab that is not active is activated first, as
    /// `activate_tab` does. In this order: a tab that is not open is `UnknownTab`; a subview the
    /// tab does not have, also any subview of a tab without subviews, is `UnknownSubview`; while
    /// an overlay is shown it is `OverlayOpen`. Nothing changes on an error.
    pub fn set_subview(
        &mut self,
        _tab: &TabId,
        _subview: &SubviewId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }

    /// The subview the open tab `tab` shows; `None` when the tab is not open or has no
    /// subviews.
    pub fn subview(&self, _tab: &TabId) -> Option<SubviewId> {
        None
    }
}
