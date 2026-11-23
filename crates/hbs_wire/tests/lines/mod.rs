//! The record codec (`hbs_wire.md` 8, `hbs_record.md` 4) against the reference records and the
//! typed event fixtures (plan 5, rule 8): every line of every reference record and of the
//! record `variants.lines` decodes into the fixture event of its place, with no unknown member,
//! and both the decoded and the fixture event are written back to the line's bytes. Then the
//! refusal entries of the three rules, and the rules of section 8 one case at a time: what a
//! line must not hold, what the writer refuses, and what the reader reports.

use hbs_record::fixtures::{
    TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN, TEXT_RUN_FOREIGN_SETPOINT,
    TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING, TEXT_RUN_PASS,
    TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST, TEXT_VARIANTS, events_fail_current,
    events_fail_teardown, events_foreign_setpoint, events_limit_static, events_no_verdict,
    events_nothing, events_pass, events_peer_faults, events_sim_lost, line_variants,
};
use hbs_record::{
    ActionEvent, ActionOutcome, Event, EventBody, LimitRefusal, LimitRule, LineOutcome, LineValue,
    ReadEvent, RefusalError, UnknownUnit,
};
use hbs_schema::fixtures::{decimal, name, volts};
use hbs_schema::{ClockName, Decimal, Detail, Quantity, ScopeSeg, Unit, UnitTable, Value};
use hbs_wire::record::{decode_line, encode_line};
use hbs_wire::{Received, WireError};

/// Catches a lost rating bound, a lost original address or a merged span-failure cause.
#[test]
fn stage_three_guard_refusals_match_the_independent_hand_bytes() {
    use hbs_record::fixtures::{TEXT_GUARD_REFUSALS, guard_refusals};
    assert_eq!(
        TEXT_GUARD_REFUSALS.lines().next(),
        Some("hbs-lines 1 record")
    );
    let written: Vec<_> = TEXT_GUARD_REFUSALS.lines().skip(1).collect();
    let typed = guard_refusals();
    assert_eq!(written.len(), typed.len());
    for (line, expected) in written.iter().zip(&typed) {
        assert_eq!(event("guard refusal", line), *expected);
        assert_eq!(encoded("guard refusal", expected), *line);
    }
}

