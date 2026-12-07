//! Protocol bundle B, the value member `as` and a record's unit table (contract 29b and the
//! store part of contract 29c; `hbs_wire.md` 4.1, 8.1, 17, 22), written by S2-C2 row e2 as
//! stage-stub tests and turned into body tests by S2-N12:
//!
//! - the methods of bundle B with their spelling, direction, kind and class, the spelling
//!   tables `LogLevel` and `ValueKind`, and the bound `EVENT_ITEMS_MAX`, against hand-written
//!   literals;
//! - every body of bundle B read from a hand-written body of the message table into its
//!   hand-written value and written back as the same bytes, with the rules of `hbs_wire.md` 5;
//! - the `data` and `ratings` conversions both ways;
//! - a value with `as` in `values` and `args` of bundle A, and an argument's value: a JSON
//!   string, or a JSON bool with `as`;
//! - the unit table of a record built from its own header, also with pack units.
//!
//! Each test names the slip it catches in its comment.

use crate::support::raw;
use hbs_record::fixtures::events_pass;
use hbs_record::{EventBody, Header, PackUnit};
use hbs_schema::fixtures::{decimal, name, type_name, volts};
use hbs_schema::{
    ClockName, Dimension, Nanos, Origin, Quantity, Rating, TimeInterval, TypeName, UnitDecl,
    UnitTable, Value, ValueType,
};
use hbs_wire::device::{
    ArgValue, Body, Credit, DataValue, Direction, EVENT_ITEMS_MAX, Event, EventItem, Invoke,
    Invoked, Log, LogLevel, Mark, Marked, MessageClass, MessageKind, Method, Outcome, Subscribe,
    Subscribed, Through, ValueFault, ValueKind, ValueOut, arg_from_wire, data_from_wire,
    data_to_wire, ratings_from_wire, ratings_to_wire, value_from_wire, value_out_to_wire,
    value_to_wire,
};
use hbs_wire::record::{pack_unit_table, unit_table};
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

/// Catches: a bundle-B method missing from the table, spelled another way, or a near name
/// taken for it.
#[test]
fn the_methods_of_bundle_b_follow_those_of_bundle_a() {
    let spelled: Vec<&str> = Method::ALL[..13].iter().map(Method::as_str).collect();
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

/// Catches: a notification taken for a request, a message on the wrong side, a class that
/// puts credit or log on another lane.
#[test]
fn every_method_has_its_direction_kind_and_class() {
    use Direction::{AdapterToHost as Up, HostToAdapter as Down};
    use MessageKind::{Notification, Request};
    let table: Vec<(&str, Direction, MessageKind, MessageClass)> = Method::ALL[..13]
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

/// The kinds of `as`: the seven of S2-C3 and `unit` (S2-C decisions 31 item 10).
/// Catches: a spelling missing from a table or spelled another way, a near spelling taken for
/// one.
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
        [
            "text", "int", "bool", "bytes", "address", "path", "role", "unit"
        ]
    );
    for kind in ValueKind::ALL {
        assert_eq!(ValueKind::parse(kind.as_str()), Some(kind));
    }
    for text in [
        "", "Text", "string", "float", "Path", "image", "word", "quantity", "Unit", "units",
    ] {
        assert_eq!(ValueKind::parse(text), None, "{text:?}");
    }
}

/// A body read from `text` is `value` with no unknown member, and `value` is written as
/// `text`.
fn same<T: Body + Clone + Debug + PartialEq>(value: &T, text: &str) {
    assert_eq!(
        T::decode(&raw(text)),
        Ok(Received {
            value: value.clone(),
            unknown_fields: Vec::new(),
        }),
        "{text}"
    );
    match value.encode() {
        Ok(written) => assert_eq!(written.get(), text),
        Err(error) => panic!("{value:?}: {error:?}"),
    }
}

fn item() -> EventItem {
    EventItem {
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
    }
}

