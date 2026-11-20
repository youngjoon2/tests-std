//! The calls the engine makes to the twin in the simulator scenarios of plan 1.3
//! (`docs/interfaces/hbs_sim.md` table 13.2), in the order the engine sends them, with the
//! answers the reference tables give. The host's own work (storing the safe plan, opening,
//! closing) is not part of them.

use hbs_schema::fixtures::{amps, volts};
use hbs_schema::{Nanos, Value};

use crate::support::{
    Model, P, advance, assert_current, assert_voltage, invoke, output, quantity, read, set,
    set_12_volts, setpoint, verb, world,
};

/// `pass`, rows 1 to 14, then the readings after the teardown `off` (the note below the table).
#[test]
fn pass_reads_the_draw_three_hundred_milliseconds_after_on() {
    let mut world = world(Model::A);
    // 1: set(12 V, 2 A) at 0.
    set_12_volts(&mut world);
    // 2: the precondition reading.
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(12, 0), amps(2, 0))
    );
    // 3: on.
    verb(&mut world, "on");
    // 4: current, then voltage, at 0.
    assert_current(&mut world, amps(0, 0), "at 0");
    assert_voltage(&mut world, volts(12, 0), "at 0");
    // 5, 6: advance(p), then current and voltage at p.
    advance(&mut world, P);
    assert_current(&mut world, amps(0, 0), "at p");
    assert_voltage(&mut world, volts(12, 0), "at p");
    // 7: advance(2p).
    advance(&mut world, 2 * P);
    assert_current(&mut world, amps(0, 0), "at 2p");
    assert_voltage(&mut world, volts(12, 0), "at 2p");
    // 8: advance(3p): the draw is there, `0 A` plus `250 mA` in `A`.
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "at 3p");
    assert_voltage(&mut world, volts(12, 0), "at 3p");
    // 9: advance(kp), then voltage, for k = 4 to 10.
    for k in 4..=10 {
        advance(&mut world, k * P);
        assert_voltage(&mut world, volts(12, 0), &format!("at {k}p"));
    }
    // 10: advance(11p), the `wait 100 ms`.
    assert_eq!(
        world.advance(Nanos(1_100_000_000)),
        Ok(Nanos(1_100_000_000))
    );
    // 11: output at 11p.
    assert_eq!(read(&mut world, "output"), output("on"));
    // 12: the teardown `off`; 13: the `off` of the safe plan.
    verb(&mut world, "off");
    verb(&mut world, "off");
    // 14: the confirming reading.
    assert_eq!(read(&mut world, "output"), output("off"));
    // After 12 the output is off: both measured readings read their `otherwise` values.
    assert_current(&mut world, amps(0, 0), "after the teardown");
    assert_voltage(&mut world, volts(0, 0), "after the teardown");
}

/// `fail_current`: rows 1 to 8 as in `pass`; at every time of row 9 both `current` (0.25 A)
/// and `voltage` (12 V); no rows 10 and 11; at 10p the two `off` and `output` (off).
#[test]
fn fail_current_reads_the_draw_at_every_sample_until_ten_p() {
    let mut world = world(Model::A);
    set_12_volts(&mut world);
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(12, 0), amps(2, 0))
    );
    verb(&mut world, "on");
    for k in 0..=3 {
        if k > 0 {
            advance(&mut world, k * P);
        }
        let expected = if k == 3 { amps(25, 2) } else { amps(0, 0) };
        assert_current(&mut world, expected, &format!("at {k}p"));
        assert_voltage(&mut world, volts(12, 0), &format!("at {k}p"));
    }
    for k in 4..=10 {
        advance(&mut world, k * P);
        assert_current(&mut world, amps(25, 2), &format!("at {k}p"));
        assert_voltage(&mut world, volts(12, 0), &format!("at {k}p"));
    }
    verb(&mut world, "off");
    verb(&mut world, "off");
    assert_eq!(read(&mut world, "output"), output("off"));
    assert_eq!(world.now(), Nanos(10 * P));
}

/// `foreign_setpoint` (world `Some(&F)`): at 0, `setpoint` reads the 30 V and 5 A of the
/// model; the engine refuses `on`, so the next calls are `output` (off), `off`, `off`, `output`
/// (off).
#[test]
fn foreign_setpoint_reads_the_model_start_state() {
    let mut world = world(Model::F);
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(30, 0), amps(5, 0))
    );
    assert_eq!(read(&mut world, "output"), output("off"));
    verb(&mut world, "off");
    verb(&mut world, "off");
    assert_eq!(read(&mut world, "output"), output("off"));
    assert_eq!(world.now(), Nanos(0));
}

/// `no_verdict`: `set(5 V, 2 A)`, `setpoint` (5 V, 2 A), `on`, `advance(p)`, `off`, `off`,
/// `output` (off).
#[test]
fn no_verdict_sets_five_volts_and_reads_them_back() {
    let mut world = world(Model::A);
    assert_eq!(
        set(&mut world, volts(5, 0), amps(2, 0)),
        crate::support::done()
    );
    assert_eq!(
        read(&mut world, "setpoint"),
        setpoint(volts(5, 0), amps(2, 0))
    );
    verb(&mut world, "on");
    advance(&mut world, P);
    verb(&mut world, "off");
    verb(&mut world, "off");
    assert_eq!(read(&mut world, "output"), output("off"));
}

/// An argument goes into the state as it was given (section 5.2): `12000 mV` stays `12000 mV`
/// in the state variable, so the world differs from the one given `12 V`, while the readings
/// convert both to the field's `V` (section 5.4).
#[test]
fn an_argument_is_stored_as_given_and_read_in_the_field_unit() {
    let mut spelled = world(Model::A);
    assert_eq!(
        invoke(
            &mut spelled,
            "set",
            &[
                ("voltage", Value::Quantity(quantity(12000, 0, "mV"))),
                ("limit", Value::Quantity(quantity(2000, 0, "mA"))),
            ],
        ),
        crate::support::done()
    );
    let mut plain = world(Model::A);
    set_12_volts(&mut plain);
    assert_ne!(spelled, plain);
    for world in [&mut spelled, &mut plain] {
        // The setpoint fields are in `V` and `A`: `12000 mV` is `12 V`, `2000 mA` is `2 A`.
        assert_eq!(read(world, "setpoint"), setpoint(volts(12, 0), amps(2, 0)));
        verb(world, "on");
        assert_voltage(world, volts(12, 0), "after on");
        advance(world, 3 * P);
        assert_current(world, amps(25, 2), "at 3p");
    }
}
