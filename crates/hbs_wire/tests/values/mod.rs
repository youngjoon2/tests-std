//! The value rules of `hbs_wire.md` 4, branch by branch: the argument a host sends
//! (`value_to_wire`), the returned value a host receives (`value_from_wire`), the argument a
//! simulator receives (`arg_from_wire`) and the value a simulator answers
//! (`value_out_to_wire`), the last for each of the five kinds of value with the round trip
//! through `value_from_wire`.

use crate::support::raw;
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{
    ClockName, Dimension, Nanos, Origin, Quantity, TimeInterval, UnitTable, Value, ValueType,
};
use hbs_wire::device::{
    ArgValue, ValueFault, ValueOut, arg_from_wire, value_from_wire, value_out_to_wire,
    value_to_wire,
};
use hbs_wire::{Known, RawJson, WireError};

fn arg(value: &str, unit: Option<&str>) -> ArgValue {
    ArgValue {
        value: value.to_owned(),
        unit: unit.map(str::to_owned),
    }
}

fn returned(json: &str, unit: Option<&str>) -> ValueOut {
    ValueOut {
        value: RawJson::new(raw(json)),
        unit: unit.map(str::to_owned),
        origin: Known::Known(Origin::Measured),
        t: TimeInterval {
            earliest: Some(Nanos(0)),
            latest: Nanos(0),
        },
        clock: Known::Known(ClockName::Virtual),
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
    assert_eq!(value_to_wire(&Value::Int(-7)), Ok(arg("-7", None)));
    assert_eq!(
        value_to_wire(&Value::Int(i128::MIN)),
        Ok(arg("-170141183460469231731687303715884105728", None))
    );
    assert_eq!(
        value_to_wire(&Value::Word(name("high"))),
        Ok(arg("high", None))
    );
    assert_eq!(
        value_to_wire(&Value::Text("a \"b\"".to_owned())),
        Ok(arg("a \"b\"", None))
    );
    // A Bool argument has no spelling in this version.
    assert!(matches!(
        value_to_wire(&Value::Bool(true)),
        Err(WireError::Unencodable { .. })
    ));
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
        ),
        (Value::Int(-42), ValueType::Int, "\"-42\"", None),
        (Value::Bool(false), ValueType::Bool, "false", None),
        (
            Value::Text("a \"quoted\"\nline".to_owned()),
            ValueType::Text,
            r#""a \"quoted\"\nline""#,
            None,
        ),
        (
            Value::Word(name("on")),
            words(&["off", "on"]),
            "\"on\"",
            None,
        ),
    ];
    for (value, declared, json, symbol) in cases {
        let out = match value_out_to_wire(&value, Origin::SetpointReadback, t, ClockName::Virtual) {
            Ok(out) => out,
            Err(error) => panic!("{value:?}: {error:?}"),
        };
        assert_eq!(
            out,
            ValueOut {
                value: RawJson::new(raw(json)),
                unit: symbol.map(str::to_owned),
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
