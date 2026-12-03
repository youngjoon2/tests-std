//! The editor's actions by their ids (`hbs_keymap.md` 12.1; contract change KEY-C, `hbs_ui.md`
//! KEY-C 3) and the gpui bindings that run them (package KEY-G3).
//!
//! Every action of the two key tables, the completion menu, the language keys and the context
//! menu has an id, the contexts its handler reaches (the names of `hbs_keymap.md` 4, written as
//! text: the kit knows no other `hbs_*` crate) and a title. The kit's own tables
//! ([`EDITOR_KEYMAP`], [`FIND_BAR_KEYMAP`], [`COMPLETION_KEYMAP`], [`LANGUAGE_KEYMAP`],
//! [`CONTEXT_MENU_KEYMAP`]) and the chord [`TOGGLE_COMMENT_CHORD`] are the declaration of the
//! default bindings ([`editor_default_rows`]); the widget never reads them for a key. A key runs
//! an editor action only through a registered gpui binding of [`RunEditorAction`], which
//! [`editor_key_binding`] builds for any keys of the effective table: the assembly's apply
//! function registers them (`hbstudio.md` KEY-C 2), the kit's shorthand
//! [`crate::install_text_input_keymap`] registers the defaults for the kit's tests and gallery.
use super::{
    COMPLETION_KEYMAP, CONTEXT_MENU_KEYMAP, EDITOR_KEYMAP, EditorAction, FIND_BAR_KEYMAP,
    FindField, LANGUAGE_KEYMAP, MenuAction, Motion,
};
use crate::UiPhrase;
use gpui::{App, Global, KeyBinding, KeyBindingContextPredicate, SharedString};
use std::collections::HashMap;

/// The gpui action of a key bound to an editor action: the text element runs the actions of
/// `Editor` and `EditorMenu`, the find bar those of its fields (`hbs_ui.md` KEY-C 3). One action
/// type carries every editor action, so one listener on each element takes them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = hbs_editor, no_json)]
pub struct RunEditorAction {
    pub action: EditorKey,
}

/// The second key of the comment toggle, a chord of the default table (`hbs_keymap.md` 12.4).
pub const TOGGLE_COMMENT_CHORD: &str = "ctrl-k ctrl-c";

/// The editor's key contexts: the name of `hbs_keymap.md` 4 and the gpui context predicate it
/// becomes. The text element carries `HbsEditor`, and `menu` beside it while a menu is shown;
/// each find field carries `HbsFindBar` and its own name beside `HbsTextInput`, on the field's
/// own element, so that the bar's bindings rank above the field's edit-key protection at the
/// same depth (`hbs_keymap.md` 16, 3).
pub const EDITOR_KEY_CONTEXTS: [(&str, &str); 5] = [
    ("Editor", "HbsEditor"),
    ("EditorMenu", "HbsEditor && menu"),
    ("FindBar", "HbsFindBar"),
    ("FindQuery", "HbsFindQuery"),
    ("FindReplacement", "HbsFindReplacement"),
];

/// The key contexts of the query field and of the replacement field, beside `HbsTextInput`
/// (`[plain, composing]`, as [`crate::TextInput`] writes its own).
pub(crate) const FIND_FIELD_CONTEXTS: [[&str; 2]; 2] = [
    [
        "HbsTextInput HbsFindBar HbsFindQuery",
        "HbsTextInput HbsFindBar HbsFindQuery composing",
    ],
    [
        "HbsTextInput HbsFindBar HbsFindReplacement",
        "HbsTextInput HbsFindBar HbsFindReplacement composing",
    ],
];

/// What an editor action does: a row of the editor's tables or of the menu's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorKey {
    Editor(EditorAction),
    Menu(MenuAction),
}

/// One editor action: its id, the contexts its handler reaches, what it does and its title.
#[derive(Clone, Copy, Debug)]
pub struct EditorActionDecl {
    pub id: &'static str,
    pub contexts: &'static [&'static str],
    pub action: EditorKey,
    pub title: UiPhrase,
}

const E: &[&str] = &["Editor"];
const EF: &[&str] = &["Editor", "FindBar"];
const F: &[&str] = &["FindBar"];
const R: &[&str] = &["FindReplacement"];
const M: &[&str] = &["EditorMenu"];

