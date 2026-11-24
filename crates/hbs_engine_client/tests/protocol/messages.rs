use super::{ClientError, EngineEnd};
use hbs_wire::{
    Known,
    control::{ErrorData, ErrorKind, ErrorObject},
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
