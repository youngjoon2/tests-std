//! Table 13.12 of `docs/interfaces/hbs_sim.md`: the `later` block of `relay.pulse` in the world
//! `[ign: Re]` without a model. The block opens the relay again `{width}` after the pulse; a
//! second pulse replaces the waiting block, another verb does not; a delay that is not a
//! duration above 0 in whole nanoseconds refuses the call; advancing in steps equals advancing
//! at once.

use hbs_catalog::fixtures::std_relay_v1;
use hbs_schema::Nanos;
use hbs_sim::World;

use crate::support_s2::{MS, advance, amount, done, one, read_one, rejected, word};

fn relay() -> World {
    one("ign", std_relay_v1())
}

fn pulse(world: &mut World, width: hbs_schema::Value) {
    done(world, "ign", "pulse", &[("width", width)]);
}

fn state(world: &mut World) -> hbs_schema::Value {
    read_one(world, "ign", "state", &[])
}

/// Rows 1 to 4: the pulse closes at once and its block opens at exactly 50 ms; then nothing
/// waits.
#[test]
fn a_pulse_closes_and_its_block_opens_at_its_width() {
    let mut world = relay();
    pulse(&mut world, amount(50, 0, "ms"));
    assert_eq!(state(&mut world), word("closed"), "row 1");
    assert_eq!(
        world.next_event_time(Nanos(1_000 * MS)),
        Some(Nanos(50 * MS)),
        "row 2"
    );
    advance(&mut world, 50 * MS - 1);
    assert_eq!(state(&mut world), word("closed"), "row 3");
    advance(&mut world, 50 * MS);
    assert_eq!(state(&mut world), word("open"), "row 4");
    assert_eq!(world.next_event_time(Nanos(1_000 * MS)), None, "row 4");
}

/// Rows 5 and 6: a second pulse at 20 ms replaces the waiting block, so the relay stays closed
/// at 50 ms and opens at 120 ms.
#[test]
fn a_second_pulse_replaces_the_waiting_block() {
    let mut world = relay();
    pulse(&mut world, amount(50, 0, "ms"));
    advance(&mut world, 20 * MS);
    pulse(&mut world, amount(100, 0, "ms"));
    assert_eq!(
        world.next_event_time(Nanos(1_000 * MS)),
        Some(Nanos(120 * MS)),
        "row 5"
    );
    advance(&mut world, 50 * MS);
    assert_eq!(state(&mut world), word("closed"), "row 6");
    advance(&mut world, 120 * MS);
    assert_eq!(state(&mut world), word("open"), "row 6");
}

/// Row 7: `open` and `close` do not drop the block of `pulse`: at 50 ms it opens the relay that
/// `close` closed at 30 ms.
#[test]
fn another_verb_does_not_drop_the_block() {
    let mut world = relay();
    pulse(&mut world, amount(50, 0, "ms"));
    advance(&mut world, 10 * MS);
    done(&mut world, "ign", "open", &[]);
    advance(&mut world, 30 * MS);
    done(&mut world, "ign", "close", &[]);
    advance(&mut world, 80 * MS);
    assert_eq!(state(&mut world), word("open"), "row 7");
}

/// Row 8: a width of 0, below 0, or of half a nanosecond refuses the call and changes nothing.
/// Row 9: a width of another dimension refuses the call (section 5.2).
#[test]
fn a_width_that_is_no_delay_refuses_the_pulse() {
    let mut world = relay();
    rejected(&mut world, "ign", "pulse", &[("width", amount(0, 0, "s"))]);
    rejected(
        &mut world,
        "ign",
        "pulse",
        &[("width", amount(-1, 0, "ms"))],
    );
    rejected(&mut world, "ign", "pulse", &[("width", amount(5, 1, "ns"))]);
    assert_eq!(state(&mut world), word("open"), "row 8");
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None, "row 8");
    rejected(&mut world, "ign", "pulse", &[("width", amount(2, 0, "A"))]);
}

/// A width of exactly 1 ns is a delay: the block opens at 1 ns. A refusal that took 1 ns as "not
/// above 0" fails here.
#[test]
fn a_width_of_one_nanosecond_is_a_delay() {
    let mut world = relay();
    pulse(&mut world, amount(1, 0, "ns"));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(1)));
    advance(&mut world, 1);
    assert_eq!(state(&mut world), word("open"));
}

/// Row 10: after row 1, one advance to 50 ms equals advances to 30 ms and 50 ms.
#[test]
fn a_pulse_advanced_at_once_equals_it_advanced_in_steps() {
    let mut once = relay();
    pulse(&mut once, amount(50, 0, "ms"));
    let mut stepped = once.clone();
    advance(&mut once, 50 * MS);
    advance(&mut stepped, 30 * MS);
    advance(&mut stepped, 50 * MS);
    assert_eq!(once, stepped);
}

/// A block beyond `u64` is never reached, so it is not scheduled (section 5.5, item 3): a pulse
/// near the end of the clock closes the relay and nothing waits.
#[test]
fn a_block_beyond_the_clock_is_not_scheduled() {
    let mut world = relay();
    advance(&mut world, u64::MAX - 10);
    pulse(&mut world, amount(50, 0, "ms"));
    assert_eq!(state(&mut world), word("closed"));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    advance(&mut world, u64::MAX);
    assert_eq!(state(&mut world), word("closed"));
}
