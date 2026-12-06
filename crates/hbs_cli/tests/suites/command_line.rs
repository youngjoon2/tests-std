//! Package SUITE-N2 (ADR 0058; `hbs_cli.md` 「P2-C · 실행 묶음」): the run suite on the command
//! line, through the real `hbs.exe` and `hbs-sim.exe`. The project is the regression project
//! `fixtures/s1/project` with `fixtures/s11/suites/project` laid over it; the run is the one the
//! hand record `fixtures/s11/suites/nightly.run.jsonl` names, its plan the hand plan text
//! `fixtures/s11/suites/nightly.plan`. Every process test waits for events, never sleeps. Each
//! test names the slips it catches.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::InputKind;
use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

const NIGHTLY: &str = include_str!("../../../../fixtures/s11/suites/nightly.run.jsonl");
const NIGHTLY_PLAN: &str = include_str!("../../../../fixtures/s11/suites/nightly.plan");

/// The suite `both`: the hand suite's scope, stop words and entries, and the two profiles of the
/// regression project, declared.
const BOTH: &str = "schema = 1\nname = \"both\"\nscope = \"common.hbt\"\nstop_on = [\"fail\"]\nduts = [\"../duts/board_a.dut.toml\", \"../duts/board_a_foreign.dut.toml\"]\n\n[[entry]]\nfile = \"../tests/fail_current.hbt\"\n\n[[entry]]\nfile = \"../tests/pass.hbt\"\n";

/// The suite `one`: as `both`, with the profile `board_a` alone declared.
const ONE: &str = "schema = 1\nname = \"one\"\nscope = \"common.hbt\"\nstop_on = [\"fail\"]\nduts = [\"../duts/board_a.dut.toml\"]\n\n[[entry]]\nfile = \"../tests/fail_current.hbt\"\n\n[[entry]]\nfile = \"../tests/pass.hbt\"\n";

/// The install (frozen product packs, the real simulator) and the project, with the hand
/// suites, the suites `both` and `one`, and the refused hand suites in `refused`.
fn case() -> (PathBuf, PathBuf) {
    support::assert_user_place_holds_nothing();
    let folder = case_folder();
    let exe = support::frozen_install(&folder.join("install"), Simulator::Real);
    let project = support::project(&folder.join("project"));
    support::copy_tree(
        &support::in_repository("fixtures/s11/suites/project"),
        &project,
    );
    support::copy_tree(
        &support::in_repository("fixtures/s11/suites/refused"),
        &project.join("refused"),
    );
    fs::write(project.join("suites").join("both.suite.toml"), BOTH).unwrap();
    fs::write(project.join("suites").join("one.suite.toml"), ONE).unwrap();
    (exe, project)
}

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// `hbs.exe` with `args` in `project`, in Korean.
fn korean(exe: &Path, project: &Path, args: &[&str]) -> Bounded {
    support::run_hbs(exe, &words(args), project)
}

/// `hbs.exe --lang en` with `args` in `project`.
fn english(exe: &Path, project: &Path, args: &[&str]) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut all = words(&["--lang", "en"]);
    all.extend(words(args));
    run_bounded(exe, &all, project, b"", PROGRAM)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The run folders in `out` (beside the shared `inputs`).
