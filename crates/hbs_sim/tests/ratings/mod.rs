//! Table 13.13 of `docs/interfaces/hbs_sim.md`: the supply twin's own ratings in the world
//! `[main: Sp]` without a model. `voltage` is rated to 30 V and `current` to 5 A; the arguments
//! held against those limit kinds (`set.voltage`, `set_ovp.voltage`, `set.limit`,
//! `set_ocp.current`) are refused above them with the twin's own answer `OutsideRating`
//! (section 2.2), compared by number, and nothing changes. The ends are taken. The argument
//! checks come first (`Rejected`), and a member without a twin entry is `Unsupported` before
//! both.

use hbs_catalog::fixtures::std_supply_v1;
use hbs_schema::Origin;
use hbs_sim::World;

use crate::support_s2::{
    amount, done, one, outside_rating, read, read_one, rejected, unsupported, value,
};

fn supply() -> World {
    one("main", std_supply_v1())
}

/// Decision 30: catches reading the output setpoint instead of accepted OVP/OCP, losing
/// watchdog state/period, or relabeling a setpoint readback as a measurement.
#[test]
fn protection_and_watchdog_readbacks_follow_their_own_accepted_state() {
    let mut world = supply();
    let protection = |voltage, current| {
        vec![
            value("voltage", amount(voltage, 0, "V"), Origin::SetpointReadback),
            value("current", amount(current, 0, "A"), Origin::SetpointReadback),
        ]
    };
    let watchdog = |state, period| {
        vec![
            value(
                "state",
                hbs_schema::Value::Word(hbs_schema::fixtures::name(state)),
                Origin::SetpointReadback,
            ),
            value("period", amount(period, 0, "s"), Origin::SetpointReadback),
        ]
    };
    assert_eq!(
        read(&mut world, "main", "protection_state", &[]),
        protection(30, 5)
    );
    assert_eq!(
        read(&mut world, "main", "watchdog_state", &[]),
        watchdog("disarmed", 0)
    );
    set(&mut world, amount(12, 0, "V"), amount(2, 0, "A"));
    done(
        &mut world,
        "main",
        "set_ovp",
        &[("voltage", amount(16, 0, "V"))],
    );
    done(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(3, 0, "A"))],
    );
    done(&mut world, "main", "arm", &[("period", amount(2, 0, "s"))]);
    assert_eq!(
        read(&mut world, "main", "protection_state", &[]),
        protection(16, 3)
    );
    assert_eq!(
        read(&mut world, "main", "watchdog_state", &[]),
        watchdog("armed", 2)
    );
    assert_eq!(
        read(&mut world, "main", "setpoint", &[]),
        setpoint(amount(12, 0, "V"), amount(2, 0, "A"))
    );
}

fn set(world: &mut World, voltage: hbs_schema::Value, limit: hbs_schema::Value) {
    done(
        world,
        "main",
        "set",
        &[("voltage", voltage), ("limit", limit)],
    );
}

fn refused_set(world: &mut World, voltage: hbs_schema::Value, limit: hbs_schema::Value) {
    outside_rating(
        world,
        "main",
        "set",
        &[("voltage", voltage), ("limit", limit)],
    );
}

fn setpoint(voltage: hbs_schema::Value, limit: hbs_schema::Value) -> Vec<hbs_sim::TwinValue> {
    vec![
        value("voltage", voltage, Origin::SetpointReadback),
        value("limit", limit, Origin::SetpointReadback),
    ]
}

/// Rows 1 and 2: the ends are taken; above them the twin refuses the call by its rating
/// (`OutsideRating`) and the setpoint stays.
#[test]
fn the_ends_of_a_rating_are_taken_and_above_them_nothing_changes() {
    let mut world = supply();
    set(&mut world, amount(30, 0, "V"), amount(5, 0, "A"));
    assert_eq!(
        read(&mut world, "main", "setpoint", &[]),
        setpoint(amount(30, 0, "V"), amount(5, 0, "A")),
        "row 1"
    );
    refused_set(&mut world, amount(31, 0, "V"), amount(2, 0, "A"));
    assert_eq!(
        read(&mut world, "main", "setpoint", &[]),
        setpoint(amount(30, 0, "V"), amount(5, 0, "A")),
        "row 2"
    );
}

/// Rows 3 to 6: compared by number, not by spelling; every rated parameter is held
/// (`OutsideRating`); inside the ratings the protection verbs are done.
#[test]
fn every_rated_parameter_is_compared_by_number() {
    let mut world = supply();
    refused_set(&mut world, amount(30001, 0, "mV"), amount(2, 0, "A"));
    refused_set(&mut world, amount(12, 0, "V"), amount(5001, 0, "mA"));
    outside_rating(
        &mut world,
        "main",
        "set_ovp",
        &[("voltage", amount(31, 0, "V"))],
    );
    outside_rating(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(5001, 0, "mA"))],
    );
    done(
        &mut world,
        "main",
        "set_ovp",
        &[("voltage", amount(30, 0, "V"))],
    );
    done(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(5, 0, "A"))],
    );
    set(&mut world, amount(30000, 0, "mV"), amount(5000, 0, "mA"));
}

/// Row 7: a missing argument is refused by the argument checks (`Rejected`, not
/// `OutsideRating`, though the value is outside the rating), which come first; row 8: a member
/// without a twin entry is `Unsupported` before the arguments and the ratings.
#[test]
fn the_argument_checks_come_first_and_a_member_without_an_entry_before_them() {
    let mut world = supply();
    rejected(
        &mut world,
        "main",
        "set",
        &[("voltage", amount(31, 0, "V"))],
    );
    unsupported(
        &mut world,
        "main",
        "ramp",
        &[("voltage", amount(31, 0, "V")), ("time", amount(1, 0, "s"))],
    );
}

/// Row 9: a setting refused by the rating leaves the switched-on output at the voltage set
/// before.
#[test]
fn a_refused_setting_leaves_the_output_as_it_was() {
    let mut world = supply();
    set(&mut world, amount(12, 0, "V"), amount(2, 0, "A"));
    done(&mut world, "main", "on", &[]);
    refused_set(&mut world, amount(31, 0, "V"), amount(2, 0, "A"));
    assert_eq!(
        read_one(&mut world, "main", "voltage", &[]),
        amount(12, 0, "V")
    );
}

/// A rating with a `min` refuses below it (`OutsideRating`) and takes it (section 5.5, item 2).
/// A hand-built rating of 1 V to 30 V on `voltage`.
#[test]
fn a_rating_with_a_minimum_refuses_below_it() {
    let mut supply = std_supply_v1();
    if let Some(twin) = supply.twin.as_mut() {
        twin.rating[0].min = Some(hbs_schema::fixtures::volts(1, 0));
    }
    let mut world = one("main", supply);
    refused_set(&mut world, amount(999, 0, "mV"), amount(2, 0, "A"));
    set(&mut world, amount(1, 0, "V"), amount(2, 0, "A"));
}
