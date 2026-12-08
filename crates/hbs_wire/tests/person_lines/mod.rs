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

/// The hand record of three tests a person line without an answer cut (fix round 1): by its
/// body's `operator`, by its setup's `ask`, by its setup's `operator`.
const CUT_RECORD: &str = include_str!("../../../../fixtures/s9/operator/cut.run.jsonl");

/// Hand lines put into [`RECORD`] where a rule refuses them: an `operator` of the teardown
/// without an answer, then a line of the teardown not evaluated for it; a `node_error` of phase
/// `operator` (line 9, the body).
const TEARDOWN_OPERATOR: &str = r#"{"k":"operator","n":11,"step":{"in":"sha256:c2f300169a58e5e9aa1369359243b52866552e66657fee3cc9a69936a1b50625","line":12,"path":["file","test:1","teardown"]},"text":"Unplug the cable","answer":"none","t":[0,0],"clock":"virtual","source":"simulated"}"#;
const TEARDOWN_CUT: &str = r#"{"k":"verdict","n":12,"step":{"in":"sha256:c2f300169a58e5e9aa1369359243b52866552e66657fee3cc9a69936a1b50625","line":12,"path":["file","test:1","teardown"]},"mode":"expect","samples":0,"verdict":"not_evaluated","reason":"no_operator","source":"simulated"}"#;
const OPERATOR_ERROR: &str = r#"{"k":"node_error","n":6,"step":{"in":"sha256:c2f300169a58e5e9aa1369359243b52866552e66657fee3cc9a69936a1b50625","line":9,"path":["file","test:1"]},"phase":"operator","cause":{"kind":"value_unavailable"},"source":"simulated"}"#;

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
            redacted: None,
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

/// The body of a hand line.
fn body_of(line: &str) -> EventBody {
    match decode_line(line, &UnitTable::product()) {
        Ok(read) => read.value.body,
        Err(error) => panic!("{error:?}: {line}"),
    }
}

/// The record with the hand `lines` put in before the line numbered `at`, numbered again.
fn with(events: &[Event], at: usize, lines: &[&str]) -> Vec<Event> {
    let mut bodies: Vec<EventBody> = events.iter().map(|event| event.body.clone()).collect();
    for (offset, line) in lines.iter().enumerate() {
        bodies.insert(at + offset, body_of(line));
    }
    bodies
        .into_iter()
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source: Source::Simulated,
            body,
            redacted: None,
        })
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

/// Fix round 1 (F3): the other rules of `hbs_record.md` 「기록 판 4」, each on its own:
/// - rule 3: the check of mode `expect` after the cut 판정 불가(운영자 없음) instead of
///   미평가 (only an `ask` is 판정 불가 for a person);
/// - rule 2: the verdict of mode `ask` judged `pass` without its `ask` line before it;
/// - rule 5: a `node_error` of phase `operator` in a record of version 3 (here where the
///   `ask` line was; without the rule the fold would refuse the next line, the verdict of mode
///   `ask`, instead);
/// - rule 4 (the teardown): after an `operator` of the teardown without an answer, a line of
///   the teardown not evaluated for it, though the body's `operator` cut the test before
///   (only the teardown's rule refuses it).
///
/// Catches a fold without one of these four refusals.
#[test]
fn the_other_rules_of_the_person_lines_refuse_their_line() {
    let events = read(RECORD);
    let misplaced = |events: &[Event]| match fold(events) {
        Err(FoldError::Misplaced { n }) => n,
        other => panic!("{other:?}"),
    };
    let mut judged = events.clone();
    if let EventBody::Verdict(verdict) = &mut judged[9].body {
        verdict.verdict = Verdict::Inconclusive(InconclusiveReason::NoOperator);
    }
    assert_eq!(misplaced(&judged), 9);
    let mut unasked = without(&events, |body| matches!(body, EventBody::Ask(_)));
    if let EventBody::Verdict(verdict) = &mut unasked[6].body {
        assert_eq!(verdict.mode, hbs_record::Mode::Ask);
        verdict.verdict = Verdict::Pass;
    }
    assert_eq!(misplaced(&unasked), 6);
    let mut older = events.clone();
    if let EventBody::Header(header) = &mut older[0].body {
        header.record = 3;
    }
    older[6].body = body_of(OPERATOR_ERROR);
    assert_eq!(misplaced(&older), 6);
    let taken = with(&events, 11, &[TEARDOWN_OPERATOR]);
    assert!(fold(&taken).is_ok(), "{:?}", fold(&taken));
    let cut = with(&events, 11, &[TEARDOWN_OPERATOR, TEARDOWN_CUT]);
    assert_eq!(misplaced(&cut), 12);
}

/// Fix round 1 (C1, F2): the second hand record reads and writes back to its bytes and folds.
/// Each of its three tests is 판정 불가(운영자 없음) with no check and no failed setup: the
/// body's `operator` cut the first, the setup's `ask` the second (its verdict line is the
/// test's), the setup's `operator` the third, and the lines after each cut are not evaluated
/// for it. The `operator` that cut a test is kept with the number of its verdict lines before
/// it (C2). Catches a setup's `ask` without an answer folded as a setup failure, a setup's
/// `operator` or a setup line it cut folded as one, and a cut the fold does not keep.
#[test]
fn the_hand_record_of_the_cut_tests_folds() {
    let events = read(CUT_RECORD);
    let result = fold(&events).unwrap();
    let [told, asked, prepared] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    for test in [told, asked, prepared] {
        assert_eq!(
            test.verdict,
            Verdict::Inconclusive(InconclusiveReason::NoOperator),
            "{}",
            test.title
        );
        assert_eq!(test.checks, 0, "{}", test.title);
        assert!(!test.setup_failed && !test.cleanup_failed, "{}", test.title);
    }
    let cut = |test: &hbs_record::TestResult| {
        test.operator_cut
            .as_ref()
            .map(|cut| (cut.step.line, cut.answer, cut.after))
    };
    assert_eq!(cut(told), Some((5, OperatorAnswer::NoOperator, 0)));
    assert_eq!(cut(asked), None);
    assert_eq!(cut(prepared), Some((18, OperatorAnswer::NoOperator, 0)));
    let lines: Vec<(u32, Verdict)> = asked
        .lines
        .iter()
        .map(|line| (line.step.line, line.verdict))
        .collect();
    assert_eq!(
        lines,
        [
            (11, Verdict::Inconclusive(InconclusiveReason::NoOperator)),
            (
                12,
                Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::NoOperator)
            ),
            (
                13,
                Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::NoOperator)
            ),
        ]
    );
    assert_eq!(hbs_record::exit_code(&result), hbs_record::ExitCode::Failed);
}
