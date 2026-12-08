//! Record version 6 (contract change SLOT-C, package SLOT-N2, ADR 0067; `hbs_record.md` "기록
//! 판 6"): the fold of a step's slot (rules 1 to 4), the version's members and spellings in the
//! records of earlier versions, the hand cases of the record versions, and the reports of export
//! version 3 and line report version 2 (`fixtures/s13/slot/export/headers.txt`). The records are
//! built by hand here.

use hbs_record::version6::{Overrun, OverrunCause, SlotAnchor, SlotEvent};
use hbs_record::{
    Enter, Event, EventBody, ExitCode, ExportError, ExportFormat, ExportSource, Flow, FoldError,
    Header, Leave, LineOutcome, MarkEvent, Mode, RECORD_VERSION, RECORD_VERSIONS_READ, RecordLines,
    ScopeKind, StreamRef, VerdictEvent, VerdictNote, exit_code, export, export_lines, fold,
};
use hbs_schema::fixtures::step;
use hbs_schema::{ClockName, Digest, Nanos, ScopeSeg, StepRef, TimeSpan, Verdict};
use hbs_text::TextDocument;

use crate::support::record::{enter, file, header_version, leave, numbered, test_step};

const VERSIONS: &str = include_str!("../../../../fixtures/s15/record7/record-version.cases");
const HEADERS: &str = include_str!("../../../../fixtures/s13/slot/export/headers.txt");

/// The test file of these records: test 1 at line 10, its step at line 12, the `slot` line at 13
/// and the lines under it from 14.
const TEXT: &str = "\n\n\n\n\n\n\n\n\ntest Test 1\n  on fail continue\n  step s\n    slot 10 ms\n      expect bus.frame id=0x100\n      never bus.frame id=0x1FF\n      expect bus.state == on at end\n    bus.send id=0x100 data=hex\"01\"\n  step t\n    slot 10 ms\n";

/// The step of the step scope `k` of test 1, at `line`.
fn in_step(k: u32, line: u32) -> StepRef {
    step(
        &file(),
        line,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(k)],
    )
}

fn enter_step(k: u32, line: u32) -> EventBody {
    EventBody::Enter(Enter {
        step: in_step(k, line),
        scope: ScopeKind::Step,
        title: Some("s".to_owned()),
        at: Nanos(0),
        clock: ClockName::Virtual,
        iter: None,
    })
}

fn leave_step(k: u32, line: u32, flow: Flow) -> EventBody {
    EventBody::Leave(Leave {
        step: in_step(k, line),
        scope: ScopeKind::Step,
        flow,
        at: Nanos(12_000_000),
        clock: ClockName::Virtual,
        reason: None,
    })
}

/// A verdict line under the slot of step 1.
fn verdict(line: u32, mode: Mode, verdict: Verdict, notes: Vec<VerdictNote>) -> VerdictEvent {
    VerdictEvent {
        step: in_step(1, line),
        unrun: None,
        mode,
        ordinal: None,
        window: Some(TimeSpan {
            start: Nanos(0),
            end: Nanos(10_000_000),
        }),
        evidence: None,
        clock: Some(ClockName::Virtual),
        value: None,
        origin: None,
        computed_from: None,
        samples: 0,
        gap: None,
        read_late: None,
        verdict,
        hold: None,
        through: None,
        notes,
        basis: None,
    }
}

/// The `slot` line of step 1: kept until `held_to`, or overran, or neither (cut).
fn slot(held_to: Option<u64>, overrun: Option<Overrun>) -> SlotEvent {
    SlotEvent {
        step: in_step(1, 13),
        length: 10_000_000,
        anchor: SlotAnchor::Start,
        nominal: TimeSpan {
            start: Nanos(0),
            end: Nanos(10_000_000),
        },
        lines_done: Nanos(12_000_000),
        held_to: held_to.map(Nanos),
        overrun,
        clock: ClockName::Virtual,
    }
}

