//! The hand-written copy of `KEYMAP`, each row with its evidence (S1-CG plan G-3, 3.6).
//!
//! Written by hand from plan 3.6, `ux.md` 7.1 and the reference's tables 9.9 and 10.7, not
//! copied from the product constant. A wave package can change the constant but not this
//! copy, so a silent change of a key fails the copy test; the evidence test reads the
//! reference and `ux.md` and fails when a row is not where its evidence says.

use crate::ShellAction;

/// Where a key row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// A row of the table "Windows 기본 키" of reference section `section` (`9.9` or
    /// `10.7`) that binds the key to `action` (the first code span of its action cell,
    /// arguments left out) in `context` (the code span of its context cell).
    Zed {
        section: &'static str,
        action: &'static str,
        context: &'static str,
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

/// The ten rows of `KEYMAP` in order, with their evidence. The tab keys follow the
/// `Workspace` binding where the reference has one (`ctrl-w` and `ctrl-f4` are bound in
/// `Pane` and in `Workspace`); next and previous tab are bound in `Pane` only.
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
    ]
}
