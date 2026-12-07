//! The value rules of `hbs_wire.md` 4, branch by branch: the argument a host sends
//! (`value_to_wire`), the returned value a host receives (`value_from_wire`), the argument a
//! simulator receives (`arg_from_wire`) and the value a simulator answers
//! (`value_out_to_wire`), the last for each kind of value with the round trip through
//! `value_from_wire`, and the member `as` of `hbs_wire.md` 4.1 both ways (S2-N12). A returned
//! value reads the same whatever origin, time and clock come with it, also an origin or a
//! clock this version does not know and a time without its earlier bound, as the reference
//! replies hold them.

use crate::support::{File, json_string, lines, raw, transcript, variants};
use hbs_record::fixtures::TEXT_RAW_RESULTS;
use hbs_schema::fixtures::{amps, decimal, name, type_name, unit, volts};
use hbs_schema::{
    ClockName, Dimension, Nanos, Origin, Quantity, TimeInterval, UnitTable, Value, ValueType,
};
use hbs_wire::device::{
    ArgValue, Body, Invoke, Invoked, ValueFault, ValueKind, ValueOut, arg_from_wire,
    value_from_wire, value_out_to_wire, value_to_wire,
};
use hbs_wire::session::ArgSlot;
use hbs_wire::{Known, RawJson};
use serde_json::value::RawValue;
use std::collections::BTreeMap;

/// An argument whose value is the JSON string of `value`.
fn arg(value: &str, unit: Option<&str>) -> ArgValue {
    ArgValue {
        value: json_string(value),
        unit: unit.map(str::to_owned),
        kind: None,
    }
}

fn returned(json: &str, unit: Option<&str>) -> ValueOut {
    returned_with(
        json,
        unit,
        Known::Known(Origin::Measured),
        at(Some(0), 0),
        Known::Known(ClockName::Virtual),
    )
}

fn returned_with(
    json: &str,
    unit: Option<&str>,
    origin: Known<Origin>,
    t: TimeInterval,
    clock: Known<ClockName>,
) -> ValueOut {
    ValueOut {
        value: RawJson::new(raw(json)),
        unit: unit.map(str::to_owned),
        kind: None,
        origin,
        t,
        clock,
    }
}

fn at(earliest: Option<u64>, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: earliest.map(Nanos),
        latest: Nanos(latest),
    }
}

fn voltage() -> ValueType {
    ValueType::Quantity(Dimension::Voltage)
}

fn words(all: &[&str]) -> ValueType {
    ValueType::Enum(all.iter().map(|word| name(word)).collect())
}

fn from_wire(json: &str, unit: Option<&str>, expected: &ValueType) -> Result<Value, ValueFault> {
    value_from_wire(&returned(json, unit), expected, &UnitTable::product())
}

fn from_arg(value: &str, unit: Option<&str>, expected: &ValueType) -> Result<Value, ValueFault> {
    arg_from_wire(&arg(value, unit), expected, &UnitTable::product())
}

fn not_of_type(raw: &str) -> ValueFault {
    ValueFault::NotOfType {
        raw: raw.to_owned(),
    }
}

fn unit_unknown(symbol: &str) -> ValueFault {
    ValueFault::UnitUnknown {
        symbol: symbol.to_owned(),
    }
}

fn quantity(mantissa: i128, scale: u8, symbol: &str) -> Value {
    Value::Quantity(Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    })
}

/// An argument with the kind `as` names (`hbs_wire.md` 4.1).
fn arg_as(value: &str, kind: ValueKind) -> ArgValue {
    ArgValue {
        kind: Some(Known::Known(kind)),
        ..arg(value, None)
    }
}

