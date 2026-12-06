//! `hbs_cli::check` and `hbs_cli::plan` called in this process, on files written in scratch
//! folders with Hangul and spaces: the line of each test a check skips (20.5 item 3), the code
//! of what was found (item 4) with the listed profiles and the registry problem lines, a load
//! that stops, the plan text written whatever the plan holds (20.6), an output that fails, and
//! that neither command writes a file or needs a simulator (20.12 item 1). The loader's rows
//! themselves (20.4, 20.9) are held by the loader's own tests (`src/loader_cases.rs`); here they
//! are seen through the two commands.
//!
//! The slip each case catches is named on it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hbs_cli::{CheckCode, CheckRequest, CliError, InputRef, Install, PlanRequest, check, plan};
use hbs_record::ExitCode;
use hbs_testkit::scratch_dir;

use super::{PLACE_LINE, std_pack};

/// A test file with a test the profile `board` checks, one only the profile `other` applies to
/// (`duts`), and one that needs a feature `board` does not declare.
const SKIPPING: &str = "uses supply main\n\ntest Checked\n  main.off\n\ntest Other board only\n  duts other\n  main.off\n\ntest Needs turbo\n  needs turbo\n  main.off\n";

/// A test file whose one test every profile with a `supply` role checks.
const CHECKED: &str = "uses supply main\n\ntest Only checked\n  main.off\n";

/// A test file whose plan has errors (`main` binds no current limit; `2` has no unit), the last
/// the unit's: a plan that is not runnable.
const BAD: (&str, &str) = (
    "검사 폴더/tests/bad.hbt",
    "uses supply main\n\ntest Bad\n  main.set voltage=12V limit=2\n",
);

/// A profile named `name` with the `supply` role `main`, and no model.
fn profile(name: &str) -> String {
    format!("schema = 1\nname = \"{name}\"\n\n[role.main]\ntype = \"supply\"\n")
}

const TEST: &str = "검사 폴더/tests/a b.hbt";
const SECOND: &str = "검사 폴더/tests/c d.hbt";
const DUT: &str = "검사 폴더/duts/board.dut.toml";
const OTHER: &str = "검사 폴더/duts/other.dut.toml";

/// One case: a root folder with Hangul and a space, the install beside `hbs.exe` in it with the
/// std pack in its product place and no simulator, the profiles `board` and `other`.
struct Case {
    root: PathBuf,
    install: Install,
}

/// What one call gave: its answer, its output and the lines of its error stream.
struct Called {
    result: Result<CheckCode, CliError>,
    out: String,
    err: Vec<String>,
}

impl Called {
    fn code(&self) -> CheckCode {
        match &self.result {
            Ok(code) => *code,
            Err(error) => panic!("stopped: {error:?}\n{}", self.err.join("\n")),
        }
    }

    /// The lines of the error stream that hold `part`.
    fn holding(&self, part: &str) -> Vec<&str> {
        self.err
            .iter()
            .filter(|line| line.contains(part))
            .map(String::as_str)
            .collect()
    }
}

impl Case {
    fn new(prefix: &str) -> Case {
        let root = scratch_dir(prefix).join("검사 시험");
        // The user pack place is a scratch folder given as a value (contract change S3-CS),
        // never this PC's; nothing is written into it.
        let install = Install::beside(&root.join("설치 폴더").join("hbs.exe"))
            .with_user_packs(root.join("사용자 자리").join("packs"));
        std_pack(install.packs());
        let case = Case { root, install };
        case.write(DUT, &profile("board"));
        case.write(OTHER, &profile("other"));
        case
    }

    fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.root.clone(), |path, segment| path.join(segment))
    }

    fn shown(&self, relative: &str) -> String {
        self.path(relative).display().to_string()
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn given(&self, relative: &str) -> InputRef {
        InputRef {
            path: self.path(relative),
            expected: None,
        }
    }

    fn check(&self, tests: &[&str], dut: &str) -> Called {
        let request = CheckRequest {
            tests: tests.iter().map(|test| self.given(test)).collect(),
            dut: self.given(dut),
            selection: Default::default(),
            suite: None,
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let result = check(&request, &self.install, &mut out, &mut err);
        called(result, out, &err)
    }

    fn plan(&self, test: &str, dut: &str) -> Called {
        let request = PlanRequest {
            test: self.given(test),
            dut: self.given(dut),
            selection: Default::default(),
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let result = plan(&request, &self.install, &mut out, &mut err);
        called(result, out, &err)
    }
}

fn called(result: Result<CheckCode, CliError>, out: Vec<u8>, err: &[u8]) -> Called {
    let err = String::from_utf8(err.to_vec()).unwrap();
    assert!(
        err.is_empty() || err.ends_with('\n'),
        "the error stream ends with a line end"
    );
    Called {
        result,
        out: String::from_utf8(out).unwrap(),
        err: err.lines().map(str::to_owned).collect(),
    }
}

/// The line of a skipped test (`hbs_cli.md` 20.5 item 3).
fn skipped(reason: &str, title: &str) -> String {
    format!("[정적 검사] 건너뜀({reason}): {title}\n")
}

/// Each test the plan skips with the profile has one line on the output: the stage label, the
/// skip word with its reason, the title; in plan order (the files in the order given, a file
/// given twice standing twice), and nothing else on the output. A checked test has no line.
/// Skipping is no finding: the code is `Clean`. Slips: a skipped test left out (it would read as
/// checked), a line for a checked test, another label, word or reason, the files in another
/// order, a file given twice checked once, the line on the error stream, a skip counted as a
/// finding.
#[test]
fn every_test_the_plan_skips_has_its_line_on_the_output_in_plan_order() {
    let case = Case::new("cli-check-skips");
    case.write(TEST, SKIPPING);
    case.write(
        SECOND,
        "uses supply main\n\ntest Second file\n  needs sleep_mode\n  main.off\n",
    );
    let called = case.check(&[TEST, SECOND, TEST], DUT);
    assert_eq!(called.code(), CheckCode::Clean);
    let file = [
        skipped("해당 없음", "Other board only"),
        skipped("필요한 기능 없음", "Needs turbo"),
    ]
    .concat();
    assert_eq!(
        called.out,
        [
            file.clone(),
            skipped("필요한 기능 없음", "Second file"),
            file
        ]
        .concat()
    );
    assert!(called.holding("건너뜀").is_empty(), "{:?}", called.err);
    assert!(called.holding(PLACE_LINE).is_empty(), "{:?}", called.err);
}

/// A check whose every test is checked writes nothing on the output; warnings alone (here the
/// profile's missing model) leave the code `Clean`. Slips: a line for a checked test, a warning
/// counted as a finding, the warnings left out of the error stream.
#[test]
fn a_check_of_checked_tests_with_warnings_only_is_clean_and_says_nothing_on_the_output() {
    let case = Case::new("cli-check-clean");
    case.write(TEST, CHECKED);
    let called = case.check(&[TEST], DUT);
    assert_eq!(called.code(), CheckCode::Clean);
    assert_eq!(called.out, "");
    assert_eq!(
        called.holding("warning[sim-model-missing]").len(),
        1,
        "{:?}",
        called.err
    );
}

/// An unresolved line alone is `Findings` (20.5 item 4: `error` or `unresolved`), and so is an
/// error in a file whose every test is skipped: the skip line says what was not checked and the
/// finding still counts. Slips: an unresolved line not counted, a finding of a skipped test's
/// file dropped, the skip line left out when there is a finding.
#[test]
fn an_unresolved_line_or_an_error_is_findings_also_beside_a_skipped_test() {
    let case = Case::new("cli-check-findings");
    // The profile declares the role, so the one finding is the type no pack gives.
    case.write(
        "검사 폴더/duts/withx.dut.toml",
        "schema = 1\nname = \"withx\"\n\n[role.x]\ntype = \"acme.nowhere\"\n",
    );
    case.write(TEST, "uses acme.nowhere x\n\ntest Unbound\n  x.go\n");
    let called = case.check(&[TEST], "검사 폴더/duts/withx.dut.toml");
    assert_eq!(called.code(), CheckCode::Findings);
    assert_eq!(
        called
            .holding(&format!("{}:1:6 unresolved ", case.shown(TEST)))
            .len(),
        1,
        "{:?}",
        called.err
    );
    assert!(called.holding(" error[").is_empty(), "{:?}", called.err);

    // A tab between two tokens is an error of the script, whatever the profile.
    case.write(
        SECOND,
        "uses supply main\n\ntest Elsewhere\n  duts other\n  main.set\tvoltage=12V limit=2A\n",
    );
    let called = case.check(&[SECOND], DUT);
    assert_eq!(called.code(), CheckCode::Findings);
    assert_eq!(called.out, skipped("해당 없음", "Elsewhere"));
    assert_eq!(called.holding(" error[").len(), 1, "{:?}", called.err);
    assert_eq!(
        called
            .holding(&format!("{}:5:11 error[tab-in-line] ", case.shown(SECOND)))
            .len(),
        1,
        "{:?}",
        called.err
    );
}

/// The profiles a `duts` line lists are read beside the run's profile (20.4 A8): one that reads
/// is no finding; one that is missing (`dut-profile-unknown`) and one whose chain does not read
/// (`dut-profile-unreadable`) are each a warning on the `duts` line that names the profile and
/// the cause, so the check stays `Clean` and the profiles that remain are checked (judgment
/// D-21); the test that names only an unreadable profile is still said skipped. Slips: a
/// listed profile that is gone refusing the check of the others, the load stopping on it, the
/// two causes told alike, a test naming only that profile shown as checked.
#[test]
fn the_listed_profiles_count_as_the_plan_finds_them() {
    let case = Case::new("cli-check-listed");
    case.write(
        TEST,
        "uses supply main\n\ntest Both\n  duts board other\n  main.off\n",
    );
    let called = case.check(&[TEST], DUT);
    assert_eq!(called.code(), CheckCode::Clean);
    assert!(called.holding("dut-profile").is_empty(), "{:?}", called.err);

    case.write(
        "검사 폴더/duts/loop.dut.toml",
        "schema = 1\nname = \"loop\"\nextends = \"loop\"\n",
    );
    case.write(
        TEST,
        "uses supply main\n\ntest Gone\n  duts board gone\n  main.off\n\ntest Loop only\n  duts loop\n  main.off\n",
    );
    let called = case.check(&[TEST], DUT);
    assert_eq!(called.code(), CheckCode::Clean, "{:?}", called.err);
    assert_eq!(called.out, skipped("해당 없음", "Loop only"));
    let gone = called.holding(&format!(
        "{}:4:14 warning[dut-profile-unknown] DUT 프로필 없음: `gone`",
        case.shown(TEST)
    ));
    let looped = called.holding(&format!(
        "{}:8:8 warning[dut-profile-unreadable] DUT 프로필 `loop` 파일을 읽지 못했다: ",
        case.shown(TEST)
    ));
    assert_eq!(gone.len(), 1, "{:?}", called.err);
    assert_eq!(looped.len(), 1, "{:?}", called.err);
    assert!(
        looped[0].contains("프로필 사슬이 돈다: loop → loop"),
        "{looped:?}"
    );
}

/// Test files of two projects (or of a project and of none) stop the check before anything is
/// checked: the error of 20.9, its message last, nothing on the output, exit code 2. Slips: a
/// project chosen, the check going on, a line on the output, another exit code.
#[test]
fn test_files_of_two_projects_stop_the_check_with_code_2() {
    let case = Case::new("cli-check-projects");
    case.write("검사 폴더/hbstudio.toml", "schema = 1\n");
    case.write(TEST, SKIPPING);
    case.write("밖 폴더/e f.hbt", SKIPPING);
    let called = case.check(&[TEST, "밖 폴더/e f.hbt"], DUT);
    let error = CliError::ProjectsDiffer {
        first: case.path(TEST),
        other: case.path("밖 폴더/e f.hbt"),
    };
    assert_eq!(called.result, Err(error.clone()));
    assert_eq!(error.exit_code(), ExitCode::Errored);
    assert_eq!(called.out, "");
    assert_eq!(
        called.err.last(),
        Some(&format!(
            "hbs: {}: 테스트 파일의 프로젝트가 첫 테스트 파일 {}의 것과 다르다",
            case.shown("밖 폴더/e f.hbt"),
            case.shown(TEST)
        ))
    );
}

/// The registry problems are lines of the error stream and are not counted (20.5 item 4): a
/// pack folder without a manifest, and a pack whose type file has an error diagnostic, leave a
/// check of a clean file `Clean`. Slips: a problem line counted (every stage-2 check would be 1
/// for the user place alone), the diagnostic line of a pack file counted, a problem dropped.
#[test]
fn registry_problem_lines_are_written_and_not_counted() {
    let case = Case::new("cli-check-problems");
    let packs = case.install.packs().to_path_buf();
    fs::create_dir_all(packs.join("빈 팩")).unwrap();
    let bad = packs.join("fx");
    fs::create_dir_all(bad.join("types")).unwrap();
    fs::write(
        bad.join("pack.toml"),
        "id = \"fx\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"types/t.type.toml\"]\n\n[[type]]\nfile = \"types/t.type.toml\"\n",
    )
    .unwrap();
    fs::write(
        bad.join("types").join("t.type.toml"),
        "type = \"fx.t@1\"\nper_channel = false\nsafe = \"none\"\nbogus = 1\n\n[verb.spin]\neffect = \"energize\"\n\n[twin]\n",
    )
    .unwrap();
    case.write(TEST, CHECKED);
    let called = case.check(&[TEST], DUT);
    assert_eq!(called.code(), CheckCode::Clean);
    assert_eq!(
        called
            .holding("hbs: 팩 자리 product: 빈 팩: pack.toml이 없다")
            .len(),
        1,
        "{:?}",
        called.err
    );
    let pack_file = format!(
        "{}:4:1 error[key-unknown] ",
        bad.join("types").join("t.type.toml").display()
    );
    assert_eq!(called.holding(&pack_file).len(), 1, "{:?}", called.err);
    assert_eq!(called.holding(PLACE_LINE).len(), 1, "{:?}", called.err);
}

/// A load that stops is the command's error, exit code 2, its message the last line, and the
/// output is empty, for both commands; a check given no test file (a library caller; the
/// command line cannot) stops at A0. Slips: a plan text or a skip line written before the stop,
/// another error, another code.
#[test]
fn a_load_that_stops_is_code_2_and_writes_nothing_on_the_output() {
    let case = Case::new("cli-check-stops");
    let missing = case.given("검사 폴더/tests/없는 파일.hbt");
    for called in [
        case.check(&["검사 폴더/tests/없는 파일.hbt"], DUT),
        case.plan("검사 폴더/tests/없는 파일.hbt", DUT),
    ] {
        let Err(CliError::Input(hbs_files::InputError::Read { path, .. })) = &called.result else {
            panic!("{:?}", called.result);
        };
        assert_eq!(path, &missing.path);
        assert_eq!(called.out, "");
        let read = format!("hbs: {}: 파일을 읽지 못했다: ", missing.path.display());
        assert!(
            called
                .err
                .last()
                .is_some_and(|line| line.starts_with(&read)),
            "{:?}",
            called.err
        );
    }
    // The words of 20.9 from S2-N16b on (the 8.2 words of stage 1 before, `hbs_cli.md` 20.3).
    let called = case.check(&[], DUT);
    assert_eq!(called.result, Err(CliError::TestCount { count: 0 }));
    assert_eq!(called.err, ["hbs: 테스트 파일이 없다"]);
    assert_eq!(called.out, "");
    assert_eq!(
        CliError::TestCount { count: 0 }.exit_code(),
        ExitCode::Errored
    );
}

/// `plan` writes the plan text of the one file (`hbs-plan 1`), also when an error makes the
/// plan not runnable, and its code is the one of `check`: an error is `Findings`, a plan with
/// skipped tests only is `Clean`; the skipped tests are in the text, not in skip lines. Slips:
/// no text for a plan with an error, a check's skip lines written by `plan`, another code.
#[test]
fn plan_writes_the_plan_text_whatever_the_plan_holds() {
    let case = Case::new("cli-plan-text");
    case.write(TEST, SKIPPING);
    let called = case.plan(TEST, DUT);
    assert_eq!(called.code(), CheckCode::Clean);
    assert!(
        called.out.starts_with("hbs-plan 1\nfile 0 sha256:"),
        "{}",
        called.out
    );
    assert!(called.out.contains("\nprofile board\n"), "{}", called.out);
    assert!(
        called.out.contains("    skip not_applicable\n")
            && called.out.contains("    skip feature_missing\n"),
        "{}",
        called.out
    );
    assert!(!called.out.contains("건너뜀"), "{}", called.out);

    case.write(BAD.0, BAD.1);
    let called = case.plan(BAD.0, DUT);
    assert_eq!(called.code(), CheckCode::Findings);
    assert!(called.out.starts_with("hbs-plan 1\n"), "{}", called.out);
    assert!(
        called
            .out
            .ends_with("diagnostic 0 56..57 error binding unit-missing\n"),
        "{}",
        called.out
    );
    assert_eq!(
        called
            .holding(&format!("{}:4:30 error[unit-missing] ", case.shown(BAD.0)))
            .len(),
        1,
        "{:?}",
        called.err
    );
}

/// An output that takes nothing.
struct Broken;

impl io::Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "the reader is gone",
        ))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// An output that takes every byte and fails when it is flushed, as a buffered output that
