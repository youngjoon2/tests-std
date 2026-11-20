//! What contract 29b (S2-C2 row e2) fixed of protocol bundle B and of the value member `as`,
//! and what the store part of contract 29c fixed of the record's unit table (`hbs_wire.md` 4.1,
//! 8, 17):
//!
//! - the methods of bundle B with their spelling, direction, kind and class, the spelling
//!   tables `LogLevel` and `ValueKind`, and the bound `EVENT_ITEMS_MAX`, against hand-written
//!   literals;
//! - the stage stub of every bundle-B body and of the `data` and `ratings` conversions (S2-N12
//!   gives their bodies), decoded from hand-written bodies of the message table;
//! - until S2-N12 a value with `as` is not written and a received `as` is a member this
//!   version does not know, and an argument's value is a JSON string;
//! - the unit table of a record built from its own header.

use crate::support::raw;
use hbs_record::fixtures::events_pass;
use hbs_record::{EventBody, Header, PackUnit};
use hbs_schema::fixtures::{decimal, name, type_name, volts};
use hbs_schema::{
    ClockName, Dimension, Nanos, Origin, Rating, TimeInterval, TypeName, UnitDecl, UnitTable,
    Value, ValueType,
};
use hbs_wire::device::{
    ArgValue, Body, Credit, DataValue, Direction, EVENT_ITEMS_MAX, Event, EventItem, Invoke,
    Invoked, Log, LogLevel, Mark, Marked, MessageClass, MessageKind, Method, Outcome, Subscribe,
    Subscribed, Through, ValueFault, ValueKind, ValueOut, data_from_wire, data_to_wire,
    ratings_from_wire, ratings_to_wire,
};
use hbs_wire::record::unit_table;
use hbs_wire::{Known, RawJson, Received, WireError};
use std::fmt::Debug;

fn json(text: &str) -> RawJson {
    RawJson::new(raw(text))
}

fn virtual_now() -> TimeInterval {
    TimeInterval {
        earliest: Some(Nanos(5)),
        latest: Nanos(5),
    }
}

#[test]
fn the_methods_of_bundle_b_follow_those_of_bundle_a() {
    let spelled: Vec<&str> = Method::ALL.iter().map(Method::as_str).collect();
    assert_eq!(
        spelled,
        [
            "initialize",
            "device.open",
            "device.safe_plan",
            "device.invoke",
            "device.safe",
            "device.close",
            "shutdown",
            "sim.advance",
            "device.subscribe",
            "device.mark",
            "device.credit",
            "device.event",
            "log",
        ]
    );
    for (text, method) in [
        ("device.subscribe", Method::DeviceSubscribe),
        ("device.mark", Method::DeviceMark),
        ("device.credit", Method::DeviceCredit),
        ("device.event", Method::DeviceEvent),
        ("log", Method::Log),
    ] {
        assert_eq!(Method::parse(text), Some(method), "{text}");
    }
    for text in [
        "Log",
        "device.Event",
        "device.unsubscribe",
        "device.credits",
    ] {
        assert_eq!(Method::parse(text), None, "{text:?}");
    }
}

#[test]
fn every_method_has_its_direction_kind_and_class() {
    use Direction::{AdapterToHost as Up, HostToAdapter as Down};
    use MessageKind::{Notification, Request};
    let table: Vec<(&str, Direction, MessageKind, MessageClass)> = Method::ALL
        .iter()
        .map(|method| {
            (
                method.as_str(),
                method.direction(),
                method.kind(),
                method.class(),
            )
        })
        .collect();
    assert_eq!(
        table,
        [
            ("initialize", Down, Request, MessageClass::Normal),
            ("device.open", Down, Request, MessageClass::Normal),
            ("device.safe_plan", Down, Request, MessageClass::Normal),
            ("device.invoke", Down, Request, MessageClass::Normal),
            ("device.safe", Down, Request, MessageClass::Urgent),
            ("device.close", Down, Request, MessageClass::Normal),
            ("shutdown", Down, Request, MessageClass::Normal),
            ("sim.advance", Down, Request, MessageClass::Normal),
            ("device.subscribe", Down, Request, MessageClass::Normal),
            ("device.mark", Down, Request, MessageClass::Normal),
            ("device.credit", Down, Notification, MessageClass::Flow),
            ("device.event", Up, Notification, MessageClass::Normal),
            ("log", Up, Notification, MessageClass::Lossy),
        ]
    );
}

