//! Package SUITE-N2 (ADR 0058; `hbs_cli.md` 「P2-C · 실행 묶음」의 「명령줄」, 「여러 기록의
//! 내보내기」): `parse_args` of the run suite's forms and of `hbs export` with several folders.
//! Nothing is read. Each case names the slip it catches.

use std::ffi::OsString;
use std::path::PathBuf;

use hbs_cli::{
    Command, InputRef, RunRequirement, SuiteBench, SuiteForm, SuiteRequest, SuiteRun, UsageError,
    parse_args,
};
use hbs_engine::RunTarget;
use hbs_schema::Name;

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

fn given(path: &str) -> InputRef {
    InputRef {
        path: PathBuf::from(path),
        expected: None,
    }
}

fn suite(file: &str, duts: &[&str], form: SuiteForm) -> Command {
    Command::Suite(SuiteRequest {
        suite: PathBuf::from(file),
        duts: duts.iter().map(|dut| given(dut)).collect(),
        form,
    })
}

fn simulated(out: &str) -> SuiteForm {
    SuiteForm::Run(SuiteRun {
        target: RunTarget::Simulated,
        out: PathBuf::from(out),
        images: Vec::new(),
        require: None,
        bench: None,
    })
}

/// `run --suite` in any order, with no `--dut` (a suite that declares its profiles), one, or
/// several in the order given; the bench form with its permit and the run's other options.
/// Paths are as given. Catches a suite read as a test file, `--dut` made required before the
/// suite is read, the profiles' order changed, and the bench or `--require` dropped.
#[test]
fn a_suites_run_is_its_file_its_profiles_and_its_target() {
    let file = r"묶음 폴더\nightly.suite.toml";
    assert_eq!(
        parse_args(&words(&[
            "run",
            "--suite",
            file,
            "--simulated",
            "--out",
            "runs"
        ])),
        Ok(suite(file, &[], simulated("runs")))
    );
    assert_eq!(
        parse_args(&words(&[
            "run",
            "--out",
            "runs",
            "--dut",
            "b.dut.toml",
            "--suite",
            file,
            "--dut",
            "a.dut.toml",
            "--simulated",
        ])),
        Ok(suite(
            file,
            &["b.dut.toml", "a.dut.toml"],
            simulated("runs")
        ))
    );
    assert_eq!(
        parse_args(&words(&[
            "run",
            "--suite",
            file,
            "--bench",
            "desk.bench.toml",
            "--arm",
            "night_permit",
            "--require",
            "verified",
            "--out",
            "runs",
        ])),
        Ok(suite(
            file,
            &[],
            SuiteForm::Run(SuiteRun {
                target: RunTarget::Bench,
                out: PathBuf::from("runs"),
                images: Vec::new(),
                require: Some(RunRequirement::Verified),
                bench: Some(SuiteBench {
                    bench: PathBuf::from("desk.bench.toml"),
                    permit: Name::new("night_permit").unwrap(),
                }),
            })
        ))
    );
}

/// `--suite` beside a test file, `--test` or `--tag` is a conflict at the place of whichever
/// came second, naming the first; for `run`, `check` and `plan` alike. Catches one of them taken
/// beside a suite (a selection the suite's entries do not make), the conflict named the other
/// way round, and the reading going on past it.
#[test]
fn a_suite_takes_no_test_file_and_no_selection() {
    for command in ["run", "check", "plan"] {
        let cases: [(&[&str], &str, &str); 6] = [
            (
                &["t.hbt", "--suite", "s.suite.toml"],
                "<test.hbt>",
                "--suite",
            ),
            (
                &["--suite", "s.suite.toml", "t.hbt"],
                "--suite",
                "<test.hbt>",
            ),
            (
                &["--tag", "smoke", "--suite", "s.suite.toml"],
                "--tag",
                "--suite",
            ),
            (
                &["--suite", "s.suite.toml", "--tag", "smoke"],
                "--suite",
                "--tag",
            ),
            (
                &["--test", "Boot", "--suite", "s.suite.toml"],
                "--test",
                "--suite",
            ),
            (
                &["--suite", "s.suite.toml", "--test", "Boot"],
                "--suite",
                "--test",
            ),
        ];
        for (args, first, second) in cases {
            let mut all = vec![command];
            all.extend(args);
            // An unknown argument after the conflict is never reached.
            all.push("--no-such-option");
            assert_eq!(
                parse_args(&words(&all)),
                Err(UsageError::Conflict { first, second }),
                "{all:?}"
            );
        }
    }
}

