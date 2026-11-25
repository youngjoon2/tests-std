//! The extractor `number` of a derived reading (`hbs_catalog.md` 16.4.1, package FX-ENG3): the
//! pattern's grammar, the rule that takes a number out of a text against a table written by
//! hand, a property over written numbers, and the declarations `number_source` takes and
//! refuses. The planner and the engine both call these functions (one rule).

use hbs_catalog::extract::{Extracted, NumberPattern, PatternFault, number_source, number_value};
use hbs_catalog::fixtures::std_console_v1;
use hbs_catalog::{DeviceType, ReadingField};
use hbs_schema::fixtures::name;
use hbs_schema::{Decimal, Quantity, UnitTable, Value, ValueType};
use proptest::prelude::*;

fn pattern(text: &str) -> NumberPattern {
    match NumberPattern::parse(text) {
        Ok(pattern) => pattern,
        Err(fault) => panic!("{text:?} is a pattern: {fault:?}"),
    }
}

fn number(text: &str) -> Extracted {
    match Decimal::parse(text) {
        Ok(decimal) => Extracted::Number(decimal),
        Err(error) => panic!("{text:?} is a decimal: {error:?}"),
    }
}

/// A pattern holds `{}` exactly once. Catches: a text without `{}` taken as a pattern that
/// matches nothing (every line would read as "other"), a second `{}` taken as literal text.
#[test]
fn a_pattern_holds_the_placeholder_exactly_once() {
    for (text, fault) in [
        ("VBAT= mV", PatternFault::NoPlaceholder),
        ("", PatternFault::NoPlaceholder),
        ("V=*", PatternFault::NoPlaceholder),
        ("{} and {}", PatternFault::ManyPlaceholders),
        ("{}{}", PatternFault::ManyPlaceholders),
    ] {
        assert_eq!(NumberPattern::parse(text), Err(fault), "{text:?}");
    }
    for text in ["{}", "VBAT={} mV", "{} rpm", "T={}", "{ {} }"] {
        assert!(NumberPattern::parse(text).is_ok(), "{text:?}");
    }
}

/// The rule against a table written by hand: the leftmost place, the longest number, the texts
/// around it matched as written, the digits after the point kept, leading zeros of the whole
/// part read away, a sign, a point that no digit follows, overlapping places, and the texts that
/// are about the reading without a number (`Unread`) or not about it (`Other`). Catches: a
/// substring number taken where the pattern's texts do not touch it, the first place of the
/// text before `{}` only (`aaa5`), a number read with an exponent or as hexadecimal, a scale
/// dropped (`3.30` read as `3.3`), a line without a number read as 0.
#[test]
fn the_number_is_taken_where_the_pattern_s_texts_touch_it() {
    let cases: &[(&str, &str, Extracted)] = &[
        ("VBAT={} mV", "VBAT=3300 mV", number("3300")),
        ("VBAT={} mV", "[  1.250] VBAT=3300 mV ok", number("3300")),
        ("VBAT={} mV", "VBAT=3.30 mV", number("3.30")),
        ("VBAT={} mV", "VBAT=-12.5 mV", number("-12.5")),
        ("VBAT={} mV", "VBAT=+7 mV", number("7")),
        ("VBAT={} mV", "VBAT=0042 mV", number("42")),
        ("VBAT={} mV", "VBAT=00.5 mV", number("0.5")),
        ("VBAT={} mV", "VBAT=?? mV", Extracted::Unread),
        ("VBAT={} mV", "VBAT= mV", Extracted::Unread),
        ("VBAT={} mV", "VBAT=0x1F mV", Extracted::Unread),
        ("VBAT={} mV", "VBAT=3.3e3 mV", Extracted::Unread),
        ("VBAT={} mV", "VBAT=12. mV", Extracted::Unread),
        ("VBAT={} mV", "VBAT=3300mV", Extracted::Other),
        ("VBAT={} mV", "boot ok", Extracted::Other),
        ("VBAT={} mV", "mV VBAT=", Extracted::Other),
        ("VBAT={} mV", "VBAT=x mV VBAT=5 mV", number("5")),
        ("VBAT={}", "VBAT=3300 mV", number("3300")),
        ("VBAT={}", "VBAT=", Extracted::Unread),
        ("{} rpm", "speed 1200 rpm", number("1200")),
        ("{} rpm", "speed x12 rpm", number("12")),
        ("{} rpm", "speed rpm", Extracted::Unread),
        ("{}", "abc123def", number("123")),
        ("{}", "a 1 b 2", number("1")),
        ("{}", "no digits here", Extracted::Unread),
        ("{}", "", Extracted::Unread),
        ("aa{}", "aaa5", number("5")),
        ("T=-{}", "T=-5", number("5")),
        ("T={}", "T=-5", number("-5")),
        ("v{}.", "v1.5.", number("1.5")),
        ("v{}.", "v1.", number("1")),
        ("경계={}", "경계=7", number("7")),
        (
            "x={}",
            "x=0.1234567890123456789012345678901",
            Extracted::Unread,
        ),
    ];
    for (written, text, expected) in cases {
        assert_eq!(
            pattern(written).extract(text),
            *expected,
            "{written:?} over {text:?}"
        );
    }
}

