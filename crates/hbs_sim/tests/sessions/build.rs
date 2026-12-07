//! `World::new` on the twin's sessions and aggregate primitives (`hbs_sim.md`, "P3-C1" and 4.6):
//! each name and each type of value that does not fit is refused at its place. The types are
//! `rig.bus@1` changed by hand at one place per case.

use hbs_catalog::fixtures::{param, reading_field, rig_bus_v1, twin_verb};
use hbs_catalog::session::{Ends, SessionField, TwinAggregate, TwinSessionValue};
use hbs_catalog::{DeviceType, ReadingClass, TwinExpr};
use hbs_schema::fixtures::{name, unit};
use hbs_schema::{Dimension, Origin, UnitTable, Value, ValueType};
use hbs_sim::SimError;

use super::{
    advance_and_take, bus_with, device_bus, frame_emit, millis, periodic, rate, read, session_mut,
    started, twin_session_mut, world_of,
};
use crate::support::twin_mut;
use crate::support_s2::{amount, build, int, text};

fn unknown(place: &str) -> SimError {
    SimError::UnknownName {
        role: name("bus"),
        name: name(place),
    }
}

fn mismatch(place: &str) -> SimError {
    SimError::Mismatch {
        role: name("bus"),
        name: name(place),
    }
}

fn literal(value: Value) -> TwinExpr {
    TwinExpr::Literal(value)
}

fn given(param: &str) -> TwinExpr {
    TwinExpr::Param(name(param))
}

