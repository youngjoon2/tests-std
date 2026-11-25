//! The acceptance of `hbs check` and `hbs plan` in annex A 5 (CHK-5: "창 없이 같은 진단과
//! 계획"), run as `hbs.exe` under the bounded supervisor. The case folder gets an install with
//! the std pack and no simulator, and copies of the example project, the demo project and the
//! error corpus, each in a folder whose name holds Hangul and a space.
//!
//! - `hbs check` on the corpus files `boot.hbt` and `cycle.hbt` writes one line per finding of
//!   their `.diag` files, in that order and at those places, and each of the nine lines of
//!   `boot.messages` is one of them byte for byte (S2-C decisions 31 item 3, 42 item 6: the
//!   message is `Diagnostic::message` as it is). The test file is given by its name, from its
//!   folder, so the path of the line is the name `boot.messages` writes.
//! - `hbs plan` writes for every scenario of one test file the reference `<id>.plan` byte for
//!   byte, `ex_boot` with `ecu_a` and with `ecu_b`. `pair` has two test files: `hbs plan`
//!   takes one (20.3), so its plan is not a plan this command shows.
//! - `hbs check` names the test a scenario skips with its profile, and a load error ends with
//!   code 2 and nothing on stdout.
//!
//! The slips these catch: a finding left out, doubled or moved, another severity, kind, place
//! or word than the reference's, a line of the data written where the corpus has none, a plan
//! text that differs in one byte (a file digest, a listed or an ancestor profile read from
//! another place, an import or a pack group left out), another exit code, a skipped test left
//! out of stdout, output on stdout after a load error.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::Bounded;

use super::{PLACE_LINE, copy_tree, std_pack};
use crate::support::{case_folder, in_repository, lines_of, run_hbs, supervised};

const BOOT_DIAG: &str = include_str!("../../../../fixtures/s2/errors/boot.diag");
const CYCLE_DIAG: &str = include_str!("../../../../fixtures/s2/errors/cycle.diag");
const BOOT_MESSAGES: &str = include_str!("../../../../fixtures/s2/errors/boot.messages");

/// The scenario ids of one test file, the folder of the project, the test file and the
/// profile, and the reference plan text (`fixtures/s2/plans/<id>.plan`) with the exit code of
/// `hbs plan` (1 where the plan has an error).
const PLANS: [(&str, &str, &str, &str, &str, u8); 9] = [
    (
        "s1_boot",
        EXAMPLE,
        "s1_boot.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/s1_boot.plan"),
        0,
    ),
    (
        "s2_flash",
        EXAMPLE,
        "s2_flash.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/s2_flash.plan"),
        0,
    ),
    (
        "s3_cycle",
        EXAMPLE,
        "s3_cycle.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/s3_cycle.plan"),
        0,
    ),
    (
        "suite",
        EXAMPLE,
        "suite.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/suite.plan"),
        0,
    ),
    (
        "stream_faults",
        EXAMPLE,
        "stream_faults.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/stream_faults.plan"),
        0,
    ),
    (
        "ex_boot_ecu_a",
        EXAMPLE,
        "boot.hbt",
        "ecu_a",
        include_str!("../../../../fixtures/s2/plans/ex_boot_ecu_a.plan"),
        0,
    ),
    (
        "ex_boot_ecu_b",
        EXAMPLE,
        "boot.hbt",
        "ecu_b",
        include_str!("../../../../fixtures/s2/plans/ex_boot_ecu_b.plan"),
        0,
    ),
    (
        "demo_fan",
        DEMO,
        "fan.hbt",
        "rig_a",
        include_str!("../../../../fixtures/s2/plans/demo_fan.plan"),
        0,
    ),
    (
        "demo_fan_limit",
        DEMO,
        "fan_limit.hbt",
        "rig_a",
        include_str!("../../../../fixtures/s2/plans/demo_fan_limit.plan"),
        1,
    ),
];

/// The folders of the copies in the case folder.
const EXAMPLE: &str = "예제 프로젝트";
const DEMO: &str = "데모 프로젝트";
const CORPUS: &str = "오류 말뭉치";

/// The case folder of the worker with the install (`설치 폴더\hbs.exe` and the std pack in
/// `packs`, no `hbs-sim.exe`) and the copies of the two projects and the corpus.
struct Layout {
    root: PathBuf,
    hbs: PathBuf,
}

