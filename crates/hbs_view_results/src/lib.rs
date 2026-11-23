//! Contract 58. Recorded evidence and the source links of a selected run.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, prelude::*,
};
use hbs_record::{EndState, IterInfo, RefusalStage};
use hbs_runs::{HistoryState, RecordedVerdict, RunResults, Runs};
use hbs_schema::{Detail, StepRef, Verdict};
use hbs_text::{CompareError, LineId};
use hbs_ui::{UiAppearance, focus_handle, focus_scope, icons::Icon};
use hbs_workspace::{Documents, Navigator};
use std::{fmt, path::Path, sync::Arc};
pub const STAGE: &str = "시뮬레이션 실행";
pub const RECORD_INCOMPLETE: &str = "기록 미완";
pub const ATTACHMENT_MISMATCH: &str = "첨부가 기록과 맞지 않음";
pub const RESULT_NOTICES: [(&str, Icon); 2] = [
    (RECORD_INCOMPLETE, Icon::Warning),
    (ATTACHMENT_MISMATCH, Icon::Warning),
];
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
    Same(LineId),
    Moved(LineId),
    Gone,
    Unavailable(Arc<str>),
    Limit(CompareError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultRowRecord {
    pub stage: &'static str,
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
    pub role: Arc<str>,
    pub channel: Arc<str>,
    pub state: EndState,
    pub reason: Option<Detail>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownRecord {
    /// Source word from the record header, if the header was read.
    pub source: Option<&'static str>,
    pub stage: &'static str,
    pub folder: Arc<Path>,
    pub rows: Arc<[ResultRowRecord]>,
    pub channels: Arc<[ChannelRecord]>,
    pub refusal: Option<RefusalStage>,
    pub notices: Arc<[Arc<str>]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultsFrame {
    pub history: Option<HistoryState>,
    pub shown: Option<Arc<ShownRecord>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsViewError {
    NotInThisStage,
    Unavailable(Arc<str>),
}
impl fmt::Display for ResultsViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsEvent {
    Notice(SharedString),
}
pub struct ResultsView {
    services: ResultsServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: ResultsFrame,
}
pub fn create_results(
    services: ResultsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<ResultsView> {
    cx.new(|cx| ResultsView {
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: ResultsFrame {
            history: None,
            shown: None,
            rows_built: None,
            message: None,
        },
    })
}
impl ResultsView {
    pub fn services(&self) -> &ResultsServices {
        &self.services
    }
    pub fn frame(&self) -> ResultsFrame {
        self.frame.clone()
    }
    pub fn show(
        &mut self,
        _folder: Arc<Path>,
        _results: Arc<RunResults>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        Err(ResultsViewError::NotInThisStage)
    }
    pub fn go_to(
        &mut self,
        _row: usize,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        Err(ResultsViewError::NotInThisStage)
    }
}
impl EventEmitter<ResultsEvent> for ResultsView {}
impl Focusable for ResultsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for ResultsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = ResultsViewError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope("results", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .child(message)
    }
}
