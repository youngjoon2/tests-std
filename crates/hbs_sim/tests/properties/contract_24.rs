//! Property tests of the world of contract 24 (`docs/interfaces/hbs_sim.md` 14.1; guarantees 2,
//! 4, 5, 7, 9 and 13 of section 9; annex C 3.5.2): the world `E` (the five std twins and the
//! example model) under calls of every std twin, advances and takes of events, mixed at
//! random. They run with `failure_persistence: None`.
//!
//! - the same calls give the same answers, events and worlds;
//! - advancing in two steps gives the world, events included, of one advance;
//! - a reading, `Unsupported`, `Rejected`, `OutsideRating` and every error leave the world as
//!   it was, and so do `next_event_time`, `pending_events` and `opened`; taking events takes
//!   the oldest and changes nothing else;
//! - `next_event_time` is the next change instant: an advance before it changes no answer,
//!   and the advance to it applies the change there;
//! - no call, with any arguments, makes the world panic.

use hbs_bench::fixtures::sim_ecu_a;
use hbs_schema::fixtures::name;
use hbs_schema::{Name, Nanos, UnitTable, Value};
use hbs_sim::{SimError, TwinEvent, TwinReply, World};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;

use crate::support_s2::{MS, addr, amount, build, bytes, int, path, roles_e, text, word};

/// One call of the world `E`.
#[derive(Clone, Debug)]
enum Call {
    /// `invoke(role, member, args)`.
    Member {
        role: &'static str,
        member: &'static str,
        args: Vec<(&'static str, Value)>,
    },
    /// An advance this many nanoseconds forward.
    Advance(u64),
    /// `take_events(n)`.
    Take(usize),
}

/// What a call answered.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    Reply(TwinReply),
    Time(Nanos),
    Events(Vec<TwinEvent>),
}

/// The verbs of the five std types: a call of one of them may change the world when done.
const VERBS: [&str; 33] = [
    "set",
    "on",
    "off",
    "set_ovp",
    "set_ocp",
    "clear_trip",
    "arm",
    "kick",
    "sense",
    "ramp",
    "close",
    "open",
    "pulse",
    "connect",
    "disconnect",
    "reset",
    "halt",
    "go",
    "step",
    "wait_halt",
    "write8",
    "write16",
    "write32",
    "write64",
    "write_reg",
    "break_set",
    "break_clear",
    "load",
    "run",
    "power_on",
    "power_off",
    "send",
    "bus_off",
];

