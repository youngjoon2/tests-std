//! The facts of the type and model fixtures that the reference tables of
//! `docs/interfaces/hbs_sim.md` (section 13) are written from. The tables are the expected
//! answers of the world for S1-10; they hold only while these facts hold. A fixture that changes
//! one of them fails here, and the tables are written again in the same contract change.

use hbs_bench::fixtures::{sim_board_a, sim_board_a_foreign};
use hbs_bench::{Rule, RuleEffect};
use hbs_catalog::fixtures::{registry_with_destructive, supply_v1};
use hbs_catalog::{DeviceType, ReadingClass, TwinExpr, TwinReading};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Dimension, Name, Nanos, Origin, Quantity, UnitTable, Value, ValueType};
use hbs_script::{CompareOp, Condition, ConditionTest, Operand, ValueExpr};

use crate::support::twin_of;

/// A field of a reading and the symbol of the unit it reports in.
type FieldUnit<'a> = (&'a str, Option<&'a str>);

fn names(list: &[Name]) -> Vec<&str> {
    list.iter().map(Name::as_str).collect()
}

/// `role.reading[.field]` of a condition of the model.
fn reading_operand(condition: &Condition) -> (&str, &str, Option<&str>) {
    match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            ..
        } => (
            role.value.as_str(),
            reading.value.as_str(),
            field.as_ref().map(|field| field.value.as_str()),
        ),
        other => panic!("expected `role.reading[.field]`, found {other:?}"),
    }
}

/// The bare name of a condition of the type's twin.
fn bare_operand(condition: &Condition) -> &str {
    match &condition.left {
        Operand::Bare(variable) => variable.value.as_str(),
        other => panic!("expected a bare name, found {other:?}"),
    }
}

fn compared(condition: &Condition) -> (CompareOp, &ValueExpr) {
    match &condition.test {
        ConditionTest::Compare { op, value } => (op.value, &value.value),
        other => panic!("expected a comparison, found {other:?}"),
    }
}

fn word(text: &str) -> Value {
    Value::Word(name(text))
}

fn twin_reading<'a>(entries: &'a [TwinReading], reading: &str) -> &'a TwinReading {
    match entries
        .iter()
        .find(|entry| entry.reading.as_str() == reading)
    {
        Some(entry) => entry,
        None => panic!("the twin has no entry for `{reading}`"),
    }
}

/// Table 13 starts every twin at 0 V, 0 A and `off`, with the input `current` at 0 A.
#[test]
fn the_supply_twin_starts_at_zero_volts_zero_amps_and_off() {
    let twin = twin_of(&supply_v1()).clone();
    let state: Vec<(&str, &Value)> = twin
        .state
        .iter()
        .map(|var| (var.name.as_str(), &var.initial))
        .collect();
    assert_eq!(
        state,
        [
            ("voltage", &Value::Quantity(volts(0, 0))),
            ("limit", &Value::Quantity(amps(0, 0))),
            ("output", &word("off")),
        ]
    );
    let inputs: Vec<(&str, &Value)> = twin
        .inputs
        .iter()
        .map(|var| (var.name.as_str(), &var.initial))
        .collect();
    assert_eq!(inputs, [("current", &Value::Quantity(amps(0, 0)))]);
}

