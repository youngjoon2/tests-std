//! FX-FMT (judgment 99, GEN-R-13): register quantities against the hand bytes of
//! `fixtures/s9/register/values.cases`, and through whole binary templates. FX-CONF: integer
//! registers against `integers.cases`.
use super::descriptor;
use crate::{format, template};
use hbs_bench::template::{
    Order, Register, RegisterLayout, RegisterWidth, TemplatePart, ValueFormat,
};
use hbs_schema::{Decimal, Name, Quantity, UnitTable, Value, ValueType};

const CASES: &str = include_str!("../../../../fixtures/s9/register/values.cases");
const INTEGERS: &str = include_str!("../../../../fixtures/s9/register/integers.cases");
const PACK: &str = include_str!("../../../../fixtures/s9/register/pack/supply.driver.toml");

/// The declared format as a hex-framed reply of one register reads it.
fn declared(text: &str) -> ValueFormat {
    let desc = descriptor(&format!(
        "framing = {{ kind = \"hex\", reply_timeout = \"1 s\" }}\nidentify = \"none\"\n[reading.r]\nquery = \"00\"\nreply = \"{{v:{text}}}\"\n"
    ));
    match &desc.readings[0].exchange.reply.parts[..] {
        [part] => match &part.value {
            TemplatePart::Placeholder { format, .. } => format.clone(),
            TemplatePart::Literal(_) => panic!("{text}: no placeholder"),
        },
        _ => panic!("{text}: one part"),
    }
}

/// The hand bytes as the binary matcher hands a capture over: compact hexadecimal digits.
fn digits(wire: &str) -> String {
    wire.split_ascii_whitespace().collect()
}

fn quantity(text: &str) -> Quantity {
    Quantity::parse(text, &UnitTable::product()).unwrap()
}

#[test]
fn register_quantities_spell_and_read_exactly_the_hand_bytes_and_refuse_the_rest() {
    // Mutation: a byte or word order is swapped, two's complement is dropped, a value is
    // rounded or clamped into the width, or a reply of another width is accepted.
    let units = UnitTable::product();
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-register-values 1"));
    let mut counts = [0; 4];
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells = line.split('|').collect::<Vec<_>>();
        let format = declared(cells[1]);
        let ValueFormat::Decimal { unit, .. } = &format else {
            panic!("{line}: not a quantity format")
        };
        let kind = ValueType::Quantity(unit.dimension.clone());
        match cells[..] {
            ["both", _, value, wire] => {
                let value = Value::Quantity(quantity(value));
                assert_eq!(
                    format::spell(&value, &format).unwrap(),
                    digits(wire),
                    "{line}"
                );
                assert_eq!(
                    format::parse(&digits(wire), &format, &kind, &[], &units).unwrap(),
                    value,
                    "{line}"
                );
                counts[0] += 1;
            }
            ["send", _, value, wire] => {
                let value = Value::Quantity(quantity(value));
                assert_eq!(
                    format::spell(&value, &format).unwrap(),
                    digits(wire),
                    "{line}"
                );
                counts[1] += 1;
            }
            ["refuse", _, value, cause] => {
                let refused = format::spell(&Value::Quantity(quantity(value)), &format)
                    .unwrap_err()
                    .english;
                let expected = match cause {
                    "range" => "outside the register range",
                    "step" => "no whole number of register steps",
                    "unit" => "unit conversion",
                    _ => panic!("{line}: hand cause"),
                };
                assert!(refused.contains(expected), "{line}: {refused}");
                counts[2] += 1;
            }
            ["width", _, wire] => {
                let refused = format::parse(&digits(wire), &format, &kind, &[], &units)
                    .unwrap_err()
                    .english;
                assert!(refused.contains("register width"), "{line}: {refused}");
                counts[3] += 1;
            }
            _ => panic!("hand case {line}"),
        }
    }
    assert_eq!(counts, [27, 3, 10, 3]);
}

