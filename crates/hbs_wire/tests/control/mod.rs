//! Contract 33c: independent spellings, exact masks and explicit codec boundaries.

mod bench;
mod bench_layers;
mod debug;
mod live;
mod manual_values;
mod masks;
mod monitor;
mod pack_flow;
mod permits;
mod person;
mod recover;
mod requested_by;
mod start;
mod suites;
mod template;
mod values;

use crate::support::raw;
use hbs_wire::control::*;
use hbs_wire::device::{Body, MessageClass, MessageKind, PeerInfo};
use hbs_wire::{Known, RawJson};

/// Catches an unsupported target or control operation entering the stage-3 surface.
#[test]
fn control_methods_and_targets_are_fixed_and_independent() {
    use Direction::{ClientToEngine as Down, EngineToClient as Up};
    use MessageKind::{Notification, Request};
    assert_eq!(CONTROL_PROTOCOL, 1);
    let actual: Vec<_> = Method::ALL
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
        actual,
        [
            ("engine.initialize", Down, Request, MessageClass::Normal),
            ("run.start", Down, Request, MessageClass::Normal),
            ("run.stop", Down, Request, MessageClass::Urgent),
            ("engine.heartbeat", Down, Notification, MessageClass::Flow),
            ("run.progress", Up, Notification, MessageClass::Normal),
            ("run.credit", Down, Notification, MessageClass::Flow),
            ("run.finished", Up, Notification, MessageClass::Normal),
            ("engine.shutdown", Down, Request, MessageClass::Normal),
            ("bench.discover", Down, Request, MessageClass::Normal),
            ("bench.preflight", Down, Request, MessageClass::Normal),
            ("bench.connect", Down, Request, MessageClass::Normal),
            ("bench.arm", Down, Request, MessageClass::Normal),
            ("bench.keep", Down, Request, MessageClass::Normal),
            ("bench.safe", Down, Request, MessageClass::Urgent),
            ("bench.close", Down, Request, MessageClass::Urgent),
            // FX-SAFE: safing without a connection outruns the normal lane as `bench.safe`.
            ("bench.recover", Down, Request, MessageClass::Urgent),
            ("bench.permit", Down, Request, MessageClass::Normal),
            ("bench.changed", Up, Notification, MessageClass::Normal),
            ("run.debug_start", Down, Request, MessageClass::Normal),
            ("run.debug_control", Down, Request, MessageClass::Normal),
            ("run.debug_changed", Up, Notification, MessageClass::Normal),
            ("bench.manual", Down, Request, MessageClass::Normal),
            ("bench.monitor", Up, Notification, MessageClass::Normal),
            (
                "bench.monitor_credit",
                Down,
                Notification,
                MessageClass::Flow
            ),
            ("bench.observe", Down, Request, MessageClass::Normal),
            ("pack.manage", Down, Request, MessageClass::Normal),
            ("run.monitor", Up, Notification, MessageClass::Normal),
            ("run.monitor_credit", Down, Notification, MessageClass::Flow),
            // FX-LIVE fix round 1: a halt's inspection again, at the same token.
            (
                "run.debug_inspection",
                Up,
                Notification,
                MessageClass::Normal
            ),
            // FX-ASK2: a person asked, the person's answer, the asking's end.
            ("run.person_asked", Up, Notification, MessageClass::Normal),
            ("run.person_answer", Down, Request, MessageClass::Normal),
            ("run.person_ended", Up, Notification, MessageClass::Normal),
            // UXR-W3I: this PC's permits listed and one revoked, on the normal lane.
            ("permit.manage", Down, Request, MessageClass::Normal),
        ]
    );
    for method in Method::ALL {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
    for name in [
        "initialize",
        "run.safe",
        "bench.force_arm",
        "debug.continue",
        "driver.discover",
        "Run.start",
    ] {
        assert_eq!(Method::parse(name), None);
    }
    assert_eq!(
        Target::ALL.map(|target| target.as_str()),
        ["simulated", "bench"]
    );
    assert_eq!(Target::parse("simulated"), Some(Target::Simulated));
    assert_eq!(Target::parse("bench"), Some(Target::Bench));
}

