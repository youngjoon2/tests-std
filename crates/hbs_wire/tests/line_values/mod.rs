//! The values of a record line and the header members of the S2-C3 unit of contract 29c, as
//! S2-N12 writes and reads them (`hbs_wire.md` 4.1, 8, 8.1, 18.4, `hbs_record.md` 4.2, 4.5). The
//! S2-C3 unit wrote these as refusal tests ("not written yet"); S2-N12 turned them into body
//! tests (S2-C decisions 31 item 11):
//!
//! - the header's selection and image hashes are written in their place and read back;
//! - a quantity whose unit the record's unit table does not hold (`hbs_record::UnknownUnit`) is
//!   written as kept in every place a line holds a value or a quantity and read back as kept;
//!   one that would not read back as itself (an empty symbol, a symbol the table holds) is not
//!   written (F19 of the S2-C3 review);
//! - a unit value whose symbol that table does not hold (`LineValue::UnknownUnitValue`, S2-C
//!   decisions 42 item 2) is written as kept in every place a line holds a value, read back as
//!   kept, and not written when it would not read back as itself, by the same rule;
//! - a value with `as` is written in the one spelling of each kind, `unit` included (S2-C
//!   decisions 31 item 10), and read in the standard spelling only.
//!
//! Each test names the slip it catches in its comment.

use hbs_record::fixtures::{TEXT_RUN_PASS, events_pass};
use hbs_record::{
    ActionOutcome, Event, EventBody, ImageRef, IterInfo, LetEvent, LimitRefusal, LineLimitNote,
    LineQuantity, LineValue, PackUnit, RefusalError, RunSelection, ScopeKind, StreamEvent,
    StreamItemLine, StreamRef, UnknownUnit,
};
use hbs_schema::fixtures::{decimal, digest, name, step, type_name, unit, volts};
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, TimeInterval, UnitDecl, UnitTable, Value};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line, pack_unit_table};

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

/// The event written with `units`, its bytes holding `spelled`, read back as itself.
fn round_trip(context: &str, event: &Event, units: &UnitTable, spelled: &str) -> String {
    let line = match encode_line(event, units) {
        Ok(line) => line,
        Err(error) => panic!("{context}: {error:?}"),
    };
    assert!(line.contains(spelled), "{context}: {line}");
    match decode_line(&line, units) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{context}");
            assert_eq!(&received.value, event, "{context}: {line}");
        }
        Err(error) => panic!("{context}: {error:?}: {line}"),
    }
    line
}

/// The writer refuses the event and names what it refused.
fn refused_naming(context: &str, event: &Event, units: &UnitTable, named: &str) {
    match encode_line(event, units) {
        Err(WireError::Unencodable { detail }) => {
            assert!(detail.contains(named), "{context}: {detail}");
        }
        other => panic!("{context}: {other:?}"),
    }
}

/// Catches: a writer that leaves the selection or the image hashes out of the header's bytes,
/// writes them in another place or form, or writes a selection that selects nothing.
#[test]
fn a_header_with_a_selection_or_image_hashes_is_written_and_read_back() {
    let units = UnitTable::product();
    let selection = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: vec!["Supply on".to_owned()],
                tags: vec![name("pair"), name("nightly")],
            };
        }
    });
    round_trip(
        "a selection",
        &selection,
        &units,
        r#""flags":[],"selection":{"tests":["Supply on"],"tags":["pair","nightly"]},"source""#,
    );
    let tags = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: Vec::new(),
                tags: vec![name("pair")],
            };
        }
    });
    round_trip(
        "tags only",
        &tags,
        &units,
        r#""selection":{"tests":[],"tags":["pair"]}"#,
    );
    let images = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: Vec::new(),
                tags: vec![name("pair")],
            };
            header.images = vec![ImageRef {
                name: name("app"),
                input: digest('9'),
            }];
        }
    });
    round_trip(
        "image hashes",
        &images,
        &units,
        &format!(
            r#""selection":{{"tests":[],"tags":["pair"]}},"images":[{{"name":"app","in":"{}"}}],"source""#,
            digest('9').as_str()
        ),
    );
}