#[test]
fn log_levels_and_value_kinds_are_closed_tables() {
    let levels: Vec<&str> = LogLevel::ALL.iter().map(LogLevel::as_str).collect();
    assert_eq!(levels, ["error", "warn", "info", "debug"]);
    for level in LogLevel::ALL {
        assert_eq!(LogLevel::parse(level.as_str()), Some(level));
    }
    for text in ["", "Error", "warning", "trace", " info"] {
        assert_eq!(LogLevel::parse(text), None, "{text:?}");
    }
    let kinds: Vec<&str> = ValueKind::ALL.iter().map(ValueKind::as_str).collect();
    assert_eq!(
        kinds,
        ["text", "int", "bool", "bytes", "address", "path", "role"]
    );
    for kind in ValueKind::ALL {
        assert_eq!(ValueKind::parse(kind.as_str()), Some(kind));
    }
    for text in [
        "", "Text", "string", "float", "Path", "image", "word", "quantity", "unit",
    ] {
        assert_eq!(ValueKind::parse(text), None, "{text:?}");
    }
}

#[test]
fn one_event_message_holds_at_most_32_items() {
    assert_eq!(EVENT_ITEMS_MAX, 32);
}

/// The body is not written and the hand-written text is not read in this stage.
fn not_in_this_stage<T: Body + Debug + PartialEq>(body: &T, text: &str) {
    assert_eq!(
        body.encode().err(),
        Some(WireError::NotInThisStage),
        "{body:?}"
    );
    assert_eq!(
        T::decode(&raw(text)).err(),
        Some(WireError::NotInThisStage),
        "{text}"
    );
}

