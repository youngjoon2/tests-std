//! The person lines of record version 4 (FX-ASK1, `hbs_wire.md` 8.6, `hbs_record.md` 「기록 판 4:
//! 사람의 줄」): the `ask` and `operator` lines, the verdict of mode `ask`, and the hand record of
//! a run without an operator (`fixtures/s9/operator/operator.run.jsonl`). The bytes are written by
//! hand; each line is read to its typed event and written back to the same bytes; the record
//! folds, and the fold refuses each line that has no place. Each test names its slip.

use hbs_record::{Event, EventBody, FoldError, OperatorAnswer, PersonEvent, fold};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, ScopeSeg, Source, TimeSpan, UnitTable, Verdict,
};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, unit_table};

const ASK: &str = r#"{"k":"ask","n":6,"step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":8,"path":["file","test:1"]},"text":"Is the LED green?","answer":"yes","t":[100,250],"clock":"virtual","source":"simulated"}"#;

const RECORD: &str = include_str!("../../../../fixtures/s9/operator/operator.run.jsonl");

/// An `ask` line of each answer of an `ask`, and an `operator` line of each of its answers, read
/// to their event and written back to their bytes; an answer of the other line, or none, is
/// refused. Catches a codec that drops the text or the time, an answer spelled otherwise than
/// `yes no confirmed none timeout`, and a reader that takes a confirmed `ask` or an `operator`
/// answered yes.
#[test]
fn a_person_line_reads_and_writes_as_its_hand_bytes() {
    let units = UnitTable::product();
    let cases = [
        ("ask", "yes", OperatorAnswer::Yes),
        ("ask", "no", OperatorAnswer::No),
        ("ask", "none", OperatorAnswer::NoOperator),
        ("ask", "timeout", OperatorAnswer::Timeout),
        ("operator", "confirmed", OperatorAnswer::Confirmed),
        ("operator", "none", OperatorAnswer::NoOperator),
        ("operator", "timeout", OperatorAnswer::Timeout),
    ];
    for (kind, spelling, answer) in cases {
        let line = ASK
            .replacen("\"k\":\"ask\"", &format!("\"k\":\"{kind}\""), 1)
            .replacen(
                "\"answer\":\"yes\"",
                &format!("\"answer\":\"{spelling}\""),
                1,
            );
        let person = PersonEvent {
            step: step(&digest('7'), 8, &[ScopeSeg::File, ScopeSeg::Test(1)]),
            text: "Is the LED green?".to_owned(),
            answer,
            t: TimeSpan {
                start: Nanos(100),
                end: Nanos(250),
            },
            clock: ClockName::Virtual,
        };
        let event = Event {
            n: 6,
            source: Source::Simulated,
            body: if kind == "ask" {
                EventBody::Ask(person)
            } else {
                EventBody::Operator(person)
            },
        };
        let read = decode_line(&line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(&event, &units).unwrap(), line);
    }
    for (kind, spelling) in [
        ("ask", "confirmed"),
        ("operator", "yes"),
        ("operator", "no"),
    ] {
        let line = ASK
            .replacen("\"k\":\"ask\"", &format!("\"k\":\"{kind}\""), 1)
            .replacen(
                "\"answer\":\"yes\"",
                &format!("\"answer\":\"{spelling}\""),
                1,
            );
        assert_eq!(
            decode_line(&line, &units).unwrap_err(),
            WireError::WrongType { field: "answer" },
            "{line}"
        );
    }
    assert_eq!(
        decode_line(&ASK.replace("\"yes\"", "\"maybe\""), &units).unwrap_err(),
        WireError::WrongType { field: "answer" }
    );
}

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

/// The record with the lines `drop` takes left out, numbered again.
fn without(events: &[Event], drop: impl Fn(&EventBody) -> bool) -> Vec<Event> {
    events
        .iter()
        .filter(|event| !drop(&event.body))
        .zip(0u64..)
        .map(|(event, n)| Event { n, ..event.clone() })
        .collect()
}

/// The hand record is of version 4, every line reads and writes back to its bytes, and it folds:
/// the test is 판정 불가(운영자 없음), the `ask` counts as its one check, and nothing failed its
/// setup. Catches a hand record no codec of this version reads, and a fold that does not take the
/// person lines or reads the cut test as an error.
#[test]
fn the_hand_record_of_a_run_without_an_operator_folds() {
    let events = read(RECORD);
    let EventBody::Header(header) = &events[0].body else {
        panic!("no header");
    };
    assert_eq!(header.record, 4);
    let result = fold(&events).unwrap();
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        test.verdict,
        Verdict::Inconclusive(InconclusiveReason::NoOperator)
    );
    assert_eq!(test.checks, 1);
    assert!(!test.setup_failed && !test.cleanup_failed);
    assert_eq!(hbs_record::exit_code(&result), hbs_record::ExitCode::Failed);
}

/// Each line of the person lines has no place where its rule says so (`hbs_record.md`):
/// - in a record of version 3 (the header's `record` 3), at the `ask` line;
/// - an `ask` line without its verdict line after it;
/// - a verdict of mode `ask` whose verdict is not its answer's (answer `yes`, verdict 판정 불가);
/// - a line not evaluated `no_operator` without the `operator` line that cut it.
///
/// Catches a fold that takes the lines of version 4 in an older record, an `ask` judged without
/// its verdict line, a verdict the answer does not give, and a cut line no cut came before.
#[test]
fn a_person_line_out_of_its_place_is_refused() {
    let events = read(RECORD);
    let misplaced = |events: &[Event]| match fold(events) {
        Err(FoldError::Misplaced { n }) => n,
        other => panic!("{other:?}"),
    };
    let mut older = events.clone();
    if let EventBody::Header(header) = &mut older[0].body {
        header.record = 3;
    }
    assert_eq!(misplaced(&older), 6);
    let alone = without(
        &events,
        |body| matches!(body, EventBody::Verdict(verdict) if verdict.mode == hbs_record::Mode::Ask),
    );
    assert_eq!(misplaced(&alone), 7);
    let mut yes = events.clone();
    if let EventBody::Ask(line) = &mut yes[6].body {
        line.answer = OperatorAnswer::Yes;
    }
    assert_eq!(misplaced(&yes), 7);
    let uncut = without(&events, |body| matches!(body, EventBody::Operator(_)));
    assert_eq!(misplaced(&uncut), 8);
    let mut confirmed = events.clone();
    if let EventBody::Operator(line) = &mut confirmed[8].body {
        line.answer = OperatorAnswer::Confirmed;
    }
    assert_eq!(misplaced(&confirmed), 9);
}
