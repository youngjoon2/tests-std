//! `hbs check` and `hbs plan` (contract 50, `hbs_cli.md` 20.5 and 20.6).
//!
//! Both load with the loader of 20.4 (steps A0 to A10), which writes every diagnostic of the
//! files it read and every registry problem line to the error stream, and neither starts a
//! simulator, runs an engine or writes a file. `check` then names on the output every test the
//! plan skips with the given profile, under the stage label `정적 검사`; `plan` writes the plan
//! text (`hbs_plan::render`). A load error is a [`CliError`] whose message the loader wrote.

use std::io::Write;

use crate::command::{CheckRequest, PlanRequest};
use crate::error::CliError;
use crate::install::Install;
use crate::loader::{self, Request, Tests};
use crate::output;
use crate::text::{self, say};

/// The stage label of `hbs check` (plan 3.2, `spec/ux.md` 3). A check is not a run, so no
/// verdict word follows it.
const STAGE: &str = "정적 검사";

/// The exit code of `hbs check` and `hbs plan` when they finish (`hbs_cli.md` 20.5): no
/// diagnostic of severity `error` or `unresolved` in the checked files, or some. A load error
/// is a [`CliError`], whose exit code is 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckCode {
    Clean = 0,
    Findings = 1,
}

impl CheckCode {
    /// The code of a load whose written diagnostics hold an error or an unresolved line, or
    /// not. The registry problem lines are not counted (`hbs_cli.md` 20.5 item 4).
    fn of(findings: bool) -> CheckCode {
        if findings {
            CheckCode::Findings
        } else {
            CheckCode::Clean
        }
    }
}

/// `hbs check` (`hbs_cli.md` 20.5): loads the test files, in the order given, and the profile
/// as `hbs run` does (20.4 A0 to A10, `build_run`), writes every diagnostic and registry problem
/// line to `err`, and one line `[정적 검사] 건너뜀(<이유>): <제목>` on `out` for each test the
/// plan skips with that profile, in plan order: a test that was not checked against the profile
/// does not read as a clean check. Nothing else is written to `out`.
///
/// When `out` cannot be written, the `Output` line of 8.5 goes to `err` once, no later line is
/// tried, and the code stays the one of the check.
pub fn check(
    request: &CheckRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let loaded = loader::load(
        &Request {
            tests: Tests::Run(&request.tests),
            dut: &request.dut,
            out: None,
        },
        install,
        err,
    )?;
    let mut lines = Lines { out, failed: false };
    for test in loaded.plan.tests() {
        if let Some(reason) = test.skip {
            let line = format!(
                "[{STAGE}] 건너뜀({}): {}\n",
                output::skipped(reason),
                test.title
            );
            lines.write(line.as_bytes(), err);
        }
    }
    lines.flush(err);
    Ok(CheckCode::of(loaded.findings))
}

/// `hbs plan` (`hbs_cli.md` 20.6): loads the one test file and the profile as `hbs check` does
/// (`build`), writes the diagnostics to `err` in the same order, and writes the plan text
/// (`hbs-plan 1`) to `out` byte for byte, also when an error diagnostic makes the plan not
/// runnable: the text says what was planned. The code is the one of `hbs check`.
///
/// When `out` cannot be written, the `Output` line of 8.5 goes to `err` once and the code stays
/// the one of the plan, as for `hbs check`.
pub fn plan(
    request: &PlanRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let loaded = loader::load(
        &Request {
            tests: Tests::One(&request.test),
            dut: &request.dut,
            out: None,
        },
        install,
        err,
    )?;
    let mut lines = Lines { out, failed: false };
    lines.write(hbs_plan::render(&loaded.plan).as_bytes(), err);
    lines.flush(err);
    Ok(CheckCode::of(loaded.findings))
}

/// The output of a check or a plan: written until it fails once; that failure is said on the
/// error stream once (`hbs_cli.md` 8.5, `Output`), as `hbs fmt` says it (19.7 item 14).
struct Lines<'o, 'w> {
    out: &'o mut (dyn Write + 'w),
    failed: bool,
}

impl Lines<'_, '_> {
    fn write(&mut self, bytes: &[u8], err: &mut dyn Write) {
        if self.failed {
            return;
        }
        if let Err(error) = self.out.write_all(bytes) {
            self.fail(&error, err);
        }
    }

    /// A buffered output may fail only when it is flushed: that is the same failure.
    fn flush(&mut self, err: &mut dyn Write) {
        if self.failed {
            return;
        }
        if let Err(error) = self.out.flush() {
            self.fail(&error, err);
        }
    }

    fn fail(&mut self, error: &std::io::Error, err: &mut dyn Write) {
        self.failed = true;
        say(err, &text::output(&error.to_string()));
    }
}
