//! The simulation engine session. Contract 36 in docs/interfaces/hbs_station.md.
mod bench;
pub mod monitor;
mod words;
pub use words::{StatusWord, status_text, status_text_in};
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod session;
pub use bench::*;
use gpui::{Context, EventEmitter, Task};
use hbs_engine_client::{ClientEvent, EngineControl, EngineEnd};
pub use hbs_engine_client::{ControlMethod, HEARTBEAT_INTERVAL_MS};
use std::{cell::RefCell, fmt, path::Path, rc::Rc, sync::Arc};

/// Only the composition root resolves the executable beside the application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnginePlace(Arc<Path>);

impl EnginePlace {
    pub fn new(path: impl Into<Arc<Path>>) -> Option<Self> {
        let path = path.into();
        path.is_absolute().then_some(Self(path))
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineUnavailable {
    NoPlace,
    Missing { path: Arc<Path> },
    SpawnFailed { path: Arc<Path>, detail: Arc<str> },
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEnd {
    Closed,
    Exited { code: i64 },
    ExitedWithoutCode,
    Unavailable(EngineUnavailable),
}
impl SessionEnd {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::Closed => lang.label("Closed", "닫힘").into(),
            Self::Exited { code } => {
                hbs_schema::human_format!(lang, "Exit code {code}", "종료 코드 {code}")
            }
            Self::ExitedWithoutCode => lang
                .label("Exit code unknown", "종료 코드 알 수 없음")
                .into(),
            Self::Unavailable(reason) => reason.message_in(lang),
        }
    }
}
impl fmt::Display for SessionEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("닫힘"),
            Self::Exited { code } => write!(f, "종료 코드 {code}"),
            Self::ExitedWithoutCode => f.write_str("종료 코드 알 수 없음"),
            Self::Unavailable(reason) => write!(f, "{reason}"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Starting,
    Ready,
    Ending,
    ControlEnded(EngineEnd),
    Ended(SessionEnd),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationSnapshot {
    pub engine: Result<EnginePlace, EngineUnavailable>,
    pub session: SessionState,
    pub bench: BenchSnapshot,
    pub generation: u64,
}

#[derive(Clone)]
pub enum StationEvent {
    ClientError {
        generation: u64,
        error: hbs_engine_client::ClientError,
    },
    Changed(Arc<StationSnapshot>),
    SessionReady {
        generation: u64,
        control: Rc<RefCell<EngineControl>>,
    },
    Control {
        generation: u64,
        event: Arc<ClientEvent>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StationError {
    ManualUnavailable(Arc<str>),
    Unavailable(EngineUnavailable),
    SessionBusy,
    BenchPending,
    BenchDataStale,
    NoSession,
    GenerationExhausted,
}
impl StationError {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        let reason = match self {
            Self::Unavailable(e) => e.message_in(lang),
            Self::ManualUnavailable(reason) => reason.to_string(),
            Self::BenchDataStale => lang
                .label(
                    "Cannot verify current bench state",
                    "현재 벤치 상태를 확인할 수 없음",
                )
                .into(),
            Self::BenchPending => lang
                .label("Awaiting bench response", "벤치 요청의 응답을 기다리는 중")
                .into(),
            Self::SessionBusy => lang
                .label("Engine session already open", "엔진 세션이 열려 있음")
                .into(),
            Self::GenerationExhausted => lang
                .label("Session numbers exhausted", "세션 번호를 모두 사용함")
                .into(),
            Self::NoSession => lang
                .label("No open engine session", "열린 엔진 세션 없음")
                .into(),
        };
        hbs_schema::human_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
    }

    pub fn reason(&self) -> std::borrow::Cow<'_, str> {
        match self {
            Self::Unavailable(reason) => reason.to_string().into(),
            Self::BenchDataStale => "현재 벤치 상태를 확인할 수 없음".into(),
            Self::ManualUnavailable(reason) => reason.as_ref().into(),
            Self::BenchPending => "벤치 요청의 응답을 기다리는 중".into(),
            Self::SessionBusy => "엔진 세션이 열려 있음".into(),
            Self::GenerationExhausted => "세션 번호를 모두 사용함".into(),
            Self::NoSession => "열린 엔진 세션 없음".into(),
        }
    }
}
impl fmt::Display for StationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "쓸 수 없음({})", self.reason())
    }
}
impl EngineUnavailable {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::NoPlace => lang
                .label("Engine location unknown", "엔진 자리를 모름")
                .into(),
            Self::Missing { path } => hbs_schema::human_format!(
                lang,
                "Engine file missing: {}",
                "엔진 파일이 없음: {}",
                path.display()
            ),
            Self::SpawnFailed { path, detail } => hbs_schema::human_format!(
                lang,
                "Could not start engine: {}: {detail}",
                "엔진을 띄울 수 없음: {}: {detail}",
                path.display()
            ),
        }
    }
}
impl fmt::Display for EngineUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message_in(hbs_schema::language::Language::Korean))
    }
}

pub struct Station {
    snapshot: Arc<StationSnapshot>,
    place: Option<EnginePlace>,
    control: Option<Rc<RefCell<EngineControl>>>,
    heartbeat: Option<Task<()>>,
    abandoned: bool,
    bench_port: Option<Rc<RefCell<dyn hbs_engine_client::BenchControl>>>,
    bench_serial: u64,
}
impl EventEmitter<StationEvent> for Station {}
impl Station {
    pub fn new(place: Option<EnginePlace>, _: &mut Context<Self>) -> Self {
        Self {
            control: None,
            heartbeat: None,
            abandoned: false,
            bench_port: None,
            bench_serial: 0,
            place: place.clone(),
            snapshot: Arc::new(StationSnapshot {
                engine: place.ok_or(EngineUnavailable::NoPlace),
                session: SessionState::Idle,
                bench: BenchSnapshot::default(),
                generation: 0,
            }),
        }
    }
    /// The configured place survives a failed launch. A later explicit start checks it again.
    pub fn can_attempt_launch(&self) -> bool {
        self.place.is_some()
    }
    /// The ready handle for a request on an already-open engine.
    pub fn ready_control(&self) -> Option<(u64, Rc<RefCell<EngineControl>>)> {
        if self.snapshot.session != SessionState::Ready {
            return None;
        }
        Some((self.snapshot.generation, self.control.clone()?))
    }
    pub fn snapshot(&self) -> Arc<StationSnapshot> {
        self.snapshot.clone()
    }
}

pub use hbs_engine_client::{
    DigestExclusion, PackAction, PackArgv, PackConflict, PackGrant, PackInspection, PackMember,
    PackOperation, PackPin, PackReport, PackTransport, PackVerification, ReportPlace, ReportState,
    VerificationLevel,
};
