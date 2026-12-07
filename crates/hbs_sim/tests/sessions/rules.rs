//! The sentences of `hbs_sim.md`, "P3-C1", "세션의 뜻": the start and its arguments, the ticks,
//! the end by itself, updates, reads, stops, the stopping verb, the virtual clock and secrets.

use std::num::NonZeroU32;

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::fixtures::{param, reading_field, rig_bus_v1, twin_var, twin_verb};
use hbs_catalog::session::{SessionField, SessionState, TwinSessionValue};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinRule, TwinTable};
use hbs_schema::fixtures::{name, unit};
use hbs_schema::{Dimension, Nanos, Origin, Spanned, UnitTable, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, number};
use hbs_sim::session::{SessionError, SessionHandle, TwinSessionReply};
use hbs_sim::{Fault, FaultAt, FaultKind, FaultPlan, SimError, TwinReply, World};

use super::{
    burst, bus_with, device_bus, field, frame_emit, millis, periodic, rate, read, refused,
    session_mut, start, started, state, stop, taken, times, twin_session_mut, two_of, update,
    updated, without_ranges, world_of,
};
use crate::support::twin_mut;
use crate::support_s2::{
    MS, advance, amount, build, built, bytes, call, done, int, path, read_one, text, value, word,
};

fn bus() -> World {
    world_of(rig_bus_v1())
}

/// `rig.bus@1` whose `periodic` and `burst` take any time.
fn free_bus() -> DeviceType {
    bus_with(|kind| {
        without_ranges(kind, "periodic");
        without_ranges(kind, "burst");
    })
}

/// A session the twin does not declare (`profile`, which the type declares) and one the type does
/// not declare are `Unsupported`; a role the world does not have is the error of `invoke`.
/// Nothing changes. Catches a start served from the type's declaration alone.
#[test]
fn a_session_the_twin_does_not_declare_is_unsupported() {
    let mut world = bus();
    let before = world.clone();
    for session in ["profile", "nothing", "send", "frame"] {
        assert_eq!(
            start(&mut world, "bus", session, &[("file", path("ramp.csv"))]),
            Ok(TwinSessionReply::Unsupported),
            "{session}"
        );
    }
    assert_eq!(
        start(&mut world, "dut", "periodic", &periodic(1, millis(10))),
        Err(SessionError::Sim(SimError::UnknownRole(name("dut"))))
    );
    assert_eq!(world, before);
}

/// The arguments of a start are looked at as a verb's, and a value outside its declared range is
/// refused; the ends of the range are inside. A refused start changes nothing, so it takes no
/// handle. Catches each check left out, and an end of the range taken as outside.
#[test]
fn a_start_whose_arguments_do_not_fit_is_refused() {
    let mut world = bus();
    let without = |left_out: &str| -> Vec<(&str, Value)> {
        periodic(1, millis(10))
            .into_iter()
            .filter(|(arg, _)| *arg != left_out)
            .collect()
    };
    let with = |arg: &'static str, value: Value| -> Vec<(&str, Value)> {
        let mut args = without(arg);
        args.push((arg, value));
        args
    };
    let mut twice = periodic(1, millis(10));
    twice.push(("id", int(1)));
    let cases = [
        ("an unknown argument", with("length", millis(1))),
        ("an argument twice", twice),
        ("no id", without("id")),
        ("no data", without("data")),
        ("no period", without("period")),
        ("an id that is a text", with("id", text("1"))),
        (
            "a period that is a voltage",
            with("period", amount(1, 0, "V")),
        ),
        ("a period without a unit", with("period", int(10))),
        (
            "a period below its range",
            with("period", amount(999, 0, "us")),
        ),
        ("a period above its range", with("period", millis(10_001))),
        ("a period of 0", with("period", millis(0))),
        ("a period below 0", with("period", millis(-10))),
    ];
    for (case, args) in cases {
        refused(&mut world, |world| {
            let answer = start(world, "bus", "periodic", &args);
            assert!(
                matches!(answer, Ok(TwinSessionReply::Rejected { .. })),
                "{case}: {answer:?}"
            );
            answer
        });
    }
    for (handle, period) in [(1, millis(1)), (2, amount(10, 0, "s"))] {
        assert_eq!(
            started(&mut world, "bus", "periodic", &periodic(1, period)),
            SessionHandle(handle)
        );
    }
}

/// A range of integers is held by number too. Catches a range that only quantities have.
#[test]
fn a_range_of_integers_is_held() {
    let mut world = world_of(bus_with(|kind| {
        session_mut(kind, "periodic").params[0].range = Some((int(0x100), int(0x1FF)));
    }));
    for id in [0xFF, 0x200] {
        refused(&mut world, |world| {
            start(world, "bus", "periodic", &periodic(id, millis(10)))
        });
    }
    for id in [0x100, 0x1FF] {
        started(&mut world, "bus", "periodic", &periodic(id, millis(10)));
    }
}

/// A parameter with a default that the call does not give is not filled in: the twin's entry
/// reads it, so the start is refused. Catches a default filled in behind the caller's back.
#[test]
fn a_default_is_not_filled_in() {
    let mut world = world_of(bus_with(|kind| {
        let id = &mut session_mut(kind, "periodic").params[0];
        id.required = false;
        id.default = Some(int(256));
    }));
    refused(&mut world, |world| {
        start(
            world,
            "bus",
            "periodic",
            &[("data", bytes(&[1])), ("period", millis(10))],
        )
    });
}

