//! The timing of the rule of the board model (`docs/interfaces/hbs_sim.md` table 13.3,
//! ACC-1.10): the draw appears exactly `300 ms` after the conditions became true, an `off`
//! before that removes the activation, it goes at the time a condition turns false, and the
//! comparison is by number. Every world is new; unless a row says otherwise, `set(12 V, 2 A)`
//! and `on` are called at time 0 first.

use hbs_schema::Value;
use hbs_schema::fixtures::{amps, volts};

use crate::support::{
    Model, P, advance, assert_current, assert_voltage, done, quantity, read_one, set, set_12_volts,
    verb, world,
};

/// A new world of the board model after `set(12 V, 2 A)` and `on` at time 0.
fn switched_on() -> hbs_sim::World {
    let mut world = world(Model::A);
    set_12_volts(&mut world);
    verb(&mut world, "on");
    world
}

/// `set` with this voltage and `2 A`, which must answer `Done`.
fn set_volts(world: &mut hbs_sim::World, voltage: hbs_schema::Quantity) {
    assert_eq!(set(world, voltage, amps(2, 0)), done());
}

/// Row a: one nanosecond before `on + 300 ms` there is no draw; at it there is.
#[test]
fn a_the_draw_appears_exactly_three_hundred_milliseconds_after_on() {
    let mut world = switched_on();
    advance(&mut world, 299_999_999);
    assert_current(&mut world, amps(0, 0), "at 299 999 999");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "at 3p");
}

/// Row b: the `off` at 200 ms removes the waiting activation; the `on` at 250 ms counts again
/// from 250 ms, so the draw appears at 550 ms and not before.
#[test]
fn b_an_off_before_the_delay_removes_the_activation() {
    let mut world = switched_on();
    advance(&mut world, 2 * P);
    verb(&mut world, "off");
    advance(&mut world, 250_000_000);
    verb(&mut world, "on");
    assert_current(&mut world, amps(0, 0), "at the second on");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(0, 0), "at 3p");
    advance(&mut world, 549_999_999);
    assert_current(&mut world, amps(0, 0), "at 549 999 999");
    advance(&mut world, 550_000_000);
    assert_current(&mut world, amps(25, 2), "at 550 000 000");
}

/// Row c: the draw goes at the time of the `off`; an `on` at the same time waits from the
/// start again.
#[test]
fn c_the_draw_goes_at_the_off_and_a_new_on_waits_again() {
    let mut world = switched_on();
    advance(&mut world, 5 * P);
    assert_current(&mut world, amps(25, 2), "at 5p");
    verb(&mut world, "off");
    assert_current(&mut world, amps(0, 0), "after off");
    verb(&mut world, "on");
    assert_current(&mut world, amps(0, 0), "after the second on");
    advance(&mut world, 799_999_999);
    assert_current(&mut world, amps(0, 0), "at 799 999 999");
    advance(&mut world, 8 * P);
    assert_current(&mut world, amps(25, 2), "at 8p");
}

/// Row d: the draw goes at the time the voltage falls below 9 V, and a later `set(12 V, 2 A)`
/// waits the full delay from its own time.
#[test]
fn d_the_draw_goes_when_the_voltage_falls_below_nine_volts() {
    let mut world = switched_on();
    advance(&mut world, 4 * P);
    assert_current(&mut world, amps(25, 2), "at 4p");
    set_volts(&mut world, volts(5, 0));
    assert_current(&mut world, amps(0, 0), "after set(5 V, 2 A)");
    advance(&mut world, 10 * P);
    assert_current(&mut world, amps(0, 0), "at 10p");
    set_12_volts(&mut world);
    assert_current(&mut world, amps(0, 0), "after set(12 V, 2 A)");
    advance(&mut world, 1_299_999_999);
    assert_current(&mut world, amps(0, 0), "at 1 299 999 999");
    advance(&mut world, 13 * P);
    assert_current(&mut world, amps(25, 2), "at 13p");
}

/// Row e (`no_verdict`): at 5 V the rule does not hold.
#[test]
fn e_below_nine_volts_the_rule_does_not_hold() {
    let mut world = world(Model::A);
    set_volts(&mut world, volts(5, 0));
    verb(&mut world, "on");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(0, 0), "at 3p");
    advance(&mut world, 10 * P);
    assert_current(&mut world, amps(0, 0), "at 10p");
}

/// Row f: `9000 mV` reads as `9 V`, and `>=` takes its bound: the comparison is by number.
#[test]
fn f_the_bound_of_at_least_nine_volts_holds_by_number() {
    let mut world = world(Model::A);
    set_volts(&mut world, quantity(9000, 0, "mV"));
    verb(&mut world, "on");
    assert_voltage(&mut world, volts(9, 0), "after on");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "at 3p");
}

/// Row g: `8999 mV` reads as `8.999 V`, which is below the bound.
#[test]
fn g_just_below_nine_volts_the_rule_does_not_hold() {
    let mut world = world(Model::A);
    set_volts(&mut world, quantity(8999, 0, "mV"));
    verb(&mut world, "on");
    assert_voltage(&mut world, quantity(8999, 3, "V"), "after on");
    advance(&mut world, 10 * P);
    assert_current(&mut world, amps(0, 0), "at 10p");
}

/// Row h (world `Some(&F)`): `on` without `set` at the 30 V the model starts with. The twin
/// refuses nothing; refusing is the guard's work.
#[test]
fn h_the_foreign_thirty_volts_are_not_refused_by_the_twin() {
    let mut world = world(Model::F);
    verb(&mut world, "on");
    assert_voltage(&mut world, volts(30, 0), "after on");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "at 3p");
}

/// Row i (`fail_teardown`): the first test's `off` removed the waiting activation, and the
/// second test's `on` at the same time 0 waits the full delay.
#[test]
fn i_the_teardown_off_removes_the_activation_of_the_first_test() {
    let mut world = switched_on();
    assert_current(&mut world, amps(0, 0), "at 0");
    verb(&mut world, "off");
    set_12_volts(&mut world);
    verb(&mut world, "on");
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "at 3p");
}

/// Row j: three advances and one advance to the same time give equal worlds.
#[test]
fn j_advancing_in_steps_gives_the_world_of_one_advance() {
    let mut stepped = switched_on();
    advance(&mut stepped, P);
    advance(&mut stepped, 2 * P);
    advance(&mut stepped, 3 * P);
    let mut once = switched_on();
    advance(&mut once, 3 * P);
    assert_eq!(stepped, once);
    assert_current(&mut stepped, amps(25, 2), "stepped, at 3p");
    assert_current(&mut once, amps(25, 2), "once, at 3p");
}

/// Row k: without a model there is no rule and no draw.
#[test]
fn k_without_a_model_nothing_draws() {
    let mut world = world(Model::Without);
    set_12_volts(&mut world);
    verb(&mut world, "on");
    advance(&mut world, 10 * P);
    assert_eq!(read_one(&mut world, "current"), Value::Quantity(amps(0, 0)));
}

/// `initial` changes the type's start values (section 14): with the same calls, `on` without
/// `set`, the type's 0 V makes no draw and the foreign model's 30 V makes one.
#[test]
fn the_start_state_of_the_model_is_what_the_rule_reads() {
    let mut board = world(Model::A);
    verb(&mut board, "on");
    advance(&mut board, 10 * P);
    assert_current(&mut board, amps(0, 0), "board_a, on at 0 V");
    let mut foreign = world(Model::F);
    verb(&mut foreign, "on");
    advance(&mut foreign, 10 * P);
    assert_current(&mut foreign, amps(25, 2), "board_a_foreign, on at 30 V");
}