/// `--suite` takes a value and is given once; a suite's run looks for its target, then its
/// folder, then a bench run's permit; `check --suite` and `plan --suite` miss nothing before the
/// suite is read. Catches a second suite taken, a missing test file or `--dut` said before the
/// suite is read, and another order of the missing ones.
#[test]
fn a_suite_is_one_value_and_its_missing_arguments_come_in_order() {
    assert_eq!(
        parse_args(&words(&["run", "--suite"])),
        Err(UsageError::Missing { option: "--suite" })
    );
    assert_eq!(
        parse_args(&words(&["check", "--suite", ""])),
        Err(UsageError::Missing { option: "--suite" })
    );
    assert_eq!(
        parse_args(&words(&["plan", "--suite", "a.suite.toml", "--suite", "b"])),
        Err(UsageError::Repeated { option: "--suite" })
    );
    assert_eq!(
        parse_args(&words(&["run", "--suite", "s.suite.toml"])),
        Err(UsageError::Missing {
            option: "--simulated"
        })
    );
    assert_eq!(
        parse_args(&words(&["run", "--suite", "s.suite.toml", "--simulated"])),
        Err(UsageError::Missing { option: "--out" })
    );
    assert_eq!(
        parse_args(&words(&[
            "run",
            "--suite",
            "s.suite.toml",
            "--bench",
            "b.bench.toml",
            "--out",
            "o",
        ])),
        Err(UsageError::Missing { option: "--arm" })
    );
    assert_eq!(
        parse_args(&words(&["check", "--suite", "s.suite.toml"])),
        Ok(suite("s.suite.toml", &[], SuiteForm::Check))
    );
    assert_eq!(
        parse_args(&words(&[
            "check",
            "--dut",
            "a.dut.toml",
            "--suite",
            "s.suite.toml",
            "--dut",
            "b.dut.toml",
        ])),
        Ok(suite(
            "s.suite.toml",
            &["a.dut.toml", "b.dut.toml"],
            SuiteForm::Check
        ))
    );
    assert_eq!(
        parse_args(&words(&[
            "plan",
            "--suite",
            "s.suite.toml",
            "--dut",
            "a.dut.toml"
        ])),
        Ok(suite("s.suite.toml", &["a.dut.toml"], SuiteForm::Plan))
    );
    // `plan` plans one profile, a suite's too.
    assert_eq!(
        parse_args(&words(&[
            "plan",
            "--suite",
            "s.suite.toml",
            "--dut",
            "a.dut.toml",
            "--dut",
            "b.dut.toml",
        ])),
        Err(UsageError::Repeated { option: "--dut" })
    );
    // `--bench` is no option of `check` after its first argument, a suite's check too.
    assert_eq!(
        parse_args(&words(&[
            "check",
            "--suite",
            "s.suite.toml",
            "--bench",
            "b"
        ])),
        Err(UsageError::Unknown {
            argument: "--bench".into()
        })
    );
}

/// `hbs export` takes one run folder or more, in the order given; the same text twice is
/// repeated at its place. Catches a second folder taken as repeated (the form before
/// SUITE-N2), folders reordered, and a folder given twice exported twice.
#[test]
fn export_takes_several_folders_each_once() {
    assert_eq!(
        parse_args(&words(&["export", "b", "--format", "csv", r"runs\a"])),
        Ok(Command::Export {
            folders: vec![PathBuf::from("b"), PathBuf::from(r"runs\a")],
            format: hbs_record::ExportFormat::Csv.into(),
        })
    );
    assert_eq!(
        parse_args(&words(&["export", "a", "b", "a", "--no-such-option"])),
        Err(UsageError::Repeated {
            option: "<run-folder>"
        })
    );
    assert_eq!(
        parse_args(&words(&["export", "--format", "junit"])),
        Err(UsageError::Missing {
            option: "<run-folder>"
        })
    );
}
