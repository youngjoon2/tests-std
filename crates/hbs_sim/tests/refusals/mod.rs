//! Worlds that cannot be built and times that cannot be settled
//! (`docs/interfaces/hbs_sim.md` table 13.5), and the error variants of section 8 that the
//! table does not show (`Value`). The roles are `[main: S]` unless a row says otherwise; the
//! models are `A` or `F` with one change. Conditions are built with
//! `hbs_script::fixtures::condition`; "the first" and "the second" are the two conditions of
//! the board rule, `main.output == on` and `main.voltage >= 9 V`.

use hbs_bench::fixtures::{sim_board_a, sim_board_a_foreign};
use hbs_bench::{InitialState, Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, TwinExpr};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{DecimalError, Name, Nanos, Quantity, QuantityError, UnitTable, Value};
use hbs_script::fixtures::{
    compare, condition, number, quantity as written_quantity, word as written_word,
};
use hbs_script::{CompareOp, Condition};
use hbs_sim::{SimError, SimRole, World};

use crate::support::{
    P, advance, assert_current, build_with, call, output, quantity, read, verb, word,
};

fn unknown_name(role: &str, name_text: &str) -> SimError {
    SimError::UnknownName {
        role: name(role),
        name: name(name_text),
    }
}

fn mismatch(role: &str, name_text: &str) -> SimError {
    SimError::Mismatch {
        role: name(role),
        name: name(name_text),
    }
}

/// `World::new` with one role `main` of type `supply_v1()` and this model.
fn build(model: &SimModel) -> Result<World, SimError> {
    build_with(&supply_v1(), Some(model))
}

/// `World::new` with these roles, each of type `supply_v1()`.
fn build_roles(roles: &[&str], model: Option<&SimModel>) -> Result<World, SimError> {
    let names: Vec<Name> = roles.iter().map(|role| name(role)).collect();
    let supply = supply_v1();
    let roles: Vec<SimRole<'_>> = names
        .iter()
        .map(|role| SimRole {
            role,
            device_type: &supply,
        })
        .collect();
    World::new(&roles, model, &UnitTable::product())
}

/// A world that must be built.
fn built(result: Result<World, SimError>) -> World {
    match result {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    }
}

/// `A` with its first condition replaced.
fn board_with_first(condition: Condition) -> SimModel {
    let mut model = sim_board_a();
    model.rules[0].when[0] = condition;
    model
}

/// `A` with its second condition replaced.
fn board_with_second(condition: Condition) -> SimModel {
    let mut model = sim_board_a();
    model.rules[0].when[1] = condition;
    model
}

/// `A` with its effect replaced by `Draw { role, input, value }`.
fn board_with_draw(role: &str, input: &str, value: Quantity) -> SimModel {
    let mut model = sim_board_a();
    model.rules[0].effects = vec![RuleEffect::Draw {
        role: name(role),
        input: name(input),
        value,
    }];
    model
}

/// `F` with its start values replaced.
fn foreign_starting(values: Vec<(&str, Value)>) -> SimModel {
    let mut model = sim_board_a_foreign();
    model.initial[0].values = values
        .into_iter()
        .map(|(var, value)| (name(var), value))
        .collect();
    model
}

/// `main.current < 0.1 A`.
fn current_below_a_tenth() -> Condition {
    condition(
        "main.current < 0.1 A",
        &["main", "current"],
        compare(CompareOp::Lt, written_quantity("0.1 A", 1, 1, "A")),
    )
}

fn draw_on_current(value: Quantity) -> RuleEffect {
    RuleEffect::Draw {
        role: name("main"),
        input: name("current"),
        value,
    }
}

fn starts_with_output(state: &str) -> Vec<InitialState> {
    vec![InitialState {
        role: name("main"),
        values: vec![(name("output"), word(state))],
    }]
}

/// The type `S` with one change.
fn supply_with(change: impl FnOnce(&mut DeviceType)) -> DeviceType {
    let mut supply = supply_v1();
    change(&mut supply);
    supply
}

/// Row 1.
#[test]
fn row_1_two_roles_with_one_name_are_refused() {
    assert_eq!(
        build_roles(&["main", "main"], None),
        Err(SimError::DuplicateRole(name("main")))
    );
}

/// Row 2: the first condition names a role the world does not have.
#[test]
fn row_2_a_condition_on_a_missing_role_is_refused() {
    assert_eq!(
        build_roles(&[], Some(&sim_board_a())),
        Err(SimError::UnknownRole(name("main")))
    );
}

