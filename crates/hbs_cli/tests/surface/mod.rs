//! The public surface keeps the signatures and the plain-data shapes of `hbs_cli.md` 2.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{
    CALL_DEADLINE_MS, CliError, Command, HostLimits, InputRef, Install, RunRequest, UsageError,
    parse_args, run,
};
use hbs_engine::RunTarget;
use hbs_record::ExitCode;
use hbs_schema::Digest;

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

fn input(path: &str, expected: Option<Digest>) -> InputRef {
    InputRef {
        path: PathBuf::from(path),
        expected,
    }
}

#[test]
fn a_request_is_plain_data_with_the_path_and_the_expected_digest_of_each_input() {
    let expected = Digest::new(&format!("sha256:{}", "a".repeat(64)));
    assert!(expected.is_some(), "the test digest is a digest");
    let request = RunRequest {
        tests: vec![input("tests/pass.hbt", expected.clone())],
        dut: input("duts/board_a.dut.toml", None),
        target: RunTarget::Simulated,
        out: PathBuf::from("기록 폴더"),
    };
    let command = Command::Run(request.clone());
    assert_eq!(command, Command::Run(request.clone()));
    assert_eq!(request.tests[0].expected, expected);
    assert_eq!(request.dut.expected, None);
    let other = RunRequest {
        dut: input("duts/board_a_foreign.dut.toml", None),
        ..request.clone()
    };
    assert_ne!(Command::Run(other), command);
}

#[test]
fn usage_errors_name_the_argument_or_the_option() {
    let unknown = UsageError::Unknown {
        argument: OsString::from("--verbose"),
    };
    assert_eq!(unknown.clone(), unknown);
    assert_ne!(
        UsageError::Missing { option: "--dut" },
        UsageError::Repeated { option: "--dut" }
    );
    assert_ne!(
        UsageError::NotSupportedYet { option: "--bench" },
        UsageError::NotSupportedYet { option: "--arm" }
    );
}

#[test]
fn host_limits_are_a_copy_value() {
    let limits = HostLimits {
        sim_reply: Duration::from_millis(50),
        reap: Duration::from_millis(20),
    };
    let copy = limits;
    assert_eq!(copy, limits);
    assert_ne!(copy, HostLimits::PRODUCT);
}
