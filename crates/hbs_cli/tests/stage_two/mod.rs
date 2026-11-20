//! The stage stubs of contract 50 (`hbs_cli.md` 20.11): `check` and `plan` as library
//! functions, and `run` given a selection. Each says what this build does not do yet with the
//! line of 20.9 and nothing else, writes nothing to the output, makes no folder, and its error
//! exits with 2. The command line keeps its stage-1 answers for the same forms (`tests/args`,
//! W-2 (a)).
//!
//! The slips these catch: a stub that writes other words or none, writes to the output, makes a
//! run folder, answers another error, or (for `run`) drops the selection and runs every test.

use std::path::{Path, PathBuf};

use hbs_cli::{
    CheckRequest, CliError, HostLimits, InputRef, Install, PlanRequest, check, plan, run,
};
use hbs_record::ExitCode;
use hbs_schema::Name;
use hbs_testkit::scratch_dir;

use crate::support::{lines_of, request};

/// A folder for one case with Hangul and a space, and paths in it that do not exist: a stub
/// reads nothing, so nothing needs to be there.
fn folder(prefix: &str) -> PathBuf {
    scratch_dir(prefix).join("단계 시험")
}

fn given(path: PathBuf) -> InputRef {
    InputRef {
        path,
        expected: None,
    }
}

fn install(root: &Path) -> Install {
    Install::beside(&root.join("설치 폴더").join("hbs.exe"))
}

/// The error stream says exactly `said`, the output is empty, and `error` exits with 2.
fn stopped(
    result: Result<impl std::fmt::Debug, CliError>,
    out: &[u8],
    err: &[u8],
    error: &CliError,
    said: &str,
) {
    match result {
        Err(got) => assert_eq!(&got, error),
        Ok(code) => panic!("a stub answered {code:?}"),
    }
    assert_eq!(error.exit_code(), ExitCode::Errored);
    assert!(out.is_empty(), "output: {}", String::from_utf8_lossy(out));
    assert_eq!(lines_of(err), [said.to_owned()]);
}

#[test]
fn check_and_plan_are_the_stage_stub_of_contract_50() {
    let root = folder("cli-stage-check");
    let install = install(&root);
    let test = given(root.join("tests").join("boot.hbt"));
    let dut = given(root.join("duts").join("ecu_a.dut.toml"));

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = check(
        &CheckRequest {
            tests: vec![test.clone(), test.clone()],
            dut: dut.clone(),
        },
        &install,
        &mut out,
        &mut err,
    );
    stopped(
        result,
        &out,
        &err,
        &CliError::NotInThisStage { what: "check" },
        "hbs: check: 쓸 수 없음(이 단계에 없음)",
    );

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = plan(&PlanRequest { test, dut }, &install, &mut out, &mut err);
    stopped(
        result,
        &out,
        &err,
        &CliError::NotInThisStage { what: "plan" },
        "hbs: plan: 쓸 수 없음(이 단계에 없음)",
    );
    assert!(!root.exists(), "a stub made {}", root.display());
}

#[test]
fn a_run_given_a_selection_is_the_stage_stub_and_makes_no_folder() {
    let root = folder("cli-stage-selection");
    let install = install(&root);
    let out_folder = root.join("기록 폴더");
    let mut by_title = request(
        &root.join("tests").join("pair_b.hbt"),
        &root.join("duts").join("ecu_a.dut.toml"),
        &out_folder,
    );
    by_title.selection.tests = vec!["Pair B first".to_owned()];
    let mut by_tag = by_title.clone();
    by_tag.selection.tests.clear();
    by_tag.selection.tags = vec![Name::new("pair").unwrap()];
    let mut both = by_title.clone();
    both.selection.tags = vec![Name::new("pair").unwrap()];
    for (request, what) in [(by_title, "--test"), (by_tag, "--tag"), (both, "--test")] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "0.0.0",
            &mut out,
            &mut err,
        );
        stopped(
            result,
            &out,
            &err,
            &CliError::NotInThisStage { what },
            &format!("hbs: {what}: 쓸 수 없음(이 단계에 없음)"),
        );
        assert!(!out_folder.exists(), "{} was made", out_folder.display());
    }
}
