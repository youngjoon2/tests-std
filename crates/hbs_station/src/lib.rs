//! The simulation engine session. Contract 36 in docs/interfaces/hbs_station.md.
#[cfg(feature = "fixtures")]
pub mod fixtures;
use gpui::{Context, EventEmitter};
use hbs_engine_client::{ClientEvent, EngineControl, EngineEnd};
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
    NotInThisStage,
    Unavailable(EngineUnavailable),
    SessionBusy,
    NoSession,
}
impl fmt::Display for StationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => write!(f, "쓸 수 없음(엔진 세션 본문이 이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
            Self::SessionBusy => write!(f, "쓸 수 없음(엔진 세션이 열려 있음)"),
            Self::NoSession => write!(f, "쓸 수 없음(열린 엔진 세션 없음)"),
        }
    }
}
impl fmt::Display for EngineUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlace => write!(f, "엔진 자리를 모름"),
            Self::Missing { path } => write!(f, "엔진 파일이 없음: {}", path.display()),
            Self::SpawnFailed { path, detail } => {
                write!(f, "엔진을 띄울 수 없음: {}: {detail}", path.display())
            }
        }
    }
}

pub struct Station {
    snapshot: Arc<StationSnapshot>,
}
impl EventEmitter<StationEvent> for Station {}
impl Station {
    pub fn new(place: Option<EnginePlace>, _: &mut Context<Self>) -> Self {
        Self {
            snapshot: Arc::new(StationSnapshot {
                engine: place.ok_or(EngineUnavailable::NoPlace),
                session: SessionState::Idle,
                generation: 0,
            }),
        }
    }
    pub fn snapshot(&self) -> Arc<StationSnapshot> {
        self.snapshot.clone()
    }
    pub fn start_session(&mut self, _: &mut Context<Self>) -> Result<(), StationError> {
        Err(StationError::NotInThisStage)
    }
    /// Caller departs. Close control stdin without sending shutdown or waiting for an acknowledgement.
    pub fn abandon_session(&mut self, _: &mut Context<Self>) -> Result<(), StationError> {
        Err(StationError::NotInThisStage)
    }
    pub fn end_session(&mut self, _: &mut Context<Self>) -> Result<(), StationError> {
        Err(StationError::NotInThisStage)
    }
}