/// The lines of a record text (one event per line, LF after each).
fn record_lines(name: &str, text: &'static str) -> Vec<&'static str> {
    let Some(body) = text.strip_suffix('\n') else {
        panic!("{name}: the last line has no LF");
    };
    body.split('\n').collect()
}

fn decoded(context: &str, line: &str) -> Received<Event> {
    match decode_line(line, &UnitTable::product()) {
        Ok(received) => received,
        Err(error) => panic!("{context}: {error:?}: {line}"),
    }
}

fn event(context: &str, line: &str) -> Event {
    let received = decoded(context, line);
    assert_eq!(
        received.unknown_fields,
        Vec::<String>::new(),
        "{context}: {line}"
    );
    received.value
}

fn encoded(context: &str, event: &Event) -> String {
    match encode_line(event, &UnitTable::product()) {
        Ok(line) => line,
        Err(error) => panic!("{context}: {error:?}: {event:?}"),
    }
}

fn error_of(line: &str) -> WireError {
    match decode_line(line, &UnitTable::product()) {
        Ok(received) => panic!("read as {:?}: {line}", received.value),
        Err(error) => error,
    }
}

fn unencodable(event: &Event) -> bool {
    matches!(
        encode_line(event, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    )
}

/// The record's lines against its typed fixture, line for line both ways.
fn same(name: &str, text: &'static str, events: Vec<Event>) {
    let lines = record_lines(name, text);
    assert_eq!(lines.len(), events.len(), "{name}: lines and events");
    for (index, (line, fixture)) in lines.iter().zip(&events).enumerate() {
        let context = format!("{name} line {}", index + 1);
        let read = event(&context, line);
        assert_eq!(&read, fixture, "{context}: the fixture event of this line");
        assert_eq!(encoded(&context, &read), *line, "{context}: written back");
        assert_eq!(
            encoded(&context, fixture),
            *line,
            "{context}: the fixture written"
        );
    }
}

#[test]
fn every_reference_record_is_its_typed_fixture_line_for_line() {
    same("pass", TEXT_RUN_PASS, events_pass());
    same("fail_current", TEXT_RUN_FAIL_CURRENT, events_fail_current());
    same(
        "fail_teardown",
        TEXT_RUN_FAIL_TEARDOWN,
        events_fail_teardown(),
    );
    same("limit_static", TEXT_RUN_LIMIT_STATIC, events_limit_static());
    same(
        "foreign_setpoint",
        TEXT_RUN_FOREIGN_SETPOINT,
        events_foreign_setpoint(),
    );
    same("nothing", TEXT_RUN_NOTHING, events_nothing());
    same("no_verdict", TEXT_RUN_NO_VERDICT, events_no_verdict());
    same("peer_faults", TEXT_RUN_PEER_FAULTS, events_peer_faults());
    same("sim_lost", TEXT_RUN_SIM_LOST, events_sim_lost());
}

/// The lines of the record `variants.lines`, without its format line.
fn variant_lines() -> Vec<&'static str> {
    let Some(text) = TEXT_VARIANTS.strip_prefix("hbs-lines 1 record\n") else {
        panic!("variants.lines: format line");
    };
    record_lines("variants", text)
}

#[test]
fn every_record_variant_is_its_typed_fixture_line_for_line() {
    let Some(text) = TEXT_VARIANTS.strip_prefix("hbs-lines 1 record\n") else {
        panic!("variants.lines: format line");
    };
    let events = line_variants();
    assert_eq!(events.len(), 46);
    same("variants", text, events);
}

fn action_of(event: &Event) -> &ActionEvent {
    match &event.body {
        EventBody::Action(action) => action,
        other => panic!("not an action: {other:?}"),
    }
}

fn refusals(event: &Event) -> &[LimitRefusal] {
    match &action_of(event).outcome {
        ActionOutcome::Refused(RefusalError::LimitRefused(entries)) => entries,
        other => panic!("not a limit refusal: {other:?}"),
    }
}

#[test]
fn the_refusal_entries_of_the_three_rules_round_trip_as_their_variants() {
    let foreign = record_lines("foreign_setpoint", TEXT_RUN_FOREIGN_SETPOINT);
    let line = foreign[4];
    let above = event("foreign_setpoint line 5", line);
    let entries = refusals(&above);
    assert_eq!(
        entries.iter().map(LimitRefusal::rule).collect::<Vec<_>>(),
        [LimitRule::AboveMax, LimitRule::AboveMax]
    );
    let LimitRefusal::AboveMax(first) = &entries[0] else {
        panic!("{:?}", entries[0]);
    };
    assert_eq!(
        (
            first.limit.as_str(),
            first.limit_kind.as_str(),
            first.from.as_str()
        ),
        ("rail.vbat.max", "voltage", "main.setpoint.voltage")
    );
    assert_eq!(
        (first.bound.clone(), first.got.clone()),
        (volts(16, 0).into(), volts(30, 0).into())
    );
    assert_eq!(encoded("foreign_setpoint line 5", &above), line);

    let line = variant_lines()[45];
    let other = event("variants n 45", line);
    assert_eq!(
        refusals(&other),
        [
            LimitRefusal::Negative {
                limit_kind: name("voltage"),
                got: volts(-5, 0).into(),
                from: "arg:voltage".to_owned(),
            },
            LimitRefusal::Incomparable {
                limit_kind: name("current"),
                got: Value::Quantity(volts(2, 0)).into(),
                from: "arg:limit".to_owned(),
            },
        ]
    );
    assert_eq!(encoded("variants n 45", &other), line);
}

/// Line 45 of the record variants with its `refusal` member replaced.
fn with_refusal(refusal: &str) -> String {
    let line = variant_lines()[45];
    let Some(start) = line.find(",\"refusal\":") else {
        panic!("no refusal: {line}");
    };
    format!(
        "{},\"refusal\":{refusal},\"source\":\"simulated\"}}",
        &line[..start]
    )
}

#[test]
fn a_refusal_entry_is_read_by_its_rule_first() {
    let negative = r#"{"rule":"negative","limit_kind":"voltage","got":{"value":"-5","unit":"V"},"from":"arg:voltage"}"#;
    assert!(
        decode_line(
            &with_refusal(&format!("[{negative}]")),
            &UnitTable::product()
        )
        .is_ok()
    );
    // Without a rule, or with a rule this version does not know (the static spelling too).
    assert_eq!(
        error_of(&with_refusal(
            r#"[{"limit_kind":"voltage","got":{"value":"-5","unit":"V"},"from":"arg:voltage"}]"#
        )),
        WireError::Missing { field: "rule" }
    );
    for rule in ["exceeded", "below_min", "Negative", ""] {
        let entry = negative.replace("\"negative\"", &format!("\"{rule}\""));
        assert_eq!(
            error_of(&with_refusal(&format!("[{entry}]"))),
            WireError::WrongType { field: "rule" },
            "{rule}"
        );
    }
    // A member of the rule is missing.
    assert_eq!(
        error_of(&with_refusal(
            r#"[{"rule":"negative","limit_kind":"voltage","from":"arg:voltage"}]"#
        )),
        WireError::Missing { field: "got" }
    );
    assert_eq!(
        error_of(&with_refusal(
            r#"[{"rule":"above_max","limit_kind":"voltage","bound":{"value":"16","unit":"V"},"got":{"value":"30","unit":"V"},"from":"arg:voltage"}]"#
        )),
        WireError::Missing { field: "limit" }
    );
    // A negative value is a quantity: it has a unit.
    assert_eq!(
        error_of(&with_refusal(
            r#"[{"rule":"negative","limit_kind":"voltage","got":{"value":"-5"},"from":"arg:voltage"}]"#
        )),
        WireError::Missing { field: "unit" }
    );
    // A member of another rule is reported as unknown, by its path, and not written back.
    let line = with_refusal(
        r#"[{"rule":"incomparable","limit_kind":"current","got":{"value":"on"},"from":"arg:limit"},{"rule":"negative","limit":"rail.vbat.max","limit_kind":"voltage","bound":{"value":"16","unit":"V"},"got":{"value":"-5","unit":"V"},"from":"arg:voltage"}]"#,
    );
    let read = decoded("negative with a bound", &line);
    assert_eq!(read.unknown_fields, ["refusal.1.limit", "refusal.1.bound"]);
    assert_eq!(
        refusals(&read.value),
        [
            LimitRefusal::Incomparable {
                limit_kind: name("current"),
                got: Value::Word(name("on")).into(),
                from: "arg:limit".to_owned(),
            },
            LimitRefusal::Negative {
                limit_kind: name("voltage"),
                got: volts(-5, 0).into(),
                from: "arg:voltage".to_owned(),
            },
        ]
    );
    assert_ne!(encoded("negative with a bound", &read.value), line);
}

/// A line of `pass`, by its number from 1.
fn pass_line(number: usize) -> &'static str {
    record_lines("pass", TEXT_RUN_PASS)[number - 1]
}

