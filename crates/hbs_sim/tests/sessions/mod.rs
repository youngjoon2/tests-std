//! The twin's sessions and aggregate primitives (contract change P3-C1, ADR 0061; `hbs_sim.md`,
//! "P3-C1"; package P3-N2T): the hand timeline (`timeline`), the sentences on sessions (`rules`)
//! and on aggregates (`aggregates`), the checks of `World::new` (`build`) and the properties
//! (`properties`). Time is the virtual clock of the world, moved by the tests.
//!
//! The types are `rig.bus@1` (the hand value `rig_bus_v1()`, which the tests of `hbs_catalog`
//! hold against what the decoder gives for the type file) and that type changed by hand.

mod aggregates;
mod build;
mod properties;
mod rules;
mod timeline;

use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{rig_bus_v1, twin_verb};
use hbs_catalog::session::{Session, SessionState, TwinSession};
use hbs_catalog::{TwinEmit, TwinExpr};
use hbs_schema::fixtures::name;
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, UnitTable, Value};
use hbs_sim::session::{
    SessionError, SessionHandle, TwinAggregateReply, TwinBasis, TwinSessionReply,
};
use hbs_sim::{TwinEvent, TwinValue, World};

use crate::support::twin_mut;
use crate::support_s2::{amount, build as build_world, built, bytes, int};

/// A whole number of milliseconds.
pub fn millis(count: i128) -> Value {
    amount(count, 0, "ms")
}

/// `rig.bus@1` after `edit`.
pub fn bus_with(edit: impl FnOnce(&mut DeviceType)) -> DeviceType {
    let mut kind = rig_bus_v1();
    edit(&mut kind);
    kind
}

/// The world of one role `bus` of this type, without a model.
pub fn world_of(kind: DeviceType) -> World {
    built(build_world(
        &[(name("bus"), kind)],
        None,
        &UnitTable::product(),
    ))
}

/// The world of the two roles `bus` and `aux` of this type.
pub fn two_of(kind: &DeviceType) -> World {
    built(build_world(
        &[(name("bus"), kind.clone()), (name("aux"), kind.clone())],
        None,
        &UnitTable::product(),
    ))
}

/// The session of a type, to change it.
pub fn session_mut<'a>(kind: &'a mut DeviceType, session: &str) -> &'a mut Session {
    kind.resources
        .sessions
        .iter_mut()
        .find(|known| known.name.as_str() == session)
        .unwrap_or_else(|| panic!("no session {session}"))
}

/// The twin's entry for a session, to change it.
pub fn twin_session_mut<'a>(kind: &'a mut DeviceType, session: &str) -> &'a mut TwinSession {
    kind.resources
        .twin_sessions
        .iter_mut()
        .find(|known| known.session.as_str() == session)
        .unwrap_or_else(|| panic!("the twin has no session {session}"))
}

/// Takes the declared ranges off the parameters of a session.
pub fn without_ranges(kind: &mut DeviceType, session: &str) {
    for param in &mut session_mut(kind, session).params {
        param.range = None;
    }
}

/// A `frame` event whose `id` is this number.
pub fn frame_emit(id: i128) -> TwinEmit {
    TwinEmit {
        reading: name("frame"),
        fields: vec![(name("id"), TwinExpr::Literal(int(id)))],
    }
}

/// `rig.bus@1` whose twin also serves the session `profile`, which the device keeps going: it
/// ticks every 10 ms with `frame{id = 7}`, lasts 100 ms, and its stopping verb `replay_abort`
/// sets the state `off`. Three may run at once.
pub fn device_bus() -> DeviceType {
    bus_with(|kind| {
        session_mut(kind, "profile").max_live = 3;
        kind.resources.twin_sessions.push(TwinSession {
            session: name("profile"),
            every: Some(TwinExpr::Literal(millis(10))),
            lasts: Some(TwinExpr::Literal(millis(100))),
            set: Vec::new(),
            emit: vec![frame_emit(7)],
            fields: Vec::new(),
        });
        twin_mut(kind).verbs.push(twin_verb(
            name("replay_abort"),
            vec![(
                name("state"),
                TwinExpr::Literal(crate::support_s2::word("off")),
            )],
        ));
    })
}

fn named(args: &[(&str, Value)]) -> Vec<(Name, Value)> {
    args.iter()
        .map(|(arg, value)| (name(arg), value.clone()))
        .collect()
}

/// `session_start(role, session, args)`.
pub fn start(
    world: &mut World,
    role: &str,
    session: &str,
    args: &[(&str, Value)],
) -> Result<TwinSessionReply, SessionError> {
    world.session_start(&name(role), &name(session), &named(args))
}

/// `session_update(handle, args)`.
pub fn update(
    world: &mut World,
    handle: SessionHandle,
    args: &[(&str, Value)],
) -> Result<TwinSessionReply, SessionError> {
    world.session_update(handle, &named(args))
}