impl Layout {
    fn new() -> Layout {
        let root = case_folder().join("검사 사례");
        let install = root.join("설치 폴더");
        fs::create_dir_all(&install).unwrap();
        let hbs = install.join("hbs.exe");
        fs::copy(env!("CARGO_BIN_EXE_hbs"), &hbs).unwrap();
        std_pack(&install.join("packs"));
        copy_tree(&in_repository("fixtures/s2/example"), &root.join(EXAMPLE));
        copy_tree(&in_repository("fixtures/s2/demo"), &root.join(DEMO));
        let corpus = root.join(CORPUS);
        fs::create_dir(&corpus).unwrap();
        for file in ["boot.hbt", "cycle.hbt"] {
            fs::copy(
                in_repository(&format!("fixtures/s2/errors/{file}")),
                corpus.join(file),
            )
            .unwrap();
        }
        Layout { root, hbs }
    }

    /// The profile `name` of the project `project`.
    fn dut(&self, project: &str, name: &str) -> PathBuf {
        self.root
            .join(project)
            .join("duts")
            .join(format!("{name}.dut.toml"))
    }

    /// Runs the installed `hbs.exe` with `args` in `cwd`.
    fn hbs(&self, args: &[OsString], cwd: &Path) -> Bounded {
        run_hbs(&self.hbs, args, cwd)
    }

    /// `hbs <command> <test> --dut <dut>` in `cwd`.
    fn command(&self, command: &str, test: &Path, dut: &Path, cwd: &Path) -> Bounded {
        self.hbs(
            &[
                OsString::from(command),
                test.as_os_str().to_os_string(),
                OsString::from("--dut"),
                dut.as_os_str().to_os_string(),
            ],
            cwd,
        )
    }
}

/// The head of the line `hbs check` writes for a `.diag` line of the corpus file `file`
/// (`hbs_cli.md` 7.3): `<file>:<line>:<column> <severity>[<kind>]`, or `unresolved` alone where
/// severity and kind are both `unresolved`.
fn heads(file: &str, diag: &str) -> Vec<String> {
    let Some(body) = diag.strip_prefix("hbs-diag 1\n") else {
        panic!("{file}: no version line");
    };
    body.lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(' ').collect();
            let [place, severity, _layer, kind, _range] = parts.as_slice() else {
                panic!("{file}: `{line}` is not a .diag line");
            };
            if *severity == "unresolved" && *kind == "unresolved" {
                format!("{file}:{place} unresolved")
            } else {
                format!("{file}:{place} {severity}[{kind}]")
            }
        })
        .collect()
}

#[test]
fn check_shows_the_corpus_findings_in_the_words_of_boot_messages() {
    if supervised(
        "check::acceptance::check_shows_the_corpus_findings_in_the_words_of_boot_messages",
    ) {
        return;
    }
    let layout = Layout::new();
    let corpus = layout.root.join(CORPUS);
    let Some(messages) = BOOT_MESSAGES.strip_prefix("hbs-messages 1\n") else {
        panic!("boot.messages has no version line");
    };
    let messages: Vec<&str> = messages.lines().collect();
    // Nine lines: `cycle.hbt`'s `dut-value-missing` for `ecu_b` is no finding since judgment
    // D-27 (`ecu_b` keeps `ecu_a`'s `alive_id`, FX-GEN2); its file has a warning only.
    assert_eq!(messages.len(), 9);
    let mut matched = 0;
    for (file, diag, code) in [("boot.hbt", BOOT_DIAG, 1), ("cycle.hbt", CYCLE_DIAG, 0)] {
        let ran = layout.command(
            "check",
            Path::new(file),
            &layout.dut(EXAMPLE, "ecu_a"),
            &corpus,
        );
        assert_eq!(ran.exit_code, Some(code), "{file}");
        assert!(ran.stdout.is_empty(), "{file}: stdout {:?}", ran.stdout);
        let english_reference =
            include_str!("../../../../fixtures/s7/diagnostics/boot.en.messages")
                .strip_prefix("hbs-messages 1\n")
                .unwrap();
        let args = [
            OsString::from("check"),
            OsString::from(file),
            OsString::from("--dut"),
            layout.dut(EXAMPLE, "ecu_a").into_os_string(),
        ];
        let english =
            hbs_testkit::run_bounded(&layout.hbs, &args, &corpus, b"", crate::support::PROGRAM);
        assert_eq!(english.exit_code, Some(code));
        assert!(english.stdout.is_empty());
        let human = lines_of(&english.stderr);
        for wanted in english_reference.lines().filter(|l| l.starts_with(file)) {
            assert!(
                human.iter().any(|line| line == wanted
                    || line
                        .strip_prefix(wanted)
                        .is_some_and(|tail| tail.starts_with(" ("))),
                "{wanted}\n{human:?}"
            );
        }
        let lines = lines_of(&ran.stderr);
        let heads = heads(file, diag);
        // The findings of the file and nothing more: the profiles and the model of the example
        // project have no finding, and no place has a problem (the stage-2 line of the unread
        // user place is gone, contract change S3-CS).
        assert_eq!(lines.len(), heads.len(), "{file}: {lines:#?}");
        for (line, head) in lines.iter().zip(&heads) {
            assert!(
                line.starts_with(&format!("{head} ")),
                "{file}: `{line}` is not `{head} …`"
            );
            if let Some(message) = messages
                .iter()
                .find(|message| message.starts_with(&format!("{head} ")))
            {
                assert_eq!(line, message, "{file}");
                matched += 1;
            }
        }
    }
    assert_eq!(
        matched,
        messages.len(),
        "every line of boot.messages was written"
    );
}