type Case = (&'static str, fn(&mut DeviceType), SimError);

fn refuses(base: &DeviceType, cases: Vec<Case>) {
    for (case, edit, expected) in cases {
        let mut kind = base.clone();
        edit(&mut kind);
        let result = build(&[(name("bus"), kind)], None, &UnitTable::product());
        assert_eq!(result.err(), Some(expected), "{case}");
    }
}

/// The types the other tests use build.
#[test]
fn the_hand_types_build() {
    world_of(rig_bus_v1());
    world_of(device_bus());
}

/// A name or a value of a twin session that does not fit is refused at its place. Catches each
/// check left out: such a world would fail at a tick, or answer a value of another type.
#[test]
fn a_session_that_does_not_fit_its_type_is_refused() {
    let cases: Vec<Case> = vec![
        (
            "a session the type does not declare",
            |kind| twin_session_mut(kind, "periodic").session = name("nothing"),
            unknown("nothing"),
        ),
        (
            "every: a parameter the session does not have",
            |kind| twin_session_mut(kind, "periodic").every = Some(given("length")),
            unknown("length"),
        ),
        (
            "every: a parameter that is no duration",
            |kind| twin_session_mut(kind, "periodic").every = Some(given("id")),
            mismatch("periodic"),
        ),
        (
            "every: a variable",
            |kind| twin_session_mut(kind, "periodic").every = Some(TwinExpr::Var(name("state"))),
            mismatch("periodic"),
        ),
        (
            "every: a voltage",
            |kind| {
                twin_session_mut(kind, "periodic").every = Some(literal(amount(1, 0, "V")));
            },
            mismatch("periodic"),
        ),
        (
            "every: 0",
            |kind| twin_session_mut(kind, "periodic").every = Some(literal(millis(0))),
            mismatch("periodic"),
        ),
        (
            "every: below 0",
            |kind| twin_session_mut(kind, "periodic").every = Some(literal(millis(-1))),
            mismatch("periodic"),
        ),
        (
            "every: half a nanosecond",
            |kind| {
                twin_session_mut(kind, "periodic").every = Some(literal(amount(5, 1, "ns")));
            },
            mismatch("periodic"),
        ),
        (
            "lasts: 0",
            |kind| twin_session_mut(kind, "burst").lasts = Some(literal(millis(0))),
            mismatch("burst"),
        ),
        (
            "lasts: a parameter the session does not have",
            |kind| twin_session_mut(kind, "burst").lasts = Some(given("data")),
            unknown("data"),
        ),
        (
            "a session that ends by itself without lasts",
            |kind| twin_session_mut(kind, "burst").lasts = None,
            mismatch("burst"),
        ),
        (
            "a session that only a stop ends with lasts",
            |kind| session_mut(kind, "burst").ends = Ends::UntilStop,
            mismatch("burst"),
        ),
        (
            "set: no state variable",
            |kind| {
                twin_session_mut(kind, "periodic").set = vec![(name("nothing"), given("id"))];
            },
            unknown("nothing"),
        ),
        (
            "set: a value of another kind",
            |kind| twin_session_mut(kind, "periodic").set = vec![(name("state"), given("id"))],
            mismatch("state"),
        ),
        (
            "emit: no event reading",
            |kind| twin_session_mut(kind, "periodic").emit[0].reading = name("state"),
            unknown("state"),
        ),
        (
            "emit: no field of the event",
            |kind| twin_session_mut(kind, "periodic").emit[0].fields[0].0 = name("nothing"),
            unknown("nothing"),
        ),
        (
            "emit: a value of another type",
            |kind| twin_session_mut(kind, "periodic").emit[0].fields[0].1 = given("data"),
            mismatch("id"),
        ),
        (
            "emit: a secret",
            |kind| {
                let session = session_mut(kind, "periodic");
                session
                    .params
                    .push(param(name("key"), ValueType::Secret, true));
                twin_session_mut(kind, "periodic").emit[0].fields[0].1 = given("key");
            },
            unknown("key"),
        ),
        (
            "fields: no field of the session",
            |kind| twin_session_mut(kind, "periodic").fields[0].0 = name("nothing"),
            unknown("nothing"),
        ),
        (
            "fields: the ticks in a field that is no integer",
            |kind| {
                session_mut(kind, "periodic").fields[0].field.value_type = ValueType::Text;
            },
            mismatch("sent"),
        ),
        (
            "fields: a value of another type",
            |kind| {
                twin_session_mut(kind, "periodic").fields[0].1 =
                    TwinSessionValue::Expr(literal(text("1")));
            },
            mismatch("sent"),
        ),
        (
            "fields: a name that is nothing",
            |kind| {
                twin_session_mut(kind, "periodic").fields[0].1 =
                    TwinSessionValue::Expr(TwinExpr::Var(name("nothing")));
            },
            unknown("nothing"),
        ),
        (
            "fields: a quantity without a unit",
            |kind| {
                session_mut(kind, "periodic").fields.push(SessionField {
                    field: reading_field(name("every"), ValueType::Quantity(Dimension::Duration)),
                    origin: Origin::Commanded,
                });
                twin_session_mut(kind, "periodic")
                    .fields
                    .push((name("every"), TwinSessionValue::Expr(given("period"))));
            },
            mismatch("every"),
        ),
    ];
    refuses(&rig_bus_v1(), cases);
}

/// A session the device keeps going whose stopping verb the twin does not model could not be
/// stopped without its handle: it is refused. Catches a world whose safe sequence leaves it running.
#[test]
fn a_device_session_without_its_stopping_verb_is_refused() {
    refuses(
        &device_bus(),
        vec![
            (
                "no twin entry of the verb",
                |kind| {
                    twin_mut(kind).verbs.pop();
                },
                unknown("replay_abort"),
            ),
            (
                "no verb named",
                |kind| session_mut(kind, "profile").stopped_by = None,
                mismatch("profile"),
            ),
        ],
    );
}

fn rate_of(kind: &mut DeviceType) -> &mut hbs_catalog::Reading {
    kind.readings
        .iter_mut()
        .find(|reading| reading.name.as_str() == "rate")
        .unwrap_or_else(|| panic!("no reading rate"))
}

/// A name or a type of an aggregate reading that does not fit is refused at its place. Catches
/// each check left out, above all a filter held against a field of another type, which no item
/// would ever equal, so that the count would always be 0.
#[test]
fn an_aggregate_that_does_not_fit_its_type_is_refused() {
    let cases: Vec<Case> = vec![
        (
            "a reading the type does not declare",
            |kind| kind.resources.twin_aggregates[0].0 = name("nothing"),
            unknown("nothing"),
        ),
        (
            "a reading that is no aggregate",
            |kind| kind.resources.twin_aggregates[0].0 = name("state"),
            unknown("state"),
        ),
        (
            "an aggregate that is no level",
            |kind| rate_of(kind).class = ReadingClass::Event,
            mismatch("rate"),
        ),
        (
            "of: a reading the type does not declare",
            |kind| kind.resources.aggregates[0].1.of = name("nothing"),
            unknown("nothing"),
        ),
        (
            "of: no event reading",
            |kind| kind.resources.aggregates[0].1.of = name("state"),
            unknown("state"),
        ),
        (
            "over: no parameter",
            |kind| kind.resources.aggregates[0].1.over = name("nothing"),
            unknown("nothing"),
        ),
        (
            "over: no duration",
            |kind| kind.resources.aggregates[0].1.over = name("id"),
            mismatch("id"),
        ),
        (
            "filter: no field of the event",
            |kind| rate_of(kind).params[0].filter = Some(name("nothing")),
            unknown("nothing"),
        ),
        (
            "filter: a field of another type",
            |kind| rate_of(kind).params[0].filter = Some(name("data")),
            mismatch("id"),
        ),
        (
            "no field of the reading",
            |kind| kind.resources.twin_aggregates[0].1[0].0 = name("nothing"),
            unknown("nothing"),
        ),
        (
            "count: no integer",
            |kind| rate_of(kind).fields[0].value_type = ValueType::Text,
            mismatch("count"),
        ),
        (
            "max_gap: no duration",
            |kind| {
                let gap = &mut rate_of(kind).fields[1];
                gap.value_type = ValueType::Quantity(Dimension::Voltage);
                gap.unit = Some(unit("V"));
            },
            mismatch("max_gap"),
        ),
        (
            "max_gap: no unit",
            |kind| rate_of(kind).fields[1].unit = None,
            mismatch("max_gap"),
        ),
        (
            "max: no field of the event",
            |kind| {
                kind.resources.twin_aggregates[0].1[2].1 = TwinAggregate::Max {
                    field: name("nothing"),
                };
            },
            unknown("nothing"),
        ),
        (
            "max: another type than the event's field",
            |kind| rate_of(kind).fields[2].value_type = ValueType::Bool,
            mismatch("max_dlc"),
        ),
        (
            "min: a type without an order",
            |kind| {
                rate_of(kind).fields[2].value_type = ValueType::Bytes;
                kind.resources.twin_aggregates[0].1[2].1 = TwinAggregate::Min {
                    field: name("data"),
                };
            },
            mismatch("max_dlc"),
        ),
    ];
    refuses(&rig_bus_v1(), cases);
}

/// The checks of the twin's other parts come before the sessions', and the sessions' before the
/// aggregates' (section 4.6). Catches another order, which would hide the first failure.
#[test]
fn the_sessions_are_checked_after_the_rest_of_the_twin() {
    let both = bus_with(|kind| {
        kind.resources.twin_aggregates[0].0 = name("third");
        twin_session_mut(kind, "periodic").session = name("second");
    });
    refuses(
        &both,
        vec![
            (
                "a verb entry first",
                |kind| {
                    twin_mut(kind)
                        .verbs
                        .push(twin_verb(name("first"), Vec::new()));
                },
                unknown("first"),
            ),
            ("then a session", |_| {}, unknown("second")),
            (
                "then an aggregate",
                |kind| kind.resources.twin_sessions.clear(),
                unknown("third"),
            ),
        ],
    );
}

/// Of two entries for one session, field or aggregate, which only a hand-built type has, the first
/// counts (section 4.4). Catches the last one taken.
#[test]
fn of_two_entries_the_first_counts() {
    let mut world = world_of(bus_with(|kind| {
        let mut second = twin_session_mut(kind, "periodic").clone();
        second.emit = vec![frame_emit(99)];
        kind.resources.twin_sessions.push(second);
        twin_session_mut(kind, "periodic")
            .fields
            .push((name("sent"), TwinSessionValue::Expr(literal(int(99)))));
        let mut second = kind.resources.twin_aggregates[0].clone();
        second.1.clear();
        kind.resources.twin_aggregates.push(second);
    }));
    let handle = started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    assert_eq!(
        advance_and_take(&mut world, 10),
        [(10_000_000, Some(int(1)))]
    );
    assert_eq!(read(&world, handle).1[0].value, int(1));
    assert_eq!(
        rate(&world, &[("window", millis(10))]).1[0],
        ("count".to_owned(), int(1))
    );
}