fn folders(out: &Path) -> Vec<PathBuf> {
    match fs::read_dir(out) {
        Ok(entries) => entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.file_name().is_some_and(|name| name != "inputs"))
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// The place a suite's line names its stopping test by: the test file as the record's header
/// names it (the entry resolved from the suite's folder, as received).
const STOPPED_AT: &str = r"suites\..\tests\fail_current.hbt:3 [file/test:1]";

/// Acceptance: `hbs run --suite` of the hand suite with `board_a` writes the hand record (its
/// header masked), exits 1 (the stop is no end of the run), and shows the result lines of 7.1
/// with the suite's line before the folder's (row 3a), in each language. The header names the
/// suite file as received, first. Catches the command line's suite run as anything but the
/// engine's (a record whose suite lines or header differ), a stop that exits 2, the suite's
/// line missing or in other words, and the suite file named otherwise than given.
#[test]
fn the_suite_command_line_runs_the_hand_suite_to_the_hand_record() {
    if supervised(
        "suites::command_line::the_suite_command_line_runs_the_hand_suite_to_the_hand_record",
    ) {
        return;
    }
    let (exe, project) = case();
    let run = [
        "run",
        "--suite",
        "suites/nightly.suite.toml",
        "--dut",
        "duts/board_a.dut.toml",
        "--simulated",
        "--out",
    ];
    let mut korean_run = run.to_vec();
    korean_run.push("runs");
    let ran = korean(&exe, &project, &korean_run);
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let folder = support::run_folder(&project.join("runs"));
    support::assert_record(&folder, NIGHTLY, "nightly");
    assert_eq!(
        support::lines_of(&ran.stdout),
        [
            "[시뮬레이션 실행] DUT 프로필: board_a".to_owned(),
            "[시뮬레이션 실행] 실패: Power on draws high current".to_owned(),
            "[시뮬레이션 실행] 미평가(묶음 중단): Power on draws nominal current".to_owned(),
            format!(
                "[시뮬레이션 실행] 묶음 nightly · 테스트 2, 실패 1, 미평가(묶음 중단) 1 · 묶음 중단: {STOPPED_AT}"
            ),
            format!("기록: {}", folder.display()),
        ]
    );
    let header = hbs_run_store::fold_run(&folder).unwrap().header;
    assert_eq!(
        support::input_paths(&header)[0],
        (InputKind::Suite, "suites/nightly.suite.toml".to_owned())
    );

    let mut english_run = run.to_vec();
    english_run.push("runs-en");
    let ran = english(&exe, &project, &english_run);
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let folder = support::run_folder(&project.join("runs-en"));
    support::assert_record(&folder, NIGHTLY, "nightly in English");
    let shown = support::lines_of(&ran.stdout);
    assert_eq!(
        shown[shown.len() - 2],
        format!(
            "[Simulation run] Suite nightly · tests 2, Failed 1, Not evaluated (Suite stopped) 1 · Suite stopped: {STOPPED_AT}"
        )
    );
}

/// `hbs plan --suite` writes the hand plan text (the suite's block, both entries' file scopes)
/// and exits 0; `hbs check --suite` checks the same plan: nothing on the output, the entries'
/// warnings on the error stream, 0. A scope file with a test is the plan's finding
/// (`suite-scope-test`, exit 1), and a suite that does not decode stops as a load error (its
/// diagnostic, then the `Decode` line of 8.2, exit 2, no folder). Catches the suite's block
/// left out of the plan text or the entries planned without the suite, a check that ignores
/// the suite file, and a broken suite run or read as clean.
#[test]
fn the_suites_plan_is_the_hand_plan_and_its_check_sees_the_suite() {
    if supervised(
        "suites::command_line::the_suites_plan_is_the_hand_plan_and_its_check_sees_the_suite",
    ) {
        return;
    }
    let (exe, project) = case();
    let suite = [
        "--suite",
        "suites/nightly.suite.toml",
        "--dut",
        "duts/board_a.dut.toml",
    ];
    let mut args = vec!["plan"];
    args.extend(suite);
    let planned = korean(&exe, &project, &args);
    assert_eq!(planned.exit_code, Some(0), "{}", text(&planned.stderr));
    assert_eq!(text(&planned.stdout), NIGHTLY_PLAN);

    let mut args = vec!["check"];
    args.extend(suite);
    let checked = korean(&exe, &project, &args);
    assert_eq!(checked.exit_code, Some(0), "{}", text(&checked.stderr));
    assert!(checked.stdout.is_empty(), "{}", text(&checked.stdout));
    let said = support::lines_of(&checked.stderr);
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(
        said.iter().all(|line| line.contains(" warning[")),
        "{said:?}"
    );

    let scoped = korean(
        &exe,
        &project,
        &[
            "check",
            "--suite",
            "refused/scope_test.suite.toml",
            "--dut",
            "duts/board_a.dut.toml",
        ],
    );
    assert_eq!(scoped.exit_code, Some(1), "{}", text(&scoped.stderr));
    assert!(
        support::lines_of(&scoped.stderr)
            .iter()
            .any(|line| line.starts_with(r"refused\scope_test.hbt:6:1 error[suite-scope-test] ")),
        "{}",
        text(&scoped.stderr)
    );

    let broken = korean(
        &exe,
        &project,
        &[
            "run",
            "--suite",
            "refused/stop_word.suite.toml",
            "--dut",
            "duts/board_a.dut.toml",
            "--simulated",
            "--out",
            "runs",
        ],
    );
    assert_eq!(broken.exit_code, Some(2));
    assert!(broken.stdout.is_empty());
    let said = support::lines_of(&broken.stderr);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].starts_with("refused/stop_word.suite.toml:3:12 error[word-unknown] "),
        "{said:?}"
    );
    assert_eq!(
        said[1],
        "hbs: refused/stop_word.suite.toml: 내용을 쓸 수 없다(문제 진단 1개, 위에 적었다)"
    );
    assert!(folders(&project.join("runs")).is_empty());
}