/// Catches: a reader that drops the members, reads a selection that selects nothing (it would
/// be written back without the member), or a tag that is no name.
#[test]
fn a_header_line_with_a_selection_or_image_hashes_reads_them() {
    let Some(header) = TEXT_RUN_PASS.lines().next() else {
        panic!("pass has no first line");
    };
    let end = ",\"source\":\"simulated\"}";
    assert!(header.ends_with(end), "{header}");
    let with = |members: &str| header.replacen(end, &format!("{members}{end}"), 1);
    let line = with(&format!(
        ",\"selection\":{{\"tests\":[],\"tags\":[\"pair\"]}},\"images\":[{{\"name\":\"app\",\"in\":\"{}\"}}]",
        digest('9').as_str()
    ));
    let expected = pass_event(0, |body| {
        if let EventBody::Header(header) = body {
            header.selection = RunSelection {
                tests: Vec::new(),
                tags: vec![name("pair")],
            };
            header.images = vec![ImageRef {
                name: name("app"),
                input: digest('9'),
            }];
        }
    });
    match decode_line(&line, &UnitTable::product()) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{line}");
            assert_eq!(received.value, expected);
        }
        Err(error) => panic!("{error:?}: {line}"),
    }
    for (members, field) in [
        (",\"selection\":{\"tests\":[],\"tags\":[]}", "selection"),
        (",\"selection\":{}", "selection"),
        (
            ",\"selection\":{\"tests\":[],\"tags\":[\"two words\"]}",
            "tags",
        ),
        (",\"images\":[]", "images"),
    ] {
        assert_eq!(
            decode_line(&with(members), &UnitTable::product()).err(),
            Some(WireError::WrongType { field }),
            "{members}"
        );
    }
    assert_eq!(
        decode_line(
            &with(",\"selection\":{\"tags\":[\"pair\"]}"),
            &UnitTable::product()
        )
        .err(),
        Some(WireError::Missing { field: "tests" })
    );
}

fn kept(symbol: &str) -> UnknownUnit {
    UnknownUnit {
        value: decimal(1200, 0),
        symbol: symbol.to_owned(),
    }
}

