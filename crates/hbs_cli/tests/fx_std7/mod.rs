//! Package FX-STD7 (judgment 99, the rest of GEN-V-12, FX-TWIN requests 1 and 2): the real
//! `hbs.exe` with the real simulator on the fixture project `fixtures/s9/twin`.
//!
//! - std 0.7.0 (`hbs_catalog.md` 17.6): the twin of the std `supply` holds its load at its
//!   current limit. The profile `std_load` has one role `main` of the std `supply`, and its board
//!   draws 150 mA once powered (`tests/std_limit.hbt`).
//! - The `on` of an answer rule (`hbs_bench.md` 5.5) is held by `hbs check` and by preflight
//!   (`hbs_plan.md` 6.2.2): its role against the profile, its verb against the type and the
//!   twin's entries, its arguments against the verb's parameters, said with the spellings of the
//!   other names of a model before the simulator builds its world.
//!
//! Each case names the old answer it catches. Every instant is on the virtual clock.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::{EventBody, LineValue, PackItem, ReadCause, ReadEvent};
use hbs_schema::{Origin, Value, Verdict};
use hbs_testkit::Bounded;

use crate::support::{self, Simulator, case_folder, supervised};

/// The answer rule of `duts/board.sim.toml` that answers the console's `version?`.
const ASKED: &str = r#"on = { role = "uart", send_line = { text = "version?" } }"#;

/// An install with the real simulator and a copy of the fixture project beside it.
fn layout(case: &Path) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(&support::in_repository("fixtures/s9/twin"), &project);
    (exe, project)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// `hbs run tests/<file>.hbt --dut duts/<dut>.dut.toml --simulated --out runs/<dut>`.
fn run(exe: &Path, project: &Path, file: &str, dut: &str) -> (Bounded, PathBuf) {
    let out = project.join("runs").join(dut);
    let ran = support::run_hbs(
        exe,
        &support::arguments(
            &project.join("tests").join(format!("{file}.hbt")),
            &project.join("duts").join(format!("{dut}.dut.toml")),
            &out,
        ),
        project,
    );
    (ran, out)
}

/// `hbs check tests/ask.hbt --dut duts/board.dut.toml`.
fn check(exe: &Path, project: &Path) -> Bounded {
    support::run_hbs(
        exe,
        &[
            OsString::from("check"),
            project.join("tests").join("ask.hbt").into_os_string(),
            OsString::from("--dut"),
            project.join("duts").join("board.dut.toml").into_os_string(),
        ],
        project,
    )
}

/// The lines of the record in `folder`.
fn record(folder: &Path) -> Vec<EventBody> {
    hbs_run_store::read_run(folder)
        .unwrap()
        .events
        .into_iter()
        .map(|event| event.body)
        .collect()
}

/// The read lines a test line asked of `main.<reading>`, in record order.
fn reads<'l>(lines: &'l [EventBody], reading: &str) -> Vec<&'l ReadEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read)
                if read.role.as_str() == "main"
                    && read.reading.as_str() == reading
                    && read.cause == ReadCause::Line =>
            {
                Some(read)
            }
            _ => None,
        })
        .collect()
}

/// A read line as its one measured value (`0.1 A`) when it was done, else as its outcome.
fn spelled(read: &ReadEvent) -> String {
    if read.outcome.as_str() != "done" {
        return read.outcome.as_str().to_owned();
    }
    let [value] = read.values.as_slice() else {
        panic!("one value: {read:?}");
    };
    assert_eq!(value.origin, Origin::Measured, "{read:?}");
    match &value.value {
        LineValue::Known(Value::Quantity(quantity)) => {
            format!("{} {}", quantity.value, quantity.unit.symbol)
        }
        other => panic!("{other:?}"),
    }
}

