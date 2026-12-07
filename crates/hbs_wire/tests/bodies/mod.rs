//! Every body of the reference transcripts and of `variants.lines` decoded into its struct and
//! written back (`hbs_wire.md` 13, first item): the whole line, rebuilt from the written body
//! and the envelope keys in sorted order (decision 61), is the line of the file byte for byte.
//! The four `variants.lines` lines with a member this version does not know name it in
//! `unknown_fields`, and the body written back is the received one without that member
//! (decision 62). The `device.subscribe` request of `sim_faults` is outside bundle A and has
//! no struct. A few lines are also decoded into hand-written values, so that a codec that
//! reads a member into the wrong field fails here and not only a byte comparison.

use crate::support::{File, lines, raw, transcripts, variants};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval};
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, DeviceOpened, Empty, Endpoint, ErrorData, ErrorKind,
    ErrorObject, Initialize, Initialized, Invoke, Invoked, OpenMode, Outcome, PeerInfo, Safe,
    SafeChannel, SafeDone, SafePlan, SafePlanEntry, SafePlanStored, SimAdvance, SimAdvanced,
    ValueOut,
};
use hbs_wire::{Known, RawJson, Received};
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::fmt::Debug;

/// The body decoded, written back, and decoded again: the second reading is the first value
/// with no unknown member. Gives the written text and the unknown members of the first
/// reading.
fn again<T: Body + PartialEq + Debug>(context: &str, body: &RawValue) -> (String, Vec<String>) {
    let received = match T::decode(body) {
        Ok(received) => received,
        Err(error) => panic!("{context}: {error:?}: {}", body.get()),
    };
    let written = match received.value.encode() {
        Ok(written) => written,
        Err(error) => panic!("{context}: {error:?}"),
    };
    assert_eq!(
        T::decode(&written),
        Ok(Received {
            value: received.value,
            unknown_fields: Vec::new(),
        }),
        "{context}: decode(encode(x)) == x"
    );
    (written.get().to_owned(), received.unknown_fields)
}

/// The struct of a body: the request's method picks `params` and `result`; `error` is the
/// error object of any method. `None` for a method outside bundle A.
fn written(
    context: &str,
    method: &str,
    member: &str,
    body: &RawValue,
) -> Option<(String, Vec<String>)> {
    let c = context;
    Some(match (member, method) {
        ("error", _) => again::<ErrorObject>(c, body),
        ("params", "initialize") => again::<Initialize>(c, body),
        ("result", "initialize") => again::<Initialized>(c, body),
        ("params", "device.open") => again::<DeviceOpen>(c, body),
        ("result", "device.open") => again::<DeviceOpened>(c, body),
        ("params", "device.safe_plan") => again::<SafePlan>(c, body),
        ("result", "device.safe_plan") => again::<SafePlanStored>(c, body),
        ("params", "device.invoke") => again::<Invoke>(c, body),
        ("result", "device.invoke") => again::<Invoked>(c, body),
        ("params", "device.safe") => again::<Safe>(c, body),
        ("result", "device.safe") => again::<SafeDone>(c, body),
        ("params", "device.close") => again::<Close>(c, body),
        ("result", "device.close" | "shutdown") | ("params", "shutdown") => again::<Empty>(c, body),
        ("params", "sim.advance") => again::<SimAdvance>(c, body),
        ("result", "sim.advance") => again::<SimAdvanced>(c, body),
        _ => return None,
    })
}

/// One line rebuilt around its written body: `{`, the envelope keys in sorted order with their
/// received text, the body in place of its received text, `}`.
fn rebuilt(envelope: &BTreeMap<String, Box<RawValue>>, member: &str, body: &str) -> String {
    let members: Vec<String> = envelope
        .iter()
        .map(|(key, value)| {
            let text = if key == member { body } else { value.get() };
            format!("\"{key}\":{text}")
        })
        .collect();
    format!("{{{}}}", members.join(","))
}

/// Each message line of a file: its number, the method it carries or answers, and the line
/// rebuilt with its written body, with the unknown members of the body.
struct Rewritten {
    number: usize,
    line: &'static str,
    method: String,
    again: Option<(String, Vec<String>)>,
}

