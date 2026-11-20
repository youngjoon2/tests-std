//! The world at its start (`docs/interfaces/hbs_sim.md` table 13.1): the clock at 0, the
//! state variables at the type's start values or the model's, the readings through the twin's
//! conditions, and a world without twins.

use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Nanos, UnitTable};
use hbs_sim::{SimError, World};

use crate::support::{Model, P, advance, measured, output, read, setpoint, world};

/// The four readings of a world at its start: `voltage`, `current`, `setpoint`, `output`.
fn assert_start(model: Model, setpoint_volts: u8, setpoint_amps: u8) {
    let mut world = world(model);
    assert_eq!(world.now(), Nanos(0), "{model:?}");
    assert_eq!(
        read(&mut world, "voltage"),
        [measured("voltage", volts(0, 0))],
        "{model:?}"
    );
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amps(0, 0))],
        "{model:?}"
    );
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(
            volts(i128::from(setpoint_volts), 0),
            amps(i128::from(setpoint_amps), 0)
        ),
        "{model:?}"
    );
    assert_eq!(read(&mut world, "output"), output("off"), "{model:?}");
}

/// Row `Some(&A)`: the model has no start state, so the twin starts at the type's values.
#[test]
fn with_the_board_model_the_twin_starts_at_the_type_values() {
    assert_start(Model::A, 0, 0);
}

/// Row `None`: without a model the twin starts at the type's values too.
#[test]
fn without_a_model_the_twin_starts_at_the_type_values() {
    assert_start(Model::Without, 0, 0);
}

/// Row `Some(&F)`: the start state of the model replaces the type's start values (30 V, 5 A),
/// while `voltage` still reads its `otherwise` value because the output is off.
#[test]
fn the_foreign_model_starts_the_setpoint_at_thirty_volts_and_five_amps() {
    assert_start(Model::F, 30, 5);
}

/// Under the 30 V the foreign model starts with, the rule does not hold while the output is
/// off: no draw appears, however long the time runs.
#[test]
fn the_foreign_start_state_does_not_make_the_rule_hold_while_the_output_is_off() {
    let mut world = world(Model::F);
    advance(&mut world, 10 * P);
    assert_eq!(
        read(&mut world, "current"),
        [measured("current", amps(0, 0))]
    );
}

/// `World::new(&[], None, &units)` is a world without twins, at time 0: no role answers.
#[test]
fn a_world_without_roles_is_a_world_without_twins() {
    let mut world = match World::new(&[], None, &UnitTable::product()) {
        Ok(world) => world,
        Err(error) => panic!("a world without roles cannot be built: {error:?}"),
    };
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(
        world.invoke(&name("main"), &name("output"), &[]),
        Err(SimError::UnknownRole(name("main")))
    );
}
