use super::{ClientError, EngineEnd, ProtocolFault};
use hbs_wire::{
    Known,
    control::{ErrorData, ErrorKind, ErrorObject, ErrorReason},
};

use hbs_schema::language::Language::{English, Korean};

#[test]
fn an_unobserved_end_and_a_remote_unknown_start_keep_different_causes() {
    assert_eq!(EngineEnd::Unknown.detail_in(English), "Unknown");
    assert_eq!(EngineEnd::Unknown.detail_in(Korean), "알 수 없음");
    let remote = ErrorObject {
        code: 102,
        message: "시작 뒤 응답을 잃음".into(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::OutcomeUnknown),
            detail: Some("EXAMPLE session acknowledgement".into()),
            reason: None,
        },
    };
    let expected = "코드 102 · 결과 불명 · 엔진 원문 · 시작 뒤 응답을 잃음 · 엔진 세부 원문 · EXAMPLE session acknowledgement";
    assert_eq!(
        EngineEnd::Remote(remote.clone()).detail_in(Korean),
        expected
    );
    assert_eq!(ClientError::Remote(remote).detail_in(Korean), expected);
}

/// Catches a client error whose words do not follow the language the displaying layer
/// passes (S7-LANG4, ACC-7.5): each cause the client words itself is in the language asked
/// for, the engine's own text stays as written, and a transport cause (the operation and the
/// system's text) is the same in both.
#[test]
fn the_client_error_details_are_in_the_language_asked_for() {
    let remote = ErrorObject {
        code: 102,
        message: "EXAMPLE engine text".into(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::OutcomeUnknown),
            detail: None,
            reason: None,
        },
    };
    let launch = hbs_rpc::Error {
        kind: hbs_rpc::ErrorKind::RelativeExecutable,
        operation: "engine launch".into(),
        detail: "EXAMPLE system text".into(),
        path: None,
        excerpt: Vec::new(),
    };
    let cases = [
        (
            ClientError::NotReady,
            "Control channel not ready",
            "제어 통로가 준비되지 않음",
        ),
        (
            ClientError::Remote(remote),
            "Code 102 · Outcome unknown · Engine text · EXAMPLE engine text",
            "코드 102 · 결과 불명 · 엔진 원문 · EXAMPLE engine text",
        ),
        (
            ClientError::Ended(EngineEnd::Transport(hbs_rpc::EndReason::StdoutClosed)),
            "Standard output closed",
            "표준 출력이 닫힘",
        ),
        (
            ClientError::Launch(launch),
            "engine launch · EXAMPLE system text",
            "engine launch · EXAMPLE system text",
        ),
    ];
    for (error, english, korean) in cases {
        assert_eq!(error.detail_in(English), english, "{error:?}");
        assert_eq!(error.detail_in(Korean), korean, "{error:?}");
    }
}

/// FU3-ENG E5: the words of a body the codec could not read are the codec's own words of that
/// fault (`WireError::message_in`) in the language asked for, followed by the line as received;
/// the client builds no words of its own for a wire fault. The slips: a variant worded here
/// again (other words than the codec's, as before), a language swapped, the line left out.
#[test]
fn a_body_fault_is_said_in_the_codecs_words_of_that_fault() {
    use hbs_wire::WireError;
    let raw = "EXAMPLE received line";
    let faults = [
        (
            WireError::NotObject,
            "Expected a JSON object",
            "JSON 객체가 아니다",
        ),
        (
            WireError::DuplicateKey { key: "run".into() },
            "Duplicate key: run",
            "같은 키가 둘이다: run",
        ),
        (
            WireError::Missing { field: "frames" },
            "Missing member: frames",
            "멤버가 없다: frames",
        ),
        (
            WireError::WrongType { field: "target" },
            "Invalid member type: target",
            "멤버의 꼴이 다르다: target",
        ),
        (
            WireError::Unencodable {
                detail: "EXAMPLE value".into(),
            },
            "Unsupported value: EXAMPLE value",
            "쓸 수 없는 값: EXAMPLE value",
        ),
    ];
    for (error, english, korean) in faults {
        assert_eq!(error.message_in(English), english);
        assert_eq!(error.message_in(Korean), korean);
        let fault = ProtocolFault::Body {
            error: error.clone(),
            raw: raw.into(),
        };
        assert_eq!(
            EngineEnd::Protocol(fault.clone()).detail_in(English),
            format!("{english} · {raw}")
        );
        assert_eq!(
            ClientError::Protocol(fault).detail_in(Korean),
            format!("{korean} · {raw}")
        );
    }
}

/// FR-FNB-3: a refusal that carries the host's reason in both languages shows the reason of the
/// language asked for after the kind and the detail; without a reason nothing is added. Before
/// the fix the reply had no reason and the screen showed only the spelling.
#[test]
fn a_remote_refusal_shows_the_hosts_reason_in_the_language_asked_for() {
    let remote = ErrorObject {
        code: 106,
        message: "invalid_request".into(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::InvalidRequest),
            detail: Some("bench_request_refused".into()),
            reason: Some(Box::new(ErrorReason {
                english: "EXAMPLE pack: installed version conflicts".into(),
                korean: "EXAMPLE pack: 설치된 판과 충돌".into(),
            })),
        },
    };
    let error = ClientError::Remote(remote);
    assert_eq!(
        error.detail_in(English),
        "Code 106 · Invalid request · Engine detail · bench_request_refused · Reason · EXAMPLE pack: installed version conflicts"
    );
    assert_eq!(
        error.detail_in(Korean),
        "코드 106 · 요청이 올바르지 않음 · 엔진 세부 원문 · bench_request_refused · 이유 · EXAMPLE pack: 설치된 판과 충돌"
    );
}

/// FR-FNB-9: every host spelling of this version reads as a word of the table, never as a value
/// unknown to this version; a spelling the table does not hold still keeps its bytes.
#[test]
fn every_host_spelling_of_this_version_has_a_word() {
    let labels = |english: &'static str, _: &'static str| english;
    for raw in [
        "inputs_changed",
        "digest_mismatch",
        "stale_session",
        "safety_pending",
        "bench_connected",
        "bench_request_refused",
        "store_busy",
        "store_format",
        "link_failed",
        "engine_refused",
        "machine_store_failed",
        "reconnect_required",
        "wiring_missing",
        "wiring_duplicate",
        "wired_device_missing",
        "invalid_body",
        "invalid_utf8",
        "driver_exit_unknown",
        "driver_still_running",
    ] {
        let word = crate::bench_reason_in(labels, raw);
        assert!(!word.contains("Value unknown"), "{raw}: {word}");
        assert!(!word.contains(raw), "{raw}: {word}");
    }
    assert_eq!(
        crate::bench_reason_in(labels, "EXAMPLE_unknown"),
        "Value unknown to this version EXAMPLE_unknown"
    );
}