/// `set` takes a voltage and a current and stores them as given; `on` and `off` write the words.
#[test]
fn the_supply_verbs_write_the_state_the_tables_read() {
    let supply = supply_v1();
    let Some(set) = supply.verb(&name("set")) else {
        panic!("supply_v1() has no verb `set`");
    };
    let params: Vec<(&str, &ValueType, bool)> = set
        .params
        .iter()
        .map(|param| (param.name.as_str(), &param.value_type, param.required))
        .collect();
    assert_eq!(
        params,
        [
            ("voltage", &ValueType::Quantity(Dimension::Voltage), true),
            ("limit", &ValueType::Quantity(Dimension::Current), true),
        ]
    );
    let sets: Vec<(&str, Vec<(&str, &TwinExpr)>)> = twin_of(&supply)
        .verbs
        .iter()
        .map(|entry| {
            (
                entry.verb.as_str(),
                entry
                    .set
                    .iter()
                    .map(|(var, expr)| (var.as_str(), expr))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        sets,
        [
            (
                "set",
                vec![
                    ("voltage", &TwinExpr::Param(name("voltage"))),
                    ("limit", &TwinExpr::Param(name("limit"))),
                ]
            ),
            ("on", vec![("output", &TwinExpr::Literal(word("on")))]),
            ("off", vec![("output", &TwinExpr::Literal(word("off")))]),
        ]
    );
}

/// The readings in the order and units the tables write, with their declared origins.
#[test]
fn the_supply_readings_have_the_fields_units_and_origins_of_the_tables() {
    let supply = supply_v1();
    let readings: Vec<(&str, Origin, Vec<FieldUnit<'_>>)> = supply
        .readings
        .iter()
        .map(|reading| {
            assert_eq!(reading.class, ReadingClass::Level);
            (
                reading.name.as_str(),
                reading.origin,
                reading
                    .fields
                    .iter()
                    .map(|field| {
                        (
                            field.name.as_str(),
                            field.unit.as_ref().map(|unit| unit.symbol.as_str()),
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        readings,
        [
            ("voltage", Origin::Measured, vec![("voltage", Some("V"))]),
            ("current", Origin::Measured, vec![("current", Some("A"))]),
            (
                "setpoint",
                Origin::SetpointReadback,
                vec![("voltage", Some("V")), ("limit", Some("A"))]
            ),
            ("output", Origin::SetpointReadback, vec![("output", None)]),
        ]
    );
    let output = supply
        .reading(&name("output"))
        .map(|reading| &reading.fields[0].value_type);
    assert_eq!(
        output,
        Some(&ValueType::Enum(vec![
            name("on"),
            name("off"),
            name("tripped"),
            name("unknown"),
        ]))
    );
}

/// `voltage` and `current` follow the state only while the output is on; otherwise they are
/// 0 V and 0 A. `setpoint` and `output` follow the state always.
#[test]
fn the_twin_readings_follow_the_state_while_the_output_is_on() {
    let twin = twin_of(&supply_v1()).clone();
    let entry = |reading: &str| twin_reading(&twin.readings, reading);
    for (reading, otherwise) in [
        ("voltage", Value::Quantity(volts(0, 0))),
        ("current", Value::Quantity(amps(0, 0))),
    ] {
        let entry = entry(reading);
        assert_eq!(entry.when.len(), 1);
        assert_eq!(bare_operand(&entry.when[0]), "output");
        assert_eq!(
            compared(&entry.when[0]),
            (CompareOp::Eq, &ValueExpr::Word(name("on")))
        );
        assert_eq!(
            entry.values,
            [(name(reading), TwinExpr::Var(name(reading)))]
        );
        assert_eq!(entry.otherwise, Some(otherwise));
    }
    let setpoint = entry("setpoint");
    assert!(setpoint.when.is_empty());
    assert_eq!(
        setpoint.values,
        [
            (name("voltage"), TwinExpr::Var(name("voltage"))),
            (name("limit"), TwinExpr::Var(name("limit"))),
        ]
    );
    let output = entry("output");
    assert!(output.when.is_empty());
    assert_eq!(
        output.values,
        [(name("output"), TwinExpr::Var(name("output")))]
    );
}

/// The one rule of both models: while `main` is on at 9 V or more, 300 ms later, `main` draws
/// 250 mA on its input `current`.
fn assert_is_the_board_a_rule(rule: &Rule) {
    assert_eq!(rule.when.len(), 2);
    assert_eq!(reading_operand(&rule.when[0]), ("main", "output", None));
    assert_eq!(
        compared(&rule.when[0]),
        (CompareOp::Eq, &ValueExpr::Word(name("on")))
    );
    assert_eq!(reading_operand(&rule.when[1]), ("main", "voltage", None));
    match compared(&rule.when[1]) {
        (CompareOp::Ge, ValueExpr::Quantity { number, unit }) => {
            assert_eq!(*number, decimal(9, 0));
            assert_eq!(unit.value, "V");
        }
        other => panic!("expected `>= 9 V`, found {other:?}"),
    }
    assert_eq!(rule.after, Nanos(300_000_000));
    assert_eq!(
        rule.effects,
        [RuleEffect::Draw {
            role: name("main"),
            input: name("current"),
            value: Quantity {
                value: decimal(250, 0),
                unit: unit("mA"),
            },
        }]
    );
}

#[test]
fn the_board_a_model_has_one_rule_and_no_start_state() {
    let model = sim_board_a();
    assert!(model.initial.is_empty());
    assert_eq!(model.rules.len(), 1);
    assert_is_the_board_a_rule(&model.rules[0]);
}

/// The foreign model starts the state of `main` at 30 V and 5 A and has the same rule.
#[test]
fn the_foreign_model_starts_main_at_thirty_volts_and_five_amps() {
    let model = sim_board_a_foreign();
    assert_eq!(model.initial.len(), 1);
    assert_eq!(model.initial[0].role, name("main"));
    assert_eq!(
        model.initial[0].values,
        [
            (name("voltage"), Value::Quantity(volts(30, 0))),
            (name("limit"), Value::Quantity(amps(5, 0))),
        ]
    );
    assert_eq!(model.rules.len(), 1);
    assert_is_the_board_a_rule(&model.rules[0]);
}

/// The type of `registry_with_destructive()` has the verb `erase` and no twin entry for it, so
/// table 13.4 calls it to see `Unsupported`.
#[test]
fn the_destructive_verb_has_no_twin_entry() {
    let registry = registry_with_destructive();
    let types: &[DeviceType] = registry.types();
    assert_eq!(types.len(), 1);
    let verbs: Vec<Name> = types[0]
        .verbs
        .iter()
        .map(|verb| verb.name.clone())
        .collect();
    assert_eq!(names(&verbs), ["set", "on", "off", "erase"]);
    let entries: Vec<Name> = twin_of(&types[0])
        .verbs
        .iter()
        .map(|entry| entry.verb.clone())
        .collect();
    assert_eq!(names(&entries), ["set", "on", "off"]);
}

/// `on` and `off` take no argument (table 13.4, row 8). The members the tables call as missing
/// (`trip`, `temperature`) are neither verbs nor readings of the type.
#[test]
fn on_and_off_take_no_argument_and_the_missing_members_are_missing() {
    let supply = supply_v1();
    let verbs: Vec<Name> = supply.verbs.iter().map(|verb| verb.name.clone()).collect();
    assert_eq!(names(&verbs), ["set", "on", "off"]);
    for verb in ["on", "off"] {
        let Some(found) = supply.verb(&name(verb)) else {
            panic!("supply_v1() has no verb `{verb}`");
        };
        assert!(found.params.is_empty(), "`{verb}` takes an argument");
    }
    for missing in ["trip", "temperature"] {
        assert!(supply.verb(&name(missing)).is_none());
        assert!(supply.reading(&name(missing)).is_none());
    }
}

/// The unit spellings the tables convert and refuse (tables 13.3 and 13.5): `mV` is a
/// thousandth of `V`, `mA` a thousandth of `A`, and `Ms` is not a unit.
#[test]
fn the_unit_table_has_the_spellings_the_tables_use() {
    let units = UnitTable::product();
    let factor = |symbol: &str| {
        units
            .lookup(symbol)
            .map(|found| (found.dimension.clone(), found.factor))
    };
    assert_eq!(factor("V"), Some((Dimension::Voltage, decimal(1, 0))));
    assert_eq!(factor("mV"), Some((Dimension::Voltage, decimal(1, 3))));
    assert_eq!(factor("A"), Some((Dimension::Current, decimal(1, 0))));
    assert_eq!(factor("mA"), Some((Dimension::Current, decimal(1, 3))));
    assert_eq!(factor("Ms"), None);
}
