//! The events of a world (`docs/interfaces/hbs_sim.md` 3.1, 6.4, 8 and guarantees 9 to 13 of
//! section 9; annex B D-3.5, items 5 and 6): the bound of the queue, written here by hand, with
//! `World::new`, `invoke` and `advance` that would exceed it refused as a whole; the order of
//! the events at one instant (the instant's blocks, then the rounds, and in a round the model's
//! rules before the twins' rules); a call that cannot be settled keeps none of its events; and
//! taking events changes nothing but the taken ones.

use hbs_bench::fixtures::{rule, sim_ecu_a, sim_model};
use hbs_bench::{RuleEffect, SimModel};
use hbs_catalog::fixtures::{std_console_v1, std_supply_v1, twin_var};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinRule};
use hbs_schema::fixtures::{millis, name};
use hbs_schema::{Name, Nanos, Spanned, UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word as written_word};
use hbs_sim::{SimError, World};

use crate::support::twin_mut;
use crate::support_s2::{
    MS, advance, amount, boot_line, build, built, call, done, event, frame_123, frame_700, pending,
    read_one, roles_e, text, word, world_e,
};

/// The bound of the queue, written by hand from the constant of the crate (`event.rs`,
/// `MAX_PENDING_EVENTS`): a bound one higher or lower fails here.
const LIMIT: usize = 65_536;

fn overflow() -> SimError {
    SimError::EventOverflow { limit: LIMIT }
}

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// `emit = { role = "uart", line = "<text>" }`, `count` times.
fn lines(count: usize, text: &str) -> Vec<RuleEffect> {
    (0..count)
        .map(|_| RuleEffect::Emit {
            role: name("uart"),
            reading: name("line"),
            fields: vec![(None, written(text))],
        })
        .collect()
}

/// The world `[uart: Co]` with a model of one rule without conditions, with this delay and
/// these effects.
fn console_with(after: Nanos, effects: Vec<RuleEffect>) -> Result<World, SimError> {
    let model = sim_model(Vec::new(), vec![rule(Vec::new(), after, effects)]);
    build(
        &[(name("uart"), std_console_v1())],
        Some(&model),
        &UnitTable::product(),
    )
}

/// The console twin whose `send(text)` produces `line{text = {text}}` `bulk` times and whose
/// `send_line(text)` produces it once.
fn console_sending(bulk: usize) -> DeviceType {
    let line = || TwinEmit {
        reading: name("line"),
        fields: vec![(name("text"), TwinExpr::Param(name("text")))],
    };
    let mut console = std_console_v1();
    let twin = twin_mut(&mut console);
    twin.verbs[0].emit = (0..bulk).map(|_| line()).collect();
    twin.verbs[1].emit = vec![line()];
    console
}

/// `World::new` takes a start that produces exactly the bound and refuses one more, and the
/// refused start builds no world.
#[test]
fn a_start_over_the_bound_is_refused() {
    let world = built(console_with(Nanos(0), lines(LIMIT, "x")));
    assert_eq!(world.pending_events(), LIMIT);
    assert_eq!(
        console_with(Nanos(0), lines(LIMIT + 1, "x")).err(),
        Some(overflow())
    );
}

/// An advance whose change instant would leave one event more than the bound is refused and
/// changes nothing, the time and the waiting activation included; the bound itself is taken.
#[test]
fn an_advance_over_the_bound_is_refused_and_changes_nothing() {
    let mut taken = built(console_with(Nanos(MS), lines(LIMIT, "x")));
    advance(&mut taken, MS);
    assert_eq!(taken.pending_events(), LIMIT);

    let mut world = built(console_with(Nanos(MS), lines(LIMIT + 1, "x")));
    let before = world.clone();
    assert_eq!(world.advance(Nanos(MS)), Err(overflow()));
    assert_eq!(world, before);
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(world.pending_events(), 0);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(MS)));
}

