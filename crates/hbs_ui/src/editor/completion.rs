//! The editor's menu (contract 28, kit share; S2-CG plan 5.2): a list of the owner's
//! completion or quick-fix items anchored at a caret place, its key table
//! `COMPLETION_KEYMAP`, and the events that ask the owner for items and report the choice.
//!
//! Also the key table `LANGUAGE_KEYMAP` of the four actions that act without a menu (show
//! completions, show quick fixes, next and previous diagnostic) and the fixed strings of the
//! menu and of the mark strip. The keys and their evidence are in `hbs_ui.md` 28.6; the
//! hand-written copies with their evidence are `fixtures::completion`.
use super::EditorAction;
use gpui::SharedString;
use std::sync::Arc;

/// The most items one menu holds (ours, `ux.md` 4.8). More is
/// [`super::EditorError::TooManyItems`]; the owner says how many it left out instead
/// ([`EditorMenu::left_out`]).
pub const MENU_ITEMS_MAX: usize = 200;
/// The last line of a menu that left items out (`ux.md` 4.8). It cannot be chosen.
pub const MENU_LEFT_OUT: &str = "더 있음";
/// The word the mark strip puts before the label of a stale mark, with its icon (`ux.md` 3,
/// the axis "신선도"; `ux.md` 4.8 "낡은 표시").
pub const MARK_STALE_LABEL: &str = "낡음";

/// The words that follow the last shown line of a mark message that has `more` lines than the
/// strip shows (`ux.md` 4.8): `외 {more}줄`.
pub fn mark_more_lines_text(more: usize) -> String {
    format!("외 {more}줄")
}

/// One row of the menu. The widget neither filters nor orders the items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub label: SharedString,
    /// A second, quieter text in the row.
    pub detail: Option<SharedString>,
    /// The help text drawn beside the list while this item is active; nothing is drawn beside
    /// the list for an item without one.
    pub help: Option<SharedString>,
    /// A state the owner must show in the row (a pack that is not enabled, `ux.md` 3), drawn
    /// with the warning icon.
    pub note: Option<SharedString>,
}

/// What the menu offers; reported back with [`super::EditorEvent::MenuAccepted`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPurpose {
    Completion,
    QuickFix,
}

/// A menu the owner shows at a caret place with `DocumentEditor::set_menu`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorMenu {
    pub purpose: MenuPurpose,
    /// A caret place of the text (`hbs_ui.md` 46.5) the menu is anchored at.
    pub anchor: usize,
    /// At most [`MENU_ITEMS_MAX`], in the owner's order.
    pub items: Arc<[MenuItem]>,
    /// How many items the owner left out; more than zero shows the line [`MENU_LEFT_OUT`].
    pub left_out: usize,
}

/// What a key of [`COMPLETION_KEYMAP`] does while a menu is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Next,
    Previous,
    First,
    Last,
    Accept,
    Dismiss,
}

/// Keys that go to the menu before [`super::EDITOR_KEYMAP`] while a menu is shown (`hbs_ui.md`
/// 28.6), in the reference's notation. Every key here is also a key of `EDITOR_KEYMAP`, so
/// without a menu it acts as there. The evidence of each row is in the hand-written copy of
/// the fixtures, which a test checks against reference 12.6.
pub const COMPLETION_KEYMAP: [(&str, MenuAction); 7] = [
    ("up", MenuAction::Previous),
    ("down", MenuAction::Next),
    ("pageup", MenuAction::First),
    ("pagedown", MenuAction::Last),
    ("enter", MenuAction::Accept),
    ("tab", MenuAction::Accept),
    ("escape", MenuAction::Dismiss),
];

/// Keys of the four language actions while the text has focus, with or without a menu
/// (`hbs_ui.md` 28.6). The evidence of each row is in the hand-written copy of the fixtures,
/// which a test checks against references 12.6 and 13.7.
pub const LANGUAGE_KEYMAP: [(&str, EditorAction); 4] = [
    ("ctrl-space", EditorAction::ShowCompletions),
    ("ctrl-.", EditorAction::ShowQuickFixes),
    ("f8", EditorAction::NextDiagnostic),
    ("shift-f8", EditorAction::PreviousDiagnostic),
];
