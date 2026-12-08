//! The record lines record version 3 adds for FX-ENG5 (`hbs_wire.md` 8.5, FR judgment 96 on the
//! FX-END requests 3a and 3b): a judging line an end of the run cut, `not_evaluated` with that
//! end as its reason (the spellings of `not_run`), and the hand records of stage 1's `pass.hbt`
//! that hold them: a "make safe" during the wait that cut the check after it
//! (`fixtures/s7/ends/cut-lines`), and a person's first stop there whose cleanup a "make safe"
//! cut, said by its own `run_end` line (`fixtures/s7/ends/stop-then-make-safe`). The bytes are
//! written by hand; each line is read to its typed event and written back to the same bytes; each
//! record folds and exports to its hand reports. Each test names its slip.

use hbs_record::{
    Event, EventBody, ExitCode, ExportError, ExportFormat, ExportSource, Mode, NotRunReason,
    StopKind, VerdictEvent, exit_code, export, fold,
};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{Digest, NotEvaluatedReason, ScopeSeg, Source, UnitTable, Verdict};
use hbs_text::TextDocument;
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, unit_table};

const CUT: &str = r#"{"k":"verdict","n":24,"step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":12,"path":["file","test:1"]},"mode":"expect","samples":0,"verdict":"not_evaluated","reason":"safety_requested","source":"simulated"}"#;

/// The line of a check each end cut: the reason is the end's spelling, the line holds nothing
/// else. Catches a codec that cannot carry a reason of version 3, a reason spelled otherwise than
/// the end's `not_run`, and a reader that takes a spelling no end has.
#[test]
fn the_line_an_end_cut_reads_and_writes_as_its_hand_bytes() {
    let units = UnitTable::product();
    for (reason, text) in [
        (NotEvaluatedReason::Stopped, "stopped"),
        (NotEvaluatedReason::SafetyRequested, "safety_requested"),
        (NotEvaluatedReason::ControlLost, "control_lost"),
        (NotEvaluatedReason::PortLost, "port_lost"),
        (NotEvaluatedReason::IdleExpired, "idle_expired"),
        (NotEvaluatedReason::PauseExpired, "pause_expired"),
        (NotEvaluatedReason::SafePlanUnstored, "safe_plan_unstored"),
        (NotEvaluatedReason::Suspended, "suspended"),
        (NotEvaluatedReason::IdentityMismatch, "identity_mismatch"),
        (NotEvaluatedReason::RunError, "run_error"),
    ] {
        let line = CUT.replace("safety_requested", text);
        let event = Event {
            n: 24,
            source: Source::Simulated,
            body: EventBody::Verdict(VerdictEvent {
                unrun: None,
                step: step(&digest('7'), 12, &[ScopeSeg::File, ScopeSeg::Test(1)]),
                mode: Mode::Expect,
                ordinal: None,
                window: None,
                evidence: None,
                clock: None,
                value: None,
                origin: None,
                computed_from: None,
                samples: 0,
                gap: None,
                read_late: None,
                verdict: Verdict::NotEvaluated(reason),
                hold: None,
                through: None,
                notes: Vec::new(),
                basis: None,
            }),
            redacted: None,
        };
        let read = decode_line(&line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(&event, &units).unwrap(), line);
        // The end's `not_run` has the same spelling.
        assert_eq!(
            NotRunReason::of_cut_line(reason).map(|end| end.as_str()),
            Some(text)
        );
    }
    assert_eq!(
        decode_line(&CUT.replace("safety_requested", "made_safe"), &units).unwrap_err(),
        WireError::WrongType { field: "reason" }
    );
}

/// The hand reports of export version 2 as version 3 writes them (SLOT-N2: no warning here).
use hbs_record::fixtures::export_v3_of_v2;

const CUT_LINES: &str = include_str!("../../../../fixtures/s7/ends/cut-lines.run.jsonl");
const CUT_LINES_CSV: &str = include_str!("../../../../fixtures/s7/ends/cut-lines.csv");
const CUT_LINES_XML: &str = include_str!("../../../../fixtures/s7/ends/cut-lines.xml");
const LATER: &str = include_str!("../../../../fixtures/s7/ends/stop-then-make-safe.run.jsonl");
const LATER_CSV: &str = include_str!("../../../../fixtures/s7/ends/stop-then-make-safe.csv");
const LATER_XML: &str = include_str!("../../../../fixtures/s7/ends/stop-then-make-safe.xml");
const PASS: &str = include_str!("../../../../fixtures/s1/project/tests/pass.hbt");

/// The lines of a record, each read with the unit table of its header and written back to its
/// bytes.
fn read(record: &str) -> Vec<Event> {
    let mut lines = record.lines();
    let Some(first) = lines.next() else {
        panic!("an empty record");
    };
    let header = match decode_line(first, &UnitTable::product()) {
        Ok(read) => read.value,
        Err(error) => panic!("{error:?}: {first}"),
    };
    let EventBody::Header(fields) = &header.body else {
        panic!("no header");
    };
    // The hand records of FX-ENG5 are of version 3, which every later version still reads.
    assert_eq!(fields.record, 3);
    let (units, problems) = unit_table(fields);
    assert!(problems.is_empty());
    let mut events = vec![header.clone()];
    for line in lines {
        let event = decode_line(line, &units)
            .unwrap_or_else(|error| panic!("{error:?}: {line}"))
            .value;
        assert_eq!(encode_line(&event, &units), Ok(line.to_owned()));
        events.push(event);
    }
    events
}