#[test]
fn verb_and_reading_are_a_role_and_a_name_split_at_the_first_dot() {
    let set = pass_line(4);
    assert!(set.contains("\"verb\":\"main.set\""));
    for verb in ["mainset", "main.", ".set", "main.set.x", "main.se t", ""] {
        let line = set.replace("\"main.set\"", &format!("\"{verb}\""));
        assert_eq!(
            error_of(&line),
            WireError::WrongType { field: "verb" },
            "{verb:?}"
        );
    }
    let read = pass_line(5).replace("\"main.setpoint\"", "\"setpoint\"");
    assert_eq!(error_of(&read), WireError::WrongType { field: "reading" });
}

/// The handover of W-2 (a) (S2-C decisions 31 item 11, `hbs_wire.md` 8.1): stage 1 refused a
/// symbol outside the product table with `WrongType { field: "unit" }`; from S2-N12 a quantity
/// whose symbol the table does not hold keeps its number and its symbol as written and is
/// written back as the same bytes. The empty symbol is no symbol and is refused as before.
/// Catches: a symbol outside the table read as a unit of it (a guess by letter case), refused,
/// dropped, or written back as other bytes; the empty symbol read.
#[test]
fn a_value_is_a_quantity_of_the_product_table_or_a_word() {
    let set = pass_line(4);
    // A symbol outside the product table, or in another letter case.
    for symbol in ["Volt", "v", "mV2"] {
        let line = set.replacen("\"unit\":\"V\"", &format!("\"unit\":\"{symbol}\""), 1);
        let read = event(symbol, &line);
        assert_eq!(
            action_of(&read).args[0].1,
            LineValue::UnknownUnit(UnknownUnit {
                value: decimal(12, 0),
                symbol: symbol.to_owned(),
            }),
            "{symbol}"
        );
        assert_eq!(encoded(symbol, &read), line, "{symbol}");
    }
    let line = set.replacen("\"unit\":\"V\"", "\"unit\":\"\"", 1);
    assert_eq!(error_of(&line), WireError::WrongType { field: "unit" });
    for number in ["12.", "1e1", "+", "twelve"] {
        let line = set.replacen("\"12\"", &format!("\"{number}\""), 1);
        assert_eq!(
            error_of(&line),
            WireError::WrongType { field: "value" },
            "{number}"
        );
    }
    // Without a unit the value is a word, so it must be a name.
    let line = set.replacen(",\"unit\":\"V\"", "", 1);
    assert_eq!(error_of(&line), WireError::WrongType { field: "value" });
    let line = set.replacen(
        "{\"value\":\"12\",\"unit\":\"V\"}",
        "{\"value\":\"high\"}",
        1,
    );
    let read = event("word argument", &line);
    assert_eq!(action_of(&read).args[0].1, Value::Word(name("high")).into());
    assert_eq!(encoded("word argument", &read), line);
}

/// `line` with the number of the member `"<key>":{"value":"<number>",` (once in the line)
/// written as `spelling`.
fn respelled(line: &str, key: &str, number: &str, spelling: &str) -> String {
    let from = format!("\"{key}\":{{\"value\":\"{number}\",");
    assert_eq!(line.matches(&from).count(), 1, "{from} once in {line}");
    line.replacen(&from, &format!("\"{key}\":{{\"value\":\"{spelling}\","), 1)
}

