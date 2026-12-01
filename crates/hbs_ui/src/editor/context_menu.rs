//! The context menu of the text (package FX-AUTH, FR-UXA-53; `hbs_ui.md` 28.18): a press of the
//! right button, `shift-f10` or the menu key asks the owner for it ([`super::LineMenuRequest`]);
//! the owner answers with [`DocumentEditor::show_context_menu`]. The menu is the editor's own
//! list (28.6) with the purpose [`MenuPurpose::Context`]: it takes no focus, `escape` closes it
//! and the focus stays in the text. An item that cannot be chosen is shown, drawn disabled with
//! `쓸 수 없음({reason})`, passed over by the keys and not accepted.
//!
//! The four clipboard items are the kit's ([`DocumentEditor::clipboard_items`]): the widget
//! owns the selection and reads the clipboard, so it says when they cannot be chosen.
use super::{
    DocumentEditor, EDITOR_KEYMAP, EditorAction, EditorError, EditorMenu, MenuItem, MenuPurpose,
};
use crate::{UiLanguage, UiPhrase};
use gpui::{App, Context, SharedString};
use std::sync::Arc;

/// Keys that ask for the context menu while the text has focus (28.18): `shift-f10` and the
/// menu key, which gpui names `menu` on Windows. Neither is a key of another table of the
/// editor, of the find bar or of the shell.
pub const CONTEXT_MENU_KEYMAP: [(&str, EditorAction); 2] = [
    ("shift-f10", EditorAction::OpenContextMenu),
    ("menu", EditorAction::OpenContextMenu),
];

/// The label of the first clipboard item.
pub const CONTEXT_CUT: UiPhrase = UiPhrase::new("Cut", "잘라내기");
/// The label of the second clipboard item.
pub const CONTEXT_COPY: UiPhrase = UiPhrase::new("Copy", "복사");
/// The label of the third clipboard item.
pub const CONTEXT_PASTE: UiPhrase = UiPhrase::new("Paste", "붙여넣기");
/// The label of the fourth clipboard item.
pub const CONTEXT_SELECT_ALL: UiPhrase = UiPhrase::new("Select all", "모두 선택");
/// Why cut and copy cannot be chosen: the selection is empty.
pub const CONTEXT_NO_SELECTION: UiPhrase = UiPhrase::new("no selection", "선택 없음");
/// Why paste cannot be chosen: the clipboard holds no text.
pub const CONTEXT_NO_CLIPBOARD_TEXT: UiPhrase =
    UiPhrase::new("no text on the clipboard", "클립보드에 글 없음");

/// Why a clipboard command is unavailable in the current editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardRefusal {
    NoSelection,
    NoText,
}

impl ClipboardRefusal {
    pub fn phrase(self) -> UiPhrase {
        match self {
            Self::NoSelection => CONTEXT_NO_SELECTION,
            Self::NoText => CONTEXT_NO_CLIPBOARD_TEXT,
        }
    }
}

/// The actions of the four clipboard items, in the order of [`DocumentEditor::clipboard_items`].
/// The owner does the accepted one with `perform`.
pub const CONTEXT_CLIPBOARD_ACTIONS: [EditorAction; 4] = [
    EditorAction::Cut,
    EditorAction::Copy,
    EditorAction::Paste,
    EditorAction::SelectAll,
];

/// One item of a context menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextItem {
    pub label: SharedString,
    /// The quieter second text of the row: the key that does the same.
    pub detail: Option<SharedString>,
    /// `Some(reason)`: the item is shown but cannot be chosen; the row says
    /// `쓸 수 없음({reason})` (`ux.md` 3). The reason is in the window's language.
    pub unavailable: Option<SharedString>,
}