/// writes only then.
#[derive(Default)]
struct FailsOnFlush {
    taken: Vec<u8>,
}

impl io::Write for FailsOnFlush {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.taken.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "the pipe closed"))
    }
}

/// An output that fails is said once on the error stream with the `Output` line of 8.5, and
/// the code stays the one of the check or the plan (as 19.7 item 14 for `hbs fmt`); a failure
/// that comes only at the flush is the same failure. Slips: the failure said per line or not at
/// all, a flush failure lost, the code changed by the failure.
#[test]
fn an_output_that_fails_is_said_once_and_the_code_stays() {
    let case = Case::new("cli-check-output");
    case.write(TEST, SKIPPING);
    let request = CheckRequest {
        tests: vec![case.given(TEST)],
        dut: case.given(DUT),
        selection: Default::default(),
        suite: None,
    };
    let output = |err: &[u8], detail: &str| {
        let said = called(Ok(CheckCode::Clean), Vec::new(), err);
        assert_eq!(
            said.holding("hbs: 결과를 쓰지 못했다"),
            [format!("hbs: 결과를 쓰지 못했다: 운영체제 원문: {detail}")],
            "{:?}",
            said.err
        );
    };
    let mut err = Vec::new();
    assert_eq!(
        check(&request, &case.install, &mut Broken, &mut err),
        Ok(CheckCode::Clean)
    );
    output(&err, "the reader is gone");
    let mut err = Vec::new();
    let mut flushed = FailsOnFlush::default();
    assert_eq!(
        check(&request, &case.install, &mut flushed, &mut err),
        Ok(CheckCode::Clean)
    );
    output(&err, "the pipe closed");
    assert!(!flushed.taken.is_empty());

    case.write(BAD.0, BAD.1);
    let request = PlanRequest {
        test: case.given(BAD.0),
        dut: case.given(DUT),
        selection: Default::default(),
    };
    let mut err = Vec::new();
    assert_eq!(
        plan(&request, &case.install, &mut Broken, &mut err),
        Ok(CheckCode::Findings)
    );
    output(&err, "the reader is gone");
    let mut err = Vec::new();
    assert_eq!(
        plan(
            &request,
            &case.install,
            &mut FailsOnFlush::default(),
            &mut err
        ),
        Ok(CheckCode::Findings)
    );
    output(&err, "the pipe closed");
}

