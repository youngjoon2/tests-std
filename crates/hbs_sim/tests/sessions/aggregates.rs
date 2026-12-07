//! The sentences of `hbs_sim.md`, "P3-C1", "집계 원시의 뜻": the bounded history, the window and
//! what an answer covers, the filters, the four primitives and the basis.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::fixtures::{param, reading_field, rig_bus_v1, twin_verb};
use hbs_catalog::session::TwinAggregate;
use hbs_catalog::{DeviceType, Param, Reading, TwinEmit, TwinExpr, TwinVerb};
use hbs_schema::fixtures::{name, unit};
use hbs_schema::{Dimension, Nanos, Origin, Spanned, UnitTable, Value, ValueType};
use hbs_sim::session::{MAX_AGGREGATE_ITEMS, SessionError, TwinAggregateReply, TwinBasis};
use hbs_sim::{SimError, TwinReply, World};

use super::{
    aggregate, assert_pair, bus_with, frame_emit, millis, periodic, rate, started,
    twin_session_mut, two_of, without_ranges, world_of,
};
use crate::support::twin_mut;
use crate::support_s2::{MS, advance, amount, build, built, bytes, call, done, int, text, value};

/// The bound of a history, written by hand: a bound one higher or lower fails here.
const LIMIT: u64 = 65_536;

fn basis(samples: u64, from: u64, to: u64) -> TwinBasis {
    TwinBasis {
        samples,
        lost: 0,
        from: Nanos(from),
        to: Nanos(to),
    }
}

fn reading_mut<'a>(kind: &'a mut DeviceType, reading: &str) -> &'a mut Reading {
    kind.readings
        .iter_mut()
        .find(|known| known.name.as_str() == reading)
        .unwrap_or_else(|| panic!("no reading {reading}"))
}

/// Takes the declared ranges off the parameters of `rate`, so that it takes every window.
fn any_window(kind: &mut DeviceType) {
    for param in &mut reading_mut(kind, "rate").params {
        param.range = None;
    }
}

/// `rig.bus@1` whose `rate` takes every window and whose frames also have a `level`, a voltage:
/// - `send(id, level)` gives `frame{id, level}`, `dump()` gives `frame{dlc = 3}` without an `id`;
/// - `rate` also has the filter `level` and the fields `low`, `high` (the least and the highest
///   `level`, in mV) and `min_dlc`.
fn levels() -> DeviceType {
    bus_with(|kind| {
        any_window(kind);
        let volts = || ValueType::Quantity(Dimension::Voltage);
        let given = |field: &str| (name(field), TwinExpr::Param(name(field)));
        reading_mut(kind, "frame")
            .fields
            .push(hbs_catalog::ReadingField {
                unit: Some(unit("V")),
                ..reading_field(name("level"), volts())
            });
        kind.verbs[0].params = vec![
            param(name("id"), ValueType::Int, true),
            param(name("level"), volts(), true),
        ];
        let twin = twin_mut(kind);
        twin.verbs[0].emit = vec![TwinEmit {
            reading: name("frame"),
            fields: vec![given("id"), given("level")],
        }];
        twin.verbs.push(TwinVerb {
            emit: vec![TwinEmit {
                reading: name("frame"),
                fields: vec![(name("dlc"), TwinExpr::Literal(int(3)))],
            }],
            ..twin_verb(name("dump"), Vec::new())
        });
        let rate = reading_mut(kind, "rate");
        rate.params.push(Param {
            filter: Some(name("level")),
            ..param(name("level"), volts(), false)
        });
        for field in ["low", "high"] {
            rate.fields.push(hbs_catalog::ReadingField {
                unit: Some(unit("mV")),
                ..reading_field(name(field), volts())
            });
        }
        rate.fields
            .push(reading_field(name("min_dlc"), ValueType::Int));
        let level = || name("level");
        // Listed in another order than the reading declares.
        kind.resources.twin_aggregates[0].1.splice(
            0..0,
            [
                (name("min_dlc"), TwinAggregate::Min { field: name("dlc") }),
                (name("high"), TwinAggregate::Max { field: level() }),
                (name("low"), TwinAggregate::Min { field: level() }),
            ],
        );
    })
}

