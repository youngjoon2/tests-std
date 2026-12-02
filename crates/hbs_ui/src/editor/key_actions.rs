//! The editor's actions by their ids (`hbs_keymap.md` 12.1; contract change KEY-C, `hbs_ui.md`
//! KEY-C 3) and what package KEY-G1 registers of them.
//!
//! Every action of the two key tables, the completion menu, the language keys and the context
//! menu has an id, the contexts its handler reaches (the names of `hbs_keymap.md` 4, written as
//! text: the kit knows no other `hbs_*` crate) and a title. The defaults are the rows of the
//! kit's own tables ([`EDITOR_KEYMAP`], [`FIND_BAR_KEYMAP`], [`COMPLETION_KEYMAP`],
//! [`LANGUAGE_KEYMAP`], [`CONTEXT_MENU_KEYMAP`]) and the chord [`TOGGLE_COMMENT_CHORD`].
//!
//! Until package KEY-G3 the widget takes those rows through its own tables (`text_key_down`,
//! `bar_key_down`), not through gpui bindings. So [`editor_key_binding`] builds, for a row of
//! the tables, the `NoAction` binding in its context that hands the key to the widget (as the
//! kit's protection does), and for the one action the widget also takes as a gpui action,
//! `editor.toggle_comment`, the binding of [`ToggleComment`] for any keys: that is how the chord
//! runs. Any other keys for an editor action cannot be built yet (`None`), and the assembly then
//! refuses the table (`hbstudio.md` KEY-C 2.1).
use super::{
    COMPLETION_KEYMAP, CONTEXT_MENU_KEYMAP, EDITOR_KEYMAP, EditorAction, FIND_BAR_KEYMAP,
    FindField, LANGUAGE_KEYMAP, MenuAction, Motion,
};
use crate::UiPhrase;
use gpui::{App, KeyBinding, KeyBindingContextPredicate, NoAction, actions};

actions!(hbs_editor, [ToggleComment]);

/// The second key of the comment toggle, a chord of the default table (`hbs_keymap.md` 12.4).
pub const TOGGLE_COMMENT_CHORD: &str = "ctrl-k ctrl-c";
/// The id of the comment toggle, the one editor action bound as a gpui action before KEY-G3.
pub const TOGGLE_COMMENT_ID: &str = "editor.toggle_comment";

/// The editor's key contexts: the name of `hbs_keymap.md` 4 and the gpui context predicate it
/// becomes. `EditorMenu` and the three find contexts are set on the elements by KEY-G3; until
/// then a binding in them is never active.
pub const EDITOR_KEY_CONTEXTS: [(&str, &str); 5] = [
    ("Editor", "HbsEditor"),
    ("EditorMenu", "HbsEditor && menu"),
    ("FindBar", "HbsFindBar"),
    ("FindQuery", "HbsFindQuery"),
    ("FindReplacement", "HbsFindReplacement"),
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
    rows.push(EditorDefault {
        keys: TOGGLE_COMMENT_CHORD,
        id: TOGGLE_COMMENT_ID,
        context: "Editor",
    });
    rows
}

/// The gpui binding of the editor action `id` for `keys` where the gpui context `predicate` is
/// active (`hbs_ui.md` KEY-C 3, KEY-G1's part). A row of the widget's own tables in its context
/// is the `NoAction` binding that hands the key to the widget (it takes the key there whatever is
/// registered, until KEY-G3); the comment toggle's other keys (the chord, a key file's keys) are
/// the action [`ToggleComment`]; any other keys are `None`, as are keys or a predicate gpui does
/// not read.
pub fn editor_key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let context = KeyBindingContextPredicate::parse(predicate).ok()?;
    let in_table = editor_default_rows().iter().any(|row| {
        row.id == id
            && row.keys == keys
            && row.keys != TOGGLE_COMMENT_CHORD
            && EDITOR_KEY_CONTEXTS
                .iter()
                .any(|(name, shown)| *name == row.context && *shown == predicate)
    });
    let action: Box<dyn gpui::Action> = if in_table {
        Box::new(NoAction {})
    } else if id == TOGGLE_COMMENT_ID {
        Box::new(ToggleComment)
    } else {
        return None;
    };
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}
