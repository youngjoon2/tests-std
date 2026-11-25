//! The texts of the model read by the types of their places (`docs/interfaces/hbs_sim.md` 4.6,
//! "모델의 글을 타입으로 읽기"): a twin with one table per value type, keyed by a text, and one
//! reading per table; a model rule at the start writes each table from a text, and the readings
//! answer the values those texts are. A text a type does not read is refused when the world is
//! built. Nothing is read from a name or a spelling beyond the table of that section.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::fixtures::{param, reading as declared_reading, reading_field, std_debugger_v1};
use hbs_catalog::{DeviceType, ReadingClass, ReadingField, TwinExpr, TwinReading, TwinTable};
use hbs_schema::fixtures::{name, unit};
use hbs_schema::{Dimension, Nanos, Origin, Spanned, UnitTable, Value, ValueType};
use hbs_sim::{SimError, World};

use crate::support::twin_mut;
use crate::support_s2::{addr, amount, build, built, bytes, int, path, read_one, text, word};

/// The tables of the store: name, value type, and the unit of the reading's field.
fn tables() -> Vec<(&'static str, ValueType, Option<&'static str>)> {
    vec![
        ("q", ValueType::Quantity(Dimension::Voltage), Some("V")),
        ("e", ValueType::Enum(vec![name("a"), name("b")]), None),
        ("i", ValueType::Int, None),
        ("a", ValueType::Address, None),
        ("b", ValueType::Bool, None),
        ("t", ValueType::Text, None),
        ("y", ValueType::Bytes, None),
        ("p", ValueType::Path, None),
    ]
}

/// The debugger type with, per table, a table keyed by a text and a level `get_<table>(key)`
/// that answers its entry.
fn store() -> DeviceType {
    let mut store = std_debugger_v1();
    for (table, value_type, symbol) in tables() {
        let reading = format!("get_{table}");
        let field = ReadingField {
            unit: symbol.map(unit),
            ..reading_field(name(&reading), value_type.clone())
        };
        let mut declared = declared_reading(
            name(&reading),
            ReadingClass::Level,
            Origin::Measured,
            vec![field],
        );
        declared.params = vec![param(name("key"), ValueType::Text, true)];
        store.readings.push(declared);
        let twin = twin_mut(&mut store);
        twin.tables.push(TwinTable {
            name: name(table),
            key: ValueType::Text,
            value: value_type,
        });
        twin.readings.push(TwinReading {
            reading: name(&reading),
            when: Vec::new(),
            values: vec![(
                name(&reading),
                TwinExpr::Lookup {
                    table: name(table),
                    key: Box::new(TwinExpr::Param(name("key"))),
                },
            )],
            cases: Vec::new(),
            otherwise: None,
        });
    }
    store
}

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// The world of the store whose model writes `value` at `key` of `table` at the start.
fn written_world(puts: &[(&str, &str, &str)]) -> Result<World, SimError> {
    let effects = puts
        .iter()
        .map(|(table, key, value)| RuleEffect::Put {
            role: name("probe"),
            table: name(table),
            key: written(key),
            value: written(value),
        })
        .collect();
    let model = sim_model(Vec::new(), vec![rule(Vec::new(), Nanos(0), effects)]);
    build(
        &[(name("probe"), store())],
        Some(&model),
        &UnitTable::product(),
    )
}

fn get(world: &mut World, table: &str, key: &str) -> Value {
    read_one(
        world,
        "probe",
        &format!("get_{table}"),
        &[("key", text(key))],
    )
}

/// Each type reads its texts: a quantity with its unit (answered in the field's unit), a word of
/// the enumeration, a decimal integer with or without a sign and one prefixed with `0x` or
/// `0b`, an address, `true` and `false`, a text as it is (no quote added or taken), bytes
/// written `hex"…"`, and a path as it is.
#[test]
fn each_type_reads_the_texts_of_its_values() {
    let mut world = built(written_world(&[
        ("q", "k", "12000 mV"),
        ("e", "k", "b"),
        ("i", "k", "-5"),
        ("i", "hex", "0x1F"),
        ("i", "bin", "0b101"),
        ("i", "plus", "+7"),
        ("a", "k", "0xFF"),
        ("a", "decimal", "4096"),
        ("b", "k", "true"),
        ("b", "no", "false"),
        ("t", "k", "BOOT OK"),
        ("t", "quoted", "\"x\""),
        ("y", "k", "hex\"DE AD\""),
        ("p", "k", "../build/app.elf"),
    ]));
    assert_eq!(get(&mut world, "q", "k"), amount(12, 0, "V"));
    assert_eq!(get(&mut world, "e", "k"), word("b"));
    assert_eq!(get(&mut world, "i", "k"), int(-5));
    assert_eq!(get(&mut world, "i", "hex"), int(0x1F));
    assert_eq!(get(&mut world, "i", "bin"), int(5));
    assert_eq!(get(&mut world, "i", "plus"), int(7));
    assert_eq!(get(&mut world, "a", "k"), addr(0xFF));
    assert_eq!(get(&mut world, "a", "decimal"), addr(4096));
    assert_eq!(get(&mut world, "b", "k"), Value::Bool(true));
    assert_eq!(get(&mut world, "b", "no"), Value::Bool(false));
    assert_eq!(get(&mut world, "t", "k"), text("BOOT OK"));
    assert_eq!(get(&mut world, "t", "quoted"), text("\"x\""));
    assert_eq!(get(&mut world, "y", "k"), bytes(&[0xDE, 0xAD]));
    assert_eq!(get(&mut world, "p", "k"), path("../build/app.elf"));
}

/// A text a type does not read is a mismatch at its table, refused when the world is built.
#[test]
fn a_text_the_type_does_not_read_is_refused() {
    for (table, value) in [
        ("q", "12 A"),
        ("q", "12"),
        ("q", "12 Ms"),
        ("e", "c"),
        ("e", "1"),
        ("i", "1.5"),
        ("i", "x"),
        ("i", "-0x1"),
        ("i", "1 V"),
        ("a", "-1"),
        ("a", "0x10000000000000000"),
        ("b", "yes"),
        ("b", "1"),
        ("y", "DEAD"),
        ("y", "hex\"D\""),
    ] {
        assert_eq!(
            written_world(&[(table, "k", value)]).err(),
            Some(SimError::Mismatch {
                role: name("probe"),
                name: name(table),
            }),
            "{table} = {value}"
        );
    }
}