fn send(world: &mut World, id: i128, level: Value) {
    done(world, "bus", "send", &[("id", int(id)), ("level", level)]);
}

fn named(values: Vec<(&str, Value)>) -> Vec<(String, Value)> {
    values
        .into_iter()
        .map(|(field, value)| (field.to_owned(), value))
        .collect()
}

/// The frame `id = 1` every microsecond; the type's ranges of the period and the window are off.
fn every_microsecond(emits: usize) -> World {
    let mut world = world_of(bus_with(|kind| {
        any_window(kind);
        without_ranges(kind, "periodic");
        twin_session_mut(kind, "periodic").emit = (0..emits).map(|_| frame_emit(1)).collect();
    }));
    started(
        &mut world,
        "bus",
        "periodic",
        &periodic(1, amount(1, 0, "us")),
    );
    world
}

/// Moves the world by this many microseconds, taking its events on the way.
fn pass(world: &mut World, microseconds: u64) {
    let mut left = microseconds;
    while left > 0 {
        let step = left.min(8_000);
        let to = world.now().0 + step * 1_000;
        advance(world, to);
        world.take_events(usize::MAX);
        left -= step;
    }
}

/// A window covers what the twin holds: it opens at now minus its length, and an item of that very
/// instant is in it, one nanosecond earlier is not. Catches an end of the window one off.
#[test]
fn an_item_at_the_start_of_the_window_is_in_it() {
    let mut world = world_of(levels());
    advance(&mut world, 100 * MS);
    send(&mut world, 1, amount(9, 0, "V"));
    advance(&mut world, 150 * MS);
    let window = |window: Value| [("window", window)];
    let (inside, values) = rate(&world, &window(millis(50)));
    assert_eq!(inside, basis(1, 100 * MS, 150 * MS));
    assert!(values.contains(&("max_gap".to_owned(), millis(50))));
    let (outside, values) = rate(&world, &window(amount(49_999_999, 0, "ns")));
    assert_eq!(outside, basis(0, 100 * MS + 1, 150 * MS));
    assert!(values.contains(&("count".to_owned(), int(0))));
    // An item of now is in the window too.
    send(&mut world, 1, amount(9, 0, "V"));
    assert_eq!(
        rate(&world, &window(amount(1, 0, "ns"))).0,
        basis(1, 150 * MS - 1, 150 * MS)
    );
}

/// A window that opens before the world started covers from 0, and says so; at 0 it covers an
/// interval of no length. The longest time the clock holds is a window too. Catches a window said
/// to be covered that is not.
#[test]
fn a_window_from_before_the_world_covers_from_its_start() {
    let mut world = world_of(bus_with(any_window));
    let longest = amount(i128::from(u64::MAX), 0, "ns");
    for window in [millis(1), longest.clone()] {
        let (at_start, values) = rate(&world, &[("window", window)]);
        assert_eq!(at_start, basis(0, 0, 0));
        assert_eq!(
            values,
            named(vec![("count", int(0)), ("max_gap", millis(0))])
        );
    }
    advance(&mut world, 20 * MS);
    for (window, from) in [
        (millis(19), MS),
        (millis(20), 0),
        (millis(21), 0),
        (longest, 0),
    ] {
        assert_eq!(
            rate(&world, &[("window", window)]).0,
            basis(0, from, 20 * MS)
        );
    }
}