const fn decl(
    id: &'static str,
    contexts: &'static [&'static str],
    action: EditorAction,
    english: &'static str,
    korean: &'static str,
) -> EditorActionDecl {
    EditorActionDecl {
        id,
        contexts,
        action: EditorKey::Editor(action),
        title: UiPhrase::new(english, korean),
    }
}

const fn menu(
    id: &'static str,
    action: MenuAction,
    english: &'static str,
    korean: &'static str,
) -> EditorActionDecl {
    EditorActionDecl {
        id,
        contexts: M,
        action: EditorKey::Menu(action),
        title: UiPhrase::new(english, korean),
    }
}

use EditorAction as A;
use Motion as Mo;

/// The editor actions in the order of `hbs_keymap.md` 12.1 (left column, then right, row by row).
pub const EDITOR_ACTIONS: [EditorActionDecl; 65] = [
    decl(
        "editor.move.left",
        E,
        A::Move(Mo::Left),
        "Editor: Move left",
        "편집기: 왼쪽으로",
    ),
    decl(
        "editor.select.left",
        E,
        A::Select(Mo::Left),
        "Editor: Select left",
        "편집기: 왼쪽으로 고르기",
    ),
    decl(
        "editor.move.right",
        E,
        A::Move(Mo::Right),
        "Editor: Move right",
        "편집기: 오른쪽으로",
    ),
    decl(
        "editor.select.right",
        E,
        A::Select(Mo::Right),
        "Editor: Select right",
        "편집기: 오른쪽으로 고르기",
    ),
    decl(
        "editor.move.up",
        E,
        A::Move(Mo::Up),
        "Editor: Move up",
        "편집기: 위로",
    ),
    decl(
        "editor.select.up",
        E,
        A::Select(Mo::Up),
        "Editor: Select up",
        "편집기: 위로 고르기",
    ),
    decl(
        "editor.move.down",
        E,
        A::Move(Mo::Down),
        "Editor: Move down",
        "편집기: 아래로",
    ),
    decl(
        "editor.select.down",
        E,
        A::Select(Mo::Down),
        "Editor: Select down",
        "편집기: 아래로 고르기",
    ),
    decl(
        "editor.move.previous_word_start",
        E,
        A::Move(Mo::PreviousWordStart),
        "Editor: Previous word start",
        "편집기: 앞 낱말의 처음",
    ),
    decl(
        "editor.select.previous_word_start",
        E,
        A::Select(Mo::PreviousWordStart),
        "Editor: Select to previous word start",
        "편집기: 앞 낱말의 처음까지 고르기",
    ),
    decl(
        "editor.move.next_word_end",
        E,
        A::Move(Mo::NextWordEnd),
        "Editor: Next word end",
        "편집기: 다음 낱말의 끝",
    ),
    decl(
        "editor.select.next_word_end",
        E,
        A::Select(Mo::NextWordEnd),
        "Editor: Select to next word end",
        "편집기: 다음 낱말의 끝까지 고르기",
    ),
    decl(
        "editor.move.line_start",
        E,
        A::Move(Mo::LineStart),
        "Editor: Line start",
        "편집기: 줄의 처음",
    ),
    decl(
        "editor.select.line_start",
        E,
        A::Select(Mo::LineStart),
        "Editor: Select to line start",
        "편집기: 줄의 처음까지 고르기",
    ),
    decl(
        "editor.move.line_end",
        E,
        A::Move(Mo::LineEnd),
        "Editor: Line end",
        "편집기: 줄의 끝",
    ),
    decl(
        "editor.select.line_end",
        E,
        A::Select(Mo::LineEnd),
        "Editor: Select to line end",
        "편집기: 줄의 끝까지 고르기",
    ),
    decl(
        "editor.move.page_up",
        E,
        A::Move(Mo::PageUp),
        "Editor: Page up",
        "편집기: 한 쪽 위로",
    ),
    decl(
        "editor.select.page_up",
        E,
        A::Select(Mo::PageUp),
        "Editor: Select page up",
        "편집기: 한 쪽 위로 고르기",
    ),
    decl(
        "editor.move.page_down",
        E,
        A::Move(Mo::PageDown),
        "Editor: Page down",
        "편집기: 한 쪽 아래로",
    ),
    decl(
        "editor.select.page_down",
        E,
        A::Select(Mo::PageDown),
        "Editor: Select page down",
        "편집기: 한 쪽 아래로 고르기",
    ),
    decl(
        "editor.move.document_start",
        E,
        A::Move(Mo::DocumentStart),
        "Editor: Document start",
        "편집기: 문서의 처음",
    ),
    decl(
        "editor.select.document_start",
        E,
        A::Select(Mo::DocumentStart),
        "Editor: Select to document start",
        "편집기: 문서의 처음까지 고르기",
    ),
    decl(
        "editor.move.document_end",
        E,
        A::Move(Mo::DocumentEnd),
        "Editor: Document end",
        "편집기: 문서의 끝",
    ),
    decl(
        "editor.select.document_end",
        E,
        A::Select(Mo::DocumentEnd),
        "Editor: Select to document end",
        "편집기: 문서의 끝까지 고르기",
    ),
    decl(
        "editor.select_all",
        E,
        A::SelectAll,
        "Editor: Select all",
        "편집기: 모두 고르기",
    ),
    decl(
        "editor.delete.backward",
        E,
        A::DeleteBackward,
        "Editor: Delete backward",
        "편집기: 앞 글자 지우기",
    ),
    decl(
        "editor.delete.forward",
        E,
        A::DeleteForward,
        "Editor: Delete forward",
        "편집기: 뒤 글자 지우기",
    ),
    decl(
        "editor.delete.previous_word_start",
        E,
        A::DeleteToPreviousWordStart,
        "Editor: Delete to previous word start",
        "편집기: 앞 낱말의 처음까지 지우기",
    ),
    decl(
        "editor.delete.next_word_end",
        E,
        A::DeleteToNextWordEnd,
        "Editor: Delete to next word end",
        "편집기: 다음 낱말의 끝까지 지우기",
    ),
    decl(
        "editor.newline",
        E,
        A::InsertLineBreak,
        "Editor: New line",
        "편집기: 줄 바꾸기",
    ),
    decl("editor.tab", E, A::Tab, "Editor: Tab", "편집기: 탭"),
    decl(
        "editor.backtab",
        E,
        A::Backtab,
        "Editor: Backtab",
        "편집기: 뒤로 탭",
    ),
    decl(
        "editor.indent",
        E,
        A::Indent,
        "Editor: Indent",
        "편집기: 들여쓰기",
    ),
    decl(
        "editor.outdent",
        E,
        A::Outdent,
        "Editor: Outdent",
        "편집기: 내어쓰기",
    ),
    decl(
        "editor.toggle_comment",
        E,
        A::ToggleComment,
        "Editor: Toggle comment",
        "편집기: 주석 켜고 끄기",
    ),
    decl(
        "editor.lines.move_up",
        E,
        A::MoveLinesUp,
        "Editor: Move lines up",
        "편집기: 줄을 위로 옮기기",
    ),
    decl(
        "editor.lines.move_down",
        E,
        A::MoveLinesDown,
        "Editor: Move lines down",
        "편집기: 줄을 아래로 옮기기",
    ),
    decl(
        "editor.lines.duplicate_up",
        E,
        A::DuplicateLinesUp,
        "Editor: Duplicate lines up",
        "편집기: 줄을 위로 복제",
    ),
    decl(
        "editor.lines.duplicate_down",
        E,
        A::DuplicateLinesDown,
        "Editor: Duplicate lines down",
        "편집기: 줄을 아래로 복제",
    ),
    decl("editor.cut", E, A::Cut, "Editor: Cut", "편집기: 잘라내기"),
    decl("editor.copy", E, A::Copy, "Editor: Copy", "편집기: 복사"),
    decl(
        "editor.paste",
        E,
        A::Paste,
        "Editor: Paste",
        "편집기: 붙여넣기",
    ),
    decl(
        "editor.undo",
        E,
        A::Undo,
        "Editor: Undo",
        "편집기: 실행 취소",
    ),
    decl(
        "editor.redo",
        E,
        A::Redo,
        "Editor: Redo",
        "편집기: 다시 실행",
    ),
    decl(
        "editor.find.open",
        EF,
        A::OpenFind,
        "Editor: Find",
        "편집기: 찾기",
    ),
    decl(
        "editor.find.open_replace",
        E,
        A::OpenReplace,
        "Editor: Replace",
        "편집기: 바꾸기",
    ),
    decl(
        "editor.find.toggle_replace",
        F,
        A::ToggleReplace,
        "Find: Toggle replace",
        "찾기: 바꾸기 열고 닫기",
    ),
    decl(
        "editor.find.next",
        &["Editor", "FindBar", "FindQuery"],
        A::FindNext,
        "Find: Next match",
        "찾기: 다음 찾기",
    ),
    decl(
        "editor.find.previous",
        EF,
        A::FindPrevious,
        "Find: Previous match",
        "찾기: 이전 찾기",
    ),
    decl(
        "editor.find.toggle_case",
        EF,
        A::ToggleFindCase,
        "Find: Toggle case",
        "찾기: 대소문자 구분 켜고 끄기",
    ),
    decl(
        "editor.find.replace",
        R,
        A::ReplaceActive,
        "Find: Replace",
        "찾기: 바꾸기",
    ),
    decl(
        "editor.find.replace_all",
        R,
        A::ReplaceAll,
        "Find: Replace all",
        "찾기: 모두 바꾸기",
    ),
    decl(
        "editor.find.focus_text",
        F,
        A::FocusText,
        "Find: Back to text",
        "찾기: 글로 돌아가기",
    ),
    decl(
        "editor.find.close",
        EF,
        A::CloseFind,
        "Find: Close",
        "찾기: 닫기",
    ),
    decl(
        "editor.completions.show",
        E,
        A::ShowCompletions,
        "Editor: Show completions",
        "편집기: 완성 보이기",
    ),
    decl(
        "editor.quick_fixes.show",
        E,
        A::ShowQuickFixes,
        "Editor: Quick fix",
        "편집기: 빠른 수정",
    ),
    decl(
        "editor.diagnostic.next",
        E,
        A::NextDiagnostic,
        "Editor: Next diagnostic",
        "편집기: 다음 진단",
    ),
    decl(
        "editor.diagnostic.previous",
        E,
        A::PreviousDiagnostic,
        "Editor: Previous diagnostic",
        "편집기: 이전 진단",
    ),
    decl(
        "editor.context_menu.open",
        E,
        A::OpenContextMenu,
        "Editor: Context menu",
        "편집기: 문맥 메뉴",
    ),
    menu(
        "editor.menu.next",
        MenuAction::Next,
        "Menu: Next item",
        "메뉴: 다음 항목",
    ),
    menu(
        "editor.menu.previous",
        MenuAction::Previous,
        "Menu: Previous item",
        "메뉴: 이전 항목",
    ),
    menu(
        "editor.menu.first",
        MenuAction::First,
        "Menu: First item",
        "메뉴: 첫 항목",
    ),
    menu(
        "editor.menu.last",
        MenuAction::Last,
        "Menu: Last item",
        "메뉴: 마지막 항목",
    ),
    menu(
        "editor.menu.accept",
        MenuAction::Accept,
        "Menu: Accept",
        "메뉴: 고르기",
    ),
    menu(
        "editor.menu.dismiss",
        MenuAction::Dismiss,
        "Menu: Dismiss",
        "메뉴: 닫기",
    ),
];