/// `ctrl-x` as the row shows it: `Ctrl+X`.
fn key_label(key: &str) -> String {
    key.split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// The first key of the editor's key table that does `action`, as a row shows it.
fn key_of(action: EditorAction) -> Option<SharedString> {
    EDITOR_KEYMAP
        .iter()
        .find(|(_, row)| *row == action)
        .map(|(key, _)| SharedString::from(key_label(key)))
}

impl DocumentEditor {
    /// The reason a clipboard command cannot act on the current selection or clipboard. The
    /// clipboard's text is what the kit knows of it ([`crate::clipboard::holds_text`]): the
    /// clipboard is read at most once after a window of the app became active again, not at
    /// every menu, palette and tab switch that asks (BB3-UI F11).
    pub fn clipboard_unavailable(
        &self,
        action: EditorAction,
        cx: &App,
    ) -> Option<ClipboardRefusal> {
        match action {
            EditorAction::Cut | EditorAction::Copy if self.selection.is_empty() => {
                Some(ClipboardRefusal::NoSelection)
            }
            EditorAction::Paste if !crate::clipboard::holds_text(cx) => {
                Some(ClipboardRefusal::NoText)
            }
            _ => None,
        }
    }

    /// The four clipboard items of a context menu in the window's language, in the order of
    /// [`CONTEXT_CLIPBOARD_ACTIONS`] (28.18). Cut and copy cannot be chosen with an empty
    /// selection (they would do nothing, 46.7), paste cannot be chosen while the clipboard holds
    /// no text; select all can always be chosen.
    pub fn clipboard_items(&self, cx: &App) -> Vec<ContextItem> {
        let language = self.appearance.read(cx).snapshot().language;
        [CONTEXT_CUT, CONTEXT_COPY, CONTEXT_PASTE, CONTEXT_SELECT_ALL]
            .into_iter()
            .zip(CONTEXT_CLIPBOARD_ACTIONS)
            .map(|(label, action)| ContextItem {
                label: label.text(language).into(),
                detail: key_of(action),
                unavailable: self
                    .clipboard_unavailable(action, cx)
                    .map(|why| SharedString::from(why.phrase().text(language))),
            })
            .collect()
    }

    /// Shows `items` as the context menu for `generation` at the caret place `anchor`, in place
    /// of a menu shown, with the first item that can be chosen active (28.18). The checks and
    /// errors are those of `set_menu` (28.6): another generation is `Ok(false)` and nothing
    /// changes; then `TooManyItems`, `EmptyMenu`, `MenuAnchor`. Accepting an item emits
    /// `MenuAccepted` with the purpose [`MenuPurpose::Context`] and its index.
    pub fn show_context_menu(
        &mut self,
        generation: u64,
        anchor: usize,
        items: Vec<ContextItem>,
        cx: &mut Context<Self>,
    ) -> Result<bool, EditorError> {
        if generation != self.generation {
            return Ok(false);
        }
        let language = self.appearance.read(cx).snapshot().language;
        let unavailable: Arc<[bool]> = items
            .iter()
            .map(|item| item.unavailable.is_some())
            .collect();
        let items: Arc<[MenuItem]> = items
            .into_iter()
            .map(|item| MenuItem {
                label: item.label,
                detail: item.detail,
                help: None,
                note: item
                    .unavailable
                    .map(|reason| SharedString::from(unavailable_text(language, &reason))),
            })
            .collect();
        let menu = EditorMenu {
            purpose: MenuPurpose::Context,
            anchor,
            items,
            left_out: 0,
        };
        self.show_menu(generation, menu, unavailable, cx)
    }
}

/// `Unavailable ({reason})` / `쓸 수 없음({reason})` (`ux.md` 3).
fn unavailable_text(language: UiLanguage, reason: &str) -> String {
    crate::ui_format!(language, "Unavailable ({reason})", "쓸 수 없음({reason})")
}

#[cfg(test)]
mod tests {
    use super::key_label;

    #[test]
    fn a_key_of_the_table_reads_as_the_row_shows_it() {
        assert_eq!(key_label("ctrl-x"), "Ctrl+X");
        assert_eq!(key_label("shift-insert"), "Shift+Insert");
        assert_eq!(key_label("ctrl-a"), "Ctrl+A");
    }
}