/// A quantity and a word are written as in stage 1; every other value has its kind in `as`
/// (S2-N12 gives them their spelling, W-2 (a): stage 1 wrote an integer and a text without
/// `as` and refused a bool).
/// Catches: a quantity in another spelling or with `as`, a value that is neither a quantity
/// nor a word written without its kind, a bool written as a string.
#[test]
fn an_argument_is_sent_in_its_standard_spelling() {
    assert_eq!(
        value_to_wire(&Value::Quantity(volts(120, 1))),
        Ok(arg("12.0", Some("V")))
    );
    assert_eq!(
        value_to_wire(&quantity(-5, 1, "mA")),
        Ok(arg("-0.5", Some("mA")))
    );
    assert_eq!(
        value_to_wire(&quantity(25, 3, "s")),
        Ok(arg("0.025", Some("s")))
    );
    assert_eq!(
        value_to_wire(&Value::Word(name("high"))),
        Ok(arg("high", None))
    );
    assert_eq!(
        value_to_wire(&Value::Int(-7)),
        Ok(arg_as("-7", ValueKind::Int))
    );
    assert_eq!(
        value_to_wire(&Value::Int(i128::MIN)),
        Ok(arg_as(
            "-170141183460469231731687303715884105728",
            ValueKind::Int
        ))
    );
    assert_eq!(
        value_to_wire(&Value::Text("a \"b\"".to_owned())),
        Ok(arg_as("a \"b\"", ValueKind::Text))
    );
    assert_eq!(
        value_to_wire(&Value::Bool(true)),
        Ok(ArgValue {
            value: RawJson::new(raw("true")),
            unit: None,
            kind: Some(Known::Known(ValueKind::Bool)),
        })
    );
    assert_eq!(
        value_to_wire(&Value::Bytes(vec![0x0a, 0xff])),
        Ok(arg_as("0aff", ValueKind::Bytes))
    );
    assert_eq!(
        value_to_wire(&Value::Address(536_870_912)),
        Ok(arg_as("536870912", ValueKind::Address))
    );
    assert_eq!(
        value_to_wire(&Value::Path("build/ecu_a/app.elf".to_owned())),
        Ok(arg_as("build/ecu_a/app.elf", ValueKind::Path))
    );
    assert_eq!(
        value_to_wire(&Value::Role(name("main"))),
        Ok(arg_as("main", ValueKind::Role))
    );
    assert_eq!(
        value_to_wire(&Value::Unit(unit("mV"))),
        Ok(arg_as("mV", ValueKind::Unit))
    );
}

/// A value with `as` is of that kind, which must be the declared type's (`hbs_wire.md` 4.1);
/// a value without `as` is read by its declared type as in stage 1, and the kinds stage 1 did
/// not have take `as`.
/// Catches: an `as` of another kind accepted, an unknown `as` read, a unit beside `as`, a
/// stage-1 value without `as` refused, a bytes, address, path, role or unit value read without
/// its kind, a bool argument without `as` read.
#[test]
fn a_value_with_as_is_read_as_its_kind_and_one_without_as_by_its_type() {
    let units = UnitTable::product();
    let with = |value: &str, kind: Known<ValueKind>, unit: Option<&str>| ValueOut {
        kind: Some(kind),
        ..returned(value, unit)
    };
    let int = ValueType::Int;
    assert_eq!(
        value_from_wire(
            &with("\"291\"", Known::Known(ValueKind::Int), None),
            &int,
            &units
        ),
        Ok(Value::Int(291))
    );
    assert_eq!(
        value_from_wire(
            &with("\"+291\"", Known::Known(ValueKind::Int), None),
            &int,
            &units
        ),
        Ok(Value::Int(291))
    );
    assert_eq!(
        value_from_wire(&returned("\"291\"", None), &int, &units),
        Ok(Value::Int(291))
    );
    for (value, kind, unit) in [
        ("\"291\"", Known::Known(ValueKind::Text), None),
        ("\"291\"", Known::Unrecognized("float".to_owned()), None),
        ("\"291\"", Known::Known(ValueKind::Int), Some("V")),
        ("291", Known::Known(ValueKind::Int), None),
    ] {
        assert_eq!(
            value_from_wire(&with(value, kind.clone(), unit), &int, &units),
            Err(not_of_type(value)),
            "{value} {kind:?} {unit:?}"
        );
    }
    assert_eq!(
        value_from_wire(
            &with("\"12\"", Known::Known(ValueKind::Int), Some("V")),
            &voltage(),
            &units
        ),
        Err(not_of_type("\"12\""))
    );
    for (value, declared) in [
        ("\"0102\"", ValueType::Bytes),
        ("\"4096\"", ValueType::Address),
        ("\"a.txt\"", ValueType::Path),
        ("\"a.elf\"", ValueType::Image),
        ("\"main\"", ValueType::Role(type_name("supply"))),
        ("\"V\"", ValueType::Unit),
    ] {
        assert_eq!(
            value_from_wire(&returned(value, None), &declared, &units),
            Err(not_of_type(value)),
            "{value} without as"
        );
    }
    assert_eq!(
        value_from_wire(
            &with("\"a.elf\"", Known::Known(ValueKind::Path), None),
            &ValueType::Image,
            &units
        ),
        Ok(Value::Path("a.elf".to_owned()))
    );
    assert_eq!(
        value_from_wire(
            &with("\"Volt\"", Known::Known(ValueKind::Unit), None),
            &ValueType::Unit,
            &units
        ),
        Err(unit_unknown("Volt"))
    );
    // An argument: a bool has `as` and is a JSON bool.
    let flag = ArgValue {
        value: RawJson::new(raw("true")),
        unit: None,
        kind: Some(Known::Known(ValueKind::Bool)),
    };
    assert_eq!(
        arg_from_wire(&flag, &ValueType::Bool, &units),
        Ok(Value::Bool(true))
    );
    let bare = ArgValue { kind: None, ..flag };
    assert_eq!(
        arg_from_wire(&bare, &ValueType::Bool, &units),
        Err(not_of_type("true"))
    );
    assert_eq!(
        arg_from_wire(
            &arg_as("0x10", ValueKind::Address),
            &ValueType::Address,
            &units
        ),
        Err(not_of_type("\"0x10\""))
    );
    assert_eq!(
        arg_from_wire(
            &arg_as("16", ValueKind::Address),
            &ValueType::Address,
            &units
        ),
        Ok(Value::Address(16))
    );
}

