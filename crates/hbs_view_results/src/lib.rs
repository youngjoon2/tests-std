//! Contract 58. Recorded evidence and the source links of a selected run.
use gpui::{Entity, SharedString};
use hbs_record::{EndState, IterInfo, RefusalStage};
use hbs_runs::{HistoryState, RecordedVerdict, Runs};
use hbs_schema::{Detail, StepRef, Verdict};
use hbs_text::{CompareError, LineId};
use hbs_ui::icons::Icon;
use hbs_workspace::{Documents, Navigator};
use std::{fmt, path::Path, sync::Arc};
pub const STAGE: &str = "시뮬레이션 실행";
pub const RECORD_INCOMPLETE: &str = "기록 미완";
pub const ATTACHMENT_MISMATCH: &str = "첨부가 기록과 맞지 않음";
#[derive(Clone)]
pub struct ResultsServices {
    runs: Entity<Runs>,
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
}
impl ResultsServices {
    pub fn new(
        runs: Entity<Runs>,
        documents: Entity<Documents>,
        navigator: Entity<Navigator>,
    ) -> Self {
        Self {
            runs,
            documents,
            navigator,
        }
    }
    pub fn runs(&self) -> Entity<Runs> {
        self.runs.clone()
    }
    pub fn documents(&self) -> Entity<Documents> {
        self.documents.clone()
    }
    pub fn navigator(&self) -> Entity<Navigator> {
        self.navigator.clone()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkState {
    Searching,
    NotOpen,
    Same(LineId),
    Moved(LineId),
    Gone,
    Unavailable(Arc<str>),
    Limit(CompareError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultRowRecord {
    pub stage: gpui::SharedString,
    pub step: StepRef,
    pub title: Arc<str>,
    pub verdict: Verdict,
    pub word: Arc<str>,
    pub icon: Icon,
    pub iterations: Arc<[IterInfo]>,
    pub evidence: Arc<[RecordedVerdict]>,
    pub link: LinkState,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRecord {
    pub number: u64,
    pub source: hbs_schema::Source,
    pub role: Arc<str>,
    pub channel: Arc<str>,
    pub state: EndState,
    pub reason: Option<Detail>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownRecord {
    pub source: Option<&'static str>,
    pub stage: gpui::SharedString,
    pub folder: Arc<Path>,
    pub rows: Arc<[ResultRowRecord]>,
    pub channels: Arc<[ChannelRecord]>,
    pub refusal: Option<RefusalStage>,
    pub notices: Arc<[Arc<str>]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultsFrame {
    pub position: Option<hbs_runs::debug::RecordedPoint>,
    pub history_rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    pub visible_rows: Arc<[hbs_ui::tree::TreeRowFrame]>,
    pub history: Option<HistoryState>,
    pub shown: Option<Arc<ShownRecord>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsViewError {
    Unavailable(Arc<str>),
    Run(hbs_runs::RunError),
    Record(hbs_runs::ResultsError),
}
impl ResultsViewError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let model = lang.select(
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean,
        );
        match self {
            Self::Unavailable(reason) => {
                hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
            }
            Self::Run(e) => e.message_in(model),
            Self::Record(e) => e.message_in(model),
        }
    }
}
impl fmt::Display for ResultsViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
            Self::Run(error) => error.fmt(f),
            Self::Record(error) => error.fmt(f),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsEvent {
    Notice(SharedString),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovalPrompt {
    pub id: SharedString,
    pub spec: hbs_ui::modal::ModalSpec,
}
mod record;
mod view;
mod words;
pub use view::{ResultsView, create_results};