#[test]
fn plan_shows_the_reference_plan_of_every_scenario_of_one_test_file() {
    if supervised(
        "check::acceptance::plan_shows_the_reference_plan_of_every_scenario_of_one_test_file",
    ) {
        return;
    }
    let layout = Layout::new();
    for (id, project, test, dut, reference, code) in PLANS {
        let test = layout.root.join(project).join("tests").join(test);
        let ran = layout.command("plan", &test, &layout.dut(project, dut), &layout.root);
        assert_eq!(ran.exit_code, Some(i64::from(code)), "{id}");
        let written = String::from_utf8(ran.stdout).unwrap();
        assert!(
            written == reference,
            "{id}: the plan text differs:\n{written}"
        );
        let lines = lines_of(&ran.stderr);
        assert!(
            lines.iter().all(|line| !line.starts_with(PLACE_LINE)),
            "{id}: {lines:?}"
        );
    }
}

/// The scenario `suite` with `ecu_a` skips its test for `ecu_b` only: `hbs check` says so on
/// stdout and, with warnings only, ends with 0; `ex_boot` with `ecu_b` (an ancestor and a
/// listed profile) checks every test and says nothing on stdout.
#[test]
fn check_names_the_test_a_scenario_skips_with_its_profile() {
    if supervised("check::acceptance::check_names_the_test_a_scenario_skips_with_its_profile") {
        return;
    }
    let layout = Layout::new();
    let tests = layout.root.join(EXAMPLE).join("tests");
    let ran = layout.command(
        "check",
        &tests.join("suite.hbt"),
        &layout.dut(EXAMPLE, "ecu_a"),
        &layout.root,
    );
    assert_eq!(ran.exit_code, Some(0));
    assert_eq!(
        String::from_utf8(ran.stdout).unwrap(),
        "[정적 검사] 건너뜀(해당 없음): Second profile only\n"
    );
    let ran = layout.command(
        "check",
        &tests.join("boot.hbt"),
        &layout.dut(EXAMPLE, "ecu_b"),
        &layout.root,
    );
    assert_eq!(ran.exit_code, Some(0));
    assert!(ran.stdout.is_empty(), "stdout {:?}", ran.stdout);
    assert_eq!(lines_of(&ran.stderr), Vec::<String>::new());
}

/// A load error of either command ends with its message and code 2, and nothing on stdout.
#[test]
fn a_load_error_of_check_or_plan_ends_with_its_message_and_code_2() {
    if supervised(
        "check::acceptance::a_load_error_of_check_or_plan_ends_with_its_message_and_code_2",
    ) {
        return;
    }
    let layout = Layout::new();
    let missing = layout
        .root
        .join(EXAMPLE)
        .join("tests")
        .join("없는 시험.hbt");
    for command in ["check", "plan"] {
        let ran = layout.command(
            command,
            &missing,
            &layout.dut(EXAMPLE, "ecu_a"),
            &layout.root,
        );
        assert_eq!(ran.exit_code, Some(2), "{command}");
        assert!(ran.stdout.is_empty(), "{command}: stdout {:?}", ran.stdout);
        let lines = lines_of(&ran.stderr);
        let read = format!("hbs: {}: 파일을 읽지 못했다: ", missing.display());
        let [line] = lines.as_slice() else {
            panic!("{command}: one line: {lines:?}");
        };
        assert!(line.starts_with(&read), "{command}: {line}");
    }
}
