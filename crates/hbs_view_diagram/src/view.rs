use crate::{MarkKind, PlanInterval};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Window,
    prelude::*,
};
use hbs_plan::{Lane, SlotId, SourceMap};
use hbs_schema::StepRef;
use hbs_text::LineId;
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use hbs_workspace::{
    Analysis, AnalysisKey, DerivedState, DocumentAnalysis, DocumentId, Documents, Navigator, Now,
};
use std::{fmt, sync::Arc};

#[derive(Clone)]
pub struct DiagramServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl DiagramServices {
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
pub struct ChainRecord {
    pub source: SourceMap,
    pub step: StepRef,
    pub label: Arc<str>,
    pub depth: usize,
    pub foldable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkRecord {
    pub source: SourceMap,
    pub kind: MarkKind,
    pub interval: Option<PlanInterval>,
    pub lane: Option<(SlotId, Lane)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagramFrame {
    pub state: DerivedState,
    pub key: Option<AnalysisKey>,
    pub chain: Option<Arc<[ChainRecord]>>,
    pub timeline: Option<Arc<[MarkRecord]>>,
    pub highlighted: Option<LineId>,
    pub folded: Option<Arc<[LineId]>>,
    pub rows_built: Option<usize>,
    pub message: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagramError {
    NotInThisStage,
    Unavailable(SharedString),
}
impl fmt::Display for DiagramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}

pub struct DiagramView {
    document: DocumentId,
    services: DiagramServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: DiagramFrame,
}

pub fn create_diagram(
    document: DocumentId,
    services: DiagramServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<DiagramView> {
    cx.new(|cx| DiagramView {
        document,
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: DiagramFrame {
            state: DerivedState::Unavailable(Arc::from("이 단계에 없음")),
            key: None,
            chain: None,
            timeline: None,
            folded: None,
            highlighted: None,
            rows_built: None,
            message: None,
        },
    })
}
impl DiagramView {
    pub fn services(&self) -> &DiagramServices {
        &self.services
    }
    pub fn frame(&self, _cx: &App) -> DiagramFrame {
        self.frame.clone()
    }

    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn set_analysis(
        &mut self,
        _analysis: Option<Arc<DocumentAnalysis>>,
        _now: Option<Now>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        Err(DiagramError::NotInThisStage)
    }
    pub fn set_folded(
        &mut self,
        _line: LineId,
        _folded: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        Err(DiagramError::NotInThisStage)
    }
    pub fn select_line(
        &mut self,
        _line: LineId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), DiagramError> {
        Err(DiagramError::NotInThisStage)
    }
}
impl Focusable for DiagramView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for DiagramView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = DiagramError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope("diagram", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .child(message)
    }
}
