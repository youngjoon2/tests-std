//! Contract 58. Recorded evidence and the source links of a selected run.
use gpui::{Entity, SharedString};
use hbs_record::{EndState, IterInfo, RefusalStage};
use hbs_runs::{HistoryState, RecordedVerdict, Runs};
use hbs_schema::{Detail, StepRef, Verdict};
use hbs_text::{CompareError, LineId};
use hbs_ui::icons::Icon;
use hbs_workspace::{Documents, Navigator};
use std::{path::Path, sync::Arc};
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
    /// The name of the file that holds the line, from the record's inputs; `None` when the
    /// record does not settle it (FR-UXB-26).
    pub file: Option<Arc<str>>,
}
/// A cause row of the record: a node error or a call the guard refused, with the line it
/// happened on (FR-GAP-7). Enter on the row goes to that line, as on a result row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseRowRecord {
    pub step: StepRef,
    pub text: Arc<str>,
    pub file: Option<Arc<str>>,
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
    /// The node errors and refused calls, in record order (FR-GAP-7).
    pub causes: Arc<[CauseRowRecord]>,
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
/// The language of the models' words for the view's language.
pub(crate) fn model_language(lang: hbs_ui::UiLanguage) -> hbs_workspace::Language {
    lang.select(
        hbs_workspace::Language::English,
        hbs_workspace::Language::Korean,
    )
}
impl ResultsViewError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let model = model_language(lang);
        match self {
            Self::Unavailable(reason) => hbs_schema::language::unavailable(model, reason),
            Self::Run(e) => e.message_in(model),
            Self::Record(e) => e.message_in(model),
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
