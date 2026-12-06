//! Values crossing the model/client boundary. Engine-authored messages remain untouched.

use crate::{Finished, NotStarted, Places, Progress, Started};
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
    /// What the engine holds at the halt of the last [`ClientEvent::Debug`] changed while it is
    /// held (a manual call or read at it): its inspection now, at the same token (FX-LIVE fix
    /// round 1). The halt's other members are its observation's.
    Inspection(std::sync::Arc<crate::DebugInspection>),
    /// The engine of the active run asks the caller's person a person line (FX-ASK2): the
    /// answer goes with [`crate::EngineControl::answer_person`] while it is asked.
    Person(std::sync::Arc<crate::PersonAsked>),
    /// The engine no longer asks that asking: it took an answer, its wait reached its limit on a
    /// real clock, or a stop, a pause or the run's end withdrew it.
    PersonEnded(crate::PersonEnded),
    Bench(std::sync::Arc<hbs_wire::control::BenchObservation>),
    Progress(Progress),
    Finished(Finished),
    Ended(EngineEnd),
    /// Diagnostics are raw bytes, not an invented protocol message or UTF-8 replacement.
    Stderr(Vec<u8>),
    StderrDropped(hbs_rpc::StderrLoss),
}

impl ProtocolFault {
    /// The fault in `lang`, the line received with its host locations as `places` names them.
    fn detail_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::Version { expected, received } => {
                hbs_schema::human_format!(
                    lang,
                    "Protocol version {received}, expected {expected}",
                    "프로토콜 판 {received}, 기대 {expected}"
                )
            }
            // The codec's fault in its own words (`WireError::message_in`, package FU-LANG): one
            // place builds the words of a wire fault (package FU3-ENG E5).
            Self::Body { error, raw } => {
                format!("{} · {}", error.message_in(lang), places.engine(raw))
            }
            Self::UnknownMembers { fields, raw } => {
                hbs_schema::human_format!(
                    lang,
                    "Value unknown to this version {} · {}",
                    "이 버전이 모르는 값 {} · {}",
                    fields.join(", "),
                    places.engine(raw)
                )
            }
            Self::Unexpected { raw } => hbs_schema::human_format!(
                lang,
                "Unexpected response · {}",
                "예상하지 않은 답 · {}",
                places.engine(raw)
            ),
        }
    }
}
impl EngineEnd {
    /// The observed cause in `lang`, independently of any run outcome. There is no default
    /// language: the displaying layer passes its window's (S7-LANG4). A transport's end is said
    /// in `hbs_rpc`'s own words of it (`EndReason::said`, package FU3-ENG F4), the one place
    /// they are made.
    pub fn detail_in(&self, lang: hbs_schema::language::Language) -> String {
        self.detail_with(lang, Places::Written)
    }

    /// [`EngineEnd::detail_in`] with each host location it holds as `places` names it: the
    /// engine's words and the lines it sent are the host's words (judgment J91), so an AI
    /// operation's words name those locations by their places (contract 59, 7).
    pub fn detail_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::Unknown => hbs_schema::language::StatusWord::Unknown.text(lang).into(),
            Self::Remote(error) => remote_detail(lang, error, places),
            Self::Protocol(fault) => fault.detail_with(lang, places),
            Self::Transport(hbs_rpc::EndReason::Fault(error)) => rpc_error(error, places),
            Self::Transport(reason) => reason.said(lang.labels()),
        }
    }
}