/// Catches a wire spelling drift or a control error aliasing a device error code.
#[test]
fn response_and_frame_tables_preserve_their_distinctions() {
    macro_rules! table {
        ($kind:ty, $expected:expr) => {
            assert_eq!(<$kind>::ALL.map(|value| value.as_str()), $expected);
            for value in <$kind>::ALL {
                assert_eq!(<$kind>::parse(value.as_str()), Some(value));
                assert_eq!(<$kind>::parse(&value.as_str().to_uppercase()), None);
            }
            assert_eq!(<$kind>::parse("future"), None);
        };
    }
    table!(
        BenchPhase,
        [
            "disarmed",
            "armed",
            "running",
            "paused",
            "making_safe",
            "safe_confirmed",
            "safe_commanded",
            "safe_unconfirmed"
        ]
    );
    table!(
        DevicePhase,
        [
            "disconnected",
            "connecting",
            "connected",
            "identity_mismatch",
            "identity_unverifiable",
            "unresponsive",
            "unknown"
        ]
    );
    table!(
        DeviceIdentity,
        ["matched", "not_declared", "unverifiable", "mismatched"]
    );
    table!(
        ChannelOutcome,
        ["confirmed", "commanded", "failed", "unknown"]
    );
    table!(
        DebugOperation,
        [
            "continue",
            "step-over",
            "step-in",
            "step-out",
            "pause",
            "stop",
            "keep-paused",
            "replace-breakpoints"
        ]
    );
    table!(
        DebugState,
        [
            "running",
            "at-breakpoint",
            "paused",
            "at-failure",
            "stop-requested",
            "ended"
        ]
    );
    table!(
        PackOperation,
        [
            "inspect", "install", "enable", "disable", "develop", "template", "test"
        ]
    );
    table!(ReportPlace, ["input", "product", "user", "project"]);
    table!(
        ReportState,
        [
            "product",
            "product_unverified",
            "enabled",
            "not_enabled",
            "changed",
            "development",
            "unavailable"
        ]
    );
    table!(VerificationLevel, ["declared", "self_simulation"]);
    table!(PackConflict, ["conflict", "ambiguous_pin"]);
    table!(
        DigestExclusion,
        [
            "external_code",
            "site_packages",
            "interpreter",
            "vendor_dll",
            "equipment"
        ]
    );
    table!(
        EvidenceSource,
        [
            "manual_session",
            "bench_file",
            "bench_local",
            "profile",
            "driver_declaration",
            "engine",
            "bench_driver",
            "file",
            "host_record"
        ]
    );
    table!(
        EvidenceAbsence,
        ["file_missing", "file_unreadable", "no_address"]
    );
    table!(
        DiscoveryIssueKind,
        [
            "transport_missing",
            "transport_mismatch",
            "transport_unknown",
            "usb_identity",
            "serial_form",
            "com_number_range",
            "tcp_form",
            "host_name",
            "ipv6_host",
            "host_form",
            "ipv4_form",
            "port_form",
            "port_range",
            "interface_os_error",
            "interface_property",
            "interface_unavailable"
        ]
    );
    table!(
        MonitorIssueKind,
        [
            "read_unavailable",
            "unknown_stream",
            "stream_order",
            "raw_item"
        ]
    );
    table!(FrameKind, ["test", "group", "step"]);
    table!(StartKind, ["started", "not_started"]);
    table!(RefusalKind, ["digest_mismatch", "usage", "load", "busy"]);
    table!(
        ErrorKind,
        [
            "not_sent",
            "outcome_unknown",
            "io",
            "unsupported",
            "protocol_mismatch",
            "invalid_request",
            "busy",
            "arm_authority_missing",
            "identity_mismatch",
            "permit_expired",
            "permit_lifetime_exceeded",
            "permit_binding_mismatch",
            "permit_plan_unfit",
            "fingerprint_mismatch",
            "device_approval_missing",
            "pack_not_allowed",
            "safe_plan_unstored",
            "kick_capacity",
            "permit_watchdog_missing",
            "safety_bound_unknown",
            "protection_unconfirmed",
        ]
    );
    assert_eq!(
        ErrorKind::ALL.map(|kind| kind.code()),
        [
            101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117,
            118, 119, 120, 121
        ]
    );
    for (data, kind) in [
        (
            RefusalData::DigestMismatch {
                path: None,
                expected: "0".repeat(64),
                actual: "1".repeat(64),
            },
            RefusalKind::DigestMismatch,
        ),
        (
            RefusalData::Usage {
                detail: "example".into(),
            },
            RefusalKind::Usage,
        ),
        (
            RefusalData::Load {
                path: Some("tests/example.hbt".into()),
                detail: "example".into(),
            },
            RefusalKind::Load,
        ),
        (
            RefusalData::Busy {
                run: "example-run".into(),
            },
            RefusalKind::Busy,
        ),
    ] {
        assert_eq!(data.kind(), Known::Known(kind));
    }
    assert_eq!(
        RefusalData::Unrecognized {
            kind: "future".into(),
            data: RawJson::new(raw("{}"))
        }
        .kind(),
        Known::Unrecognized("future".into())
    );
}

