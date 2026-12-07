//! Property tests of the sessions and aggregate primitives (`hbs_sim.md`, "P3-C1", and guarantees
//! 2, 4, 5, 7 and 13 of section 9), under calls and advances mixed at random. They run with
//! `failure_persistence: None`.
//!
//! - however the time passes between two calls (one advance, several, or from one change instant
//!   to the next), the answers, the events and the worlds are the same;
//! - the ticks of a session are the times the contract's sentences give, counted here in another
//!   way; the fields and an aggregate agree with the events that were taken;
//! - a refusal and an error change nothing, and no call makes a world panic.

use hbs_catalog::session::SessionState;
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Value};
use hbs_sim::session::{SessionError, SessionHandle, TwinAggregateReply, TwinSessionReply};
use hbs_sim::{SimError, TwinEvent, TwinReply, World};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;

use super::{
    burst, device_bus, millis, named, periodic, rate, session_mut, times, two_of, world_of,
};
use crate::support_s2::{MS, advance, amount, bytes, int, path, text, word};

/// One call, at one instant.
#[derive(Clone, Debug)]
enum Call {
    Start(&'static str, &'static str, Vec<(&'static str, Value)>),
    Update(u32, Vec<(&'static str, Value)>),
    Read(u32),
    Stop(u32),
    Verb(&'static str, &'static str, Vec<(&'static str, Value)>),
    Aggregate(&'static str, &'static str, Vec<(&'static str, Value)>),
    Take(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    Session(Result<TwinSessionReply, SessionError>),
    Verb(Result<TwinReply, SimError>),
    Aggregate(Result<TwinAggregateReply, SessionError>),
    Events(Vec<TwinEvent>),
}

fn run(world: &mut World, call: &Call) -> Answer {
    match call {
        Call::Start(role, session, args) => {
            Answer::Session(world.session_start(&name(role), &name(session), &named(args)))
        }
        Call::Update(handle, args) => {
            Answer::Session(world.session_update(SessionHandle(*handle), &named(args)))
        }
        Call::Read(handle) => Answer::Session(world.session_read(SessionHandle(*handle))),
        Call::Stop(handle) => Answer::Session(world.session_stop(SessionHandle(*handle))),
        Call::Verb(role, verb, args) => {
            Answer::Verb(world.invoke(&name(role), &name(verb), &named(args)))
        }
        Call::Aggregate(role, reading, args) => {
            Answer::Aggregate(world.aggregate(&name(role), &name(reading), &named(args)))
        }
        Call::Take(count) => Answer::Events(world.take_events(*count)),
    }
}

/// How the time passes to an instant.
#[derive(Clone, Copy, Debug)]
enum Way {
    Once,
    /// In steps of this many nanoseconds.
    Steps(u64),
    /// As a host does: to each change instant in turn.
    Changes,
}

fn pass(world: &mut World, to: Nanos, way: Way) -> Result<(), TestCaseError> {
    loop {
        let next = match way {
            Way::Once => to,
            Way::Steps(step) => Nanos((world.now().0 + step).min(to.0)),
            Way::Changes => world.next_event_time(to).unwrap_or(to),
        };
        prop_assert_eq!(world.advance(next), Ok(next));
        if next == to {
            return Ok(());
        }
    }
}

fn role() -> impl Strategy<Value = &'static str> {
    select(vec!["bus", "bus", "aux"])
}

/// A time of few milliseconds, so that ticks, ends and calls often fall on one instant.
fn time() -> impl Strategy<Value = Value> {
    (1i128..=8).prop_map(millis)
}

/// A call that fits what `rig.bus@1` declares, most of the time.
fn fitting() -> impl Strategy<Value = Call> {
    let id = || select(vec![1i128, 2]);
    let handle = || 0u32..=8;
    prop_oneof![
        3 => (role(), id(), time())
            .prop_map(|(role, id, period)| Call::Start(role, "periodic", periodic(id, period))),
        2 => (role(), id(), time(), 1i128..=30).prop_map(|(role, id, period, length)| {
            Call::Start(role, "burst", burst(id, period, millis(length)))
        }),
        2 => role().prop_map(|role| Call::Start(role, "profile", vec![("file", path("ramp.csv"))])),
        3 => (handle(), time())
            .prop_map(|(handle, period)| Call::Update(handle, vec![("period", period)])),
        1 => handle().prop_map(|handle| Call::Update(handle, vec![("data", bytes(&[7]))])),
        2 => handle().prop_map(Call::Read),
        2 => handle().prop_map(Call::Stop),
        2 => (role(), id()).prop_map(|(role, id)| {
            Call::Verb(role, "send", vec![("id", int(id)), ("data", bytes(&[1]))])
        }),
        1 => role().prop_map(|role| Call::Verb(role, "replay_abort", Vec::new())),
        2 => (role(), id(), 10i128..=40).prop_map(|(role, id, window)| {
            Call::Aggregate(role, "rate", vec![("id", int(id)), ("window", millis(window))])
        }),
        1 => (0usize..6).prop_map(Call::Take),
    ]
}

/// Any call with any arguments, of which few fit.
fn any_call() -> impl Strategy<Value = Call> {
    let member = || {
        select(vec![
            "periodic", "burst", "profile", "rate", "send", "frame", "state", "nothing",
        ])
    };
    let role = || select(vec!["bus", "aux", "dut"]);
    let arg = select(vec![
        "id", "data", "period", "length", "file", "window", "key",
    ]);
    let given = select(vec![
        millis(0),
        millis(-1),
        millis(10),
        amount(1, 0, "ns"),
        amount(5, 1, "ns"),
        amount(i128::from(u64::MAX), 0, "ns"),
        amount(i128::MAX, 0, "h"),
        amount(i128::MIN, 30, "s"),
        amount(1, 0, "V"),
        int(0),
        int(i128::MIN),
        int(i128::MAX),
        text("x"),
        word("on"),
        bytes(&[]),
        path("ramp.csv"),
        Value::Bool(true),
        Value::Role(name("bus")),
    ]);
    let args = move || vec((arg.clone(), given.clone()), 0..4);
    let handle = || select(vec![0u32, 1, 2, 3, u32::MAX]);
    prop_oneof![
        3 => fitting(),
        1 => (role(), member(), args()).prop_map(|(role, it, args)| Call::Start(role, it, args)),
        1 => (handle(), args()).prop_map(|(handle, args)| Call::Update(handle, args)),
        1 => (role(), member(), args()).prop_map(|(role, it, args)| Call::Verb(role, it, args)),
        1 => (role(), member(), args())
            .prop_map(|(role, it, args)| Call::Aggregate(role, it, args)),
    ]
}

/// Whether an answer says that the call was not carried out.
fn refused(answer: &Answer) -> bool {
    match answer {
        Answer::Session(reply) => !matches!(reply, Ok(TwinSessionReply::Done { .. })),
        Answer::Verb(reply) => !matches!(reply, Ok(TwinReply::Done { .. })),
        Answer::Aggregate(_) => true,
        Answer::Events(_) => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Acceptance 4: calls at the same instants give the same answers, events and worlds however
    /// the time passes between them. Catches a tick or an end only found by an advance that stops
    /// at it, or by one that passes it, and anything that depends on the number of advances.
    #[test]
    fn it_does_not_matter_how_the_time_passes(
        calls in vec((0u64..=12 * MS, fitting()), 0..40),
        step in select(vec![1_500_000u64, MS, 333_333]),
    ) {
        let first = two_of(&device_bus());
        let mut worlds = [
            (first.clone(), Way::Once),
            (first.clone(), Way::Steps(step)),
            (first, Way::Changes),
        ];
        let mut at = 0;
        for (wait, call) in &calls {
            at += wait;
            let mut answers = Vec::new();
            for (world, way) in &mut worlds {
                pass(world, Nanos(at), *way)?;
                answers.push(run(world, call));
            }
            prop_assert_eq!(&answers[1], &answers[0], "{:?} in steps", call);
            prop_assert_eq!(&answers[2], &answers[0], "{:?} by changes", call);
            let [(once, _), (steps, _), (changes, _)] = &worlds;
            prop_assert_eq!(steps, once, "after {:?} in steps", call);
            prop_assert_eq!(changes, once, "after {:?} by changes", call);
        }
        at += 50 * MS;
        let mut events = Vec::new();
        for (world, way) in &mut worlds {
            pass(world, Nanos(at), *way)?;
            events.push(world.take_events(usize::MAX));
        }
        prop_assert_eq!(&events[1], &events[0]);
        prop_assert_eq!(&events[2], &events[0]);
        prop_assert_eq!(&worlds[1].0, &worlds[0].0);
        prop_assert_eq!(&worlds[2].0, &worlds[0].0);
    }

    /// Guarantees 5 and 7: a call that is refused or fails, a read and an aggregate change nothing,
    /// and no call, whatever its arguments, makes a world panic or an advance not end.
    #[test]
    fn a_call_that_is_not_carried_out_changes_nothing(
        calls in vec((0u64..=12 * MS, any_call()), 0..40),
    ) {
        let mut world = two_of(&device_bus());
        for (wait, call) in &calls {
            let before = world.clone();
            // An update may make the period so short that the advance is refused.
            if world.advance(Nanos(world.now().0 + wait)).is_err() {
                prop_assert_eq!(&world, &before);
            }
            let before = world.clone();
            let answer = run(&mut world, call);
            if refused(&answer) || matches!(call, Call::Read(_)) {
                prop_assert_eq!(&world, &before, "{:?} answered {:?}", call, answer);
            }
        }
    }

    /// The ticks of a session that ends by itself are the start plus each whole number of periods
    /// before its end, and no other time. Counted here from the numbers, not tick by tick.
    #[test]
    fn the_ticks_are_the_multiples_of_the_period_before_the_end(
        start in 0u64..1_000_000,
        period in 1u64..=40,
        length in 1u64..=400,
    ) {
        let mut world = world_of(device_bus());
        advance(&mut world, start);
        let args = burst(1, millis(i128::from(period)), millis(i128::from(length)));
        let handle = super::started(&mut world, "bus", "burst", &args);
        advance(&mut world, start + 1_000 * MS);
        let expected: Vec<u64> = (1..=400)
            .map(|count| count * period)
            .filter(|after| *after < length)
            .map(|after| start + after * MS)
            .collect();
        prop_assert_eq!(times(&mut world), expected);
        prop_assert_eq!(super::state(&world, handle), SessionState::Finished);
    }

    /// The ticks, the field that counts them and an aggregate over the whole run agree: `sent` and
    /// `count` are the number of events, and `max_gap` the longest time without one.
    #[test]
    fn the_count_of_the_ticks_is_the_number_of_events(
        period in 1i128..=20,
        updates in vec((1u64..=30 * MS, 1i128..=20), 0..8),
    ) {
        let mut world = world_of(device_bus());
        let handle = super::started(&mut world, "bus", "periodic", &periodic(1, millis(period)));
        for (wait, period) in updates {
            let to = world.now().0 + wait;
            advance(&mut world, to);
            super::updated(&mut world, handle, &[("period", millis(period))]);
        }
        let end = world.now().0 + 25 * MS;
        advance(&mut world, end);
        let (basis, values) = rate(&world, &[("id", int(1)), ("window", amount(60, 0, "s"))]);
        let times = times(&mut world);
        let count = int(times.len() as i128);
        prop_assert_eq!(&super::read(&world, handle).1[0].value, &count);
        prop_assert_eq!(&values[0], &("count".to_owned(), count));
        prop_assert_eq!((basis.samples, basis.lost), (times.len() as u64, 0));
        prop_assert_eq!((basis.from, basis.to), (Nanos(0), Nanos(end)));
        let mut marks = vec![0];
        marks.extend(times);
        marks.push(end);
        let gap = marks.windows(2).map(|pair| pair[1] - pair[0]).max().unwrap_or(0);
        let Value::Quantity(given) = &values[1].1 else {
            return Err(TestCaseError::fail("max_gap is no quantity"));
        };
        prop_assert_eq!(given.to_nanos(), Ok(Nanos(gap)));
    }
}

proptest! {
    // Few cases: each passes tens of thousands of ticks.
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 32, ..ProptestConfig::default() })]

    /// Acceptance 6: without the declared ranges, so that the shortest and the longest times start and
    /// update sessions: an advance then ends, with an answer or an error, and an error changes
    /// nothing.
    #[test]
    fn an_advance_ends_whatever_the_times_are(
        starts in vec((any_time(), any_time()), 1..4),
        update in any_time(),
        steps in vec(select(vec![0u64, 1, 9_999, 10_001, MS, u64::MAX / 2]), 0..5),
    ) {
        let mut kind = device_bus();
        super::without_ranges(&mut kind, "periodic");
        super::without_ranges(&mut kind, "burst");
        session_mut(&mut kind, "burst").max_live = 16;
        let mut world = world_of(kind);
        for (period, length) in starts {
            let _ = run(&mut world, &Call::Start("bus", "periodic", periodic(1, period.clone())));
            let _ = run(&mut world, &Call::Start("bus", "burst", burst(1, period, length)));
        }
        for step in steps {
            let to = Nanos(world.now().0.saturating_add(step));
            let before = world.clone();
            if world.advance(to).is_err() {
                prop_assert_eq!(&world, &before);
            }
            world.take_events(usize::MAX);
            let _ = run(&mut world, &Call::Update(1, vec![("period", update.clone())]));
        }
    }
}

/// A time of a session from the shortest to beyond the clock, 0 and below included.
fn any_time() -> impl Strategy<Value = Value> {
    select(vec![
        amount(-1, 0, "ns"),
        amount(0, 0, "ns"),
        amount(1, 0, "ns"),
        amount(5, 1, "ns"),
        amount(3, 0, "us"),
        millis(1),
        amount(1, 0, "h"),
        amount(i128::from(u64::MAX / 2), 0, "ns"),
        amount(i128::from(u64::MAX), 0, "ns"),
        amount(i128::MAX, 0, "h"),
    ])
}
