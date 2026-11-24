//! The hand-written copies of the editor and find-bar key tables and of the editor strings,
//! each key row with its evidence (S1-CG plan G-3, 4.1).
//!
//! Written by hand from plan 3.1 (key tables 1 and 2), `ux.md` 4.1 and 4.4, and the
//! reference's table 8.12, not copied from the product constants. A wave package can change
//! the product constants but not these copies, so a silent change of a key or a word fails
//! the copy test; the evidence test reads the reference and fails when a row that names a Zed
//! binding is not in that table with its key, action and context.
use super::Evidence;
use crate::editor::{EditorAction, FindField, Motion};

/// One row of `EDITOR_KEYMAP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyRow {
    pub key: &'static str,
    pub action: EditorAction,
    pub evidence: Evidence,
}

/// One row of `FIND_BAR_KEYMAP`. `field: None` means either field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindBarKeyRow {
    pub key: &'static str,
    pub field: Option<FindField>,
    pub action: EditorAction,
    pub evidence: Evidence,
}

/// The fixed strings of the editor (`ux.md` 4.4), with examples of the match count. Each is
/// `[English, Korean]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorStrings {
    pub query_placeholder: [&'static str; 2],
    pub replacement_placeholder: [&'static str; 2],
    pub searching: [&'static str; 2],
    pub no_match: [&'static str; 2],
    pub previous_tooltip: [&'static str; 2],
    pub next_tooltip: [&'static str; 2],
    pub case_tooltip: [&'static str; 2],
    pub close_tooltip: [&'static str; 2],
    pub replace_button: [&'static str; 2],
    pub replace_all_button: [&'static str; 2],
    pub unavailable_no_query: [&'static str; 2],
    pub unavailable_searching: [&'static str; 2],
    pub unavailable_no_match: [&'static str; 2],
    /// `(active, total, complete, [English, Korean])`: the status text of a match count.
    pub counts: Vec<(usize, usize, bool, [&'static str; 2])>,
}

const EDITOR: &str = "Editor";
const EDITOR_FULL: &str = "Editor && mode == full";
const SEARCH_BAR: &str = "BufferSearchBar";
const SEARCH_BAR_REPLACE: &str = "BufferSearchBar && in_replace > Editor";
const PANE: &str = "Pane";

fn zed(
    key: &'static str,
    action: EditorAction,
    zed: &'static str,
    context: &'static str,
) -> KeyRow {
    KeyRow {
        key,
        action,
        evidence: Evidence::Zed {
            action: zed,
            context: Some(context),
        },
    }
}

fn editor(key: &'static str, action: EditorAction, zed_action: &'static str) -> KeyRow {
    zed(key, action, zed_action, EDITOR)
}

/// Key table 1 of plan 3.1, in its order: 56 rows.
pub fn expected_editor_keymap() -> Vec<KeyRow> {
    use EditorAction as A;
    use Motion as M;
    vec![
        editor("left", A::Move(M::Left), "editor::MoveLeft"),
        editor("right", A::Move(M::Right), "editor::MoveRight"),
        editor("up", A::Move(M::Up), "editor::MoveUp"),
        editor("down", A::Move(M::Down), "editor::MoveDown"),
        editor(
            "ctrl-left",
            A::Move(M::PreviousWordStart),
            "editor::MoveToPreviousWordStart",
        ),
        editor(
            "ctrl-right",
            A::Move(M::NextWordEnd),
            "editor::MoveToNextWordEnd",
        ),
        editor(
            "home",
            A::Move(M::LineStart),
            "editor::MoveToBeginningOfLine",
        ),
        editor("end", A::Move(M::LineEnd), "editor::MoveToEndOfLine"),
        editor("pageup", A::Move(M::PageUp), "editor::MovePageUp"),
        editor("pagedown", A::Move(M::PageDown), "editor::MovePageDown"),
        editor(
            "ctrl-home",
            A::Move(M::DocumentStart),
            "editor::MoveToBeginning",
        ),
        editor("ctrl-end", A::Move(M::DocumentEnd), "editor::MoveToEnd"),
        editor("shift-left", A::Select(M::Left), "editor::SelectLeft"),
        editor("shift-right", A::Select(M::Right), "editor::SelectRight"),
        editor("shift-up", A::Select(M::Up), "editor::SelectUp"),
        editor("shift-down", A::Select(M::Down), "editor::SelectDown"),
        editor(
            "ctrl-shift-left",
            A::Select(M::PreviousWordStart),
            "editor::SelectToPreviousWordStart",
        ),
        editor(
            "ctrl-shift-right",
            A::Select(M::NextWordEnd),
            "editor::SelectToNextWordEnd",
        ),
        editor(
            "shift-home",
            A::Select(M::LineStart),
            "editor::SelectToBeginningOfLine",
        ),
        editor(
            "shift-end",
            A::Select(M::LineEnd),
            "editor::SelectToEndOfLine",
        ),
        editor("shift-pageup", A::Select(M::PageUp), "editor::SelectPageUp"),
        editor(
            "shift-pagedown",
            A::Select(M::PageDown),
            "editor::SelectPageDown",
        ),
        editor(
            "ctrl-shift-home",
            A::Select(M::DocumentStart),
            "editor::SelectToBeginning",
        ),
        editor(
            "ctrl-shift-end",
            A::Select(M::DocumentEnd),
            "editor::SelectToEnd",
        ),
        editor("ctrl-a", A::SelectAll, "editor::SelectAll"),
        editor("backspace", A::DeleteBackward, "editor::Backspace"),
        editor("shift-backspace", A::DeleteBackward, "editor::Backspace"),
        editor("delete", A::DeleteForward, "editor::Delete"),
        editor(
            "ctrl-backspace",
            A::DeleteToPreviousWordStart,
            "editor::DeleteToPreviousWordStart",
        ),
        editor(
            "ctrl-delete",
            A::DeleteToNextWordEnd,
            "editor::DeleteToNextWordEnd",
        ),
        zed("enter", A::InsertLineBreak, "editor::Newline", EDITOR_FULL),
        zed(
            "shift-enter",
            A::InsertLineBreak,
            "editor::Newline",
            EDITOR_FULL,
        ),
        editor("tab", A::Tab, "editor::Tab"),
        editor("shift-tab", A::Backtab, "editor::Backtab"),
        editor("ctrl-]", A::Indent, "editor::Indent"),
        editor("ctrl-[", A::Outdent, "editor::Outdent"),
        editor("ctrl-/", A::ToggleComment, "editor::ToggleComments"),
        editor("alt-up", A::MoveLinesUp, "editor::MoveLineUp"),
        editor("alt-down", A::MoveLinesDown, "editor::MoveLineDown"),
        editor(
            "shift-alt-up",
            A::DuplicateLinesUp,
            "editor::DuplicateLineUp",
        ),
        editor(
            "shift-alt-down",
            A::DuplicateLinesDown,
            "editor::DuplicateLineDown",
        ),
        editor("ctrl-x", A::Cut, "editor::Cut"),
        editor("shift-delete", A::Cut, "editor::Cut"),
        editor("ctrl-c", A::Copy, "editor::Copy"),
        editor("ctrl-insert", A::Copy, "editor::Copy"),
        editor("ctrl-v", A::Paste, "editor::Paste"),
        editor("shift-insert", A::Paste, "editor::Paste"),
        editor("ctrl-z", A::Undo, "editor::Undo"),
        editor("ctrl-y", A::Redo, "editor::Redo"),
        editor("ctrl-shift-z", A::Redo, "editor::Redo"),
        zed("ctrl-f", A::OpenFind, "buffer_search::Deploy", EDITOR_FULL),
        zed(
            "ctrl-h",
            A::OpenReplace,
            "buffer_search::DeployReplace",
            EDITOR_FULL,
        ),
        zed("f3", A::FindNext, "search::SelectNextMatch", PANE),
        zed(
            "shift-f3",
            A::FindPrevious,
            "search::SelectPreviousMatch",
            PANE,
        ),
        zed(
            "alt-c",
            A::ToggleFindCase,
            "search::ToggleCaseSensitive",
            PANE,
        ),
        // Zed binds `escape` in `Editor` to `editor::Cancel`; what that cancels is not
        // confirmed (reference 8.2), so closing the bar from the text is ours.
        KeyRow {
            key: "escape",
            action: A::CloseFind,
            evidence: Evidence::Ours,
        },
    ]
}

fn bar(
    key: &'static str,
    field: Option<FindField>,
    action: EditorAction,
    evidence: Evidence,
) -> FindBarKeyRow {
    FindBarKeyRow {
        key,
        field,
        action,
        evidence,
    }
}

fn bar_zed(action: &'static str, context: &'static str) -> Evidence {
    Evidence::Zed {
        action,
        context: Some(context),
    }
}

/// Key table 2 of plan 3.1, in its order: 12 rows.
pub fn expected_find_bar_keymap() -> Vec<FindBarKeyRow> {
    use EditorAction as A;
    let query = Some(FindField::Query);
    let replacement = Some(FindField::Replacement);
    vec![
        bar(
            "enter",
            query,
            A::FindNext,
            bar_zed("search::SelectNextMatch", SEARCH_BAR),
        ),
        bar(
            "enter",
            replacement,
            A::ReplaceActive,
            bar_zed("search::ReplaceNext", SEARCH_BAR_REPLACE),
        ),
        bar(
            "ctrl-enter",
            replacement,
            A::ReplaceAll,
            bar_zed("search::ReplaceAll", SEARCH_BAR_REPLACE),
        ),
        bar(
            "shift-enter",
            None,
            A::FindPrevious,
            bar_zed("search::SelectPreviousMatch", SEARCH_BAR),
        ),
        bar(
            "f3",
            None,
            A::FindNext,
            bar_zed("search::SelectNextMatch", PANE),
        ),
        bar(
            "shift-f3",
            None,
            A::FindPrevious,
            bar_zed("search::SelectPreviousMatch", PANE),
        ),
        bar(
            "alt-c",
            None,
            A::ToggleFindCase,
            bar_zed("search::ToggleCaseSensitive", PANE),
        ),
        bar(
            "ctrl-f",
            None,
            A::OpenFind,
            bar_zed("search::FocusSearch", SEARCH_BAR),
        ),
        bar(
            "ctrl-h",
            None,
            A::ToggleReplace,
            bar_zed("search::ToggleReplace", SEARCH_BAR),
        ),
        bar(
            "tab",
            None,
            A::FocusText,
            bar_zed("buffer_search::FocusEditor", SEARCH_BAR),
        ),
        // `ux.md` 4.4: `shift-tab` in a find field does what `tab` does; ours.
        bar("shift-tab", None, A::FocusText, Evidence::Ours),
        bar(
            "escape",
            None,
            A::CloseFind,
            bar_zed("buffer_search::Dismiss", SEARCH_BAR),
        ),
    ]
}

/// The strings of `ux.md` 4.4, each as `[English, Korean]` (ADR 0037 A).
pub fn expected_editor_strings() -> EditorStrings {
    EditorStrings {
        query_placeholder: ["Find", "찾기"],
        replacement_placeholder: ["Replace", "바꾸기"],
        searching: ["Searching", "찾는 중"],
        no_match: ["No matches", "일치 없음"],
        previous_tooltip: ["Previous match", "이전 일치"],
        next_tooltip: ["Next match", "다음 일치"],
        case_tooltip: ["Match case", "대소문자 구분"],
        close_tooltip: ["Close", "닫기"],
        replace_button: ["Replace", "바꾸기"],
        replace_all_button: ["Replace all", "모두 바꾸기"],
        unavailable_no_query: ["Unavailable (No search text)", "쓸 수 없음(검색어 없음)"],
        unavailable_searching: ["Unavailable (Searching)", "쓸 수 없음(찾는 중)"],
        unavailable_no_match: ["Unavailable (No matches)", "쓸 수 없음(일치 없음)"],
        counts: vec![
            (0, 1, true, ["1/1", "1/1"]),
            (2, 3, true, ["3/3", "3/3"]),
            (0, 10_000, false, ["1/10000 or more", "1/10000 이상"]),
            (41, 10_000, false, ["42/10000 or more", "42/10000 이상"]),
        ],
    }
}