/// Row 3: the start state is looked at before the rules.
#[test]
fn row_3_a_start_state_for_a_missing_role_is_refused_first() {
    assert_eq!(
        build_roles(&["aux"], Some(&sim_board_a_foreign())),
        Err(SimError::UnknownRole(name("main")))
    );
}

/// Row 4: an input takes no start value.
#[test]
fn row_4_a_start_value_for_an_input_is_refused() {
    let model = foreign_starting(vec![("current", Value::Quantity(amps(1, 0)))]);
    assert_eq!(build(&model), Err(unknown_name("main", "current")));
}

/// Row 5: a voltage for the word variable `output`.
#[test]
fn row_5_a_quantity_for_a_word_variable_is_refused() {
    let model = foreign_starting(vec![("output", Value::Quantity(volts(30, 0)))]);
    assert_eq!(build(&model), Err(mismatch("main", "output")));
}

/// Row 6: a word for the voltage variable `voltage`.
#[test]
fn row_6_a_word_for_a_quantity_variable_is_refused() {
    let model = foreign_starting(vec![("voltage", word("on"))]);
    assert_eq!(build(&model), Err(mismatch("main", "voltage")));
}

/// Row 7: the type has no reading `temperature`.
#[test]
fn row_7_a_condition_on_a_missing_reading_is_refused() {
    let model = board_with_first(condition(
        "main.temperature > 1 V",
        &["main", "temperature"],
        compare(CompareOp::Gt, written_quantity("1 V", 1, 0, "V")),
    ));
    assert_eq!(build(&model), Err(unknown_name("main", "temperature")));
}

/// Row 8: without a field, the condition reads the field named like the reading, which the
/// two-field reading `setpoint` does not have.
#[test]
fn row_8_a_field_less_condition_on_a_two_field_reading_is_refused() {
    let model = board_with_first(condition(
        "main.setpoint >= 9 V",
        &["main", "setpoint"],
        compare(CompareOp::Ge, written_quantity("9 V", 9, 0, "V")),
    ));
    assert_eq!(build(&model), Err(unknown_name("main", "setpoint")));
}

/// Row 9: a condition that names the field is taken. The start setpoint, 0 V, is below 9 V, so
/// the rule rests; once the setpoint and the voltage are 12 V it holds and draws.
#[test]
fn row_9_a_condition_with_a_field_is_taken() {
    let model = board_with_first(condition(
        "main.setpoint.voltage >= 9 V",
        &["main", "setpoint", "voltage"],
        compare(CompareOp::Ge, written_quantity("9 V", 9, 0, "V")),
    ));
    let mut world = built(build(&model));
    verb(&mut world, "on");
    advance(&mut world, 10 * P);
    assert_current(&mut world, amps(0, 0), "on at the start setpoint");
    crate::support::set_12_volts(&mut world);
    advance(&mut world, 13 * P);
    assert_current(&mut world, amps(25, 2), "300 ms after set(12 V, 2 A)");
}

/// Row 10: a current bound for a voltage field.
#[test]
fn row_10_a_bound_of_another_dimension_is_refused() {
    let model = board_with_second(condition(
        "main.voltage >= 9 A",
        &["main", "voltage"],
        compare(CompareOp::Ge, written_quantity("9 A", 9, 0, "A")),
    ));
    assert_eq!(build(&model), Err(mismatch("main", "voltage")));
}

/// Row 11: the unit table has no `Ms`.
#[test]
fn row_11_a_bound_in_a_unit_the_table_does_not_have_is_refused() {
    let model = board_with_second(condition(
        "main.voltage >= 9 Ms",
        &["main", "voltage"],
        compare(CompareOp::Ge, written_quantity("9 Ms", 9, 0, "Ms")),
    ));
    assert_eq!(build(&model), Err(mismatch("main", "voltage")));
}

/// Row 12: a number without a unit.
#[test]
fn row_12_a_bound_without_a_unit_is_refused() {
    let model = board_with_second(condition(
        "main.voltage >= 9",
        &["main", "voltage"],
        compare(CompareOp::Ge, number("9", 9, 0)),
    ));
    assert_eq!(build(&model), Err(mismatch("main", "voltage")));
}

/// Row 13: `running` is not a word of the field `output`.
#[test]
fn row_13_a_word_outside_the_field_list_is_refused() {
    let model = board_with_first(condition(
        "main.output == running",
        &["main", "output"],
        compare(CompareOp::Eq, written_word("running")),
    ));
    assert_eq!(build(&model), Err(mismatch("main", "output")));
}