/// A period or a length that is not above 0 or not a whole number of nanoseconds of the clock is
/// refused whatever the declared range says, at a start and at an update: nothing ticks for ever
/// at one instant. Catches a zero period taken, which would not let an advance end.
#[test]
fn a_time_that_is_no_time_above_zero_is_refused() {
    let mut world = world_of(free_bus());
    let running = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    let bad = [
        millis(0),
        millis(-1),
        amount(5, 1, "ns"),
        amount(i128::MAX, 0, "h"),
        // One more than the clock holds.
        amount(18_446_744_073_709_551_616, 0, "ns"),
    ];
    for time in bad {
        refused(&mut world, |world| {
            start(world, "bus", "periodic", &periodic(1, time.clone()))
        });
        refused(&mut world, |world| {
            start(world, "bus", "burst", &burst(1, time.clone(), millis(10)))
        });
        refused(&mut world, |world| {
            start(world, "bus", "burst", &burst(1, millis(10), time.clone()))
        });
        refused(&mut world, |world| {
            update(world, running, &[("period", time.clone())])
        });
    }
    advance(&mut world, 10 * MS);
    assert_eq!(times(&mut world), [10 * MS], "the old period stands");
}

/// The shortest period the clock has ticks once a nanosecond, and one advance passes as many
/// ticks as change instants (`MAX_ACTIVATIONS`); one more is refused and changes nothing.
/// Catches ticks the bound does not count, with which an advance of seconds would take hours.
#[test]
fn the_ticks_of_one_advance_are_bounded() {
    let bound = u64::from(hbs_sim::MAX_ACTIVATIONS);
    let mut world = world_of(free_bus());
    started(
        &mut world,
        "bus",
        "periodic",
        &periodic(1, amount(1, 0, "ns")),
    );
    let before = world.clone();
    for to in [bound + 1, 10_000 * MS] {
        assert_eq!(
            world.advance(Nanos(to)),
            Err(SimError::TooManyActivations {
                at: Nanos(bound + 1)
            })
        );
        assert_eq!(world, before, "after advance({to})");
    }
    advance(&mut world, bound);
    assert_eq!(world.pending_events() as u64, bound);
}

/// A time beyond the clock's last instant is never reached: no tick, no end and no overflow; a
/// tick at the very last instant comes, and none after it. Catches a sum that wraps around.
#[test]
fn a_time_beyond_the_clock_is_never_reached() {
    let longest = || amount(i128::from(u64::MAX), 0, "ns");
    let last = u64::MAX;

    let mut late = world_of(free_bus());
    advance(&mut late, 1);
    let never = [
        started(&mut late, "bus", "periodic", &periodic(1, longest())),
        started(&mut late, "bus", "burst", &burst(1, longest(), longest())),
    ];
    assert_eq!(late.next_event_time(Nanos(last)), None);
    advance(&mut late, last);
    assert_eq!(times(&mut late), [] as [u64; 0]);
    for handle in never {
        assert_eq!(state(&late, handle), SessionState::Running);
    }

    let mut early = world_of(free_bus());
    let periodic = started(&mut early, "bus", "periodic", &periodic(1, longest()));
    let burst = started(&mut early, "bus", "burst", &burst(2, longest(), longest()));
    advance(&mut early, last);
    assert_eq!(taken(&mut early), [(last, Some(int(1)))]);
    assert_eq!(state(&early, periodic), SessionState::Running);
    assert_eq!(state(&early, burst), SessionState::Finished);
    assert_eq!(early.next_event_time(Nanos(last)), None);
}

/// The ticks come at the start plus one, two, ... periods, also of a start that is not at 0, and
/// `next_event_time` answers each. Catches a first tick at the start itself, and ticks counted
/// from 0.
#[test]
fn the_ticks_come_one_period_apart_from_the_start() {
    let mut world = bus();
    advance(&mut world, 3 * MS);
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    assert_eq!(world.pending_events(), 0, "the start itself is no tick");
    for tick in [13 * MS, 23 * MS, 33 * MS] {
        assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(tick)));
        assert_eq!(world.next_event_time(Nanos(tick - 1)), None);
        advance(&mut world, tick - 1);
        assert_eq!(times(&mut world), [] as [u64; 0]);
        advance(&mut world, tick);
        assert_eq!(times(&mut world), [tick]);
    }
    assert_eq!(
        read(&world, handle).1,
        [value("sent", int(3), Origin::Commanded)]
    );
}

/// `lasts`: the session is `finished` at its end and not before, `next_event_time` answers the
/// end, and the tick due at that very instant does not come. Catches a tick before the end at one
/// instant, an end one tick late, and an end the host is not told of.
#[test]
fn the_end_comes_before_the_tick_of_the_same_instant() {
    let mut world = bus();
    let args = burst(1, millis(5), millis(10));
    let handle = started(&mut world, "bus", "burst", &args);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(5 * MS)),
        "the one tick"
    );
    advance(&mut world, 5 * MS);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(10 * MS)),
        "the end"
    );
    advance(&mut world, 10 * MS - 1);
    assert_eq!(state(&world, handle), SessionState::Running);
    advance(&mut world, 10 * MS);
    assert_eq!(read(&world, handle), (SessionState::Finished, Vec::new()));
    assert_eq!(times(&mut world), [5 * MS]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    advance(&mut world, 1_000 * MS);
    assert_eq!(times(&mut world), [] as [u64; 0], "no tick after the end");
}

