//! The bound on settling at one instant (`docs/interfaces/hbs_sim.md` section 6.2; package
//! S1-10b): the states of the rules may change in at most 1024 rounds at one instant, a
//! constant of the crate. When the round after them still changes a state, the instant is not
//! settled: `World::new`, a verb and `advance` answer `Unsettled { at }`, and a call leaves the
//! world as it was (section 8). A world whose rules change in exactly 1024 rounds settles.
//!
//! The worlds count down, so no list of rule states comes again and only the bound ends the
//! rounds. Every role has the type `supply_v1()` and its output on from the start, so its
//! `current` reading is its input; only `go` starts with its output off, unless a test says
//! otherwise.
//!
//! - `b0` .. `b9` hold the ten bits of a count: bit i is set while `b{i}.current >= 1 mA`.
//! - `l{i}` (i = 1 .. 9) reads 1 mA per set bit below i, and `h{i}` (i = 0 .. 8) 1 mA per set
//!   bit above i: every rule that sets bit i draws 1 mA on `b{i}`, on every `l{m}` with m > i
//!   and on every `h{m}` with m < i.
//! - `gate1` opens (draws 1 mA on itself) `delay` after the output of `go` is on. With two
//!   gates, `gate2` opens in the round after `gate1`. The last gate is "the gate".
//! - One of three rules sets bit i, and no two of them hold together:
//!   - loading: the gate is shut. So the world starts with every bit set, at 1023;
//!   - keeping: the gate is open, bit i is set and a bit below it is set;
//!   - borrowing: the gate is open, bit i is clear, no bit below it is set and a bit above it
//!     is set.
//!
//!   Bit i of c - 1 is bit i of c when a bit below i is set, and its opposite otherwise (for
//!   c > 0), so each round with the gate open takes one from the count, and at 0 no rule of the
//!   count holds.
//!
//! With g gates, the rounds of the instant open the gates one per round, the last one while the
//! loading still holds 1023 (the loading starts in the same round as the first gate when `go`
//! is on from the start). The round after it releases the loading and gives 1022, so round
//! g + 1023 gives 0, and the round after that changes nothing. One gate: 1024 changing rounds,
//! the bound, and the instant settles at 0. Two gates: 1025, one more than the bound, where a
//! world without the bound would settle at 0 one round later.