#[test]
fn the_bodies_of_bundle_b_are_not_in_this_stage() {
    // Each text is the body of the message table (`hbs_wire.md` 17.1), written by hand.
    not_in_this_stage(
        &Subscribe {
            device: "d1".to_owned(),
            endpoint: "twin".to_owned(),
            stream: "line".to_owned(),
            channel: Some("1".to_owned()),
            credit: 1,
        },
        r#"{"device":"d1","endpoint":"twin","stream":"line","channel":"1","credit":1}"#,
    );
    not_in_this_stage(
        &Subscribed {
            subscription: "u1".to_owned(),
        },
        r#"{"subscription":"u1"}"#,
    );
    not_in_this_stage(
        &Mark {
            subscription: "u1".to_owned(),
        },
        r#"{"subscription":"u1"}"#,
    );
    not_in_this_stage(
        &Marked {
            mark_seq: 0,
            t: virtual_now(),
            clock: Known::Known(ClockName::Virtual),
        },
        r#"{"mark_seq":0,"t":[5,5],"clock":"virtual"}"#,
    );
    not_in_this_stage(
        &Credit {
            subscription: "u1".to_owned(),
            credit: 1,
        },
        r#"{"subscription":"u1","credit":1}"#,
    );
    not_in_this_stage(
        &Event {
            subscription: "u1".to_owned(),
            seq: 1,
            items: vec![EventItem {
                t: virtual_now(),
                clock: Known::Known(ClockName::Virtual),
                origin: Known::Known(Origin::Measured),
                data: vec![(
                    "text".to_owned(),
                    DataValue {
                        value: json(r#""BOOT OK""#),
                        unit: None,
                        kind: Some(Known::Known(ValueKind::Text)),
                    },
                )],
            }],
            through: Some(Through {
                ns: 5,
                clock: Known::Known(ClockName::Virtual),
            }),
        },
        r#"{"subscription":"u1","seq":1,"items":[{"t":[5,5],"clock":"virtual","origin":"measured","data":{"text":{"value":"BOOT OK","as":"text"}}}],"through_ns":5,"clock":"virtual"}"#,
    );
    not_in_this_stage(
        &Log {
            level: Known::Known(LogLevel::Warn),
            text: "slow answer".to_owned(),
        },
        r#"{"level":"warn","text":"slow answer"}"#,
    );
}

#[test]
fn the_data_and_ratings_conversions_are_not_in_this_stage() {
    let units = UnitTable::product();
    let data = DataValue {
        value: json("\"291\""),
        unit: None,
        kind: Some(Known::Known(ValueKind::Int)),
    };
    assert_eq!(
        data_from_wire(&data, &ValueType::Int, &units),
        Err(ValueFault::NotInThisStage)
    );
    assert_eq!(
        data_to_wire(&Value::Int(291)),
        Err(WireError::NotInThisStage)
    );
    // The forms of `hbs_wire.md` 17.3: the elements `{kind, min?, max}` under `items`, `{}`
    // for no rating (a stage-1 session), and the stage-1 opaque example of `variants.lines`
    // (no rating and the unknown member `voltage`). The stub reads none of them.
    for ratings in [
        r#"{"items":[{"kind":"voltage","min":{"value":"0","unit":"V"},"max":{"value":"30","unit":"V"}},{"kind":"current","max":{"value":"5","unit":"A"}}]}"#,
        "{}",
        r#"{"voltage":{"value":"30","unit":"V"}}"#,
    ] {
        assert_eq!(
            ratings_from_wire(&json(ratings), &units),
            Err(WireError::NotInThisStage),
            "{ratings}"
        );
    }
    let rating = Rating {
        kind: name("voltage"),
        min: Some(volts(0, 0)),
        max: volts(30, 0),
    };
    assert_eq!(ratings_to_wire(&[rating]), Err(WireError::NotInThisStage));
    assert_eq!(ratings_to_wire(&[]), Err(WireError::NotInThisStage));
    // The stage stub is no answer about the dimension: the same for a quantity type.
    assert_eq!(
        data_from_wire(
            &DataValue {
                value: json("\"5\""),
                unit: Some("V".to_owned()),
                kind: None,
            },
            &ValueType::Quantity(Dimension::Voltage),
            &units
        ),
        Err(ValueFault::NotInThisStage)
    );
}

fn invoked_with(value: ValueOut) -> Invoked {
    Invoked {
        outcome: Known::Known(Outcome::Done),
        values: vec![("count".to_owned(), value)],
    }
}

fn invoke_with(arg: ArgValue) -> Invoke {
    Invoke {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        verb: "write32".to_owned(),
        channel: Some("1".to_owned()),
        args: vec![("count".to_owned(), arg)],
        deadline_ms: 5000,
    }
}

#[test]
fn a_value_with_as_is_not_written_and_a_received_as_is_not_known_yet() {
    let value = ValueOut {
        value: json("\"291\""),
        unit: None,
        kind: Some(Known::Known(ValueKind::Int)),
        origin: Known::Known(Origin::Measured),
        t: virtual_now(),
        clock: Known::Known(ClockName::Virtual),
    };
    assert!(matches!(
        invoked_with(value.clone()).encode(),
        Err(WireError::Unencodable { .. })
    ));
    let arg = ArgValue {
        value: json("\"291\""),
        unit: None,
        kind: Some(Known::Known(ValueKind::Int)),
    };
    assert!(matches!(
        invoke_with(arg).encode(),
        Err(WireError::Unencodable { .. })
    ));
    // Read: `as` is a member this version does not know, named by its path (S2-N12 reads it).
    let reply = r#"{"outcome":"done","values":{"count":{"value":"291","as":"int","origin":"measured","t":[5,5],"clock":"virtual"}}}"#;
    assert_eq!(
        Invoked::decode(&raw(reply)),
        Ok(Received {
            value: invoked_with(ValueOut {
                kind: None,
                ..value
            }),
            unknown_fields: vec!["values.count.as".to_owned()],
        })
    );
    let request = r#"{"device":"d1","endpoint":"twin","call":"c1","verb":"write32","channel":"1","args":{"count":{"value":"291","as":"int"}},"deadline_ms":5000}"#;
    assert_eq!(
        Invoke::decode(&raw(request)),
        Ok(Received {
            value: invoke_with(ArgValue {
                value: json("\"291\""),
                unit: None,
                kind: None,
            }),
            unknown_fields: vec!["args.count.as".to_owned()],
        })
    );
}

#[test]
fn an_argument_value_is_a_json_string_in_this_version() {
    for text in ["true", "291", "null", "[]"] {
        let arg = ArgValue {
            value: json(text),
            unit: None,
            kind: None,
        };
        assert!(
            matches!(
                invoke_with(arg).encode(),
                Err(WireError::Unencodable { .. })
            ),
            "{text}"
        );
        let request = format!(
            r#"{{"device":"d1","endpoint":"twin","call":"c1","verb":"write32","channel":"1","args":{{"count":{{"value":{text}}}}},"deadline_ms":5000}}"#
        );
        assert_eq!(
            Invoke::decode(&raw(&request)).err(),
            Some(WireError::WrongType { field: "value" }),
            "{text}"
        );
    }
    // The received text of a string is kept as it was received, escapes included: escapes
    // this crate's writer never writes (`\u0032` for `2`, `\/`, `\u00e9`, the upper-case
    // `\u001F`) stay, and writing the argument again gives the received bytes.
    let request = r#"{"device":"d1","endpoint":"twin","call":"c1","verb":"write32","channel":"1","args":{"count":{"value":"\u0032\/\u00e9\u001F"}},"deadline_ms":5000}"#;
    let received = match Invoke::decode(&raw(request)) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(
        received.value.args[0].1.value.get(),
        r#""\u0032\/\u00e9\u001F""#
    );
    match received.value.encode() {
        Ok(written) => assert_eq!(written.get(), request),
        Err(error) => panic!("{error:?}"),
    }
}

fn header_of_pass() -> Header {
    match &events_pass()[0].body {
        EventBody::Header(header) => header.clone(),
        other => panic!("the first event of pass is no header: {other:?}"),
    }
}

fn declared(symbol: &str, dimension: &str) -> UnitDecl {
    UnitDecl {
        symbol: symbol.to_owned(),
        dimension: dimension.to_owned(),
        factor: decimal(1, 0),
    }
}

#[test]
fn a_header_without_units_gives_the_product_table() {
    assert_eq!(
        unit_table(&header_of_pass()),
        (UnitTable::product(), Vec::new())
    );
}

#[test]
fn a_header_gives_its_unit_declarations_to_with_units_by_pack_in_header_order() {
    let mut header = header_of_pass();
    let demo = type_name("demo");
    let other = type_name("acme.relay8");
    header.units = vec![
        PackUnit {
            pack: demo.clone(),
            unit: declared("rpm", "demo.speed"),
        },
        PackUnit {
            pack: other.clone(),
            unit: declared("cyc", "acme.relay8.cycles"),
        },
        PackUnit {
            pack: demo.clone(),
            unit: declared("krpm", "demo.speed"),
        },
    ];
    // One entry per pack in the order the header first names it, each with its
    // declarations in header order: what `with_units` is given, written out by hand.
    let by_pack: [(&TypeName, &[UnitDecl]); 2] = [
        (
            &demo,
            &[
                declared("rpm", "demo.speed"),
                declared("krpm", "demo.speed"),
            ],
        ),
        (&other, &[declared("cyc", "acme.relay8.cycles")]),
    ];
    assert_eq!(
        unit_table(&header),
        UnitTable::product().with_units(&by_pack)
    );
}
