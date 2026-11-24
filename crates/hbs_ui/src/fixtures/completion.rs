//! The hand-written copy of `COMPLETION_KEYMAP`, each row with its evidence: a row of the
//! reference's completion section or our own key (S2-CG plan 5.4, G-3; written by S2-CGa
//! row 1).
//!
//! Also the copy of `LANGUAGE_KEYMAP` (the keys of the four language actions, `hbs_ui.md`
//! 28.6) with its evidence, and of the fixed strings and bounds of contract 28's kit share.
//! Written by hand from `hbs_ui.md` 28, `ux.md` 3 and 4.8, and the reference's tables 12.6 and
//! 13.7, not copied from the product constants. A wave package can change the product
//! constants but not these copies, so a silent change of a key, a word or a bound fails the
//! copy test; the evidence test reads the reference and fails when a row that names a Zed row
//! is not in that table with its key, action, context and source mark.
use crate::editor::{EditorAction, MenuAction};

/// Where a row of the two key tables of contract 28 comes from. The reference's tables 12.6
/// and 13.7 have the columns 묶음(절), 동작, 키, 문맥, 출처: their keys were read from the
/// documentation site, and the 출처 cell says how sure each key is ([키맵], [W], [사이트 표기],
/// [OS 없음]; reference 12.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteEvidence {
    /// A row of the reference table `table` (`"12.6"` or `"13.7"`) that has this key: the
    /// 동작 cell's first code span (or the whole cell when it has none), the 문맥 cell's code
    /// span (or the whole cell, `확인하지 못함`), and the mark its 출처 cell carries.
    Zed {
        table: &'static str,
        action: &'static str,
        context: &'static str,
        mark: &'static str,
    },
    /// Our own key (decision 6 of S2-CG, G-12): the reference row whose 동작 cell is `gap` has
    /// no key (`확인하지 못함`), so the documentation site gives none to follow.
    Ours {
        table: &'static str,
        gap: &'static str,
    },
}

/// One row of `COMPLETION_KEYMAP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuKeyRow {
    pub key: &'static str,
    pub action: MenuAction,
    pub evidence: SiteEvidence,
}

/// One row of `LANGUAGE_KEYMAP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LanguageKeyRow {
    pub key: &'static str,
    pub action: EditorAction,
    pub evidence: SiteEvidence,
}

/// The fixed strings and the bounds of contract 28's kit share (`hbs_ui.md` 28.1, 28.3, 28.6;
/// `ux.md` 4.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract28Strings {
    /// The last line of a menu that left items out, `[English, Korean]`.
    pub menu_left_out: [&'static str; 2],
    /// The word before the label of a stale mark in the strip (`ux.md` 3, "신선도"),
    /// `[English, Korean]`.
    pub mark_stale_label: [&'static str; 2],
    /// `(more, [English, Korean])`: the words after the last shown line of a longer message.
    pub more_lines: Vec<(usize, [&'static str; 2])>,
    pub decoration_spans_max: usize,
    pub decoration_pending_edits_max: usize,
    pub mark_message_lines_max: usize,
    pub menu_items_max: usize,
}

const MENU_CONTEXT: &str = "Editor && (showing_code_actions || showing_completions)";
const KEYMAP: &str = "[키맵]";
const UNCONFIRMED: &str = "확인하지 못함";

fn menu(key: &'static str, action: MenuAction, zed: &'static str) -> MenuKeyRow {
    MenuKeyRow {
        key,
        action,
        evidence: SiteEvidence::Zed {
            table: "12.6",
            action: zed,
            context: MENU_CONTEXT,
            mark: KEYMAP,
        },
    }
}

/// `COMPLETION_KEYMAP` in its order: 7 rows (`hbs_ui.md` 28.6).
pub fn expected_completion_keymap() -> Vec<MenuKeyRow> {
    use MenuAction as M;
    vec![
        menu("up", M::Previous, "editor::ContextMenuPrevious"),
        menu("down", M::Next, "editor::ContextMenuNext"),
        // The keymap binds `pageup` and `pagedown` to the first and the last item, not to a
        // page (reference 12.4, 12.6).
        menu("pageup", M::First, "editor::ContextMenuFirst"),
        menu("pagedown", M::Last, "editor::ContextMenuLast"),
        MenuKeyRow {
            key: "enter",
            action: M::Accept,
            evidence: SiteEvidence::Zed {
                table: "12.6",
                action: "editor::ConfirmCompletion",
                context: "Editor && showing_completions",
                mark: KEYMAP,
            },
        },
        // The keymap's `tab` row names `editor::ComposeCompletion`, whose effect the reference
        // could not confirm; the documentation's text says `tab` accepts (reference 12.5).
        MenuKeyRow {
            key: "tab",
            action: M::Accept,
            evidence: SiteEvidence::Zed {
                table: "12.6",
                action: "제안 받기(그 글은 동작 이름을 적지 않는다)",
                context: UNCONFIRMED,
                mark: "[사이트 표기]",
            },
        },
        MenuKeyRow {
            key: "escape",
            action: M::Dismiss,
            evidence: SiteEvidence::Ours {
                table: "12.6",
                gap: "완성 메뉴 닫기",
            },
        },
    ]
}

/// `LANGUAGE_KEYMAP` in its order: 4 rows (`hbs_ui.md` 28.6).
pub fn expected_language_keymap() -> Vec<LanguageKeyRow> {
    use EditorAction as A;
    vec![
        LanguageKeyRow {
            key: "ctrl-space",
            action: A::ShowCompletions,
            evidence: SiteEvidence::Zed {
                table: "12.6",
                action: "editor::ShowCompletions",
                context: UNCONFIRMED,
                mark: "[OS 없음]",
            },
        },
        LanguageKeyRow {
            key: "ctrl-.",
            action: A::ShowQuickFixes,
            evidence: SiteEvidence::Zed {
                table: "13.7",
                action: "editor::ToggleCodeActions",
                context: UNCONFIRMED,
                mark: "[OS 없음]",
            },
        },
        LanguageKeyRow {
            key: "f8",
            action: A::NextDiagnostic,
            evidence: SiteEvidence::Ours {
                table: "13.7",
                gap: "editor::GoToDiagnostic",
            },
        },
        LanguageKeyRow {
            key: "shift-f8",
            action: A::PreviousDiagnostic,
            evidence: SiteEvidence::Ours {
                table: "13.7",
                gap: "editor::GoToPreviousDiagnostic",
            },
        },
    ]
}

/// The strings and bounds of `hbs_ui.md` 28 (`ux.md` 4.8 gives 200 items, 4 lines and 256
/// edits; the span bound is ours).
pub fn expected_contract28_strings() -> Contract28Strings {
    Contract28Strings {
        menu_left_out: ["More", "더 있음"],
        mark_stale_label: ["Stale", "낡음"],
        more_lines: vec![
            (1, ["1 more line", "외 1줄"]),
            (3, ["3 more lines", "외 3줄"]),
            (12, ["12 more lines", "외 12줄"]),
        ],
        decoration_spans_max: 1_048_576,
        decoration_pending_edits_max: 256,
        mark_message_lines_max: 4,
        menu_items_max: 200,
    }
}
