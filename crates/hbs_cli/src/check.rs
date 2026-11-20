//! `hbs check` and `hbs plan` (contract 50, `hbs_cli.md` 20.5 and 20.6).
//!
//! Stage stubs of the contract row (plan C-1, `hbs_cli.md` 20.11): each says that this build
//! does not do the command yet and returns [`CliError::NotInThisStage`]. Nothing is read and
//! nothing is written to the output. S2-N16a writes the bodies with the loader of 20.4, and
//! makes `check` and `plan` commands of `parse_args` (20.3).

use std::io::Write;

use crate::command::{CheckRequest, PlanRequest};
use crate::error::CliError;
use crate::install::Install;
use crate::text::{self, say};

/// The spelling of `hbs check` in the stage stub.
const CHECK: &str = "check";

/// The spelling of `hbs plan` in the stage stub.
const PLAN: &str = "plan";

/// The exit code of `hbs check` and `hbs plan` when they finish (`hbs_cli.md` 20.5): no
/// diagnostic of severity `error` or `unresolved` in the checked files, or some. A load error
/// is a [`CliError`], whose exit code is 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckCode {
    Clean = 0,
    Findings = 1,
}

/// `hbs check` (`hbs_cli.md` 20.5): loads the test files and the profile as `hbs run` does,
/// builds the plan, writes every diagnostic and every test it did not check, and starts no
/// simulator.
///
/// Stage stub: writes the line of the stub (`hbs_cli.md` 20.9) and returns
/// [`CliError::NotInThisStage`] with `what` = `check`.
pub fn check(
    request: &CheckRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let _ = (request, install, out);
    Err(stub(err, CHECK))
}

/// `hbs plan` (`hbs_cli.md` 20.6): loads as `hbs check` does and writes the plan text
/// (`hbs_plan::render`) to `out`, the diagnostics to `err`.
///
/// Stage stub: writes the line of the stub (`hbs_cli.md` 20.9) and returns
/// [`CliError::NotInThisStage`] with `what` = `plan`.
pub fn plan(
    request: &PlanRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let _ = (request, install, out);
    Err(stub(err, PLAN))
}

/// The stage stub for `what`: its line on `err`, and the error.
pub(crate) fn stub(err: &mut dyn Write, what: &'static str) -> CliError {
    say(err, &text::not_in_this_stage(what));
    CliError::NotInThisStage { what }
}