/// A length shorter than the period ends the session before any tick. Catches an end only looked
/// at when a tick comes.
#[test]
fn a_session_can_end_before_its_first_tick() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "burst", &burst(1, millis(5), millis(3)));
    advance(&mut world, 3 * MS);
    assert_eq!(state(&world, handle), SessionState::Finished);
    advance(&mut world, 100 * MS);
    assert_eq!(times(&mut world), [] as [u64; 0]);
}

/// The type of the tests of what a tick does: the state variables `a` = 1 and `b` = 2; `periodic`
/// swaps them at each tick and gives `frame{id = a, data = {data}, dlc = b}`.
fn swapping() -> DeviceType {
    bus_with(|kind| {
        let twin = twin_mut(kind);
        twin.state.push(twin_var(name("a"), int(1)));
        twin.state.push(twin_var(name("b"), int(2)));
        let var = |var: &str| TwinExpr::Var(name(var));
        let entry = twin_session_mut(kind, "periodic");
        entry.set = vec![(name("a"), var("b")), (name("b"), var("a"))];
        entry.emit = vec![TwinEmit {
            reading: name("frame"),
            fields: vec![
                (name("id"), var("a")),
                (name("data"), TwinExpr::Param(name("data"))),
                (name("dlc"), var("b")),
            ],
        }];
    })
}

/// `id` and `dlc` of every event waiting, taken.
fn pairs(world: &mut World) -> Vec<(u64, Option<Value>, Option<Value>)> {
    world
        .take_events(usize::MAX)
        .iter()
        .map(|event| (event.at.0, field(event, "id"), field(event, "dlc")))
        .collect()
}

/// A tick's `set` and `emit` are computed on the state before the tick and applied at once.
/// Catches an assignment that sees the one before it, and an event that shows the new state.
#[test]
fn a_tick_is_computed_on_the_state_before_it() {
    let mut world = world_of(swapping());
    started(&mut world, "bus", "periodic", &periodic(0, millis(10)));
    advance(&mut world, 30 * MS);
    let (one, two) = (Some(int(1)), Some(int(2)));
    assert_eq!(
        pairs(&mut world),
        [
            (10 * MS, one.clone(), two.clone()),
            (20 * MS, two.clone(), one.clone()),
            (30 * MS, one, two),
        ]
    );
}

/// The ticks of one instant come in the order the sessions were started, each on the state the
/// one before it left. Catches another order, and ticks all computed on the state before the
/// instant.
#[test]
fn the_ticks_of_one_instant_come_in_the_order_of_the_starts() {
    let mut world = world_of(swapping());
    for (data, period) in [(1, 20), (2, 10)] {
        started(
            &mut world,
            "bus",
            "periodic",
            &[
                ("id", int(0)),
                ("data", bytes(&[data])),
                ("period", millis(period)),
            ],
        );
    }
    advance(&mut world, 10 * MS);
    world.take_events(usize::MAX);
    advance(&mut world, 20 * MS);
    let seen: Vec<_> = world
        .take_events(usize::MAX)
        .iter()
        .map(|event| (event.at.0, field(event, "data"), field(event, "id")))
        .collect();
    assert_eq!(
        seen,
        [
            (20 * MS, Some(bytes(&[1])), Some(int(2))),
            (20 * MS, Some(bytes(&[2])), Some(int(1))),
        ]
    );
}

/// At one instant a verb's block comes before a tick, which sees what it set, and the rules are
/// settled after the tick, on what it set. Catches a tick before the block, and an instant not
/// settled after a tick.
#[test]
fn a_tick_comes_after_the_blocks_and_before_the_rules() {
    let mut world = world_of(bus_with(|kind| {
        let twin = twin_mut(kind);
        twin.state.push(twin_var(name("a"), int(1)));
        twin.state.push(twin_var(name("b"), int(0)));
        twin.verbs.push(hbs_catalog::TwinVerb {
            later: vec![TwinLater {
                after: TwinExpr::Literal(millis(10)),
                set: vec![(name("a"), TwinExpr::Literal(int(5)))],
                emit: vec![frame_emit(100)],
            }],
            ..twin_verb(name("dump"), Vec::new())
        });
        twin.rules.push(TwinRule {
            when: vec![condition(
                "b == 5",
                &["b"],
                compare(CompareOp::Eq, number("5", 5, 0)),
            )],
            set: Vec::new(),
            emit: vec![frame_emit(300)],
        });
        let entry = twin_session_mut(kind, "periodic");
        entry.set = vec![(name("b"), TwinExpr::Var(name("a")))];
        entry.emit = vec![frame_emit(200)];
    }));
    started(&mut world, "bus", "periodic", &periodic(0, millis(10)));
    done(&mut world, "bus", "dump", &[]);
    advance(&mut world, 10 * MS);
    let at = 10 * MS;
    assert_eq!(
        taken(&mut world),
        [
            (at, Some(int(100))),
            (at, Some(int(200))),
            (at, Some(int(300))),
        ]
    );
}