/// Every file under `folder`, with its bytes, in a stable order.
fn tree(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
                found.push((entry.path(), Vec::new()));
            } else {
                found.push((entry.path(), fs::read(entry.path()).unwrap()));
            }
        }
    }
    found.sort();
    found
}

/// `check` and `plan` write no file and make no folder, and need no simulator: the install of
/// the case has none (20.12 item 1). Slips: a run folder, a saved input or a formatted test file
/// left behind, a simulator looked for.
#[test]
fn check_and_plan_write_nothing_and_start_no_simulator() {
    let case = Case::new("cli-check-nothing");
    case.write(TEST, SKIPPING);
    assert!(!case.install.sim_host().exists());
    let before = tree(&case.root);
    assert_eq!(case.check(&[TEST], DUT).code(), CheckCode::Clean);
    assert_eq!(case.plan(TEST, DUT).code(), CheckCode::Clean);
    assert_eq!(tree(&case.root), before);
}

/// A profile named `probe` with the `debugger` role `probe` and its flash region, whose
/// `[identify]` writes `condition`.
fn probing(condition: &str) -> String {
    format!(
        "schema = 1\nname = \"probe\"\n\n[role.probe]\ntype = \"debugger\"\nsafe = \"leave\"\nflash_regions = [\"0x08000000 .. 0x080FFFFF\"]\n\n[identify]\ncheck = ['{condition}']\n"
    )
}

