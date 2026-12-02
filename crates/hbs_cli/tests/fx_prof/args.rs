//! `parse_args` for the profile axis and the bench file check (`hbs_cli.md` 20.3.1, 20.5.2):
//! `--dut` more than once for `run --simulated` and `check`, once for `plan` and a bench run,
//! and the form `check --bench <file>`. Each case names the slip it catches.

use std::ffi::OsString;
use std::path::PathBuf;

use hbs_cli::{
    CheckBenchRequest, CheckRequest, Command, EachProfile, InputRef, RunRequest, UsageError,
    parse_args,
};
use hbs_engine::RunTarget;
use hbs_plan::Selection;

use super::words;

fn given(path: &str) -> InputRef {
    InputRef {
        path: PathBuf::from(path),
        expected: None,
    }
}

fn row(args: &[&str]) -> Result<Command, UsageError> {
    parse_args(&words(args))
}

/// Judgment D-28: `run … --simulated` takes `--dut` again, in any place; the profiles are in the
/// order given, a file given twice standing twice, the first one the request's `dut`; one `--dut`
/// is the run of one profile as before. Slips: the second `--dut` repeated, the profiles
/// reordered or made unique, one `--dut` turned into a list of one.
#[test]
fn run_takes_the_dut_again_in_the_order_given() {
    let several = row(&[
        "run",
        "t.hbt",
        "--dut",
        "a.dut.toml",
        "--simulated",
        "--dut",
        "b.dut.toml",
        "--out",
        "o",
        "--dut",
        "a.dut.toml",
    ]);
    let request = RunRequest {
        tests: vec![given("t.hbt")],
        dut: given("a.dut.toml"),
        target: RunTarget::Simulated,
        out: PathBuf::from("o"),
        selection: Selection::default(),
        images: Vec::new(),
        require: None,
        expected: None,
        suite: None,
    };
    assert_eq!(
        several,
        Ok(Command::RunProfiles(EachProfile {
            request: request.clone(),
            duts: vec![
                given("a.dut.toml"),
                given("b.dut.toml"),
                given("a.dut.toml")
            ],
        }))
    );
    assert_eq!(
        row(&[
            "run",
            "t.hbt",
            "--dut",
            "a.dut.toml",
            "--simulated",
            "--out",
            "o"
        ]),
        Ok(Command::Run(request))
    );
    // The value rule of 3.3 holds for every `--dut`.
    assert_eq!(
        row(&["run", "t.hbt", "--dut", "a.dut.toml", "--dut"]),
        Err(UsageError::Missing { option: "--dut" })
    );
    assert_eq!(
        row(&["run", "t.hbt", "--dut", "a.dut.toml", "--dut", ""]),
        Err(UsageError::Missing { option: "--dut" })
    );
}

/// A bench run is one profile (20.3.1: a person changes the board between profiles): a second
/// `--dut` with `--bench` is repeated, whether `--bench` comes before it or after, before its
/// value is looked for; one `--dut` with `--bench` is a bench run as before. Slips: a bench run
/// over several profiles, the error only when `--bench` comes first.
#[test]
fn a_bench_run_takes_one_dut() {
    for args in [
        &[
            "run",
            "t.hbt",
            "--bench",
            "b.bench.toml",
            "--dut",
            "a.dut.toml",
            "--dut",
        ][..],
        &[
            "run",
            "t.hbt",
            "--dut",
            "a.dut.toml",
            "--dut",
            "b.dut.toml",
            "--bench",
        ][..],
    ] {
        assert_eq!(
            row(args),
            Err(UsageError::Repeated { option: "--dut" }),
            "{args:?}"
        );
    }
    assert!(matches!(
        row(&[
            "run",
            "t.hbt",
            "--dut",
            "a.dut.toml",
            "--bench",
            "b.bench.toml",
            "--arm",
            "p",
            "--out",
            "o"
        ]),
        Ok(Command::BenchRun(_))
    ));
}

/// Judgment D-28: `check` takes `--dut` again with its selection kept; `plan` takes one and a
/// second is repeated before its value is looked for. Slips: `check`'s second `--dut` refused,
/// the selection lost, `plan` over several profiles.
#[test]
fn check_takes_the_dut_again_and_plan_takes_one() {
    let request = CheckRequest {
        tests: vec![given("t.hbt"), given("u.hbt")],
        dut: given("a.dut.toml"),
        selection: Selection {
            tests: vec!["Boot".to_owned()],
            tags: Vec::new(),
        },
        suite: None,
    };
    assert_eq!(
        row(&[
            "check",
            "t.hbt",
            "--dut",
            "a.dut.toml",
            "--test",
            "Boot",
            "u.hbt",
            "--dut",
            "b.dut.toml",
        ]),
        Ok(Command::CheckProfiles(EachProfile {
            request: request.clone(),
            duts: vec![given("a.dut.toml"), given("b.dut.toml")],
        }))
    );
    assert_eq!(
        row(&["check", "t.hbt", "--dut", "a.dut.toml", "--dut"]),
        Err(UsageError::Missing { option: "--dut" })
    );
    assert_eq!(
        row(&["plan", "t.hbt", "--dut", "a.dut.toml", "--dut"]),
        Err(UsageError::Repeated { option: "--dut" })
    );
}

/// The form `check --bench <file>` (20.5.2): chosen when `--bench` is the first argument after
/// `check`; `--bench` once with the value rule of 3.3; any other argument unknown. After a test
/// file `--bench` stays no option of `check`. Slips: the form taken after a test file, a test
/// file or `--dut` taken with it, a second `--bench` taken, a missing value not named.
#[test]
fn check_with_bench_first_is_the_bench_form() {
    assert_eq!(
        row(&["check", "--bench", r"benches\desk.bench.toml"]),
        Ok(Command::CheckBench(CheckBenchRequest {
            bench: PathBuf::from(r"benches\desk.bench.toml"),
        }))
    );
    assert_eq!(
        row(&["check", "--bench"]),
        Err(UsageError::Missing { option: "--bench" })
    );
    assert_eq!(
        row(&["check", "--bench", ""]),
        Err(UsageError::Missing { option: "--bench" })
    );
    assert_eq!(
        row(&[
            "check",
            "--bench",
            "a.bench.toml",
            "--bench",
            "b.bench.toml"
        ]),
        Err(UsageError::Repeated { option: "--bench" })
    );
    for other in ["t.hbt", "--dut", "--test", "-h"] {
        assert_eq!(
            row(&["check", "--bench", "a.bench.toml", other, "x"]),
            Err(UsageError::Unknown {
                argument: OsString::from(other)
            }),
            "{other}"
        );
    }
    assert_eq!(
        row(&["check", "t.hbt", "--bench", "a.bench.toml"]),
        Err(UsageError::Unknown {
            argument: OsString::from("--bench")
        })
    );
    assert_eq!(
        row(&["plan", "--bench", "a.bench.toml"]),
        Err(UsageError::Unknown {
            argument: OsString::from("--bench")
        })
    );
}