use hbs_bench::{InitialState, Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::supply_v1;
use hbs_schema::fixtures::{amps, name};
use hbs_schema::{Name, Nanos, Origin, UnitTable, Value};
use hbs_script::fixtures::{
    compare, condition, quantity as written_quantity, word as written_word,
};
use hbs_script::{CompareOp, Condition};
use hbs_sim::{SimError, SimRole, TwinReply, TwinValue, World};

use crate::support::{P, quantity, word};

/// The bits of the count.
const BITS: usize = 10;

/// The count with every bit set.
const FULL: u32 = (1 << BITS) - 1;

/// The delay of `gate1` in the worlds of `advance`: it opens at 300 ms.
const DELAY: Nanos = Nanos(3 * P);

/// `role.current >= 1 mA` (the input of `role` holds a set bit) or `role.current < 1 mA`.
fn current_is(role: &str, op: CompareOp) -> Condition {
    let operator = match op {
        CompareOp::Ge => ">=",
        CompareOp::Lt => "<",
        _ => panic!("the conditions of the count are `>=` and `<`"),
    };
    condition(
        &format!("{role}.current {operator} 1 mA"),
        &[role, "current"],
        compare(op, written_quantity("1 mA", 1, 0, "mA")),
    )
}

fn set(role: &str) -> Condition {
    current_is(role, CompareOp::Ge)
}

fn clear(role: &str) -> Condition {
    current_is(role, CompareOp::Lt)
}

/// `Draw { role, current, 1 mA }`.
fn draw(role: &str) -> RuleEffect {
    RuleEffect::Draw {
        role: name(role),
        input: name("current"),
        value: quantity(1, 0, "mA"),
    }
}

/// What a rule that sets bit `i` draws.
fn sets_bit(i: usize) -> Vec<RuleEffect> {
    let mut effects = vec![draw(&format!("b{i}"))];
    effects.extend((i + 1..BITS).map(|m| draw(&format!("l{m}"))));
    effects.extend((0..i).map(|m| draw(&format!("h{m}"))));
    effects
}

fn rule(when: Vec<Condition>, after: Nanos, effects: Vec<RuleEffect>) -> Rule {
    Rule {
        when,
        after,
        effects,
    }
}

/// The roles of the world with `gates` gates, in the order they are given.
fn roles(gates: usize) -> Vec<String> {
    let mut roles = vec!["go".to_owned()];
    roles.extend((1..=gates).map(|g| format!("gate{g}")));
    roles.extend((0..BITS).map(|i| format!("b{i}")));
    roles.extend((1..BITS).map(|i| format!("l{i}")));
    roles.extend((0..BITS - 1).map(|i| format!("h{i}")));
    roles
}

/// The model of the module documentation: the rules of the count, bit by bit, then the gates.
fn countdown(gates: usize, delay: Nanos, go_starts_on: bool) -> SimModel {
    let gate = format!("gate{gates}");
    let mut rules = Vec::new();
    for i in 0..BITS {
        let bit = format!("b{i}");
        let below = format!("l{i}");
        rules.push(rule(vec![clear(&gate)], Nanos(0), sets_bit(i)));
        if i > 0 {
            rules.push(rule(
                vec![set(&gate), set(&bit), set(&below)],
                Nanos(0),
                sets_bit(i),
            ));
        }
        if i + 1 < BITS {
            let mut when = vec![set(&gate), clear(&bit)];
            if i > 0 {
                when.push(clear(&below));
            }
            when.push(set(&format!("h{i}")));
            rules.push(rule(when, Nanos(0), sets_bit(i)));
        }
    }
    let go_on = condition(
        "go.output == on",
        &["go", "output"],
        compare(CompareOp::Eq, written_word("on")),
    );
    rules.push(rule(vec![go_on], delay, vec![draw("gate1")]));
    for g in 2..=gates {
        rules.push(rule(
            vec![set(&format!("gate{}", g - 1))],
            Nanos(0),
            vec![draw(&format!("gate{g}"))],
        ));
    }
    let initial = roles(gates)
        .iter()
        .filter(|role| go_starts_on || role.as_str() != "go")
        .map(|role| InitialState {
            role: name(role),
            values: vec![(name("output"), word("on"))],
        })
        .collect();
    SimModel { initial, rules }
}

/// `World::new` with the roles of `gates` gates, each of type `supply_v1()`, and the model.
fn build(gates: usize, delay: Nanos, go_starts_on: bool) -> Result<World, SimError> {
    let names: Vec<Name> = roles(gates).iter().map(|role| name(role)).collect();
    let supply = supply_v1();
    let roles: Vec<SimRole<'_>> = names
        .iter()
        .map(|role| SimRole {
            role,
            device_type: &supply,
        })
        .collect();
    World::new(
        &roles,
        Some(&countdown(gates, delay, go_starts_on)),
        &UnitTable::product(),
    )
}

fn built(result: Result<World, SimError>) -> World {
    match result {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    }
}

/// The value of the reading `current` of `role`.
fn current(world: &mut World, role: &str) -> Value {
    match world.invoke(&name(role), &name("current"), &[]) {
        Ok(TwinReply::Done { values }) => match values.as_slice() {
            [value] => value.value.clone(),
            other => panic!("`{role}.current` answered {other:?}"),
        },
        other => panic!("`{role}.current` answered {other:?}"),
    }
}

/// The count the bits read. Each `b{i}.current` reads `0 A` (clear) or `0.001 A` (set).
fn count(world: &mut World) -> u32 {
    let clear = Value::Quantity(amps(0, 0));
    let set = Value::Quantity(quantity(1, 3, "A"));
    let mut count = 0;
    for i in 0..BITS {
        let value = current(world, &format!("b{i}"));
        if value == set {
            count |= 1 << i;
        } else if value != clear {
            panic!("`b{i}.current` reads {value:?}");
        }
    }
    count
}

/// `invoke(go, on, [])`.
fn go_on(world: &mut World) -> Result<TwinReply, SimError> {
    world.invoke(&name("go"), &name("on"), &[])
}

fn done() -> Result<TwinReply, SimError> {
    Ok(TwinReply::Done { values: Vec::new() })
}

/// One gate, `go` on from the start: the rules change in 1024 rounds at time 0 and the world is
/// built, counted down to 0. A bound one lower, or one that counts the round that changes
/// nothing, refuses it.
#[test]
fn a_start_with_as_many_changing_rounds_as_the_bound_is_settled() {
    let mut world = built(build(1, Nanos(0), true));
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(count(&mut world), 0);
    assert_eq!(
        current(&mut world, "gate1"),
        Value::Quantity(quantity(1, 3, "A"))
    );
}

/// Two gates, `go` on from the start: 1025 changing rounds at time 0, so the world is not
/// built. Without the bound it would be built at 0.
#[test]
fn a_start_with_one_changing_round_more_cannot_be_settled() {
    assert_eq!(
        build(2, Nanos(0), true),
        Err(SimError::Unsettled { at: Nanos(0) })
    );
}

/// One gate without delay: `on` makes the rules change in 1024 rounds, and it is done with the
/// count at 0.
#[test]
fn a_verb_with_as_many_changing_rounds_as_the_bound_is_done() {
    let mut world = built(build(1, Nanos(0), false));
    assert_eq!(count(&mut world), FULL);
    assert_eq!(go_on(&mut world), done());
    assert_eq!(count(&mut world), 0);
}

/// Two gates without delay: `on` makes them change in 1025 rounds. It is an error, and the
/// world is as it was: the output of `go` is off and the count is full. Without the bound `on`
/// would be done with the count at 0.
#[test]
fn a_verb_with_one_changing_round_more_changes_nothing() {
    let mut world = built(build(2, Nanos(0), false));
    let before = world.clone();
    assert_eq!(go_on(&mut world), Err(SimError::Unsettled { at: Nanos(0) }));
    assert_eq!(world, before);
    assert_eq!(
        world.invoke(&name("go"), &name("output"), &[]),
        Ok(TwinReply::Done {
            values: vec![TwinValue {
                name: name("output"),
                value: word("off"),
                origin: Origin::SetpointReadback,
            }],
        })
    );
    assert_eq!(count(&mut world), FULL);
}

/// One gate with a delay of 300 ms: `on` only starts the wait, and the activation at 300 ms
/// makes the rules change in 1024 rounds. `advance` over it is taken, with the count at 0.
#[test]
fn an_advance_with_as_many_changing_rounds_as_the_bound_is_taken() {
    let mut world = built(build(1, DELAY, false));
    assert_eq!(go_on(&mut world), done());
    assert_eq!(count(&mut world), FULL);
    assert_eq!(world.advance(Nanos(3 * P)), Ok(Nanos(3 * P)));
    assert_eq!(world.now(), Nanos(3 * P));
    assert_eq!(count(&mut world), 0);
}

/// Two gates, the first with a delay of 300 ms: the activation at 300 ms makes the rules change
/// in 1025 rounds. `advance` over it is an error at 300 ms and leaves the world as it was, the
/// clock at 0 included; advancing to just before the activation is taken. Without the bound
/// the first `advance` would be taken with the count at 0.
#[test]
fn an_advance_with_one_changing_round_more_changes_nothing() {
    let mut world = built(build(2, DELAY, false));
    assert_eq!(go_on(&mut world), done());
    let before = world.clone();
    assert_eq!(
        world.advance(Nanos(10 * P)),
        Err(SimError::Unsettled { at: DELAY })
    );
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(world, before);
    assert_eq!(world.advance(Nanos(DELAY.0 - 1)), Ok(Nanos(DELAY.0 - 1)));
    assert_eq!(count(&mut world), FULL);
}