/// A start that must be taken: its handle.
pub fn started(
    world: &mut World,
    role: &str,
    session: &str,
    args: &[(&str, Value)],
) -> SessionHandle {
    match start(world, role, session, args) {
        Ok(TwinSessionReply::Done {
            handle,
            state: SessionState::Running,
            ..
        }) => handle,
        other => panic!("the start of {role}.{session} {args:?} answered {other:?}"),
    }
}

/// An update that must be taken by a session that runs.
pub fn updated(world: &mut World, handle: SessionHandle, args: &[(&str, Value)]) {
    let answer = update(world, handle, args);
    assert!(
        matches!(
            answer,
            Ok(TwinSessionReply::Done {
                state: SessionState::Running,
                ..
            })
        ),
        "the update of {handle:?} {args:?} answered {answer:?}"
    );
}

/// The arguments of `periodic`.
pub fn periodic(id: i128, period: Value) -> Vec<(&'static str, Value)> {
    vec![
        ("id", int(id)),
        ("data", bytes(&[0x01])),
        ("period", period),
    ]
}

/// The arguments of `burst`.
pub fn burst(id: i128, period: Value, length: Value) -> Vec<(&'static str, Value)> {
    vec![("id", int(id)), ("period", period), ("length", length)]
}

/// A refusal's text is a pair whose English half is ASCII and whose Korean half holds no Latin
/// letter outside backticks (`ux.md` 13.1).
fn assert_pair(detail: &LocalizedText) {
    assert!(
        !detail.english.is_empty() && detail.english.is_ascii(),
        "{detail:?}"
    );
    let outside: String = detail.korean.split('`').step_by(2).collect();
    assert!(
        !detail.korean.is_empty() && !outside.chars().any(|c| c.is_ascii_alphabetic()),
        "{detail:?}"
    );
}

/// A session call that must be `Rejected`, with its text in both languages, and change nothing.
pub fn refused(
    world: &mut World,
    call: impl FnOnce(&mut World) -> Result<TwinSessionReply, SessionError>,
) {
    let before = world.clone();
    match call(world) {
        Ok(TwinSessionReply::Rejected { detail }) => assert_pair(&detail),
        other => panic!("not refused: {other:?}"),
    }
    assert_eq!(*world, before, "a refused call changed the world");
}

/// The state and the fields `session_read` gives.
pub fn read(world: &World, handle: SessionHandle) -> (SessionState, Vec<TwinValue>) {
    match world.session_read(handle) {
        Ok(TwinSessionReply::Done {
            handle: of,
            state,
            values,
        }) => {
            assert_eq!(of, handle);
            (state, values)
        }
        other => panic!("{handle:?} read {other:?}"),
    }
}

/// The state `session_read` gives.
pub fn state(world: &World, handle: SessionHandle) -> SessionState {
    read(world, handle).0
}

/// The state `session_stop` answers. It gives no value.
pub fn stop(world: &mut World, handle: SessionHandle) -> SessionState {
    match world.session_stop(handle) {
        Ok(TwinSessionReply::Done {
            handle: of,
            state,
            values,
        }) => {
            assert_eq!((of, values), (handle, Vec::new()));
            state
        }
        other => panic!("{handle:?} stopped {other:?}"),
    }
}

/// `aggregate(role, reading, args)`.
pub fn aggregate(
    world: &World,
    role: &str,
    reading: &str,
    args: &[(&str, Value)],
) -> Result<TwinAggregateReply, SessionError> {
    world.aggregate(&name(role), &name(reading), &named(args))
}

/// The basis and the fields of the aggregate reading `bus.rate`, each field by its name.
pub fn rate(world: &World, args: &[(&str, Value)]) -> (TwinBasis, Vec<(String, Value)>) {
    match aggregate(world, "bus", "rate", args) {
        Ok(TwinAggregateReply::Done { basis, values }) => (
            basis,
            values
                .into_iter()
                .map(|value| (value.name.as_str().to_owned(), value.value))
                .collect(),
        ),
        other => panic!("rate {args:?} answered {other:?}"),
    }
}

/// The time of each event waiting, oldest first, all taken, and its `id` where it has one.
pub fn taken(world: &mut World) -> Vec<(u64, Option<Value>)> {
    world
        .take_events(usize::MAX)
        .into_iter()
        .map(|event| {
            let id = field(&event, "id");
            (event.at.0, id)
        })
        .collect()
}

/// The times of the events waiting, all taken.
pub fn times(world: &mut World) -> Vec<u64> {
    taken(world).into_iter().map(|(at, _)| at).collect()
}

/// Moves the world to this many milliseconds: the events that brought, as [`taken`].
pub fn advance_and_take(world: &mut World, to: u64) -> Vec<(u64, Option<Value>)> {
    crate::support_s2::advance(world, to * crate::support_s2::MS);
    taken(world)
}

/// The value of a field of an event.
pub fn field(event: &TwinEvent, field: &str) -> Option<Value> {
    event
        .fields
        .iter()
        .find(|value| value.name.as_str() == field)
        .map(|value| value.value.clone())
}
