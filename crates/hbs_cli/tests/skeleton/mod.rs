//! The skeleton reads no argument, runs nothing, writes nothing and creates no folder, and the
//! skeleton binary says so.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hbs_cli::{CliError, HostLimits, InputRef, Install, RunRequest, UsageError, parse_args, run};
use hbs_engine::RunTarget;
use hbs_testkit::{Limits, Role, run_bounded, scratch_dir, supervise};

use crate::support::{absent, in_repository};

fn arguments(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

#[test]
fn parse_args_answers_with_the_stage_error_for_any_arguments() {
    let cases = [
        arguments(&[]),
        arguments(&[
            "run",
            "tests/pass.hbt",
            "--dut",
            "duts/board_a.dut.toml",
            "--simulated",
            "--out",
            "기록",
        ]),
        arguments(&["run", "--bench", "bench.toml"]),
        arguments(&["check"]),
    ];
    for args in cases {
        assert_eq!(
            parse_args(&args),
            Err(UsageError::NotInThisStage),
            "{args:?}"
        );
    }
}

fn input(path: PathBuf) -> InputRef {
    InputRef {
        path,
        expected: None,
    }
}

#[test]
fn run_answers_with_the_stage_error_and_writes_and_creates_nothing() {
    let out_folder = absent("run");
    let request = RunRequest {
        tests: vec![input(in_repository("fixtures/s1/project/tests/pass.hbt"))],
        dut: input(in_repository("fixtures/s1/project/duts/board_a.dut.toml")),
        target: RunTarget::Simulated,
        out: out_folder.clone(),
    };
    let install = Install::beside(Path::new(env!("CARGO_BIN_EXE_hbs")));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = run(
        &request,
        &install,
        &HostLimits::PRODUCT,
        "0.0.0",
        &mut out,
        &mut err,
    );
    assert_eq!(result, Err(CliError::NotInThisStage));
    assert!(out.is_empty(), "stdout: {}", String::from_utf8_lossy(&out));
    assert!(err.is_empty(), "stderr: {}", String::from_utf8_lossy(&err));
    assert!(!out_folder.exists(), "{} was created", out_folder.display());
}

const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// The stub row of `hbs_cli.md` 8.6, as the skeleton binary writes it.
const STUB_LINE: &str = "hbs: 쓸 수 없음(이 단계에 없음: hbs run의 본문이 아직 없다)\n";

#[test]
fn the_skeleton_binary_runs_nothing_and_exits_with_2() {
    if supervise(
        "skeleton::the_skeleton_binary_runs_nothing_and_exits_with_2",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let case = scratch_dir("cli-skeleton");
    let out_folder = case.join("기록 폴더");
    let args: Vec<OsString> = vec![
        OsString::from("run"),
        in_repository("fixtures/s1/project/tests/pass.hbt").into_os_string(),
        OsString::from("--dut"),
        in_repository("fixtures/s1/project/duts/board_a.dut.toml").into_os_string(),
        OsString::from("--simulated"),
        OsString::from("--out"),
        out_folder.clone().into_os_string(),
    ];
    let hbs = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let ran = run_bounded(hbs, &args, &case, b"", LIMITS);
    assert_eq!(ran.exit_code, Some(2));
    assert!(
        ran.stdout.is_empty(),
        "stdout: {}",
        String::from_utf8_lossy(&ran.stdout)
    );
    assert_eq!(String::from_utf8(ran.stderr).as_deref(), Ok(STUB_LINE));
    assert!(!out_folder.exists(), "{} was created", out_folder.display());
    fs::remove_dir_all(&case).expect("the case folder can be removed");
}
