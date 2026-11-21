//! What contract 29c (S2-C3, unit 29c) added to the record model (`hbs_record.md` 4.5, 4.2 and
//! 17): the values of a line ([`LineValue`], [`LineQuantity`], [`LineLimitNote`]) with the
//! quantity a record keeps as written when its unit is not in the record's unit table
//! ([`UnknownUnit`]) and the unit value it keeps so (`LineValue::UnknownUnitValue`, S2-N12),
//! and the header's selection and image hashes. The fold reads none of them: a record with
//! them folds as the same record without them.

use hbs_record::fixtures::{events_pass, result_pass};
use hbs_record::{
    Event, EventBody, ImageRef, LineLimitNote, LineQuantity, LineValue, RunSelection, UnknownUnit,
    fold,
};
use hbs_schema::fixtures::{decimal, digest, limit_note, name, volts};
use hbs_schema::{Quantity, Value};

/// 1200 in a unit the record's table does not hold, as a line wrote it.
fn rpm_1200() -> UnknownUnit {
    UnknownUnit {
        value: decimal(1200, 0),
        symbol: "rpm".to_owned(),
    }
}

/// A unit value whose symbol the record's table does not hold, as a line wrote it.
fn rpm_unit() -> LineValue {
    LineValue::UnknownUnitValue {
        symbol: "rpm".to_owned(),
    }
}

/// The slips it catches: `From` giving the text-keeping variant for a value the writer holds,
/// or `known` answering a value for a quantity or a unit value whose unit this version does not
/// know (a value stood in for the text, honesty rule 2), or nothing for a known one.
#[test]
fn a_value_the_writer_holds_is_known_and_a_kept_text_is_not() {
    let twelve = Value::Quantity(volts(12, 0));
    let known = LineValue::from(twelve.clone());
    assert_eq!(known, LineValue::Known(twelve.clone()));
    assert_eq!(known.known(), Some(&twelve));
    let word = Value::Word(name("on"));
    assert_eq!(LineValue::from(word.clone()).known(), Some(&word));
    assert_eq!(LineValue::UnknownUnit(rpm_1200()).known(), None);
    assert_eq!(rpm_unit().known(), None);

    let quantity: Quantity = volts(12, 0);
    let known = LineQuantity::from(quantity.clone());
    assert_eq!(known, LineQuantity::Known(quantity.clone()));
    assert_eq!(known.known(), Some(&quantity));
    assert_eq!(LineQuantity::UnknownUnit(rpm_1200()).known(), None);
}

/// The slip it catches: a member of the limit note lost or swapped on the way to the line's
/// form (the bound for the value, the limit for its kind, the source).
#[test]
fn a_limit_note_becomes_a_line_limit_note_member_for_member() {
    let note = limit_note(
        "rail.vbat.max",
        "voltage",
        volts(16, 0),
        volts(20, 0),
        "arg:voltage",
    );
    assert_eq!(
        LineLimitNote::from(note),
        LineLimitNote {
            limit: "rail.vbat.max".to_owned(),
            limit_kind: name("voltage"),
            bound: LineQuantity::Known(volts(16, 0)),
            got: LineQuantity::Known(volts(20, 0)),
            from: "arg:voltage".to_owned(),
        }
    );
}

/// The slip it catches: a selection of one list read as no selection (`&&` and `||`
/// swapped), or an empty one read as a selection.
#[test]
fn a_selection_is_empty_only_without_a_test_and_without_a_tag() {
    assert!(RunSelection::default().is_empty());
    let tests = RunSelection {
        tests: vec!["Boot windows".to_owned()],
        tags: Vec::new(),
    };
    assert!(!tests.is_empty());
    let tags = RunSelection {
        tests: Vec::new(),
        tags: vec![name("pair")],
    };
    assert!(!tags.is_empty());
}

/// `pass` with the body of line `place` changed.
fn pass_changed(place: usize, change: impl FnOnce(&mut EventBody)) -> Vec<Event> {
    let mut events = events_pass();
    change(&mut events[place].body);
    events
}

/// The places of `pass` that hold a value of each kind of line, found and not assumed.
fn first_place(events: &[Event], holds: impl Fn(&EventBody) -> bool) -> usize {
    match events.iter().position(|event| holds(&event.body)) {
        Some(place) => place,
        None => panic!("pass has no such line"),
    }
}

/// The slip it catches: a fold that reads a value, so that a quantity or a unit value this
/// version cannot read (a pack's unit the header does not declare) changes a verdict, a count
/// or the exit code, or is refused as no record. The record stays readable and folds as it did
/// (plan section 2 item 18: never a line error).
#[test]
fn a_line_whose_value_keeps_its_text_folds_as_the_line_with_its_value() {
    for unknown in [LineValue::UnknownUnit(rpm_1200()), rpm_unit()] {
        assert_folds_with_kept_values(&unknown);
    }
}

/// `pass` with `unknown` in place of the first argument of an action, the first value of a
/// read and the value of a verdict folds as `pass`.
fn assert_folds_with_kept_values(unknown: &LineValue) {
    let events = events_pass();
    let action = first_place(
        &events,
        |body| matches!(body, EventBody::Action(line) if !line.args.is_empty()),
    );
    let read = first_place(
        &events,
        |body| matches!(body, EventBody::Read(line) if !line.values.is_empty()),
    );
    let verdict = first_place(
        &events,
        |body| matches!(body, EventBody::Verdict(line) if line.value.is_some()),
    );
    let mut changed = events.clone();
    if let EventBody::Action(line) = &mut changed[action].body {
        line.args[0].1 = unknown.clone();
    }
    if let EventBody::Read(line) = &mut changed[read].body {
        line.values[0].value = unknown.clone();
    }
    if let EventBody::Verdict(line) = &mut changed[verdict].body {
        line.value = Some(unknown.clone());
    }
    assert_ne!(changed, events, "the case changed nothing: {unknown:?}");
    assert_eq!(fold(&changed), Ok(result_pass()), "{unknown:?}");
}

/// The slip it catches: the fold reading the header's selection or image hashes (a selection
/// is no verdict, and an image hash decides nothing): the record folds as the one without them.
#[test]
fn a_header_with_a_selection_and_image_hashes_folds_as_before() {
    let changed = pass_changed(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: vec!["Output comes on".to_owned()],
                tags: vec![name("power")],
            };
            header.images = vec![ImageRef {
                name: name("app"),
                input: digest('9'),
            }];
        }
    });
    assert_ne!(changed, events_pass(), "the case changed nothing");
    assert_eq!(fold(&changed), Ok(result_pass()));
}