const PROBE: &str = "검사 폴더/duts/probe.dut.toml";

/// E2e-1 of the stage-wide review (20.5 item 3, 20.6; `hbs_plan.md` 6.2): a condition of the
/// profile's `[identify]` that does not bind by the engine's rule (`adr`, a parameter `read32`
/// does not declare), with a `destructive` line, is the refusal of preflight that `hbs run`
/// would stop on; `check` and `plan` write its line and count it (`Findings`), and `plan`
/// still writes the plan text. The condition that binds gives no line and `Clean`. Slips: the
/// refusal not shown (a clean check of a run that cannot start), shown and not counted, the
/// plan text left out.
#[test]
fn an_identify_condition_that_does_not_bind_is_shown_and_counted() {
    let case = Case::new("cli-check-identify");
    case.write(
        TEST,
        "uses debugger probe\n\ntest Write\n  probe.write32 addr=0x08000000 value=1\n",
    );
    let refused = "hbs: [사전 점검] identify-unbound: identify.check[1]";
    case.write(PROBE, &probing("probe.read32 adr=0x1FFF0000 == 0xEC0A0001"));
    let checked = case.check(&[TEST], PROBE);
    assert_eq!(checked.code(), CheckCode::Findings);
    assert_eq!(
        checked.holding("identify-unbound"),
        [refused],
        "{:?}",
        checked.err
    );
    let planned = case.plan(TEST, PROBE);
    assert_eq!(planned.code(), CheckCode::Findings);
    assert_eq!(
        planned.holding("identify-unbound"),
        [refused],
        "{:?}",
        planned.err
    );
    assert!(planned.out.starts_with("hbs-plan 1"), "{}", planned.out);

    case.write(
        PROBE,
        &probing("probe.read32 addr=0x1FFF0000 == 0xEC0A0001"),
    );
    let checked = case.check(&[TEST], PROBE);
    assert_eq!(checked.code(), CheckCode::Clean);
    assert!(checked.holding("사전 점검").is_empty(), "{:?}", checked.err);
    let planned = case.plan(TEST, PROBE);
    assert_eq!(planned.code(), CheckCode::Clean);
}