/// Row 14: words have no order.
#[test]
fn row_14_an_order_comparison_of_words_is_refused() {
    let model = board_with_first(condition(
        "main.output < on",
        &["main", "output"],
        compare(CompareOp::Lt, written_word("on")),
    ));
    assert_eq!(build(&model), Err(mismatch("main", "output")));
}

/// Row 15: a state variable is not an input.
#[test]
fn row_15_a_draw_on_a_state_variable_is_refused() {
    let model = board_with_draw("main", "voltage", quantity(250, 0, "mA"));
    assert_eq!(build(&model), Err(unknown_name("main", "voltage")));
}

/// Row 16: a voltage drawn on the current input.
#[test]
fn row_16_a_draw_of_another_dimension_is_refused() {
    let model = board_with_draw("main", "current", quantity(250, 0, "mV"));
    assert_eq!(build(&model), Err(mismatch("main", "current")));
}

/// Row 17: the world has no role `aux`.
#[test]
fn row_17_a_draw_on_a_missing_role_is_refused() {
    let model = board_with_draw("aux", "current", quantity(250, 0, "mA"));
    assert_eq!(build(&model), Err(SimError::UnknownRole(name("aux"))));
}

/// Row 18: a start value that is neither a quantity nor a word; the twin is looked at before
/// the model.
#[test]
fn row_18_a_twin_variable_that_is_no_quantity_or_word_is_refused_first() {
    let supply = supply_with(|supply| supply.twin.state[2].initial = Value::Int(0));
    assert_eq!(
        build_with(&supply, Some(&sim_board_a())),
        Err(mismatch("main", "output"))
    );
}

/// Row 19: `on` sets the word variable `output` to a voltage.
#[test]
fn row_19_a_verb_that_sets_a_word_variable_to_a_quantity_is_refused() {
    let supply = supply_with(|supply| {
        supply.twin.verbs[1].set = vec![(
            name("output"),
            TwinExpr::Literal(Value::Quantity(volts(12, 0))),
        )];
    });
    assert_eq!(
        build_with(&supply, Some(&sim_board_a())),
        Err(mismatch("main", "output"))
    );
}

/// Row 20: `set` gives the voltage variable the current argument `limit`.
#[test]
fn row_20_a_verb_that_sets_a_variable_from_an_argument_of_another_dimension_is_refused() {
    let supply = supply_with(|supply| {
        supply.twin.verbs[0].set = vec![
            (name("voltage"), TwinExpr::Param(name("limit"))),
            (name("limit"), TwinExpr::Param(name("limit"))),
        ];
    });
    assert_eq!(
        build_with(&supply, Some(&sim_board_a())),
        Err(mismatch("main", "voltage"))
    );
}

/// Row 21: the voltage field gets the word variable `output`.
#[test]
fn row_21_a_reading_whose_field_gets_a_word_variable_is_refused() {
    let supply = supply_with(|supply| {
        supply.twin.readings[0].values = vec![(name("voltage"), TwinExpr::Var(name("output")))];
    });
    assert_eq!(
        build_with(&supply, Some(&sim_board_a())),
        Err(mismatch("main", "voltage"))
    );
}

/// Row 22: with the output on from the start, the rule without delay switches its own
/// condition off and on again at time 0.
#[test]
fn row_22_a_rule_that_switches_itself_at_the_start_cannot_be_settled() {
    let model = SimModel {
        initial: starts_with_output("on"),
        rules: vec![Rule {
            when: vec![current_below_a_tenth()],
            after: Nanos(0),
            effects: vec![draw_on_current(quantity(250, 0, "mA"))],
        }],
    };
    assert_eq!(build(&model), Err(SimError::Unsettled { at: Nanos(0) }));
}

/// The model of rows 22 and 23 without a start state: the rule alone.
fn self_switching_rule() -> SimModel {
    SimModel {
        initial: Vec::new(),
        rules: vec![Rule {
            when: vec![current_below_a_tenth()],
            after: Nanos(0),
            effects: vec![draw_on_current(quantity(250, 0, "mA"))],
        }],
    }
}