/// A suite that declares its profiles: with one, `hbs run --suite` without `--dut` runs it to
/// the hand record's body (the suite's own name and digest in the header); with two, it runs
/// each into `<out>\<name>` with its result lines and a summary row each (20.7.1), the profile
/// named before each on the error stream. `--dut` beside them is `SuiteDeclaresDuts`, and the
/// two are no plan's and no bench run's (`SuiteProfiles`), in each language, exit 2 and nothing
/// made or opened. Catches the declared profiles ignored, the given `--dut` chosen over them,
/// the profiles run as one record, and the first profile chosen for a plan or a bench.
#[test]
fn a_suite_that_declares_its_profiles_runs_each_and_takes_no_other() {
    if supervised(
        "suites::command_line::a_suite_that_declares_its_profiles_runs_each_and_takes_no_other",
    ) {
        return;
    }
    let (exe, project) = case();
    let ran = korean(
        &exe,
        &project,
        &[
            "run",
            "--suite",
            "suites/one.suite.toml",
            "--simulated",
            "--out",
            "one",
        ],
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let folder = support::run_folder(&project.join("one"));
    let written = support::record_lines(&folder);
    let hand = support::lf_lines(NIGHTLY);
    assert_eq!(written.len(), hand.len());
    assert_eq!(&written[1..], &hand[1..], "the body of the hand record");
    let suite = hbs_run_store::fold_run(&folder)
        .unwrap()
        .header
        .suite
        .unwrap();
    assert_eq!(suite.name.as_str(), "one");
    assert_eq!(suite.input, hbs_files::digest(ONE.as_bytes()));

    let ran = korean(
        &exe,
        &project,
        &[
            "run",
            "--suite",
            "suites/both.suite.toml",
            "--simulated",
            "--out",
            "both",
        ],
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let a = support::run_folder(&project.join("both").join("board_a"));
    let b = support::run_folder(&project.join("both").join("board_a_foreign"));
    let shown = support::lines_of(&ran.stdout);
    let suite_line = format!(
        "[시뮬레이션 실행] 묶음 both · 테스트 2, 실패 1, 미평가(묶음 중단) 1 · 묶음 중단: {STOPPED_AT}"
    );
    assert_eq!(
        shown[..5],
        [
            "[시뮬레이션 실행] DUT 프로필: board_a".to_owned(),
            "[시뮬레이션 실행] 실패: Power on draws high current".to_owned(),
            "[시뮬레이션 실행] 미평가(묶음 중단): Power on draws nominal current".to_owned(),
            suite_line.clone(),
            format!("기록: {}", a.display()),
        ]
    );
    assert_eq!(shown[5], "[시뮬레이션 실행] DUT 프로필: board_a_foreign");
    assert!(shown.contains(&suite_line));
    assert_eq!(
        shown[shown.len() - 2..],
        [
            format!(
                "[시뮬레이션 실행] 요약 board_a: 종료 1, 테스트 2, 실패 1, 미평가(묶음 중단) 1, 기록: {}",
                a.display()
            ),
            format!(
                "[시뮬레이션 실행] 요약 board_a_foreign: 종료 1, 테스트 2, 실패 1, 미평가(묶음 중단) 1, 기록: {}",
                b.display()
            ),
        ]
    );
    let said = support::lines_of(&ran.stderr);
    assert!(said.contains(&r"hbs: DUT 프로필 1/2: suites\..\duts\board_a.dut.toml".to_owned()));
    assert!(
        said.contains(&r"hbs: DUT 프로필 2/2: suites\..\duts\board_a_foreign.dut.toml".to_owned())
    );

    let refusals: [(&[&str], &str, &str); 3] = [
        (
            &[
                "run",
                "--suite",
                "suites/both.suite.toml",
                "--dut",
                "duts/board_a.dut.toml",
                "--simulated",
                "--out",
                "refused-runs",
            ],
            "hbs: 묶음 suites/both.suite.toml: DUT 프로필을 선언했다. --dut를 함께 쓰지 않는다",
            "hbs: suite suites/both.suite.toml declares its DUT profiles; do not also give --dut",
        ),
        (
            &["plan", "--suite", "suites/both.suite.toml"],
            "hbs: 묶음 suites/both.suite.toml: DUT 프로필 2개를 선언했다. 이 명령은 프로필 하나를 받는다",
            "hbs: suite suites/both.suite.toml declares 2 DUT profiles; this command takes one profile",
        ),
        (
            &[
                "run",
                "--suite",
                "suites/both.suite.toml",
                "--bench",
                "benches/none.bench.toml",
                "--arm",
                "night",
                "--out",
                "refused-runs",
            ],
            "hbs: 묶음 suites/both.suite.toml: DUT 프로필 2개를 선언했다. 이 명령은 프로필 하나를 받는다",
            "hbs: suite suites/both.suite.toml declares 2 DUT profiles; this command takes one profile",
        ),
    ];
    for (args, korean_line, english_line) in refusals {
        for (out, line) in [
            (korean(&exe, &project, args), korean_line),
            (english(&exe, &project, args), english_line),
        ] {
            assert_eq!(out.exit_code, Some(2), "{args:?}");
            assert!(out.stdout.is_empty(), "{args:?}");
            assert_eq!(support::lines_of(&out.stderr), [line], "{args:?}");
        }
    }
    assert!(!project.join("refused-runs").exists());
}

/// The usage errors of a suite's command line: a test file beside `--suite` is a conflict, and a
/// suite that declares no profile without `--dut` is the missing `--dut` (found once the suite
/// file is read), each with its message, the usage line of its command and exit 2, and no folder.
/// Catches a usage error after the suite file read without its usage line, and a run started
/// without a profile.
#[test]
fn a_suites_usage_errors_have_their_lines() {
    if supervised("suites::command_line::a_suites_usage_errors_have_their_lines") {
        return;
    }
    let (exe, project) = case();
    let run_usage = "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]";
    let check_usage = "사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일> | --suite <묶음 파일> [--dut <file.dut.toml>]...";
    let cases: [(&[&str], &str, &str); 3] = [
        (
            &[
                "run",
                "tests/pass.hbt",
                "--suite",
                "suites/nightly.suite.toml",
                "--dut",
                "duts/board_a.dut.toml",
                "--simulated",
                "--out",
                "runs",
            ],
            "hbs: 함께 쓸 수 없는 인자: <test.hbt>, --suite",
            run_usage,
        ),
        (
            &[
                "run",
                "--suite",
                "suites/nightly.suite.toml",
                "--simulated",
                "--out",
                "runs",
            ],
            "hbs: 빠진 인자: --dut",
            run_usage,
        ),
        (
            &["check", "--suite", "suites/nightly.suite.toml"],
            "hbs: 빠진 인자: --dut",
            check_usage,
        ),
    ];
    for (args, message, usage) in cases {
        let out = korean(&exe, &project, args);
        assert_eq!(out.exit_code, Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert_eq!(support::lines_of(&out.stderr), [message, usage], "{args:?}");
    }
    assert!(folders(&project.join("runs")).is_empty());
}