/// The id of the editor action `action`; `None` for an action no id names.
pub fn editor_action_id(action: EditorKey) -> Option<&'static str> {
    EDITOR_ACTIONS
        .iter()
        .find(|decl| decl.action == action)
        .map(|decl| decl.id)
}

/// One default binding of the editor: keys as the kit's tables write them, the action's id and
/// the context name (`hbs_keymap.md` 4 and 12.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorDefault {
    pub keys: &'static str,
    pub id: &'static str,
    pub context: &'static str,
}

/// The editor's default bindings (`hbs_keymap.md` 12.3): key table 1 in `Editor`, key table 2 in
/// `FindQuery` (`enter` of the query field), `FindReplacement` (`enter` and `ctrl-enter` of the
/// replacement field) and `FindBar` (the rows of either field), the completion menu's keys in
/// `EditorMenu`, the language keys and the context menu's in `Editor`, then the chord
/// [`TOGGLE_COMMENT_CHORD`] in `Editor`. A row whose action has no id is left out; the tables'
/// copy tests and the assembly's hand copy see that none is.
pub fn editor_default_rows() -> Vec<EditorDefault> {
    let editor = |keys: &'static str, action: EditorAction, context: &'static str| {
        editor_action_id(EditorKey::Editor(action)).map(|id| EditorDefault { keys, id, context })
    };
    let mut rows: Vec<EditorDefault> = EDITOR_KEYMAP
        .iter()
        .filter_map(|&(keys, action)| editor(keys, action, "Editor"))
        .collect();
    rows.extend(FIND_BAR_KEYMAP.iter().filter_map(|&(keys, field, action)| {
        let context = match (keys, field) {
            ("enter", Some(FindField::Query)) => "FindQuery",
            (_, Some(FindField::Replacement)) => "FindReplacement",
            _ => "FindBar",
        };
        editor(keys, action, context)
    }));
    rows.extend(COMPLETION_KEYMAP.iter().filter_map(|&(keys, action)| {
        editor_action_id(EditorKey::Menu(action)).map(|id| EditorDefault {
            keys,
            id,
            context: "EditorMenu",
        })
    }));
    rows.extend(
        LANGUAGE_KEYMAP
            .iter()
            .chain(CONTEXT_MENU_KEYMAP.iter())
            .filter_map(|&(keys, action)| editor(keys, action, "Editor")),
    );
    rows.extend(editor(
        TOGGLE_COMMENT_CHORD,
        EditorAction::ToggleComment,
        "Editor",
    ));
    rows
}

