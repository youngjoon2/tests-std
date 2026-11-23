use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Window,
    prelude::*,
};
use hbs_schema::Severity;
use hbs_text::{ByteRange, Revision};
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use hbs_workspace::{
    Analysis, CheckLayer, DocumentAnalysis, DocumentId, Documents, Freshness, LayerReason,
    Navigator, Now,
};
use std::path::Path;
use std::{fmt, sync::Arc};

#[derive(Clone)]
pub struct ProblemsServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl ProblemsServices {
    pub fn new(
        documents: Entity<Documents>,
        navigator: Entity<Navigator>,
        analysis: Entity<Analysis>,
    ) -> Self {
        Self {
            documents,
            navigator,
            analysis,
        }
    }
    pub fn documents(&self) -> Entity<Documents> {
        self.documents.clone()
    }
    pub fn navigator(&self) -> Entity<Navigator> {
        self.navigator.clone()
    }
    pub fn analysis(&self) -> Entity<Analysis> {
        self.analysis.clone()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerRecord {
    Counts {
        by_severity: Arc<[(Severity, usize)]>,
        freshness: Freshness,
    },
    Unavailable(LayerReason),
    Searching,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemRecord {
    pub severity: Severity,
    pub layer: CheckLayer,
    pub kind: Arc<str>,
    pub message: Arc<str>,
    pub line: u32,
    pub column: u32,
    pub range: ByteRange,
    pub revision: Revision,
    pub freshness: Freshness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileGroupRecord {
    pub document: DocumentId,
    pub path: Arc<Path>,
    pub layers: [LayerRecord; 3],
    pub rows: Arc<[ProblemRecord]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemsScope {
    OpenDocuments,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemsFrame {
    pub scope: ProblemsScope,
    pub files: Option<Arc<[FileGroupRecord]>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemsError {
    NotInThisStage,
    Unavailable(SharedString),
}
impl fmt::Display for ProblemsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}

pub struct ProblemsView {
    services: ProblemsServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: ProblemsFrame,
}

pub fn create_problems(
    services: ProblemsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<ProblemsView> {
    cx.new(|cx| ProblemsView {
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: ProblemsFrame {
            scope: ProblemsScope::OpenDocuments,
            files: None,
            rows_built: None,
            message: None,
        },
    })
}
impl ProblemsView {
    pub fn services(&self) -> &ProblemsServices {
        &self.services
    }
    pub fn frame(&self, _cx: &App) -> ProblemsFrame {
        self.frame.clone()
    }

    pub fn set_analysis(
        &mut self,
        _document: DocumentId,
        _analysis: Option<Arc<DocumentAnalysis>>,
        _now: Option<Now>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ProblemsError> {
        Err(ProblemsError::NotInThisStage)
    }
    pub fn go_to(
        &mut self,
        _document: DocumentId,
        _row: usize,
        _cx: &mut Context<Self>,
    ) -> Result<(), ProblemsError> {
        Err(ProblemsError::NotInThisStage)
    }
}
impl Focusable for ProblemsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for ProblemsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = ProblemsError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope("problems", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .child(message)
    }
}