/// A history keeps `MAX_AGGREGATE_ITEMS` items; one more drops the oldest, and from then on an
/// answer covers only from the instant after it, while a window inside what is kept is covered
/// whole. Nothing is called lost. Catches a history without a bound, a bound one off, and an answer
/// that says it covers items that are gone.
#[test]
fn an_answer_covers_from_after_the_items_that_were_dropped() {
    assert_eq!(MAX_AGGREGATE_ITEMS as u64, LIMIT);
    let all = [("window", millis(1_000))];
    let mut world = every_microsecond(1);
    pass(&mut world, LIMIT);
    assert_eq!(rate(&world, &all).0, basis(LIMIT, 0, LIMIT * 1_000));

    pass(&mut world, 1);
    let now = (LIMIT + 1) * 1_000;
    let (covered, values) = rate(&world, &all);
    assert_eq!(covered, basis(LIMIT, 1_001, now));
    assert_eq!(
        values,
        named(vec![
            ("count", int(i128::from(LIMIT))),
            ("max_gap", amount(1, 3, "ms"))
        ])
    );
    pass(&mut world, 9);
    let now = (LIMIT + 10) * 1_000;
    assert_eq!(rate(&world, &all).0, basis(LIMIT, 10_001, now));
    assert_eq!(
        rate(&world, &[("window", millis(1))]).0,
        basis(1_001, now - MS, now)
    );
}

/// The items of the instant of a dropped item that are still kept are not all of that instant, so
/// they are not counted: the answer covers from the instant after. Catches an instant half counted.
#[test]
fn the_rest_of_a_dropped_instant_is_not_counted() {
    let mut world = every_microsecond(2);
    pass(&mut world, LIMIT / 2);
    let all = [("window", millis(1_000))];
    let now = LIMIT / 2 * 1_000;
    assert_eq!(rate(&world, &all).0, basis(LIMIT, 0, now));
    done(
        &mut world,
        "bus",
        "send",
        &[("id", int(1)), ("data", bytes(&[]))],
    );
    // One of the two frames at 1 us went, the other is not counted, and the one sent now is.
    assert_eq!(rate(&world, &all).0, basis(LIMIT - 1, 1_001, now));
}

/// When an item of this very instant was dropped the twin covers nothing: an interval of no length
/// at now, without an item, and never one that ends before it starts. Catches `from` after `to`.
#[test]
fn a_history_overflown_in_one_instant_covers_nothing() {
    let mut world = world_of(bus_with(|kind| {
        any_window(kind);
        twin_mut(kind).verbs[0].emit = (0..1_024).map(|_| frame_emit(1)).collect();
    }));
    advance(&mut world, 5 * MS);
    for _ in 0..65 {
        done(
            &mut world,
            "bus",
            "send",
            &[("id", int(1)), ("data", bytes(&[]))],
        );
        world.take_events(usize::MAX);
    }
    let (covered, values) = rate(&world, &[("window", millis(1))]);
    assert_eq!(covered, basis(0, 5 * MS, 5 * MS));
    assert_eq!(
        values,
        named(vec![("count", int(0)), ("max_gap", millis(0))])
    );
    advance(&mut world, 6 * MS);
    assert_eq!(
        rate(&world, &[("window", millis(1))]).0,
        basis(0, 5 * MS + 1, 6 * MS)
    );
}

/// A parameter that filters leaves only the items whose field has its value; one that is not given
/// leaves all; an item without the field is left out. Integers and quantities are held by number.
/// Catches a filter that is not applied, one that also leaves the items without the field, and one
/// that holds `9 V` and `9000 mV` for different.
#[test]
fn a_filter_leaves_the_items_with_its_value() {
    let mut world = world_of(levels());
    send(&mut world, 0x100, amount(9, 0, "V"));
    send(&mut world, 0x100, amount(10, 0, "V"));
    send(&mut world, 0x200, amount(9_000, 0, "mV"));
    done(&mut world, "bus", "dump", &[]);
    let count = |args: &[(&str, Value)]| {
        let mut args = args.to_vec();
        args.push(("window", millis(1)));
        rate(&world, &args).0.samples
    };
    assert_eq!(count(&[]), 4);
    assert_eq!(count(&[("id", int(256))]), 2);
    assert_eq!(count(&[("id", int(0x200))]), 1);
    assert_eq!(count(&[("id", int(3))]), 0);
    assert_eq!(count(&[("level", amount(9_000, 0, "mV"))]), 2);
    assert_eq!(count(&[("level", amount(90, 1, "V"))]), 2);
    assert_eq!(
        count(&[("id", int(0x100)), ("level", amount(9, 0, "V"))]),
        1
    );
}