/// The overrun of the lines, the line at 17 running at E.
fn late_lines() -> Overrun {
    Overrun {
        by: 2_000_000,
        cause: OverrunCause::Lines,
        step: Some(in_step(1, 17)),
    }
}

/// A record of `version`: test 1 and its step 1 around `lines`, the step left with `flow`.
fn record(version: u32, lines: Vec<EventBody>, flow: Flow) -> Vec<Event> {
    let mut bodies = vec![header_version(version), enter(1), enter_step(1, 12)];
    bodies.extend(lines);
    bodies.push(leave_step(1, 12, flow));
    bodies.push(leave(1, Flow::RanToEnd));
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

/// The lines of an overran slot whose lines pass: two verdicts with the note, the `slot` line.
fn overran() -> Vec<EventBody> {
    vec![
        EventBody::Verdict(verdict(
            14,
            Mode::Expect,
            Verdict::Pass,
            vec![VerdictNote::SlotOverrun],
        )),
        EventBody::Verdict(verdict(
            15,
            Mode::Never,
            Verdict::Pass,
            vec![VerdictNote::StimulusUnconfirmed, VerdictNote::SlotOverrun],
        )),
        EventBody::Slot(slot(None, Some(late_lines()))),
    ]
}

fn misplaced(events: &[Event]) -> bool {
    matches!(fold(events), Err(FoldError::Misplaced { .. }))
}

/// Rules 1 and 3, and J164: a `slot` line right before its step's `leave` folds; an overran
/// slot is the test's warning with the step of its `slot` line, and its lines keep their notes;
/// the verdict and the exit code are the lines', a pass and 0. Catches an overrun that turns a
/// verdict or the exit code, a warning lost in the fold, notes dropped from a line's result.
#[test]
fn an_overran_slot_is_a_warning_of_its_test() {
    let events = record(RECORD_VERSION, overran(), Flow::RanToEnd);
    let result = fold(&events).unwrap_or_else(|error| panic!("{error:?}"));
    let [test] = result.tests.as_slice() else {
        panic!("one test");
    };
    assert_eq!(test.verdict, Verdict::Pass);
    assert_eq!(test.slot_overruns, [(in_step(1, 13), late_lines())]);
    let notes: Vec<&[VerdictNote]> = test
        .lines
        .iter()
        .map(|line| line.notes.as_slice())
        .collect();
    assert_eq!(
        notes,
        [
            &[VerdictNote::SlotOverrun][..],
            &[VerdictNote::StimulusUnconfirmed, VerdictNote::SlotOverrun][..]
        ]
    );
    assert_eq!(exit_code(&result), ExitCode::Clean);
}

/// Rules 1 and 2: a `slot` line stands in the innermost open step scope, at that scope's path,
/// right before its `leave`; `held_to` and `overrun` never together; a cut slot's step is not
/// left `ran_to_end`. Catches a `slot` line read in the body or in another scope, a line between
/// it and the `leave`, a slot both kept and overran, and a cut slot whose step ran to its end.
#[test]
fn a_slot_line_stands_right_before_the_leave_of_its_step() {
    let kept = || EventBody::Slot(slot(Some(10_000_000), None));
    assert!(fold(&record(RECORD_VERSION, vec![kept()], Flow::RanToEnd)).is_ok());
    // A line between the `slot` line and the `leave`.
    let between = vec![
        kept(),
        EventBody::Verdict(verdict(14, Mode::Expect, Verdict::Pass, Vec::new())),
    ];
    assert!(misplaced(&record(RECORD_VERSION, between, Flow::RanToEnd)));
    // In the test's body, outside the step.
    let mut body = slot(Some(10_000_000), None);
    body.step = test_step(1);
    assert!(misplaced(&record(
        RECORD_VERSION,
        vec![EventBody::Slot(body)],
        Flow::RanToEnd
    )));
    // At another step's path.
    let mut other = slot(Some(10_000_000), None);
    other.step = in_step(2, 19);
    assert!(misplaced(&record(
        RECORD_VERSION,
        vec![EventBody::Slot(other)],
        Flow::RanToEnd
    )));
    // Both kept and overran.
    let both = EventBody::Slot(slot(Some(10_000_000), Some(late_lines())));
    assert!(misplaced(&record(
        RECORD_VERSION,
        vec![both],
        Flow::RanToEnd
    )));
    // Cut: neither; its step is left on a stop, not `ran_to_end`.
    let cut = || EventBody::Slot(slot(None, None));
    assert!(misplaced(&record(
        RECORD_VERSION,
        vec![cut()],
        Flow::RanToEnd
    )));
    assert!(fold(&record(RECORD_VERSION, vec![cut()], Flow::StoppedOnFail)).is_ok());
}

/// Rule 4: `ordinal` stands with the mode `expect` only and `read_late` with `expect_at_end`
/// only, and neither changes the verdict. Catches an ordinal read on a `never`, the lateness of
/// a read on a window line, and a verdict changed by either.
#[test]
fn ordinal_and_read_late_stand_with_their_modes() {
    let with = |mode, ordinal, read_late| {
        let mut line = verdict(14, mode, Verdict::Fail, Vec::new());
        line.ordinal = ordinal;
        line.read_late = read_late;
        record(
            RECORD_VERSION,
            vec![
                EventBody::Verdict(line),
                EventBody::Slot(slot(Some(10_000_000), None)),
            ],
            Flow::StoppedOnFail,
        )
    };
    let folded = fold(&with(Mode::Expect, Some(2), None)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(folded.tests[0].lines[0].verdict, Verdict::Fail);
    assert!(fold(&with(Mode::ExpectAtEnd, None, Some(0))).is_ok());
    assert!(misplaced(&with(Mode::Never, Some(1), None)));
    assert!(misplaced(&with(Mode::Expect, None, Some(0))));
    assert!(misplaced(&with(Mode::ExpectAtEnd, Some(1), None)));
}

/// The lines, members and spellings of version 6 stand in no record of version 1 to 5: a `slot`
/// line, an end read, the note `slot_overrun`, `ordinal`, `read_late` (`Misplaced`); a barrier of
/// the next slot of the grid named by a step not entered yet stands in a record of version 6
/// only. Catches a record of an earlier version read with a line it cannot have.
#[test]
fn the_lines_of_version_6_stand_in_no_earlier_record() {
    let kept = EventBody::Slot(slot(Some(10_000_000), None));
    let at_end = EventBody::Verdict(verdict(16, Mode::ExpectAtEnd, Verdict::Pass, Vec::new()));
    let noted = EventBody::Verdict(verdict(
        14,
        Mode::Expect,
        Verdict::Pass,
        vec![VerdictNote::SlotOverrun],
    ));
    let mut ordered = verdict(14, Mode::Expect, Verdict::Pass, Vec::new());
    ordered.ordinal = Some(1);
    let mut late = verdict(16, Mode::ExpectAtEnd, Verdict::Pass, Vec::new());
    late.read_late = Some(0);
    let next = EventBody::Mark(MarkEvent {
        stream: StreamRef(1),
        step: in_step(2, 19),
        mark_seq: Some(0),
        t: Some(TimeSpan {
            start: Nanos(0),
            end: Nanos(0),
        }),
        clock: Some(ClockName::Virtual),
        outcome: LineOutcome::Done,
        detail: None,
    });
    let cases = [
        vec![kept],
        vec![at_end],
        vec![noted],
        vec![EventBody::Verdict(ordered)],
        vec![EventBody::Verdict(late)],
        vec![next],
    ];
    for lines in cases {
        assert!(
            fold(&record(RECORD_VERSION, lines.clone(), Flow::RanToEnd)).is_ok(),
            "{lines:?}"
        );
        for version in RECORD_VERSIONS_READ
            .into_iter()
            .filter(|version| *version < 6)
        {
            assert!(
                misplaced(&record(version, lines.clone(), Flow::RanToEnd)),
                "version {version}: {lines:?}"
            );
        }
    }
}

/// A barrier at `step` (the next slot's preparation).
fn barrier(step: StepRef) -> EventBody {
    EventBody::Mark(MarkEvent {
        stream: StreamRef(1),
        step,
        mark_seq: Some(0),
        t: Some(TimeSpan {
            start: Nanos(0),
            end: Nanos(0),
        }),
        clock: Some(ClockName::Virtual),
        outcome: LineOutcome::Done,
        detail: None,
    })
}

/// Round 3 of package SLOT-N2 (J192 judgment 9): in a record of version 6, a barrier inside an
/// open step stands there when it names a line of that step, or a line of the step right after
/// it in the same list (the next slot of the grid, not entered yet); a line of any other step
/// not entered (two ahead, a step of another test, another file) is `Misplaced`. Catches the
/// placement of the version widened to every unentered descendant of the open scopes.
#[test]
fn a_barrier_names_its_step_or_the_next_one_only() {
    let folds = |step: StepRef| fold(&record(RECORD_VERSION, vec![barrier(step)], Flow::RanToEnd));
    assert!(folds(in_step(1, 14)).is_ok());
    assert!(folds(in_step(2, 20)).is_ok());
    for refused in [
        in_step(3, 22),
        step(
            &file(),
            20,
            &[ScopeSeg::File, ScopeSeg::Test(2), ScopeSeg::Step(2)],
        ),
        step(
            &hbs_schema::fixtures::digest('2'),
            20,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(2)],
        ),
    ] {
        assert!(
            matches!(folds(refused.clone()), Err(FoldError::Misplaced { .. })),
            "{refused:?}"
        );
    }
}
/// The hand cases of the record versions (`fixtures/s15/record7/record-version.cases`): the
/// header of this version begins with the last case, and the versions of the cases before it
/// are read. Catches a version raised without its case, and a case of a version the fold no
/// longer reads.
#[test]
fn the_record_version_cases_name_this_version_last() {
    let mut cases = VERSIONS.lines();
    assert_eq!(cases.next(), Some("hbs-record-version 2"));
    let cases: Vec<&str> = cases.collect();
    let version = |case: &str| -> u32 {
        // The head of a header line ends in the member of the record version and its comma.
        case.trim_end_matches(',')
            .rsplit(':')
            .next()
            .unwrap_or_default()
            .parse()
            .unwrap_or_else(|_| panic!("{case}"))
    };
    let versions: Vec<u32> = cases.iter().map(|case| version(case)).collect();
    assert_eq!(versions.last(), Some(&RECORD_VERSION));
    assert!(versions.iter().all(|v| RECORD_VERSIONS_READ.contains(v)));
}

/// A loader that gives [`TEXT`] as the copy of the test file.
fn copy(asked: &Digest) -> Result<ExportSource, ExportError> {
    Ok(ExportSource {
        digest: asked.clone(),
        document: TextDocument::parse(TEXT.as_bytes()).unwrap_or_else(|error| panic!("{error:?}")),
    })
}

/// The header of a record of this version whose test file is [`file`].
fn header_of_this_version() -> Header {
    let EventBody::Header(mut header) = header_version(RECORD_VERSION) else {
        panic!("a header");
    };
    for input in &mut header.inputs {
        input.input = file();
    }
    header
}

/// Round 3 of package SLOT-N2 (F5): a slot of a file's setup (a group's step it calls) that did
/// not keep its time is a warning of the run: in CSV the `[run]` row's cell `warnings`, a row of
/// its own when the run has no issue (empty verdict); in JUnit a property `warning` of the
/// suite. Catches a file scope's overrun folded nowhere and left out of both reports.
#[test]
fn an_overran_slot_of_a_file_scope_is_a_warning_of_the_run() {
    let events = record(RECORD_VERSION, Vec::new(), Flow::RanToEnd);
    let header = header_of_this_version();
    let mut run = fold(&events).unwrap_or_else(|error| panic!("{error:?}"));
    run.files.push(hbs_record::FileResult {
        input: file(),
        setup_failed: false,
        cleanup_failed: false,
        engine_released: false,
        slot_overruns: vec![(in_step(1, 13), late_lines())],
        setup: None,
        teardown: None,
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    });
    let warning = "slot_overrun:13:2000000:lines";
    let csv = export(&header, &run, ExportFormat::Csv, copy).unwrap_or_else(|e| panic!("{e:?}"));
    let rows: Vec<&str> = csv.split("\r\n").collect();
    let run_row = rows
        .iter()
        .find(|row| row.starts_with("3,run,"))
        .unwrap_or_else(|| panic!("{csv}"));
    assert!(run_row.ends_with(&format!(",{warning}")), "{run_row}");
    let cells: Vec<&str> = run_row.split(',').collect();
    assert_eq!((cells[8], cells[9]), ("", ""), "{run_row}");
    let xml = export(&header, &run, ExportFormat::Junit, copy).unwrap_or_else(|e| panic!("{e:?}"));
    let property =
        format!("    <property name=\"warning\" value=\"{warning}\"/>\n  </properties>\n");
    assert!(xml.contains(&property), "{xml}");
    assert!(!xml.contains("[run]"), "{xml}");
}
/// The heads of export version 3 and of line report version 2 are the hand heads of
/// `export/headers.txt`, and an overran slot is the test's warning: the CSV cell `warnings`
/// and, in JUnit, a property of the test case, both `slot_overrun:<slot line>:<ns>:<cause>`.
/// Catches a column out of place, a warning written as a verdict, and a warning lost.
#[test]
fn an_overran_slot_is_a_warning_in_both_reports() {
    let hand = |key: &str| -> &str {
        HEADERS
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key} ")))
            .unwrap_or_else(|| panic!("no {key} in headers.txt"))
    };
    let events = record(RECORD_VERSION, overran(), Flow::RanToEnd);
    let header = header_of_this_version();
    let run = fold(&events).unwrap_or_else(|error| panic!("{error:?}"));
    let csv = export(&header, &run, ExportFormat::Csv, copy).unwrap_or_else(|e| panic!("{e:?}"));
    let mut rows = csv.split("\r\n");
    assert_eq!(rows.next(), Some(hand("csv")));
    let test_row = rows.next().unwrap_or_else(|| panic!("{csv}"));
    assert!(test_row.starts_with("3,test,"), "{test_row}");
    let warning = "slot_overrun:13:2000000:lines";
    assert!(test_row.ends_with(&format!(",{warning}")), "{test_row}");
    assert_eq!(hand("warning"), "slot_overrun:6:2000000:lines");
    let xml = export(&header, &run, ExportFormat::Junit, copy).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        xml.contains("<property name=\"export_version\" value=\"3\"/>"),
        "{xml}"
    );
    let property = hand("junit").replace(hand("warning"), warning);
    assert!(
        xml.contains(&format!(
            " checks=\"2\">\n    <properties>\n      {property}\n    </properties>\n  </testcase>\n"
        )),
        "{xml}"
    );
    let mut lines = RecordLines::new();
    for line in &events {
        lines.push(line);
    }
    let report =
        export_lines(&header, &run, &lines, copy).unwrap_or_else(|error| panic!("{error:?}"));
    let rows: Vec<&str> = report.split("\r\n").collect();
    assert_eq!(rows[0], hand("lines"));
    assert!(rows[1].ends_with(",slot_overrun"), "{}", rows[1]);
    assert!(
        rows[2].ends_with(",stimulus_unconfirmed;slot_overrun"),
        "{}",
        rows[2]
    );
    // The `slot` line's row: its kind, the line and its text, the cause as the reason, the
    // overrun in ns as the value, the nominal interval, its clock and the note; the cells of a
    // verdict and of a bound empty.
    let cells: Vec<&str> = rows[3].split(',').collect();
    assert_eq!(cells.len(), 33, "{}", rows[3]);
    assert_eq!(
        (cells[0], cells[8], cells[9], cells[12], cells[13]),
        ("2", "5", "slot", "13", "slot 10 ms"),
        "{}",
        rows[3]
    );
    assert_eq!(&cells[14..17], ["", "", ""], "{}", rows[3]);
    assert_eq!(&cells[17..20], ["lines", "2000000", "ns"], "{}", rows[3]);
    assert!(
        cells[20..29].iter().all(|cell| cell.is_empty()),
        "{}",
        rows[3]
    );
    assert_eq!(
        &cells[29..33],
        ["virtual", "0", "10000000", "slot_overrun"],
        "{}",
        rows[3]
    );
}