/// FX-CLI3: the words of a refused start are both languages or nothing. A member of one
/// language alone, words that are not an object or a language that is not text are refused
/// with the member's name; a further member inside them is reported as unknown, not dropped.
/// The slips these catch: a missing `ko` read as an empty text, the words ignored when they are
/// malformed, and an unknown member inside them lost.
#[test]
fn the_words_of_a_refused_start_are_both_languages_or_nothing() {
    let reply = |words: &str| {
        raw(&format!(
            r#"{{"status":"not_started","target":"simulated","kind":"usage","data":{{"detail":"d"}},"message":"m","reason":{words}}}"#
        ))
    };
    for (words, error) in [
        (
            r#"{"en":"e"}"#,
            hbs_wire::WireError::Missing { field: "ko" },
        ),
        (
            r#"{"ko":"k"}"#,
            hbs_wire::WireError::Missing { field: "en" },
        ),
        (r#""e""#, hbs_wire::WireError::WrongType { field: "reason" }),
        (
            r#"{"en":"e","ko":1}"#,
            hbs_wire::WireError::WrongType { field: "ko" },
        ),
    ] {
        assert_eq!(StartReply::decode(&reply(words)), Err(error), "{words}");
    }
    let read = StartReply::decode(&reply(r#"{"en":"e","ko":"k","de":"x"}"#)).unwrap();
    assert_eq!(read.unknown_fields, ["reason.de"]);
    let StartReply::NotStarted(refused) = read.value else {
        panic!("not_started")
    };
    assert_eq!(
        refused.words.map(|words| (words.english, words.korean)),
        Some(("e".to_owned(), "k".to_owned()))
    );
}

pub(super) fn check<T: Body + PartialEq + std::fmt::Debug>(body: T, text: &str) {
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
/// Catches incorrect control fields, byte order, and typed values; no process or timer is involved.
#[test]
fn all_control_bodies_match_independent_hand_bytes() {
    let simulated = || Known::Known(Target::Simulated);
    check(
        Initialize {
            bench_control: None,
            protocol: 1,
            client: PeerInfo {
                name: "example".into(),
                version: "1".into(),
            },
        },
        r#"{"protocol":1,"client":{"name":"example","version":"1"}}"#,
    );
    check(
        Initialize {
            protocol: 1,
            client: PeerInfo {
                name: "example".into(),
                version: "1".into(),
            },
            bench_control: Some(false),
        },
        r#"{"protocol":1,"client":{"name":"example","version":"1"},"bench_control":false}"#,
    );
    check(
        Initialized {
            protocol: 1,
            engine: PeerInfo {
                name: "hbs".into(),
                version: "1".into(),
            },
            targets: vec![simulated()],
        },
        r#"{"protocol":1,"engine":{"name":"hbs","version":"1"},"targets":["simulated"]}"#,
    );
    check(
        Start {
            bench_session: None,
            tests: vec![InputFile {
                path: "tests/example.hbt".into(),
                sha256: "0".repeat(64),
            }],
            profile_chain: vec![InputFile {
                path: "dut/example.toml".into(),
                sha256: "1".repeat(64),
            }],
            input_sha256: Some("2".repeat(64)),
            test_inputs: vec![],
            target: simulated(),
            selection: Selection {
                tests: vec![],
                tags: vec![],
            },
            output_parent: "runs".into(),
            monitor: None,
            images: vec![],
            real_time: None,
            requested_by: None,
            suite: None,
        },
        r#"{"tests":[{"path":"tests/example.hbt","sha256":"0000000000000000000000000000000000000000000000000000000000000000"}],"profile_chain":[{"path":"dut/example.toml","sha256":"1111111111111111111111111111111111111111111111111111111111111111"}],"input_sha256":"2222222222222222222222222222222222222222222222222222222222222222","target":"simulated","selection":{"tests":[],"tags":[]},"output_parent":"runs"}"#,
    );
    check(
        StartReply::Started(Started {
            target: simulated(),
            run: "r1".into(),
            directory: "runs/r1".into(),
            started_utc: "2026-01-01T00:00:00Z".into(),
        }),
        r#"{"status":"started","target":"simulated","run":"r1","directory":"runs/r1","started_utc":"2026-01-01T00:00:00Z"}"#,
    );
    check(
        StartReply::NotStarted(NotStarted {
            target: simulated(),
            reason: RefusalData::Busy { run: "r1".into() },
            message: "실행 중".into(),
            words: None,
        }),
        r#"{"status":"not_started","target":"simulated","kind":"busy","data":{"run":"r1"},"message":"실행 중"}"#,
    );
    // FX-CLI3: the engine's words in both languages follow the message, in the shape of an
    // error's `data.reason`, as written by hand.
    check(
        StartReply::NotStarted(NotStarted {
            target: simulated(),
            reason: RefusalData::Load {
                path: Some("tests/example.hbt".into()),
                detail: "EXAMPLE detail".into(),
            },
            message: "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE detail".into(),
            words: Some(Box::new(ErrorReason {
                english: "hbs: tests/example.hbt: could not read file: EXAMPLE detail".into(),
                korean: "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE detail".into(),
            })),
        }),
        r#"{"status":"not_started","target":"simulated","kind":"load","data":{"path":"tests/example.hbt","detail":"EXAMPLE detail"},"message":"hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE detail","reason":{"en":"hbs: tests/example.hbt: could not read file: EXAMPLE detail","ko":"hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE detail"}}"#,
    );
    check(Stop { run: "r1".into() }, r#"{"run":"r1"}"#);
    check(StopRequested {}, r#"{"status":"requested"}"#);
    check(Heartbeat {}, "{}");
    check(
        Progress {
            target: simulated(),
            run: "r1".into(),
            frames: vec![],
        },
        r#"{"target":"simulated","run":"r1","frames":[]}"#,
    );
    check(Credit { run: "r1".into() }, r#"{"run":"r1"}"#);
    check(
        Finished {
            target: simulated(),
            run: "r1".into(),
            exit_code: 2,
            complete: true,
            directory: "runs/r1".into(),
        },
        r#"{"target":"simulated","run":"r1","exit_code":2,"complete":true,"directory":"runs/r1"}"#,
    );
    check(Shutdown {}, "{}");
    check(ShutdownAccepted {}, "{}");
    check(
        ErrorObject {
            code: 107,
            message: "example".into(),
            data: ErrorData {
                kind: Known::Known(ErrorKind::Busy),
                detail: None,
                reason: None,
            },
        },
        r#"{"code":107,"message":"example","data":{"kind":"busy"}}"#,
    );
    // FR-FNB-3: the host's reason in both languages follows the detail, as written by hand.
    check(
        ErrorObject {
            code: 106,
            message: "invalid_request".into(),
            data: ErrorData {
                kind: Known::Known(ErrorKind::InvalidRequest),
                detail: Some("bench_request_refused".into()),
                reason: Some(Box::new(hbs_wire::control::ErrorReason {
                    english: "EXAMPLE pack: no user pack location".into(),
                    korean: "EXAMPLE pack: 사용자 팩 자리 없음".into(),
                })),
            },
        },
        r#"{"code":106,"message":"invalid_request","data":{"kind":"invalid_request","detail":"bench_request_refused","reason":{"en":"EXAMPLE pack: no user pack location","ko":"EXAMPLE pack: 사용자 팩 자리 없음"}}}"#,
    );
}
