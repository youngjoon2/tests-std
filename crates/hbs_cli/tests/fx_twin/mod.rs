//! Package FX-TWIN (judgment 99, GEN-R-10 and GEN-V-11): a board model that answers what a test
//! sends. The project is `fixtures/s9/twin`: the std roles `main` (supply), `uart` (console) and
//! `bus` (CAN), and two profiles. `board`'s model answers `uart.send_line text="version?"` with
//! the line `version 1.0` 20 ms later and the request frame `0x7E0` with the frame `0x7E8` 10 ms
//! later, once per request, while the board is powered (an answer rule, `hbs_bench.md` 5.5,
//! `hbs_sim.md` 6.5). `mute` extends it with a model that boots and answers nothing.
//!
//! GEN-V-12: the profile `load` has one role `main` of the project pack's supply type `rig.psu`,
//! whose twin holds its load at its current limit (further cases of a twin reading,
//! `hbs_catalog.md` 16.6.1, `hbs_sim.md` 5.6); its board draws 150 mA once powered
//! (`tests/limit.hbt`). The std supply is not changed by this package (its report says why).
//!
//! Each case runs the real `hbs.exe` with the real simulator and names the old answer it
//! catches. Every instant is on the virtual clock and written by hand.

use std::path::{Path, PathBuf};

use hbs_record::{EventBody, LineValue, ReadEvent, StreamItemLine, VerdictEvent};
use hbs_schema::{ClockName, Nanos, NotEvaluatedReason, Origin, Value, Verdict};

use crate::support::{self, Simulator, case_folder, supervised};

/// One millisecond on the virtual clock.
const MS: u64 = 1_000_000;

/// The answer of the console, as the model writes it.
const VERSION: &str = "version 1.0";

/// An install with the real simulator and a copy of the fixture project beside it.
fn layout(case: &Path) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(&support::in_repository("fixtures/s9/twin"), &project);
    (exe, project)
}

/// `hbs run tests/ask.hbt --dut duts/<dut>.dut.toml --simulated`: its exit code, its result
/// lines, its error stream and its run folder.
fn run(exe: &Path, project: &Path, dut: &str) -> (Option<i64>, Vec<String>, String, PathBuf) {
    run_file(exe, project, "ask", dut)
}

/// `hbs run tests/<file>.hbt --dut duts/<dut>.dut.toml --simulated`.
fn run_file(
    exe: &Path,
    project: &Path,
    file: &str,
    dut: &str,
) -> (Option<i64>, Vec<String>, String, PathBuf) {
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
    let err = String::from_utf8(ran.stderr.clone()).unwrap();
    (
        ran.exit_code,
        support::lines_of(&ran.stdout),
        err,
        support::run_folder(&out),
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

fn verdicts(lines: &[EventBody]) -> Vec<&VerdictEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict),
            _ => None,
        })
        .collect()
}

/// The fields of every stream item of the record, with the instant of its message, in record
/// order.
fn items(lines: &[EventBody]) -> Vec<(Nanos, Vec<(String, LineValue)>)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Stream(stream) => Some(stream),
            _ => None,
        })
        .flat_map(|stream| {
            stream.items.iter().filter_map(|item| match item {
                StreamItemLine::Understood {
                    t,
                    clock,
                    origin,
                    data,
                } => {
                    assert_eq!(*clock, ClockName::Virtual, "{item:?}");
                    assert_eq!(*origin, Origin::Measured, "{item:?}");
                    assert_eq!(t.earliest, Some(t.latest), "{item:?}");
                    Some((
                        t.latest,
                        data.iter()
                            .map(|(field, value)| (field.as_str().to_owned(), value.clone()))
                            .collect(),
                    ))
                }
                StreamItemLine::Raw(_) => None,
            })
        })
        .collect()
}

fn known(value: Value) -> LineValue {
    LineValue::Known(value)
}

fn text(said: &str) -> LineValue {
    known(Value::Text(said.to_owned()))
}

/// A verdict decided by its answer: a pass whose window starts at the request (the send's
/// instant) and whose evidence is the answer, `delay` after it.
fn answered(verdict: &VerdictEvent, delay: u64, value: LineValue) {
    assert_eq!(verdict.verdict, Verdict::Pass, "{verdict:?}");
    let window = verdict.window.unwrap_or_else(|| panic!("{verdict:?}"));
    let evidence = verdict.evidence.unwrap_or_else(|| panic!("{verdict:?}"));
    assert_eq!(window.end.0 - window.start.0, 100 * MS, "{verdict:?}");
    assert_eq!(evidence.latest.0, window.start.0 + delay, "{verdict:?}");
    assert_eq!(evidence.earliest, Some(evidence.latest), "{verdict:?}");
    assert_eq!(verdict.value, Some(value), "{verdict:?}");
    assert_eq!(verdict.clock, Some(ClockName::Virtual), "{verdict:?}");
}

