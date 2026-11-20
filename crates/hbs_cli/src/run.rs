//! `hbs run`: load, check, run under the simulator, record, fold and show (`hbs_cli.md`
//! section 6).

use std::io::Write;

use hbs_record::ExitCode;

use crate::command::RunRequest;
use crate::error::CliError;
use crate::install::Install;
use crate::limits::HostLimits;

/// Runs one request in the order of `hbs_cli.md` 6.1: reads and checks the inputs, builds
/// the plan, writes the run folder and its record, drives the engine against `hbs-sim.exe`,
/// reads the record back, folds it, writes the result lines to `out` and returns the folded
/// exit code. When `out` fails, the error [`CliError::Output`] carries that same folded code:
/// the exit code is the record's either way. Diagnostics and every error message go to `err`
/// (`hbs_cli.md` 7 and 8).
///
/// `tool_version` is the version of `hbs.exe` that the record header and the `initialize`
/// request carry.
///
/// The skeleton reads, writes and launches nothing: it answers
/// [`CliError::NotInThisStage`].
pub fn run(
    request: &RunRequest,
    install: &Install,
    limits: &HostLimits,
    tool_version: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<ExitCode, CliError> {
    let _ = (request, install, limits, tool_version, out, err);
    Err(CliError::NotInThisStage)
}
