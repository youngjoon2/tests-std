//! Contracts 36–37. A selected run, its recorded evidence and its history.
mod control;
pub mod debug;
mod load;
mod removal;
pub mod reviewed_input;
pub use removal::SelectedRemoval;
mod result;
pub use result::*;
#[cfg(feature = "fixtures")]
pub mod fixtures;

use gpui::{Context, EventEmitter};
use hbs_engine_client::{ClientEvent, EngineControl, EngineEnd, NotStarted};
use hbs_record::ExitCode;
use hbs_schema::{Digest, Name, Source};
use hbs_text::TextDocument;
use std::{cell::RefCell, fmt, path::Path, rc::Rc, sync::Arc};

pub use hbs_engine_client::{DebugChanged, DebugOperation, DebugState, Frame, FrameKind, Known};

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
pub enum RunTarget {
    Simulated,
    Bench { session: u64 },
}

impl RunTarget {
    pub fn source(&self) -> Source {
        match self {
            Self::Simulated => Source::Simulated,
            Self::Bench { .. } => Source::Bench,
        }
    }
}

/// A recorded refusal stops at its own stage, even if the requested target was a bench.
pub fn stage_text(target: Source, refusal: Option<hbs_record::RefusalStage>) -> gpui::SharedString {
    stage_text_in(hbs_schema::language::Language::Korean, target, refusal)
}
pub fn stage_text_in(
    lang: hbs_schema::language::Language,
    target: Source,
    refusal: Option<hbs_record::RefusalStage>,
) -> gpui::SharedString {
    match refusal {
        Some(stage) => refusal_stage_text(lang, stage.as_str()),
        None => match target {
            Source::Simulated => lang.label("Simulation run", "시뮬레이션 실행").into(),
            Source::Bench => lang.label("Bench run", "벤치 실행").into(),
        },
    }
}
fn refusal_stage_text(lang: hbs_schema::language::Language, word: &str) -> gpui::SharedString {
    use hbs_record::RefusalStage;
    match RefusalStage::parse(word) {
        Some(RefusalStage::StaticCheck) => lang.label("Static check", "정적 검사").into(),
        Some(RefusalStage::Preflight) => lang.label("Preflight", "사전 점검").into(),
        Some(RefusalStage::BenchSession) => lang.label("Bench run", "벤치 실행").into(),
        _ => match lang {
            hbs_schema::language::Language::English => {
                format!("Value unknown to this version · {word}")
            }
            hbs_schema::language::Language::Korean => format!("이 버전이 모르는 값 {word}"),
        }
        .into(),
    }
}
#[cfg(test)]
#[test]
fn an_unrecognized_refusal_stage_retains_the_original_word() {
    assert_eq!(
        refusal_stage_text(hbs_schema::language::Language::Korean, "future_review").as_ref(),
        "이 버전이 모르는 값 future_review"
    );
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    pub target: RunTarget,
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
    ControlLost(hbs_record::ControlLoss),
    EngineEnded(EngineEnd),
    ClientError(Arc<hbs_engine_client::ClientError>),
    Refused(NotStarted),
    OutcomeUnknown(EngineEnd),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunView {
    pub debug: Option<Arc<DebugChanged>>,
    /// Shared receipt time. A newly opened panel uses the original engine sample.
    pub debug_received: Option<std::time::Instant>,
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
impl RunOutcome {
    pub fn message(&self) -> String {
        self.message_in(hbs_schema::language::Language::Korean)
    }
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match &self.cause {
            EndCause::Finished => lang.label("Ended", "끝남").into(),
            EndCause::Stopped => lang.label("Stopped", "정지 완료").into(),
            EndCause::ControlLost(reason) => format!(
                "{} · {}",
                lang.label("Control lost", "제어 상실"),
                reason.as_str()
            ),
            EndCause::Refused(reason) => reason.message.clone(),
            EndCause::EngineEnded(reason) => format!(
                "{} · {}",
                lang.label("Engine ended", "엔진 종료"),
                reason.detail()
            ),
            EndCause::ClientError(error) => format!(
                "{} · {}",
                lang.label("Control error", "제어 오류"),
                error.detail()
            ),
            EndCause::OutcomeUnknown(reason) => format!(
                "{} · {}",
                lang.label("Outcome unknown", "결과 불명"),
                reason.detail()
            ),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryState {
    Recorded { complete: bool, exit: ExitCode },
    Unreadable(ResultsError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEntry {
    pub owned_bytes: Result<u64, Arc<str>>,
    pub folder: Arc<Path>,
    pub started_utc: Arc<str>,
    pub target: Option<Source>,
    pub refusal: Option<hbs_record::RefusalStage>,
    pub source: Option<Source>,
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
    RemovalFinished {
        folder: Arc<Path>,
        result: Result<(), RunError>,
    },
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
    ReviewRequired(reviewed_input::RunReview),
    Busy,
    NoActiveRun,
    StopAlreadyRequested,
    InvalidInput(Arc<str>),
}
impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReviewRequired(_) => write!(f, "수락한 변경 줄 확인 필요"),
            Self::Busy => write!(f, "쓸 수 없음(실행 중인 테스트가 있음)"),
            Self::NoActiveRun => write!(f, "쓸 수 없음(진행 중인 실행 없음)"),
            Self::StopAlreadyRequested => write!(f, "쓸 수 없음(정지가 이미 요청됨)"),
            Self::InvalidInput(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
pub struct Runs {
    reviewed: reviewed_input::ReviewLedger,
    active: Option<control::Active>,
    next_id: u64,
    history_generation: u64,
    history_root: Option<Arc<Path>>,
    removal_owner: Arc<()>,
    removing: Option<Arc<Path>>,
    interrupted_removals:
        std::collections::BTreeMap<Arc<Path>, (RunEntry, Arc<hbs_run_store::RunSelection>)>,
    snapshot: Arc<RunsSnapshot>,
}
impl EventEmitter<RunsEvent> for Runs {}
impl Runs {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            reviewed: Default::default(),
            active: None,
            next_id: 0,
            history_generation: 0,
            history_root: None,
            removal_owner: Arc::new(()),
            removing: None,
            interrupted_removals: Default::default(),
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
    /// Pure lookup in the immutable result. A recorded input that failed to load keeps its error.
    pub fn input_text(
        &self,
        results: &RunResults,
        input: &Digest,
    ) -> Result<Option<Arc<TextDocument>>, ResultsError> {
        results.input_text(input)
    }
}
