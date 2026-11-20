//! The codec of the skeleton answers with the stage error and makes nothing up, and the one
//! real value type, `RawJson`, compares JSON text. The implementation package replaces the
//! stage tests with the tests of contract 18 (`hbs_wire.md` 13).

use hbs_record::fixtures::{events_pass, line_variants};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, UnitTable, Value, ValueType};
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Empty, ErrorData, ErrorKind, ErrorObject,
    Initialize, Initialized, Invoke, Invoked, PeerInfo, Safe, SafeDone, SafePlan, SafePlanStored,
    SimAdvance, SimAdvanced, ValueFault, ValueOut, arg_from_wire, mask_transcript_line,
    value_from_wire, value_out_to_wire, value_to_wire,
};
use hbs_wire::record::{decode_line, encode_line, mask_header};
use hbs_wire::{Known, RawJson, WireError};
use serde_json::value::RawValue;

fn raw(text: &str) -> Box<RawValue> {
    match RawValue::from_string(text.to_owned()) {
        Ok(raw) => raw,
        Err(error) => panic!("{text}: not JSON: {error}"),
    }
}

fn stub<T: Body>(value: &T) {
    assert_eq!(
        value.encode().map(|raw| raw.get().to_owned()),
        Err(WireError::NotInThisStage)
    );
    assert_eq!(
        T::decode(&raw("{}")).map(|received| received.unknown_fields),
        Err(WireError::NotInThisStage)
    );
}

fn peer() -> PeerInfo {
    PeerInfo {
        name: "hbs".to_owned(),
        version: "*".to_owned(),
    }
}

fn value_out() -> ValueOut {
    ValueOut {
        value: RawJson::new(raw("\"on\"")),
        unit: None,
        origin: Known::Known(Origin::SetpointReadback),
        t: TimeInterval {
            earliest: Some(Nanos(0)),
            latest: Nanos(0),
        },
        clock: Known::Known(ClockName::Virtual),
    }
}

#[test]
fn every_body_answers_with_the_stage_error_both_ways() {
    stub(&Initialize {
        protocol: 1,
        host: peer(),
        manifest_sha256: String::new(),
    });
    stub(&Initialized {
        protocol: 1,
        adapter: peer(),
        manifest_sha256: String::new(),
    });
    stub(&DeviceOpen {
        instance: "main".to_owned(),
        driver: "sim".to_owned(),
        address: "sim:main".to_owned(),
        unit: None,
        settings: RawJson::new(raw("{}")),
        target: None,
        mode: Known::Unrecognized("standby".to_owned()),
        deadline_ms: 5000,
    });
    stub(&DeviceOpened {
        device: "d1".to_owned(),
        identity: None,
        endpoints: Vec::new(),
        sent: Vec::new(),
    });
    stub(&SafePlan {
        device: "d1".to_owned(),
        revision: 1,
        plan: Vec::new(),
    });
    stub(&SafePlanStored { stored: 1 });
    stub(&Invoke {
        device: "d1".to_owned(),
        endpoint: "twin".to_owned(),
        call: "c1".to_owned(),
        verb: "on".to_owned(),
        channel: Some("1".to_owned()),
        args: Vec::new(),
        deadline_ms: 5000,
    });
    stub(&Invoked {
        outcome: Known::Unrecognized("partial".to_owned()),
        values: vec![("output".to_owned(), value_out())],
    });
    stub(&Safe {
        device: "d1".to_owned(),
        deadline_ms: 5000,
    });
    stub(&SafeDone {
        channels: Vec::new(),
    });
    stub(&Close {
        device: "d1".to_owned(),
    });
    stub(&Empty {});
    stub(&SimAdvance { to_ns: 1 });
    stub(&SimAdvanced {
        delivered_through_ns: 1,
    });
    stub(&ErrorObject {
        code: ErrorKind::Io.code(),
        message: ErrorKind::Io.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::Io),
            detail: None,
        },
    });
}

#[test]
fn values_and_masks_answer_with_the_stage_error() {
    assert_eq!(
        value_to_wire(&Value::Int(1)),
        Err::<ArgValue, _>(WireError::NotInThisStage)
    );
    assert_eq!(
        value_from_wire(&value_out(), &ValueType::Bool, &UnitTable::product()),
        Err(ValueFault::NotInThisStage)
    );
    let arg = ArgValue {
        value: "12.0".to_owned(),
        unit: Some("V".to_owned()),
    };
    assert_eq!(
        arg_from_wire(&arg, &ValueType::Int, &UnitTable::product()),
        Err(ValueFault::NotInThisStage)
    );
    assert_eq!(
        value_out_to_wire(
            &Value::Bool(true),
            Origin::SetpointReadback,
            value_out().t,
            ClockName::Virtual
        ),
        Err(WireError::NotInThisStage)
    );
    assert_eq!(mask_transcript_line("{}"), Err(WireError::NotInThisStage));
    assert_eq!(mask_header("{}"), Err(WireError::NotInThisStage));
}

#[test]
fn record_lines_answer_with_the_stage_error() {
    for event in events_pass().iter().chain(line_variants().iter()) {
        assert_eq!(encode_line(event), Err(WireError::NotInThisStage));
    }
    assert_eq!(
        decode_line(r#"{"k":"tail","n":1,"source":"simulated"}"#).map(|r| r.unknown_fields),
        Err(WireError::NotInThisStage)
    );
}

#[test]
fn raw_json_is_equal_by_its_text_only() {
    let one = RawJson::new(raw(r#"{"a":1}"#));
    assert_eq!(one, RawJson::new(raw(r#"{"a":1}"#)));
    assert_eq!(one.get(), r#"{"a":1}"#);
    // The same JSON meaning in another text is another value: nothing is normalized.
    assert_ne!(one, RawJson::new(raw(r#"{ "a": 1 }"#)));
    assert_ne!(one, RawJson::new(raw(r#"{"a":1.0}"#)));
    assert_ne!(
        RawJson::new(raw(r#"{"a":1,"b":2}"#)),
        RawJson::new(raw(r#"{"b":2,"a":1}"#))
    );
}