/// Acceptance 1 of the brief (GEN-V-12 on the std supply): with the board that draws 150 mA,
/// under a limit of 1 A the std supply reads the load and its set voltage (`0.15 A`, `12 V`) and
/// the test passes; under a limit of 100 mA the current's read line holds the limit (`0.1 A`),
/// so the test that expects the load fails, as by hand. The voltage at the limit is not made
/// up: the twin answers no value, the read's outcome is unknown with the answer as received, and
/// its line is an error (exit 2). The record's header names the std pack this build ships, 0.7.1
/// (package LIC: the supply file of 0.7.0, the license `MIT OR Apache-2.0`) with its
/// hand-computed pack digest, verified as the product's. Catches the old answer: the
/// std supply twin of 0.6.0, which reads whatever the model draws (`0.15 A` above the limit and
/// `12 V`: every test passes, exit 0), and a voltage made up at the limit.
#[test]
fn a_std_supply_at_its_current_limit_reads_the_limit_and_the_test_fails() {
    if supervised("fx_std7::a_std_supply_at_its_current_limit_reads_the_limit_and_the_test_fails") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let (ran, out) = run(&exe, &project, "std_limit", "std_load");
    let err = text(&ran.stderr);
    let folder = support::run_folder(&out);
    assert_eq!(ran.exit_code, Some(2), "{err}");
    assert_eq!(
        support::lines_of(&ran.stdout),
        support::result_lines(
            "std_load",
            &[
                "[시뮬레이션 실행] 통과: Load below the limit",
                "[시뮬레이션 실행] 실패: Load above the limit",
                "[시뮬레이션 실행] 오류: Voltage at the limit",
            ],
            &folder,
        ),
        "{err}"
    );
    let lines = record(&folder);
    let EventBody::Header(header) = &lines[0] else {
        panic!("a header first: {:?}", lines[0]);
    };
    let std: Vec<_> = header
        .packs
        .iter()
        .filter_map(|item| match item {
            PackItem::Pack(pack) if pack.id.as_str() == "std" => Some(pack),
            _ => None,
        })
        .collect();
    let [std] = std.as_slice() else {
        panic!("one std pack: {:?}", header.packs);
    };
    assert_eq!(std.version, "0.7.1");
    assert_eq!(
        std.digest.as_str(),
        "sha256:4d08d5426d064f5d497cb3749b68f7192f614f799fcc9224b451243c317939e9"
    );
    assert_eq!(std.state, "product");

    let current: Vec<String> = reads(&lines, "current").into_iter().map(spelled).collect();
    let voltage: Vec<String> = reads(&lines, "voltage").into_iter().map(spelled).collect();
    assert_eq!(current, ["0.15 A", "0.1 A"], "{lines:#?}");
    assert_eq!(voltage, ["12 V", "unknown"], "{lines:#?}");
    let Some(unknown) = reads(&lines, "voltage").into_iter().last() else {
        panic!("no voltage read: {lines:#?}");
    };
    assert!(unknown.values.is_empty(), "{unknown:?}");
    // The answer is kept as received (its text, with no value in it), under the host's word for
    // an answer it could not take as a reading's.
    let Some(detail) = unknown.detail.as_ref() else {
        panic!("no detail: {unknown:?}");
    };
    assert_eq!(detail.kind, "not_understood", "{unknown:?}");
    assert!(
        detail
            .text
            .as_deref()
            .is_some_and(|said| !said.contains('V')),
        "{unknown:?}"
    );
    let judged: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict.verdict),
            _ => None,
        })
        .collect();
    assert_eq!(
        judged,
        [Verdict::Pass, Verdict::Pass, Verdict::Fail, Verdict::Error],
        "{lines:#?}"
    );
}

/// The refusal lines `hbs check` writes about the model: each line of its error stream that
/// names one of the two spellings of a model's names.
fn model_lines(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|line| line.contains("model-role-unknown") || line.contains("model-name-unknown"))
        .collect()
}