/// The value of a number is the number as written in the unit given. Catches: a value
/// converted to the unit's base, a scale changed.
#[test]
fn the_value_is_the_number_in_the_given_unit() {
    let units = UnitTable::product();
    let Some(millivolts) = units.lookup("mV").cloned() else {
        panic!("the product units have mV");
    };
    let Extracted::Number(read) = pattern("VBAT={} mV").extract("VBAT=3.30 mV") else {
        panic!("the line gives a number");
    };
    assert_eq!(
        number_value(read, &millivolts),
        Value::Quantity(Quantity {
            value: Decimal::parse("3.30").unwrap(),
            unit: millivolts,
        })
    );
}

fn std_console() -> DeviceType {
    std_console_v1()
}

/// `number_source` takes std's `console.number` (from `line`, its field `text`) and refuses
/// every declaration the extractor cannot read: another extractor word, a field on the derived
/// reading, an input missing, renamed or of another type, a third input, a `from` reading that
/// is a level, derived itself, or whose field is not a text, and a reading that is not derived.
/// Catches: a derived reading run with an input it does not have (the engine would invent a
/// pattern), a source read from a field that holds no text.
#[test]
fn the_source_of_a_derived_reading_is_its_declaration() {
    let console = std_console();
    let Some(derived) = console.reading(&name("number")) else {
        panic!("std's console has number");
    };
    let Some(source) = number_source(&console, derived) else {
        panic!("std's console.number has a source");
    };
    assert_eq!(source.from.name, name("line"));
    assert_eq!(source.field.name, name("text"));
    assert!(number_source(&console, console.reading(&name("line")).unwrap()).is_none());
    let changed = |change: &dyn Fn(&mut DeviceType)| {
        let mut kind = std_console();
        change(&mut kind);
        let reading = kind.reading(&name("number")).unwrap().clone();
        number_source(&kind, &reading).is_some()
    };
    fn number(kind: &mut DeviceType) -> &mut hbs_catalog::Reading {
        reading_mut(kind, "number")
    }
    fn line(kind: &mut DeviceType) -> &mut hbs_catalog::Reading {
        reading_mut(kind, "line")
    }
    assert!(changed(&|_| {}));
    assert!(!changed(&|kind| {
        number(kind).derived.as_mut().unwrap().extract = name("count")
    }));
    assert!(!changed(&|kind| {
        number(kind).fields.push(ReadingField {
            name: name("number"),
            value_type: ValueType::Text,
            unit: None,
            limit: None,
            not_known: Vec::new(),
        })
    }));
    assert!(!changed(&|kind| {
        number(kind).params.pop();
    }));
    assert!(!changed(&|kind| number(kind).params[0].name = name("form")));
    assert!(!changed(
        &|kind| number(kind).params[1].value_type = ValueType::Text
    ));
    assert!(!changed(&|kind| {
        let mut extra = number(kind).params[0].clone();
        extra.name = name("base");
        number(kind).params.push(extra)
    }));
    assert!(!changed(&|kind| {
        number(kind).derived.as_mut().unwrap().from = name("state")
    }));
    assert!(!changed(
        &|kind| line(kind).fields[0].value_type = ValueType::Int
    ));
    assert!(!changed(&|kind| {
        let derived = number(kind).derived.clone();
        line(kind).derived = derived
    }));
    assert!(!changed(&|kind| number(kind).derived = None));
}

fn reading_mut<'k>(kind: &'k mut DeviceType, wanted: &str) -> &'k mut hbs_catalog::Reading {
    match kind
        .readings
        .iter_mut()
        .find(|reading| reading.name.as_str() == wanted)
    {
        Some(reading) => reading,
        None => panic!("std's console has {wanted}"),
    }
}

/// The digits of a number as a pattern meets them: a whole part without leading zeros and up to
/// six digits after the point.
fn written_number() -> impl Strategy<Value = String> {
    (
        proptest::bool::ANY,
        0u64..10_000_000,
        proptest::option::of("[0-9]{1,6}"),
    )
        .prop_map(|(negative, whole, fraction)| {
            let sign = if negative { "-" } else { "" };
            match fraction {
                Some(fraction) => format!("{sign}{whole}.{fraction}"),
                None => format!("{sign}{whole}"),
            }
        })
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    /// Around any number, texts that end and start with a letter give that number back, as
    /// written (`Decimal::parse` of the same digits), whatever comes before the pattern's place
    /// on the line. Catches: a number cut short or taken too long, a scale lost.
    #[test]
    fn a_written_number_is_read_back(
        before in "[a-z =:]{0,6}[a-z=:]",
        after in "[a-z][a-z ]{0,6}",
        noise in "[a-z ]{0,8}",
        written in written_number(),
    ) {
        let pattern = pattern(&format!("{before}{{}}{after}"));
        let line = format!("{noise}{before}{written}{after}");
        let expected = Decimal::parse(&written).unwrap();
        prop_assert_eq!(pattern.extract(&line), Extracted::Number(expected));
    }
}
