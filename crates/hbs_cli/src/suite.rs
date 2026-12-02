//! The run suite on the command line (ADR 0058, `hbs_cli.md` 「P2-C · 실행 묶음」의 「명령줄」):
//! `hbs run --suite`, `hbs check --suite` and `hbs plan --suite`.
//!
//! The command line names the suite file and maybe profiles; the suite file names the test files
//! and maybe the profiles. [`suite_command`] reads the suite file once and makes of the request
//! the ordinary command the rest of the program already runs: a run of one profile, the runs of
//! several profiles one after another (judgment D-28), a bench run, a check, the checks of
//! several profiles, or a plan. Each carries the suite file with the digest of the bytes read
//! here, so the load that follows reads the same bytes or stops (`digest_mismatch`), and the
//! entries' files in entry order, so the load holds them against the suite (`suite_entries`).
//! Nothing else is read here.

use std::io::Write;

use crate::command::{
    BenchRunRequest, CheckRequest, Command, EachProfile, InputRef, RunRequest, SuiteForm,
    SuitePlanRequest, SuiteRequest, UsageError,
};
use crate::error::CliError;
use crate::loader;
use crate::text::{self, say};

/// Why [`suite_command`] made no command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SuiteStop {
    /// A usage error that only the suite file could show: `--dut` missing for a suite that
    /// declares no profile (`Missing { option: "--dut" }`, as for a test file). Nothing is
    /// written: the caller writes it with the usage line of its command (8.1).
    Usage(UsageError),
    /// The suite could not be used: its file could not be read or used (8.2), it declares its
    /// profiles and `--dut` was given too (`SuiteDeclaresDuts`), or it declares several for a
    /// command of one profile (`SuiteProfiles`). The message is written; the exit code is the
    /// error's (2).
    Error(CliError),
}

/// Reads the suite file of `request` and makes the command it is (ADR 0058, `hbs_cli.md`
/// 「실행 묶음」): the suite's entries are the test files, in entry order, and select the tests
/// (no selection of the command line); the profiles are the ones the suite declares (`duts`,
/// resolved from its folder) or, when it declares none, the `--dut` values given. Two or more
/// profiles are run and checked one after another as `--dut` given more than once are
/// (20.3.1); a plan and a bench run take one. Messages go to `err`.
pub fn suite_command(request: &SuiteRequest, err: &mut dyn Write) -> Result<Command, SuiteStop> {
    let file = loader::read_suite(&request.suite, err).map_err(SuiteStop::Error)?;
    let refuse = |err: &mut dyn Write, error: CliError| {
        say(
            err,
            &text::bench_error_in(crate::presentation::language(), &error),
        );
        SuiteStop::Error(error)
    };
    let profiles: Vec<InputRef> = match (file.duts, request.duts.is_empty()) {
        (Some(_), false) => {
            return Err(refuse(
                err,
                CliError::SuiteDeclaresDuts {
                    path: request.suite.clone(),
                },
            ));
        }
        (Some(duts), true) => duts.into_iter().map(given).collect(),
        (None, true) => return Err(SuiteStop::Usage(UsageError::Missing { option: "--dut" })),
        (None, false) => request.duts.clone(),
    };
    let one_profile = matches!(
        &request.form,
        SuiteForm::Plan | SuiteForm::Run(crate::command::SuiteRun { bench: Some(_), .. })
    );
    if one_profile && profiles.len() > 1 {
        return Err(refuse(
            err,
            CliError::SuiteProfiles {
                path: request.suite.clone(),
                count: profiles.len(),
            },
        ));
    }
    let suite = InputRef {
        path: request.suite.clone(),
        expected: Some(file.digest),
    };
    let tests: Vec<InputRef> = file.entries.into_iter().map(given).collect();
    let mut each = profiles.iter().cloned();
    // A suite that declares profiles declares one or more (`duts = []` does not decode), and a
    // suite that declares none was given one `--dut` or more.
    let Some(dut) = each.next() else {
        unreachable!("a suite's command has one profile or more")
    };
    let several = each.next().is_some();
    Ok(match &request.form {
        SuiteForm::Run(run) => {
            let request = RunRequest {
                tests,
                dut,
                target: run.target,
                out: run.out.clone(),
                selection: Default::default(),
                images: run.images.clone(),
                require: run.require,
                expected: None,
                suite: Some(suite),
            };
            match &run.bench {
                Some(bench) => Command::BenchRun(BenchRunRequest {
                    run: request,
                    bench: bench.bench.clone(),
                    permit: bench.permit.clone(),
                }),
                None if several => Command::RunProfiles(EachProfile {
                    request,
                    duts: profiles,
                }),
                None => Command::Run(request),
            }
        }
        SuiteForm::Check => {
            let request = CheckRequest {
                tests,
                dut,
                selection: Default::default(),
                suite: Some(suite),
            };
            if several {
                Command::CheckProfiles(EachProfile {
                    request,
                    duts: profiles,
                })
            } else {
                Command::Check(request)
            }
        }
        SuiteForm::Plan => Command::PlanSuite(SuitePlanRequest { suite, tests, dut }),
    })
}

/// A path the suite file named, resolved: its digest is the load's to read.
fn given(path: std::path::PathBuf) -> InputRef {
    InputRef {
        path,
        expected: None,
    }
}
