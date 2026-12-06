//! The answers that are not `Done` (`docs/interfaces/hbs_sim.md` table 13.4): members the type
//! or the twin does not have, arguments that do not fit, a role the world does not have, and
//! the clock. The world is that of table 13.1 with `Some(&A)` at time 0, and after each row it
//! is `==` to the world before the call (guarantee 5).

use hbs_catalog::fixtures::registry_with_destructive;
use hbs_schema::fixtures::{amps, name, seconds, volts};
use hbs_schema::{Nanos, Value};
use hbs_sim::{SimError, TwinReply, World};

use crate::support::{Model, P, build_with, call, invoke, word, world};

/// Calls `invoke(main, member, args)` and checks that the world did not change.
fn unchanged(
    world: &mut World,
    member: &str,
    args: &[(&str, Value)],
) -> Result<TwinReply, SimError> {
    let before = world.clone();
    let answer = invoke(world, member, args);
    assert_eq!(*world, before, "the world after `{member}` with {args:?}");
    answer
}

/// A refusal with a detail for people; its words are not part of the contract.
fn assert_rejected(answer: Result<TwinReply, SimError>) {
    match answer {
        Ok(TwinReply::Rejected { detail }) => assert!(
            !detail.english.is_empty() && !detail.korean.is_empty(),
            "an empty detail"
        ),
        other => panic!("expected a refusal, found {other:?}"),
    }
}

fn voltage(value: Value) -> (&'static str, Value) {
    ("voltage", value)
}

fn limit_2_amps() -> (&'static str, Value) {
    ("limit", Value::Quantity(amps(2, 0)))
}

/// Row 1: the type of `registry_with_destructive()` has the verb `erase`, its twin has no
/// entry for it.
#[test]
fn row_1_a_verb_without_a_twin_entry_is_unsupported() {
    let registry = registry_with_destructive();
    let model = Model::A.model();
    let mut world = match build_with(&registry.types()[0], model.as_ref()) {
        Ok(world) => world,
        Err(error) => panic!("the world of the destructive type cannot be built: {error:?}"),
    };
    assert_eq!(
        unchanged(&mut world, "erase", &[]),
        Ok(TwinReply::Unsupported)
    );
}

/// Row 2: the type has no member `trip`.
#[test]
fn row_2_a_member_the_type_does_not_have_is_unsupported() {
    let mut world = world(Model::A);
    assert_eq!(
        unchanged(&mut world, "trip", &[]),
        Ok(TwinReply::Unsupported)
    );
}

/// Row 3: `limit` is missing; it is not filled with a default.
#[test]
fn row_3_a_missing_argument_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "set",
        &[voltage(Value::Quantity(volts(12, 0)))],
    ));
}

/// Row 4: `ramp` is not an argument of `set`.
#[test]
fn row_4_an_argument_the_verb_does_not_have_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "set",
        &[
            voltage(Value::Quantity(volts(12, 0))),
            limit_2_amps(),
            ("ramp", Value::Quantity(seconds(1, 0))),
        ],
    ));
}

/// Row 5: `voltage` twice.
#[test]
fn row_5_an_argument_given_twice_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "set",
        &[
            voltage(Value::Quantity(volts(12, 0))),
            voltage(Value::Quantity(volts(12, 0))),
            limit_2_amps(),
        ],
    ));
}

/// Row 6: a current where a voltage is declared.
#[test]
fn row_6_an_argument_of_another_dimension_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "set",
        &[voltage(Value::Quantity(amps(2, 0))), limit_2_amps()],
    ));
}

/// Row 7: a word where a voltage is declared.
#[test]
fn row_7_an_argument_of_another_kind_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "set",
        &[voltage(word("on")), limit_2_amps()],
    ));
}

/// Row 8: `on` takes no argument.
#[test]
fn row_8_an_argument_of_a_verb_without_parameters_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(
        &mut world,
        "on",
        &[voltage(Value::Quantity(volts(12, 0)))],
    ));
    // The refused `on` did not switch the output on.
    assert_eq!(
        crate::support::read(&mut world, "output"),
        crate::support::output("off")
    );
}

/// Row 9: a reading takes no argument.
#[test]
fn row_9_an_argument_of_a_reading_is_refused() {
    let mut world = world(Model::A);
    assert_rejected(unchanged(&mut world, "output", &[("output", word("on"))]));
}

/// Row 10: the world has no role `aux`.
#[test]
fn row_10_a_role_the_world_does_not_have_is_an_error() {
    let mut world = world(Model::A);
    let before = world.clone();
    assert_eq!(
        world.invoke(&name("aux"), &name("output"), &[]),
        Err(SimError::UnknownRole(name("aux")))
    );
    assert_eq!(world, before);
}

/// Row 11: advancing to the current time is taken and changes nothing.
#[test]
fn row_11_advancing_to_the_current_time_changes_nothing() {
    let mut world = world(Model::A);
    let before = world.clone();
    assert_eq!(world.advance(Nanos(0)), Ok(Nanos(0)));
    assert_eq!(world, before);
}

/// Row 12: a time before the current one is an error, and the clock stays where it is.
#[test]
fn row_12_advancing_backwards_is_an_error_and_keeps_the_time() {
    let mut world = world(Model::A);
    assert_eq!(world.advance(Nanos(P)), Ok(Nanos(P)));
    let before = world.clone();
    assert_eq!(
        world.advance(Nanos(99_999_999)),
        Err(SimError::TimeBackwards {
            now: Nanos(P),
            to: Nanos(99_999_999),
        })
    );
    assert_eq!(world.now(), Nanos(P));
    assert_eq!(world, before);
}

/// A reading leaves the world as it was too (guarantee 5), here while a rule waits.
#[test]
fn a_reading_leaves_the_world_as_it_was() {
    let mut world = world(Model::A);
    crate::support::set_12_volts(&mut world);
    crate::support::verb(&mut world, "on");
    for reading in ["voltage", "current", "setpoint", "output"] {
        let before = world.clone();
        assert!(matches!(
            call(&mut world, reading),
            Ok(TwinReply::Done { .. })
        ));
        assert_eq!(world, before, "after `{reading}`");
    }
}
