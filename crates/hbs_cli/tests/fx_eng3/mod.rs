//! Package FX-ENG3 (FR judgment 96): the real `hbs.exe` with the real simulator on the welcome
//! example (`templates/welcome`: one console `uart`, a model that says lines), changed per case.
//!
//! - FR-ALL-06: a test of the file that the selection leaves out (one that reads `uart.number`)
//!   does not stop the chosen test, which has its verdict, exit 0.
//! - FR-ALL-07: a numeric reading of the console (`uart.number pattern=… unit=…`) is judged on
//!   the number of the line, with its unit; a line whose number cannot be read is a fail that
//!   shows that line, and a `let` of it leaves the line that reads the name not evaluated.
//! - FX-MRG request 2: a name the model gives the console's twin that the twin lacks is said by
//!   `hbs check` and refused by preflight; the simulator is not started.
//!
//! Each case names the old answer it catches.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::{EventBody, LineValue};
use hbs_schema::{Origin, Value, Verdict};
use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

/// `hbs.exe --lang en` with `args`, in `cwd`.
fn hbs(exe: &Path, args: &[OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut all = vec![OsString::from("--lang"), OsString::from("en")];
    all.extend(args.iter().cloned());
    run_bounded(exe, &all, cwd, b"", PROGRAM)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// An install with the real simulator, and the welcome example beside it with the test file
/// `test.hbt` holding `tests` and the model saying `lines` (each `(after, text)`).
fn welcome(case: &Path, tests: &str, lines: &[(&str, &str)]) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(&support::in_repository("templates/welcome"), &project);
    fs::write(project.join("test.hbt"), tests).unwrap();
    let mut model = String::from("schema = 1\n");
    for (after, line) in lines {
        model.push_str(&format!(
            "\n[[rule]]\nwhen = []\nafter = \"{after}\"\nemit = {{ role = \"uart\", line = \"{line}\" }}\n"
        ));
    }
    fs::write(project.join("board.sim.toml"), model).unwrap();
    (exe, project)
}

/// `hbs run test.hbt --dut board.dut.toml --simulated --out <out>` and `extra`.
fn run(exe: &Path, project: &Path, out: &Path, extra: &[&str]) -> Bounded {
    let mut args = vec![
        OsString::from("run"),
        project.join("test.hbt").into_os_string(),
        OsString::from("--dut"),
        project.join("board.dut.toml").into_os_string(),
        OsString::from("--simulated"),
        OsString::from("--out"),
        out.as_os_str().to_owned(),
    ];
    args.extend(extra.iter().map(OsString::from));
    hbs(exe, &args, project)
}

/// `hbs check test.hbt --dut board.dut.toml`.
fn check(exe: &Path, project: &Path) -> Bounded {
    hbs(
        exe,
        &[
            OsString::from("check"),
            project.join("test.hbt").into_os_string(),
            OsString::from("--dut"),
            project.join("board.dut.toml").into_os_string(),
        ],
        project,
    )
}

/// The verdict lines of the record of the one run in `out`: verdict, value, origin.
fn verdicts(out: &Path) -> Vec<(Verdict, Option<LineValue>, Option<Origin>)> {
    let record = hbs_run_store::read_run(&support::run_folder(out)).unwrap();
    record
        .events
        .into_iter()
        .filter_map(|event| match event.body {
            EventBody::Verdict(line) => Some((line.verdict, line.value, line.origin)),
            _ => None,
        })
        .collect()
}

/// The text of a quantity value of a verdict line, `<number> <symbol>`.
fn quantity(value: &Option<LineValue>) -> String {
    match value {
        Some(LineValue::Known(Value::Quantity(quantity))) => {
            format!("{} {}", quantity.value, quantity.unit.symbol)
        }
        other => panic!("a quantity: {other:?}"),
    }
}

const BANNER: &str = "uses console uart\n\ntest Welcome banner\n  within 1 s\n    expect uart.line contains \"READY\"\n";

const NUMBER: &str = "\ntest Voltage\n  within 1 s\n    expect uart.number pattern=\"VBAT={} mV\" unit=mV in 3 V .. 3.6 V\n";

/// FR-ALL-06, the finding's reproduction: the welcome example with a test that reads
/// `uart.number`, the run choosing `Welcome banner` only. The chosen test passes, the run ends
/// 0, and the test left out is nowhere in the output. Catches the old answer: `Unavailable
/// (uart.number: This engine version cannot read derived readings)`, a record of its header
/// only, exit 4.
#[test]
fn a_test_left_out_does_not_stop_the_chosen_one() {
    if supervised("fx_eng3::a_test_left_out_does_not_stop_the_chosen_one") {
        return;
    }
    let case = case_folder();
    let tests = format!("{BANNER}{NUMBER}");
    let (exe, project) = welcome(&case, &tests, &[("300 ms", "READY")]);
    let checked = check(&exe, &project);
    assert_eq!(checked.exit_code, Some(0), "{}", text(&checked.stderr));
    let out = case.join("runs");
    let ran = run(&exe, &project, &out, &["--test", "Welcome banner"]);
    let said = text(&ran.stdout);
    assert_eq!(ran.exit_code, Some(0), "{said}{}", text(&ran.stderr));
    assert!(said.contains("Passed: Welcome banner"), "{said}");
    assert!(!said.contains("Voltage"), "{said}");
    assert_eq!(verdicts(&out).len(), 1);
}

/// FR-ALL-07, the finding's reproduction: a numeric condition on the console. The model says
/// `VBAT=3300 mV` after `READY`; the line `expect uart.number pattern="VBAT={} mV" unit=mV in
/// 3 V .. 3.6 V` passes, and its verdict line holds 3300 mV, measured. Catches the old answer:
/// the derived reading refused by the engine, exit 4.
#[test]
fn a_numeric_reading_of_the_console_is_judged_on_its_number() {
    if supervised("fx_eng3::a_numeric_reading_of_the_console_is_judged_on_its_number") {
        return;
    }
    let case = case_folder();
    let tests = format!("uses console uart\n{NUMBER}");
    let (exe, project) = welcome(
        &case,
        &tests,
        &[("300 ms", "READY"), ("400 ms", "VBAT=3300 mV")],
    );
    let checked = check(&exe, &project);
    assert_eq!(checked.exit_code, Some(0), "{}", text(&checked.stderr));
    let out = case.join("runs");
    let ran = run(&exe, &project, &out, &[]);
    let said = text(&ran.stdout);
    assert_eq!(ran.exit_code, Some(0), "{said}{}", text(&ran.stderr));
    assert!(said.contains("Passed: Voltage"), "{said}");
    let found = verdicts(&out);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, Verdict::Pass);
    assert_eq!(quantity(&found[0].1), "3300 mV");
    assert_eq!(found[0].2, Some(Origin::Measured));
}

