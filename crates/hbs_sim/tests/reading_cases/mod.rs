//! The further cases of a twin reading (`docs/interfaces/hbs_sim.md` 5.6, package FX-TWIN,
//! GEN-V-12): while a reading entry's `when` does not hold, the first case whose conditions hold
//! gives the reading's value, or none, and `otherwise` only when none holds. The type is the
//! std supply with a current limit written by hand (as the supply of `fixtures/s9/twin` writes
//! it): while its output is on and the drawn current is above its limit, the current reads the
//! limit and the voltage has no value. The clock is the world's virtual one.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::fixtures::std_supply_v1;
use hbs_catalog::{DeviceType, TwinCase, TwinExpr, TwinReading};
use hbs_schema::fixtures::{amps, name};
use hbs_schema::{Nanos, Origin, Spanned, UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, reference, word as written_word};
use hbs_sim::{SimError, TwinReply, World};

use crate::support::twin_mut;
use crate::support_s2::{MS, advance, amount, build, built, call, done, event, pending, value};

/// `output == on`.
fn on() -> hbs_script::Condition {
    condition(
        "output == on",
        &["output"],
        compare(CompareOp::Eq, written_word("on")),
    )
}

/// `current <= $limit`.
fn within() -> hbs_script::Condition {
    condition(
        "current <= $limit",
        &["current"],
        compare(CompareOp::Le, reference("$limit", "limit", None)),
    )
}

fn entry_mut<'t>(kind: &'t mut DeviceType, reading: &str) -> &'t mut TwinReading {
    twin_mut(kind)
        .readings
        .iter_mut()
        .find(|entry| entry.reading.as_str() == reading)
        .unwrap_or_else(|| panic!("no twin entry {reading}"))
}

/// The std supply whose `voltage` and `current` hold while the drawn current is within the
/// limit, and in one more case while the output is on: the voltage without a value, the current
/// at the limit.
fn limited_supply() -> DeviceType {
    let mut supply = std_supply_v1();
    for reading in ["voltage", "current"] {
        entry_mut(&mut supply, reading).when = vec![on(), within()];
    }
    entry_mut(&mut supply, "voltage").cases = vec![TwinCase {
        when: vec![on()],
        value: None,
    }];
    entry_mut(&mut supply, "current").cases = vec![TwinCase {
        when: vec![on()],
        value: Some(TwinExpr::Var(name("limit"))),
    }];
    supply
}

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// `main.output == on` of a model.
fn powered() -> hbs_script::Condition {
    condition(
        "main.output == on",
        &["main", "output"],
        compare(CompareOp::Eq, written_word("on")),
    )
}

/// A board that draws 150 mA once powered, and gives a sign 50 ms after its supply reads at
/// least 9 V: an event of the supply's own (`trip{cause = unknown}`, the one event reading the
/// std supply has), which stands for any effect of such a rule.
fn board(supply: DeviceType) -> World {
    let model = sim_model(
        Vec::new(),
        vec![
            rule(
                vec![powered()],
                Nanos(0),
                vec![RuleEffect::Draw {
                    role: name("main"),
                    input: name("current"),
                    value: amps(15, 2),
                }],
            ),
            rule(
                vec![condition(
                    "main.voltage >= 9 V",
                    &["main", "voltage"],
                    compare(
                        CompareOp::Ge,
                        hbs_script::fixtures::quantity("9 V", 9, 0, "V"),
                    ),
                )],
                Nanos(50 * MS),
                vec![RuleEffect::Emit {
                    role: name("main"),
                    reading: name("trip"),
                    fields: vec![(None, written("unknown"))],
                }],
            ),
        ],
    );
    built(build(
        &[(name("main"), supply)],
        Some(&model),
        &UnitTable::product(),
    ))
}

fn power(world: &mut World, limit: Value) {
    done(
        world,
        "main",
        "set",
        &[("voltage", amount(12, 0, "V")), ("limit", limit)],
    );
    done(world, "main", "on", &[]);
}

/// The answer of a reading of `main`.
fn read(world: &mut World, reading: &str) -> Vec<hbs_sim::TwinValue> {
    match call(world, "main", reading, &[]) {
        Ok(TwinReply::Done { values }) => values,
        other => panic!("main.{reading} answered {other:?}"),
    }
}

fn measured(field: &str, given: Value) -> hbs_sim::TwinValue {
    value(field, given, Origin::Measured)
}

