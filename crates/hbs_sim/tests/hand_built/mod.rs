//! Behaviours of `docs/interfaces/hbs_sim.md` that the reference tables do not show, on types
//! and models built by hand from the fixtures: the members a call answers `Unsupported` for
//! (section 5.1), the fields and their order in a reading's answer (section 5.4), the
//! parameters a verb needs (section 5.2), the first of two entries with one name and the
//! refusal of values that break the shapes the decoders guarantee (section 4.4), rounds that
//! do not see each other (section 6.2) and the activation time beyond `u64` (section 6.1).

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{initial_state, sim_board_a, sim_model};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, ReadingClass, TwinExpr};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Name, Nanos, UnitTable, Value};
use hbs_script::fixtures::{
    compare, condition, quantity as written_quantity, word as written_word,
};
use hbs_script::{CompareOp, ConditionTest, ValueExpr};
use hbs_sim::{SimError, SimRole, TwinReply, World};

use crate::support::{
    P, advance, assert_current, build_with, call, done, invoke, measured, output, quantity, read,
    readback, set, set_12_volts, setpoint, twin_mut, verb, word,
};

fn supply_with(change: impl FnOnce(&mut DeviceType)) -> DeviceType {
    let mut supply = supply_v1();
    change(&mut supply);
    supply
}

fn built(result: Result<World, SimError>) -> World {
    match result {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    }
}

/// Section 5.1, item 3: a reading the type declares as an event is not answered.
#[test]
fn an_event_reading_is_unsupported() {
    let supply = supply_with(|supply| supply.readings[3].class = ReadingClass::Event);
    let mut world = built(build_with(&supply, None));
    let before = world.clone();
    assert_eq!(call(&mut world, "output"), Ok(TwinReply::Unsupported));
    assert_eq!(world, before);
}

/// Section 5.1, item 3: a reading of the type without a twin entry is not answered, and the
/// other readings still are.
#[test]
fn a_reading_without_a_twin_entry_is_unsupported() {
    let supply = supply_with(|supply| {
        twin_mut(supply).readings.remove(2);
    });
    let mut world = built(build_with(&supply, Some(&sim_board_a())));
    assert_eq!(call(&mut world, "setpoint"), Ok(TwinReply::Unsupported));
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// Section 5.4, item 4: the answer holds the fields the twin entry gives, in the order the type
/// declares them. A field the entry does not give is not in the answer, not filled with 0.
#[test]
fn a_reading_answers_the_fields_its_entry_gives_in_type_order() {
    let reversed = supply_with(|supply| {
        twin_mut(supply).readings[2].values = vec![
            (name("limit"), TwinExpr::Var(name("limit"))),
            (name("voltage"), TwinExpr::Var(name("voltage"))),
        ];
    });
    let mut world = built(build_with(&reversed, None));
    set_12_volts(&mut world);
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(12, 0), amps(2, 0))
    );

    let voltage_only = supply_with(|supply| {
        twin_mut(supply).readings[2].values =
            vec![(name("voltage"), TwinExpr::Var(name("voltage")))];
    });
    let mut world = built(build_with(&voltage_only, None));
    set_12_volts(&mut world);
    assert_eq!(
        read(&mut world, "setpoint"),
        [readback("voltage", Value::Quantity(volts(12, 0)))]
    );
}

/// Section 5.2: a parameter the twin's `set` uses must be given even when the type does not
/// require it; one it does not use and the type does not require may be left out.
#[test]
fn a_parameter_the_twin_uses_must_be_given() {
    let optional_limit = supply_with(|supply| supply.verbs[0].params[1].required = false);
    let mut world = built(build_with(&optional_limit, None));
    let before = world.clone();
    let answer = invoke(
        &mut world,
        "set",
        &[("voltage", Value::Quantity(volts(12, 0)))],
    );
    assert!(
        matches!(answer, Ok(TwinReply::Rejected { .. })),
        "{answer:?}"
    );
    assert_eq!(world, before);

    let unused_limit = supply_with(|supply| {
        supply.verbs[0].params[1].required = false;
        twin_mut(supply).verbs[0].set = vec![(name("voltage"), TwinExpr::Param(name("voltage")))];
    });
    let mut world = built(build_with(&unused_limit, None));
    assert_eq!(
        invoke(
            &mut world,
            "set",
            &[("voltage", Value::Quantity(volts(12, 0)))]
        ),
        done()
    );
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(12, 0), amps(0, 0))
    );
}