/// `min` and `max` are the least and the highest value among the items left that have the field, by
/// exact number, in the unit of the answer's field; a field no item left has is not in the answer.
/// Catches a comparison of digits, the first or last item taken, and a 0 for no value.
#[test]
fn min_and_max_are_exact_and_absent_without_a_value() {
    let mut world = world_of(levels());
    let window = ("window", millis(1));
    let fields = |world: &World, args: &[(&str, Value)]| rate(world, args).1;
    assert_eq!(
        fields(&world, std::slice::from_ref(&window)),
        named(vec![("count", int(0)), ("max_gap", millis(0))])
    );
    for level in [
        amount(95, 1, "V"),
        amount(10, 0, "V"),
        amount(-2, 0, "V"),
        amount(9_000_000_000_000_000_001, 18, "V"),
        amount(9, 0, "V"),
    ] {
        send(&mut world, 1, level);
    }
    assert_eq!(
        fields(&world, std::slice::from_ref(&window)),
        named(vec![
            ("count", int(5)),
            ("max_gap", millis(0)),
            ("low", amount(-2_000, 0, "mV")),
            ("high", amount(10_000, 0, "mV")),
        ]),
        "no frame has a dlc yet"
    );
    done(&mut world, "bus", "dump", &[]);
    assert_eq!(
        fields(&world, std::slice::from_ref(&window)),
        named(vec![
            ("count", int(6)),
            ("max_gap", millis(0)),
            ("max_dlc", int(3)),
            ("low", amount(-2_000, 0, "mV")),
            ("high", amount(10_000, 0, "mV")),
            ("min_dlc", int(3)),
        ])
    );
    assert_eq!(
        fields(&world, &[("id", int(2)), window]),
        named(vec![("count", int(0)), ("max_gap", millis(0))])
    );
}

/// Two values that differ only far behind the point, or beyond what a float holds, are not equal.
/// Catches a comparison that rounds.
#[test]
fn min_and_max_do_not_round() {
    let mut world = world_of(levels());
    send(&mut world, 1, amount(9_000_000_000_000_000_001, 18, "V"));
    send(&mut world, 1, amount(9, 0, "V"));
    send(&mut world, 1, amount(9_000_000_000_000_000_002, 18, "V"));
    let values = rate(&world, &[("window", millis(1))]).1;
    assert_eq!(
        values[2..],
        named(vec![
            ("low", amount(9_000, 0, "mV")),
            ("high", amount(9_000_000_000_000_000_002_000, 18, "mV")),
        ])
    );
}

/// `max_gap` is the longest time between the start of what is covered, the items left and now: at
/// the start, between two items, or at the end; without an item it is the whole interval. It is in
/// the field's unit, exactly. Catches one of the two ends left out, and the gaps of items the
/// filter took away.
#[test]
fn max_gap_counts_both_ends_of_what_is_covered() {
    let frames = |times: &[u64], until: u64| {
        let mut world = world_of(levels());
        for at in times {
            advance(&mut world, at * MS);
            send(&mut world, 1, amount(1, 0, "V"));
        }
        advance(&mut world, until * MS);
        // A frame of another id, which the filter takes away.
        send(&mut world, 2, amount(1, 0, "V"));
        let args = [("id", int(1)), ("window", millis(100))];
        rate(&world, &args).1[1].clone()
    };
    let gap = |count| ("max_gap".to_owned(), millis(count));
    assert_eq!(frames(&[60, 70, 80, 90], 100), gap(60), "at the start");
    assert_eq!(frames(&[10, 20, 70, 80], 100), gap(50), "between two");
    assert_eq!(frames(&[10, 20, 30], 100), gap(70), "at the end");
    assert_eq!(frames(&[], 80), gap(80), "what is covered");
    assert_eq!(frames(&[5], 200), gap(100), "the window");
}

