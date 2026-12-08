//! The record line record version 3 adds for FX-END (`hbs_wire.md` 8.3): the run's end that has
//! no line of its own, in the shape of the stop line. The bytes are written by hand; each is
//! read to its typed event and the event written back to the same bytes. The shapes no line has
//! are refused by their member. Then the hand reference record `fixtures/s7/ends/make-safe`: a
//! "make safe" that cut the run's only test, read and written back line by line, folded, and
//! exported to its hand reports. Each test names its slip.

use hbs_record::{
    Event, EventBody, ExitCode, ExportError, ExportFormat, ExportSource, NotRunReason, RunEndEvent,
    exit_code, export, fold,
};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{ClockName, Digest, Nanos, ScopeSeg, Source, UnitTable, Verdict};
use hbs_text::TextDocument;
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, unit_table};

const WITH_STEP: &str = r#"{"k":"run_end","n":6,"reason":"safety_requested","step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":7,"path":["file","test:1"]},"at":5,"clock":"virtual","source":"simulated"}"#;
const WITHOUT_STEP: &str =
    r#"{"k":"run_end","n":2,"reason":"idle_expired","at":9,"clock":"engine","source":"bench"}"#;

/// The line of every end without a line of its own, with the place it found the run, and one
/// without a place (an end outside the walk). Catches a member left out or reordered, another
/// spelling of a reason, a step written without its position or invented without one.
#[test]
fn the_line_of_a_run_end_reads_and_writes_as_its_hand_bytes() {
    let units = UnitTable::product();
    for (reason, text) in [
        (NotRunReason::SafetyRequested, "safety_requested"),
        (NotRunReason::IdleExpired, "idle_expired"),
        (NotRunReason::PauseExpired, "pause_expired"),
        (NotRunReason::SafePlanUnstored, "safe_plan_unstored"),
        (NotRunReason::Suspended, "suspended"),
        (NotRunReason::IdentityMismatch, "identity_mismatch"),
        (NotRunReason::RunError, "run_error"),
    ] {
        let line = WITH_STEP.replace("safety_requested", text);
        let event = Event {
            n: 6,
            source: Source::Simulated,
            body: EventBody::RunEnd(RunEndEvent {
                reason,
                step: Some(step(&digest('7'), 7, &[ScopeSeg::File, ScopeSeg::Test(1)])),
                at: Nanos(5),
                clock: ClockName::Virtual,
            }),
            redacted: None,
        };
        let read = decode_line(&line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(&event, &units).unwrap(), line);
    }
    let event = Event {
        n: 2,
        source: Source::Bench,
        body: EventBody::RunEnd(RunEndEvent {
            reason: NotRunReason::IdleExpired,
            step: None,
            at: Nanos(9),
            clock: ClockName::Engine,
        }),
        redacted: None,
    };
    assert_eq!(decode_line(WITHOUT_STEP, &units).unwrap().value, event);
    assert_eq!(encode_line(&event, &units).unwrap(), WITHOUT_STEP);
}