/// Section 5.3: the expressions of a verb see the state before the verb. With a second word
/// variable `mode` (start `on`), an `on` that swaps `output` and `mode` swaps them: after two
/// calls the output is `off` again. Entries that saw each other's new values would leave it
/// `on`.
#[test]
fn the_expressions_of_a_verb_see_the_state_before_it() {
    let swapping = supply_with(|supply| {
        twin_mut(supply)
            .state
            .push(hbs_catalog::fixtures::twin_var(name("mode"), word("on")));
        twin_mut(supply).verbs[1].set = vec![
            (name("output"), TwinExpr::Var(name("mode"))),
            (name("mode"), TwinExpr::Var(name("output"))),
        ];
    });
    let mut world = built(build_with(&swapping, None));
    verb(&mut world, "on");
    assert_eq!(read(&mut world, "output"), output("on"));
    verb(&mut world, "on");
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// Section 4.4: of two twin entries for one reading, the first is used.
#[test]
fn of_two_entries_for_one_reading_the_first_is_used() {
    let twice = supply_with(|supply| {
        let mut second = twin_mut(supply).readings[3].clone();
        second.values = vec![(name("output"), TwinExpr::Literal(word("on")))];
        twin_mut(supply).readings.push(second);
    });
    let mut world = built(build_with(&twice, None));
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// Section 4.4: of two `set` entries for one variable, the first is used.
#[test]
fn of_two_set_entries_for_one_variable_the_first_is_used() {
    let twice = supply_with(|supply| {
        twin_mut(supply).verbs[1]
            .set
            .push((name("output"), TwinExpr::Literal(word("off"))));
    });
    let mut world = built(build_with(&twice, None));
    verb(&mut world, "on");
    assert_eq!(read(&mut world, "output"), output("on"));
}

/// Section 4.4: values that break the shapes the decoders guarantee are refused. Which error
/// refuses them is not part of the contract.
#[test]
fn values_that_break_the_decoded_shapes_are_refused() {
    let without_otherwise = supply_with(|supply| twin_mut(supply).readings[0].otherwise = None);
    assert!(build_with(&without_otherwise, None).is_err());

    let otherwise_without_when = supply_with(|supply| {
        twin_mut(supply).readings[3].otherwise = Some(word("off"));
    });
    assert!(build_with(&otherwise_without_when, None).is_err());

    let reading_operand_in_the_twin = supply_with(|supply| {
        twin_mut(supply).readings[0].when = vec![condition(
            "main.output == on",
            &["main", "output"],
            compare(CompareOp::Eq, written_word("on")),
        )];
    });
    assert!(build_with(&reading_operand_in_the_twin, None).is_err());

    let mut bare_in_the_model = sim_board_a();
    bare_in_the_model.rules[0].when[0] = condition(
        "output == on",
        &["output"],
        compare(CompareOp::Eq, written_word("on")),
    );
    assert!(build_with(&supply_v1(), Some(&bare_in_the_model)).is_err());

    // A value form this crate does not take: a string of contract 22 (plan W-4 (3)).
    let mut later_value = sim_board_a();
    let ConditionTest::Compare { value, .. } = &mut later_value.rules[0].when[1].test else {
        panic!("the second condition of the board rule is a comparison");
    };
    value.value = ValueExpr::Text("on".to_owned());
    assert!(build_with(&supply_v1(), Some(&later_value)).is_err());

    let event = supply_with(|supply| supply.readings[3].class = ReadingClass::Event);
    assert!(build_with(&event, Some(&sim_board_a())).is_err());
}

/// Section 6.2, item 1: a round evaluates every rule on the values before it. Two rules that
/// each draw on the other's input while their own input is low both become active in the first
/// round, both rest in the second, and the time cannot be settled, whatever their order. Rules
/// that saw each other's change in the same round would settle with one of them active.
#[test]
fn the_rules_of_one_round_do_not_see_each_other() {
    let low = |role: &str| {
        condition(
            &format!("{role}.current < 0.1 A"),
            &[role, "current"],
            compare(CompareOp::Lt, written_quantity("0.1 A", 1, 1, "A")),
        )
    };
    let rule = |reads: &str, draws: &str| {
        hbs_bench::fixtures::rule(
            vec![low(reads)],
            Nanos(0),
            vec![RuleEffect::Draw {
                role: name(draws),
                input: name("current"),
                value: quantity(250, 0, "mA"),
            }],
        )
    };
    let on = |role: &str| initial_state(name(role), vec![(name("output"), word("on"))]);
    let names: [Name; 2] = [name("main"), name("aux")];
    let supply = supply_v1();
    let roles: Vec<SimRole<'_>> = names
        .iter()
        .map(|role| SimRole {
            role,
            device_type: &supply,
        })
        .collect();
    for rules in [
        vec![rule("main", "aux"), rule("aux", "main")],
        vec![rule("aux", "main"), rule("main", "aux")],
    ] {
        let model = sim_model(vec![on("main"), on("aux")], rules);
        assert_eq!(
            World::new(&roles, Some(&model), &UnitTable::product()),
            Err(SimError::Unsettled { at: Nanos(0) })
        );
    }
}

/// Section 6.1: an activation time beyond `u64` is never reached. The board rule with the
/// largest delay, true from 1 ns, never draws; true from 0 it draws at the last nanosecond.
#[test]
fn an_activation_time_beyond_the_clock_is_never_reached() {
    let mut model = sim_board_a();
    model.rules[0].after = Nanos(u64::MAX);
    let mut late = built(build_with(&supply_v1(), Some(&model)));
    set_12_volts(&mut late);
    advance(&mut late, 1);
    verb(&mut late, "on");
    advance(&mut late, u64::MAX);
    assert_current(
        &mut late,
        amps(0, 0),
        "at the end of the clock, true from 1 ns",
    );

    let mut early = built(build_with(&supply_v1(), Some(&model)));
    set_12_volts(&mut early);
    verb(&mut early, "on");
    advance(&mut early, u64::MAX - 1);
    assert_current(&mut early, amps(0, 0), "one nanosecond before, true from 0");
    advance(&mut early, u64::MAX);
    assert_current(
        &mut early,
        amps(25, 2),
        "at the end of the clock, true from 0",
    );
}

/// Section 3: the value of an input is its base value plus the draws of the active rules, in
/// the unit of the base value; two active draws add up.
#[test]
fn the_draws_of_active_rules_add_up_in_the_unit_of_the_base_value() {
    let mut model = sim_board_a();
    let second = model.rules[0].clone();
    model.rules.push(second);
    let mut world = built(build_with(&supply_v1(), Some(&model)));
    assert_eq!(set(&mut world, volts(12, 0), amps(2, 0)), done());
    verb(&mut world, "on");
    advance(&mut world, 3 * P);
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amps(50, 2))]
    );
}