/// Row 23: the world is built (with the output off, `current` reads `0 A`, so the active rule
/// stays active); `on` makes the rule switch itself, is an error and leaves the world as it
/// was: the output is still off.
#[test]
fn row_23_a_verb_after_which_the_time_cannot_be_settled_changes_nothing() {
    let mut world = built(build(&self_switching_rule()));
    let before = world.clone();
    assert_eq!(
        call(&mut world, "on"),
        Err(SimError::Unsettled { at: Nanos(0) })
    );
    assert_eq!(world, before);
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// Row 24: two rules that switch each other at the activation time 300 ms. `on` is done;
/// advancing over the activation is an error that leaves the clock at 0; advancing to just
/// before it is taken.
#[test]
fn row_24_an_advance_over_a_time_that_cannot_be_settled_changes_nothing() {
    let model = SimModel {
        initial: Vec::new(),
        rules: vec![
            Rule {
                when: vec![condition(
                    "main.output == on",
                    &["main", "output"],
                    compare(CompareOp::Eq, written_word("on")),
                )],
                after: Nanos(300_000_000),
                effects: vec![draw_on_current(quantity(250, 0, "mA"))],
            },
            Rule {
                when: vec![condition(
                    "main.current >= 0.1 A",
                    &["main", "current"],
                    compare(CompareOp::Ge, written_quantity("0.1 A", 1, 1, "A")),
                )],
                after: Nanos(0),
                effects: vec![draw_on_current(quantity(-250, 0, "mA"))],
            },
        ],
    };
    let mut world = built(build(&model));
    verb(&mut world, "on");
    let before = world.clone();
    assert_eq!(
        world.advance(Nanos(3 * P)),
        Err(SimError::Unsettled {
            at: Nanos(300_000_000)
        })
    );
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(world, before);
    assert_eq!(world.advance(Nanos(299_999_999)), Ok(Nanos(299_999_999)));
}

/// Row 25: a start word outside the list of the field is taken by `new` (a variable declares
/// no list), not answered by the reading: `voltage` reads its `otherwise` because `output ==
/// on` does not hold, and `output` is an error.
#[test]
fn row_25_a_word_outside_the_field_list_is_not_answered() {
    let model = SimModel {
        initial: starts_with_output("running"),
        rules: Vec::new(),
    };
    let mut world = built(build(&model));
    assert_eq!(
        read(&mut world, "voltage"),
        [crate::support::measured("voltage", volts(0, 0))]
    );
    let before = world.clone();
    assert_eq!(call(&mut world, "output"), Err(mismatch("main", "output")));
    assert_eq!(world, before);
}

/// The largest mantissa, in `unit`.
fn largest(symbol: &str) -> Quantity {
    Quantity {
        value: decimal(i128::MAX, 0),
        unit: unit(symbol),
    }
}

/// Section 8, `Value`: the voltage reading converts the largest number of `kV` to `V`, which
/// has no result; the condition `main.voltage >= 9 V` reads it when `on` makes the output
/// readable, so `on` is that error and changes nothing. The verb `set` before it is done: while
/// the output is off the reading is its `otherwise` value.
#[test]
fn a_conversion_without_a_result_is_a_value_error_of_the_verb() {
    let mut world = built(build(&sim_board_a()));
    assert_eq!(
        crate::support::set(&mut world, largest("kV"), amps(2, 0)),
        crate::support::done()
    );
    let before = world.clone();
    assert_eq!(
        call(&mut world, "on"),
        Err(SimError::Value(QuantityError::Number(
            DecimalError::Overflow
        )))
    );
    assert_eq!(world, before);
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// Section 8, `Value`, in `new` and in a reading: two active draws of the largest number of
/// amperes do not add up. A rule whose condition reads `current` meets the sum while the time
/// 0 is settled; without that rule the world is built and the reading of `current` meets it.
#[test]
fn a_sum_without_a_result_is_a_value_error_of_new_and_of_the_reading() {
    let overflow = Err(SimError::Value(QuantityError::Number(
        DecimalError::Overflow,
    )));
    let drawing = Rule {
        when: Vec::new(),
        after: Nanos(0),
        effects: vec![draw_on_current(largest("A")), draw_on_current(largest("A"))],
    };
    let reading_current = Rule {
        when: vec![current_below_a_tenth()],
        after: Nanos(0),
        effects: vec![draw_on_current(quantity(1, 0, "mA"))],
    };
    let model = SimModel {
        initial: starts_with_output("on"),
        rules: vec![drawing.clone(), reading_current],
    };
    assert_eq!(build(&model).map(|world| world.now()), overflow);

    let model = SimModel {
        initial: starts_with_output("on"),
        rules: vec![drawing],
    };
    let mut world = built(build(&model));
    let before = world.clone();
    assert_eq!(call(&mut world, "current").map(|_| Nanos(0)), overflow);
    assert_eq!(world, before);
}