#[test]
fn a_decimal_of_a_line_is_read_in_its_standard_spelling_only() {
    let variants = variant_lines();
    // Each place a decimal stands in a record line, with the number it holds there.
    let places = [
        ("an argument", pass_line(4), "voltage", "12"),
        (
            "an argument with a fraction",
            variants[18],
            "voltage",
            "12.5",
        ),
        ("a read value", variants[24], "limit", "2.0"),
        ("a read value of zero", pass_line(7), "current", "0"),
        (
            "the limit entry of a diagnostic",
            record_lines("limit_static", TEXT_RUN_LIMIT_STATIC)[1],
            "got",
            "20",
        ),
        (
            "the bound of an above_max refusal",
            record_lines("foreign_setpoint", TEXT_RUN_FOREIGN_SETPOINT)[4],
            "bound",
            "16",
        ),
        ("the value of a negative refusal", variants[45], "got", "-5"),
        (
            "a below_min entry",
            record_lines("no_verdict", TEXT_RUN_NO_VERDICT)[3],
            "got",
            "5",
        ),
    ];
    let fine = format!("0.{}1", "0".repeat(29));
    let too_fine = format!("0.{}1", "0".repeat(30));
    // The texts `Decimal` writes for the number `Decimal::parse` reads from them
    // (`hbs_schema.md` 3.2): read, and written back as the same bytes.
    let standard = [
        "0",
        "0.00",
        "7",
        "12.0",
        "1.50",
        "-0.005",
        "-12",
        &fine,
        "170141183460469231731687303715884105727",
        "-170141183460469231731687303715884105728",
    ];
    // Numbers `Decimal::parse` reads that `Decimal` writes in another spelling: a `+`, a `-`
    // before zero.
    let other = ["+12", "+0", "+1.50", "+0.0", "-0", "-0.0", "-0.000"];
    // Texts that are no decimal: zeros in front, a point without digits on one side, a sign
    // alone or twice, an exponent, white space, digits that are not ASCII, too many digits.
    let no_number = [
        "012",
        "00",
        "-01",
        "00.5",
        "1.",
        ".5",
        "+",
        "+-1",
        "1e3",
        " 1",
        "1 ",
        "\u{ff11}",
        "170141183460469231731687303715884105728",
        &too_fine,
    ];
    for text in standard {
        assert_eq!(
            Decimal::parse(text).map(|number| number.to_string()),
            Ok(text.to_owned()),
            "{text}"
        );
    }
    for text in other {
        let written = Decimal::parse(text).map(|number| number.to_string());
        assert!(
            matches!(&written, Ok(spelling) if spelling != text),
            "{text}"
        );
    }
    for text in no_number {
        assert!(Decimal::parse(text).is_err(), "{text}");
    }
    for (place, line, key, number) in places {
        for spelling in standard {
            let line = respelled(line, key, number, spelling);
            let context = format!("{place}: {spelling}");
            let read = event(&context, &line);
            assert_eq!(encoded(&context, &read), line, "{context}");
        }
        for spelling in other.into_iter().chain(no_number) {
            let line = respelled(line, key, number, spelling);
            assert_eq!(
                error_of(&line),
                WireError::WrongType { field: "value" },
                "{place}: {spelling}"
            );
        }
    }
}

fn with_value(event: &Event, value: Value) -> Event {
    let mut event = event.clone();
    let EventBody::Action(action) = &mut event.body else {
        panic!("not an action");
    };
    action.args[0].1 = value.into();
    event
}