/// At one instant the model's answer comes before a tick, which sees what the answer put into a
/// table. Catches a tick before the answer.
#[test]
fn a_tick_comes_after_the_answers() {
    let kind = bus_with(|kind| {
        let twin = twin_mut(kind);
        twin.tables.push(TwinTable {
            name: name("answered"),
            key: ValueType::Int,
            value: ValueType::Int,
        });
        twin.verbs.push(twin_verb(name("dump"), Vec::new()));
        let entry = twin_session_mut(kind, "periodic");
        entry.emit[0].fields = vec![(
            name("id"),
            TwinExpr::Lookup {
                table: name("answered"),
                key: Box::new(TwinExpr::Literal(int(1))),
            },
        )];
    });
    let written = |text: &str| Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    };
    // `dump` is answered 10 ms later: `answered[1]` is 200, and a frame with the id 100.
    let model = sim_model(
        Vec::new(),
        vec![rule(
            Vec::new(),
            Nanos(10 * MS),
            vec![
                RuleEffect::On {
                    role: name("bus"),
                    verb: name("dump"),
                    args: Vec::new(),
                },
                RuleEffect::Put {
                    role: name("bus"),
                    table: name("answered"),
                    key: written("1"),
                    value: written("200"),
                },
                RuleEffect::Emit {
                    role: name("bus"),
                    reading: name("frame"),
                    fields: vec![(Some(name("id")), written("100"))],
                },
            ],
        )],
    );
    let mut world = built(build(
        &[(name("bus"), kind)],
        Some(&model),
        &UnitTable::product(),
    ));
    started(&mut world, "bus", "periodic", &periodic(0, millis(10)));
    done(&mut world, "bus", "dump", &[]);
    advance(&mut world, 10 * MS);
    let at = 10 * MS;
    assert_eq!(
        taken(&mut world),
        [(at, Some(int(100))), (at, Some(int(200)))]
    );
}

/// An advance that would leave more events than the queue takes is refused, and nothing of its
/// tick stays: neither its count, its next time nor its item of an aggregate. After a host takes
/// events the same tick comes. Catches a tick half applied, or lost.
#[test]
fn a_tick_that_overflows_the_events_leaves_nothing() {
    const LIMIT: usize = 65_536;
    let mut world = world_of(bus_with(|kind| {
        without_ranges(kind, "periodic");
        twin_session_mut(kind, "periodic").emit = (0..8).map(frame_emit).collect();
    }));
    let handle = started(
        &mut world,
        "bus",
        "periodic",
        &periodic(0, amount(1, 0, "us")),
    );
    let full = 8_192 * 1_000;
    advance(&mut world, full);
    assert_eq!(world.pending_events(), LIMIT);
    let before = world.clone();
    let counted = rate(&world, &[("window", millis(10))]);
    let tick = Nanos(full + 1_000);
    assert_eq!(
        world.advance(tick),
        Err(SimError::EventOverflow { limit: LIMIT })
    );
    assert_eq!(world, before);
    assert_eq!(rate(&world, &[("window", millis(10))]), counted);
    assert_eq!(
        read(&world, handle).1,
        [value("sent", int(8_192), Origin::Commanded)]
    );
    assert_eq!(world.take_events(8).len(), 8);
    assert_eq!(world.advance(tick), Ok(tick));
    assert_eq!(world.pending_events(), LIMIT);
    assert_eq!(
        read(&world, handle).1,
        [value("sent", int(8_193), Origin::Commanded)]
    );
}

/// An update gives the values the ticks after it use; the tick before it used the old ones.
/// Catches an update kept for a later tick, and one that changes an argument not named.
#[test]
fn an_update_is_used_from_the_next_tick_on() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    advance(&mut world, 10 * MS);
    updated(&mut world, handle, &[("data", bytes(&[2]))]);
    advance(&mut world, 30 * MS);
    let seen: Vec<_> = world
        .take_events(usize::MAX)
        .iter()
        .map(|event| (event.at.0, field(event, "data"), field(event, "id")))
        .collect();
    let id = Some(int(1));
    assert_eq!(
        seen,
        [
            (10 * MS, Some(bytes(&[1])), id.clone()),
            (20 * MS, Some(bytes(&[2])), id.clone()),
            (30 * MS, Some(bytes(&[2])), id),
        ]
    );
}

/// The times of the ticks up to `until` of a session started at 0 with the period `first`, whose
/// period is changed at each `(at, period)`.
fn ticks_with(first: Value, changes: &[(u64, Value)], until: u64) -> Vec<u64> {
    let mut world = bus();
    let handle = started(&mut world, "bus", "periodic", &periodic(1, first));
    for (at, period) in changes {
        advance(&mut world, *at);
        updated(&mut world, handle, &[("period", period.clone())]);
    }
    advance(&mut world, until);
    times(&mut world)
}