/// FR-ALL-07 (판단 3): the model says `VBAT=?? mV`, a line about the reading whose number cannot
/// be read. The `expect` fails and its verdict line holds that line's text, measured; a `let`
/// of the reading in the same window fails the same way, and the line that reads its name is
/// not evaluated. The run ends 1. Nothing is read as 0 or as a pass. Catches: an unread line
/// taken as a number (0 would pass `in -1 V .. 1 V`), a fail without the line that made it.
#[test]
fn a_line_whose_number_cannot_be_read_fails_with_the_line() {
    if supervised("fx_eng3::a_line_whose_number_cannot_be_read_fails_with_the_line") {
        return;
    }
    let case = case_folder();
    let tests = "uses console uart\n\ntest Zero\n  within 1 s\n    expect uart.number pattern=\"VBAT={} mV\" unit=mV in -1 V .. 1 V\n    let v = uart.number pattern=\"VBAT={} mV\" unit=mV\n  expect $v in 3 V .. 3.6 V\n";
    let (exe, project) = welcome(&case, tests, &[("400 ms", "VBAT=?? mV")]);
    let out = case.join("runs");
    let ran = run(&exe, &project, &out, &[]);
    let said = text(&ran.stdout);
    assert_eq!(ran.exit_code, Some(1), "{said}{}", text(&ran.stderr));
    assert!(said.contains("Failed: Zero"), "{said}");
    let found = verdicts(&out);
    let unread = Some(LineValue::Known(Value::Text("VBAT=?? mV".to_owned())));
    assert_eq!(
        found,
        [
            (Verdict::Fail, unread.clone(), Some(Origin::Measured)),
            (Verdict::Fail, unread, Some(Origin::Measured)),
            (
                Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::EarlierFailure),
                None,
                None
            ),
        ]
    );
}

/// FX-MRG request 2: the model's rule reads `uart.stat`, a reading the console's twin does not
/// have. `hbs check` says `model-name-unknown: uart.stat` with the model file and ends 1; `hbs
/// run` refuses at preflight with the same subject (the record's `refused` line), ends 2 and
/// starts no simulator (no fault of a handshake). Catches: the old answers, a clean check and a
/// run that ended in a failed handshake with the simulator's words only.
#[test]
fn a_model_name_the_twin_lacks_is_refused_before_the_simulator_starts() {
    if supervised("fx_eng3::a_model_name_the_twin_lacks_is_refused_before_the_simulator_starts") {
        return;
    }
    let case = case_folder();
    let (exe, project) = welcome(&case, BANNER, &[("300 ms", "READY")]);
    let model = project.join("board.sim.toml");
    let written = fs::read_to_string(&model).unwrap();
    fs::write(
        &model,
        written.replace("when = []", "when = [\"uart.stat == open\"]"),
    )
    .unwrap();
    let checked = check(&exe, &project);
    let said = text(&checked.stderr);
    assert_eq!(checked.exit_code, Some(1), "{said}");
    let line = said
        .lines()
        .find(|line| line.contains("model-name-unknown"))
        .unwrap_or_else(|| panic!("{said}"));
    assert!(
        line.starts_with("hbs: [Preflight] model-name-unknown: uart.stat (named in the model ")
            && line.contains("board.sim.toml"),
        "{line}"
    );
    let out = case.join("runs");
    let ran = run(&exe, &project, &out, &[]);
    let said = text(&ran.stderr);
    assert_eq!(ran.exit_code, Some(2), "{said}");
    assert!(
        said.contains("[Preflight] model-name-unknown: uart.stat"),
        "{said}"
    );
    let record = hbs_run_store::read_run(&support::run_folder(&out)).unwrap();
    let refused: Vec<_> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Refused(refused) => Some(refused),
            _ => None,
        })
        .collect();
    let [refused] = refused.as_slice() else {
        panic!("one refused line: {refused:?}");
    };
    assert_eq!(refused.stage, hbs_record::RefusalStage::Preflight);
    assert!(
        refused
            .preflight
            .iter()
            .any(|refusal| refusal.kind == "model-name-unknown" && refusal.subject == "uart.stat"),
        "{refused:?}"
    );
    assert!(
        !record
            .events
            .iter()
            .any(|event| matches!(event.body, EventBody::Fault(_))),
        "the simulator was not started"
    );
}