/// Every place of a line that holds a value or a quantity, holding `value` or `quantity`.
fn every_place(value: LineValue, quantity: LineQuantity) -> Vec<(&'static str, Event)> {
    let action =
        first_place(|body| matches!(body, EventBody::Action(line) if !line.args.is_empty()));
    let read = first_place(|body| matches!(body, EventBody::Read(line) if !line.values.is_empty()));
    let verdict =
        first_place(|body| matches!(body, EventBody::Verdict(line) if line.value.is_some()));
    let enter = first_place(|body| matches!(body, EventBody::Enter(_)));
    let at = step(
        &digest('7'),
        12,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Iter(1)],
    );
    let refused = |refusal: RefusalError| {
        let value = value.clone();
        pass_event(action, move |body| {
            if let EventBody::Action(line) = body {
                line.args[0].1 = value;
                line.t = None;
                line.clock = None;
                line.outcome = ActionOutcome::Refused(refusal);
            }
        })
    };
    let note = |bound: LineQuantity, got: LineQuantity| LineLimitNote {
        limit: "limit.fan_speed.max".to_owned(),
        limit_kind: name("speed"),
        bound,
        got,
        from: "arg:speed".to_owned(),
    };
    let known = LineQuantity::Known(volts(5, 0));
    vec![
        (
            "an argument",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.args[0].1 = value.clone();
                }
            }),
        ),
        (
            "a read value",
            pass_event(read, |body| {
                if let EventBody::Read(line) = body {
                    line.values[0].value = value.clone();
                }
            }),
        ),
        (
            "the value of a verdict",
            pass_event(verdict, |body| {
                if let EventBody::Verdict(line) = body {
                    line.value = Some(value.clone());
                }
            }),
        ),
        (
            "the bound of a limit entry",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.below_min = vec![note(quantity.clone(), known.clone())];
                }
            }),
        ),
        (
            "the value of a limit entry",
            pass_event(action, |body| {
                if let EventBody::Action(line) = body {
                    line.below_min = vec![note(known.clone(), quantity.clone())];
                }
            }),
        ),
        (
            "the value of a negative refusal",
            refused(RefusalError::LimitRefused(vec![LimitRefusal::Negative {
                limit_kind: name("speed"),
                got: quantity.clone(),
                from: "arg:speed".to_owned(),
            }])),
        ),
        (
            "the value of an incomparable refusal",
            refused(RefusalError::LimitRefused(vec![
                LimitRefusal::Incomparable {
                    limit_kind: name("speed"),
                    got: value.clone(),
                    from: "arg:speed".to_owned(),
                },
            ])),
        ),
        (
            "a loop variable",
            pass_event(enter, |body| {
                if let EventBody::Enter(line) = body {
                    line.step = at.clone();
                    line.scope = ScopeKind::Iteration;
                    line.title = None;
                    line.iter = Some(IterInfo {
                        index: 1,
                        count: None,
                        vars: vec![(name("speed"), value.clone())],
                    });
                }
            }),
        ),
        (
            "the value of a let",
            Event {
                n: 9,
                source: hbs_schema::Source::Simulated,
                body: EventBody::Let(LetEvent {
                    step: at.clone(),
                    name: name("idle"),
                    source: hbs_record::LetSource::Reading {
                        role: name("cooler"),
                        reading: name("speed"),
                    },
                    value: value.clone(),
                    origin: Some(Origin::Measured),
                    computed_from: None,
                    evidence: None,
                    clock: None,
                }),
                redacted: None,
            },
        ),
        (
            "a field of a stream item",
            Event {
                n: 9,
                source: hbs_schema::Source::Simulated,
                body: EventBody::Stream(StreamEvent {
                    unknown_fields: Vec::new(),

                    stream: StreamRef(1),
                    seq: 1,
                    at: Nanos(0),
                    clock: ClockName::Virtual,
                    items: vec![StreamItemLine::Understood {
                        t: TimeInterval {
                            earliest: Some(Nanos(0)),
                            latest: Nanos(0),
                        },
                        clock: ClockName::Virtual,
                        origin: Origin::Measured,
                        data: vec![(name("speed"), value.clone())],
                    }],
                    through: None,
                }),
                redacted: None,
            },
        ),
    ]
}

