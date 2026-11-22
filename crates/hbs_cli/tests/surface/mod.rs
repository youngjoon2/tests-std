//! The public surface keeps the signatures of `hbs_cli.md` 2. `Install::type_files`, the
//! stage-1 list of type files, went with the stage-1 load path in S2-N16b (20.4).

use std::ffi::OsString;

mod stage_three;
use std::io::Write;
use std::path::Path;

use hbs_cli::{
    CALL_DEADLINE_MS, CheckCode, CheckRequest, CliError, Command, HostLimits, Install,
    LOG_LINES_MAX, PlanRequest, RunRequest, STREAM_BUDGET, STREAM_CREDIT, TYPE_INPUTS_MAX,
    UsageError, check, parse_args, plan, run,
};
use hbs_record::ExitCode;

type RunFn = fn(
    &RunRequest,
    &Install,
    &HostLimits,
    &str,
    &mut dyn Write,
    &mut dyn Write,
) -> Result<ExitCode, CliError>;

#[test]
fn the_functions_keep_their_contract_signatures() {
    let _: fn(&[OsString]) -> Result<Command, UsageError> = parse_args;
    let _: RunFn = run;
    let _: fn(&Path) -> Install = Install::beside;
    let _: fn(&Install) -> &Path = Install::sim_host;
    let _: fn(&CliError) -> ExitCode = CliError::exit_code;
    let _: u64 = CALL_DEADLINE_MS;
    let _: HostLimits = HostLimits::PRODUCT;
}

type CheckFn =
    fn(&CheckRequest, &Install, &mut dyn Write, &mut dyn Write) -> Result<CheckCode, CliError>;
type PlanFn =
    fn(&PlanRequest, &Install, &mut dyn Write, &mut dyn Write) -> Result<CheckCode, CliError>;

/// The surface contract 50 adds (`hbs_cli.md` 20.2): the two commands, the product pack place
/// and the bounds of 20.10, 21.4 and 21.5.
#[test]
fn the_functions_of_contract_50_keep_their_signatures() {
    let _: CheckFn = check;
    let _: PlanFn = plan;
    let _: fn(&Install) -> &Path = Install::packs;
    let _: u64 = STREAM_CREDIT;
    let _: usize = STREAM_BUDGET;
    let _: usize = LOG_LINES_MAX;
    let _: usize = TYPE_INPUTS_MAX;
    assert_eq!(CheckCode::Clean as u8, 0);
    assert_eq!(CheckCode::Findings as u8, 1);
}
