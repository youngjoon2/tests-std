//! The record lines record version 5 widens for a computed value (contract change P2-C, ADR
//! 0059; `hbs_wire.md`, "기록 줄: 판 5"): `from` of a `command_value` line, `computed_from` of a
//! `let` and of a verdict line, each a list of `{arg, origin}`. The bytes are the hand records
//! `fixtures/s11/calc/calc.run.jsonl` and `fixtures/s11/record5/v5.lines`; each line is read to
//! the typed event written here by hand and the event written back to the same bytes. The lines
//! of `v5.lines` of the other packages of version 5 (the bench layers of LB-N, the suite of
//! SUITE-N1) are theirs. Each test names its slip.

use hbs_record::version5::ComputedInput;
use hbs_record::{
    CommandValue, Event, EventBody, LetEvent, LetSource, LineValue, Mode, VerdictEvent,
};
use hbs_schema::fixtures::{digest, name, step, unit};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, Origin, Quantity, ScopeSeg, Source, UnitTable, Value,
    Verdict,
};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

const CALC_RUN: &str = include_str!("../../../../fixtures/s11/calc/calc.run.jsonl");
const V5: &str = include_str!("../../../../fixtures/s11/record5/v5.lines");

/// The line numbered `n` of a record.
fn line_of(record: &str, n: u64) -> &str {
    let mark = format!("\"n\":{n},");
    match record.lines().find(|line| line.contains(&mark)) {
        Some(line) => line,
        None => panic!("no line {n}"),
    }
}

fn volts(text: &str) -> LineValue {
    LineValue::Known(Value::Quantity(Quantity {
        value: hbs_schema::Decimal::parse(text).unwrap_or_else(|error| panic!("{text}: {error:?}")),
        unit: unit("V"),
    }))
}

fn input(arg: &str, origin: Origin) -> ComputedInput {
    ComputedInput {
        arg: name(arg),
        origin,
        not_known: false,
    }
}

fn body_of_test(input_digest: char, line: u32) -> hbs_schema::StepRef {
    step(
        &digest(input_digest),
        line,
        &[ScopeSeg::File, ScopeSeg::Test(1)],
    )
}