/// Another period moves the next tick to the last tick, or the start before the first one, plus
/// that period; when that is not after now, to now plus it. Catches a next tick left where it was,
/// one counted from the update always, one counted from the start when a tick came, and the bound
/// of "not after now" one off.
#[test]
fn another_period_moves_the_next_tick() {
    let ms = |times: &[u64]| times.iter().map(|time| time * MS).collect::<Vec<_>>();
    // Before any tick, from the start: 30 is after 25.
    assert_eq!(
        ticks_with(millis(100), &[(25 * MS, millis(30))], 60 * MS),
        ms(&[30, 60])
    );
    // Before any tick, 20 is before 25: from now.
    assert_eq!(
        ticks_with(millis(100), &[(25 * MS, millis(20))], 70 * MS),
        ms(&[45, 65])
    );
    // Exactly now: from now.
    assert_eq!(
        ticks_with(millis(100), &[(20 * MS, millis(20))], 60 * MS),
        ms(&[40, 60])
    );
    // After the tick at 20, from it: longer, and shorter but after now.
    assert_eq!(
        ticks_with(millis(10), &[(25 * MS, millis(50))], 120 * MS),
        ms(&[10, 20, 70, 120])
    );
    assert_eq!(
        ticks_with(millis(20), &[(25 * MS, millis(8))], 40 * MS),
        ms(&[20, 28, 36])
    );
    // After the tick at 20, before now: from now.
    assert_eq!(
        ticks_with(millis(20), &[(35 * MS, millis(8))], 52 * MS),
        ms(&[20, 43, 51])
    );
    // At the instant of a tick, which has come.
    assert_eq!(
        ticks_with(millis(20), &[(20 * MS, millis(8))], 40 * MS),
        ms(&[20, 28, 36])
    );
}

/// The same period again, in whatever unit, is no change, so the next tick stays where it is.
/// Catches an update that starts the period anew.
#[test]
fn the_same_period_moves_no_tick() {
    assert_eq!(
        ticks_with(
            millis(100),
            &[
                (50 * MS, millis(20)),
                (60 * MS, amount(20_000, 0, "us")),
                (65 * MS, amount(2, 2, "s")),
            ],
            95 * MS
        ),
        [70 * MS, 90 * MS]
    );
}

/// An update that names an argument the session does not update, or whose arguments do not fit,
/// changes nothing, also not by the arguments that fit: in name, in type and in range. Catches the
/// arguments taken one by one.
#[test]
fn an_update_that_does_not_fit_changes_nothing() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    advance(&mut world, 5 * MS);
    let data = || ("data", bytes(&[9]));
    for args in [
        vec![data(), ("id", int(2))],
        vec![data(), ("length", millis(1))],
        vec![data(), ("nothing", int(1))],
        vec![data(), data()],
        vec![data(), ("period", int(1))],
        vec![data(), ("period", millis(0))],
        vec![data(), ("period", amount(999, 0, "us"))],
        vec![("period", millis(10_001)), data()],
    ] {
        refused(&mut world, |world| update(world, handle, &args));
    }
    advance(&mut world, 10 * MS);
    let events = world.take_events(usize::MAX);
    assert_eq!(field(&events[0], "data"), Some(bytes(&[1])));
}

/// An update is held to the declared range as a start is, so the simulation is no laxer than the
/// guard of a bench: a value outside is refused and the old period stands, and the ends of the
/// range are inside. Catches a range only a start is held to, and an end taken as outside.
#[test]
fn an_update_is_held_to_the_declared_range() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    for outside in [
        amount(999, 0, "us"),
        amount(1, 0, "ns"),
        millis(10_001),
        amount(1, 0, "h"),
    ] {
        refused(&mut world, |world| {
            update(world, handle, &[("period", outside)])
        });
    }
    advance(&mut world, 10 * MS);
    assert_eq!(times(&mut world), [10 * MS], "the old period stands");
    updated(&mut world, handle, &[("period", millis(1))]);
    advance(&mut world, 12 * MS);
    assert_eq!(times(&mut world), [11 * MS, 12 * MS]);
    updated(&mut world, handle, &[("period", amount(10, 0, "s"))]);
    assert_eq!(
        world.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(10_012 * MS))
    );
}

/// A value that cannot be compared with its declared range, too large for the base unit or with too
/// many digits, is refused at a start and at an update, and is no error. Catches the error of the
/// comparison given as the answer, and such a value taken as inside.
#[test]
fn a_value_that_cannot_be_compared_with_its_range_is_refused() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    for period in [
        amount(i128::MAX, 0, "h"),
        amount(i128::MIN, 0, "h"),
        // Five milliseconds and a part of them no decimal of the base unit holds.
        amount(5 * 10_i128.pow(30) + 1, 30, "ms"),
    ] {
        refused(&mut world, |world| {
            start(world, "bus", "periodic", &periodic(1, period.clone()))
        });
        refused(&mut world, |world| {
            update(world, handle, &[("period", period.clone())])
        });
    }
    advance(&mut world, 10 * MS);
    assert_eq!(times(&mut world), [10 * MS], "the old period stands");

    // An argument that is no time, which nothing else looks at.
    let mut world = world_of(bus_with(|kind| {
        let session = session_mut(kind, "periodic");
        session.params.push(hbs_catalog::Param {
            range: Some((amount(0, 0, "V"), amount(5, 0, "V"))),
            ..param(
                name("level"),
                ValueType::Quantity(Dimension::Voltage),
                false,
            )
        });
        session.update.push(name("level"));
    }));
    let with = |level: Value| {
        let mut args = periodic(1, millis(10));
        args.push(("level", level));
        args
    };
    let handle = started(&mut world, "bus", "periodic", &with(amount(5, 0, "V")));
    let huge = amount(i128::MAX, 0, "kV");
    refused(&mut world, |world| {
        start(world, "bus", "periodic", &with(huge.clone()))
    });
    refused(&mut world, |world| {
        update(world, handle, &[("level", huge)])
    });
}