/// The overran slots of a file's setup and of its teardown are both warnings of the file, in record
/// order, and so are a run suite's. Catches the teardown's warnings lost where the teardown joins
/// the setup's result (package P3-N3R).
#[test]
fn the_overran_slots_of_a_teardown_join_those_of_its_setup() {
    let part = |root: ScopeSeg, scope: ScopeKind, seg: ScopeSeg, line: u32| -> Vec<EventBody> {
        let outer = step(&file(), line, &[root, seg]);
        let inner = |line| step(&file(), line, &[root, seg, ScopeSeg::Step(1)]);
        let enter = |step: StepRef, scope, title| {
            EventBody::Enter(Enter {
                step,
                scope,
                title,
                at: Nanos(0),
                clock: ClockName::Virtual,
                iter: None,
            })
        };
        let leave = |step: StepRef, scope| {
            EventBody::Leave(Leave {
                step,
                scope,
                flow: Flow::RanToEnd,
                at: Nanos(0),
                clock: ClockName::Virtual,
                reason: None,
            })
        };
        let late = SlotEvent {
            step: inner(line + 2),
            ..slot(None, Some(late_lines()))
        };
        vec![
            enter(outer.clone(), scope, None),
            enter(inner(line + 1), ScopeKind::Step, Some("s".to_owned())),
            EventBody::Slot(late),
            leave(inner(line + 1), ScopeKind::Step),
            leave(outer, scope),
        ]
    };
    for (root, setup, teardown) in [
        (
            ScopeSeg::File,
            ScopeKind::FileSetup,
            ScopeKind::FileTeardown,
        ),
        (
            ScopeSeg::Suite,
            ScopeKind::SuiteSetup,
            ScopeKind::SuiteTeardown,
        ),
    ] {
        let mut header = header_of_this_version();
        header.suite = Some(hbs_record::version5::SuiteHeader {
            name: hbs_schema::fixtures::name("nightly"),
            input: file(),
            stop_on: Vec::new(),
        });
        let mut bodies = vec![EventBody::Header(header)];
        bodies.extend(part(root, setup, ScopeSeg::Setup, 2));
        bodies.extend([enter(1), leave(1, Flow::RanToEnd)]);
        bodies.extend(part(root, teardown, ScopeSeg::Teardown, 90));
        bodies.push(EventBody::Tail);
        let run = fold(&numbered(bodies)).unwrap_or_else(|error| panic!("{error:?}"));
        let scope = run.suite_scope.as_ref().or(run.files.first());
        let lines: Vec<u32> = scope
            .map(|scope| scope.slot_overruns.iter().map(|(at, _)| at.line).collect())
            .unwrap_or_default();
        assert_eq!(lines, [4, 92], "{root:?}");
    }
}