/// The calc test's step: the digest of `fixtures/s11/calc/calc.hbt` (its `test` input).
fn calc_step(line: u32) -> hbs_schema::StepRef {
    hbs_schema::StepRef {
        input: hbs_schema::Digest::new(
            "sha256:802a1e7d1be9f7f445ac6570eeade0ae75366ed37954f4da5afcafa432fb2198",
        )
        .unwrap_or_else(|| panic!("the digest of calc.hbt is a digest")),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

fn round_trip(line: &str, event: &Event) {
    let units = UnitTable::product();
    let read = decode_line(line, &units).unwrap_or_else(|error| panic!("{line}: {error:?}"));
    assert_eq!(read.value, *event, "{line}");
    assert!(read.unknown_fields.is_empty(), "{line}");
    let written = encode_line(event, &units).unwrap_or_else(|error| panic!("{line}: {error:?}"));
    assert_eq!(written, line);
}

/// The computed difference of `calc.run.jsonl` (n 8) and its verdict (n 10): the result's
/// inputs after its origin, `at` the engine's instant; the verdict with no window, evidence or
/// clock and one sample. The slips: `from` dropped or written before `origin`, an input of
/// another spelling, a computed verdict written with a device time.
#[test]
fn the_computed_lines_of_the_calc_record_read_and_write_as_their_hand_bytes() {
    let value = Event {
        n: 8,
        source: Source::Simulated,
        body: EventBody::CommandValue(CommandValue {
            step: calc_step(9),
            command: "calc.abs_diff@1".to_owned(),
            label: "value".to_owned(),
            value: volts("0.1"),
            origin: Some(Origin::Computed),
            from: Some(vec![input("a", Origin::Measured)]),
            at: Nanos(0),
            clock: ClockName::Virtual,
        }),
        redacted: None,
    };
    round_trip(line_of(CALC_RUN, 8), &value);
    let verdict = Event {
        n: 10,
        source: Source::Simulated,
        body: EventBody::Verdict(VerdictEvent {
            step: calc_step(10),
            unrun: None,
            mode: Mode::Expect,
            ordinal: None,
            window: None,
            evidence: None,
            clock: None,
            value: Some(volts("0.1")),
            origin: Some(Origin::Computed),
            computed_from: Some(vec![input("a", Origin::Measured)]),
            samples: 1,
            gap: None,
            read_late: None,
            verdict: Verdict::Pass,
            hold: None,
            through: None,
            notes: Vec::new(),
            basis: None,
        }),
        redacted: None,
    };
    round_trip(line_of(CALC_RUN, 10), &verdict);
}

/// The `let` of the computed output in `calc.run.jsonl` (n 9): the command in the spelling of
/// record version 2 (`{id, output}`, `hbs_record.md`, "let의 원천"; the hand line fixed by
/// judgment J132 2), the origin `computed` with its inputs, no evidence and no clock. The slips:
/// the command written as a string beside its output, a computed `let` written with a device
/// time, its inputs dropped.
#[test]
fn the_let_of_the_calc_record_reads_and_writes_as_its_hand_bytes() {
    let event = Event {
        n: 9,
        source: Source::Simulated,
        body: EventBody::Let(LetEvent {
            step: calc_step(9),
            name: name("dv"),
            source: LetSource::Command {
                command: "calc.abs_diff@1".to_owned(),
                output: name("value"),
            },
            value: volts("0.1"),
            origin: Some(Origin::Computed),
            computed_from: Some(vec![input("a", Origin::Measured)]),
            evidence: None,
            clock: None,
        }),
        redacted: None,
    };
    round_trip(line_of(CALC_RUN, 9), &event);
}

/// The computed lines of `v5.lines`: a ratio of plan values only (`from` `[]`), the copy of a
/// computed name (`let w = $dv`: `from` the name, the inputs as the copied value holds them),
/// and the inconclusive verdict of a weak input (no value, the origin `computed` and its
/// inputs). The slips: an empty list left out (it says the value rests on no input), the
/// inputs of a copy dropped, a weak verdict written with a value.
#[test]
fn the_computed_lines_of_the_version_5_variants_read_and_write_as_their_hand_bytes() {
    let mut lines = V5.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    let lines: Vec<&str> = lines.collect();
    let ratio = Event {
        n: 8,
        source: Source::Simulated,
        body: EventBody::CommandValue(CommandValue {
            step: body_of_test('1', 9),
            command: "calc.ratio@1".to_owned(),
            label: "value".to_owned(),
            value: LineValue::Known(Value::Quantity(Quantity {
                value: hbs_schema::Decimal::parse("25").unwrap(),
                unit: unit("%"),
            })),
            origin: Some(Origin::Computed),
            from: Some(Vec::new()),
            at: Nanos(0),
            clock: ClockName::Virtual,
        }),
        redacted: None,
    };
    round_trip(lines[2], &ratio);
    let copy = Event {
        n: 9,
        source: Source::Simulated,
        body: EventBody::Let(LetEvent {
            step: body_of_test('1', 10),
            name: name("w"),
            source: LetSource::From(name("dv")),
            value: volts("0.1"),
            origin: Some(Origin::Computed),
            computed_from: Some(vec![
                input("a", Origin::Measured),
                input("b", Origin::Measured),
            ]),
            evidence: None,
            clock: None,
        }),
        redacted: None,
    };
    round_trip(lines[3], &copy);
    let weak = Event {
        n: 10,
        source: Source::Simulated,
        body: EventBody::Verdict(VerdictEvent {
            step: body_of_test('1', 11),
            unrun: None,
            mode: Mode::Expect,
            ordinal: None,
            window: None,
            evidence: None,
            clock: None,
            value: None,
            origin: Some(Origin::Computed),
            computed_from: Some(vec![
                input("a", Origin::CommandedUnconfirmed),
                input("b", Origin::Measured),
            ]),
            samples: 1,
            gap: None,
            read_late: None,
            verdict: Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            hold: None,
            through: None,
            notes: Vec::new(),
            basis: None,
        }),
        redacted: None,
    };
    round_trip(lines[4], &weak);
}

/// An input whose value was a word its field declares "not known" (L5, judgment J132 4) carries
/// the member `weak` with its one spelling `not_known`, after `origin`, and only then; it reads
/// back as such and the input without the member as a plain one. The slips: the member written
/// for every input (or as `false`), dropped on reading, read as another member's place.
#[test]
fn a_not_known_input_carries_its_weak_member() {
    let ratio = line_of(V5, 8);
    let line = ratio.replace(
        r#""from":[]"#,
        r#""from":[{"arg":"s","origin":"setpoint_readback","weak":"not_known"},{"arg":"t","origin":"measured"}]"#,
    );
    assert_ne!(line, ratio);
    let units = UnitTable::product();
    let read = decode_line(&line, &units).unwrap_or_else(|error| panic!("{line}: {error:?}"));
    let EventBody::CommandValue(value) = &read.value.body else {
        panic!("{line}: a command_value line");
    };
    assert_eq!(
        value.from,
        Some(vec![
            ComputedInput {
                arg: name("s"),
                origin: Origin::SetpointReadback,
                not_known: true,
            },
            input("t", Origin::Measured),
        ])
    );
    assert!(read.unknown_fields.is_empty(), "{line}");
    let written = encode_line(&read.value, &units).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(written, line);
}

/// An input without its argument, of an origin no table has, not an object, or with a `weak` of
/// another spelling, makes a line that is no line, naming the member. The slips: an input read
/// without its argument, an unknown origin taken for one of the table, a `weak` of any word (or
/// `false`) taken for "not known" or for nothing.
#[test]
fn an_input_of_another_form_is_no_line() {
    let units = UnitTable::product();
    let ratio = line_of(V5, 8);
    for (from, field) in [
        (r#""from":[{"origin":"measured"}]"#, "arg"),
        (r#""from":[{"arg":"a","origin":"estimated"}]"#, "origin"),
        (r#""from":["a"]"#, "from"),
        (
            r#""from":[{"arg":"a","origin":"measured","weak":"unknown"}]"#,
            "weak",
        ),
        (
            r#""from":[{"arg":"a","origin":"measured","weak":false}]"#,
            "weak",
        ),
    ] {
        let line = ratio.replace(r#""from":[]"#, from);
        match decode_line(&line, &units) {
            Err(WireError::WrongType { field: named } | WireError::Missing { field: named }) => {
                assert_eq!(named, field, "{line}")
            }
            other => panic!("{line}: {other:?}"),
        }
    }
}
