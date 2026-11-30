//! The simulation engine session. Contract 36 in docs/interfaces/hbs_station.md.
mod bench;
pub mod monitor;
mod words;
pub use words::{Severity, StatusWord, channel_severity, phase_severity, status_text_in};
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod session;
pub use bench::*;
use gpui::{Context, EventEmitter, Task};
/// The client's error a refused, unsent or lost recovery keeps (FX-SAFE), so that a view can
/// word it, with the end of the engine it may name.
pub use hbs_engine_client::{ClientError, EngineEnd};
use hbs_engine_client::{ClientEvent, EngineControl};
pub use hbs_engine_client::{ControlMethod, HEARTBEAT_INTERVAL_MS};
use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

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
    Missing {
        path: Arc<Path>,
    },
    /// The engine file is there and could not be started: the client's error, worded in the
    /// language of the screen that shows it (S7-LANG4). Shared, so that the station's errors
    /// stay small.
    SpawnFailed {
        path: Arc<Path>,
        error: Arc<hbs_engine_client::ClientError>,
    },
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
    /// The monitor of the last simulation run that sent its values (FX-SIMMON). It outlives
    /// the run and its engine session until another run's first batch replaces it.
    pub run_monitor: Option<Arc<monitor::RunMonitor>>,
    /// Whose values the monitor shows ([`StationSnapshot::monitor`]).
    pub monitor_shown: monitor::MonitorShown,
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
    /// Why a manual operation cannot go now, in both screen languages.
    ManualUnavailable(hbs_schema::language::LocalizedText),
    Unavailable(EngineUnavailable),
    SessionBusy,
    BenchPending,
    BenchDataStale,
    NoSession,
    GenerationExhausted,
}
impl StationError {
    /// The reason alone, in `lang`.
    pub fn reason_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::Unavailable(e) => {
                // The engine fault starts with fixed words; the following path and detail stay exact.
                let mut reason = e.message_in(lang);
                if lang == hbs_schema::language::Language::English
                    && let Some(first) = reason.get_mut(..1)
                {
                    first.make_ascii_lowercase();
                }
                reason
            }
            Self::ManualUnavailable(reason) => reason.text(lang).to_owned(),
            Self::BenchDataStale => lang
                .label(
                    "cannot verify current bench state",
                    "현재 벤치 상태를 확인할 수 없음",
                )
                .into(),
            Self::BenchPending => lang
                .label("awaiting bench response", "벤치 요청의 응답을 기다리는 중")
                .into(),
            Self::SessionBusy => lang
                .label("engine session already open", "엔진 세션이 열려 있음")
                .into(),
            Self::GenerationExhausted => lang
                .label("session numbers exhausted", "세션 번호를 모두 사용함")
                .into(),
            Self::NoSession => lang
                .label("no open engine session", "열린 엔진 세션 없음")
                .into(),
        }
    }
    /// `쓸 수 없음(이유)` with the reason, in `lang` (`ux.md` 3).
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        hbs_schema::language::unavailable(lang, &self.reason_in(lang))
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
            Self::SpawnFailed { path, error } => hbs_schema::human_format!(
                lang,
                "Could not start engine: {}: {}",
                "엔진을 띄울 수 없음: {}: {}",
                path.display(),
                error.detail_in(lang)
            ),
        }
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
    /// The number of the last recovery without a connection (FX-SAFE).
    recovery_number: u64,
    /// The number of the last read of this PC's energization ledger that began, and that of the
    /// read the snapshot's `ledger` is (BB-X-4, [`LedgerTicket`]).
    ledger_begun: u64,
    ledger_held: u64,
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
            recovery_number: 0,
            ledger_begun: 0,
            ledger_held: 0,
            place: place.clone(),
            snapshot: Arc::new(StationSnapshot {
                engine: place.ok_or(EngineUnavailable::NoPlace),
                session: SessionState::Idle,
                bench: BenchSnapshot::default(),
                generation: 0,
                run_monitor: None,
                monitor_shown: monitor::MonitorShown::Bench,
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
