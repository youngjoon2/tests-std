//! Product bodies against the independent contract-33e hand references.

use super::data;
use crate::support::raw;
use hbs_wire::device::Body;
use hbs_wire::{control as c, device as d};
use serde_json::value::RawValue;
use std::collections::BTreeMap;

fn again<T: Body>(body: &RawValue) -> (String, Vec<String>) {
    let read = match T::decode(body) {
        Ok(value) => value,
        Err(error) => panic!("decode {body}: {error:?}"),
    };
    let written = match read.value.encode() {
        Ok(value) => value,
        Err(error) => panic!("encode {body}: {error:?}"),
    };
    (written.get().to_owned(), read.unknown_fields)
}
fn members(text: &str) -> BTreeMap<String, Box<RawValue>> {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("hand object: {error}"),
    }
}
fn string(raw: &RawValue) -> String {
    match serde_json::from_str(raw.get()) {
        Ok(value) => value,
        Err(error) => panic!("hand string: {error}"),
    }
}
fn control(envelope: &BTreeMap<String, Box<RawValue>>) -> (&RawValue, String, Vec<String>) {
    let (body, result) = if let Some(body) = envelope.get("error") {
        (body, again::<c::ErrorObject>(body))
    } else if let Some(body) = envelope.get("params") {
        let result = match string(&envelope["method"]).as_str() {
            "engine.initialize" => again::<c::Initialize>(body),
            "run.start" => again::<c::Start>(body),
            "run.stop" => again::<c::Stop>(body),
            "engine.heartbeat" => again::<c::Heartbeat>(body),
            "run.progress" => again::<c::Progress>(body),
            "run.credit" => again::<c::Credit>(body),
            "run.finished" => again::<c::Finished>(body),
            "engine.shutdown" => again::<c::Shutdown>(body),
            other => panic!("unknown hand method {other}"),
        };
        (body, result)
    } else {
        let body = &envelope["result"];
        let object = members(body.get());
        let result = if object.contains_key("protocol") {
            again::<c::Initialized>(body)
        } else if object
            .get("status")
            .is_some_and(|value| string(value) == "requested")
        {
            again::<c::StopRequested>(body)
        } else if object.contains_key("status") {
            again::<c::StartReply>(body)
        } else {
            again::<c::ShutdownAccepted>(body)
        };
        (body, result)
    };
    (body, result.0, result.1)
}

/// Catches any C control body changing the agreed bytes or dropping unrecognized raw replies.
#[test]
fn every_control_transcript_script_and_variant_uses_the_agreed_body_bytes() {
    let mut count = 0;
    for file in data::files() {
        if matches!(file.name, "held_sim.script" | "transcripts/variants.lines") {
            continue;
        }
        for (offset, line) in file.text.lines().enumerate().skip(1) {
            if line.starts_with('!') {
                continue;
            }
            let envelope = members(&line[2..]);
            let (before, after, unknown) = control(&envelope);
            let expected: &[&str] = if file.name == "control/variants.lines" && offset == 27 {
                &["example_extra"]
            } else {
                &[]
            };
            assert_eq!(unknown, expected, "{} line {}", file.name, offset + 1);
            if unknown.is_empty() {
                assert_eq!(after, before.get(), "{} line {}", file.name, offset + 1);
            } else {
                assert!(!after.contains("example_extra"));
            }
            count += 1;
        }
    }
    // Five sessions: 4+9+6+7+11; three scripts: 5+3+11; variants: 29.
    assert_eq!(count, 85);
}

/// Catches wrong hex or optional-field spelling, and lost unknown nested device members.
#[test]
fn every_bundle_c_variant_uses_the_agreed_bytes_and_unknown_paths() {
    for (offset, line) in data::DEVICE.lines().enumerate().skip(1) {
        let envelope = members(&line[2..]);
        let (body, (after, unknown)) = if let Some(body) = envelope.get("params") {
            let result = match string(&envelope["method"]).as_str() {
                "device.cancel" => again::<d::Cancel>(body),
                "device.kick" => again::<d::Kick>(body),
                "device.health" => again::<d::Health>(body),
                "tunnel.write" => again::<d::TunnelWrite>(body),
                "tunnel.read" => again::<d::TunnelRead>(body),
                "device.open" => again::<d::DeviceOpen>(body),
                "device.safe" => again::<d::Safe>(body),
                other => panic!("unknown hand method {other}"),
            };
            (body, result)
        } else {
            let body = &envelope["result"];
            let object = members(body.get());
            let result = if object.contains_key("status") {
                again::<d::HealthDone>(body)
            } else if object.contains_key("protocol") {
                again::<d::Initialized>(body)
            } else if object.contains_key("device") {
                again::<d::DeviceOpened>(body)
            } else {
                again::<d::SafeDone>(body)
            };
            (body, result)
        };
        let expected: &[&str] = match offset + 1 {
            21 => &["example_extra"],
            22 => &["channels.0.reason.example_extra"],
            23 => &["control_lines.example_extra"],
            _ => &[],
        };
        assert_eq!(unknown, expected, "line {}", offset + 1);
        if unknown.is_empty() {
            assert_eq!(after, body.get(), "line {}", offset + 1);
        } else {
            assert!(!after.contains("example_extra"));
        }
    }
}

/// Catches interpreting an unknown refusal/status or normalizing its opaque object bytes.
#[test]
fn unknown_control_shapes_retain_their_raw_objects_and_duplicate_keys_still_fail() {
    use hbs_wire::{Known, WireError};
    let text = r#"{"status":"future", "payload": { "x" : 1e999 }}"#;
    let reply = c::StartReply::decode(&raw(text)).unwrap();
    assert!(
        matches!(&reply.value, c::StartReply::Unrecognized { status, body } if status == "future" && body.get() == text)
    );
    assert_eq!(reply.value.encode().unwrap().get(), text);
    let text = r#"{"status":"not_started","target":"future_target","kind":"future_refusal","data":{ "x" : 1e999 },"message":"원문"}"#;
    let reply = c::StartReply::decode(&raw(text)).unwrap().value;
    let c::StartReply::NotStarted(refused) = &reply else {
        panic!("not_started")
    };
    assert_eq!(refused.target, Known::Unrecognized("future_target".into()));
    assert!(
        matches!(&refused.reason, c::RefusalData::Unrecognized { data, .. } if data.get() == r#"{ "x" : 1e999 }"#)
    );
    assert_eq!(reply.encode().unwrap().get(), text);
    for text in [
        r#"{"status":"future","payload":{"x":1,"x":2}}"#,
        r#"{"status":"not_started","target":"simulated","kind":"future_refusal","data":{"x":1,"x":2},"message":"kept"}"#,
    ] {
        assert_eq!(
            c::StartReply::decode(&raw(text)),
            Err(WireError::DuplicateKey { key: "x".into() })
        );
    }
}
