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

/// ENG-LATE (fix round 1, F2): the bench reason of the ladder's late results is each late action
/// of the connection in its order, in its fixed words of `ux.md` 3, and always the device's
/// `상태 알 수 없음` after them: a late close keeps the late restart before it, and no late
/// result reads as a safe end (no "confirmed"). A device whose adapter the ladder ended has its
/// own words. A part that is not a late action makes the whole a value unknown to this version.
/// The slips: a late action shown as a value unknown to this version or as the on-time restart's
/// words, a composite whose earlier action is dropped, a late reason without the device's state
/// unknown.
#[test]
fn the_late_results_of_the_ladder_read_in_order_and_end_with_state_unknown() {
    let english = |english: &'static str, _: &'static str| english;
    let korean = |_: &'static str, korean: &'static str| korean;
    for (raw, en, ko) in [
        (
            "restarted_late",
            "Late restart (not used) · State unknown",
            "늦은 재시작(쓰지 않음) · 상태 알 수 없음",
        ),
        (
            "restart_failed_late",
            "Late restart failed · State unknown",
            "늦은 재시작 실패 · 상태 알 수 없음",
        ),
        (
            "ended_late",
            "Late adapter end · State unknown",
            "늦은 어댑터 종료 · 상태 알 수 없음",
        ),
        (
            "restarted_late+ended_late",
            "Late restart (not used) · Late adapter end · State unknown",
            "늦은 재시작(쓰지 않음) · 늦은 어댑터 종료 · 상태 알 수 없음",
        ),
        (
            "restarted_late+end_failed_late",
            "Late restart (not used) · Late adapter end unconfirmed · State unknown",
            "늦은 재시작(쓰지 않음) · 늦은 어댑터 종료 확인 못 함 · 상태 알 수 없음",
        ),
        (
            "adapter_ended",
            "No adapter (ended by the ladder)",
            "어댑터 없음(사다리가 끝냄)",
        ),
    ] {
        assert_eq!(crate::bench_reason_in(english, raw), en, "{raw}");
        assert_eq!(crate::bench_reason_in(korean, raw), ko, "{raw}");
    }
    assert_eq!(
        crate::bench_reason_in(english, "restarted_late+EXAMPLE_unknown"),
        "Value unknown to this version restarted_late+EXAMPLE_unknown"
    );
}

/// Judgment J91 (review FU3 lens A re-review R-F2, `EngineEnd::Remote` and the same shape): the
/// engine's words in an end or an error (an error reply's text, detail and host's reason; a line
/// it sent; the bytes a transport fault quotes) and the location a transport error holds as a
/// value are named by their places in an AI operation's words, and the rest stays; a person's
/// screen (`detail_in`) keeps them as written. Catches an absolute host path left in any of the
/// engine's words, the transport error's own path named by its spelling instead of its value, and
/// a screen's words changed.
#[test]
fn the_host_locations_in_an_end_or_an_error_are_named_by_their_places() {
    let store = r"C:\EXAMPLE\machine\trust.json";
    let remote = ErrorObject {
        code: 106,
        message: format!("hbs: {store}: read: EXAMPLE system text"),
        data: ErrorData {
            kind: Known::Known(ErrorKind::InvalidRequest),
            detail: Some(format!(
                r#"Machine(Io {{ file: "{}" }})"#,
                store.replace('\\', r"\\")
            )),
            reason: Some(Box::new(ErrorReason {
                english: format!("hbs: {store}: read: EXAMPLE system text"),
                korean: format!("hbs: {store}: 읽기: EXAMPLE system text"),
            })),
        },
    };
    let raw = format!(r#"["{}"]"#, r"\\\\?\\C:\\EXAMPLE\\runs\\r1");
    let fault = hbs_rpc::Error {
        kind: hbs_rpc::ErrorKind::Read,
        operation: "read stdout".into(),
        detail: "EXAMPLE system text".into(),
        path: Some(r"C:\EXAMPLE\install\hbs.exe".into()),
        excerpt: format!("hbs: {store}").into_bytes(),
    };
    let ends = [
        (
            EngineEnd::Remote(remote.clone()),
            "Code 106 · Invalid request · Engine text · hbs: STORE: read: EXAMPLE system text · Engine detail · Machine(Io { file: \"STORE\" }) · Reason · hbs: STORE: read: EXAMPLE system text",
        ),
        (
            EngineEnd::Protocol(ProtocolFault::Unexpected { raw: raw.clone() }),
            r#"Unexpected response · ["RECORDS"]"#,
        ),
        (
            EngineEnd::Transport(hbs_rpc::EndReason::Fault(fault.clone())),
            "read stdout · EXAMPLE system text · PROGRAM · hbs: STORE",
        ),
    ];
    let asked = std::cell::RefCell::new(Vec::new());
    let show = |path: &std::path::Path| {
        asked.borrow_mut().push(path.to_path_buf());
        if path.ends_with("trust.json") {
            "STORE"
        } else if path.ends_with("hbs.exe") {
            "PROGRAM"
        } else {
            "RECORDS"
        }
        .to_owned()
    };
    let places = crate::Places::Shown(&show);
    for (end, english) in ends {
        assert_eq!(end.detail_with(English, places), english);
        assert_eq!(
            ClientError::Ended(end.clone()).detail_with(English, places),
            english
        );
        for lang in [English, Korean] {
            let screen = end.detail_with(lang, crate::Places::Written);
            assert_eq!(screen, end.detail_in(lang));
            assert!(screen.contains("EXAMPLE"), "{screen}");
            assert!(!end.detail_with(lang, places).contains(r"C:\"), "{lang:?}");
        }
    }
    assert_eq!(
        ClientError::Remote(remote).detail_with(Korean, places),
        "코드 106 · 요청이 올바르지 않음 · 엔진 원문 · hbs: STORE: read: EXAMPLE system text · 엔진 세부 원문 · Machine(Io { file: \"STORE\" }) · 이유 · hbs: STORE: 읽기: EXAMPLE system text"
    );
    assert_eq!(
        ClientError::Launch(fault.clone()).detail_with(Korean, places),
        "read stdout · EXAMPLE system text · PROGRAM · hbs: STORE"
    );
    assert_eq!(
        ClientError::Transport(fault).detail_in(Korean),
        format!(r"read stdout · EXAMPLE system text · C:\EXAMPLE\install\hbs.exe · hbs: {store}")
    );
    assert!(
        asked
            .borrow()
            .contains(&std::path::PathBuf::from(r"C:\EXAMPLE\install\hbs.exe"))
    );
}