/// Each text is the body of the message table (`hbs_wire.md` 17.1), written by hand.
/// Catches: a member read into the wrong field or not read, a member written in another order
/// or left out, `channel` or the watermark written when absent.
#[test]
fn every_body_of_bundle_b_is_read_into_its_value_and_written_as_its_bytes() {
    same(
        &Subscribe {
            device: "d1".to_owned(),
            endpoint: "twin".to_owned(),
            stream: "line".to_owned(),
            channel: Some("1".to_owned()),
            credit: 1,
        },
        r#"{"device":"d1","endpoint":"twin","stream":"line","channel":"1","credit":1}"#,
    );
    same(
        &Subscribe {
            device: "d4".to_owned(),
            endpoint: "twin".to_owned(),
            stream: "frame".to_owned(),
            channel: None,
            credit: 0,
        },
        r#"{"device":"d4","endpoint":"twin","stream":"frame","credit":0}"#,
    );
    same(
        &Subscribed {
            subscription: "u1".to_owned(),
        },
        r#"{"subscription":"u1"}"#,
    );
    same(
        &Mark {
            subscription: "u1".to_owned(),
        },
        r#"{"subscription":"u1"}"#,
    );
    same(
        &Marked {
            mark_seq: 0,
            t: virtual_now(),
            clock: Known::Known(ClockName::Virtual),
        },
        r#"{"mark_seq":0,"t":[5,5],"clock":"virtual"}"#,
    );
    same(
        &Marked {
            mark_seq: 7,
            t: TimeInterval {
                earliest: None,
                latest: Nanos(9),
            },
            clock: Known::Unrecognized("wall".to_owned()),
        },
        r#"{"mark_seq":7,"t":[null,9],"clock":"wall"}"#,
    );
    same(
        &Credit {
            subscription: "u1".to_owned(),
            credit: 3,
        },
        r#"{"subscription":"u1","credit":3}"#,
    );
    same(
        &Event {
            subscription: "u1".to_owned(),
            seq: 1,
            items: vec![item()],
            through: Some(Through {
                ns: 5,
                clock: Known::Known(ClockName::Virtual),
            }),
        },
        r#"{"subscription":"u1","seq":1,"items":[{"t":[5,5],"clock":"virtual","origin":"measured","data":{"text":{"value":"BOOT OK","as":"text"}}}],"through_ns":5,"clock":"virtual"}"#,
    );
    same(
        &Event {
            subscription: "u1".to_owned(),
            seq: 2,
            items: Vec::new(),
            through: None,
        },
        r#"{"subscription":"u1","seq":2,"items":[]}"#,
    );
    same(
        &Log {
            level: Known::Known(LogLevel::Warn),
            text: "slow answer".to_owned(),
        },
        r#"{"level":"warn","text":"slow answer"}"#,
    );
    same(
        &Log {
            level: Known::Unrecognized("trace".to_owned()),
            text: String::new(),
        },
        r#"{"level":"trace","text":""}"#,
    );
}