/// Catches a reader that takes a reason this version does not know, or a line without its
/// reason, its time or its clock.
#[test]
fn the_shapes_no_run_end_line_has_are_refused_by_their_member() {
    let units = UnitTable::product();
    for (line, error) in [
        (
            WITH_STEP.replace("safety_requested", "made_safe"),
            WireError::WrongType { field: "reason" },
        ),
        (
            WITHOUT_STEP.replace(r#""reason":"idle_expired","#, ""),
            WireError::Missing { field: "reason" },
        ),
        (
            WITHOUT_STEP.replace(r#","at":9"#, ""),
            WireError::Missing { field: "at" },
        ),
        (
            WITHOUT_STEP.replace(r#","clock":"engine""#, ""),
            WireError::Missing { field: "clock" },
        ),
    ] {
        assert_eq!(decode_line(&line, &units).unwrap_err(), error, "{line}");
    }
}

const MAKE_SAFE: &str = include_str!("../../../../fixtures/s7/ends/make-safe.run.jsonl");
const MAKE_SAFE_CSV: &str = include_str!("../../../../fixtures/s7/ends/make-safe.csv");
const MAKE_SAFE_XML: &str = include_str!("../../../../fixtures/s7/ends/make-safe.xml");
const NO_VERDICT: &str = include_str!("../../../../fixtures/s1/project/tests/no_verdict.hbt");

/// The lines of a record, each read with the unit table of its header.
fn read(record: &str) -> Vec<Event> {
    let decoded = |line: &str, units: &UnitTable| match decode_line(line, units) {
        Ok(read) => read.value,
        Err(error) => panic!("{error:?}: {line}"),
    };
    let mut lines = record.lines();
    let Some(first) = lines.next() else {
        panic!("an empty record");
    };
    let header = decoded(first, &UnitTable::product());
    let EventBody::Header(fields) = &header.body else {
        panic!("no header");
    };
    let (units, problems) = unit_table(fields);
    assert!(problems.is_empty());
    std::iter::once(header)
        .chain(lines.map(|line| decoded(line, &units)))
        .collect()
}

/// The hand reference record of FX-END: "make safe" during the `wait` of the run's only test
/// (`no_verdict.hbt` of stage 1, line 7), its `run_end` line there, the test left
/// `stopped_on_error`, the end safing. Every line reads and writes back to its bytes; the record
/// folds to the test 중단(안전 상태로) and exit 2; its JUnit and CSV reports are the hand ones.
/// The same record without its `run_end` line, as a record written before FX-END was, folds to
/// 판정 없음 and exit 0: the line is what says the run was cut. Catches: a codec that cannot carry
/// the line, a fold that does not cut the test it stands in or does not count it in the exit
/// code, a report without the end as the test's reason and the `[run]` row's.
#[test]
fn the_reference_record_of_a_make_safe_that_cut_the_last_test() {
    let events = read(MAKE_SAFE);
    let EventBody::Header(header) = &events[0].body else {
        panic!("no header");
    };
    // The hand record of FX-END is of version 3, which every later version still reads.
    assert_eq!(header.record, 3);
    let (units, _) = unit_table(header);
    for (event, line) in events.iter().zip(MAKE_SAFE.lines()) {
        assert_eq!(encode_line(event, &units).unwrap(), line);
    }
    let result = fold(&events).unwrap();
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (test.verdict, test.cut_by, test.stopped, test.checks),
        (
            Verdict::Aborted,
            Some(NotRunReason::SafetyRequested),
            None,
            0
        )
    );
    assert!(result.not_run.is_empty());
    assert_eq!(
        result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
        [NotRunReason::SafetyRequested]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
    let load = |wanted: &Digest| {
        let document = TextDocument::parse(NO_VERDICT.as_bytes()).unwrap();
        if wanted.as_str()
            != "sha256:f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755"
        {
            return Err(ExportError::InputUnavailable {
                digest: wanted.clone(),
                detail: "not the test file".to_owned(),
            });
        }
        Ok(ExportSource {
            digest: wanted.clone(),
            document,
        })
    };
    assert_eq!(
        export(header, &result, ExportFormat::Csv, load).unwrap(),
        hbs_record::fixtures::export_v3_of_v2(MAKE_SAFE_CSV)
    );
    assert_eq!(
        export(header, &result, ExportFormat::Junit, load).unwrap(),
        hbs_record::fixtures::export_v3_of_v2(MAKE_SAFE_XML)
    );
    let without: Vec<Event> = events
        .iter()
        .filter(|event| !matches!(event.body, EventBody::RunEnd(_)))
        .enumerate()
        .map(|(n, event)| Event {
            n: n as u64,
            ..event.clone()
        })
        .collect();
    let before = fold(&without).unwrap();
    assert_eq!(before.tests[0].verdict, Verdict::NoVerdict);
    assert_eq!(exit_code(&before), ExitCode::Clean);
}