/// Acceptance 1 of the brief (GEN-R-10, GEN-V-11): with the board that answers, the console
/// test, the test that asks twice and the CAN request all pass (exit 0). Each verdict's evidence
/// is the answer its request got, the model's delay after the request (20 ms for the console,
/// 10 ms for the bus): the second request of `twice` is answered again, not by the first answer.
/// The record holds the three answer lines and the response frame (`0x7E8` = 2024) as items of
/// the console's and the bus's streams, at those instants. Catches the old answer: the console
/// and CAN twins and the model did not react to a send (no line, no frame: the tests failed),
/// and a model that answers once per activation (the second request of `twice` would fail).
#[test]
fn a_board_that_answers_passes_each_request_with_its_answer_in_the_record() {
    if supervised("fx_twin::a_board_that_answers_passes_each_request_with_its_answer_in_the_record")
    {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let (code, out, err, folder) = run(&exe, &project, "board");
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        out,
        support::result_lines(
            "board",
            &[
                "[시뮬레이션 실행] 통과: Shell answers its version",
                "[시뮬레이션 실행] 통과: Asked twice, answered twice",
                "[시뮬레이션 실행] 통과: Diagnostic request on the bus",
            ],
            &folder,
        ),
        "{err}"
    );
    let lines = record(&folder);
    let verdicts = verdicts(&lines);
    assert_eq!(verdicts.len(), 4, "{lines:#?}");
    for verdict in &verdicts[..3] {
        answered(verdict, 20 * MS, text(VERSION));
    }
    answered(
        verdicts[3],
        10 * MS,
        known(Value::Bytes(vec![0x02, 0x50, 0x01])),
    );
    let answers: Vec<_> = items(&lines)
        .into_iter()
        .filter(|(_, data)| {
            data.iter()
                .any(|(_, value)| *value == text(VERSION) || *value == known(Value::Int(0x7E8)))
        })
        .collect();
    let evidence = |at: usize| Nanos(verdicts[at].evidence.unwrap().latest.0);
    assert_eq!(
        answers,
        [
            (evidence(0), vec![("text".to_owned(), text(VERSION))]),
            (evidence(1), vec![("text".to_owned(), text(VERSION))]),
            (evidence(2), vec![("text".to_owned(), text(VERSION))]),
            (
                evidence(3),
                vec![
                    ("id".to_owned(), known(Value::Int(0x7E8))),
                    (
                        "data".to_owned(),
                        known(Value::Bytes(vec![0x02, 0x50, 0x01]))
                    ),
                    ("dlc".to_owned(), known(Value::Int(3))),
                ]
            ),
        ],
        "{lines:#?}"
    );
    assert!(evidence(0) < evidence(1) && evidence(1) < evidence(2));
}

/// Acceptance 1, its second half: the same tests with the board that answers nothing fail, each
/// at the window that waits for the answer, judged to the window's end with no evidence (the
/// banner the board prints is the only line in the console's window, and no frame comes); the
/// second request of `twice` is not evaluated after the first failed (exit 1). No answer line or
/// response frame is in the record. Catches a simulation that passes a test whose board does not
/// answer, and a failure without its reason (a window that is not judged to its end).
#[test]
fn the_same_tests_fail_with_a_board_that_answers_nothing() {
    if supervised("fx_twin::the_same_tests_fail_with_a_board_that_answers_nothing") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let (code, out, err, folder) = run(&exe, &project, "mute");
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(
        out,
        support::result_lines(
            "mute",
            &[
                "[시뮬레이션 실행] 실패: Shell answers its version",
                "[시뮬레이션 실행] 실패: Asked twice, answered twice",
                "[시뮬레이션 실행] 실패: Diagnostic request on the bus",
            ],
            &folder,
        ),
        "{err}"
    );
    let lines = record(&folder);
    let verdicts = verdicts(&lines);
    let judged: Vec<_> = verdicts.iter().map(|verdict| verdict.verdict).collect();
    assert_eq!(
        judged,
        [
            Verdict::Fail,
            Verdict::Fail,
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            Verdict::Fail
        ],
        "{lines:#?}"
    );
    for at in [0, 1, 3] {
        let verdict = verdicts[at];
        let window = verdict.window.unwrap_or_else(|| panic!("{verdict:?}"));
        assert_eq!(window.end.0 - window.start.0, 100 * MS, "{verdict:?}");
        assert_eq!(verdict.through, Some(window.end), "{verdict:?}");
        assert_eq!(verdict.evidence, None, "{verdict:?}");
    }
    assert!(
        items(&lines).iter().all(|(_, data)| data
            .iter()
            .all(|(_, value)| *value != text(VERSION) && *value != known(Value::Int(0x7E8)))),
        "{lines:#?}"
    );
}

