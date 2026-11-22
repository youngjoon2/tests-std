//! Contract 33c: independent spellings, exact masks and explicit codec boundaries.

mod masks;

use crate::support::raw;
use hbs_wire::control::*;
use hbs_wire::device::{Body, MessageClass, MessageKind, PeerInfo};
use hbs_wire::{Known, RawJson, WireError};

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
        ]
    );
    for method in Method::ALL {
        assert_eq!(Method::parse(method.as_str()), Some(method));
    }
    for name in [
        "initialize",
        "run.safe",
        "bench.arm",
        "debug.continue",
        "driver.discover",
        "Run.start",
    ] {
        assert_eq!(Method::parse(name), None);
    }
    assert_eq!(Target::ALL.map(|target| target.as_str()), ["simulated"]);
    assert_eq!(Target::parse("simulated"), Some(Target::Simulated));
    assert_eq!(Target::parse("bench"), None);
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
            "busy"
        ]
    );
    assert_eq!(
        ErrorKind::ALL.map(|kind| kind.code()),
        [101, 102, 103, 104, 105, 106, 107]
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

fn pending<T: Body>(body: T, text: &str) {
    assert_eq!(body.encode().map(|_| ()), Err(WireError::NotInThisStage));
    assert_eq!(
        T::decode(&raw(text)).map(|_| ()),
        Err(WireError::NotInThisStage)
    );
}

/// Catches accidental success from a new body stub; no process or timer is involved.
#[test]
fn all_control_bodies_expose_the_pending_codec_boundary() {
    let simulated = || Known::Known(Target::Simulated);
    pending(
        Initialize {
            protocol: 1,
            client: PeerInfo {
                name: "example".into(),
                version: "1".into(),
            },
        },
        r#"{"protocol":1,"client":{"name":"example","version":"1"}}"#,
    );
    pending(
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
    pending(
        Start {
            tests: vec![InputFile {
                path: "tests/example.hbt".into(),
                sha256: "0".repeat(64),
            }],
            profile_chain: vec![InputFile {
                path: "dut/example.toml".into(),
                sha256: "1".repeat(64),
            }],
            input_sha256: "2".repeat(64),
            target: simulated(),
            selection: Selection {
                tests: vec![],
                tags: vec![],
            },
            output_parent: "runs".into(),
        },
        r#"{"tests":[],"profile_chain":[],"input_sha256":"example","target":"simulated","selection":{"tests":[],"tags":[]},"output_parent":"runs"}"#,
    );
    pending(
        StartReply::Started(Started {
            target: simulated(),
            run: "r1".into(),
            directory: "runs/r1".into(),
            started_utc: "2026-01-01T00:00:00Z".into(),
        }),
        r#"{"status":"started","target":"simulated","run":"r1","directory":"runs/r1","started_utc":"2026-01-01T00:00:00Z"}"#,
    );
    pending(
        StartReply::NotStarted(NotStarted {
            target: simulated(),
            reason: RefusalData::Busy { run: "r1".into() },
            message: "실행 중".into(),
        }),
        r#"{"status":"not_started","target":"simulated","kind":"busy","data":{"run":"r1"},"message":"실행 중"}"#,
    );
    pending(Stop { run: "r1".into() }, r#"{"run":"r1"}"#);
    pending(StopRequested {}, r#"{"status":"requested"}"#);
    pending(Heartbeat {}, "{}");
    pending(
        Progress {
            target: simulated(),
            run: "r1".into(),
            frames: vec![],
        },
        r#"{"target":"simulated","run":"r1","frames":[]}"#,
    );
    pending(Credit { run: "r1".into() }, r#"{"run":"r1"}"#);
    pending(
        Finished {
            target: simulated(),
            run: "r1".into(),
            exit_code: 2,
            complete: true,
            directory: "runs/r1".into(),
        },
        r#"{"target":"simulated","run":"r1","exit_code":2,"complete":true,"directory":"runs/r1"}"#,
    );
    pending(Shutdown {}, "{}");
    pending(ShutdownAccepted {}, "{}");
    pending(
        ErrorObject {
            code: 107,
            message: "example".into(),
            data: ErrorData {
                kind: Known::Known(ErrorKind::Busy),
                detail: None,
            },
        },
        r#"{"code":107,"message":"example","data":{"kind":"busy"}}"#,
    );
}
