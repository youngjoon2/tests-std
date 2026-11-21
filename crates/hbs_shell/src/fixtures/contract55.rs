//! The hand-written values of contract 55 (S3-CGa row a0; G plan 4.2, 5.1; appendix V 1.1):
//! the sixteen rows of `KEYMAP` with their evidence, and the ids of the four registrant's
//! commands the new keys run.
//!
//! Written by hand from G plan OD-13 and OD-14, `ux.md` 7.1, the key table of reference 2.11
//! and the table "Windows 기본 키" of reference 19.5, not copied from the product constants. A
//! wave package can change the constants but not these copies, so a silent change of a key or
//! an id fails the copy tests; the evidence tests read the reference and `ux.md`.

use super::{Evidence, expected_keymap};
use crate::ShellAction;

/// The four rows of contract 55, in the order they follow the keys of stage 2.
fn stage3_rows() -> [(&'static str, ShellAction, Evidence); 4] {
    let debugger = |action, context, line| Evidence::ZedDebuggerTable {
        section: "2.11",
        action,
        context,
        line,
    };
    [
        // Reference 2.11: `debugger::Start`, 항상, keymap line 35. Reference 20.6 gives the
        // same binding without a context ([키맵], line 35).
        (
            "f4",
            ShellAction::RunStart,
            debugger("debugger::Start", "항상", "35"),
        ),
        (
            "shift-f5",
            ShellAction::RunStop,
            debugger("debugger::Stop", "세션 중에만", "1174"),
        ),
        (
            "ctrl-shift-f5",
            ShellAction::RunRerun,
            debugger("debugger::RerunSession", "세션 중", "1175"),
        ),
        // Reference 19.5: the keymap's binding (line 698 [키맵]); reference 13.7 gives the same
        // key from the documentation site with its context unconfirmed ([W]).
        (
            "ctrl-shift-m",
            ShellAction::ShowProblems,
            Evidence::Zed {
                section: "19.5",
                action: "diagnostics::Deploy",
                context: "Workspace",
            },
        ),
    ]
}

/// The sixteen rows of `KEYMAP` in order, with their evidence: the twelve of stage 2
/// (`expected_keymap`) unchanged, then start (`f4`), stop (`shift-f5`), the last run again
/// (`ctrl-shift-f5`) and the problems (`ctrl-shift-m`).
pub fn expected_keymap_stage3() -> Vec<(&'static str, ShellAction, Evidence)> {
    let mut rows = expected_keymap();
    rows.extend(stage3_rows());
    rows
}

/// The ids of the registrant's commands the four keys of contract 55 run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract55Strings {
    /// The command `f4` runs: start a run through the run settings screen.
    pub run_start: &'static str,
    /// The command `shift-f5` runs: stop the run.
    pub run_stop: &'static str,
    /// The command `ctrl-shift-f5` runs: the last run again.
    pub run_rerun: &'static str,
    /// The command `ctrl-shift-m` runs: show the problems.
    pub problems_show: &'static str,
}

pub fn expected_contract55_strings() -> Contract55Strings {
    Contract55Strings {
        run_start: "shell.run.start",
        run_stop: "shell.run.stop",
        run_rerun: "shell.run.rerun",
        problems_show: "shell.problems.show",
    }
}
