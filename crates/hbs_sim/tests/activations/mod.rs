//! The bound on the activation times one advance passes (package S1-F3, review finding
//! arch-1): `World::advance` passes at most 10 000 activation times, a constant of the crate
//! (public as `MAX_ACTIVATIONS` since contracts 24 and 44 widened, `hbs_sim.md` 30.5).
//! When one more comes before the time asked for, the answer is `TooManyActivations { at }`
//! with the first activation time beyond the bound, and the world is as it was, the clock
//! included (section 8). The bound counts the activations of one advance, not those since the
//! start.
//!
//! The world re-arms itself: `main` has the type `supply_v1()` and its output on from the
//! start, so its `current` reading is its input. One rule draws 250 mA on that input 1 ns after
//! `main.current < 100 mA` holds. Its draw makes the condition false, so at its activation the
//! rule goes active, then resting, then waits again from that very instant: four different
//! lists, so the instant settles, and the next activation is 1 ns later. An advance from `t` to
//! `t + n` therefore passes exactly `n` activation times, `t + 1` to `t + n`. Without the bound
//! an advance of a few virtual seconds would run for hours.

use hbs_bench::fixtures::{initial_state, rule, sim_model};
use hbs_bench::{RuleEffect, SimModel};
use hbs_catalog::fixtures::supply_v1;
use hbs_schema::Nanos;
use hbs_schema::fixtures::{amps, name};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, quantity as written_quantity};
use hbs_sim::{SimError, World};

use crate::support::{advance, assert_current, build_with, quantity, word};

/// The bound, written by hand: a bound one higher or one lower fails a test here.
const BOUND: u64 = 10_000;

/// The model of the module documentation.
fn re_arming() -> SimModel {
    sim_model(
        vec![initial_state(
            name("main"),
            vec![(name("output"), word("on"))],
        )],
        vec![rule(
            vec![condition(
                "main.current < 100 mA",
                &["main", "current"],
                compare(CompareOp::Lt, written_quantity("100 mA", 100, 0, "mA")),
            )],
            Nanos(1),
            vec![RuleEffect::Draw {
                role: name("main"),
                input: name("current"),
                value: quantity(250, 0, "mA"),
            }],
        )],
    )
}

fn world() -> World {
    match build_with(&supply_v1(), Some(&re_arming())) {
        Ok(world) => world,
        Err(error) => panic!("the re-arming world cannot be built: {error:?}"),
    }
}

/// An advance over exactly as many activation times as the bound is taken, and between the
/// activations the rule draws nothing. A bound one lower refuses it.
#[test]
fn an_advance_over_as_many_activations_as_the_bound_is_taken() {
    let mut world = world();
    assert_current(&mut world, amps(0, 0), "at 0");
    advance(&mut world, BOUND);
    assert_current(&mut world, amps(0, 0), "at the bound");
}

/// One activation time more is refused at that time, and the world is as it was, the clock at
/// 0 included. So is an advance of 10 virtual seconds, ten billion activation times, which
/// without the bound would not answer for hours. A bound one higher takes the first advance;
/// an advance that stopped at the bound and kept what it had passed changes the world.
#[test]
fn an_advance_over_one_activation_more_changes_nothing() {
    let mut world = world();
    let before = world.clone();
    for to in [BOUND + 1, 10_000_000_000] {
        assert_eq!(
            world.advance(Nanos(to)),
            Err(SimError::TooManyActivations {
                at: Nanos(BOUND + 1)
            }),
            "advance({to})"
        );
        assert_eq!(world.now(), Nanos(0));
        assert_eq!(world, before, "after advance({to})");
    }
}

/// The bound counts the activations of one advance: after an advance over as many as the
/// bound, the next advance passes as many again, and one more than that is refused at the
/// first time beyond its own bound. A bound counted since the start, or since the world was
/// built, refuses the second advance.
#[test]
fn the_bound_counts_the_activations_of_one_advance() {
    let mut world = world();
    advance(&mut world, BOUND);
    advance(&mut world, 2 * BOUND);
    let before = world.clone();
    assert_eq!(
        world.advance(Nanos(3 * BOUND + 1)),
        Err(SimError::TooManyActivations {
            at: Nanos(3 * BOUND + 1)
        })
    );
    assert_eq!(world, before);
    assert_eq!(world.now(), Nanos(2 * BOUND));
}

/// The exported constant `MAX_ACTIVATIONS` (contracts 24 and 44 widened, `hbs_sim.md` 30.5) is
/// the bound the tests above find a world applying, so a simulator host that ties its own step
/// bound to it ties it to that bound. The slip it catches: an exported constant that is not the
/// bound one advance passes.
#[test]
fn the_exported_bound_is_the_bound_one_advance_passes() {
    assert_eq!(u64::from(hbs_sim::MAX_ACTIVATIONS), BOUND);
    let mut world = world();
    advance(&mut world, u64::from(hbs_sim::MAX_ACTIVATIONS));
    assert_eq!(
        world.advance(Nanos(2 * u64::from(hbs_sim::MAX_ACTIVATIONS) + 1)),
        Err(SimError::TooManyActivations {
            at: Nanos(2 * BOUND + 1)
        })
    );
}