#[test]
fn a_returned_quantity_keeps_its_unit_and_its_digits() {
    assert_eq!(
        from_wire("\"12000\"", Some("mV"), &voltage()),
        Ok(quantity(12000, 0, "mV"))
    );
    assert_eq!(
        from_wire("\"2.0\"", Some("V"), &voltage()),
        Ok(Value::Quantity(volts(20, 1)))
    );
    assert_eq!(
        from_wire("\"-0.25\"", Some("kV"), &voltage()),
        Ok(quantity(-25, 2, "kV"))
    );
    assert_eq!(
        from_wire("\"1\"", None, &voltage()),
        Err(ValueFault::UnitMissing)
    );
    assert_eq!(
        from_wire("\"1\"", Some("VV"), &voltage()),
        Err(unit_unknown("VV"))
    );
    // A symbol of the table, of another dimension.
    assert_eq!(
        from_wire("\"1\"", Some("A"), &voltage()),
        Err(unit_unknown("A"))
    );
    // Letter case counts: `mv` is no symbol.
    assert_eq!(
        from_wire("\"1\"", Some("mv"), &voltage()),
        Err(unit_unknown("mv"))
    );
    for number in ["\"one\"", "\"1.\"", "\"01\"", "\"1e3\"", "\" 1\"", "\"\""] {
        assert_eq!(
            from_wire(number, Some("V"), &voltage()),
            Err(not_of_type(number)),
            "{number}"
        );
    }
    // A quantity travels as a string only: a JSON number or bool is not one, whatever unit.
    assert_eq!(
        from_wire("12", Some("V"), &voltage()),
        Err(not_of_type("12"))
    );
    assert_eq!(
        from_wire("true", None, &voltage()),
        Err(not_of_type("true"))
    );
}

