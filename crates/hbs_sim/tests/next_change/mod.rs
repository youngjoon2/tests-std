//! `World::next_event_time` (`docs/interfaces/hbs_sim.md` 6.4): the earliest instant after the
//! current time and not after the limit at which something scheduled changes the world: a
//! waiting rule's activation or a waiting `later` block. An instant that is both is one.

use hbs_bench::SimModel;
use hbs_bench::fixtures::sim_board_a;
use hbs_schema::Nanos;
use hbs_schema::fixtures::amps;
use hbs_sim::World;

use crate::support::{Model, P, advance, assert_current, build_with, set_12_volts, verb, world};

/// The board model after `set(12 V, 2 A)` and `on` at time 0: its rule waits for `3p`.
fn switched_on(model: Option<&SimModel>) -> World {
    let mut world = match build_with(&hbs_catalog::fixtures::supply_v1(), model) {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    };
    set_12_volts(&mut world);
    verb(&mut world, "on");
    world
}

/// Nothing waits: no instant, whatever the limit.
#[test]
fn a_world_where_nothing_waits_has_no_next_instant() {
    let started = world(Model::A);
    assert_eq!(
        started.next_event_time(Nanos(u64::MAX)),
        None,
        "the rule rests"
    );
    let without = switched_on(None);
    assert_eq!(without.next_event_time(Nanos(u64::MAX)), None, "no model");
}

/// The waiting activation at `3p` is the answer for every limit from `3p` on, the limit
/// included, and for no limit before it. Asking changes nothing. An answer that ignored the
/// limit, or took it as an open end, fails here.
#[test]
fn the_waiting_activation_is_the_answer_up_to_the_limit_and_at_it() {
    let world = switched_on(Some(&sim_board_a()));
    let before = world.clone();
    assert_eq!(world.next_event_time(Nanos(10 * P)), Some(Nanos(3 * P)));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(3 * P)));
    assert_eq!(world.next_event_time(Nanos(3 * P)), Some(Nanos(3 * P)));
    assert_eq!(world.next_event_time(Nanos(3 * P - 1)), None);
    assert_eq!(world.next_event_time(Nanos(0)), None);
    assert_eq!(world, before);
}

/// Advancing to the answer applies that activation, and then nothing waits any more. Between,
/// the answer stays the same instant; after it, a limit before the current time has no answer.
#[test]
fn advancing_to_the_answer_applies_it_and_then_nothing_waits() {
    let mut world = switched_on(Some(&sim_board_a()));
    advance(&mut world, P);
    assert_eq!(world.next_event_time(Nanos(10 * P)), Some(Nanos(3 * P)));
    let Some(next) = world.next_event_time(Nanos(10 * P)) else {
        panic!("nothing waits at p");
    };
    assert_eq!(world.advance(next), Ok(next));
    assert_current(&mut world, amps(25, 2), "at the answer");
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        None,
        "the rule is active"
    );
    assert_eq!(world.next_event_time(Nanos(P)), None, "a limit before now");
}

/// An `off` before the delay removes the waiting activation (table 13.3, row b), so nothing
/// waits; the `on` after it waits again from its own time.
#[test]
fn a_removed_activation_is_no_answer_and_a_new_wait_is() {
    let mut world = switched_on(Some(&sim_board_a()));
    advance(&mut world, 2 * P);
    verb(&mut world, "off");
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    advance(&mut world, 250_000_000);
    verb(&mut world, "on");
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(550_000_000))
    );
}

/// Of two waiting rules the earlier activation is the answer, then the later one: the board
/// rule (300 ms) and the same rule with 500 ms. An answer that took the last activation, or the
/// first rule of the list, fails here.
#[test]
fn of_two_waiting_rules_the_earlier_activation_comes_first() {
    let board = sim_board_a();
    let mut later = board.rules[0].clone();
    later.after = Nanos(5 * P);
    let two = SimModel {
        initial: Vec::new(),
        rules: vec![later, board.rules[0].clone()],
    };
    let mut world = switched_on(Some(&two));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(3 * P)));
    advance(&mut world, 3 * P);
    assert_current(&mut world, amps(25, 2), "one rule draws");
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(5 * P)));
    assert_eq!(world.next_event_time(Nanos(4 * P)), None);
    advance(&mut world, 5 * P);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
}

/// An activation beyond `u64` is never reached (section 6.1), so it is no answer: the board
/// rule with the largest delay, true from 1 ns.
#[test]
fn an_activation_beyond_u64_is_no_answer() {
    let mut model = sim_board_a();
    model.rules[0].after = Nanos(u64::MAX);
    let mut world = match build_with(&hbs_catalog::fixtures::supply_v1(), Some(&model)) {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    };
    advance(&mut world, 1);
    set_12_volts(&mut world);
    verb(&mut world, "on");
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
}

/// A waiting block is a change instant (section 6.4): the pulse's block at 50 ms is the answer
/// up to its instant, and none after the advance to it applies it.
#[test]
fn a_waiting_block_is_the_next_change_instant() {
    let mut world = crate::support_s2::one("ign", hbs_catalog::fixtures::std_relay_v1());
    crate::support_s2::done(
        &mut world,
        "ign",
        "pulse",
        &[("width", crate::support_s2::amount(50, 0, "ms"))],
    );
    let ms = crate::support_s2::MS;
    assert_eq!(world.next_event_time(Nanos(50 * ms)), Some(Nanos(50 * ms)));
    assert_eq!(world.next_event_time(Nanos(50 * ms - 1)), None);
    let Some(next) = world.next_event_time(Nanos(u64::MAX)) else {
        panic!("the block does not wait");
    };
    assert_eq!(world.advance(next), Ok(next));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
}

/// Of a block and a rule's activation the earlier is the answer, then the other: in the world
/// `E` after `on`, a pulse of 50 ms comes before `M8` at 100 ms; a pulse of 100 ms is one
/// instant with `M8`, and advancing to it applies both, so nothing waits after it.
#[test]
fn of_a_block_and_an_activation_the_earlier_comes_first_and_one_instant_counts_once() {
    use crate::support_s2::{MS, advance, amount, done, world_e};
    let switched_on = |width_ms: i128| {
        let mut world = world_e();
        done(
            &mut world,
            "main",
            "set",
            &[
                ("voltage", amount(12, 0, "V")),
                ("limit", amount(2, 0, "A")),
            ],
        );
        done(&mut world, "main", "on", &[]);
        done(
            &mut world,
            "ign",
            "pulse",
            &[("width", amount(width_ms, 0, "ms"))],
        );
        world
    };
    let mut world = switched_on(50);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(50 * MS)));
    advance(&mut world, 50 * MS);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(100 * MS))
    );

    let mut world = switched_on(100);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(100 * MS))
    );
    advance(&mut world, 100 * MS);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        None,
        "`M8` became active, and the block opened the ignition before the rounds, so `M2` rests"
    );
}
