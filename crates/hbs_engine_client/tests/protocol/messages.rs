use super::{ClientError, EngineEnd};
use hbs_wire::{
    Known,
    control::{ErrorData, ErrorKind, ErrorObject},
};

#[test]
fn an_unobserved_end_and_a_remote_unknown_start_keep_different_causes() {
    assert_eq!(EngineEnd::Unknown.detail(), "알 수 없음");
    let remote = ErrorObject {
        code: 102,
        message: "시작 뒤 응답을 잃음".into(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::OutcomeUnknown),
            detail: Some("EXAMPLE session acknowledgement".into()),
        },
    };
    let expected = "코드 102 · 결과 불명 · 엔진 원문 · 시작 뒤 응답을 잃음 · 엔진 세부 원문 · EXAMPLE session acknowledgement";
    assert_eq!(EngineEnd::Remote(remote.clone()).detail(), expected);
    assert_eq!(ClientError::Remote(remote).detail(), expected);
}
