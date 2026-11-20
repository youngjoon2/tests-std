//! The finder overlay (contract 48; S2-CG plan 6.2, 6.3 items 1 to 5): a kit `Picker` over
//! labelled items a registrant gives, filtered, ranked and capped by the shell, and the
//! file finder key.
//!
//! A child module of `shell`, so it reads the shell's private fields. The rules are
//! `hbs_shell.md` 48.4 and 48.5. The bodies of `open_finder` and `set_finder_items` come with
//! package S2-G4 (48.16).
//
// The picker and its matcher are kit parts (`hbs_ui.md` 46.16); the gpui calls are the
// subscription, focus and defer API of the Apache-2.0 sources listed in ../NOTICE.md.

use super::Shell;
use crate::{FILE_FINDER, FinderEvent, FinderId, FinderItem, FinderSpec, OneLine, ShellError};
use gpui::{Context, Entity, EventEmitter, Window};
use hbs_ui::picker::Picker;
use std::sync::Arc;

impl EventEmitter<FinderEvent> for Shell {}

impl Shell {
    /// Shows the finder `spec` on the overlay layer with focus in its query field
    /// (`hbs_shell.md` 48.4). While another overlay is shown it is `OverlayOpen`.
    pub fn open_finder(
        &mut self,
        _spec: FinderSpec,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }

    /// Gives the finder `id` a new list while it is shown: the registrant's list arrived or
    /// changed (48.4), and the current query is answered from it. A finder that is not shown
    /// is `FinderNotShown`.
    pub fn set_finder_items(
        &mut self,
        _id: &FinderId,
        _items: Arc<[FinderItem]>,
        _pending: bool,
        _incomplete: Option<OneLine>,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }

    /// The picker of the finder while a finder is shown.
    pub fn finder(&self) -> Option<Entity<Picker>> {
        None
    }

    /// `ctrl-p` (48.5): with the finder `FILE_FINDER` shown it closes it (`Dismissed`, from
    /// package S2-G4); with another overlay it does nothing; with none it runs the
    /// registrant's command `FILE_FINDER`, which answers with `open_finder`.
    pub(super) fn file_finder_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.command_key(FILE_FINDER, window, cx);
    }
}