/// A call that would leave one event more than the bound is refused and changes nothing;
/// after taking one event the same call is done. A call of many events over the bound is
/// refused whole, none of its events kept.
#[test]
fn an_invoke_over_the_bound_is_refused_and_changes_nothing() {
    let mut world = built(build(
        &[(name("uart"), console_sending(1024))],
        None,
        &UnitTable::product(),
    ));
    let send =
        |world: &mut World, member: &str| call(world, "uart", member, &[("text", text("x"))]);
    for _ in 0..63 {
        assert!(send(&mut world, "send").is_ok());
    }
    for _ in 0..1023 {
        assert!(send(&mut world, "send_line").is_ok());
    }
    assert_eq!(world.pending_events(), LIMIT - 1);
    let before = world.clone();
    assert_eq!(
        send(&mut world, "send"),
        Err(overflow()),
        "1024 events over the bound"
    );
    assert_eq!(world, before);
    done(&mut world, "uart", "send_line", &[("text", text("x"))]);
    assert_eq!(world.pending_events(), LIMIT, "the bound is taken");
    let before = world.clone();
    assert_eq!(send(&mut world, "send_line"), Err(overflow()));
    assert_eq!(world, before);
    assert_eq!(world.take_events(1).len(), 1);
    done(&mut world, "uart", "send_line", &[("text", text("x"))]);
    assert_eq!(world.pending_events(), LIMIT);
}

/// Taking events takes the oldest, at most as many as asked, and changes nothing else: what is
/// left and the rest of the world are as they were.
#[test]
fn taking_events_takes_the_oldest_and_changes_nothing_else() {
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
    done(&mut world, "ign", "close", &[]);
    advance(&mut world, 300 * MS);
    let mut untaken = world.clone();
    assert_eq!(world.take_events(0), []);
    assert_eq!(world, untaken);
    assert_eq!(world.take_events(1), [frame_700(0)]);
    assert_eq!(world.pending_events(), 2);
    assert_eq!(untaken.take_events(1), [frame_700(0)]);
    assert_eq!(world, untaken, "taking changed only the queue");
    assert_eq!(
        world.take_events(usize::MAX),
        [frame_123(100 * MS), boot_line(300 * MS)]
    );
    assert_eq!(world.take_events(5), []);
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(25, 2, "A")
    );
}

/// Section 6.4: a block and a rule's activation at one instant are one instant, and the block
/// comes first. A pulse of `ign` that opens at 300 ms keeps `M2` from becoming active at
/// 300 ms; one that opens at 301 ms does not.
#[test]
fn a_block_at_the_instant_of_an_activation_is_applied_before_the_rules() {
    let pulsed = |width_ms: u64| {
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
            &[("width", amount(i128::from(width_ms), 0, "ms"))],
        );
        advance(&mut world, 400 * MS);
        world
    };
    let mut at_once = pulsed(300);
    assert_eq!(pending(&at_once), [frame_700(0), frame_123(100 * MS)]);
    assert_eq!(
        read_one(&mut at_once, "main", "current", &[]),
        amount(0, 0, "A")
    );
    let mut after = pulsed(301);
    assert_eq!(
        pending(&after),
        [frame_700(0), frame_123(100 * MS), boot_line(300 * MS)]
    );
    assert_eq!(
        read_one(&mut after, "main", "current", &[]),
        amount(0, 0, "A")
    );
}

/// The console twin with a variable `sent`: `send_line(text)` schedules a block 100 ms later
/// that sets `sent` and produces `line{text = {text}}`; the twin's rule produces
/// `line{text = "twin"}` when `sent` holds and resets it.
fn console_with_block_and_rule() -> DeviceType {
    let mut console = std_console_v1();
    let twin = twin_mut(&mut console);
    twin.state.push(twin_var(name("sent"), Value::Bool(false)));
    twin.verbs[1].later = vec![TwinLater {
        after: TwinExpr::Literal(Value::Quantity(millis(100, 0))),
        set: vec![(name("sent"), TwinExpr::Literal(Value::Bool(true)))],
        emit: vec![TwinEmit {
            reading: name("line"),
            fields: vec![(name("text"), TwinExpr::Param(name("text")))],
        }],
    }];
    twin.rules = vec![TwinRule {
        when: vec![condition(
            "sent == true",
            &["sent"],
            compare(CompareOp::Eq, written_word("true")),
        )],
        set: vec![(name("sent"), TwinExpr::Literal(Value::Bool(false)))],
        emit: vec![TwinEmit {
            reading: name("line"),
            fields: vec![(
                name("text"),
                TwinExpr::Literal(Value::Text("twin".to_owned())),
            )],
        }],
    }];
    console
}