#[test]
fn a_returned_integer_bool_text_and_word_fit_only_their_types() {
    assert_eq!(
        from_wire("\"-7\"", None, &ValueType::Int),
        Ok(Value::Int(-7))
    );
    assert_eq!(from_wire("\"0\"", None, &ValueType::Int), Ok(Value::Int(0)));
    for not_int in ["\"1.5\"", "\"1.0\"", "\"x\"", "\"007\"", "7"] {
        assert_eq!(
            from_wire(not_int, None, &ValueType::Int),
            Err(not_of_type(not_int)),
            "{not_int}"
        );
    }
    assert_eq!(
        from_wire("\"7\"", Some("V"), &ValueType::Int),
        Err(not_of_type("\"7\""))
    );
    assert_eq!(
        from_wire("true", None, &ValueType::Bool),
        Ok(Value::Bool(true))
    );
    assert_eq!(
        from_wire("false", None, &ValueType::Bool),
        Ok(Value::Bool(false))
    );
    assert_eq!(
        from_wire("\"true\"", None, &ValueType::Bool),
        Err(not_of_type("\"true\""))
    );
    assert_eq!(
        from_wire("true", Some("V"), &ValueType::Bool),
        Err(not_of_type("true"))
    );
    assert_eq!(
        from_wire("\"text with spaces\"", None, &ValueType::Text),
        Ok(Value::Text("text with spaces".to_owned()))
    );
    assert_eq!(
        from_wire("\"\"", None, &ValueType::Text),
        Ok(Value::Text(String::new()))
    );
    assert_eq!(
        from_wire("\"a\"", Some("V"), &ValueType::Text),
        Err(not_of_type("\"a\""))
    );
    assert_eq!(
        from_wire("false", None, &ValueType::Text),
        Err(not_of_type("false"))
    );
    let output = words(&["on", "off"]);
    assert_eq!(
        from_wire("\"on\"", None, &output),
        Ok(Value::Word(name("on")))
    );
    assert_eq!(
        from_wire("\"dimmed\"", None, &output),
        Err(not_of_type("\"dimmed\""))
    );
    assert_eq!(
        from_wire("\"On\"", None, &output),
        Err(not_of_type("\"On\""))
    );
    assert_eq!(
        from_wire("\"on\"", Some("V"), &output),
        Err(not_of_type("\"on\""))
    );
    // The raw text is the received JSON text, whatever its type.
    assert_eq!(
        from_wire(r#"{"a":[1,2]}"#, None, &ValueType::Text),
        Err(not_of_type(r#"{"a":[1,2]}"#))
    );
    assert_eq!(from_wire("null", None, &output), Err(not_of_type("null")));
}

const ORIGINS: [Origin; 6] = [
    Origin::Commanded,
    Origin::Acknowledged,
    Origin::CommandedUnconfirmed,
    Origin::SetpointReadback,
    Origin::Measured,
    Origin::Unknown,
];

const CLOCKS: [ClockName; 4] = [
    ClockName::Engine,
    ClockName::Adapter,
    ClockName::Device,
    ClockName::Virtual,
];

fn unrecognized<T>(text: &str) -> Known<T> {
    Known::Unrecognized(text.to_owned())
}

#[test]
fn the_origin_the_time_and_the_clock_of_a_returned_value_are_not_looked_at() {
    let units = UnitTable::product();
    let output = words(&["off", "on"]);
    // A value of each type that fits it, and values that do not fit theirs: each reads the
    // same whatever origin, time and clock come with it (`hbs_wire.md` 4).
    let cases = [
        (
            "\"12.50\"",
            Some("V"),
            voltage(),
            Ok(quantity(1250, 2, "V")),
        ),
        ("\"-7\"", None, ValueType::Int, Ok(Value::Int(-7))),
        ("true", None, ValueType::Bool, Ok(Value::Bool(true))),
        (
            "\"a text\"",
            None,
            ValueType::Text,
            Ok(Value::Text("a text".to_owned())),
        ),
        ("\"on\"", None, output.clone(), Ok(Value::Word(name("on")))),
        ("\"dimmed\"", None, output, Err(not_of_type("\"dimmed\""))),
        ("\"1\"", None, voltage(), Err(ValueFault::UnitMissing)),
        ("\"1\"", Some("A"), voltage(), Err(unit_unknown("A"))),
    ];
    // Every origin and clock of this version, and spellings it does not know (another letter
    // case among them).
    let mut origins: Vec<Known<Origin>> = ORIGINS.into_iter().map(Known::Known).collect();
    origins.extend(["estimated", "Measured"].map(unrecognized));
    let mut clocks: Vec<Known<ClockName>> = CLOCKS.into_iter().map(Known::Known).collect();
    clocks.extend(["wall", "Virtual"].map(unrecognized));
    // Both bounds, no earlier bound, and bounds in either order.
    let times = [
        at(Some(0), 0),
        at(None, 0),
        at(None, u64::MAX),
        at(Some(u64::MAX), 0),
    ];
    for (json, unit, declared, expected) in &cases {
        for origin in &origins {
            for t in times {
                for clock in &clocks {
                    let out = returned_with(json, *unit, origin.clone(), t, clock.clone());
                    assert_eq!(
                        value_from_wire(&out, declared, &units),
                        *expected,
                        "{json} {origin:?} {t:?} {clock:?}"
                    );
                }
            }
        }
    }
}

/// The `result` of the reply on line `number` (from 1) of a transcript or of `variants.lines`.
fn result_on(file: &File, number: usize) -> Box<RawValue> {
    let all = lines(file);
    let context = format!("{} line {number}", file.name);
    let Some(json) = all.get(number - 1).and_then(|line| line.strip_prefix("< ")) else {
        panic!("{context}: not a reply line");
    };
    let mut envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
        Ok(envelope) => envelope,
        Err(error) => panic!("{context}: {error}"),
    };
    match envelope.remove("result") {
        Some(result) => result,
        None => panic!("{context}: no result"),
    }
}

/// Line `number` (from 1, after the version line) of `peer_faults_results.lines`.
fn raw_result(number: usize) -> Box<RawValue> {
    match TEXT_RAW_RESULTS.lines().nth(number) {
        Some(text) => raw(text),
        None => panic!("peer_faults_results.lines has no line {number}"),
    }
}

/// One returned value of a reference reply, what comes with it, and what it reads as.
struct Returned {
    context: &'static str,
    result: Box<RawValue>,
    field: &'static str,
    declared: ValueType,
    origin: Known<Origin>,
    t: TimeInterval,
    clock: Known<ClockName>,
    value: Value,
}

#[test]
fn a_returned_value_of_an_unknown_origin_or_clock_or_without_an_earlier_bound_is_read_by_its_type()
{
    let units = UnitTable::product();
    let output = words(&["off", "on"]);
    let cases = [
        // Test 8 of `peer_faults`: an origin this version does not know.
        Returned {
            context: "peer_faults_results line 1",
            result: raw_result(1),
            field: "output",
            declared: output.clone(),
            origin: unrecognized("estimated"),
            t: at(Some(0), 0),
            clock: Known::Known(ClockName::Virtual),
            value: Value::Word(name("on")),
        },
        // Test 10 of `peer_faults`: no earlier bound.
        Returned {
            context: "peer_faults line 31",
            result: result_on(&transcript("peer_faults"), 31),
            field: "output",
            declared: output,
            origin: Known::Known(Origin::SetpointReadback),
            t: at(None, 0),
            clock: Known::Known(ClockName::Virtual),
            value: Value::Word(name("on")),
        },
        // An origin and a clock this version does not know, together.
        Returned {
            context: "variants line 16",
            result: result_on(&variants(), 16),
            field: "label",
            declared: ValueType::Text,
            origin: unrecognized("estimated"),
            t: at(Some(0), 0),
            clock: unrecognized("wall"),
            value: Value::Text("text with spaces".to_owned()),
        },
        // A quantity without an earlier bound, in the unit it came in.
        Returned {
            context: "variants line 15",
            result: result_on(&variants(), 15),
            field: "level_mv",
            declared: voltage(),
            origin: Known::Known(Origin::Acknowledged),
            t: at(None, 20),
            clock: Known::Known(ClockName::Adapter),
            value: quantity(1500, 0, "mV"),
        },
    ];
    for case in cases {
        let context = case.context;
        let invoked = match Invoked::decode(&case.result) {
            Ok(received) => received,
            Err(error) => panic!("{context}: {error:?}: {}", case.result.get()),
        };
        assert_eq!(invoked.unknown_fields, Vec::<String>::new(), "{context}");
        let Some((_, out)) = invoked
            .value
            .values
            .iter()
            .find(|(field, _)| field == case.field)
        else {
            panic!("{context}: no value {}", case.field);
        };
        // The reference value holds what this case is about.
        assert_eq!(
            (&out.origin, out.t, &out.clock),
            (&case.origin, case.t, &case.clock),
            "{context}"
        );
        assert_eq!(
            value_from_wire(out, &case.declared, &units),
            Ok(case.value.clone()),
            "{context}"
        );
        // The value read is the one whose bytes came: answered again, it has the same text
        // and unit.
        let again = value_out_to_wire(&case.value, Origin::Unknown, case.t, ClockName::Virtual)
            .map(|again| (again.value, again.unit));
        assert_eq!(
            again,
            Ok((out.value.clone(), out.unit.clone())),
            "{context}"
        );
    }
}

#[test]
fn a_received_argument_follows_the_same_rules() {
    assert_eq!(
        from_arg("12000", Some("mV"), &voltage()),
        Ok(quantity(12000, 0, "mV"))
    );
    assert_eq!(
        from_arg("2", Some("A"), &ValueType::Quantity(Dimension::Current)),
        Ok(Value::Quantity(amps(2, 0)))
    );
    assert_eq!(
        from_arg("12", None, &voltage()),
        Err(ValueFault::UnitMissing)
    );
    assert_eq!(
        from_arg("12", Some("A"), &voltage()),
        Err(unit_unknown("A"))
    );
    assert_eq!(
        from_arg("12", Some("XV"), &voltage()),
        Err(unit_unknown("XV"))
    );
    // The raw text of an argument is its value as a JSON string.
    assert_eq!(
        from_arg("twelve", Some("V"), &voltage()),
        Err(not_of_type("\"twelve\""))
    );
    assert_eq!(
        from_arg("a\"b\\", None, &ValueType::Int),
        Err(not_of_type(r#""a\"b\\""#))
    );
    assert_eq!(from_arg("3", None, &ValueType::Int), Ok(Value::Int(3)));
    assert_eq!(
        from_arg("3", Some("V"), &ValueType::Int),
        Err(not_of_type("\"3\""))
    );
    assert_eq!(
        from_arg("3.0", None, &ValueType::Int),
        Err(not_of_type("\"3.0\""))
    );
    // A Bool parameter has no argument spelling in this version: every argument fails it.
    for text in ["true", "false", "1"] {
        assert_eq!(
            from_arg(text, None, &ValueType::Bool),
            Err(not_of_type(&format!("\"{text}\""))),
            "{text}"
        );
    }
    assert_eq!(
        from_arg("free text", None, &ValueType::Text),
        Ok(Value::Text("free text".to_owned()))
    );
    assert_eq!(
        from_arg("free", Some("V"), &ValueType::Text),
        Err(not_of_type("\"free\""))
    );
    let range = words(&["low", "high"]);
    assert_eq!(
        from_arg("high", None, &range),
        Ok(Value::Word(name("high")))
    );
    assert_eq!(
        from_arg("medium", None, &range),
        Err(not_of_type("\"medium\""))
    );
    assert_eq!(
        from_arg("high", Some("V"), &range),
        Err(not_of_type("\"high\""))
    );
}

/// The one argument of a `device.invoke` read by the codec, as a simulator receives it: the
/// argument's value is the JSON text `value`, written by hand with the escapes under test.
fn received_arg(value: &str, unit: Option<&str>) -> ArgValue {
    let unit = unit.map_or_else(String::new, |unit| format!(r#","unit":"{unit}""#));
    let request = format!(
        r#"{{"device":"d1","endpoint":"twin","call":"c1","verb":"set","channel":"1","args":{{"count":{{"value":{value}{unit}}}}},"deadline_ms":5000}}"#
    );
    let received = match Invoke::decode(&raw(&request)) {
        Ok(received) => received,
        Err(error) => panic!("{request}: {error:?}"),
    };
    assert!(received.unknown_fields.is_empty(), "{request}");
    match received.value.args.into_iter().next() {
        Some((_, ArgSlot::Value(arg))) => arg,
        other => panic!("{request}: no argument's value: {other:?}"),
    }
}

/// W-1 (`hbs_wire.md` 4 and 17.5): a received argument holds the escapes it came with, but the
/// raw text of its fault is the string in the standard escapes, the answer from before the
/// argument's value became `RawJson`. `hbs-sim` repeats that text in the `detail` of its
/// refusal, so the same request gets the same answer bytes as before.
#[test]
fn the_raw_text_of_a_received_argument_has_the_standard_escapes_not_the_received_ones() {
    let units = UnitTable::product();
    let int = ValueType::Int;
    for (received, standard) in [
        (r#""\u0031x""#, r#""1x""#),
        (r#""a\/b""#, r#""a/b""#),
        (r#""\u0009""#, r#""\t""#),
        (r#""\u001F""#, r#""\u001f""#),
        (r#""\u0022\u005c""#, r#""\"\\""#),
        (r#""\uD83D\uDE00""#, "\"\u{1F600}\""),
    ] {
        assert_eq!(
            arg_from_wire(&received_arg(received, None), &int, &units),
            Err(not_of_type(standard)),
            "{received}"
        );
    }
    assert_eq!(
        arg_from_wire(
            &received_arg(r#""\u0074welve""#, Some("V")),
            &voltage(),
            &units
        ),
        Err(not_of_type(r#""twelve""#))
    );
    let range = words(&["low", "high"]);
    assert_eq!(
        arg_from_wire(&received_arg(r#""m\u00e9dium""#, None), &range, &units),
        Err(not_of_type("\"m\u{e9}dium\""))
    );
    // The escapes change no value: a received value of the type reads as itself.
    assert_eq!(
        arg_from_wire(&received_arg(r#""\u0033""#, None), &int, &units),
        Ok(Value::Int(3))
    );
    assert_eq!(
        arg_from_wire(&received_arg(r#""\u0068igh""#, None), &range, &units),
        Ok(Value::Word(name("high")))
    );
    // A value that is no JSON string (built in the process: the codec refuses it on reading)
    // is its JSON text as held.
    for text in ["291", "true"] {
        let arg = ArgValue {
            value: RawJson::new(raw(text)),
            unit: None,
            kind: None,
        };
        assert_eq!(
            arg_from_wire(&arg, &int, &units),
            Err(not_of_type(text)),
            "{text}"
        );
    }
}

/// Every kind of value answered with its spelling (`hbs_wire.md` 4.1: a quantity and a word
/// without `as`, every other value with its kind) and read back by its declared type (S2-N12
/// gives the kinds of stage 1 their `as`, W-2 (a)).
/// Catches: a value answered without its kind or with another, a bool answered as a string, an
/// answer that does not read back as the value.
#[test]
fn every_kind_of_value_is_answered_and_read_back_as_itself() {
    let units = UnitTable::product();
    let t = TimeInterval {
        earliest: Some(Nanos(5)),
        latest: Nanos(7),
    };
    let cases = [
        (
            quantity(-1250, 3, "mA"),
            ValueType::Quantity(Dimension::Current),
            "\"-1.250\"",
            Some("mA"),
            None,
        ),
        (
            Value::Int(-42),
            ValueType::Int,
            "\"-42\"",
            None,
            Some(ValueKind::Int),
        ),
        (
            Value::Bool(false),
            ValueType::Bool,
            "false",
            None,
            Some(ValueKind::Bool),
        ),
        (
            Value::Text("a \"quoted\"\nline".to_owned()),
            ValueType::Text,
            r#""a \"quoted\"\nline""#,
            None,
            Some(ValueKind::Text),
        ),
        (
            Value::Word(name("on")),
            words(&["off", "on"]),
            "\"on\"",
            None,
            None,
        ),
        (
            Value::Bytes(vec![1, 2]),
            ValueType::Bytes,
            "\"0102\"",
            None,
            Some(ValueKind::Bytes),
        ),
        (
            Value::Address(134_217_728),
            ValueType::Address,
            "\"134217728\"",
            None,
            Some(ValueKind::Address),
        ),
        (
            Value::Path("build/ecu_a/app.elf".to_owned()),
            ValueType::Image,
            "\"build/ecu_a/app.elf\"",
            None,
            Some(ValueKind::Path),
        ),
        (
            Value::Role(name("uart")),
            ValueType::Role(type_name("console")),
            "\"uart\"",
            None,
            Some(ValueKind::Role),
        ),
        (
            Value::Unit(unit("mA")),
            ValueType::Unit,
            "\"mA\"",
            None,
            Some(ValueKind::Unit),
        ),
    ];
    for (value, declared, json, symbol, kind) in cases {
        let out = match value_out_to_wire(&value, Origin::SetpointReadback, t, ClockName::Virtual) {
            Ok(out) => out,
            Err(error) => panic!("{value:?}: {error:?}"),
        };
        assert_eq!(
            out,
            ValueOut {
                value: RawJson::new(raw(json)),
                unit: symbol.map(str::to_owned),
                kind: kind.map(Known::Known),
                origin: Known::Known(Origin::SetpointReadback),
                t,
                clock: Known::Known(ClockName::Virtual),
            },
            "{value:?}"
        );
        assert_eq!(value_from_wire(&out, &declared, &units), Ok(value));
    }
    // An earlier bound that is not known stays not known.
    let unknown_start = TimeInterval {
        earliest: None,
        latest: Nanos(9),
    };
    let out = value_out_to_wire(
        &Value::Int(1),
        Origin::Unknown,
        unknown_start,
        ClockName::Device,
    );
    assert_eq!(
        out.map(|out| (out.t, out.clock)),
        Ok((unknown_start, Known::Known(ClockName::Device)))
    );
}