/// A value kept as written stands in every place of a line that holds a value or a quantity
/// and is written as its number and its symbol (`hbs_record.md` 4.5, `hbs_wire.md` 8.1).
/// Catches: a writer that drops a value kept as written, writes it in a unit of the table (a
/// guess) or as a word, in any place; a reader that reads it back otherwise.
#[test]
fn a_quantity_whose_unit_the_table_does_not_hold_is_written_as_kept_in_every_place() {
    let units = UnitTable::product();
    let cases = every_place(
        LineValue::UnknownUnit(kept("rpm")),
        LineQuantity::UnknownUnit(kept("rpm")),
    );
    assert_eq!(cases.len(), 10);
    for (context, event) in &cases {
        round_trip(context, event, &units, r#"{"value":"1200","unit":"rpm""#);
    }
}

/// F19 of the S2-C3 review (`hbs_wire.md` 8.1, 16 row 35): a value kept as written that would
/// not be read back as itself is not written: an empty symbol (the reader refuses it) and a
/// symbol the table holds (the reader gives the table's unit).
/// Catches: a line the reader refuses written, a kept value written that reads back as a known
/// quantity, in any place.
#[test]
fn a_kept_quantity_that_would_not_read_back_as_itself_is_not_written() {
    let units = UnitTable::product();
    for symbol in ["", "V"] {
        for (context, event) in every_place(
            LineValue::UnknownUnit(kept(symbol)),
            LineQuantity::UnknownUnit(kept(symbol)),
        ) {
            refused_naming(
                &format!("{context} in {symbol:?}"),
                &event,
                &units,
                "kept as written",
            );
        }
    }
}

/// A unit value whose symbol the record's table does not hold, as a line wrote it.
fn kept_unit(symbol: &str) -> LineValue {
    LineValue::UnknownUnitValue {
        symbol: symbol.to_owned(),
    }
}

/// The places of [`every_place`] that hold a quantity only, never a value.
const QUANTITY_PLACES: [&str; 2] = ["the bound of a limit entry", "the value of a limit entry"];

/// A unit value kept as written (S2-C decisions 42 item 2, `hbs_record.md` 4.5) stands in every
/// place of a line that holds a value and is written as its symbol with `as` `unit`, read back
/// as kept.
/// Catches: a writer that drops a unit value kept as written, writes it in a unit of the table
/// (a guess), as a word or as a quantity, in any place; a reader that reads it back otherwise.
#[test]
fn a_unit_value_whose_unit_the_table_does_not_hold_is_written_as_kept_in_every_value_place() {
    let units = UnitTable::product();
    // A read value goes on with its origin, its time and its clock.
    let spelled = r#"{"value":"rpm","as":"unit""#;
    let mut without = Vec::new();
    for (context, event) in every_place(kept_unit("rpm"), LineQuantity::Known(volts(5, 0))) {
        let line = round_trip(context, &event, &units, "");
        if !line.contains(spelled) {
            without.push(context);
        }
    }
    assert_eq!(without, QUANTITY_PLACES);
}

/// A unit value kept as written that would not be read back as itself is not written, as for a
/// quantity kept as written (F19 of the S2-C3 review): an empty symbol (the reader refuses it)
/// and a symbol the table holds (the reader gives the table's unit).
/// Catches: a line the reader refuses written, a kept unit value written that reads back as a
/// known unit, in any place that holds a value.
#[test]
fn a_kept_unit_value_that_would_not_read_back_as_itself_is_not_written() {
    let units = UnitTable::product();
    for symbol in ["", "V"] {
        for (context, event) in every_place(kept_unit(symbol), LineQuantity::Known(volts(5, 0))) {
            if QUANTITY_PLACES.contains(&context) {
                continue;
            }
            refused_naming(
                &format!("{context} in {symbol:?}"),
                &event,
                &units,
                "unit value kept as written",
            );
        }
    }
}

/// A unit value in a symbol the table does not hold, written by hand, is read as kept and
/// written back as the same bytes; with a table that holds the symbol the same bytes are that
/// unit (S2-C decisions 42 item 2, S2-C3 row j1 request 7: the `as` `unit` lines are written
/// by hand). Any non-empty text is a symbol kept as written, as for a quantity (`hbs_wire.md`
/// 8.1).
/// Catches: a reader that refuses the line (the gap of decisions 42 item 2) or reads the value
/// as a guess, a writer that writes the kept value back as other bytes, a reader that keeps a
/// symbol the table holds.
#[test]
fn a_unit_value_the_table_does_not_hold_is_read_as_kept_and_written_back_as_its_bytes() {
    let Some(set) = TEXT_RUN_PASS.lines().nth(3) else {
        panic!("pass has no line 4");
    };
    let from = r#"{"value":"12","unit":"V"}"#;
    assert_eq!(set.matches(from).count(), 1, "{set}");
    let demo = demo_units();
    let Some(rpm) = demo.lookup("rpm").cloned() else {
        panic!("the demo table has rpm");
    };
    for (symbol, units, expected) in [
        ("rpm", UnitTable::product(), kept_unit("rpm")),
        ("r/min", UnitTable::product(), kept_unit("r/min")),
        ("x y", demo.clone(), kept_unit("x y")),
        (
            "rpm",
            demo.clone(),
            LineValue::Known(Value::Unit(rpm.clone())),
        ),
    ] {
        let value = format!(r#"{{"value":"{symbol}","as":"unit"}}"#);
        let line = set.replacen(from, &value, 1);
        let event = match decode_line(&line, &units) {
            Ok(received) => {
                assert_eq!(received.unknown_fields, Vec::<String>::new(), "{line}");
                received.value
            }
            Err(error) => panic!("{error:?}: {line}"),
        };
        let EventBody::Action(action) = &event.body else {
            panic!("line 4 of pass is an action");
        };
        assert_eq!(action.args[0].1, expected, "{value}");
        assert_eq!(encode_line(&event, &units).as_deref(), Ok(line.as_str()));
    }
}

/// The table of the demo pack: the product table with `rpm`.
fn demo_units() -> UnitTable {
    pack_unit_table(&[PackUnit {
        pack: type_name("demo"),
        unit: UnitDecl {
            symbol: "rpm".to_owned(),
            dimension: "demo.rotation".to_owned(),
            factor: decimal(1, 0),
        },
    }])
    .0
}

/// The action of `pass` with one argument that is `value`, and its line written.
fn argument(value: Value) -> Event {
    let action =
        first_place(|body| matches!(body, EventBody::Action(line) if !line.args.is_empty()));
    pass_event(action, |body| {
        if let EventBody::Action(line) = body {
            line.args.truncate(1);
            line.args[0].1 = value.into();
        }
    })
}

/// Every kind of value in the one spelling of `hbs_record.md` 4.5 and `hbs_wire.md` 4.1, written
/// by hand, `unit` included (S2-C decisions 31 item 10: the value's text is the unit symbol;
/// S2-C3 row j1 request 7: this package writes the `as` `unit` lines by hand).
/// Catches: a kind written without `as` or with another, `as` before `value`, a bool written as
/// a string, bytes in upper case, a unit written by its dimension, a value not read back.
#[test]
fn a_value_with_as_is_written_in_the_spelling_of_its_kind_and_read_back() {
    let units = demo_units();
    let rpm = match units.lookup("rpm") {
        Some(unit) => unit.clone(),
        None => panic!("the demo table has rpm"),
    };
    for (value, spelled) in [
        (
            Value::Text("say \"hi\"".to_owned()),
            r#"{"value":"say \"hi\"","as":"text"}"#,
        ),
        (Value::Int(-291), r#"{"value":"-291","as":"int"}"#),
        (Value::Bool(false), r#"{"value":false,"as":"bool"}"#),
        (
            Value::Bytes(vec![0x0a, 0xff]),
            r#"{"value":"0aff","as":"bytes"}"#,
        ),
        (Value::Bytes(Vec::new()), r#"{"value":"","as":"bytes"}"#),
        (
            Value::Address(536_870_912),
            r#"{"value":"536870912","as":"address"}"#,
        ),
        (
            Value::Path("../build/ecu_a/app.elf".to_owned()),
            r#"{"value":"../build/ecu_a/app.elf","as":"path"}"#,
        ),
        (Value::Role(name("main")), r#"{"value":"main","as":"role"}"#),
        (Value::Unit(unit("V")), r#"{"value":"V","as":"unit"}"#),
        (Value::Unit(rpm.clone()), r#"{"value":"rpm","as":"unit"}"#),
    ] {
        let context = format!("{value:?}");
        round_trip(&context, &argument(value), &units, &format!(":{spelled}"));
    }
    // A unit value names a unit of the table the line is written with: written with the
    // product table, `rpm` would be read back as nothing.
    refused_naming(
        "rpm with the product table",
        &argument(Value::Unit(rpm)),
        &UnitTable::product(),
        "rpm",
    );
}

/// A value with `as` is read in the standard spelling of its kind only, so that it is written
/// back as the same bytes (`hbs_record.md` 4.1, 4.5).
/// Catches: a number in another spelling read (it would be written back as other digits), bytes
/// in upper case or of odd length read, an `as` this version does not know read as some kind
/// (a record line has no place for an unknown spelling), a unit beside `as` taken, a unit value
/// with an empty symbol or a symbol that is no JSON string read as a unit value kept as
/// written.
#[test]
fn a_value_with_as_is_read_in_its_standard_spelling_only() {
    let Some(set) = TEXT_RUN_PASS.lines().nth(3) else {
        panic!("pass has no line 4");
    };
    let from = r#"{"value":"12","unit":"V"}"#;
    assert_eq!(set.matches(from).count(), 1, "{set}");
    for (value, field) in [
        (r#"{"value":"+5","as":"int"}"#, "value"),
        (r#"{"value":"05","as":"int"}"#, "value"),
        (r#"{"value":"-0","as":"int"}"#, "value"),
        (r#"{"value":"5","as":"bool"}"#, "value"),
        (r#"{"value":"true","as":"bool"}"#, "value"),
        (r#"{"value":"0A","as":"bytes"}"#, "value"),
        (r#"{"value":"0","as":"bytes"}"#, "value"),
        (r#"{"value":"-1","as":"address"}"#, "value"),
        (r#"{"value":"0x10","as":"address"}"#, "value"),
        (r#"{"value":"two words","as":"role"}"#, "value"),
        (r#"{"value":"","as":"unit"}"#, "value"),
        (r#"{"value":true,"as":"unit"}"#, "value"),
        (r#"{"value":7,"as":"text"}"#, "value"),
        (r#"{"value":"1.5","as":"float"}"#, "as"),
        (r#"{"value":"1","as":""}"#, "as"),
        (r#"{"value":"12","unit":"V","as":"int"}"#, "unit"),
    ] {
        let line = set.replacen(from, value, 1);
        assert_eq!(
            decode_line(&line, &UnitTable::product()).err(),
            Some(WireError::WrongType { field }),
            "{value}"
        );
    }
}

/// The header's `units` are read as written, not filtered (S2-C decisions 24 item 9 and 31
/// item 11, `hbs_wire.md` 8.1): a declaration `with_units` leaves out stays in the header, its
/// problem shows where the table is built, and a value in its symbol is kept as written.
/// Catches: a reader that drops or corrects a declaration, so that the problem no longer shows
/// in the header, or that reads a value in the refused symbol as a unit.
#[test]
fn the_headers_units_are_read_as_written_and_a_refused_one_keeps_its_values_as_written() {
    let Some(header) = TEXT_RUN_PASS.lines().next() else {
        panic!("pass has no first line");
    };
    let end = ",\"source\":\"simulated\"}";
    let units = ",\"units\":[{\"pack\":\"demo\",\"symbol\":\"rpm\",\"dimension\":\"demo.rotation\",\"factor\":\"1\"},{\"pack\":\"demo\",\"symbol\":\"krpm\",\"dimension\":\"demo.rotation\",\"factor\":\"-1000\"}]";
    let line = header.replacen(end, &format!("{units}{end}"), 1);
    let read = match decode_line(&line, &UnitTable::product()) {
        Ok(received) => received.value,
        Err(error) => panic!("{error:?}: {line}"),
    };
    let EventBody::Header(read_header) = &read.body else {
        panic!("a header");
    };
    let symbols: Vec<(&str, String)> = read_header
        .units
        .iter()
        .map(|declared| {
            (
                declared.unit.symbol.as_str(),
                declared.unit.factor.to_string(),
            )
        })
        .collect();
    assert_eq!(
        symbols,
        [("rpm", "1".to_owned()), ("krpm", "-1000".to_owned())]
    );
    assert_eq!(
        encode_line(&read, &UnitTable::product()).as_deref(),
        Ok(line.as_str())
    );
    let (table, problems) = hbs_wire::record::unit_table(read_header);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(table.lookup("rpm").is_some());
    assert_eq!(table.lookup("krpm"), None);
    // A value in the refused symbol is kept as written, with the header's table.
    let Some(set) = TEXT_RUN_PASS.lines().nth(3) else {
        panic!("pass has no line 4");
    };
    let in_krpm = set.replacen(
        r#"{"value":"12","unit":"V"}"#,
        r#"{"value":"12","unit":"krpm"}"#,
        1,
    );
    let event = match decode_line(&in_krpm, &table) {
        Ok(received) => received.value,
        Err(error) => panic!("{error:?}: {in_krpm}"),
    };
    let EventBody::Action(action) = &event.body else {
        panic!("line 4 of pass is an action");
    };
    assert_eq!(
        action.args[0].1,
        LineValue::UnknownUnit(UnknownUnit {
            value: decimal(12, 0),
            symbol: "krpm".to_owned(),
        })
    );
    assert_eq!(encode_line(&event, &table).as_deref(), Ok(in_krpm.as_str()));
}