#[test]
fn a_register_format_carries_only_a_quantity_and_only_a_consistent_declaration() {
    // Mutation: an integer field is spelled through a step, or a hand-built register whose
    // orders do not fit its width is written.
    let units = UnitTable::product();
    let format = declared("reg(s16,msb_first,0.01 V)");
    assert!(format::spell(&Value::Int(1234), &format).is_err());
    assert!(format::parse("04d2", &format, &ValueType::Int, &[], &units).is_err());
    let ValueFormat::Decimal {
        precision, unit, ..
    } = format
    else {
        panic!("quantity format")
    };
    let register = |width, word_order, step| Register {
        layout: RegisterLayout {
            width,
            signed: true,
            byte_order: Some(Order::MostSignificantFirst),
            word_order,
        },
        step: Decimal::parse(step).unwrap(),
    };
    for register in [
        register(
            RegisterWidth::Bits16,
            Some(Order::MostSignificantFirst),
            "0.01",
        ),
        register(RegisterWidth::Bits32, None, "0.01"),
        register(RegisterWidth::Bits8, None, "0.01"),
        register(RegisterWidth::Bits16, None, "0"),
    ] {
        let format = ValueFormat::Decimal {
            precision,
            unit: unit.clone(),
            register: Some(register),
        };
        let value = Value::Quantity(quantity("12.34 V"));
        assert!(
            format::spell(&value, &format)
                .unwrap_err()
                .english
                .contains("inconsistent register declaration")
        );
        assert!(format::parse("04d2", &format, &value_type(&value), &[], &units).is_err());
    }
}

#[test]
fn integer_registers_spell_and_read_exactly_the_hand_bytes_and_refuse_the_rest() {
    // Mutation (FX-CONF): an integer register drops two's complement, swaps a byte or word
    // order, wraps or clamps a value outside its width, accepts a reply of another width, or
    // carries a quantity, bytes or an unsigned hex reading of the same digits.
    let units = UnitTable::product();
    let mut lines = INTEGERS.lines();
    assert_eq!(lines.next(), Some("hbs-register-integers 1"));
    let mut counts = [0; 3];
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells = line.split('|').collect::<Vec<_>>();
        let format = declared(cells[1]);
        assert!(
            matches!(format, ValueFormat::Integer { .. }),
            "{line}: not an integer register"
        );
        match cells[..] {
            ["both", _, value, wire] => {
                let value = Value::Int(value.parse().unwrap());
                assert_eq!(
                    format::spell(&value, &format).unwrap(),
                    digits(wire),
                    "{line}"
                );
                assert_eq!(
                    format::parse(&digits(wire), &format, &ValueType::Int, &[], &units).unwrap(),
                    value,
                    "{line}"
                );
                counts[0] += 1;
            }
            ["refuse", _, value] => {
                let refused = format::spell(&Value::Int(value.parse().unwrap()), &format)
                    .unwrap_err()
                    .english;
                assert!(
                    refused.contains("outside the register range"),
                    "{line}: {refused}"
                );
                counts[1] += 1;
            }
            ["width", _, wire] => {
                let refused = format::parse(&digits(wire), &format, &ValueType::Int, &[], &units)
                    .unwrap_err()
                    .english;
                assert!(refused.contains("register width"), "{line}: {refused}");
                counts[2] += 1;
            }
            _ => panic!("hand case {line}"),
        }
    }
    assert_eq!(counts, [22, 10, 4]);
    let format = declared("reg(s16,msb_first)");
    let volts = Value::Quantity(quantity("12.34 V"));
    assert!(format::spell(&volts, &format).is_err());
    assert!(format::spell(&Value::Bytes(vec![4, 0xd2]), &format).is_err());
    assert!(
        format::parse(
            "04d2",
            &format,
            &ValueType::Quantity(hbs_schema::Dimension::Voltage),
            &[],
            &units
        )
        .is_err()
    );
    // A hand layout whose orders do not fit its width is written by no path.
    let wrong = ValueFormat::Integer {
        layout: RegisterLayout {
            width: RegisterWidth::Bits16,
            signed: true,
            byte_order: None,
            word_order: None,
        },
    };
    assert!(
        format::spell(&Value::Int(1), &wrong)
            .unwrap_err()
            .english
            .contains("inconsistent register declaration")
    );
    assert!(format::parse("0001", &wrong, &ValueType::Int, &[], &units).is_err());
}