fn rewrite(file: &File) -> Vec<Rewritten> {
    let mut method = String::new();
    let mut out = Vec::new();
    for (index, line) in lines(file).into_iter().enumerate().skip(1) {
        let number = index + 1;
        let context = format!("{} line {number}", file.name);
        let Some(json) = line.strip_prefix("> ").or_else(|| line.strip_prefix("< ")) else {
            continue;
        };
        let envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
            Ok(envelope) => envelope,
            Err(error) => panic!("{context}: {error}"),
        };
        if let Some(name) = envelope.get("method") {
            method = match serde_json::from_str(name.get()) {
                Ok(name) => name,
                Err(error) => panic!("{context}: {error}"),
            };
        }
        let member = ["params", "result", "error"]
            .into_iter()
            .find(|member| envelope.contains_key(*member));
        let Some(member) = member else {
            panic!("{context}: no body");
        };
        let again = envelope.get(member).and_then(|body| {
            written(&context, &method, member, body)
                .map(|(body, unknown)| (rebuilt(&envelope, member, &body), unknown))
        });
        out.push(Rewritten {
            number,
            line: json,
            method: method.clone(),
            again,
        });
    }
    out
}

#[test]
fn every_session_line_is_decoded_and_written_back_to_the_same_bytes() {
    let mut bodies = 0;
    for file in transcripts() {
        for line in rewrite(&file) {
            let context = format!("{} line {}", file.name, line.number);
            let Some((again, unknown)) = line.again else {
                // The one method outside bundle A: the simulator's own `unsupported` case.
                assert_eq!(
                    (file.name, line.method.as_str()),
                    ("sim_faults", "device.subscribe"),
                    "{context}"
                );
                continue;
            };
            assert_eq!(unknown, Vec::<String>::new(), "{context}");
            assert_eq!(again, line.line, "{context}");
            bodies += 1;
        }
    }
    // Every message line of the eight sessions but the one request outside bundle A.
    assert_eq!(bodies, 76 + 86 + 86 + 20 + 24 + 19 + 38 + 13);
}

#[test]
fn every_variant_line_is_written_back_to_the_same_bytes_or_names_its_unknown_member() {
    // The four lines with an unknown member, and that member's bytes in the received line.
    let unknown: BTreeMap<usize, (&str, &str)> = [
        (4, ("features", ",\"features\":[]")),
        (17, ("values.amps.quality", ",\"quality\":\"good\"")),
        (18, ("elapsed_ms", ",\"elapsed_ms\":3")),
        (26, ("data.errno", ",\"errno\":5")),
    ]
    .into_iter()
    .collect();
    let all = rewrite(&variants());
    assert_eq!(all.len(), 28);
    for line in all {
        let context = format!("variants line {}", line.number);
        let Some((again, found)) = line.again else {
            panic!("{context}: method {} outside bundle A", line.method);
        };
        match unknown.get(&line.number) {
            Some((name, bytes)) => {
                assert_eq!(found, [*name], "{context}");
                assert_ne!(again, line.line, "{context}");
                assert_eq!(again, line.line.replacen(bytes, "", 1), "{context}");
            }
            None => {
                assert_eq!(found, Vec::<String>::new(), "{context}");
                assert_eq!(again, line.line, "{context}");
            }
        }
    }
}

/// The body of line `number` of `variants.lines`, decoded as `T`.
fn variant<T: Body + Debug>(number: usize) -> Received<T> {
    let file = variants();
    let all = lines(&file);
    let Some(line) = all.get(number - 1) else {
        panic!("variants.lines has no line {number}");
    };
    let json = &line[2..];
    let envelope: BTreeMap<String, Box<RawValue>> = match serde_json::from_str(json) {
        Ok(envelope) => envelope,
        Err(error) => panic!("variants line {number}: {error}"),
    };
    let Some(body) = ["params", "result", "error"]
        .iter()
        .find_map(|member| envelope.get(*member))
    else {
        panic!("variants line {number}: no body");
    };
    match T::decode(body) {
        Ok(received) => received,
        Err(error) => panic!("variants line {number}: {error:?}"),
    }
}

fn json(text: &str) -> RawJson {
    RawJson::new(raw(text))
}

fn known<T>(value: T) -> Known<T> {
    Known::Known(value)
}

fn unknown<T>(text: &str) -> Known<T> {
    Known::Unrecognized(text.to_owned())
}

fn s(text: &str) -> String {
    text.to_owned()
}

fn at(earliest: Option<u64>, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: earliest.map(Nanos),
        latest: Nanos(latest),
    }
}

