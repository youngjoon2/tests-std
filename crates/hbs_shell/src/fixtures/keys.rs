//! The hand-written copy of the first twelve rows of `KEYMAP`, the keys of stage 2, each row
//! with its evidence (S1-CG plan G-3, 3.6; S2-CG plan 6.4 for the last two rows). The four
//! rows of contract 55 follow them in `contract55.rs` (`expected_keymap_stage3`).
//!
//! Written by hand from S1-CG plan 3.6, S2-CG plan 6.2, `ux.md` 7.1 and the reference's tables
//! 3.2, 9.9 and 10.7, not copied from the product constant. A wave package can change the constant but not this
//! copy, so a silent change of a key fails the copy test; the evidence test reads the
//! reference and `ux.md` and fails when a row is not where its evidence says.

use crate::ShellAction;

/// Where a key row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// A row of the table "Windows 기본 키" of reference section `section` (`9.9` or
    /// `10.7`; from contract 55 also `19.5`) that binds the key to `action` (the first code
    /// span of its action cell, arguments left out) in `context` (the code span of its context
    /// cell).
    Zed {
        section: &'static str,
        action: &'static str,
        context: &'static str,
    },
    /// A row of the key table under the reference's heading `heading` (section `section`)
    /// whose columns are 키, 동작 and 출처, and which is not a "Windows 기본 키" table: the
    /// table of 3.2 (설정 화면과 키맵 편집기). It names no action and no context: `does` is
    /// its 동작 cell as written and `source` the code span of its 출처 cell (contract 48).
    ZedKeyTable {
        section: &'static str,
        heading: &'static str,
        does: &'static str,
        source: &'static str,
    },
    /// A row of the key table of reference section `section` (the debugger, 2.11), whose
    /// columns are 키, 동작, 문맥(언제 동작하는가) and 줄 and which is not a "Windows 기본 키"
    /// table (contract 55): its key cell is the key in the reference's notation (`Shift-F5`),
    /// `action` the code span of its action cell, `context` its context cell as written (when
    /// the key works, in words, not a keymap context) and `line` its line cell (the lines of
    /// the pinned keymap).
    ZedDebuggerTable {
        section: &'static str,
        action: &'static str,
        context: &'static str,
        line: &'static str,
    },
    /// A key of contract 4 that the reference does not give; `ux.md` 7.1 names
    /// `hbs_shell.md` as its source.
    Ours,
}

const fn zed(
    key: &'static str,
    action: ShellAction,
    section: &'static str,
    zed: &'static str,
    context: &'static str,
) -> (&'static str, ShellAction, Evidence) {
    (
        key,
        action,
        Evidence::Zed {
            section,
            action: zed,
            context,
        },
    )
}

/// The first twelve rows of `KEYMAP` in order, the keys of stage 2, with their evidence. The tab keys follow the
/// `Workspace` binding where the reference has one (`ctrl-w` and `ctrl-f4` are bound in
/// `Pane` and in `Workspace`); next and previous tab are bound in `Pane` only. Contract 48
/// adds the file finder (`file_finder::Toggle` in `Workspace`, reference 9.9; its second key
/// `ctrl-e` is not taken) and the settings window (the key table of reference 3.2).
pub fn expected_keymap() -> Vec<(&'static str, ShellAction, Evidence)> {
    vec![
        ("ctrl-alt-right", ShellAction::NextRegion, Evidence::Ours),
        ("ctrl-alt-left", ShellAction::PreviousRegion, Evidence::Ours),
        ("ctrl-alt-m", ShellAction::OpenMenu, Evidence::Ours),
        zed(
            "ctrl-shift-p",
            ShellAction::TogglePalette,
            "10.7",
            "command_palette::Toggle",
            "Workspace",
        ),
        zed(
            "f1",
            ShellAction::TogglePalette,
            "10.7",
            "command_palette::Toggle",
            "Workspace",
        ),
        zed(
            "ctrl-s",
            ShellAction::SaveTab,
            "9.9",
            "workspace::Save",
            "Workspace",
        ),
        zed(
            "ctrl-w",
            ShellAction::CloseTab,
            "9.9",
            "pane::CloseActiveItem",
            "Workspace",
        ),
        zed(
            "ctrl-f4",
            ShellAction::CloseTab,
            "9.9",
            "pane::CloseActiveItem",
            "Workspace",
        ),
        zed(
            "ctrl-pagedown",
            ShellAction::NextTab,
            "9.9",
            "pane::ActivateNextItem",
            "Pane",
        ),
        zed(
            "ctrl-pageup",
            ShellAction::PreviousTab,
            "9.9",
            "pane::ActivatePreviousItem",
            "Pane",
        ),
        zed(
            "ctrl-p",
            ShellAction::ToggleFileFinder,
            "9.9",
            "file_finder::Toggle",
            "Workspace",
        ),
        (
            "ctrl-,",
            ShellAction::OpenSettings,
            Evidence::ZedKeyTable {
                section: "3.2",
                heading: "### 3.2 설정 화면과 키맵 편집기",
                does: "설정 창",
                source: "Z:assets/keymaps/default-windows.json:1536",
            },
        ),
    ]
}