/// The gpui binding of the editor action `id` for `keys` where the gpui context `predicate` is
/// active (`hbs_ui.md` KEY-C 3): the action [`RunEditorAction`] of `id`, for any keys gpui
/// reads. `None` for an id no editor action has, a predicate that is not the one of a context the
/// action declares (its handler would not reach there), and keys or a predicate gpui does not
/// read.
pub fn editor_key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let decl = EDITOR_ACTIONS.iter().find(|decl| decl.id == id)?;
    let declared = decl.contexts.iter().any(|name| {
        EDITOR_KEY_CONTEXTS
            .iter()
            .any(|(context, shown)| context == name && *shown == predicate)
    });
    if !declared {
        return None;
    }
    let context = KeyBindingContextPredicate::parse(predicate).ok()?;
    let action = Box::new(RunEditorAction {
        action: decl.action,
    });
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}

/// The gpui bindings of [`editor_default_rows`], in that order, each in its context's predicate:
/// what the assembly registers for the editor when no key file changes it. The kit's shorthand
/// [`crate::install_text_input_keymap`] binds them for the kit's tests and gallery.
pub fn editor_default_bindings(cx: &App) -> Vec<KeyBinding> {
    editor_default_rows()
        .into_iter()
        .filter_map(|row| {
            let predicate = EDITOR_KEY_CONTEXTS
                .iter()
                .find(|(name, _)| *name == row.context)
                .map(|(_, predicate)| *predicate)?;
            editor_key_binding(row.id, row.keys, predicate, cx)
        })
        .collect()
}

/// The keys the menus of the editor show beside an action, as the assembly gives them from the
/// registered table (`hbs_keymap.md` 9.3): by action id, the label of the key a menu row shows.
struct ShownEditorKeys(HashMap<&'static str, SharedString>);

impl Global for ShownEditorKeys {}

/// Gives the kit the keys of the editor actions as the registered table shows them
/// (`hbs_keymap.md` 9.3; package KEY-G3): `(id, label)`, the label as [`crate::key_label`]
/// writes it. The assembly calls it each time a table is registered; it replaces what was given
/// before, so an action left out shows no key. The context menu's clipboard items read it.
pub fn set_shown_editor_keys(
    cx: &mut App,
    keys: impl IntoIterator<Item = (&'static str, SharedString)>,
) {
    cx.set_global(ShownEditorKeys(keys.into_iter().collect()));
}

/// The key a menu row shows beside the editor action `action`: what the assembly gave last. None
/// when it gave none for it, or nothing yet (the kit then knows no registered key to show).
pub(crate) fn shown_editor_key(action: EditorKey, cx: &App) -> Option<SharedString> {
    let id = editor_action_id(action)?;
    cx.try_global::<ShownEditorKeys>()?.0.get(id).cloned()
}