/// A gap that its field's unit does not hold exactly, which only a hand-built type has (the decoder
/// refuses such a unit), has no answer: it is the error, not a rounded value. Catches a gap rounded
/// to its unit.
#[test]
fn a_gap_is_not_rounded() {
    let mut world = world_of(bus_with(|kind| {
        any_window(kind);
        reading_mut(kind, "rate").fields[1].unit = Some(unit("min"));
    }));
    advance(&mut world, 60_000 * MS);
    let window = [("window", amount(1, 0, "min"))];
    assert_eq!(rate(&world, &window).1[1].1, amount(1, 0, "min"));
    let answer = aggregate(&world, "bus", "rate", &[("window", millis(1))]);
    assert!(
        matches!(answer, Err(SessionError::Sim(SimError::Value(_)))),
        "{answer:?}"
    );
}

/// The items are the events of that reading of that role, whoever produced them (the model at the
/// start, a verb, a session), taken by the host or not. Catches the events of another role counted,
/// those a host took forgotten, and those of the start of the world left out.
#[test]
fn the_items_are_the_events_of_the_reading_of_the_role() {
    let model = sim_model(
        Vec::new(),
        vec![rule(
            Vec::new(),
            Nanos(0),
            vec![RuleEffect::Emit {
                role: name("bus"),
                reading: name("frame"),
                fields: vec![(
                    Some(name("id")),
                    Spanned {
                        value: "1".to_owned(),
                        range: hbs_text::ByteRange { start: 0, end: 0 },
                    },
                )],
            }],
        )],
    );
    let mut world = built(build(
        &[(name("aux"), rig_bus_v1()), (name("bus"), rig_bus_v1())],
        Some(&model),
        &UnitTable::product(),
    ));
    let sent = [("id", int(1)), ("data", bytes(&[]))];
    done(&mut world, "bus", "send", &sent);
    started(&mut world, "bus", "periodic", &periodic(1, millis(10)));
    started(&mut world, "aux", "periodic", &periodic(1, millis(1)));
    advance(&mut world, 10 * MS);
    let args = [("id", int(1)), ("window", millis(10))];
    let before = rate(&world, &args);
    assert_eq!(before.0, basis(3, 0, 10 * MS));
    world.take_events(usize::MAX);
    assert_eq!(rate(&world, &args), before);
    let answer = aggregate(&world, "aux", "rate", &args);
    assert!(
        matches!(answer, Ok(TwinAggregateReply::Done { basis, .. }) if basis.samples == 10),
        "{answer:?}"
    );
}

/// The fields come in the order the reading declares them, with the reading's origin. Catches the
/// order of the twin's entry and an origin made up.
#[test]
fn the_fields_have_the_readings_origin_in_its_order() {
    let mut world = world_of(levels());
    send(&mut world, 1, amount(1, 0, "V"));
    done(&mut world, "bus", "dump", &[]);
    let Ok(TwinAggregateReply::Done { values, .. }) =
        aggregate(&world, "bus", "rate", &[("window", millis(1))])
    else {
        panic!("no answer");
    };
    let of = |field, given| value(field, given, Origin::Measured);
    assert_eq!(
        values,
        [
            of("count", int(2)),
            of("max_gap", millis(0)),
            of("max_dlc", int(3)),
            of("low", amount(1_000, 0, "mV")),
            of("high", amount(1_000, 0, "mV")),
            of("min_dlc", int(3)),
        ]
    );
}