fn member(role: &'static str, member: &'static str, args: Vec<(&'static str, Value)>) -> Call {
    Call::Member { role, member, args }
}

/// The calls the scenarios S1 to S3 and the tables make, with values at and around their
/// bounds.
fn table_call() -> impl Strategy<Value = Call> {
    let voltage = select(vec![
        amount(5, 0, "V"),
        amount(9, 0, "V"),
        amount(12, 0, "V"),
        amount(30, 0, "V"),
        amount(31, 0, "V"),
    ]);
    let current = select(vec![
        amount(100, 0, "mA"),
        amount(5, 0, "A"),
        amount(6, 0, "A"),
    ]);
    let width = select(vec![
        amount(0, 0, "s"),
        amount(1, 0, "ns"),
        amount(50, 0, "ms"),
        amount(300, 0, "ms"),
    ]);
    let mode = select(vec![word("halt"), word("run"), word("stop")]);
    let at = select(vec![addr(0x1FFF_0000), addr(0x2000_0000)]);
    let symbol = select(vec![text("boot_state"), text("never")]);
    prop_oneof![
        voltage.prop_map(|voltage| member(
            "main",
            "set",
            vec![("voltage", voltage), ("limit", amount(2, 0, "A"))]
        )),
        current.prop_map(|current| member("main", "set_ocp", vec![("current", current)])),
        select(vec!["on", "off", "clear_trip"]).prop_map(|verb| member("main", verb, Vec::new())),
        select(vec!["close", "open"]).prop_map(|verb| member("ign", verb, Vec::new())),
        width.prop_map(|width| member("ign", "pulse", vec![("width", width)])),
        select(vec!["connect", "go", "halt", "disconnect"]).prop_map(|verb| member(
            "probe",
            verb,
            Vec::new()
        )),
        mode.prop_map(|mode| member("probe", "reset", vec![("mode", mode)])),
        Just(member(
            "probe",
            "load",
            vec![("image", path("app.elf")), ("verify", Value::Bool(true))]
        )),
        Just(member("uart", "close", Vec::new())),
        Just(member("bus", "bus_off", Vec::new())),
        Just(member(
            "bus",
            "send",
            vec![("id", int(0x123)), ("data", bytes(&[1]))]
        )),
        select(vec!["voltage", "current", "setpoint", "output"]).prop_map(|reading| member(
            "main",
            reading,
            Vec::new()
        )),
        select(vec!["ign", "uart", "bus", "probe"]).prop_map(|role| member(
            role,
            "state",
            Vec::new()
        )),
        at.prop_map(|at| member(
            "probe",
            "read32",
            vec![("addr", at), ("mask", int(0xFFFF_FFFF))]
        )),
        symbol.prop_map(|symbol| member("probe", "var", vec![("name", symbol)])),
    ]
}

/// A step of the clock: the delays of the example model and of a pulse, and anything up to 1 s.
fn step() -> impl Strategy<Value = u64> {
    prop_oneof![
        Just(0u64),
        Just(1u64),
        Just(50 * MS),
        Just(100 * MS),
        Just(300 * MS - 1),
        Just(300 * MS),
        Just(400 * MS),
        0..=1_000 * MS,
    ]
}

fn any_call() -> impl Strategy<Value = Call> {
    prop_oneof![
        6 => table_call(),
        3 => step().prop_map(Call::Advance),
        1 => (0usize..4).prop_map(Call::Take),
    ]
}

/// Any member of any role with any arguments, of the value kinds contract 24 calls with.
fn raw_call() -> impl Strategy<Value = Call> {
    let role = select(vec!["main", "ign", "probe", "uart", "bus", "aux"]);
    let members = select(vec![
        "set", "on", "set_ocp", "pulse", "reset", "load", "read32", "var", "reg", "halted", "line",
        "frame", "number", "send", "write32", "state", "trip", "image",
    ]);
    let arg_names = select(vec![
        "voltage", "limit", "current", "width", "mode", "image", "verify", "addr", "mask", "name",
        "id", "data", "text", "value",
    ]);
    let values = select(vec![
        amount(12, 0, "V"),
        amount(-1, 0, "A"),
        amount(50, 0, "ms"),
        amount(1, 0, "s"),
        word("halt"),
        word("on"),
        int(0),
        int(-1),
        int(i128::MAX),
        addr(0),
        addr(u64::MAX),
        text("boot_state"),
        bytes(&[]),
        path("app.elf"),
        Value::Bool(true),
        Value::Role(name("main")),
    ]);
    prop_oneof![
        4 => (role, members, vec((arg_names, values), 0..4))
            .prop_map(|(role, member, args)| Call::Member { role, member, args }),
        2 => table_call(),
        2 => step().prop_map(Call::Advance),
        1 => (0usize..4).prop_map(Call::Take),
    ]
}

fn world_e() -> Result<World, TestCaseError> {
    build(&roles_e(), Some(&sim_ecu_a()), &UnitTable::product())
        .map_err(|error| TestCaseError::fail(format!("the world E cannot be built: {error:?}")))
}

fn run(world: &mut World, call: &Call) -> Result<Answer, SimError> {
    match call {
        Call::Member { role, member, args } => {
            let args: Vec<(Name, Value)> = args
                .iter()
                .map(|(arg, value)| (name(arg), value.clone()))
                .collect();
            world
                .invoke(&name(role), &name(member), &args)
                .map(Answer::Reply)
        }
        Call::Advance(step) => {
            let to = world.now().0.saturating_add(*step);
            world.advance(Nanos(to)).map(Answer::Time)
        }
        Call::Take(count) => Ok(Answer::Events(world.take_events(*count))),
    }
}

/// Runs a call and checks what holds for every answer (guarantees 5 and 13): a reading,
/// `Unsupported`, `Rejected`, `OutsideRating` and every error leave the world as it was; a
/// take takes the oldest events and changes nothing else; an advance answers its time; the
/// questions that only look change nothing.
fn run_any(world: &mut World, call: &Call) -> Result<Result<Answer, SimError>, TestCaseError> {
    let before = world.clone();
    let looked = world.clone();
    let _ = looked.next_event_time(Nanos(u64::MAX));
    let _ = looked.pending_events();
    for role in ["main", "ign", "probe", "uart", "bus", "aux"] {
        let _ = looked.opened(&name(role));
    }
    prop_assert_eq!(&looked, &before, "a question changed the world");
    let answer = run(world, call);
    match (call, &answer) {
        (Call::Member { member, .. }, Ok(Answer::Reply(TwinReply::Done { .. })))
            if VERBS.contains(member) => {}
        (Call::Advance(_), Ok(Answer::Time(to))) => prop_assert_eq!(world.now(), *to),
        (Call::Take(count), Ok(Answer::Events(taken))) => {
            let mut expected = before.clone();
            let oldest = expected.take_events(*count);
            prop_assert_eq!(taken, &oldest);
            prop_assert_eq!(&*world, &expected, "a take changed more than the queue");
        }
        _ => prop_assert_eq!(&*world, &before, "{:?} answered {:?}", call, answer),
    }
    prop_assert!(world.now() >= before.now());
    Ok(answer)
}

/// The answers of every reading of the world `E` that takes no argument, and of the memory and
/// symbol reads of the tables.
fn observed(world: &World) -> Vec<Result<TwinReply, SimError>> {
    let mut world = world.clone();
    let mut answers = Vec::new();
    for (role, reading) in [
        ("main", "voltage"),
        ("main", "current"),
        ("main", "setpoint"),
        ("main", "output"),
        ("ign", "state"),
        ("probe", "state"),
        ("probe", "image"),
        ("uart", "state"),
        ("bus", "state"),
    ] {
        answers.push(world.invoke(&name(role), &name(reading), &[]));
    }
    for at in [0x1FFF_0000, 0x2000_0000] {
        answers.push(world.invoke(
            &name("probe"),
            &name("read32"),
            &[(name("addr"), addr(at)), (name("mask"), int(0xFFFF_FFFF))],
        ));
    }
    answers.push(world.invoke(
        &name("probe"),
        &name("var"),
        &[(name("name"), text("boot_state"))],
    ));
    answers
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Guarantee 2 with events: the same calls on two worlds `E` give the same answers, the
    /// same taken events and the same worlds, call after call.
    #[test]
    fn the_world_e_answers_the_same_calls_alike(calls in vec(any_call(), 0..40)) {
        let mut first = world_e()?;
        let mut second = world_e()?;
        for call in &calls {
            let answer = run(&mut first, call);
            prop_assert_eq!(&run(&mut second, call), &answer, "{:?}", call);
            prop_assert_eq!(&first, &second, "after {:?}", call);
        }
    }

    /// Guarantees 4 and 13 (annex C 3.5.2): after any calls, advancing to `a` and then to `b`
    /// gives the world that advancing to `b` gives, events, tables and waiting blocks included,
    /// and the same events with the same instants.
    #[test]
    fn the_world_e_advanced_in_two_steps_is_the_world_of_one_advance(
        calls in vec(any_call(), 0..30),
        first_step in step(),
        second_step in step(),
    ) {
        let mut world = world_e()?;
        for call in &calls {
            let _answer = run_any(&mut world, call)?;
        }
        let a = Nanos(world.now().0 + first_step);
        let b = Nanos(a.0 + second_step);
        let mut stepped = world.clone();
        let mut once = world;
        let one = once.advance(b);
        if one.is_ok() {
            prop_assert_eq!(stepped.advance(a), Ok(a));
            prop_assert_eq!(stepped.advance(b), Ok(b));
            prop_assert_eq!(&stepped, &once);
            prop_assert_eq!(stepped.take_events(usize::MAX), once.take_events(usize::MAX));
        }
    }

    /// Guarantees 5 and 13: every answer keeps the rules of `run_any`.
    #[test]
    fn the_world_e_keeps_what_readings_refusals_errors_and_takes_must_keep(
        calls in vec(any_call(), 0..40),
    ) {
        let mut world = world_e()?;
        for call in &calls {
            let _answer = run_any(&mut world, call)?;
        }
    }

    /// Section 14.1 (plan 7.2): `next_event_time` is the next change instant. Before it, an
    /// advance changes no answer, no event and not the next instant; the advance to it applies
    /// the change there, so the next instant is later. Without one up to the limit, an advance
    /// to the limit changes no answer and no event.
    #[test]
    fn next_event_time_is_the_next_change_instant(
        calls in vec(any_call(), 0..30),
        horizon in select(vec![50 * MS, 100 * MS, 300 * MS, 1_000 * MS]),
    ) {
        let mut world = world_e()?;
        for call in &calls {
            let _answer = run_any(&mut world, call)?;
        }
        let limit = Nanos(world.now().0 + horizon);
        let before = observed(&world);
        let pending = world.pending_events();
        match world.next_event_time(limit) {
            Some(next) => {
                prop_assert!(world.now() < next && next <= limit);
                let mut early = world.clone();
                prop_assert_eq!(early.advance(Nanos(next.0 - 1)), Ok(Nanos(next.0 - 1)));
                prop_assert_eq!(observed(&early), before);
                prop_assert_eq!(early.pending_events(), pending);
                prop_assert_eq!(early.next_event_time(limit), Some(next));
                let mut there = world.clone();
                prop_assert_eq!(there.advance(next), Ok(next));
                prop_assert!(there.next_event_time(limit).is_none_or(|after| after > next));
            }
            None => {
                let mut there = world.clone();
                prop_assert_eq!(there.advance(limit), Ok(limit));
                prop_assert_eq!(observed(&there), before);
                prop_assert_eq!(there.pending_events(), pending);
                prop_assert_eq!(there.next_event_time(Nanos(u64::MAX)), world.next_event_time(Nanos(u64::MAX)));
            }
        }
    }

    /// Guarantee 7: no call of the world `E`, of any member with any arguments, makes it panic,
    /// and every answer keeps the rules of `run_any`.
    #[test]
    fn no_call_makes_the_world_e_panic(calls in vec(raw_call(), 0..40)) {
        let mut world = world_e()?;
        for call in &calls {
            let _answer = run_any(&mut world, call)?;
        }
    }
}
