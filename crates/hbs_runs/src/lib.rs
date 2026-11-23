//! Contract 36. Model of one simulation run, its immutable result and the history.
mod result;
pub use result::*;
#[cfg(feature = "fixtures")]
pub mod fixtures;

use gpui::{Context, EventEmitter};
use hbs_engine_client::{ClientEvent, EngineControl, EngineEnd, NotStarted};
use hbs_record::ExitCode;
use hbs_schema::{Digest, Name};
use hbs_text::TextDocument;
use std::{cell::RefCell, fmt, path::Path, rc::Rc, sync::Arc};

pub use hbs_engine_client::{Frame, FrameKind, Known};

/// Within a saved test file. In the single-test case the engine selects by title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunScope {
    File,
    Test(Arc<str>),
    Tag(Name),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputFile {
    pub path: Arc<Path>,
    pub digest: Digest,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    pub file: RunInputFile,
    pub scope: RunScope,
    /// Leaf first, each parent follows its child. Supplied by the saved input resolver.
    pub profile_chain: Arc<[RunInputFile]>,
    pub inputs: Arc<[RunInputFile]>,
    pub input_digest: Digest,
    pub out: Arc<Path>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RunId(u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Running,
    StopRequested,
    Ended,
}
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndCause {
    Finished,
    Stopped,
    EngineEnded(EngineEnd),
    ClientError(Arc<hbs_engine_client::ClientError>),
    Refused(NotStarted),
    OutcomeUnknown(EngineEnd),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunView {
    pub id: RunId,
    pub request: Arc<RunRequest>,
    pub phase: Phase,
    pub frames: Arc<[Frame]>,
    pub folder: Option<Arc<Path>>,
    pub outcome: Option<Arc<RunOutcome>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunOutcome {
    pub cause: EndCause,
    pub exit: Option<ExitCode>,
    pub results: Result<Arc<RunResults>, ResultsError>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryState {
    Recorded { complete: bool, exit: ExitCode },
    Unreadable(ResultsError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEntry {
    pub folder: Arc<Path>,
    pub started_utc: Arc<str>,
    pub state: EntryState,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryState {
    NotRead,
    Reading,
    Ready(Arc<[RunEntry]>),
    Failed { out: Arc<Path>, detail: Arc<str> },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunsSnapshot {
    pub current: Option<Arc<RunView>>,
    pub last: Option<Arc<RunRequest>>,
    pub history: HistoryState,
}
#[derive(Clone, Debug)]
pub enum RunsEvent {
    ControlError {
        id: RunId,
        detail: Arc<str>,
    },
    Changed(Arc<RunsSnapshot>),
    Opened {
        folder: Arc<Path>,
        results: Result<Arc<RunResults>, ResultsError>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    NotInThisStage,
    Busy,
    NoActiveRun,
    StopAlreadyRequested,
    InvalidInput(Arc<str>),
}
impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => write!(f, "쓸 수 없음(실행 제어 본문이 이 단계에 없음)"),
            Self::Busy => write!(f, "쓸 수 없음(실행 중인 테스트가 있음)"),
            Self::NoActiveRun => write!(f, "쓸 수 없음(진행 중인 실행 없음)"),
            Self::StopAlreadyRequested => write!(f, "쓸 수 없음(정지가 이미 요청됨)"),
            Self::InvalidInput(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
pub struct Runs {
    snapshot: Arc<RunsSnapshot>,
}
impl EventEmitter<RunsEvent> for Runs {}
impl Runs {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            snapshot: Arc::new(RunsSnapshot {
                current: None,
                last: None,
                history: HistoryState::NotRead,
            }),
        }
    }
    pub fn snapshot(&self) -> Arc<RunsSnapshot> {
        self.snapshot.clone()
    }
    pub fn start(
        &mut self,
        _generation: u64,
        _control: Rc<RefCell<EngineControl>>,
        _request: RunRequest,
        _cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        Err(RunError::NotInThisStage)
    }
    pub fn receive(
        &mut self,
        _generation: u64,
        _event: &ClientEvent,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        Err(RunError::NotInThisStage)
    }
    pub fn stop(&mut self, _id: RunId, _cx: &mut Context<Self>) -> Result<(), RunError> {
        Err(RunError::NotInThisStage)
    }
    pub fn read_history(&mut self, _out: &Path, _cx: &mut Context<Self>) -> Result<(), RunError> {
        Err(RunError::NotInThisStage)
    }
    pub fn open_record(&mut self, _folder: &Path, _cx: &mut Context<Self>) -> Result<(), RunError> {
        Err(RunError::NotInThisStage)
    }
    /// Pure lookup in the immutable result. A recorded input that failed to load keeps its error.
    pub fn input_text(
        &self,
        results: &RunResults,
        input: &Digest,
    ) -> Result<Option<Arc<TextDocument>>, ResultsError> {
        results.input_text(input)
    }
}