/// Under a limit of 1 A the board's 150 mA is within it: the readings are the entry's own
/// (`0.15 A`, `12 V`). Under a limit of 100 mA the case holds: the current reads the limit in the
/// field's unit (`0.1 A`) and the voltage answers no field. With the output off neither the entry
/// nor the case holds: `otherwise`. Catches: the case left out (150 mA read above the limit), a
/// voltage made up while the current is limited (`otherwise`'s 0 V or the setting's 12 V), the
/// case applied while the output is off.
#[test]
fn above_its_limit_the_supply_reads_the_limit_and_no_voltage() {
    let mut world = board(limited_supply());
    power(&mut world, amount(1, 0, "A"));
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amount(15, 2, "A"))]
    );
    assert_eq!(
        read(&mut world, "voltage"),
        [measured("voltage", amount(12, 0, "V"))]
    );

    let mut world = board(limited_supply());
    power(&mut world, amount(100, 0, "mA"));
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amount(1, 1, "A"))]
    );
    assert_eq!(read(&mut world, "voltage"), []);

    done(&mut world, "main", "off", &[]);
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amount(0, 0, "A"))]
    );
    assert_eq!(
        read(&mut world, "voltage"),
        [measured("voltage", amount(0, 0, "V"))]
    );
}

/// A model condition over a reading without a value does not hold (section 7.3): the board's
/// `READY` (here the event `trip`) needs at least 9 V, which a limited supply does not read, so
/// it comes 50 ms after a power-up within the limit and never above it. Catches a world that
/// reads the setting or `otherwise` for the unknown voltage.
#[test]
fn a_model_condition_over_the_unknown_voltage_does_not_hold() {
    let mut world = board(limited_supply());
    power(&mut world, amount(1, 0, "A"));
    advance(&mut world, 100 * MS);
    let trip = |at: u64| {
        event(
            "main",
            "trip",
            vec![("cause", Value::Word(name("unknown")))],
            at,
        )
    };
    assert_eq!(pending(&world), [trip(50 * MS)]);

    let mut world = board(limited_supply());
    power(&mut world, amount(100, 0, "mA"));
    advance(&mut world, 1000 * MS);
    assert_eq!(pending(&world), []);
}

/// Of two cases that hold, the first written gives the value. Catches the last case taken, or
/// the cases' order changed.
#[test]
fn of_two_cases_that_hold_the_first_written_gives_the_value() {
    let mut supply = limited_supply();
    entry_mut(&mut supply, "current").cases.push(TwinCase {
        when: vec![on()],
        value: Some(TwinExpr::Literal(Value::Quantity(amps(0, 0)))),
    });
    let mut world = board(supply.clone());
    power(&mut world, amount(100, 0, "mA"));
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amount(1, 1, "A"))]
    );

    entry_mut(&mut supply, "current").cases.reverse();
    let mut world = board(supply);
    power(&mut world, amount(100, 0, "mA"));
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amount(0, 0, "A"))]
    );
}

/// `World::new` checks a case as it checks the entry: its conditions read variables of the twin
/// (`UnknownName`), its value fits the field (`Mismatch` at the field), and cases stand only
/// beside a `when` (`Mismatch` at the reading). Catches a case that could never be evaluated
/// or would answer outside its field's type.
#[test]
fn the_world_refuses_a_case_that_does_not_fit() {
    let world_of =
        |supply: DeviceType| build(&[(name("main"), supply)], None, &UnitTable::product()).err();
    let mut wrong_kind = limited_supply();
    entry_mut(&mut wrong_kind, "current").cases[0].value =
        Some(TwinExpr::Literal(Value::Word(name("high"))));
    assert_eq!(
        world_of(wrong_kind),
        Some(SimError::Mismatch {
            role: name("main"),
            name: name("current"),
        })
    );
    let mut unknown_var = limited_supply();
    entry_mut(&mut unknown_var, "current").cases[0].when = vec![condition(
        "mode == on",
        &["mode"],
        compare(CompareOp::Eq, written_word("on")),
    )];
    assert_eq!(
        world_of(unknown_var),
        Some(SimError::UnknownName {
            role: name("main"),
            name: name("mode"),
        })
    );
    let mut no_when = std_supply_v1();
    entry_mut(&mut no_when, "output").cases = vec![TwinCase {
        when: vec![on()],
        value: None,
    }];
    assert_eq!(
        world_of(no_when),
        Some(SimError::Mismatch {
            role: name("main"),
            name: name("output"),
        })
    );
    assert!(world_of(limited_supply()).is_none());
}