#[test]
fn external_command_binding_checks_formal_roles_parameters_and_result_dimension() {
    let case = Case::new("cli-external-signature");
    let project = "sample";
    super::copy_tree(
        &crate::support::repository().join("fixtures/s5/demo"),
        &case.path(project),
    );
    let script = "sample/tests/sample.hbt";
    let dut = "sample/duts/rig_a.dut.toml";
    let original = fs::read_to_string(case.path(script)).unwrap();
    let planned = case.plan(script, dut);
    assert_eq!(planned.code(), CheckCode::Clean, "{:?}", planned.err);
    assert!(
        planned
            .out
            .contains("call demo.spin_sample@1 fan=role(cooler)"),
        "{}",
        planned.out
    );
    assert!(planned.out.contains(" -> speed"), "{}", planned.out);
    let statement =
        "uses demo.fan cooler\n\ntest Direct\n  call demo.spin_sample fan=cooler delay=2ms\n";
    case.write(script, statement);
    let direct = case.plan(script, dut);
    assert_eq!(direct.code(), CheckCode::Clean, "{:?}", direct.err);
    assert!(
        direct
            .out
            .contains("from code demo.spin_sample@1 fan=role(cooler)"),
        "{}",
        direct.out
    );
    for (from, to, kind) in [
        ("delay=2ms", "tick=2ms", "arg-unknown"),
        (" delay=2ms", "", "arg-missing"),
        ("fan=cooler", "fan=other", "role-unknown"),
        ("fan=cooler", "fan=main", "value-type"),
        ("0 rpm .. 3000 rpm", "0 V .. 3 V", "dimension-mismatch"),
    ] {
        let source = original.replace(
            "uses demo.fan cooler",
            "uses demo.fan cooler\nuses supply main",
        );
        case.write(script, &source.replace(from, to));
        let rejected = case.check(&[script], dut);
        assert_eq!(
            rejected.code(),
            CheckCode::Findings,
            "{from}: {:?}",
            rejected.err
        );
        assert!(
            rejected.err.iter().any(|s| s.contains(kind)),
            "{from}: {:?}",
            rejected.err
        );
    }
    let profile = fs::read_to_string(case.path(dut))
        .unwrap()
        .replace("cooler", "fan");
    case.write(dut, &profile);
    // The model names the role too: a model of a role the profile no longer has is a refusal
    // the check shows (FR-VER-4, FX-CLI2), not this case.
    let model = "sample/duts/rig_a.sim.toml";
    let renamed = fs::read_to_string(case.path(model))
        .unwrap()
        .replace("cooler", "fan");
    case.write(model, &renamed);
    let same_name = "uses demo.fan fan\n\ntest Declared role\n  let sample = call demo.spin_sample delay=2ms\n  expect $sample in 0 rpm .. 3000 rpm\n";
    case.write(script, same_name);
    let binding = case.plan(script, dut);
    assert_eq!(binding.code(), CheckCode::Clean, "{:?}", binding.err);
    assert!(
        binding
            .out
            .contains("call demo.spin_sample@1 fan=role(fan)"),
        "{}",
        binding.out
    );
}