/// The read lines of `main.<reading>` in the record, in record order.
fn reads<'l>(lines: &'l [EventBody], reading: &str) -> Vec<&'l ReadEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Read(read)
                if read.role.as_str() == "main" && read.reading.as_str() == reading =>
            {
                Some(read)
            }
            _ => None,
        })
        .collect()
}

/// The one value of a read line that was done, as its spelling (`0.1 A`, `cc`).
fn read_value(read: &ReadEvent) -> String {
    assert_eq!(read.outcome.as_str(), "done", "{read:?}");
    let [value] = read.values.as_slice() else {
        panic!("one value: {read:?}");
    };
    assert_eq!(value.origin, Origin::Measured, "{read:?}");
    match &value.value {
        LineValue::Known(Value::Quantity(quantity)) => {
            format!("{} {}", quantity.value, quantity.unit.symbol)
        }
        LineValue::Known(Value::Word(word)) => word.as_str().to_owned(),
        other => panic!("{other:?}"),
    }
}

/// Acceptance 2 of the brief (GEN-V-12): with the board that draws 150 mA, under a limit of 1 A
/// the supply reads the load and its setting (`cv`, `0.15 A`, `12 V`) and the test passes; under
/// a limit of 100 mA the record shows that the supply is at its limit: the mode reads `cc` and
/// the current reads the limit (`0.1 A`), so the test that expects the load fails, as by hand.
/// The voltage at the limit is not made up: the twin answers no value, the read's outcome is
/// unknown with the answer as received, and its line is an error (exit 2). Catches the old
/// answer: a supply twin that reads whatever the model draws (`0.15 A` above the limit, the test
/// passes), and a voltage made up at the limit (`12 V` or `0 V`).
#[test]
fn a_supply_at_its_current_limit_reads_the_limit_and_the_test_fails() {
    if supervised("fx_twin::a_supply_at_its_current_limit_reads_the_limit_and_the_test_fails") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let (code, out, err, folder) = run_file(&exe, &project, "limit", "load");
    assert_eq!(code, Some(2), "{err}");
    assert_eq!(
        out,
        support::result_lines(
            "load",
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
    let spelled = |reading: &str| -> Vec<String> {
        reads(&lines, reading)
            .into_iter()
            .filter(|read| read.cause == hbs_record::ReadCause::Line)
            .map(|read| {
                if read.outcome.as_str() == "done" {
                    read_value(read)
                } else {
                    read.outcome.as_str().to_owned()
                }
            })
            .collect()
    };
    assert_eq!(spelled("mode"), ["cv", "cc"], "{lines:#?}");
    assert_eq!(spelled("current"), ["0.15 A", "0.1 A"], "{lines:#?}");
    assert_eq!(spelled("voltage"), ["12 V", "unknown"], "{lines:#?}");
    let unknown = reads(&lines, "voltage")
        .into_iter()
        .rfind(|read| read.cause == hbs_record::ReadCause::Line)
        .unwrap();
    assert!(unknown.values.is_empty(), "{unknown:?}");
    // The answer is kept as received (its text, with no value in it), under the host's word for
    // an answer it could not take as a reading's.
    let detail = unknown.detail.as_ref().unwrap();
    assert_eq!(detail.kind, "not_understood", "{unknown:?}");
    assert!(
        detail
            .text
            .as_deref()
            .is_some_and(|text| !text.contains('V')),
        "{unknown:?}"
    );
    let judged: Vec<_> = verdicts(&lines)
        .iter()
        .map(|verdict| verdict.verdict)
        .collect();
    assert_eq!(
        judged,
        [
            Verdict::Pass,
            Verdict::Pass,
            Verdict::Pass,
            Verdict::Fail,
            Verdict::Fail,
            Verdict::Error,
        ],
        "{lines:#?}"
    );
}