/// The transport's words of its error (`hbs_rpc::Error::said`): the location it holds as a value
/// (the program a launch started, the folder it started it in) and those in the bytes it
/// quotes (a line the engine wrote) as `places` names them.
fn rpc_error(error: &hbs_rpc::Error, places: Places<'_>) -> String {
    match places {
        Places::Written => error.said(),
        Places::Shown(show) => places.engine(&error.said_with_paths(show)).into_owned(),
    }
}
/// Select a pair of static labels in a presentation layer without importing its UI or settings model.
pub type BenchLabels = fn(&'static str, &'static str) -> &'static str;
fn control_label_in(lang: BenchLabels, kind: &hbs_wire::control::ErrorKind) -> &'static str {
    match kind {
        hbs_wire::control::ErrorKind::NotSent => lang("Not sent", "보내지 못함"),
        hbs_wire::control::ErrorKind::OutcomeUnknown => lang("Outcome unknown", "결과 불명"),
        hbs_wire::control::ErrorKind::Io => lang("I/O error", "입출력 오류"),
        hbs_wire::control::ErrorKind::Unsupported => lang("Unsupported", "지원하지 않음"),
        hbs_wire::control::ErrorKind::ProtocolMismatch => {
            lang("Protocol version mismatch", "프로토콜 판이 다름")
        }
        hbs_wire::control::ErrorKind::InvalidRequest => {
            lang("Invalid request", "요청이 올바르지 않음")
        }
        hbs_wire::control::ErrorKind::Busy => {
            lang("Another request is in progress", "다른 요청이 진행 중임")
        }
        hbs_wire::control::ErrorKind::ArmAuthorityMissing => lang("Disarmed", "무장 안 됨"),
        hbs_wire::control::ErrorKind::IdentityMismatch => lang("Identity mismatch", "신원 불일치"),
        hbs_wire::control::ErrorKind::PermitExpired => lang("Permit expired", "허가 만료"),
        hbs_wire::control::ErrorKind::PermitLifetimeExceeded => {
            lang("Permit lifetime exceeded", "허가 수명 상한 초과")
        }
        hbs_wire::control::ErrorKind::PermitBindingMismatch => {
            lang("Permit does not match the bench", "허가와 벤치가 다름")
        }
        hbs_wire::control::ErrorKind::PermitPlanUnfit => {
            lang("Cannot verify the plan", "계획을 확인할 수 없음")
        }
        hbs_wire::control::ErrorKind::FingerprintMismatch => {
            lang("Safety fingerprint mismatch", "안전 지문 불일치")
        }
        hbs_wire::control::ErrorKind::DeviceApprovalMissing => {
            lang("Device-specific approval required", "장비별 승인 필요")
        }
        hbs_wire::control::ErrorKind::PackNotAllowed => lang("Not permitted", "허용 안 됨"),
        hbs_wire::control::ErrorKind::SafePlanUnstored => {
            lang("Safety plan not stored", "안전 계획 저장 안 됨")
        }
        hbs_wire::control::ErrorKind::KickCapacity => {
            lang("Watchdog limit exceeded", "워치독 수 상한 초과")
        }
        hbs_wire::control::ErrorKind::PermitWatchdogMissing => {
            lang("Cannot verify watchdog", "워치독 확인 불가")
        }
        hbs_wire::control::ErrorKind::SafetyBoundUnknown => {
            lang("Cannot verify safety bound", "안전 한계 확인 불가")
        }
        hbs_wire::control::ErrorKind::ProtectionUnconfirmed => {
            lang("Protection unconfirmed", "보호 확인 불가")
        }
    }
}
/// Display a host reason spelling with the labels of the displaying layer's language.
/// Unrecognized spellings retain their original bytes.
pub fn bench_reason_in(lang: BenchLabels, raw: &str) -> String {
    if let Some(words) = late_reason_in(lang, raw) {
        return words;
    }
    if let Some(kind) = hbs_wire::control::ErrorKind::parse(raw) {
        return control_label_in(lang, &kind).into();
    }
    let text = match raw {
        "deadline" | "arming_deadline" => lang("No response", "응답 없음"),
        "stdout_closed" => lang("Standard output closed", "표준 출력이 닫힘"),
        "health_unconfirmed" => lang("State unknown", "상태 알 수 없음"),
        "rejected" => lang("Unavailable (rejected)", "쓸 수 없음(거부)"),
        "out_of_range" => lang("Unavailable (limit exceeded)", "쓸 수 없음(한계 초과)"),
        "not_understood" => lang("Cannot verify", "확인할 수 없음"),
        "arming_interrupted" => lang("Disarmed", "무장 안 됨"),
        "safety_requested" => lang("Make safe · Requested", "안전 상태로 · 요청됨"),
        "restart_failed" => lang("Restart failed", "재시작 실패"),
        // A device whose adapter the ladder ended, with none open since (ENG-LATE fix round 1).
        "adapter_ended" => {
            hbs_schema::language::StatusWord::NoAdapterEndedByLadder.label_with(lang)
        }
        "restoration_failed" => lang("Safety unconfirmed", "안전 미확인"),
        "record_failed" => lang("Save failed", "저장 실패"),
        "fingerprint_changed" => lang("Safety fingerprint mismatch", "안전 지문 불일치"),
        "no_open_bench" => lang("Disconnected", "연결 안 됨"),
        "not_idle_armed" => lang("Disarmed", "무장 안 됨"),
        // The other host spellings of this version (`hbs_wire.md` 29, FR-FNB-9).
        "bench_connected" => lang("Connected", "연결됨"),
        "safety_pending" => lang("Making safe", "안전화 중"),
        "stale_session" => lang(
            "Unavailable (another bench connection)",
            "쓸 수 없음(다른 벤치 연결)",
        ),
        "inputs_changed" => lang("Unavailable (inputs changed)", "쓸 수 없음(입력이 바뀜)"),
        "digest_mismatch" => lang(
            "Unavailable (digest mismatch)",
            "쓸 수 없음(다이제스트 불일치)",
        ),
        "reconnect_required" => lang(
            "Unavailable (reconnect required)",
            "쓸 수 없음(다시 연결 필요)",
        ),
        "wiring_missing" => lang("Unavailable (wiring missing)", "쓸 수 없음(배선 없음)"),
        "wiring_duplicate" => lang("Unavailable (wired twice)", "쓸 수 없음(중복 배선)"),
        "wired_device_missing" => lang(
            "Unavailable (wired device missing)",
            "쓸 수 없음(배선한 장비 없음)",
        ),
        "invalid_body" => lang("Unavailable (invalid request)", "쓸 수 없음(잘못된 요청)"),
        "invalid_utf8" => lang("Unavailable (not UTF-8)", "쓸 수 없음(UTF-8이 아님)"),
        "bench_request_refused" => lang("Unavailable (request refused)", "쓸 수 없음(요청 거부)"),
        "engine_refused" => lang("Unavailable (engine refused)", "쓸 수 없음(엔진 거부)"),
        "store_busy" => lang(
            "Unavailable (PC store busy)",
            "쓸 수 없음(PC 저장소 사용 중)",
        ),
        "store_format" => lang(
            "Unavailable (PC store format)",
            "쓸 수 없음(PC 저장소 형식)",
        ),
        "machine_store_failed" => lang(
            "Unavailable (PC store failed)",
            "쓸 수 없음(PC 저장소 실패)",
        ),
        "link_failed" => lang(
            "Unavailable (device link failed)",
            "쓸 수 없음(장비 연결 실패)",
        ),
        "driver_exit_unknown" => lang(
            "Unavailable (driver exit unknown)",
            "쓸 수 없음(드라이버 종료 모름)",
        ),
        "driver_still_running" => lang(
            "Unavailable (driver still running)",
            "쓸 수 없음(드라이버 실행 중)",
        ),
        _ => {
            return format!(
                "{} {raw}",
                lang("Value unknown to this version", "이 버전이 모르는 값")
            );
        }
    };
    text.to_owned()
}
/// The bench reason of the ladder's late results (ENG-LATE, `ux.md` 3): the late actions of one
/// connection in their order, joined by `+` (`restarted_late+ended_late`), each in its fixed
/// words, then the device's `상태 알 수 없음`: a late result never reaches a safe state, and a
/// late close does not hide that the restart came late. `None` unless every part is a late
/// action.
fn late_reason_in(lang: BenchLabels, raw: &str) -> Option<String> {
    use hbs_schema::language::StatusWord;
    let mut words = Vec::new();
    for action in raw.split('+') {
        words.push(
            match action {
                "restarted_late" => StatusWord::LateRestartNotUsed,
                "restart_failed_late" => StatusWord::LateRestartFailed,
                "ended_late" => StatusWord::LateAdapterEnd,
                "end_failed_late" => StatusWord::LateAdapterEndUnconfirmed,
                _ => return None,
            }
            .label_with(lang),
        );
    }
    words.push(StatusWord::StateUnknown.label_with(lang));
    Some(words.join(" · "))
}
/// The engine's error reply in `lang`: its kind, its text, its detail and its host's reason, the
/// engine's words with their host locations as `places` names them.
fn remote_detail(
    lang: hbs_schema::language::Language,
    error: &ErrorObject,
    places: Places<'_>,
) -> String {
    let kind = match &error.data.kind {
        hbs_wire::Known::Known(kind) => control_label_in(lang.labels(), kind).to_owned(),
        hbs_wire::Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.text(lang)
        ),
    };
    let mut text = match &error.data.kind {
        hbs_wire::Known::Known(k) if error.message == k.as_str() => {
            hbs_schema::human_format!(lang, "Code {} · {kind}", "코드 {} · {kind}", error.code)
        }
        _ => hbs_schema::human_format!(
            lang,
            "Code {} · {kind} · {}",
            "코드 {} · {kind} · {}",
            error.code,
            hbs_schema::language::RawSource::Engine.marked_in(lang, &places.engine(&error.message))
        ),
    };
    // The engine's text and detail are the engine side's prose (`ux.md` 13.1, the named
    // limit): each after the engine's raw marker.
    if let Some(detail) = &error.data.detail {
        text.push_str(" · ");
        text.push_str(
            &hbs_schema::language::RawSource::Engine.marked_in(lang, &places.engine(detail)),
        );
    }
    // The host's reason in this language (FR-FNB-3).
    if let Some(reason) = &error.data.reason {
        let reason = places.engine(match lang {
            hbs_schema::language::Language::English => &reason.english,
            hbs_schema::language::Language::Korean => &reason.korean,
        });
        text.push_str(&hbs_schema::human_format!(
            lang,
            " · Reason · {reason}",
            " · 이유 · {reason}"
        ));
    }
    text
}
impl ClientError {
    /// FX-ASK3 (F1): whether this refusal of [`crate::EngineControl::answer_person`] says the
    /// asking had ended before the answer reached it, so the asking's end is the engine's to say
    /// (`run.person_ended`, `run.finished`) and the refusal is no failure of the answer's: the
    /// client no longer had that asking open (`NotReady`: its end came first), or the engine
    /// refused it as no asking open, the run's end or an answer after the limit
    /// (`hbs_wire::control::PersonRefusal::asking_ended`). Any other refusal leaves the asking
    /// open, or ends the session.
    pub fn person_asking_ended(&self) -> bool {
        match self {
            Self::NotReady => true,
            Self::Remote(error) => {
                error.data.kind
                    == hbs_wire::Known::Known(hbs_wire::control::ErrorKind::InvalidRequest)
                    && error
                        .data
                        .detail
                        .as_deref()
                        .and_then(hbs_wire::control::PersonRefusal::parse)
                        .is_some_and(hbs_wire::control::PersonRefusal::asking_ended)
            }
            Self::Launch(_) | Self::Transport(_) | Self::Protocol(_) | Self::Ended(_) => false,
        }
    }

    /// The underlying cause and any original remote text, in `lang`. There is no default
    /// language: the displaying layer passes its window's (S7-LANG4).
    pub fn detail_in(&self, lang: hbs_schema::language::Language) -> String {
        self.detail_with(lang, Places::Written)
    }

    /// [`ClientError::detail_in`] with each host location it holds as `places` names it (the
    /// transport's error with its location as a value, the engine's words by their places:
    /// judgment J91, contract 59, 7).
    pub fn detail_with(&self, lang: hbs_schema::language::Language, places: Places<'_>) -> String {
        match self {
            Self::Launch(error) | Self::Transport(error) => rpc_error(error, places),
            Self::Protocol(fault) => fault.detail_with(lang, places),
            Self::Remote(error) => remote_detail(lang, error, places),
            Self::Ended(reason) => reason.detail_with(lang, places),
            Self::NotReady => lang
                .label("Control channel not ready", "제어 통로가 준비되지 않음")
                .into(),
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
