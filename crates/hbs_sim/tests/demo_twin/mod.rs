//! The demo twin table (`docs/interfaces/demo-pack.md` 9, the row of S2-N10; annex B D-5.2):
//! the twin of the pack type `demo.fan@1` in the roles of `rig_a` (`cooler: demo.fan`,
//! `main: supply`) with the model `rig_a.sim.toml` and the unit table that holds `rpm`. The fan
//! spins at once to its target and reads `0 rpm` while stopped; the model's alarm comes exactly
//! 200 ms after the fan runs at 2800 rpm or more, once; 6000 rpm is above the twin's own rating
//! and is refused by the twin, while the profile's limit of 3000 rpm is the guard's, not the
//! twin's. Nothing here is particular to the pack: it is the one interpreter of the std twins.

use hbs_bench::fixtures::sim_rig_a;
use hbs_catalog::fixtures::{demo_fan_v1, std_supply_v1, units_demo};
use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Nanos, Quantity, Value};
use hbs_sim::World;

use crate::support_s2::{
    MS, advance, build, built, done, event, int, outside_rating, pending, read_one, text, word,
};

/// `<value> rpm` of the demo unit table.
fn rpm(value: i128) -> Value {
    let units = units_demo();
    let Some(unit) = units.lookup("rpm") else {
        panic!("the demo unit table has no rpm");
    };
    Value::Quantity(Quantity {
        value: decimal(value, 0),
        unit: unit.clone(),
    })
}

/// The world of `rig_a`.
fn rig() -> World {
    built(build(
        &[
            (name("cooler"), demo_fan_v1()),
            (name("main"), std_supply_v1()),
        ],
        Some(&sim_rig_a()),
        &units_demo(),
    ))
}

fn speed(world: &mut World) -> Value {
    read_one(world, "cooler", "speed", &[])
}

fn state(world: &mut World) -> Value {
    read_one(world, "cooler", "state", &[])
}

fn set_speed(world: &mut World, value: i128) {
    done(world, "cooler", "set_speed", &[("speed", rpm(value))]);
}

/// `cooler.alarm{code = 7, text = "overspeed"} @at`.
fn alarm(at: u64) -> hbs_sim::TwinEvent {
    event(
        "cooler",
        "alarm",
        vec![("code", int(7)), ("text", text("overspeed"))],
        at,
    )
}

/// Spin and read: the speed is the target while the fan runs and `0 rpm` while it is stopped;
/// a target set while stopped shows only when the fan starts.
#[test]
fn the_fan_spins_at_its_target_and_reads_0_rpm_when_stopped() {
    let mut world = rig();
    assert_eq!(speed(&mut world), rpm(0));
    assert_eq!(state(&mut world), word("stopped"));
    set_speed(&mut world, 1200);
    assert_eq!(speed(&mut world), rpm(0), "stopped");
    done(&mut world, "cooler", "start", &[]);
    assert_eq!(speed(&mut world), rpm(1200));
    assert_eq!(state(&mut world), word("running"));
    done(&mut world, "cooler", "stop", &[]);
    assert_eq!(speed(&mut world), rpm(0));
    assert_eq!(state(&mut world), word("stopped"));
}

/// The scenario `Spin up` of `demo_fan`: at 1200 rpm the model's rule never holds, so no alarm
/// comes and nothing waits.
#[test]
fn below_2800_rpm_no_alarm_comes() {
    let mut world = rig();
    set_speed(&mut world, 1200);
    done(&mut world, "cooler", "start", &[]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    advance(&mut world, 1_000 * MS);
    assert_eq!(world.pending_events(), 0);
}

/// The scenario `Alarm above 2800 rpm`: from `start` at 2900 rpm the alarm comes at exactly
/// 200 ms, once; the rule stays active and produces nothing more. A stop and a start produce it
/// again 200 ms after the start.
#[test]
fn the_alarm_comes_exactly_200_ms_after_the_fan_runs_too_fast_and_once() {
    let mut world = rig();
    set_speed(&mut world, 2900);
    done(&mut world, "cooler", "start", &[]);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(200 * MS))
    );
    advance(&mut world, 200 * MS - 1);
    assert_eq!(world.pending_events(), 0, "1 ns before");
    advance(&mut world, 200 * MS);
    assert_eq!(pending(&world), [alarm(200 * MS)]);
    advance(&mut world, 2_000 * MS);
    assert_eq!(pending(&world), [alarm(200 * MS)], "once while active");
    done(&mut world, "cooler", "stop", &[]);
    done(&mut world, "cooler", "start", &[]);
    advance(&mut world, 2_200 * MS);
    assert_eq!(pending(&world), [alarm(200 * MS), alarm(2_200 * MS)]);
}

/// The rule's bound is taken: at exactly 2800 rpm the alarm comes; a speed changed below it
/// before 200 ms removes the wait.
#[test]
fn the_alarm_takes_2800_rpm_and_a_slower_speed_removes_the_wait() {
    let mut world = rig();
    set_speed(&mut world, 2800);
    done(&mut world, "cooler", "start", &[]);
    advance(&mut world, 100 * MS);
    set_speed(&mut world, 2799);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    advance(&mut world, 1_000 * MS);
    assert_eq!(world.pending_events(), 0);
    set_speed(&mut world, 2800);
    advance(&mut world, 1_200 * MS);
    assert_eq!(pending(&world), [alarm(1_200 * MS)]);
}

/// The twin's rating: 6000 rpm is above its 5000 rpm and is refused by the twin with its own
/// answer `OutsideRating` (`hbs_sim.md` 2.2); the target and the speed stay. 5000 rpm (the end)
/// is taken, and so is 3500 rpm: the profile's limit of 3000 rpm is held by the guard before
/// the twin, never by the twin.
#[test]
fn the_twin_refuses_6000_rpm_by_its_own_rating_and_not_by_the_profile_limit() {
    let mut world = rig();
    set_speed(&mut world, 1200);
    done(&mut world, "cooler", "start", &[]);
    outside_rating(&mut world, "cooler", "set_speed", &[("speed", rpm(6000))]);
    assert_eq!(speed(&mut world), rpm(1200));
    set_speed(&mut world, 5000);
    assert_eq!(speed(&mut world), rpm(5000));
    set_speed(&mut world, 3500);
    assert_eq!(speed(&mut world), rpm(3500));
}
