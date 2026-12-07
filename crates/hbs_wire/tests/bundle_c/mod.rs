//! Contract 33b pins. Each test identifies the behavior that it protects.

use crate::support::raw;
use hbs_wire::Known;
use hbs_wire::device::*;

/// Catches wrong direction, a request replacing a notification, or priority inversion.
#[test]
fn bundle_c_methods_have_independent_fixed_lanes() {
    use Direction::{AdapterToHost as Up, HostToAdapter as Down};
    use MessageKind::{Notification, Request};
    let expected = [
        ("device.cancel", Down, Notification, MessageClass::Flow),
        ("device.kick", Down, Notification, MessageClass::Kick),
        ("device.health", Down, Request, MessageClass::Normal),
        ("tunnel.write", Up, Notification, MessageClass::Normal),
        ("tunnel.read", Down, Notification, MessageClass::Normal),
        ("driver.discover", Down, Request, MessageClass::Normal),
    ];
    let actual: Vec<_> = Method::ALL[13..19]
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
    assert_eq!(actual, expected);
    for method in Method::ALL[13..19].iter().copied() {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
    for name in [
        "Driver.discover",
        "debug.continue",
        "bench.arm",
        "Device.cancel",
        "tunnel.Read",
    ] {
        assert_eq!(Method::parse(name), None);
    }
}

/// Catches an unknown health report being silently interpreted as healthy.
#[test]
fn health_is_a_closed_spelling_table() {
    assert_eq!(
        HealthStatus::ALL.map(|status| status.as_str()),
        ["healthy", "unhealthy", "unknown"]
    );
    for status in HealthStatus::ALL {
        assert_eq!(HealthStatus::parse(status.as_str()), Some(status));
    }
    for text in ["", "Healthy", "ok", "fault", " healthy", "future"] {
        assert_eq!(HealthStatus::parse(text), None);
    }
}

/// Catches collapsing the twin's refusal or world failure into a transport error.
#[test]
fn safety_reasons_are_separate_from_rpc_error_codes() {
    assert_eq!(
        SafeReasonKind::ALL.map(|kind| kind.as_str()),
        [
            "unsupported",
            "rejected",
            "device_rejected",
            "io",
            "world_error"
        ]
    );
    for kind in SafeReasonKind::ALL {
        assert_eq!(SafeReasonKind::parse(kind.as_str()), Some(kind));
    }
    for text in ["", "done", "WorldError", "world-error", "future"] {
        assert_eq!(SafeReasonKind::parse(text), None);
    }
}

/// Catches a conformance endpoint accepting an OS path/address or an empty/unbounded id.
#[test]
fn tunnel_addresses_never_name_a_device_or_a_port() {
    for text in [
        "tunnel:a",
        "tunnel:EXAMPLE_1-test",
        &format!("tunnel:{}", "a".repeat(64)),
    ] {
        assert_eq!(TunnelAddress::parse(text).unwrap().as_str(), text);
    }
    for text in [
        "tunnel:",
        "tunnel:../a",
        "tunnel:a:b",
        "tunnel:a b",
        "tunnel:한",
        "COM1",
        "tcp://127.0.0.1:1",
        &format!("tunnel:{}", "a".repeat(65)),
    ] {
        assert_eq!(TunnelAddress::parse(text), None, "{text}");
    }
}

fn check<T: Body + PartialEq + std::fmt::Debug>(body: T, text: &str) {
    let written = match body.encode() {
        Ok(value) => value,
        Err(error) => panic!("encode: {error:?}"),
    };
    assert_eq!(written.get(), text);
    let read = match T::decode(&raw(text)) {
        Ok(value) => value,
        Err(error) => panic!("decode: {error:?}"),
    };
    assert_eq!(read.value, body);
    assert!(read.unknown_fields.is_empty());
}
/// Catches a new body changing its declared fields, order, or decoded value.
#[test]
fn new_device_bodies_are_match_independent_hand_bytes() {
    check(Cancel { call: "c1".into() }, r#"{"call":"c1"}"#);
    check(
        Kick {
            device: "d1".into(),
        },
        r#"{"device":"d1"}"#,
    );
    check(
        Health {
            device: "d1".into(),
        },
        r#"{"device":"d1"}"#,
    );
    check(
        HealthDone {
            status: Known::Unrecognized("future".into()),
            detail: None,
        },
        r#"{"status":"future"}"#,
    );
    let tunnel = TunnelAddress::parse("tunnel:test").unwrap();
    check(
        TunnelWrite {
            tunnel: tunnel.clone(),
            bytes: vec![0, 255],
        },
        r#"{"tunnel":"tunnel:test","bytes":"00ff"}"#,
    );
    check(
        TunnelRead {
            tunnel,
            bytes: vec![10],
        },
        r#"{"tunnel":"tunnel:test","bytes":"0a"}"#,
    );
}

/// Catches swallowing a new optional field while pretending old-byte support is enough.
#[test]
fn each_optional_member_keeps_its_declared_value() {
    let initialized = Initialized {
        protocol: 1,
        adapter: PeerInfo {
            name: "example".into(),
            version: "1".into(),
        },
        manifest_sha256: "0".repeat(64),
        eof_deadline_ms: None,
        latency_bound_ms: None,
    };
    for (eof, latency, text) in [
        (
            Some(1000),
            None,
            r#"{"protocol":1,"adapter":{"name":"example","version":"1"},"manifest_sha256":"0000000000000000000000000000000000000000000000000000000000000000","eof_deadline_ms":1000}"#,
        ),
        (
            None,
            Some(10),
            r#"{"protocol":1,"adapter":{"name":"example","version":"1"},"manifest_sha256":"0000000000000000000000000000000000000000000000000000000000000000","latency_bound_ms":10}"#,
        ),
    ] {
        check(
            Initialized {
                eof_deadline_ms: eof,
                latency_bound_ms: latency,
                ..initialized.clone()
            },
            text,
        );
    }
    check(
        DeviceOpened {
            device: "d1".into(),
            identity: None,
            endpoints: vec![],
            sent: vec![],
            received: None,
            control_lines: Some(ControlLines {
                cts: true,
                dsr: false,
                ring: false,
                carrier: true,
            }),
        },
        r#"{"device":"d1","identity":null,"endpoints":[],"sent":[],"control_lines":{"cts":true,"dsr":false,"ring":false,"carrier":true}}"#,
    );
    check(
        SafeDone {
            channels: vec![SafeChannel {
                endpoint: "out".into(),
                channel: "1".into(),
                commanded: false,
                reason: Some(SafeReason {
                    kind: Known::Known(SafeReasonKind::Io),
                    detail: Some("example".into()),
                }),
            }],
            sessions: None,
        },
        r#"{"channels":[{"endpoint":"out","channel":"1","commanded":false,"reason":{"kind":"io","detail":"example"}}]}"#,
    );
}

#[test]
fn open_reply_preserves_read_boundaries_endings_and_absence() {
    let fixture = include_str!("../../../../fixtures/s3/transcripts/probe-open.lines");
    let mut lines = fixture.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 bundle C"));
    for (line, expected) in lines.zip([Some(vec!["4558414d504c45303030310d0a".to_owned()]), None]) {
        let body = line
            .split_once(",\"result\":")
            .unwrap()
            .1
            .strip_suffix('}')
            .unwrap();
        let decoded = DeviceOpened::decode(&raw(body)).unwrap();
        assert!(decoded.unknown_fields.is_empty());
        assert_eq!(decoded.value.received, expected);
        assert_eq!(decoded.value.encode().unwrap().get(), body);
    }
    let base = r#"{"device":"d1","identity":null,"endpoints":[],"sent":[],"received":VALUE}"#;
    for invalid in ["[]", r#"[""]"#, r#"["0"]"#, r#"["zz"]"#, r#"["0D0A"]"#] {
        assert!(DeviceOpened::decode(&raw(&base.replace("VALUE", invalid))).is_err());
    }
    let mut opened = DeviceOpened::decode(&raw(&base.replace("VALUE", r#"["0d0a"]"#)))
        .unwrap()
        .value;
    opened.received = Some(vec!["0D0A".into()]);
    assert!(opened.encode().is_err());
    let split = base.replace("VALUE", r#"["00","ff0a"]"#);
    assert_eq!(
        DeviceOpened::decode(&raw(&split))
            .unwrap()
            .value
            .received
            .unwrap(),
        ["00", "ff0a"]
    );
}

#[test]
fn discovery_transcript_preserves_each_address_hint_and_the_selected_transport() {
    let fixture = include_str!("../../../../fixtures/s4/control/discovery.transcript");
    let mut lines = fixture.lines();
    assert_eq!(
        lines.next(),
        Some("hbs-transcript 1 stage 4 device discovery")
    );
    let _handshake = [lines.next().unwrap(), lines.next().unwrap()];
    let request: serde_json::Value =
        serde_json::from_str(lines.next().unwrap().strip_prefix("> ").unwrap()).unwrap();
    let answer: serde_json::Value =
        serde_json::from_str(lines.next().unwrap().strip_prefix("< ").unwrap()).unwrap();
    assert_eq!(lines.next(), None);
    assert_eq!(
        Method::parse(request["method"].as_str().unwrap()),
        Some(Method::DriverDiscover)
    );
    assert_eq!(request["id"], answer["id"]);
    let query = DiscoveryQuery::decode(&raw(&request["params"].to_string())).unwrap();
    assert!(query.unknown_fields.is_empty());
    assert_eq!(
        query.value,
        DiscoveryQuery {
            driver: "demo.fan_ascii".into(),
            transport: "serial".into()
        }
    );
    let output = DiscoveryResult::decode(&raw(&answer["result"].to_string())).unwrap();
    assert!(output.unknown_fields.is_empty());
    assert_eq!(
        output.value.candidates,
        [
            DiscoveryCandidate {
                address: "serial:location=EXAMPLE-PORT".into(),
                hint: DiscoveryHint {
                    vendor: Some("Example".into()),
                    serial: Some("EXAMPLE0001".into()),
                    ..Default::default()
                }
            },
            DiscoveryCandidate {
                address: "serial:location=EXAMPLE-TWO".into(),
                hint: DiscoveryHint {
                    location: Some("EXAMPLE-TWO".into()),
                    ..Default::default()
                }
            },
        ]
    );
    let actual: serde_json::Value =
        serde_json::from_str(output.value.encode().unwrap().get()).unwrap();
    assert_eq!(actual, answer["result"]);
}
