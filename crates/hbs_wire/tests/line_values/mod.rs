//! What the S2-C3 unit of contract 29c changed in the record codec before its wave package
//! (S2-N12) writes it (`hbs_wire.md` 8, 8.1 and 18, `hbs_record.md` 4.2 and 4.5):
//!
//! - the header's selection and image hashes hold something the writer refuses, so that
//!   nothing a header holds is dropped from its bytes, and the reader reports them as members
//!   it does not know;
//! - a value or quantity kept as written because its unit is not in the record's unit table
//!   (`hbs_record::UnknownUnit`) is refused by the writer in every place a line holds one;
//! - a value whose `as` is `path` or `role` is refused by the writer, as every value with `as`
//!   is until S2-N12;
//! - a symbol the table does not hold is still refused by the reader (the stage-1 answer that
//!   `tests/lines` pins, W-2 (a)).

use hbs_record::fixtures::{TEXT_RUN_PASS, events_pass};
use hbs_record::{
    Event, EventBody, ImageRef, LimitRefusal, LineLimitNote, LineQuantity, LineValue, RefusalError,
    RunSelection, UnknownUnit,
};
use hbs_schema::fixtures::{decimal, digest, name, volts};
use hbs_schema::{UnitTable, Value};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

/// The event at `place` of `pass`, changed.
fn pass_event(place: usize, change: impl FnOnce(&mut EventBody)) -> Event {
    let mut event = events_pass()[place].clone();
    change(&mut event.body);
    assert_ne!(event, events_pass()[place], "the case changed nothing");
    event
}

/// The place of the first line of `pass` that `holds`, found and not assumed.
fn first_place(holds: impl Fn(&EventBody) -> bool) -> usize {
    match events_pass().iter().position(|event| holds(&event.body)) {
        Some(place) => place,
        None => panic!("pass has no such line"),
    }
}

/// The writer refuses the event and names what it refused.
fn refused_naming(context: &str, event: &Event, named: &str) {
    match encode_line(event, &UnitTable::product()) {
        Err(WireError::Unencodable { detail }) => {
            assert!(detail.contains(named), "{context}: {detail}");
        }
        other => panic!("{context}: {other:?}"),
    }
}

/// The slip it catches: a writer that leaves the selection or the image hashes out of the
/// header's bytes (a record that no longer says what the run selected or which image it
/// loaded), or that refuses a header without them.
#[test]
fn a_header_with_a_selection_or_image_hashes_is_not_written_yet() {
    assert!(encode_line(&events_pass()[0], &UnitTable::product()).is_ok());
    let selection = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: Vec::new(),
                tags: vec![name("pair")],
            };
        }
    });
    refused_naming("a selection", &selection, "selection");
    let images = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.images = vec![ImageRef {
                name: name("app"),
                input: digest('9'),
            }];
        }
    });
    refused_naming("image hashes", &images, "images");
}

/// The slip it catches: a reader that drops the members it does not read yet instead of
/// reporting them (`hbs_wire.md` 5: nothing received is consumed unseen).
#[test]
fn a_header_line_with_a_selection_or_image_hashes_reports_them_as_unknown_members() {
    let Some(header) = TEXT_RUN_PASS.lines().next() else {
        panic!("pass has no first line");
    };
    let end = ",\"source\":\"simulated\"}";
    assert!(header.ends_with(end), "{header}");
    let members = ",\"selection\":{\"tests\":[],\"tags\":[\"pair\"]},\"images\":[{\"name\":\"app\",\"in\":\"sha256:9999999999999999999999999999999999999999999999999999999999999999\"}]";
    let line = header.replacen(end, &format!("{members}{end}"), 1);
    match decode_line(&line, &UnitTable::product()) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, ["selection", "images"], "{line}");
            assert_eq!(received.value, events_pass()[0]);
        }
        Err(error) => panic!("{error:?}: {line}"),
    }
}

fn kept() -> UnknownUnit {
    UnknownUnit {
        value: decimal(1200, 0),
        symbol: "rpm".to_owned(),
    }
}

/// The slip it catches: a writer that drops a value kept as written, or writes it in a unit of
/// the table (a guess), in any place a line holds a value or a quantity.
#[test]
fn a_quantity_whose_unit_the_table_does_not_hold_is_not_written_yet() {
    const NAMED: &str = "a unit the record's unit table does not hold";
    let action =
        first_place(|body| matches!(body, EventBody::Action(line) if !line.args.is_empty()));
    let read = first_place(|body| matches!(body, EventBody::Read(line) if !line.values.is_empty()));
    let verdict =
        first_place(|body| matches!(body, EventBody::Verdict(line) if line.value.is_some()));
    let cases = [
        (
            "an argument",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.args[0].1 = LineValue::UnknownUnit(kept());
                }
            }),
        ),
        (
            "a read value",
            pass_event(read, |body| {
                if let EventBody::Read(line) = body {
                    line.values[0].value = LineValue::UnknownUnit(kept());
                }
            }),
        ),
        (
            "the value of a verdict",
            pass_event(verdict, |body| {
                if let EventBody::Verdict(line) = body {
                    line.value = Some(LineValue::UnknownUnit(kept()));
                }
            }),
        ),
        (
            "the bound of a limit entry",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.below_min = vec![LineLimitNote {
                        limit: "rail.vbat.min".to_owned(),
                        limit_kind: name("voltage"),
                        bound: LineQuantity::UnknownUnit(kept()),
                        got: LineQuantity::Known(volts(5, 0)),
                        from: "arg:voltage".to_owned(),
                    }];
                }
            }),
        ),
        (
            "the value of a negative refusal",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.t = None;
                    line.clock = None;
                    line.outcome =
                        hbs_record::ActionOutcome::Refused(RefusalError::LimitRefused(vec![
                            LimitRefusal::Negative {
                                limit_kind: name("voltage"),
                                got: LineQuantity::UnknownUnit(kept()),
                                from: "arg:voltage".to_owned(),
                            },
                        ]));
                }
            }),
        ),
    ];
    for (context, event) in &cases {
        refused_naming(context, event, NAMED);
    }
}

/// The slip it catches: a path or a role value written without its `as`, so that it would be
/// read back as a word (`hbs_record.md` 4.5: a value without `as` is never read as text).
#[test]
fn a_path_or_role_value_is_not_written_yet() {
    let action =
        first_place(|body| matches!(body, EventBody::Action(line) if !line.args.is_empty()));
    for value in [
        Value::Path("build/ecu_a/app.elf".to_owned()),
        Value::Role(name("main")),
    ] {
        let event = pass_event(action, |body| {
            if let EventBody::Action(line) = body {
                line.args[0].1 = LineValue::Known(value.clone());
            }
        });
        refused_naming(&format!("{value:?}"), &event, "a value with as");
    }
}
