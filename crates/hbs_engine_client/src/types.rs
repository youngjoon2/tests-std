//! Values crossing the model/client boundary. Engine-authored messages remain untouched.

use crate::{Finished, NotStarted, Progress, Started};
use hbs_wire::{WireError, control::ErrorObject};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolFault {
    Version { expected: u32, received: u32 },
    Body { error: WireError, raw: String },
    UnknownMembers { fields: Vec<String>, raw: String },
    Unexpected { raw: String },
}

/// Why control ended; this is not a claim that the engine process or its devices stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineEnd {
    Unknown,
    Remote(ErrorObject),
    Transport(hbs_rpc::EndReason),
    Protocol(ProtocolFault),
}

impl EngineEnd {
    pub(crate) fn transport_end(reason: Option<hbs_rpc::EndReason>) -> Self {
        reason.map_or(Self::Unknown, Self::Transport)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartOutcome {
    /// A run folder exists. Its result must be read from its record after Finished.
    Started(Started),
    /// Nothing was written; reason data and the engine's text are separate.
    NotStarted(NotStarted),
    /// The start may have taken effect. There is no safe automatic retry.
    OutcomeUnknown { reason: EngineEnd },
}

/// No Display: views choose fixed UX state words and show the retained cause/data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientError {
    Launch(hbs_rpc::Error),
    Transport(hbs_rpc::Error),
    Protocol(ProtocolFault),
    Remote(ErrorObject),
    Ended(EngineEnd),
    NotReady,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientEvent {
    Monitor(std::sync::Arc<crate::MonitorUpdate>),
    Debug(std::sync::Arc<crate::DebugChanged>),
    Bench(std::sync::Arc<hbs_wire::control::BenchObservation>),
    Progress(Progress),
    Finished(Finished),
    Ended(EngineEnd),
    /// Diagnostics are raw bytes, not an invented protocol message or UTF-8 replacement.
    Stderr(Vec<u8>),
    StderrDropped(hbs_rpc::StderrLoss),
}

impl ProtocolFault {
    fn detail(&self) -> String {
        match self {
            Self::Version { expected, received } => {
                format!("프로토콜 판 {received}, 기대 {expected}")
            }
            Self::Body { error, raw } => {
                let cause = match error {
                    WireError::NotObject => "JSON 객체가 아님".into(),
                    WireError::DuplicateKey { key } => format!("키가 겹침 · {key}"),
                    WireError::Missing { field } => format!("필수 필드 없음 · {field}"),
                    WireError::WrongType { field } => format!("필드 값의 꼴이 다름 · {field}"),
                    WireError::Unencodable { detail } => detail.clone(),
                };
                format!("{cause} · {raw}")
            }
            Self::UnknownMembers { fields, raw } => {
                format!("이 버전이 모르는 값 {} · {raw}", fields.join(", "))
            }
            Self::Unexpected { raw } => format!("예상하지 않은 답 · {raw}"),
        }
    }
}
fn rpc_detail(error: &hbs_rpc::Error) -> String {
    let mut detail = format!("{} · {}", error.operation, error.detail);
    if let Some(path) = &error.path {
        detail.push_str(&format!(" · {}", path.display()));
    }
    if !error.excerpt.is_empty() {
        match std::str::from_utf8(&error.excerpt) {
            Ok(raw) => detail.push_str(&format!(" · {raw}")),
            Err(_) => {
                use std::fmt::Write;
                for byte in &error.excerpt {
                    let _ = write!(detail, " {byte:02x}");
                }
            }
        }
    }
    detail
}
impl EngineEnd {
    /// The observed cause, independently of any run outcome.
    pub fn detail(&self) -> String {
        match self {
            Self::Unknown => "알 수 없음".into(),
            Self::Remote(error) => remote_detail(error),
            Self::Protocol(fault) => fault.detail(),
            Self::Transport(reason) => match reason {
                hbs_rpc::EndReason::StdoutClosed => "표준 출력이 닫힘".into(),
                hbs_rpc::EndReason::OwnerDropped => "연결 소유자가 닫힘".into(),
                hbs_rpc::EndReason::InputClosed => "표준 입력이 닫힘".into(),
                hbs_rpc::EndReason::Fault(error) => rpc_detail(error),
            },
        }
    }
}
fn control_label(kind: &hbs_wire::control::ErrorKind) -> &'static str {
    match kind {
        hbs_wire::control::ErrorKind::NotSent => "보내지 못함",
        hbs_wire::control::ErrorKind::OutcomeUnknown => "결과 불명",
        hbs_wire::control::ErrorKind::Io => "입출력 오류",
        hbs_wire::control::ErrorKind::Unsupported => "지원하지 않음",
        hbs_wire::control::ErrorKind::ProtocolMismatch => "프로토콜 판이 다름",
        hbs_wire::control::ErrorKind::InvalidRequest => "요청이 올바르지 않음",
        hbs_wire::control::ErrorKind::Busy => "다른 요청이 진행 중임",
        hbs_wire::control::ErrorKind::ArmAuthorityMissing => "무장 안 됨",
        hbs_wire::control::ErrorKind::IdentityMismatch => "신원 불일치",
        hbs_wire::control::ErrorKind::PermitExpired => "허가 만료",
        hbs_wire::control::ErrorKind::PermitLifetimeExceeded => "허가 수명 상한 초과",
        hbs_wire::control::ErrorKind::PermitBindingMismatch => "허가와 벤치가 다름",
        hbs_wire::control::ErrorKind::PermitPlanUnfit => "계획을 확인할 수 없음",
        hbs_wire::control::ErrorKind::FingerprintMismatch => "안전 지문 불일치",
        hbs_wire::control::ErrorKind::DeviceApprovalMissing => "장비별 승인 필요",
        hbs_wire::control::ErrorKind::PackNotAllowed => "허용 안 됨",
        hbs_wire::control::ErrorKind::SafePlanUnstored => "안전 계획 저장 안 됨",
        hbs_wire::control::ErrorKind::KickCapacity => "워치독 수 상한 초과",
        hbs_wire::control::ErrorKind::PermitWatchdogMissing => "워치독 확인 불가",
        hbs_wire::control::ErrorKind::SafetyBoundUnknown => "안전 한계 확인 불가",
        hbs_wire::control::ErrorKind::ProtectionUnconfirmed => "보호 확인 불가",
    }
}
/// Display a host reason spelling. Unrecognized spellings retain their original bytes.
pub fn bench_reason(raw: &str) -> String {
    if let Some(kind) = hbs_wire::control::ErrorKind::parse(raw) {
        return control_label(&kind).into();
    }
    let text = match raw {
        "deadline" | "arming_deadline" => "응답 없음",
        "stdout_closed" => "표준 출력이 닫힘",
        "health_unconfirmed" => "상태 알 수 없음",
        "rejected" => "쓸 수 없음(거부)",
        "out_of_range" => "쓸 수 없음(한계 초과)",
        "not_understood" => "확인할 수 없음",
        "arming_interrupted" => "무장 안 됨",
        "safety_requested" => "안전 상태로 · 요청됨",
        "restart_failed" => "재시작 실패",
        "restoration_failed" => "안전 미확인",
        "record_failed" => "저장 실패",
        "fingerprint_changed" => "안전 지문 불일치",
        "no_open_bench" => "연결 안 됨",
        "not_idle_armed" => "무장 안 됨",
        _ => return format!("이 버전이 모르는 값 {raw}"),
    };
    text.to_owned()
}
fn remote_detail(error: &ErrorObject) -> String {
    let kind = match &error.data.kind {
        hbs_wire::Known::Known(kind) => control_label(kind).to_owned(),
        hbs_wire::Known::Unrecognized(raw) => format!("이 버전이 모르는 값 {raw}"),
    };
    let mut text = match &error.data.kind {
        hbs_wire::Known::Known(k) if error.message == k.as_str() => {
            format!("코드 {} · {kind}", error.code)
        }
        _ => format!("{} · 코드 {} · {kind}", error.message, error.code),
    };
    if let Some(detail) = &error.data.detail {
        text.push_str(&format!(" · {detail}"));
    }
    text
}
impl ClientError {
    /// Preserve the underlying cause and any original remote text for the displaying layer.
    pub fn detail(&self) -> String {
        match self {
            Self::Launch(error) | Self::Transport(error) => rpc_detail(error),
            Self::Protocol(fault) => fault.detail(),
            Self::Remote(error) => remote_detail(error),
            Self::Ended(reason) => reason.detail(),
            Self::NotReady => "제어 통로가 준비되지 않음".into(),
        }
    }
}
#[cfg(test)]
#[path = "../tests/protocol/messages.rs"]
mod messages;

#[cfg(test)]
mod end_reason {
    use super::*;
    #[test]
    fn an_exhausted_event_stream_preserves_only_an_observed_transport_cause() {
        assert_eq!(EngineEnd::transport_end(None), EngineEnd::Unknown);
        assert_eq!(
            EngineEnd::transport_end(Some(hbs_rpc::EndReason::OwnerDropped)),
            EngineEnd::Transport(hbs_rpc::EndReason::OwnerDropped)
        );
    }
}