/// The rules of `hbs_wire.md` 5 on the bodies of bundle B.
/// Catches: a member that is missing read as a default, an unknown member dropped without its
/// path, a key twice taken, a known spelling held as unknown written as the known one, two
/// fields of one name written.
#[test]
fn what_a_bundle_b_body_does_not_hold_is_named() {
    assert_eq!(
        Subscribe::decode(&raw(r#"{"device":"d1","endpoint":"twin","stream":"line"}"#)).err(),
        Some(WireError::Missing { field: "credit" })
    );
    assert_eq!(
        Credit::decode(&raw(r#"{"subscription":"u1","credit":-1}"#)).err(),
        Some(WireError::WrongType { field: "credit" })
    );
    assert_eq!(
        Marked::decode(&raw(r#"{"mark_seq":0,"t":[5],"clock":"virtual"}"#)).err(),
        Some(WireError::WrongType { field: "t" })
    );
    assert_eq!(
        Log::decode(&raw(r#"{"level":"info","text":"a","text":"b"}"#)).err(),
        Some(WireError::DuplicateKey {
            key: "text".to_owned()
        })
    );
    let unknown = r#"{"subscription":"u1","seq":1,"items":[{"t":[5,5],"clock":"virtual","origin":"measured","data":{"text":{"value":"x","as":"text","lang":"en"}},"quality":"good"}],"dropped":2}"#;
    match Event::decode(&raw(unknown)) {
        Ok(received) => assert_eq!(
            received.unknown_fields,
            ["items.0.data.text.lang", "items.0.quality", "dropped"]
        ),
        Err(error) => panic!("{error:?}"),
    }
    let known_as_unknown = Log {
        level: Known::Unrecognized("info".to_owned()),
        text: "x".to_owned(),
    };
    assert!(matches!(
        known_as_unknown.encode(),
        Err(WireError::Unencodable { .. })
    ));
    let mut twice = item();
    twice.data.push(twice.data[0].clone());
    let event = Event {
        subscription: "u1".to_owned(),
        seq: 1,
        items: vec![twice],
        through: None,
    };
    assert!(matches!(event.encode(), Err(WireError::Unencodable { .. })));
}

/// The watermark and its clock come together (B15).
/// Catches: a watermark read without its clock (on some clock it does not name), a message
/// clock taken without a watermark.
#[test]
fn a_watermark_and_its_clock_come_together() {
    assert_eq!(
        Event::decode(&raw(
            r#"{"subscription":"u1","seq":1,"items":[],"through_ns":5}"#
        ))
        .err(),
        Some(WireError::Missing { field: "clock" })
    );
    assert_eq!(
        Event::decode(&raw(
            r#"{"subscription":"u1","seq":1,"items":[],"clock":"virtual"}"#
        ))
        .err(),
        Some(WireError::WrongType { field: "clock" })
    );
}

fn items(count: usize) -> String {
    let one = r#"{"t":[5,5],"clock":"virtual","origin":"measured","data":{}}"#;
    let all: Vec<&str> = (0..count).map(|_| one).collect();
    format!(
        r#"{{"subscription":"u1","seq":1,"items":[{}]}}"#,
        all.join(",")
    )
}

/// Catches: a bound other than 32, a message over it read or written.
#[test]
fn one_event_message_holds_at_most_32_items() {
    assert_eq!(EVENT_ITEMS_MAX, 32);
    let most = match Event::decode(&raw(&items(32))) {
        Ok(received) => received.value,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(most.items.len(), 32);
    assert!(most.encode().is_ok());
    assert_eq!(
        Event::decode(&raw(&items(33))).err(),
        Some(WireError::WrongType { field: "items" })
    );
    let mut over = most;
    over.items.push(over.items[0].clone());
    assert!(matches!(over.encode(), Err(WireError::Unencodable { .. })));
}

fn data(value: &str, unit: Option<&str>, kind: Option<ValueKind>) -> DataValue {
    DataValue {
        value: json(value),
        unit: unit.map(str::to_owned),
        kind: kind.map(Known::Known),
    }
}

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

/// Every kind of value in the spelling of `hbs_wire.md` 4.1, written by hand, and read back by
/// its declared type: `data_from_wire(data_to_wire(v)) == v` for every value type.
/// Catches: a kind written without `as` or with another, a bool written as a string, bytes in
/// upper case or with a separator, a unit written with its dimension, a value that does not
/// read back as itself.
#[test]
fn every_kind_of_value_is_spelled_once_and_read_back_by_its_type() {
    let units = demo_units();
    let rpm = match units.lookup("rpm") {
        Some(unit) => unit.clone(),
        None => panic!("the demo table has rpm"),
    };
    let cases = [
        (
            Value::Quantity(volts(125, 1)),
            ValueType::Quantity(Dimension::Voltage),
            data("\"12.5\"", Some("V"), None),
        ),
        (
            Value::Word(name("on")),
            ValueType::Enum(vec![name("off"), name("on")]),
            data("\"on\"", None, None),
        ),
        (
            Value::Int(-291),
            ValueType::Int,
            data("\"-291\"", None, Some(ValueKind::Int)),
        ),
        (
            Value::Bool(true),
            ValueType::Bool,
            data("true", None, Some(ValueKind::Bool)),
        ),
        (
            Value::Text("say \"hi\"".to_owned()),
            ValueType::Text,
            data(r#""say \"hi\"""#, None, Some(ValueKind::Text)),
        ),
        (
            Value::Bytes(vec![0x00, 0xab, 0x0f]),
            ValueType::Bytes,
            data("\"00ab0f\"", None, Some(ValueKind::Bytes)),
        ),
        (
            Value::Bytes(Vec::new()),
            ValueType::Bytes,
            data("\"\"", None, Some(ValueKind::Bytes)),
        ),
        (
            Value::Address(u64::MAX),
            ValueType::Address,
            data("\"18446744073709551615\"", None, Some(ValueKind::Address)),
        ),
        (
            Value::Path("build/ecu_a/app.elf".to_owned()),
            ValueType::Path,
            data("\"build/ecu_a/app.elf\"", None, Some(ValueKind::Path)),
        ),
        (
            Value::Path("../build/app.elf".to_owned()),
            ValueType::Image,
            data("\"../build/app.elf\"", None, Some(ValueKind::Path)),
        ),
        (
            Value::Role(name("main")),
            ValueType::Role(type_name("supply")),
            data("\"main\"", None, Some(ValueKind::Role)),
        ),
        (
            Value::Unit(rpm.clone()),
            ValueType::Unit,
            data("\"rpm\"", None, Some(ValueKind::Unit)),
        ),
        (
            Value::Quantity(Quantity {
                value: decimal(1200, 0),
                unit: rpm,
            }),
            ValueType::Quantity(Dimension::Pack(type_name("demo.rotation"))),
            data("\"1200\"", Some("rpm"), None),
        ),
    ];
    for (value, declared, spelled) in cases {
        assert_eq!(data_to_wire(&value).as_ref(), Ok(&spelled), "{value:?}");
        assert_eq!(
            data_from_wire(&spelled, &declared, &units),
            Ok(value.clone()),
            "{value:?}"
        );
    }
}

fn not_of_type(raw: &str) -> Result<Value, ValueFault> {
    Err(ValueFault::NotOfType {
        raw: raw.to_owned(),
    })
}

/// In `data` a value that is neither a quantity nor a word has `as` (S2-C decisions 23 item 1),
/// and an `as` names the kind of the declared type.
/// Catches: a value without `as` read by its declared type (a second form), an `as` of another
/// kind or an unknown one accepted, a quantity or word with `as` accepted, a unit outside the
/// table read, a number in another grammar refused.
#[test]
fn a_data_value_has_as_unless_it_is_a_quantity_or_a_word() {
    let units = UnitTable::product();
    for (value, declared) in [
        ("\"291\"", ValueType::Int),
        ("true", ValueType::Bool),
        ("\"BOOT OK\"", ValueType::Text),
        ("\"0102\"", ValueType::Bytes),
        ("\"4096\"", ValueType::Address),
        ("\"logs/a.txt\"", ValueType::Path),
        ("\"main\"", ValueType::Role(type_name("supply"))),
        ("\"V\"", ValueType::Unit),
    ] {
        assert_eq!(
            data_from_wire(&data(value, None, None), &declared, &units),
            not_of_type(value),
            "{value} without as"
        );
    }
    let int = |text: &str, kind: Option<Known<ValueKind>>| DataValue {
        value: json(text),
        unit: None,
        kind,
    };
    assert_eq!(
        data_from_wire(
            &int("\"291\"", Some(Known::Known(ValueKind::Text))),
            &ValueType::Int,
            &units
        ),
        not_of_type("\"291\"")
    );
    assert_eq!(
        data_from_wire(
            &int("\"1.5\"", Some(Known::Unrecognized("float".to_owned()))),
            &ValueType::Text,
            &units
        ),
        not_of_type("\"1.5\"")
    );
    // A device spells a number in the grammar of `Decimal::parse` (`hbs_wire.md` 4).
    assert_eq!(
        data_from_wire(
            &int("\"+12\"", Some(Known::Known(ValueKind::Int))),
            &ValueType::Int,
            &units
        ),
        Ok(Value::Int(12))
    );
    assert_eq!(
        data_from_wire(
            &data("\"12\"", Some("V"), Some(ValueKind::Int)),
            &ValueType::Int,
            &units
        ),
        not_of_type("\"12\"")
    );
    assert_eq!(
        data_from_wire(
            &data("\"on\"", None, Some(ValueKind::Text)),
            &ValueType::Enum(vec![name("on")]),
            &units
        ),
        not_of_type("\"on\"")
    );
    assert_eq!(
        data_from_wire(
            &data("\"rpm\"", None, Some(ValueKind::Unit)),
            &ValueType::Unit,
            &units
        ),
        Err(ValueFault::UnitUnknown {
            symbol: "rpm".to_owned()
        })
    );
    for (text, kind, declared) in [
        ("\"0A\"", ValueKind::Bytes, ValueType::Bytes),
        ("\"012\"", ValueKind::Bytes, ValueType::Bytes),
        ("\"-1\"", ValueKind::Address, ValueType::Address),
        ("\"1.5\"", ValueKind::Int, ValueType::Int),
        (
            "\"two words\"",
            ValueKind::Role,
            ValueType::Role(type_name("supply")),
        ),
        ("\"true\"", ValueKind::Bool, ValueType::Bool),
        ("7", ValueKind::Text, ValueType::Text),
    ] {
        assert_eq!(
            data_from_wire(&data(text, None, Some(kind)), &declared, &units),
            not_of_type(text),
            "{text} as {}",
            kind.as_str()
        );
    }
    // A quantity keeps its rules: no unit is `UnitMissing`, a unit of another dimension
    // `UnitUnknown`.
    assert_eq!(
        data_from_wire(
            &data("\"5\"", None, None),
            &ValueType::Quantity(Dimension::Voltage),
            &units
        ),
        Err(ValueFault::UnitMissing)
    );
    assert_eq!(
        data_from_wire(
            &data("\"5\"", Some("A"), None),
            &ValueType::Quantity(Dimension::Voltage),
            &units
        ),
        Err(ValueFault::UnitUnknown {
            symbol: "A".to_owned()
        })
    );
}

fn rating(kind: &str, min: Option<Quantity>, max: Quantity) -> Rating {
    Rating {
        kind: name(kind),
        min,
        max,
    }
}

fn ratings(text: &str, units: &UnitTable) -> Result<Received<Vec<Rating>>, WireError> {
    ratings_from_wire(&json(text), units)
}

/// The forms of `hbs_wire.md` 17.3, both ways: the elements `{kind, min?, max}` under `items`,
/// `{}` for no rating (a stage-1 session), and a pack unit read with a table that holds it.
/// Catches: a rating dropped, read in another order or with `min` and `max` swapped, `{}`
/// read as something, a missing `min` read as zero, a pack unit read with the product table,
/// a rating written in another form.
#[test]
fn the_ratings_of_an_endpoint_are_read_and_written_in_the_element_form() {
    let units = UnitTable::product();
    let two = r#"{"items":[{"kind":"voltage","min":{"value":"0","unit":"V"},"max":{"value":"30","unit":"V"}},{"kind":"current","max":{"value":"5","unit":"A"}}]}"#;
    let ampere = match units.lookup("A") {
        Some(unit) => unit.clone(),
        None => panic!("A is a product unit"),
    };
    let expected = vec![
        rating("voltage", Some(volts(0, 0)), volts(30, 0)),
        rating(
            "current",
            None,
            Quantity {
                value: decimal(5, 0),
                unit: ampere,
            },
        ),
    ];
    assert_eq!(
        ratings(two, &units),
        Ok(Received {
            value: expected.clone(),
            unknown_fields: Vec::new(),
        })
    );
    assert_eq!(ratings_to_wire(&expected), Ok(json(two)));
    assert_eq!(
        ratings("{}", &units),
        Ok(Received {
            value: Vec::new(),
            unknown_fields: Vec::new(),
        })
    );
    assert_eq!(ratings_to_wire(&[]), Ok(json("{}")));
    // A device spells a number in the grammar of `Decimal::parse`.
    let plus = r#"{"items":[{"kind":"voltage","max":{"value":"+30","unit":"V"}}]}"#;
    assert_eq!(
        ratings(plus, &units).map(|received| received.value),
        Ok(vec![rating("voltage", None, volts(30, 0))])
    );
    // A pack unit, with the table of the run that declares it (S2-C2 row e2 request 5).
    let speed = r#"{"items":[{"kind":"speed","max":{"value":"5000","unit":"rpm"}}]}"#;
    assert_eq!(
        ratings(speed, &units).err(),
        Some(WireError::WrongType { field: "unit" })
    );
    let demo = demo_units();
    let rpm = match demo.lookup("rpm") {
        Some(unit) => unit.clone(),
        None => panic!("the demo table has rpm"),
    };
    let fan = vec![rating(
        "speed",
        None,
        Quantity {
            value: decimal(5000, 0),
            unit: rpm,
        },
    )];
    assert_eq!(
        ratings(speed, &demo).map(|received| received.value),
        Ok(fan.clone())
    );
    assert_eq!(ratings_to_wire(&fan), Ok(json(speed)));
}

/// What a `ratings` content does not hold is named (`hbs_wire.md` 5, 17.3).
/// Catches: the stage-1 opaque example read as a rating (`voltage` is no member of the form), an
/// unknown member dropped or named by another path, an empty `items` taken for none, a kind
/// twice taken, a kind twice found only after every element is read (a later element's fault
/// given in its place), a missing member or a wrong type read as a default.
#[test]
fn what_a_ratings_content_does_not_hold_is_named() {
    let units = UnitTable::product();
    assert_eq!(
        ratings(r#"{"voltage":{"value":"30","unit":"V"}}"#, &units),
        Ok(Received {
            value: Vec::new(),
            unknown_fields: vec!["voltage".to_owned()],
        })
    );
    let unknown = r#"{"items":[{"kind":"voltage","max":{"value":"30","unit":"V","quality":"good"},"extra":1}],"source":"datasheet"}"#;
    assert_eq!(
        ratings(unknown, &units).map(|received| received.unknown_fields),
        Ok(vec![
            "items.0.max.quality".to_owned(),
            "items.0.extra".to_owned(),
            "source".to_owned()
        ])
    );
    for (text, error) in [
        ("[]", WireError::WrongType { field: "ratings" }),
        ("\"none\"", WireError::WrongType { field: "ratings" }),
        (r#"{"items":[]}"#, WireError::WrongType { field: "items" }),
        (r#"{"items":{}}"#, WireError::WrongType { field: "items" }),
        (
            r#"{"items":["voltage"]}"#,
            WireError::WrongType { field: "items" },
        ),
        (
            r#"{"items":[{"max":{"value":"30","unit":"V"}}]}"#,
            WireError::Missing { field: "kind" },
        ),
        (
            r#"{"items":[{"kind":"Volt age","max":{"value":"30","unit":"V"}}]}"#,
            WireError::WrongType { field: "kind" },
        ),
        (
            r#"{"items":[{"kind":"voltage"}]}"#,
            WireError::Missing { field: "max" },
        ),
        (
            r#"{"items":[{"kind":"voltage","max":{"unit":"V"}}]}"#,
            WireError::Missing { field: "value" },
        ),
        (
            r#"{"items":[{"kind":"voltage","max":{"value":"30"}}]}"#,
            WireError::Missing { field: "unit" },
        ),
        (
            r#"{"items":[{"kind":"voltage","max":{"value":"thirty","unit":"V"}}]}"#,
            WireError::WrongType { field: "value" },
        ),
        (
            r#"{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},{"kind":"voltage","max":{"value":"20","unit":"V"}}]}"#,
            WireError::DuplicateKey {
                key: "voltage".to_owned(),
            },
        ),
        (
            r#"{"items":[{"kind":"voltage","kind":"current","max":{"value":"30","unit":"V"}}]}"#,
            WireError::DuplicateKey {
                key: "kind".to_owned(),
            },
        ),
        // The kind given twice is found where its second element is read: a fault of an
        // element after it does not stand in its place (`hbs_wire.md` 16 row 47).
        (
            r#"{"items":[{"kind":"voltage","max":{"value":"1","unit":"V"}},{"kind":"voltage","max":{"value":"2","unit":"V"}},{"kind":"current"}]}"#,
            WireError::DuplicateKey {
                key: "voltage".to_owned(),
            },
        ),
    ] {
        assert_eq!(ratings(text, &units).err(), Some(error), "{text}");
    }
    let twice = [
        rating("voltage", None, volts(30, 0)),
        rating("voltage", None, volts(20, 0)),
    ];
    assert!(matches!(
        ratings_to_wire(&twice),
        Err(WireError::Unencodable { .. })
    ));
}

fn invoked_with(value: ValueOut) -> Invoked {
    Invoked {
        outcome: Known::Known(Outcome::Done),
        values: vec![("count".to_owned(), value)],
        basis: None,
        artifacts: None,
    }
}

fn invoke_with(arg: ArgValue) -> Invoke {
    Invoke {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        verb: "write32".to_owned(),
        channel: Some("1".to_owned()),
        args: vec![("count".to_owned(), arg.into())],
        deadline_ms: 5000,
        artifact_dir: None,
    }
}

/// The argument at `at` of a call, which is a value.
pub fn argument(call: &Invoke, at: usize) -> &ArgValue {
    match call.args[at].1.value() {
        Some(value) => value,
        None => panic!("a marker: {call:?}"),
    }
}

fn request(value: &str) -> String {
    format!(
        r#"{{"device":"d1","endpoint":"twin","call":"c1","verb":"write32","channel":"1","args":{{"count":{value}}},"deadline_ms":5000}}"#
    )
}

/// `as` in `values` and `args` of bundle A (`hbs_wire.md` 4.1): after `value` and `unit`,
/// read into `kind` and written back; an unknown spelling is kept.
/// Catches: `as` reported as an unknown member (the reading before S2-N12), written in another
/// place or dropped, an unknown spelling replaced, a known one held as unknown written.
#[test]
fn a_value_with_as_is_read_and_written_in_values_and_args() {
    let value = ValueOut {
        value: json("\"291\""),
        unit: None,
        kind: Some(Known::Known(ValueKind::Int)),
        origin: Known::Known(Origin::Measured),
        t: virtual_now(),
        clock: Known::Known(ClockName::Virtual),
    };
    same(
        &invoked_with(value.clone()),
        r#"{"outcome":"done","values":{"count":{"value":"291","as":"int","origin":"measured","t":[5,5],"clock":"virtual"}}}"#,
    );
    let float = ValueOut {
        value: json("\"1.5\""),
        kind: Some(Known::Unrecognized("float".to_owned())),
        ..value.clone()
    };
    same(
        &invoked_with(float),
        r#"{"outcome":"done","values":{"count":{"value":"1.5","as":"float","origin":"measured","t":[5,5],"clock":"virtual"}}}"#,
    );
    let held = ValueOut {
        kind: Some(Known::Unrecognized("int".to_owned())),
        ..value
    };
    assert!(matches!(
        invoked_with(held).encode(),
        Err(WireError::Unencodable { .. })
    ));
    let arg = ArgValue {
        value: json("\"291\""),
        unit: None,
        kind: Some(Known::Known(ValueKind::Int)),
    };
    same(&invoke_with(arg), &request(r#"{"value":"291","as":"int"}"#));
    let flag = ArgValue {
        value: json("true"),
        unit: None,
        kind: Some(Known::Known(ValueKind::Bool)),
    };
    same(
        &invoke_with(flag),
        &request(r#"{"value":true,"as":"bool"}"#),
    );
    let quantity = ArgValue {
        value: json("\"12\""),
        unit: Some("V".to_owned()),
        kind: None,
    };
    same(
        &invoke_with(quantity),
        &request(r#"{"value":"12","unit":"V"}"#),
    );
}

/// An argument's value is a JSON string, or a JSON bool in an argument with `as` (`hbs_wire.md`
/// 4.1): a stage-1 argument was always a string.
/// Catches: a number, `null` or an array taken as an argument, a bool without `as` read (stage
/// 1 refused it), the received escapes of a string rewritten.
#[test]
fn an_argument_value_is_a_json_string_or_a_bool_with_as() {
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
        assert_eq!(
            Invoke::decode(&raw(&request(&format!(r#"{{"value":{text}}}"#)))).err(),
            Some(WireError::WrongType { field: "value" }),
            "{text}"
        );
    }
    for text in ["291", "null", "[]"] {
        let arg = ArgValue {
            value: json(text),
            unit: None,
            kind: Some(Known::Known(ValueKind::Int)),
        };
        assert!(
            matches!(
                invoke_with(arg).encode(),
                Err(WireError::Unencodable { .. })
            ),
            "{text} with as"
        );
        assert_eq!(
            Invoke::decode(&raw(&request(&format!(r#"{{"value":{text},"as":"int"}}"#)))).err(),
            Some(WireError::WrongType { field: "value" }),
            "{text} with as"
        );
    }
    // The received text of a string is kept as it was received, escapes included: escapes
    // this crate's writer never writes (`\u0032` for `2`, `\/`, `\u00e9` for `é`, the
    // upper-case `\u001F`) stay, and writing the argument again gives the received bytes.
    // The request is pure ASCII: no printable character stands for its own escape.
    let request = request(r#"{"value":"\u0032\/\u00e9\u001F"}"#);
    assert!(request.is_ascii(), "{request}");
    let received = match Invoke::decode(&raw(&request)) {
        Ok(received) => received,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(
        argument(&received.value, 0).value.get(),
        r#""\u0032\/\u00e9\u001F""#
    );
    match received.value.encode() {
        Ok(written) => assert_eq!(written.get(), request),
        Err(error) => panic!("{error:?}"),
    }
}

/// A unit value (`Value::Unit`, `as` `unit`, S2-C decisions 31 item 10) in the three places of
/// a body, each written by hand as `{"value":"<symbol>","as":"unit"}`: an argument of
/// `device.invoke`, a value of its result and a field of a `device.event` item. Each is built by
/// the function of its side and read back by the declared type `Unit` with a table that holds
/// the symbol.
/// Catches: a unit value written with a `unit` member, without `as` or with another kind, its
/// symbol written as another text, one of the three places spelling it another way, or a unit
/// value read back as another unit.
#[test]
fn a_unit_value_is_spelled_with_as_unit_in_args_values_and_data() {
    let units = UnitTable::product();
    let volt = match units.lookup("V") {
        Some(unit) => unit.clone(),
        None => panic!("V is a product unit"),
    };
    let value = Value::Unit(volt);
    let arg = match value_to_wire(&value) {
        Ok(arg) => arg,
        Err(error) => panic!("{error:?}"),
    };
    same(
        &invoke_with(arg.clone()),
        &request(r#"{"value":"V","as":"unit"}"#),
    );
    assert_eq!(
        arg_from_wire(&arg, &ValueType::Unit, &units),
        Ok(value.clone())
    );
    let out = match value_out_to_wire(&value, Origin::Measured, virtual_now(), ClockName::Virtual) {
        Ok(out) => out,
        Err(error) => panic!("{error:?}"),
    };
    same(
        &invoked_with(out.clone()),
        r#"{"outcome":"done","values":{"count":{"value":"V","as":"unit","origin":"measured","t":[5,5],"clock":"virtual"}}}"#,
    );
    assert_eq!(
        value_from_wire(&out, &ValueType::Unit, &units),
        Ok(value.clone())
    );
    let field = match data_to_wire(&value) {
        Ok(field) => field,
        Err(error) => panic!("{error:?}"),
    };
    let mut one = item();
    one.data = vec![("unit".to_owned(), field.clone())];
    same(
        &Event {
            subscription: "u1".to_owned(),
            seq: 1,
            items: vec![one],
            through: None,
        },
        r#"{"subscription":"u1","seq":1,"items":[{"t":[5,5],"clock":"virtual","origin":"measured","data":{"unit":{"value":"V","as":"unit"}}}]}"#,
    );
    assert_eq!(data_from_wire(&field, &ValueType::Unit, &units), Ok(value));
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

/// Catches: a header without units that gives a table other than the product's.
#[test]
fn a_header_without_units_gives_the_product_table() {
    assert_eq!(
        unit_table(&header_of_pass()),
        (UnitTable::product(), Vec::new())
    );
}

/// Catches: declarations given to `with_units` in another grouping or order, or one call per
/// declaration (two packs would then not see each other's symbols).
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

/// The table of a header with pack units holds them; a declaration `with_units` leaves out is
/// a problem of the list and not in the table (S2-C2 row e2 request 5: the table argument with
/// pack units).
/// Catches: a header's units dropped from its table, a refused declaration put in the table.
#[test]
fn a_header_with_pack_units_gives_a_table_that_holds_them() {
    let mut header = header_of_pass();
    header.units = vec![
        PackUnit {
            pack: type_name("demo"),
            unit: declared("rpm", "demo.rotation"),
        },
        PackUnit {
            pack: type_name("demo"),
            unit: declared("V", "voltage"),
        },
    ];
    let (table, problems) = unit_table(&header);
    let rpm = table.lookup("rpm");
    assert!(
        matches!(rpm, Some(unit) if unit.dimension == Dimension::Pack(type_name("demo.rotation"))),
        "{rpm:?}"
    );
    // `V` is a product symbol: the declaration is refused, the product's `V` stays.
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(table.lookup("V"), UnitTable::product().lookup("V"));
}
