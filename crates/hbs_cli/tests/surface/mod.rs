//! The public surface keeps the signatures of `hbs_cli.md` 2.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use hbs_cli::{
    CALL_DEADLINE_MS, CliError, Command, HostLimits, Install, RunRequest, UsageError, parse_args,
    run,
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
    let _: fn(&Install) -> &[PathBuf] = Install::type_files;
    let _: fn(&CliError) -> ExitCode = CliError::exit_code;
    let _: u64 = CALL_DEADLINE_MS;
    let _: HostLimits = HostLimits::PRODUCT;
}