/// An update of the time a session lasts is refused, for it has no meaning for the end, and the
/// session ends when it said; another argument of such a session is updated.
/// Catches an update answered as taken that the end does not follow.
#[test]
fn an_update_of_the_time_a_session_lasts_is_refused() {
    let mut world = world_of(bus_with(|kind| {
        session_mut(kind, "burst").update = vec![name("length"), name("period")];
    }));
    let handle = started(&mut world, "bus", "burst", &burst(1, millis(5), millis(12)));
    refused(&mut world, |world| {
        update(world, handle, &[("length", millis(50))])
    });
    updated(&mut world, handle, &[("period", millis(4))]);
    advance(&mut world, 100 * MS);
    assert_eq!(times(&mut world), [4 * MS, 8 * MS]);
    assert_eq!(state(&world, handle), SessionState::Finished);
}

/// Only a session that runs is updated: a finished one, a stopped one and a handle no start gave
/// are refused. Catches an ended session that ticks again.
#[test]
fn only_a_running_session_is_updated() {
    let mut world = world_of(bus_with(|kind| {
        session_mut(kind, "burst").update = vec![name("period")];
    }));
    let finished = started(&mut world, "bus", "burst", &burst(1, millis(5), millis(10)));
    let stopped = started(&mut world, "bus", "periodic", &periodic(1, millis(5)));
    assert_eq!(stop(&mut world, stopped), SessionState::Stopped);
    advance(&mut world, 10 * MS);
    world.take_events(usize::MAX);
    for handle in [
        finished,
        stopped,
        SessionHandle(0),
        SessionHandle(3),
        SessionHandle(u32::MAX),
    ] {
        refused(&mut world, |world| {
            update(world, handle, &[("period", millis(1))])
        });
        refused(&mut world, |world| update(world, handle, &[]));
    }
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
}

/// `max_live` counts the running sessions of one declaration in one role: not those of another
/// declaration or another role, and not those that were stopped or finished. Catches each of them
/// counted, and a bound one off.
#[test]
fn max_live_counts_the_running_sessions_of_the_declaration() {
    let mut world = two_of(&rig_bus_v1());
    let args = burst(1, millis(5), millis(20));
    let first = started(&mut world, "bus", "burst", &args);
    started(&mut world, "bus", "periodic", &periodic(1, millis(5)));
    let second = started(&mut world, "bus", "burst", &args);
    refused(&mut world, |world| start(world, "bus", "burst", &args));
    started(&mut world, "aux", "burst", &args);
    started(&mut world, "aux", "burst", &args);
    refused(&mut world, |world| start(world, "aux", "burst", &args));

    assert_eq!(stop(&mut world, first), SessionState::Stopped);
    let third = started(&mut world, "bus", "burst", &args);
    refused(&mut world, |world| start(world, "bus", "burst", &args));
    advance(&mut world, 20 * MS);
    assert_eq!(state(&world, second), SessionState::Finished);
    assert_eq!(state(&world, third), SessionState::Finished);
    started(&mut world, "bus", "burst", &args);
    started(&mut world, "bus", "burst", &args);
    refused(&mut world, |world| start(world, "bus", "burst", &args));
}

/// The handles are 1, 2, 3, ... over all roles and declarations; a refused start takes none and
/// an ended session gives none back. Catches a handle used again, which would make a stop or an
/// update reach another session.
#[test]
fn a_handle_is_never_given_again() {
    let mut world = two_of(&rig_bus_v1());
    let args = burst(1, millis(5), millis(10));
    assert_eq!(started(&mut world, "bus", "burst", &args), SessionHandle(1));
    assert_eq!(
        started(&mut world, "aux", "periodic", &periodic(1, millis(5))),
        SessionHandle(2)
    );
    assert_eq!(started(&mut world, "bus", "burst", &args), SessionHandle(3));
    refused(&mut world, |world| start(world, "bus", "burst", &args));
    assert_eq!(stop(&mut world, SessionHandle(2)), SessionState::Stopped);
    assert_eq!(stop(&mut world, SessionHandle(3)), SessionState::Stopped);
    advance(&mut world, 10 * MS);
    assert_eq!(
        started(&mut world, "aux", "periodic", &periodic(1, millis(5))),
        SessionHandle(4)
    );
    let states: Vec<_> = (1..=4)
        .map(|handle| state(&world, SessionHandle(handle)))
        .collect();
    assert_eq!(
        states,
        [
            SessionState::Finished,
            SessionState::Stopped,
            SessionState::Stopped,
            SessionState::Running
        ]
    );
}

/// A stop ends the ticks of that session and of no other, answers what the session is from then
/// on, and does not undo an end: a finished session stays finished. A handle no start gave is
/// refused, read or stopped. Catches a stopped session that still gives events or fields, and a
/// finished one called stopped.
#[test]
fn a_stop_ends_the_ticks_and_undoes_no_end() {
    let mut world = bus();
    let ends = started(&mut world, "bus", "burst", &burst(1, millis(5), millis(10)));
    let stops = started(&mut world, "bus", "periodic", &periodic(2, millis(10)));
    let stays = started(&mut world, "bus", "periodic", &periodic(3, millis(10)));
    advance(&mut world, 15 * MS);
    world.take_events(usize::MAX);
    assert_eq!(stop(&mut world, stops), SessionState::Stopped);
    assert_eq!(stop(&mut world, ends), SessionState::Finished);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(20 * MS)));
    advance(&mut world, 40 * MS);
    assert_eq!(
        taken(&mut world),
        [20, 30, 40].map(|at| (at * MS, Some(int(3))))
    );
    for _ in 0..2 {
        assert_eq!(stop(&mut world, stops), SessionState::Stopped);
        assert_eq!(stop(&mut world, ends), SessionState::Finished);
        assert_eq!(read(&world, stops), (SessionState::Stopped, Vec::new()));
        assert_eq!(read(&world, ends), (SessionState::Finished, Vec::new()));
    }
    assert_eq!(state(&world, stays), SessionState::Running);
    for handle in [SessionHandle(0), SessionHandle(4), SessionHandle(u32::MAX)] {
        refused(&mut world, |world| world.session_stop(handle));
        refused(&mut world, |world| world.session_read(handle));
    }
}