#[test]
fn the_variants_decode_into_the_values_they_spell() {
    let digit = |d: &str| d.repeat(64);
    assert_eq!(
        variant::<Initialize>(2).value,
        Initialize {
            protocol: 1,
            host: PeerInfo {
                name: s("hbs"),
                version: s("0.0.0"),
            },
            manifest_sha256: digit("1"),
        }
    );
    assert_eq!(
        variant::<Initialized>(3).value,
        Initialized {
            eof_deadline_ms: None,
            latency_bound_ms: None,
            protocol: 2,
            adapter: PeerInfo {
                name: s("example-adapter"),
                version: s("0.0.0"),
            },
            manifest_sha256: digit("2"),
        }
    );
    assert_eq!(
        variant::<DeviceOpen>(5).value,
        DeviceOpen {
            instance: s("main"),
            driver: s("example"),
            address: s("192.0.2.10"),
            unit: Some(s("1")),
            settings: json(r#"{"timeout_ms":200}"#),
            target: Some(json(r#"{"model":"EXAMPLE"}"#)),
            mode: known(OpenMode::SafeOnly),
            deadline_ms: 5000,
        }
    );
    assert_eq!(
        variant::<DeviceOpened>(6).value,
        DeviceOpened {
            received: None,
            control_lines: None,
            device: s("d2"),
            identity: Some(json(r#"{"model":"EXAMPLE","serial":"EXAMPLE0001"}"#)),
            endpoints: vec![Endpoint {
                id: s("out1"),
                type_id: s("supply@1"),
                groups: vec![s("protection")],
                channels: vec![s("1"), s("2")],
                ratings: json(r#"{"voltage":{"value":"30","unit":"V"}}"#),
            }],
            sent: vec![s("2a49444e3f0a")],
        }
    );
    let open = variant::<DeviceOpen>(7).value;
    assert_eq!((open.unit, open.target), (None, None));
    assert_eq!(open.mode, unknown("standby"));
    assert_eq!(
        variant::<SafePlan>(8).value.plan,
        [
            SafePlanEntry {
                endpoint: s("out1"),
                channel: s("1"),
                target: s("off"),
                delay_ms: 0,
                grace_ms: 0,
                session_id: None,
            },
            SafePlanEntry {
                endpoint: s("out1"),
                channel: s("2"),
                target: s("off"),
                delay_ms: 100,
                grace_ms: 50,
                session_id: None,
            },
        ]
    );
    assert_eq!(
        variant::<SafePlanStored>(9).value,
        SafePlanStored { stored: 2 }
    );
    assert_eq!(
        variant::<Invoke>(10).value,
        Invoke {
            device: s("d2"),
            endpoint: s("out1"),
            call: s("c7"),
            verb: s("select"),
            channel: None,
            args: vec![
                (
                    s("range"),
                    ArgValue {
                        value: json("\"high\""),
                        unit: None,
                        kind: None,
                    }
                    .into(),
                ),
                (
                    s("count"),
                    ArgValue {
                        value: json("\"3\""),
                        unit: None,
                        kind: None,
                    }
                    .into(),
                ),
            ],
            deadline_ms: 5000,
            artifact_dir: None,
        }
    );
    let outcomes: Vec<Known<Outcome>> = (11..=14)
        .map(|number| variant::<Invoked>(number).value.outcome)
        .collect();
    assert_eq!(
        outcomes,
        [
            known(Outcome::Done),
            known(Outcome::Rejected),
            known(Outcome::Failed),
            unknown("partial"),
        ]
    );
}

#[test]
fn the_returned_values_keep_their_text_origin_time_and_clock() {
    let value = |text: &str, unit: Option<&str>, origin, t, clock| ValueOut {
        value: json(text),
        unit: unit.map(s),
        kind: None,
        origin,
        t,
        clock,
    };
    assert_eq!(
        variant::<Invoked>(15).value.values,
        [
            (
                s("level"),
                value(
                    "\"1.50\"",
                    Some("V"),
                    known(Origin::Commanded),
                    at(Some(10), 20),
                    known(ClockName::Engine),
                ),
            ),
            (
                s("level_mv"),
                value(
                    "\"1500\"",
                    Some("mV"),
                    known(Origin::Acknowledged),
                    at(None, 20),
                    known(ClockName::Adapter),
                ),
            ),
            (
                s("enabled"),
                value(
                    "true",
                    None,
                    known(Origin::CommandedUnconfirmed),
                    at(Some(30), 40),
                    known(ClockName::Device),
                ),
            ),
            (
                s("count"),
                value(
                    "\"-7\"",
                    None,
                    known(Origin::Unknown),
                    at(Some(50), 50),
                    known(ClockName::Virtual),
                ),
            ),
        ]
    );
    assert_eq!(
        variant::<Invoked>(16).value.values,
        [(
            s("label"),
            value(
                "\"text with spaces\"",
                None,
                unknown("estimated"),
                at(Some(0), 0),
                unknown("wall"),
            ),
        )]
    );
    let quality = variant::<Invoked>(17);
    assert_eq!(quality.unknown_fields, ["values.amps.quality"]);
    assert_eq!(
        quality.value.values,
        [(
            s("amps"),
            value(
                "\"1\"",
                Some("A"),
                known(Origin::Measured),
                at(Some(0), 0),
                known(ClockName::Device),
            ),
        )]
    );
    let elapsed = variant::<Invoked>(18);
    assert_eq!(elapsed.unknown_fields, ["elapsed_ms"]);
    assert_eq!(
        elapsed.value,
        Invoked {
            outcome: known(Outcome::Done),
            values: Vec::new(),
            basis: None,
            artifacts: None,
        }
    );
}

#[test]
fn the_error_objects_keep_code_message_and_kind_as_received() {
    let error =
        |code: i64, message: &str, kind: Known<ErrorKind>, detail: Option<&str>| ErrorObject {
            code,
            message: s(message),
            data: ErrorData {
                kind,
                detail: detail.map(s),
            },
        };
    let all: Vec<ErrorObject> = (19..=26)
        .map(|number| variant::<ErrorObject>(number).value)
        .collect();
    assert_eq!(
        all,
        [
            error(1, "not_sent", known(ErrorKind::NotSent), None),
            error(2, "rejected", known(ErrorKind::Rejected), None),
            error(3, "outcome_unknown", known(ErrorKind::OutcomeUnknown), None),
            error(4, "io", known(ErrorKind::Io), None),
            error(
                5,
                "unsupported",
                known(ErrorKind::Unsupported),
                Some("no member select")
            ),
            error(
                6,
                "out_of_range",
                known(ErrorKind::OutOfRange),
                Some("count above 2")
            ),
            // A kind this version does not know, with the code and message it came with.
            error(7, "busy", unknown("busy"), Some("try later")),
            error(4, "io", known(ErrorKind::Io), Some("read failed")),
        ]
    );
    assert_eq!(variant::<ErrorObject>(26).unknown_fields, ["data.errno"]);
}

#[test]
fn the_safe_replies_keep_every_channel_and_no_channel() {
    assert_eq!(variant::<SafeDone>(28).value.channels, []);
    assert_eq!(
        variant::<SafeDone>(29).value.channels,
        [
            SafeChannel {
                reason: None,
                endpoint: s("out1"),
                channel: s("1"),
                commanded: true,
            },
            SafeChannel {
                reason: None,
                endpoint: s("out1"),
                channel: s("2"),
                commanded: false,
            },
        ]
    );
    assert_eq!(variant::<Safe>(27).value.deadline_ms, 5000);
}

#[test]
fn a_body_is_written_without_white_space_in_table_order() {
    let open = DeviceOpen {
        instance: s("main"),
        driver: s("sim"),
        address: s("sim:main"),
        unit: Some(s("1")),
        settings: json("{}"),
        target: Some(json("{}")),
        mode: known(OpenMode::Normal),
        deadline_ms: 5000,
    };
    let written = match open.encode() {
        Ok(written) => written,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(
        written.get(),
        r#"{"instance":"main","driver":"sim","address":"sim:main","unit":"1","settings":{},"target":{},"mode":"normal","deadline_ms":5000}"#
    );
    let empty = match (Empty {}).encode() {
        Ok(written) => written,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(empty.get(), "{}");
}

#[test]
fn raw_json_is_equal_by_its_text_only() {
    let one = json(r#"{"a":1}"#);
    assert_eq!(one, json(r#"{"a":1}"#));
    assert_eq!(one.get(), r#"{"a":1}"#);
    // The same JSON meaning in another text is another value: nothing is normalized.
    assert_ne!(one, json(r#"{ "a": 1 }"#));
    assert_ne!(one, json(r#"{"a":1.0}"#));
    assert_ne!(json(r#"{"a":1,"b":2}"#), json(r#"{"b":2,"a":1}"#));
    // A `RawValue` holds no white space around its value, so an opaque member written into a
    // body brings none with it.
    assert_eq!(json(" \n{ \"a\": 1 }\t").get(), r#"{ "a": 1 }"#);
}