/// Section 6.4, the order of events: at one change instant the block's events come first, then
/// the rounds; in one round the model's rules come before the twins' rules. At 100 ms the block
/// produces "block" and sets `sent`; in the first round the model rule (waiting since 0) and the
/// twin rule become active together, and the model's "rule" comes before the twin's "twin".
#[test]
fn at_one_instant_the_block_comes_first_and_model_rules_before_twin_rules() {
    let model: SimModel = sim_model(
        Vec::new(),
        vec![rule(
            vec![condition(
                "uart.state == open",
                &["uart", "state"],
                compare(CompareOp::Eq, written_word("open")),
            )],
            Nanos(100 * MS),
            vec![RuleEffect::Emit {
                role: name("uart"),
                reading: name("line"),
                fields: vec![(None, written("rule"))],
            }],
        )],
    );
    let mut world = built(build(
        &[(name("uart"), console_with_block_and_rule())],
        Some(&model),
        &UnitTable::product(),
    ));
    done(&mut world, "uart", "send_line", &[("text", text("block"))]);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(100 * MS))
    );
    advance(&mut world, 100 * MS);
    let line = |said: &str| event("uart", "line", vec![("text", text(said))], 100 * MS);
    assert_eq!(pending(&world), [line("block"), line("rule"), line("twin")]);
}

/// The supply twin with a variable `mode` and two rules that turn it over and back while the
/// output is on: once `on` comes, the instant cannot be settled.
fn supply_flipping() -> DeviceType {
    let mut supply = std_supply_v1();
    let twin = twin_mut(&mut supply);
    twin.state.push(twin_var(name("mode"), word("a")));
    let flip = |from: &str, to: &str| TwinRule {
        when: vec![
            condition(
                "output == on",
                &["output"],
                compare(CompareOp::Eq, written_word("on")),
            ),
            condition(
                &format!("mode == {from}"),
                &["mode"],
                compare(CompareOp::Eq, written_word(from)),
            ),
        ],
        set: vec![(name("mode"), TwinExpr::Literal(word(to)))],
        emit: Vec::new(),
    };
    twin.rules = vec![flip("a", "b"), flip("b", "a")];
    supply
}

/// Annex B D-3.5, item 5, and section 6.4: twin rules settle with the model's rules and are
/// held to `Unsettled`. Rules that turn a variable over and back at one instant cannot be
/// settled; the `on` that starts them is an error, the world is as it was, and the frame `M7`
/// produced in the first round is not kept.
#[test]
fn a_call_that_cannot_be_settled_keeps_none_of_its_events() {
    let mut roles = roles_e();
    roles[0].1 = supply_flipping();
    let mut world = built(build(&roles, Some(&sim_ecu_a()), &UnitTable::product()));
    done(
        &mut world,
        "main",
        "set",
        &[
            ("voltage", amount(12, 0, "V")),
            ("limit", amount(2, 0, "A")),
        ],
    );
    let before = world.clone();
    assert_eq!(
        call(&mut world, "main", "on", &[]),
        Err(SimError::Unsettled { at: Nanos(0) })
    );
    assert_eq!(world, before);
    assert_eq!(world.pending_events(), 0);
    assert_eq!(read_one(&mut world, "main", "output", &[]), word("off"));
}

/// Guarantee 9: the world produces events whether anyone takes them or not; a world nobody
/// takes from keeps them all, in order, and the same calls give the same events.
#[test]
fn events_are_produced_whoever_listens_and_kept_in_order() {
    let run = || {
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
        for step in 0..5u64 {
            done(&mut world, "main", "on", &[]);
            advance(&mut world, step * 200 * MS + 100 * MS);
            done(&mut world, "main", "off", &[]);
            advance(&mut world, (step + 1) * 200 * MS);
        }
        world
    };
    let world = run();
    let expected: Vec<_> = (0..5u64)
        .flat_map(|step| {
            [
                frame_700(step * 200 * MS),
                frame_123(step * 200 * MS + 100 * MS),
            ]
        })
        .collect();
    assert_eq!(pending(&world), expected);
    assert_eq!(world, run());
}

/// Guarantee 10: the instant of an event is the virtual time it was produced at, also after the
/// world moved on (a host sends it with the clock `virtual`, contract 29e).
#[test]
fn an_event_keeps_the_instant_it_was_produced_at() {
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
    advance(&mut world, 7 * MS);
    done(&mut world, "main", "on", &[]);
    advance(&mut world, 5_000 * MS);
    let taken = world.take_events(usize::MAX);
    let instants: Vec<Nanos> = taken.iter().map(|event| event.at).collect();
    assert_eq!(instants, [Nanos(7 * MS), Nanos(107 * MS)]);
    let roles: Vec<&Name> = taken.iter().map(|event| &event.role).collect();
    assert_eq!(roles, [&name("bus"), &name("bus")]);
}