/// The arguments of an aggregate are held to the ranges the reading declares, so the simulation is
/// no laxer than the guard of a bench: a window outside is refused, one that cannot be compared with
/// its range too, and the ends are inside; the range of another argument is held as well. Catches a
/// range that is not looked at, only the window's range looked at, an end taken as outside, and the
/// error of a comparison given as the answer.
#[test]
fn an_aggregate_is_held_to_the_declared_ranges() {
    let mut world = world_of(bus_with(|kind| {
        reading_mut(kind, "rate").params[0].range = Some((int(0x100), int(0x1FF)));
    }));
    advance(&mut world, 5 * MS);
    let window = |window: Value| vec![("window", window)];
    let id = |id: i128| vec![("window", millis(10)), ("id", int(id))];
    for args in [
        window(amount(9_999_999, 0, "ns")),
        window(amount(60_000_000_001, 0, "ns")),
        window(amount(1, 0, "h")),
        window(millis(0)),
        window(amount(i128::MAX, 0, "h")),
        window(amount(i128::MIN, 0, "h")),
        id(0xFF),
        id(0x200),
    ] {
        match aggregate(&world, "bus", "rate", &args) {
            Ok(TwinAggregateReply::Rejected { detail }) => assert_pair(&detail),
            other => panic!("{args:?} answered {other:?}"),
        }
    }
    for args in [
        window(millis(10)),
        window(amount(1, 2, "s")),
        window(amount(60, 0, "s")),
        window(amount(1, 0, "min")),
        id(0x100),
        id(0x1FF),
    ] {
        assert_eq!(rate(&world, &args).0, basis(0, 0, 5 * MS), "{args:?}");
    }
}

/// Arguments that do not fit, and a window that is not a time above 0 whatever the declared range
/// says, are refused; a reading without primitives is `Unsupported`; a role the world does not have
/// is the error of `invoke`. Catches each check left out, and a window of 0 answered as if it
/// covered something.
#[test]
fn an_aggregate_that_does_not_fit_is_refused() {
    let world = world_of(bus_with(any_window));
    let window = || ("window", millis(10));
    for args in [
        vec![],
        vec![("id", int(1))],
        vec![window(), window()],
        vec![window(), ("data", bytes(&[]))],
        vec![window(), ("id", text("1"))],
        vec![("window", int(10))],
        vec![("window", amount(1, 0, "V"))],
        vec![("window", millis(0))],
        vec![("window", millis(-10))],
        vec![("window", amount(5, 1, "ns"))],
        vec![("window", amount(i128::MAX, 0, "h"))],
    ] {
        match aggregate(&world, "bus", "rate", &args) {
            Ok(TwinAggregateReply::Rejected { detail }) => assert_pair(&detail),
            other => panic!("{args:?} answered {other:?}"),
        }
    }
    for reading in ["state", "frame", "seed", "send", "nothing"] {
        assert_eq!(
            aggregate(&world, "bus", reading, &[window()]),
            Ok(TwinAggregateReply::Unsupported),
            "{reading}"
        );
    }
    let mut unserved = rig_bus_v1();
    unserved.resources.twin_aggregates.clear();
    assert_eq!(
        aggregate(&world_of(unserved), "bus", "rate", &[window()]),
        Ok(TwinAggregateReply::Unsupported)
    );
    assert_eq!(
        aggregate(&world, "dut", "rate", &[window()]),
        Err(SessionError::Sim(SimError::UnknownRole(name("dut"))))
    );
}

/// `invoke` does not answer an aggregate reading: its answer would have no basis. Catches a count
/// given as a plain reading, which a host would judge without knowing what it covers.
#[test]
fn invoke_answers_no_aggregate_reading() {
    let mut world = two_of(&rig_bus_v1());
    assert_eq!(
        call(
            &mut world,
            "bus",
            "rate",
            &[("id", int(1)), ("window", millis(10))]
        ),
        Ok(TwinReply::Unsupported)
    );
}