/// The stopping verb of a session the device keeps going stops every running session of it in its
/// role, with the rest of what the verb does, and no other: not in another role, not of another
/// declaration, and not one that finished. Catches a device session that goes on after the verb
/// the safe sequence sends.
#[test]
fn the_stopping_verb_stops_the_sessions_the_device_keeps_going() {
    let mut world = two_of(&device_bus());
    let file = [("file", path("ramp.csv"))];
    let ended = started(&mut world, "bus", "profile", &file);
    advance(&mut world, 95 * MS);
    let first = started(&mut world, "bus", "profile", &file);
    let second = started(&mut world, "bus", "profile", &file);
    let other_role = started(&mut world, "aux", "profile", &file);
    let other_session = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    advance(&mut world, 100 * MS);
    world.take_events(usize::MAX);

    done(&mut world, "bus", "bus_off", &[]);
    assert_eq!(state(&world, first), SessionState::Running, "another verb");
    done(&mut world, "bus", "replay_abort", &[]);
    assert_eq!(read_one(&mut world, "bus", "state", &[]), word("off"));
    let states = [ended, first, second, other_role, other_session].map(|it| state(&world, it));
    assert_eq!(
        states,
        [
            SessionState::Finished,
            SessionState::Stopped,
            SessionState::Stopped,
            SessionState::Running,
            SessionState::Running
        ]
    );
    advance(&mut world, 105 * MS);
    let roles: Vec<_> = world
        .take_events(usize::MAX)
        .iter()
        .map(|event| (event.role.as_str().to_owned(), field(event, "id")))
        .collect();
    assert_eq!(
        roles,
        [
            ("aux".to_owned(), Some(int(7))),
            ("bus".to_owned(), Some(int(1)))
        ]
    );
}

/// A verb that is not carried out stops nothing: a call the arguments of which do not fit, and one
/// the fault plan refuses. Catches a session called stopped by a verb that never reached it.
#[test]
fn a_refused_stopping_verb_stops_nothing() {
    let file = [("file", path("ramp.csv"))];
    let plan = FaultPlan {
        faults: vec![Fault {
            at: FaultAt {
                role: name("bus"),
                member: name("replay_abort"),
                occurrence: NonZeroU32::new(2).expect("above 0"),
            },
            kind: FaultKind::Reject {
                detail: "fault plan: not now".to_owned(),
            },
        }],
    };
    let mut world = world_of(device_bus())
        .with_faults(plan)
        .expect("a plan that fits");
    let handle = started(&mut world, "bus", "profile", &file);
    let answer = call(&mut world, "bus", "replay_abort", &[("id", int(1))]);
    assert!(
        matches!(answer, Ok(TwinReply::Rejected { .. })),
        "{answer:?}"
    );
    let answer = call(&mut world, "bus", "replay_abort", &[]);
    assert!(
        matches!(answer, Ok(TwinReply::Refused { .. })),
        "{answer:?}"
    );
    assert_eq!(state(&world, handle), SessionState::Running);
    done(&mut world, "bus", "replay_abort", &[]);
    assert_eq!(state(&world, handle), SessionState::Stopped);
}

/// A session runs on the virtual clock: while the clock stands, no call brings a tick or the end,
/// however often it is made, and a read changes nothing. Catches a tick brought by a call.
#[test]
fn a_session_stands_while_the_clock_stands() {
    let mut world = bus();
    let handle = started(&mut world, "bus", "burst", &burst(1, millis(1), millis(5)));
    let before = world.clone();
    for _ in 0..10 {
        assert_eq!(state(&world, handle), SessionState::Running);
        assert_eq!(world.advance(Nanos(0)), Ok(Nanos(0)));
    }
    assert_eq!(world, before);
    for id in 0..10 {
        done(
            &mut world,
            "bus",
            "send",
            &[("id", int(id)), ("data", bytes(&[]))],
        );
    }
    assert_eq!(times(&mut world), [0; 10], "only what the verb sends");
    assert_eq!(state(&world, handle), SessionState::Running);
}