/// Acceptance 2 of the brief (FX-TWIN request 2): `hbs check` holds the `on` of an answer rule.
/// The board's model is changed in one place per case: its answer rule names a role the profile
/// does not have (`shell`), a verb the console type does not have (`reboot`), a verb of the type
/// whose twin has no entry for it (`set_dtr`, of the group `control_lines`: never carried out,
/// so never answered), or an argument the verb does not have (`txt`). Each is said on its own
/// line with the spellings of the model's other names, `model-role-unknown: shell` or
/// `model-name-unknown: uart.<name>`, with the model file named, and the check ends 1; the
/// unchanged project checks clean (exit 0, no such line). Catches the old answer: a clean check
/// (preflight skipped the `on`), and a check that takes a verb without a twin entry.
#[test]
fn hbs_check_says_each_name_an_answer_rule_gives_that_the_profile_or_the_twin_lacks() {
    if supervised(
        "fx_std7::hbs_check_says_each_name_an_answer_rule_gives_that_the_profile_or_the_twin_lacks",
    ) {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let model = project.join("duts").join("board.sim.toml");
    let written = fs::read_to_string(&model).unwrap();
    assert_eq!(written.matches(ASKED).count(), 1, "{written}");

    let clean = check(&exe, &project);
    let said = text(&clean.stderr);
    assert_eq!(clean.exit_code, Some(0), "{said}");
    assert_eq!(model_lines(&said), Vec::<&str>::new(), "{said}");

    for (wrong, spelling, subject) in [
        (
            r#"on = { role = "shell", send_line = { text = "version?" } }"#,
            "model-role-unknown",
            "shell",
        ),
        (
            r#"on = { role = "uart", reboot = { text = "version?" } }"#,
            "model-name-unknown",
            "uart.reboot",
        ),
        (
            r#"on = { role = "uart", set_dtr = { level = "true" } }"#,
            "model-name-unknown",
            "uart.set_dtr",
        ),
        (
            r#"on = { role = "uart", send_line = { txt = "version?" } }"#,
            "model-name-unknown",
            "uart.txt",
        ),
    ] {
        fs::write(&model, written.replace(ASKED, wrong)).unwrap();
        let checked = check(&exe, &project);
        let said = text(&checked.stderr);
        assert_eq!(checked.exit_code, Some(1), "{wrong}\n{said}");
        let lines = model_lines(&said);
        let [line] = lines.as_slice() else {
            panic!("one line about the model for {wrong}: {said}");
        };
        assert!(
            line.starts_with(&format!("hbs: [사전 점검] {spelling}: {subject} (")),
            "{wrong}\n{line}"
        );
        assert!(line.contains("board.sim.toml"), "{wrong}\n{line}");
    }
}

/// Acceptance 2, the run: with the answer rule that names the verb `reboot` the console type does
/// not have, `hbs run --simulated` refuses at preflight with that subject (the record's
/// `refused` line), ends 2 and starts no simulator (no fault, no test line). Catches the old
/// answer: a run whose simulator refused to build its world (`role uart has no reboot where it is
/// used`) after it was started.
#[test]
fn a_run_with_an_answer_rule_of_a_verb_the_type_lacks_is_refused_before_the_simulator_starts() {
    if supervised(
        "fx_std7::a_run_with_an_answer_rule_of_a_verb_the_type_lacks_is_refused_before_the_simulator_starts",
    ) {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let model = project.join("duts").join("board.sim.toml");
    let written = fs::read_to_string(&model).unwrap();
    fs::write(
        &model,
        written.replace(
            ASKED,
            r#"on = { role = "uart", reboot = { text = "version?" } }"#,
        ),
    )
    .unwrap();
    let (ran, out) = run(&exe, &project, "ask", "board");
    let err = text(&ran.stderr);
    assert_eq!(ran.exit_code, Some(2), "{err}");
    assert!(
        err.contains("[사전 점검] model-name-unknown: uart.reboot"),
        "{err}"
    );
    let lines = record(&support::run_folder(&out));
    let refused: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Refused(refused) => Some(refused),
            _ => None,
        })
        .collect();
    let [refused] = refused.as_slice() else {
        panic!("one refused line: {lines:#?}");
    };
    assert_eq!(refused.stage, hbs_record::RefusalStage::Preflight);
    assert_eq!(
        refused
            .preflight
            .iter()
            .map(|refusal| (refusal.kind.as_str(), refusal.subject.as_str()))
            .collect::<Vec<_>>(),
        [("model-name-unknown", "uart.reboot")],
        "{refused:?}"
    );
    assert!(
        !lines.iter().any(|line| matches!(
            line,
            EventBody::Fault(_) | EventBody::Read(_) | EventBody::Verdict(_)
        )),
        "the simulator was not started: {lines:#?}"
    );
}
