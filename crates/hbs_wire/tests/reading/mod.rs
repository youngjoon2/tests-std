//! The reading rules of `hbs_wire.md` 5, one case at least for each: a text that is not one
//! JSON object, a key twice at any depth, a missing member and a member of the wrong JSON type
//! (each naming the member), integers that are not plain non-negative integers in range,
//! spellings this version does not know (kept, never replaced), unknown members reported by
//! their paths in the order they were received, insignificant white space accepted, and
//! decimals that never pass through a floating-point number. Also what the writer refuses
//! because reading it back would not give the same value.

use crate::support::raw;
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, UnitTable, Value, ValueType};
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Empty, ErrorKind, ErrorObject, Initialize,
    Invoke, Invoked, OpenMode, Outcome, SafeDone, SimAdvance, ValueOut, value_from_wire,
};
use hbs_wire::{Known, RawJson, Received, WireError};
use std::fmt::Debug;

fn decode<T: Body>(text: &str) -> Result<Received<T>, WireError> {
    T::decode(&raw(text))
}

fn value<T: Body + Debug>(text: &str) -> T {
    match decode::<T>(text) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{text}");
            received.value
        }
        Err(error) => panic!("{text}: {error:?}"),
    }
}

fn unknown_of<T: Body + Debug>(text: &str) -> Vec<String> {
    match decode::<T>(text) {
        Ok(received) => received.unknown_fields,
        Err(error) => panic!("{text}: {error:?}"),
    }
}

fn error_of<T: Body + Debug>(text: &str) -> WireError {
    match decode::<T>(text) {
        Ok(received) => panic!("{text}: read as {:?}", received.value),
        Err(error) => error,
    }
}

fn missing(field: &'static str) -> WireError {
    WireError::Missing { field }
}

fn wrong(field: &'static str) -> WireError {
    WireError::WrongType { field }
}

const INVOKE: &str = r#""device":"d1","endpoint":"twin","call":"c1","verb":"set""#;

#[test]
fn a_text_that_is_not_one_json_object_is_not_an_object() {
    // A body is one JSON value already; it must be an object.
    for text in ["null", "[]", "[{}]", "\"device\"", "1", "true"] {
        assert_eq!(
            decode::<Empty>(text).err(),
            Some(WireError::NotObject),
            "{text}"
        );
    }
    // A text that is no JSON, or holds more after its object, never becomes a body (`RawValue`
    // refuses it); the record reader takes text, so it is held against these here.
    for text in [
        "",
        "{",
        "{}x",
        "{} {}",
        "{\"device\":\"d1\"},",
        "{'device':'d1'}",
    ] {
        assert_eq!(
            hbs_wire::record::decode_line(text, &UnitTable::product()).err(),
            Some(WireError::NotObject),
            "{text:?}"
        );
    }
}