/// The fields of a running session are in the order the session declares them, each in its unit
/// with the origin it declares, as the world and the session's arguments stand; a field with no
/// value (a table without the key) is not given. Catches the order of the twin's entry, a value in
/// the argument's unit, the origin of another field, an old argument, and a made-up 0.
#[test]
fn the_fields_are_those_of_the_moment_in_declared_order() {
    let mut world = world_of(bus_with(|kind| {
        let field = |field: &str, value_type, symbol: Option<&str>, origin| SessionField {
            field: hbs_catalog::ReadingField {
                unit: symbol.map(unit),
                ..reading_field(name(field), value_type)
            },
            origin,
        };
        session_mut(kind, "periodic").fields.extend([
            field(
                "every",
                ValueType::Quantity(Dimension::Duration),
                Some("s"),
                Origin::Acknowledged,
            ),
            field("seen", ValueType::Int, None, Origin::Measured),
        ]);
        twin_mut(kind).tables.push(TwinTable {
            name: name("marks"),
            key: ValueType::Int,
            value: ValueType::Int,
        });
        let twin = twin_mut(kind);
        twin.verbs.push(hbs_catalog::TwinVerb {
            put: vec![hbs_catalog::TwinPut {
                table: name("marks"),
                key: TwinExpr::Literal(int(1)),
                value: TwinExpr::Literal(int(0)),
            }],
            ..twin_verb(name("dump"), Vec::new())
        });
        twin_session_mut(kind, "periodic").fields = vec![
            (
                name("seen"),
                TwinSessionValue::Expr(TwinExpr::Lookup {
                    table: name("marks"),
                    key: Box::new(TwinExpr::Param(name("id"))),
                }),
            ),
            (
                name("every"),
                TwinSessionValue::Expr(TwinExpr::Param(name("period"))),
            ),
            (name("sent"), TwinSessionValue::Ticks),
        ];
    }));
    let sent = |count| value("sent", int(count), Origin::Commanded);
    let every =
        |mantissa, scale| value("every", amount(mantissa, scale, "s"), Origin::Acknowledged);
    let answer = start(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    assert_eq!(
        answer,
        Ok(TwinSessionReply::Done {
            handle: SessionHandle(1),
            state: SessionState::Running,
            values: vec![sent(0), every(1, 2)],
        })
    );
    done(&mut world, "bus", "dump", &[]);
    advance(&mut world, 10 * MS);
    let seen = value("seen", int(0), Origin::Measured);
    assert_eq!(
        update(&mut world, SessionHandle(1), &[("period", millis(20))]),
        Ok(TwinSessionReply::Done {
            handle: SessionHandle(1),
            state: SessionState::Running,
            values: vec![sent(1), every(2, 2), seen.clone()],
        })
    );
    assert_eq!(
        read(&world, SessionHandle(1)),
        (SessionState::Running, vec![sent(1), every(2, 2), seen])
    );
}

/// The twin looks at whether a secret argument is given and not at its value: any value is taken,
/// none is kept in the world, and a start without it is refused. Catches a secret held against a
/// type it has no value of, and one that a copy or a print of the world would show.
#[test]
fn a_secret_is_only_looked_at_for_being_there() {
    let mut world = world_of(bus_with(|kind| {
        let session = session_mut(kind, "periodic");
        session
            .params
            .push(param(name("key"), ValueType::Secret, true));
        session.update.push(name("key"));
    }));
    refused(&mut world, |world| {
        start(world, "bus", "periodic", &periodic(1, millis(10)))
    });
    let mut first = None;
    for secret in [text("EXAMPLE-KEY-0001"), word("marker"), int(424_242)] {
        let mut args = periodic(1, millis(10));
        args.push(("key", secret.clone()));
        let handle = started(&mut world, "bus", "periodic", &args);
        first = first.or(Some(handle));
        updated(&mut world, handle, &[("key", secret)]);
    }
    let printed = format!("{world:?}");
    for shown in ["EXAMPLE-KEY-0001", "marker", "424242"] {
        assert!(!printed.contains(shown), "{shown}");
    }
    assert!(first.is_some());
}

/// A verb's secret argument is held the same way: any value is taken, and a call without it is
/// refused. Catches a verb that no call with a secret can reach.
#[test]
fn a_secret_of_a_verb_is_only_looked_at_for_being_there() {
    let mut world = world_of(bus_with(|kind| {
        twin_mut(kind).verbs.push(twin_verb(
            name("unlock"),
            vec![(name("state"), TwinExpr::Literal(word("off")))],
        ));
    }));
    let before = world.clone();
    assert!(matches!(
        call(&mut world, "bus", "unlock", &[]),
        Ok(TwinReply::Rejected { .. })
    ));
    assert_eq!(world, before);
    for secret in [text(""), word("marker")] {
        done(&mut world, "bus", "unlock", &[("key", secret)]);
    }
    assert_eq!(read_one(&mut world, "bus", "state", &[]), word("off"));
}

/// A field whose word is outside its list has no answer: the start is the error of a reading of
/// such a word, and no session was started. Catches a session that runs after its start failed.
#[test]
fn a_start_that_fails_starts_nothing() {
    let mut world = world_of(bus_with(|kind| {
        session_mut(kind, "periodic").fields.push(SessionField {
            field: reading_field(name("mode"), ValueType::Enum(vec![name("idle")])),
            origin: Origin::Measured,
        });
        twin_session_mut(kind, "periodic").fields.push((
            name("mode"),
            TwinSessionValue::Expr(TwinExpr::Var(name("state"))),
        ));
    }));
    let before = world.clone();
    assert_eq!(
        start(&mut world, "bus", "periodic", &periodic(1, millis(10))),
        Err(SessionError::Sim(SimError::Mismatch {
            role: name("bus"),
            name: name("mode")
        }))
    );
    assert_eq!(world, before);
}