/// The handover of W-2 (a) (`hbs_record.md` 4.5, annex C 3.3.2: "`encode_line` stops refusing
/// these types"): stage 1 refused an `Int`, `Bool` or `Text` value, which had no record
/// spelling; from S2-N12 each is written with its `as` and read back as itself. A unit that is
/// not the table's unit of its symbol is still refused.
/// Catches: one of the three written without `as` (read back as a word or refused), with
/// another kind, or not read back as itself; a forged unit written.
#[test]
fn an_int_bool_or_text_value_is_written_with_as_and_a_unit_outside_the_table_is_not() {
    let set = events_pass()[3].clone();
    assert!(!unencodable(&set));
    for (value, spelled) in [
        (Value::Int(1), r#"{"value":"1","as":"int"}"#),
        (Value::Bool(true), r#"{"value":true,"as":"bool"}"#),
        (
            Value::Text("12 V".to_owned()),
            r#"{"value":"12 V","as":"text"}"#,
        ),
    ] {
        let event = with_value(&set, value.clone());
        let line = encoded("as", &event);
        assert!(line.contains(&format!(":{spelled}")), "{line}");
        assert_eq!(self::event("as", &line), event, "{value:?}");
    }
    // A unit with a product symbol but not the product's unit would read back as another.
    let forged = Quantity {
        value: Decimal::parse("12").unwrap_or_else(|error| panic!("{error:?}")),
        unit: Unit {
            symbol: "V".to_owned(),
            dimension: hbs_schema::Dimension::Current,
            factor: Decimal::parse("1").unwrap_or_else(|error| panic!("{error:?}")),
        },
    };
    assert!(unencodable(&with_value(&set, Value::Quantity(forged))));
}

#[test]
fn a_member_marked_optional_is_absent_and_never_empty_in_place_of_nothing() {
    let set = pass_line(4);
    assert_eq!(
        error_of(&with_refusal("[]")),
        WireError::WrongType { field: "refusal" }
    );
    let cases = [
        (
            set,
            "\"args\":{\"voltage\":{\"value\":\"12\",\"unit\":\"V\"},\"limit\":{\"value\":\"2\",\"unit\":\"A\"}}",
            "\"args\":{}",
            "args",
        ),
        (
            set,
            "\"outcome\":\"done\"",
            "\"outcome\":\"done\",\"below_min\":[]",
            "below_min",
        ),
        (
            set,
            "\"outcome\":\"done\"",
            "\"outcome\":\"done\",\"detail\":{}",
            "detail",
        ),
        (
            set,
            "\"outcome\":\"done\"",
            "\"outcome\":\"failed\",\"detail\":{\"kind\":\"failed\",\"text\":\"\"}",
            "text",
        ),
        (
            pass_line(25),
            "\"values\":{\"output\":{\"value\":\"on\",\"origin\":\"setpoint_readback\",\"t\":[1100000000,1100000000],\"clock\":\"virtual\"}}",
            "\"values\":{}",
            "values",
        ),
        (
            pass_line(26),
            "\"value\":{\"value\":\"on\"}",
            "\"value\":{}",
            "value",
        ),
    ];
    for (base, from, to, field) in cases {
        assert!(base.contains(from), "{field}: {from} is not in {base}");
        let line = base.replacen(from, to, 1);
        assert_eq!(
            error_of(&line),
            WireError::WrongType { field },
            "{field}: {line}"
        );
    }
    // Written: no args and no `below_min` are absent members.
    let mut set = events_pass()[3].clone();
    let EventBody::Action(action) = &mut set.body else {
        panic!("not an action");
    };
    action.args.clear();
    let written = encoded("no args", &set);
    assert!(
        !written.contains("args") && !written.contains("below_min"),
        "{written}"
    );
    assert_eq!(event("no args", &written), set);
}

#[test]
fn a_detail_text_that_is_empty_is_not_written() {
    let mut line = line_variants()[2].clone();
    let EventBody::Fault(fault) = &mut line.body else {
        panic!("not a fault");
    };
    fault.detail = Some(Detail {
        kind: "io".to_owned(),
        text: Some(String::new()),
    });
    assert!(unencodable(&line));
}

fn with_time(event: &Event, t: bool, clock: bool) -> Event {
    let mut event = event.clone();
    let EventBody::Action(action) = &mut event.body else {
        panic!("not an action");
    };
    if !t {
        action.t = None;
    }
    if !clock {
        action.clock = None;
    }
    event
}

#[test]
fn a_line_has_a_clock_exactly_when_it_has_a_time_member() {
    let set = events_pass()[3].clone();
    assert!(!unencodable(&with_time(&set, true, true)));
    assert!(!unencodable(&with_time(&set, false, false)));
    assert!(unencodable(&with_time(&set, true, false)));
    assert!(unencodable(&with_time(&set, false, true)));
    let line = pass_line(4);
    assert_eq!(
        error_of(&line.replacen(",\"clock\":\"virtual\"", "", 1)),
        WireError::Missing { field: "clock" }
    );
    assert_eq!(
        error_of(&line.replacen("\"t\":[0,0],", "", 1)),
        WireError::WrongType { field: "clock" }
    );
    assert_eq!(
        error_of(&line.replacen("\"clock\":\"virtual\"", "\"clock\":\"wall\"", 1)),
        WireError::WrongType { field: "clock" }
    );
    // Only the evidence and a read value's time take an unknown earlier bound.
    assert_eq!(
        error_of(&line.replacen("\"t\":[0,0]", "\"t\":[null,0]", 1)),
        WireError::WrongType { field: "t" }
    );
    let evidence = variant_lines()[39];
    assert!(evidence.contains("\"evidence\":[null,2000]"));
    assert!(decode_line(evidence, &UnitTable::product()).is_ok());
    let verdict = pass_line(14);
    assert_eq!(
        error_of(&verdict.replacen(
            "\"window\":[0,1000000000]",
            "\"window\":[null,1000000000]",
            1
        )),
        WireError::WrongType { field: "window" }
    );
    // A fault's `at` and a verdict's window and evidence carry the clock too.
    let fault = record_lines("sim_lost", TEXT_RUN_SIM_LOST)[7];
    assert_eq!(
        error_of(&fault.replacen(",\"clock\":\"virtual\"", "", 1)),
        WireError::Missing { field: "clock" }
    );
    assert_eq!(
        error_of(&verdict.replacen(",\"clock\":\"virtual\"", "", 1)),
        WireError::Missing { field: "clock" }
    );
}

fn with_read(event: &Event, change: impl FnOnce(&mut ReadEvent)) -> Event {
    let mut event = event.clone();
    let EventBody::Read(read) = &mut event.body else {
        panic!("not a read");
    };
    change(read);
    event
}

#[test]
fn a_read_has_values_only_when_it_ended_done() {
    let read = events_pass()[4].clone();
    let failed = with_read(&read, |read| {
        read.outcome = ActionOutcome::Issued(LineOutcome::Failed);
    });
    assert!(unencodable(&failed));
    let line = pass_line(5);
    assert_eq!(
        error_of(&line.replacen("\"outcome\":\"done\"", "\"outcome\":\"failed\"", 1)),
        WireError::WrongType { field: "values" }
    );
    // A `done` read without values writes no `values` and reads back so.
    let empty = with_read(&read, |read| read.values.clear());
    let written = encoded("done without values", &empty);
    assert!(!written.contains("values"), "{written}");
    assert_eq!(event("done without values", &written), empty);
    // Two values of one field are not written.
    let twice = with_read(&read, |read| {
        let first = read.values[0].clone();
        read.values.push(first);
    });
    assert!(unencodable(&twice));
    // The handover of W-2 (a) (`hbs_record.md` 18.1): stage 1 took `refused` for the outcome
    // of a refused action only; from S2-N12 a read refused by the guard is a line too, and it
    // was not sent, so it has no time.
    assert_eq!(
        error_of(&line.replacen("\"outcome\":\"done\"", "\"outcome\":\"refused\"", 1)),
        WireError::WrongType { field: "t" }
    );
}

fn with_action(event: &Event, change: impl FnOnce(&mut ActionEvent)) -> Event {
    let mut event = event.clone();
    let EventBody::Action(action) = &mut event.body else {
        panic!("not an action");
    };
    change(action);
    event
}

#[test]
fn a_refused_action_holds_what_its_error_carries_and_nothing_else() {
    let variants = line_variants();
    let unbound = &variants[9];
    let effect = &variants[17];
    // The guard's refusal holds no word of the other side.
    let detailed = with_action(unbound, |action| {
        action.detail = Some(Detail {
            kind: "rejected".to_owned(),
            text: None,
        });
    });
    assert!(unencodable(&detailed));
    assert!(!unencodable(effect));
    let empty = with_action(unbound, |action| {
        action.outcome = ActionOutcome::Refused(RefusalError::LimitUnbound(Vec::new()));
    });
    assert!(unencodable(&empty));
    let empty = with_action(unbound, |action| {
        action.outcome = ActionOutcome::Refused(RefusalError::LimitRefused(Vec::new()));
    });
    assert!(unencodable(&empty));

    let lines = variant_lines();
    let unbound = lines[9];
    let precondition = lines[10];
    let effect = lines[17];
    let cases = [
        // A detail on a refusal other than `effect_refused`.
        (
            unbound.replacen(
                ",\"source\"",
                ",\"detail\":{\"kind\":\"rejected\"},\"source\"",
                1,
            ),
            WireError::WrongType { field: "detail" },
        ),
        // A member another error carries.
        (
            unbound.replacen(
                ",\"source\"",
                ",\"precondition\":{\"reading\":\"setpoint\",\"cause\":\"read_failed\"},\"source\"",
                1,
            ),
            WireError::WrongType {
                field: "precondition",
            },
        ),
        (
            precondition.replacen(
                ",\"source\"",
                ",\"refusal\":[{\"limit_kind\":\"current\",\"from\":\"x\"}],\"source\"",
                1,
            ),
            WireError::WrongType { field: "refusal" },
        ),
        // What the error needs is missing.
        (
            precondition.replacen(
                ",\"precondition\":{\"reading\":\"setpoint\",\"cause\":\"read_failed\"}",
                "",
                1,
            ),
            WireError::Missing {
                field: "precondition",
            },
        ),
        (
            effect.replacen(",\"detail\":{\"kind\":\"destructive\"}", "", 1),
            WireError::Missing { field: "detail" },
        ),
        (
            effect.replacen("\"destructive\"", "\"explosive\"", 1),
            WireError::WrongType { field: "kind" },
        ),
        (
            effect.replacen(
                "{\"kind\":\"destructive\"}",
                "{\"kind\":\"destructive\",\"text\":\"x\"}",
                1,
            ),
            WireError::WrongType { field: "text" },
        ),
        (
            unbound.replacen("\"limit_unbound\"", "\"limit_exceeded\"", 1),
            WireError::WrongType { field: "error" },
        ),
        (
            unbound.replacen(",\"error\":\"limit_unbound\"", "", 1),
            WireError::Missing { field: "error" },
        ),
        // An issued action carries no error.
        (
            pass_line(4).replacen(
                "\"outcome\":\"done\"",
                "\"outcome\":\"done\",\"error\":\"limit_refused\"",
                1,
            ),
            WireError::WrongType { field: "error" },
        ),
    ];
    for (line, error) in cases {
        assert_eq!(
            decode_line(&line, &UnitTable::product()).err(),
            Some(error.clone()),
            "{error:?}: {line}"
        );
    }
}

#[test]
fn a_verdict_word_takes_exactly_the_reason_it_carries() {
    let pass = pass_line(14);
    assert_eq!(
        error_of(&pass.replacen(
            "\"verdict\":\"pass\"",
            "\"verdict\":\"pass\",\"reason\":\"no_sample\"",
            1
        )),
        WireError::WrongType { field: "reason" }
    );
    assert_eq!(
        error_of(&pass.replacen("\"verdict\":\"pass\"", "\"verdict\":\"inconclusive\"", 1)),
        WireError::Missing { field: "reason" }
    );
    assert_eq!(
        error_of(&pass.replacen(
            "\"verdict\":\"pass\"",
            "\"verdict\":\"inconclusive\",\"reason\":\"earlier_error\"",
            1
        )),
        WireError::WrongType { field: "reason" }
    );
    assert_eq!(
        error_of(&pass.replacen("\"verdict\":\"pass\"", "\"verdict\":\"passed\"", 1)),
        WireError::WrongType { field: "verdict" }
    );
}

#[test]
fn every_closed_spelling_of_a_line_is_checked() {
    let line = pass_line(1);
    let cases = [
        ("\"k\":\"header\"", "\"k\":\"Header\"", "k"),
        ("\"source\":\"simulated\"}", "\"source\":\"sim\"}", "source"),
        (
            "\"target\":\"simulated\"",
            "\"target\":\"bench_x\"",
            "target",
        ),
        ("\"clock\":\"virtual\"", "\"clock\":\"wall\"", "clock"),
        ("\"kind\":\"test\"", "\"kind\":\"tests\"", "kind"),
        ("\"type\":\"supply@1\"", "\"type\":\"supply@01\"", "type"),
        ("\"name\":\"board_a\"", "\"name\":\"board-a\"", "name"),
        (
            "\"registry\":\"sha256:a6",
            "\"registry\":\"sha256:A6",
            "registry",
        ),
    ];
    for (from, to, field) in cases {
        let changed = line.replacen(from, to, 1);
        assert_ne!(changed, line, "{field}: the case changed nothing");
        assert_eq!(
            error_of(&changed),
            WireError::WrongType { field },
            "{field}"
        );
    }
    let enter = pass_line(3);
    assert_eq!(
        error_of(&enter.replacen("\"test:1\"", "\"test:01\"", 1)),
        WireError::WrongType { field: "path" }
    );
    assert_eq!(
        error_of(&enter.replacen("\"scope\":\"test\"", "\"scope\":\"group\"", 1)),
        WireError::WrongType { field: "scope" }
    );
    // A line without `k`, `n` or `source`.
    assert_eq!(
        error_of(r#"{"n":1,"source":"simulated"}"#),
        WireError::Missing { field: "k" }
    );
    assert_eq!(
        error_of(r#"{"k":"tail","source":"simulated"}"#),
        WireError::Missing { field: "n" }
    );
    assert_eq!(
        error_of(r#"{"k":"tail","n":1}"#),
        WireError::Missing { field: "source" }
    );
}

#[test]
fn a_record_path_takes_every_segment_of_a_step_path() {
    // `hbs_record.md` 4.1: since contract 29c (S2-C decisions 11 and 12) a record path holds
    // every segment of `ScopeSeg` (`file`, `test:<k>`, `setup`, `teardown`, `step:<k>`,
    // `call:<line>`, `iter:<i>`), read and written alike. A text that is no segment is still
    // refused.
    let enter = pass_line(3);
    let action = pass_line(4);
    assert!(enter.contains(r#""path":["file","test:1"]"#));
    assert!(action.contains(r#""path":["file","test:1","setup"]"#));
    for segment in ["step:1", "call:7", "iter:1", "step:12"] {
        let Some(read_as) = ScopeSeg::parse(segment) else {
            panic!("{segment} is a segment");
        };
        let quoted = format!("\"{segment}\"");
        let cases = [
            // In place of a stage-1 segment.
            (
                enter.replacen("\"test:1\"", &quoted, 1),
                vec![ScopeSeg::File, read_as],
            ),
            (
                action.replacen("\"setup\"", &quoted, 1),
                vec![ScopeSeg::File, ScopeSeg::Test(1), read_as],
            ),
            // After the stage-1 segments.
            (
                enter.replacen("\"test:1\"]", &format!("\"test:1\",{quoted}]"), 1),
                vec![ScopeSeg::File, ScopeSeg::Test(1), read_as],
            ),
        ];
        for (changed, path) in cases {
            let read = event(segment, &changed);
            let step = match &read.body {
                EventBody::Enter(line) => &line.step,
                EventBody::Action(line) => &line.step,
                other => panic!("{segment}: not an enter or action line: {other:?}"),
            };
            assert_eq!(step.path, path, "{changed}");
            assert_eq!(encoded(segment, &read), changed, "{segment}: written back");
        }
    }
    // The four of stage 1 are read as before, `teardown` after `test:<k>` too.
    let teardown = enter.replacen("\"test:1\"]", "\"test:1\",\"teardown\"]", 1);
    let EventBody::Enter(read) = event("teardown", &teardown).body else {
        panic!("not an enter line: {teardown}");
    };
    assert_eq!(
        read.step.path,
        [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown]
    );
    // A text that is no segment of a step path.
    for text in ["step:01", "step", "call:", "iter:x", "group:1", "Step:1"] {
        let changed = enter.replacen("\"test:1\"", &format!("\"{text}\""), 1);
        assert_eq!(
            error_of(&changed),
            WireError::WrongType { field: "path" },
            "{text}"
        );
    }
}

#[test]
fn an_unknown_member_of_a_line_is_reported_by_its_path_and_not_written_back() {
    let line = pass_line(5).replacen(
        "\"origin\":\"setpoint_readback\"",
        "\"origin\":\"setpoint_readback\",\"quality\":\"good\"",
        1,
    );
    let line = line.replacen(
        "\"source\":\"simulated\"}",
        "\"source\":\"simulated\",\"x\":1}",
        1,
    );
    let line = line.replacen("\"line\":7", "\"line\":7,\"col\":2", 1);
    let read = decoded("unknown members", &line);
    assert_eq!(
        read.unknown_fields,
        ["step.col", "values.voltage.quality", "x"]
    );
    assert_eq!(read.value, events_pass()[4]);
    assert_eq!(encoded("unknown members", &read.value), pass_line(5));
}

#[test]
fn a_safe_channel_says_commanded_true_false_or_nothing() {
    let line = variant_lines()[43];
    let read = event("safe two channels", line);
    let EventBody::Safe(safe) = &read.body else {
        panic!("not a safe line");
    };
    assert_eq!(
        safe.channels
            .iter()
            .map(|c| c.commanded)
            .collect::<Vec<_>>(),
        [None, Some(true)]
    );
    assert_eq!(safe.clock, Some(ClockName::Virtual));
    assert_eq!(
        error_of(&line.replacen("\"commanded\":null", "\"commanded\":\"no\"", 1)),
        WireError::WrongType { field: "commanded" }
    );
    assert_eq!(
        error_of(&line.replacen(",\"commanded\":null", "", 1)),
        WireError::Missing { field: "commanded" }
    );
}

#[test]
fn a_line_is_written_without_white_space_or_line_end() {
    for event in events_peer_faults().iter().chain(line_variants().iter()) {
        let line = encoded("peer_faults and variants", event);
        assert!(!line.contains('\n') && !line.contains('\r'), "{line}");
        assert!(line.starts_with("{\"k\":") && line.ends_with('}'), "{line}");
        assert!(
            line.contains(&format!(",\"n\":{},", event.n))
                || line.contains(&format!(",\"n\":{}}}", event.n)),
            "{line}"
        );
    }
    // A received line may carry white space; reading it gives the same event.
    let spaced = pass_line(32).replace(',', " ,\t").replace(':', " : ");
    assert_eq!(event("spaced tail", &spaced), events_pass()[31]);
}

#[test]
fn a_pack_note_and_a_declared_result_keep_separate_origins_in_the_record() {
    use hbs_schema::{Nanos, Origin, Source};
    let mut lines = include_str!("../../../../fixtures/s5/control/command-values.lines").lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    let units = UnitTable::product();
    for (n, label, value, origin, at) in [
        (4, "first_sample", 12, None, 15),
        (5, "voltage", 24, Some(Origin::Acknowledged), 16),
    ] {
        let line = lines.next().unwrap();
        let ev = decode_line(line, &units).unwrap();
        assert!(ev.unknown_fields.is_empty());
        assert_eq!(ev.value.n, n);
        assert_eq!(ev.value.source, Source::Bench);
        let EventBody::CommandValue(note) = &ev.value.body else {
            panic!("code observation expected")
        };
        assert_eq!(
            (
                &*note.command,
                &*note.label,
                note.origin,
                note.at,
                note.clock
            ),
            (
                "acme.read_voltage@1",
                label,
                origin,
                Nanos(at),
                ClockName::Engine
            )
        );
        assert_eq!(note.value, Value::Quantity(volts(value, 0)).into());
        assert_eq!(encode_line(&ev.value, &units).unwrap(), line);
    }
    assert_eq!(lines.next(), None);
}

#[test]
fn manual_intent_loss_idle_read_and_guard_refusal_remain_separate_record_lines() {
    use hbs_record::{ManualMember, ManualOutcome};
    use hbs_schema::{EffectClass, Source};
    let mut lines = include_str!("../../../../fixtures/s5/control/manual.lines").lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    let units = UnitTable::product();
    for (index, (n, session, rev, token, at, intervention)) in [
        (3, 7, 9, Some(3), 14, true),
        (4, 7, 9, Some(3), 17, false),
        (1, 8, 2, None, 5, false),
        (1, 8, 3, None, 8, false),
    ]
    .into_iter()
    .enumerate()
    {
        let line = lines.next().unwrap();
        let parsed = decode_line(line, &units).unwrap();
        assert!(parsed.unknown_fields.is_empty());
        assert_eq!((parsed.value.n, parsed.value.source), (n, Source::Bench));
        let EventBody::Manual(e) = &parsed.value.body else {
            panic!("manual record")
        };
        assert_eq!(
            (
                e.session,
                e.revision,
                e.halted_token,
                e.at.0,
                e.is_intervention()
            ),
            (session, rev, token, at, intervention)
        );
        assert_eq!((e.role.as_str(), e.clock), ("main", ClockName::Engine));
        if index < 2 {
            assert_eq!(e.below_min.len(), 1);
            assert_eq!(e.below_min[0].limit, "rail.vbat.min");
        } else {
            assert!(e.below_min.is_empty());
        }
        if index == 2 {
            assert!(matches!(&e.member,ManualMember::Read(n) if n.as_str()=="current"));
            assert_eq!(e.effect, EffectClass::Observe);
        } else {
            assert!(matches!(&e.member,ManualMember::Verb(n) if n.as_str()=="set"));
            assert_eq!(e.effect, EffectClass::Setpoint);
        }
        if index < 2 {
            assert_eq!(e.args[0].0.as_str(), "voltage");
            assert_eq!(e.args[0].1, Value::Quantity(volts(12, 0)).into());
        }
        match (index, &e.outcome) {
            (0 | 2, ManualOutcome::Requested) => {}
            (
                1,
                ManualOutcome::Issued {
                    outcome: hbs_record::LineOutcome::Unknown,
                    detail: Some(d),
                },
            ) => assert_eq!(
                (&*d.kind, d.text.as_deref()),
                ("reply_lost", Some("example"))
            ),
            (
                3,
                ManualOutcome::Refused(hbs_record::RefusalError::EffectRefused {
                    effect: EffectClass::Setpoint,
                }),
            ) => {}
            _ => panic!("wrong manual outcome"),
        }
        assert_eq!(encode_line(&parsed.value, &units).unwrap(), line);
    }
    assert!(lines.next().is_none());
}