#[test]
fn an_integer_register_sits_at_its_fixed_width_in_a_whole_binary_template_only() {
    // Mutation: an integer register has no fixed width in a binary reply, so the next field
    // reads the wrong bytes, or it is written in a line frame.
    let desc = descriptor(
        "framing = { kind = \"hex\", reply_timeout = \"1 s\" }\nidentify = \"none\"\n\
         [reading.r]\nquery = \"00 {n:reg(s16,lsb_first)} {m:reg(u8)}\"\n\
         reply = \"01 {n:reg(s32,msb_first,lsw_first)}{m:reg(u8)}\"\n",
    );
    let exchange = &desc.readings[0].exchange;
    let units = UnitTable::product();
    let values = [(name("n"), Value::Int(-2)), (name("m"), Value::Int(200))];
    assert_eq!(
        template::send(&exchange.query, &values, true).unwrap(),
        [0, 0xfe, 0xff, 0xc8]
    );
    assert!(
        template::send(&exchange.query, &values, false)
            .unwrap_err()
            .english
            .contains("binary framing")
    );
    let fields = [(name("n"), ValueType::Int), (name("m"), ValueType::Int)];
    let reply = [1, 0xff, 0xfe, 0xff, 0xff, 0xc8];
    assert_eq!(template::fixed_bytes(&exchange.reply).unwrap(), 6);
    assert_eq!(
        template::reply(&exchange.reply, &reply, &fields, &[], &units, true).unwrap(),
        values
    );
    assert!(template::reply(&exchange.reply, &reply[..5], &fields, &[], &units, true).is_err());
}

fn value_type(value: &Value) -> ValueType {
    match value {
        Value::Quantity(quantity) => ValueType::Quantity(quantity.unit.dimension.clone()),
        _ => panic!("quantity"),
    }
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

#[test]
fn whole_binary_templates_place_each_register_at_its_fixed_width() {
    // Mutation: a register capture takes a hex width or no fixed width, so the second
    // register of one reply reads the wrong bytes, or a register is written in a line frame.
    let desc = descriptor(PACK);
    let units = UnitTable::product();
    let set = &desc
        .verbs
        .iter()
        .find(|v| v.name.value == name("set"))
        .unwrap()
        .send;
    let values = [
        (name("voltage"), Value::Quantity(quantity("-12.34 V"))),
        (name("limit"), Value::Quantity(quantity("2.5 A"))),
    ];
    assert_eq!(
        template::send(set, &values, true).unwrap(),
        [0x10, 0, 0x20, 0, 3, 6, 0xfb, 0x2e, 0, 0x19, 0, 0]
    );
    assert!(
        template::send(set, &values, false)
            .unwrap_err()
            .english
            .contains("binary framing")
    );
    let setpoint = &desc
        .readings
        .iter()
        .find(|r| r.name.value == name("setpoint"))
        .unwrap()
        .exchange
        .reply;
    let fields = [
        (
            name("voltage"),
            ValueType::Quantity(hbs_schema::Dimension::Voltage),
        ),
        (
            name("limit"),
            ValueType::Quantity(hbs_schema::Dimension::Current),
        ),
    ];
    let reply = [3, 6, 0xfb, 0x2e, 0, 0x19, 0, 0];
    assert_eq!(
        template::reply(setpoint, &reply, &fields, &[], &units, true).unwrap(),
        values
    );
    assert_eq!(template::fixed_bytes(setpoint).unwrap(), 8);
    for wrong in [&reply[..7], &[3, 6, 0xfb, 0x2e, 0, 0x19, 0, 0, 0][..]] {
        assert!(template::reply(setpoint, wrong, &fields, &[], &units, true).is_err());
    }
    assert!(
        template::reply(setpoint, &reply, &fields, &[], &units, false)
            .unwrap_err()
            .english
            .contains("binary framing")
    );
}