#[test]
fn insignificant_white_space_is_accepted_and_never_written() {
    let close: Close = value(" \n\t{ \"device\" :\r\n \"d1\" } ");
    assert_eq!(close.device, "d1");
    let written = match close.encode() {
        Ok(written) => written,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(written.get(), r#"{"device":"d1"}"#);
    // An opaque member keeps its own text, white space inside it included.
    let open: DeviceOpen = value(
        r#"{"instance":"main","driver":"sim","address":"sim:main","settings": { "a" : 1 } ,"mode":"normal","deadline_ms":5000}"#,
    );
    assert_eq!(open.settings.get(), r#"{ "a" : 1 }"#);
}

#[test]
fn a_key_twice_in_one_object_at_any_depth_is_refused_and_no_value_is_chosen() {
    assert_eq!(
        error_of::<Close>(r#"{"device":"d1","device":"d2"}"#),
        WireError::DuplicateKey {
            key: "device".to_owned()
        }
    );
    assert_eq!(
        error_of::<Initialize>(
            r#"{"protocol":1,"host":{"name":"hbs","name":"x","version":"1"},"manifest_sha256":"a"}"#
        ),
        WireError::DuplicateKey {
            key: "name".to_owned()
        }
    );
    // Two arguments of one name: no argument is chosen.
    assert_eq!(
        error_of::<Invoke>(&format!(
            r#"{{{INVOKE},"args":{{"v":{{"value":"1"}},"v":{{"value":"2"}}}},"deadline_ms":1}}"#
        )),
        WireError::DuplicateKey {
            key: "v".to_owned()
        }
    );
    // Inside an opaque member, and between two members this version does not know.
    assert_eq!(
        error_of::<DeviceOpen>(
            r#"{"instance":"main","driver":"sim","address":"a","settings":{"x":[{"k":1,"k":1}]},"mode":"normal","deadline_ms":1}"#
        ),
        WireError::DuplicateKey {
            key: "k".to_owned()
        }
    );
    assert_eq!(
        error_of::<Empty>(r#"{"later":1,"later":2}"#),
        WireError::DuplicateKey {
            key: "later".to_owned()
        }
    );
    // The first repeated key in the text is the one named.
    assert_eq!(
        error_of::<Empty>(r#"{"a":{"x":1,"x":2},"b":1,"b":2}"#),
        WireError::DuplicateKey {
            key: "x".to_owned()
        }
    );
}

#[test]
fn a_missing_member_is_named() {
    assert_eq!(error_of::<Close>("{}"), missing("device"));
    assert_eq!(
        error_of::<Initialize>(r#"{"protocol":1,"host":{"name":"hbs"},"manifest_sha256":"a"}"#),
        missing("version")
    );
    assert_eq!(
        error_of::<Invoke>(&format!(r#"{{{INVOKE},"args":{{}}}}"#)),
        missing("deadline_ms")
    );
    assert_eq!(
        error_of::<Invoke>(&format!(
            r#"{{{INVOKE},"args":{{"v":{{"unit":"V"}}}},"deadline_ms":1}}"#
        )),
        missing("value")
    );
    assert_eq!(
        error_of::<Invoked>(
            r#"{"outcome":"done","values":{"v":{"value":"1","origin":"measured","t":[0,0]}}}"#
        ),
        missing("clock")
    );
    assert_eq!(
        error_of::<DeviceOpened>(r#"{"device":"d1","endpoints":[],"sent":[]}"#),
        missing("identity")
    );
    assert_eq!(
        error_of::<ErrorObject>(r#"{"code":1,"message":"not_sent","data":{}}"#),
        missing("kind")
    );
}

#[test]
fn a_member_of_the_wrong_json_type_is_named() {
    assert_eq!(error_of::<Close>(r#"{"device":1}"#), wrong("device"));
    assert_eq!(error_of::<Close>(r#"{"device":null}"#), wrong("device"));
    assert_eq!(
        error_of::<Initialize>(r#"{"protocol":1,"host":"hbs","manifest_sha256":"a"}"#),
        wrong("host")
    );
    assert_eq!(
        error_of::<Invoke>(&format!(r#"{{{INVOKE},"args":[],"deadline_ms":1}}"#)),
        wrong("args")
    );
    assert_eq!(
        error_of::<Invoke>(&format!(
            r#"{{{INVOKE},"args":{{"v":"1"}},"deadline_ms":1}}"#
        )),
        wrong("args")
    );
    assert_eq!(
        error_of::<Invoke>(&format!(
            r#"{{{INVOKE},"args":{{"v":{{"value":1}}}},"deadline_ms":1}}"#
        )),
        wrong("value")
    );
    // An optional member written as `null` is not a value of its type.
    assert_eq!(
        error_of::<Invoke>(&format!(
            r#"{{{INVOKE},"channel":null,"args":{{}},"deadline_ms":1}}"#
        )),
        wrong("channel")
    );
    assert_eq!(
        error_of::<DeviceOpened>(
            r#"{"device":"d1","identity":"EXAMPLE","endpoints":[],"sent":[]}"#
        ),
        wrong("identity")
    );
    assert_eq!(
        error_of::<DeviceOpened>(
            r#"{"device":"d1","identity":null,"endpoints":[{"id":"e","type":"t","groups":[1],"channels":[],"ratings":{}}],"sent":[]}"#
        ),
        wrong("groups")
    );
    assert_eq!(
        error_of::<DeviceOpened>(r#"{"device":"d1","identity":null,"endpoints":["e"],"sent":[]}"#),
        wrong("endpoints")
    );
    assert_eq!(
        error_of::<SafeDone>(r#"{"channels":[{"endpoint":"e","channel":"1","commanded":"true"}]}"#),
        wrong("commanded")
    );
    assert_eq!(
        error_of::<Invoked>(r#"{"outcome":1,"values":{}}"#),
        wrong("outcome")
    );
}

#[test]
fn an_integer_member_is_a_plain_non_negative_json_integer_in_range() {
    let advance = |to: &str| decode::<SimAdvance>(&format!(r#"{{"to_ns":{to}}}"#));
    for good in ["0", "1", "18446744073709551615"] {
        let to_ns = match advance(good) {
            Ok(received) => received.value.to_ns,
            Err(error) => panic!("{good}: {error:?}"),
        };
        assert_eq!(to_ns.to_string(), good);
    }
    for bad in [
        "1.0",
        "1e3",
        "1E3",
        "-1",
        "-0",
        "18446744073709551616",
        "\"1\"",
        "true",
        "null",
    ] {
        assert_eq!(advance(bad).err(), Some(wrong("to_ns")), "{bad}");
    }
    let protocol = |p: &str| {
        decode::<Initialize>(&format!(
            r#"{{"protocol":{p},"host":{{"name":"a","version":"b"}},"manifest_sha256":"c"}}"#
        ))
    };
    assert!(protocol("4294967295").is_ok());
    assert_eq!(protocol("4294967296").err(), Some(wrong("protocol")));
    // The error code is a JSON integer of either sign.
    let code = |c: &str| {
        decode::<ErrorObject>(&format!(
            r#"{{"code":{c},"message":"io","data":{{"kind":"io"}}}}"#
        ))
    };
    for good in [
        "-32601",
        "0",
        "7",
        "9223372036854775807",
        "-9223372036854775808",
    ] {
        let read = match code(good) {
            Ok(received) => received.value.code,
            Err(error) => panic!("{good}: {error:?}"),
        };
        assert_eq!(read.to_string(), good);
    }
    for bad in ["1.0", "1e2", "9223372036854775808", "\"4\""] {
        assert_eq!(code(bad).err(), Some(wrong("code")), "{bad}");
    }
}

#[test]
fn a_time_is_two_integers_or_null_and_an_integer() {
    let t = |t: &str| {
        decode::<Invoked>(&format!(
            r#"{{"outcome":"done","values":{{"v":{{"value":"1","unit":"V","origin":"measured","t":{t},"clock":"virtual"}}}}}}"#
        ))
    };
    let read = |text: &str| match t(text) {
        Ok(received) => received.value.values[0].1.t,
        Err(error) => panic!("{text}: {error:?}"),
    };
    assert_eq!(
        read("[1,2]"),
        TimeInterval {
            earliest: Some(Nanos(1)),
            latest: Nanos(2)
        }
    );
    assert_eq!(
        read("[null,2]"),
        TimeInterval {
            earliest: None,
            latest: Nanos(2)
        }
    );
    // The order of the ends is carried as received.
    assert_eq!(
        read("[5,2]"),
        TimeInterval {
            earliest: Some(Nanos(5)),
            latest: Nanos(2)
        }
    );
    for bad in [
        "[]",
        "[1]",
        "[1,2,3]",
        "[1,null]",
        "[null,null]",
        "\"0\"",
        "{}",
        "[1.5,2]",
    ] {
        assert_eq!(t(bad).err(), Some(wrong("t")), "{bad}");
    }
}

#[test]
fn a_spelling_this_version_does_not_know_is_kept_as_received() {
    let open = |mode: &str| {
        value::<DeviceOpen>(&format!(
            r#"{{"instance":"m","driver":"d","address":"a","settings":{{}},"mode":"{mode}","deadline_ms":1}}"#
        ))
        .mode
    };
    assert_eq!(open("normal"), Known::Known(OpenMode::Normal));
    assert_eq!(open("safe_only"), Known::Known(OpenMode::SafeOnly));
    // Letter case counts, and no known value stands in for an unknown one.
    for other in ["Normal", "standby", "safe-only", ""] {
        assert_eq!(
            open(other),
            Known::Unrecognized(other.to_owned()),
            "{other}"
        );
    }
    let invoked: Invoked = value(
        r#"{"outcome":"Done","values":{"v":{"value":"1","origin":"Measured","t":[0,0],"clock":"wall"}}}"#,
    );
    assert_eq!(invoked.outcome, Known::Unrecognized("Done".to_owned()));
    assert_eq!(
        invoked.values[0].1.origin,
        Known::Unrecognized("Measured".to_owned())
    );
    assert_eq!(
        invoked.values[0].1.clock,
        Known::Unrecognized("wall".to_owned())
    );
    let error: ErrorObject = value(r#"{"code":2,"message":"io","data":{"kind":"not-sent"}}"#);
    // `code` and `message` are kept as received; the meaning is `data.kind` alone.
    assert_eq!((error.code, error.message.as_str()), (2, "io"));
    assert_eq!(error.data.kind, Known::Unrecognized("not-sent".to_owned()));
    let done: Invoked = value(r#"{"outcome":"rejected","values":{}}"#);
    assert_eq!(done.outcome, Known::Known(Outcome::Rejected));
}

#[test]
fn unknown_members_are_reported_by_path_in_the_order_received() {
    assert_eq!(
        unknown_of::<Initialize>(
            r#"{"zzz":1,"protocol":1,"host":{"name":"hbs","q":[1],"version":"1"},"manifest_sha256":"a","aaa":{}}"#
        ),
        ["zzz", "host.q", "aaa"]
    );
    assert_eq!(
        unknown_of::<DeviceOpened>(
            r#"{"device":"d1","identity":null,"endpoints":[{"id":"e","type":"t","groups":[],"channels":[],"ratings":{}},{"extra":true,"id":"f","type":"t","groups":[],"channels":[],"ratings":{}}],"sent":[]}"#
        ),
        ["endpoints.1.extra"]
    );
    assert_eq!(
        unknown_of::<Invoke>(&format!(
            r#"{{{INVOKE},"args":{{"v":{{"value":"1","note":"x"}}}},"deadline_ms":1,"trace":"t"}}"#
        )),
        ["args.v.note", "trace"]
    );
    assert_eq!(
        unknown_of::<ErrorObject>(
            r#"{"code":4,"message":"io","data":{"kind":"io","errno":5},"retry":false}"#
        ),
        ["data.errno", "retry"]
    );
    // The inside of an opaque member has no shape, so it holds no unknown member.
    assert_eq!(
        unknown_of::<DeviceOpen>(
            r#"{"instance":"m","driver":"d","address":"a","settings":{"anything":{"deep":1}},"target":{"x":1},"mode":"normal","deadline_ms":1}"#
        ),
        Vec::<String>::new()
    );
    // Every member of an empty body is unknown.
    assert_eq!(unknown_of::<Empty>(r#"{"b":1,"a":2}"#), ["b", "a"]);
}

#[test]
fn objects_nested_beyond_the_reading_depth_are_not_read() {
    let nested = |depth: usize| {
        format!(
            r#"{{"instance":"m","driver":"d","address":"a","settings":{}1{},"mode":"normal","deadline_ms":1}}"#,
            "[".repeat(depth),
            "]".repeat(depth)
        )
    };
    // The body object is depth 1; the settings may nest to depth 128 in all.
    assert!(decode::<DeviceOpen>(&nested(127)).is_ok());
    assert_eq!(
        decode::<DeviceOpen>(&nested(128)).err(),
        Some(WireError::NotObject)
    );
    assert_eq!(
        hbs_wire::record::decode_line(
            &format!("{{\"k\":{}1{}}}", "[".repeat(10_000), "]".repeat(10_000)),
            &UnitTable::product()
        )
        .err(),
        Some(WireError::NotObject)
    );
}

#[test]
fn a_decimal_never_passes_through_a_floating_point_number() {
    let digits = "0.100000000000000000000000000001";
    let invoked: Invoked = value(&format!(
        r#"{{"outcome":"done","values":{{"v":{{"value":"{digits}","unit":"V","origin":"measured","t":[0,0],"clock":"virtual"}}}}}}"#
    ));
    let out = &invoked.values[0].1;
    assert_eq!(out.value.get(), format!("\"{digits}\""));
    let read = value_from_wire(
        out,
        &ValueType::Quantity(hbs_schema::Dimension::Voltage),
        &UnitTable::product(),
    );
    let Ok(Value::Quantity(quantity)) = read else {
        panic!("{read:?}");
    };
    assert_eq!(quantity.value.to_string(), digits);
    assert_eq!(quantity.value.scale(), 30);
    let written = match invoked.encode() {
        Ok(written) => written,
        Err(error) => panic!("{error:?}"),
    };
    assert!(written.get().contains(digits), "{}", written.get());
}

fn unencodable<T: Body>(body: &T) -> bool {
    matches!(body.encode(), Err(WireError::Unencodable { .. }))
}

fn out(origin: Known<Origin>, clock: Known<ClockName>) -> ValueOut {
    ValueOut {
        value: RawJson::new(raw("\"1\"")),
        unit: None,
        kind: None,
        origin,
        t: TimeInterval {
            earliest: None,
            latest: Nanos(0),
        },
        clock,
    }
}

#[test]
fn what_cannot_be_read_back_as_written_is_not_written() {
    let open = |mode: Known<OpenMode>| DeviceOpen {
        instance: "m".to_owned(),
        driver: "d".to_owned(),
        address: "a".to_owned(),
        unit: None,
        settings: RawJson::new(raw("{}")),
        target: None,
        mode,
        deadline_ms: 1,
    };
    // A known spelling held as unrecognized would be read back as the known value.
    assert!(unencodable(&open(Known::Unrecognized("normal".to_owned()))));
    assert!(!unencodable(&open(Known::Unrecognized(
        "standby".to_owned()
    ))));
    let invoked = |outcome, values| Invoked {
        outcome,
        values,
        basis: None,
        artifacts: None,
    };
    let one = |origin, clock| vec![("v".to_owned(), out(origin, clock))];
    let known_out = || {
        one(
            Known::Known(Origin::Measured),
            Known::Known(ClockName::Virtual),
        )
    };
    assert!(unencodable(&invoked(
        Known::Unrecognized("done".to_owned()),
        known_out()
    )));
    assert!(unencodable(&invoked(
        Known::Known(Outcome::Done),
        one(
            Known::Unrecognized("measured".to_owned()),
            Known::Known(ClockName::Virtual)
        )
    )));
    assert!(unencodable(&invoked(
        Known::Known(Outcome::Done),
        one(
            Known::Known(Origin::Measured),
            Known::Unrecognized("virtual".to_owned())
        )
    )));
    // Two values or two arguments of one name.
    let mut twice = known_out();
    twice.extend(known_out());
    assert!(unencodable(&invoked(Known::Known(Outcome::Done), twice)));
    let arg = || {
        (
            "v".to_owned(),
            ArgValue {
                value: RawJson::new(raw("\"1\"")),
                unit: None,
                kind: None,
            }
            .into(),
        )
    };
    let invoke = Invoke {
        device: "d1".to_owned(),
        endpoint: "e".to_owned(),
        call: "c1".to_owned(),
        verb: "set".to_owned(),
        channel: None,
        args: vec![arg(), arg()],
        deadline_ms: 1,
        artifact_dir: None,
    };
    assert!(unencodable(&invoke));
    // An identity that is there is an object; `null` is the one that is not.
    let opened = |identity: &str| DeviceOpened {
        received: None,
        control_lines: None,
        device: "d1".to_owned(),
        identity: Some(RawJson::new(raw(identity))),
        endpoints: Vec::new(),
        sent: Vec::new(),
    };
    assert!(unencodable(&opened("null")));
    assert!(unencodable(&opened("\"EXAMPLE\"")));
    assert!(!unencodable(&opened("{}")));
    let error = ErrorObject {
        code: 4,
        message: "io".to_owned(),
        data: hbs_wire::device::ErrorData {
            kind: Known::Unrecognized(ErrorKind::Io.as_str().to_owned()),
            detail: None,
        },
    };
    assert!(unencodable(&error));
}
