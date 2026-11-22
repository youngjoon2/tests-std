use std::fmt;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_plan::{Projected, SourceMap};
use hbs_text::LineId;
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
pub use hbs_workspace::DerivedState;
use hbs_workspace::{
    Analysis, AnalysisKey, DocumentAnalysis, DocumentId, Documents, Navigator, Now,
};

/// Service handles are private so construction has one stable entry point.
#[derive(Clone)]
pub struct StepsServices {
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    analysis: Entity<Analysis>,
}
impl StepsServices {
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

/// One source card. Parts retain their projection values and order, including nested loops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardRecord {
    pub source: SourceMap,
    pub title: Option<Arc<str>>,
    pub raw: Arc<str>,
    pub unresolved: bool,
    pub parts: Arc<[Projected]>,
}

/// Cheap immutable record of what the last render displayed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepsFrame {
    pub state: DerivedState,
    pub key: Option<AnalysisKey>,
    pub cards: Arc<[CardRecord]>,
    pub rows_built: usize,
    pub visible: Arc<[LineId]>,
    pub highlighted: Option<LineId>,
    pub folded: Arc<[LineId]>,
    pub reparented: Arc<[LineId]>,
    pub reindented: Arc<[LineId]>,
    pub message: Option<SharedString>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDirection {
    Up,
    Down,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsError {
    NotInThisStage,
    Unavailable(SharedString),
}
impl fmt::Display for StepsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepsEvent {
    Notice(SharedString),
}

pub struct StepsView {
    document: DocumentId,
    services: StepsServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: StepsFrame,
}

/// Infallible construction. The tab index participates in the containing focus region.
pub fn create_steps(
    document: DocumentId,
    services: StepsServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<StepsView> {
    cx.new(|cx| StepsView {
        document,
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: StepsFrame {
            state: DerivedState::Searching,
            key: None,
            cards: Arc::from([]),
            rows_built: 0,
            visible: Arc::from([]),
            highlighted: None,
            folded: Arc::from([]),
            reparented: Arc::from([]),
            reindented: Arc::from([]),
            message: None,
        },
    })
}
impl StepsView {
    pub fn frame(&self, _cx: &App) -> StepsFrame {
        self.frame.clone()
    }
    pub fn document(&self) -> DocumentId {
        self.document
    }
    pub fn services(&self) -> &StepsServices {
        &self.services
    }
    /// The same reception path used by Analysis events and hand analyses in tests.
    pub fn set_analysis(
        &mut self,
        _analysis: Option<Arc<DocumentAnalysis>>,
        _now: Option<Now>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        Err(StepsError::NotInThisStage)
    }
    pub fn select_line(
        &mut self,
        _line: LineId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        Err(StepsError::NotInThisStage)
    }
    pub fn move_card(
        &mut self,
        _line: LineId,
        _direction: MoveDirection,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        Err(StepsError::NotInThisStage)
    }
    pub fn set_folded(
        &mut self,
        _line: LineId,
        _folded: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), StepsError> {
        Err(StepsError::NotInThisStage)
    }
}
impl EventEmitter<StepsEvent> for StepsView {}
impl Focusable for StepsView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for StepsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = StepsError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope("steps", &self.focus, self.appearance.read(cx).snapshot())
            .size_full()
            .child(div().child(message))
    }
}
