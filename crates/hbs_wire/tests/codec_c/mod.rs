//! Malformed peers for new bodies; no process or device IO.

use crate::support::raw;
use hbs_wire::device::Body;
use hbs_wire::{Known, WireError, control as c, device as d};

fn rejected<T: Body>(text: &str, field: &str) {
    assert!(
        matches!(T::decode(&raw(text)), Err(WireError::Missing { field: found } | WireError::WrongType { field: found }) if found == field),
        "{text}"
    );
}

/// Catches malformed new optional values being ignored and hex being guessed or truncated.
#[test]
fn malformed_device_fields_are_refused_and_post_write_reasons_are_preserved() {
    for bytes in ["0", "fF", "xz", "00 01", "é", "-1"] {
        let text = format!(r#"{{"tunnel":"tunnel:EXAMPLE0001","bytes":"{bytes}"}}"#);
        rejected::<d::TunnelRead>(&text, "bytes");
        rejected::<d::TunnelWrite>(&text, "bytes");
    }
    rejected::<d::TunnelRead>(r#"{"tunnel":"tcp:192.0.2.1:1234","bytes":"00"}"#, "tunnel");
    rejected::<d::TunnelWrite>(r#"{"tunnel":"tunnel:EXAMPLE0001","bytes":[0]}"#, "bytes");
    for value in ["null", "-1", "1.0", "1e3", "18446744073709551616"] {
        for key in ["eof_deadline_ms", "latency_bound_ms"] {
            let text = format!(
                r#"{{"protocol":1,"adapter":{{"name":"example","version":"1"}},"manifest_sha256":"example","{key}":{value}}}"#
            );
            rejected::<d::Initialized>(&text, key);
        }
    }
    let prefix = r#"{"device":"d1","identity":null,"endpoints":[],"sent":[],"control_lines":"#;
    for value in ["null", "false", "[]"] {
        rejected::<d::DeviceOpened>(&format!("{prefix}{value}}}"), "control_lines");
    }
    for key in ["cts", "dsr", "ring", "carrier"] {
        let fields: Vec<_> = ["cts", "dsr", "ring", "carrier"]
            .into_iter()
            .filter(|field| *field != key)
            .map(|field| format!("\"{field}\":false"))
            .collect();
        rejected::<d::DeviceOpened>(&format!("{prefix}{{{}}}}}", fields.join(",")), key);
    }
    let text = r#"{"channels":[{"endpoint":"out","channel":"1","commanded":true,"reason":{"kind":"io"}}]}"#;
    let sent = d::SafeDone {
        channels: vec![d::SafeChannel {
            endpoint: "out".into(),
            channel: "1".into(),
            commanded: true,
            reason: Some(d::SafeReason {
                kind: Known::Known(d::SafeReasonKind::Io),
                detail: None,
            }),
        }],
        sessions: None,
    };
    assert_eq!(d::SafeDone::decode(&raw(text)).unwrap().value, sent);
    assert_eq!(sent.encode().unwrap().get(), text);
    let empty_detail = d::SafeDone {
        channels: vec![d::SafeChannel {
            commanded: false,
            reason: Some(d::SafeReason {
                kind: Known::Known(d::SafeReasonKind::Io),
                detail: Some(String::new()),
            }),
            ..sent.channels[0].clone()
        }],
        sessions: None,
    };
    assert_eq!(
        empty_detail.encode().unwrap().get(),
        r#"{"channels":[{"endpoint":"out","channel":"1","commanded":false,"reason":{"kind":"io"}}]}"#
    );
}

/// Catches default targets, empty required inputs, digest coercion and zero-based iteration.
#[test]
fn malformed_control_fields_never_select_a_default_or_round_a_number() {
    let start = r#"{"tests":[{"path":"example.hbt","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}],"profile_chain":[{"path":"example.toml","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}],"input_sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","target":"simulated","selection":{"tests":[],"tags":[]},"output_parent":"runs"}"#;
    for (text, field) in [
        (start.replace(r#""target":"simulated","#, ""), "target"),
        (start.replace(r#""selection":{"tests":[],"tags":[]}"#, r#""selection":null"#), "selection"),
        (start.replace(&"a".repeat(64), &"A".repeat(64)), "sha256"),
        (start.replace(&"c".repeat(64), "short"), "input_sha256"),
        (start.replace(r#"[{"path":"example.hbt","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]"#, "[]"), "tests"),
        (start.replace(r#"[{"path":"example.toml","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]"#, "[]"), "profile_chain"),
    ] { rejected::<c::Start>(&text, field); }
    let mut invalid = c::Start::decode(&raw(start)).unwrap().value;
    invalid.tests.clear();
    assert!(matches!(
        invalid.encode(),
        Err(WireError::Unencodable { .. })
    ));
    let progress = r#"{"target":"simulated","run":"r1","frames":[{"kind":"step","title":"kept","step":{"in":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","line":1,"path":[]},"iteration":[1]}]}"#;
    for number in ["0", "-1", "1.0", "1e0", "4294967296", "null"] {
        rejected::<c::Progress>(
            &progress.replace("[1]", &format!("[{number}]")),
            "iteration",
        );
    }
    for code in ["-1", "256", "1.0", "null"] {
        rejected::<c::Finished>(
            &format!(
                r#"{{"target":"simulated","run":"r1","exit_code":{code},"complete":false,"directory":"runs"}}"#
            ),
            "exit_code",
        );
    }
    rejected::<c::StopRequested>(r#"{"status":"finished"}"#, "status");
    rejected::<c::StartReply>(
        r#"{"status":"not_started","target":"simulated","kind":"busy","data":{},"message":"text"}"#,
        "run",
    );
}

/// Catches unknown nested members being consumed, or known spellings mislabeled as unknown.
#[test]
fn unknown_control_members_are_ordered_and_known_unknown_values_cannot_be_written() {
    let text = r#"{"first":1,"protocol":1,"client":{"name":"example","middle":[],"version":"1"},"last":2}"#;
    let read = c::Initialize::decode(&raw(text)).unwrap();
    assert_eq!(read.unknown_fields, ["first", "client.middle", "last"]);
    assert_eq!(
        c::Heartbeat::decode(&raw(r#"{"unread":{"dup":1,"dup":2}}"#)),
        Err(WireError::DuplicateKey { key: "dup".into() })
    );
    let invalid = c::Progress {
        target: Known::Unrecognized("simulated".into()),
        run: "r1".into(),
        frames: Vec::new(),
    };
    assert!(matches!(
        invalid.encode(),
        Err(WireError::Unencodable { .. })
    ));
    let invalid = d::HealthDone {
        status: Known::Unrecognized("healthy".into()),
        detail: None,
    };
    assert!(matches!(
        invalid.encode(),
        Err(WireError::Unencodable { .. })
    ));
}