/// The JUnit and CSV reports of a record of `pass.hbt`, its copy at hand.
fn reports(events: &[Event]) -> (String, String) {
    let EventBody::Header(header) = &events[0].body else {
        panic!("no header");
    };
    let result = match fold(events) {
        Ok(result) => result,
        Err(error) => panic!("{error:?}"),
    };
    let load = |wanted: &Digest| {
        if wanted.as_str()
            != "sha256:c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e"
        {
            return Err(ExportError::InputUnavailable {
                digest: wanted.clone(),
                detail: "not the test file".to_owned(),
            });
        }
        Ok(ExportSource {
            digest: wanted.clone(),
            document: match TextDocument::parse(PASS.as_bytes()) {
                Ok(document) => document,
                Err(error) => panic!("{error:?}"),
            },
        })
    };
    let report = |format| match export(header, &result, format, load) {
        Ok(text) => text,
        Err(error) => panic!("{format:?}: {error:?}"),
    };
    (report(ExportFormat::Junit), report(ExportFormat::Csv))
}

/// The same record without the lines `drop` takes, numbered again: a record as an engine before
/// FX-ENG5 wrote it.
fn without(events: &[Event], drop: impl Fn(&EventBody) -> bool) -> Vec<Event> {
    events
        .iter()
        .filter(|event| !drop(&event.body))
        .enumerate()
        .map(|(n, event)| Event {
            n: n as u64,
            ..event.clone()
        })
        .collect()
}

/// `cut-lines`: "make safe" during the wait of `pass.hbt` (line 11). Its `run_end` line there,
/// then the check of line 12 it cut, `not_evaluated(safety_requested)`, then the test left. The
/// record folds to 중단(안전 상태로) with the two checks of the window counted and the cut line
/// among the test's lines; exit 2; the hand reports. Without the cut line (the record FX-END's
/// engine wrote) it folds the same, but the check is in no line. Catches: a fold that refuses the
/// line, a cut line counted as a check, a report that changes with it.
#[test]
fn the_reference_record_of_a_make_safe_that_cut_a_check() {
    let events = read(CUT_LINES);
    let result = fold(&events).unwrap();
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (test.verdict, test.cut_by, test.checks),
        (Verdict::Aborted, Some(NotRunReason::SafetyRequested), 2)
    );
    let cut = Verdict::NotEvaluated(NotEvaluatedReason::SafetyRequested);
    assert_eq!(
        test.lines
            .iter()
            .filter(|line| line.verdict == cut)
            .map(|line| line.step.line)
            .collect::<Vec<_>>(),
        [12]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
    let (junit, csv) = reports(&events);
    assert_eq!(junit, export_v3_of_v2(CUT_LINES_XML));
    assert_eq!(csv, export_v3_of_v2(CUT_LINES_CSV));
    let before = without(
        &events,
        |body| matches!(body, EventBody::Verdict(verdict) if verdict.verdict == cut),
    );
    let folded = fold(&before).unwrap();
    assert_eq!(folded.tests[0].verdict, Verdict::Aborted);
    assert!(folded.tests[0].lines.iter().all(|line| line.verdict != cut));
}

/// `stop-then-make-safe`: a person's first stop during the wait of `pass.hbt` (line 11), the check
/// it cut `not_evaluated(stopped)`, then "make safe" while the cleanup's `main.off` (line 14) is
/// answered: its `run_end` line in the teardown. The record folds to 중단(정지) (the first end is
/// the test's reason), the cleanup failed with `safety_requested`, the later end in
/// `RunResult::ends`; exit 2; the hand reports (the `[run]` row names both ends). Without the
/// later end's line (the record FX-END's engine wrote) the skipped cleanup folds as no failure:
/// the line is what says it. Catches: a fold that refuses a `run_end` after a stop, one that lets
/// the later end take the test's reason, a skipped cleanup without its failure.
#[test]
fn the_reference_record_of_a_make_safe_in_the_cleanup_of_a_stop() {
    let events = read(LATER);
    let result = fold(&events).unwrap();
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (
            test.verdict,
            test.stopped,
            test.cut_by,
            test.cleanup_failed,
            test.checks
        ),
        (
            Verdict::Aborted,
            Some(StopKind::Stop),
            Some(NotRunReason::Stopped),
            true,
            2
        )
    );
    assert_eq!(
        result
            .cleanup_failures
            .iter()
            .map(|failure| (failure.kind.as_str(), failure.step.as_ref().map(|s| s.line)))
            .collect::<Vec<_>>(),
        [("safety_requested", Some(14))]
    );
    assert_eq!(
        result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
        [NotRunReason::SafetyRequested]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
    let (junit, csv) = reports(&events);
    assert_eq!(junit, export_v3_of_v2(LATER_XML));
    assert_eq!(csv, export_v3_of_v2(LATER_CSV));
    let before = without(&events, |body| matches!(body, EventBody::RunEnd(_)));
    let folded = fold(&before).unwrap();
    assert!(!folded.tests[0].cleanup_failed);
    assert!(folded.cleanup_failures.is_empty());
}
