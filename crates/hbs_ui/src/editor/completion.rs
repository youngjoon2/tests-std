//! The editor's menu (contract 28, kit share; S2-CG plan 5.2): a list of the owner's
//! completion or quick-fix items anchored at a caret place, its key table
//! `COMPLETION_KEYMAP`, and the events that ask the owner for items and report the choice.
//!
//! Also the key table `LANGUAGE_KEYMAP` of the four actions that act without a menu (show
//! completions, show quick fixes, next and previous diagnostic) and the fixed strings of the
//! menu and of the mark strip. The keys and their evidence are in `hbs_ui.md` 28.6; the
//! hand-written copies with their evidence are `fixtures::completion`.
use super::EditorAction;
use crate::{UiLanguage, UiPhrase};
use gpui::SharedString;
use std::sync::Arc;

/// The most items one menu holds (ours, `ux.md` 4.8). More is
/// [`super::EditorError::TooManyItems`]; the owner says how many it left out instead
/// ([`EditorMenu::left_out`]).
pub const MENU_ITEMS_MAX: usize = 200;
/// The last line of a menu that left items out (`ux.md` 4.8). It cannot be chosen.
pub const MENU_LEFT_OUT: UiPhrase = UiPhrase::new("More", "더 있음");
/// The word the mark strip puts before the label of a stale mark, with its icon (`ux.md` 3,
/// the axis "신선도"; `ux.md` 4.8 "낡은 표시"). Both halves are the declared pair of the fixed
/// vocabulary; the assembly's surface test compares them.
pub const MARK_STALE_LABEL: UiPhrase = UiPhrase::new("Stale", "낡음");

/// The words that follow the last shown line of a mark message that has `more` lines than the
/// strip shows (`ux.md` 4.8): `{more} more lines` (`1 more line`), `외 {more}줄`.
pub fn mark_more_lines_text(language: UiLanguage, more: usize) -> String {
    match (language, more) {
        (UiLanguage::English, 1) => "1 more line".to_owned(),
        _ => crate::ui_format!(language, "{more} more lines", "외 {more}줄"),
    }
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

/// The menu the widget shows: the owner's menu as given, the generation of the `set_menu`
/// call that showed it, the anchor as it follows typed text (28.6), and the active item.
pub(super) struct Shown {
    pub menu: EditorMenu,
    pub generation: u64,
    pub anchor: usize,
    pub active: usize,
}

impl Shown {
    /// The rows of the list: the items, and the line [`MENU_LEFT_OUT`] when the owner left
    /// items out.
    pub fn rows(&self) -> usize {
        self.menu.items.len() + usize::from(self.menu.left_out > 0)
    }

    /// The active item after `action` (`Next` and `Previous` wrap at the ends, [출발점]);
    /// `None` for `Accept` and `Dismiss`.
    pub fn moved(&self, action: MenuAction) -> Option<usize> {
        let count = self.menu.items.len();
        match action {
            MenuAction::Next => Some((self.active + 1) % count),
            MenuAction::Previous => Some((self.active + count - 1) % count),
            MenuAction::First => Some(0),
            MenuAction::Last => Some(count - 1),
            MenuAction::Accept | MenuAction::Dismiss => None,
        }
    }
}

/// Whether a typed text asks the owner for completions (28.6, OD-8, [출발점]): one scalar
/// that is a word character of the kit (46.5: alphanumeric or `_`) or `.`, `=`, `$`. The
/// widget knows no language: the set is the kit's, and the owner decides whether to answer.
pub(super) fn is_trigger(text: &str) -> bool {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => c.is_alphanumeric() || matches!(c, '_' | '.' | '=' | '$'),
        _ => false,
    }
}
