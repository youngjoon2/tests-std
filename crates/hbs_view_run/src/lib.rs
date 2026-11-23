//! Contract 58. The simulation run panel and its settings dialog.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, prelude::*,
};
use hbs_runs::{Frame, Phase, RunScope, Runs, RunsSnapshot};
use hbs_station::Station;
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use hbs_workspace::{Analysis, DocumentId, Documents, Navigator, Project, WorkspaceContext};
use std::{fmt, path::Path, sync::Arc};

pub const STAGE: &str = "시뮬레이션 실행";
pub const BENCH_UNAVAILABLE: &str = "쓸 수 없음(이 실행 화면은 시뮬레이션만 지원함)";
pub const OUTCOME_UNKNOWN: &str = "결과 불명";
pub const OUTCOME_UNKNOWN_ICON: hbs_ui::icons::Icon = hbs_ui::icons::Icon::Warning;
#[derive(Clone)]
pub struct RunServices {
    station: Entity<Station>,
    runs: Entity<Runs>,
    documents: Entity<Documents>,
    analysis: Entity<Analysis>,
    navigator: Entity<Navigator>,
    context: Entity<WorkspaceContext>,
    project: Entity<Project>,
}
impl RunServices {
    pub fn new(
        station: Entity<Station>,
        runs: Entity<Runs>,
        documents: Entity<Documents>,
        analysis: Entity<Analysis>,
        navigator: Entity<Navigator>,
        context: Entity<WorkspaceContext>,
        project: Entity<Project>,
    ) -> Self {
        Self {
            station,
            runs,
            documents,
            analysis,
            navigator,
            context,
            project,
        }
    }
    pub fn station(&self) -> Entity<Station> {
        self.station.clone()
    }
    pub fn runs(&self) -> Entity<Runs> {
        self.runs.clone()
    }
    pub fn documents(&self) -> Entity<Documents> {
        self.documents.clone()
    }
    pub fn analysis(&self) -> Entity<Analysis> {
        self.analysis.clone()
    }
    pub fn navigator(&self) -> Entity<Navigator> {
        self.navigator.clone()
    }
    pub fn context(&self) -> Entity<WorkspaceContext> {
        self.context.clone()
    }
    pub fn project(&self) -> Entity<Project> {
        self.project.clone()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunPanelError {
    NotInThisStage,
    Unavailable(Arc<str>),
}
impl fmt::Display for RunPanelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => f.write_str("쓸 수 없음(이 단계에 없음)"),
            Self::Unavailable(reason) => write!(f, "쓸 수 없음({reason})"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionState {
    Enabled,
    Unavailable(Arc<str>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFrame {
    pub stage: &'static str,
    pub phase: Option<Phase>,
    pub status: Option<Arc<str>>,
    pub dut: Option<Arc<Path>>,
    pub frames: Option<Arc<[Frame]>>,
    pub start: Option<ActionState>,
    pub stop: Option<ActionState>,
    pub rerun: Option<ActionState>,
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkStep {
    Saving,
    Analysis,
    Inputs,
    Session,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmState {
    Run,
    SaveAndRun,
    Unavailable(Arc<str>),
    Working(WorkStep),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeChoice {
    pub title: Arc<str>,
    pub scope: Option<RunScope>,
    pub availability: ActionState,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSettingsFrame {
    pub choices: Option<Arc<[ScopeChoice]>>,
    pub scope: Option<RunScope>,
    pub profiles: Option<Arc<[Arc<Path>]>>,
    pub dut: Option<Arc<Path>>,
    pub target: &'static str,
    pub bench: &'static str,
    pub confirm: Option<ConfirmState>,
    pub message: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunSettingsEvent {
    Close,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunPanelEvent {
    Settings,
    Notice(SharedString),
}
pub struct RunPanel {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: RunFrame,
}
pub struct RunSettingsView {
    services: RunServices,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    frame: RunSettingsFrame,
    document: Option<DocumentId>,
}
pub fn create_run_panel(
    services: RunServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<RunPanel> {
    cx.new(|cx| RunPanel {
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        frame: RunFrame {
            stage: STAGE,
            phase: None,
            status: None,
            dut: None,
            frames: None,
            start: None,
            stop: None,
            rerun: None,
            message: None,
        },
    })
}
pub fn create_run_settings(
    document: Option<DocumentId>,
    services: RunServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    _window: &mut Window,
    cx: &mut App,
) -> Entity<RunSettingsView> {
    cx.new(|cx| RunSettingsView {
        services,
        appearance,
        focus: focus_handle(tab_index, cx),
        document,
        frame: RunSettingsFrame {
            choices: None,
            scope: None,
            profiles: None,
            dut: None,
            target: STAGE,
            bench: BENCH_UNAVAILABLE,
            confirm: None,
            message: None,
        },
    })
}
impl RunPanel {
    pub fn frame(&self) -> RunFrame {
        self.frame.clone()
    }
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    pub fn show(
        &mut self,
        _snapshot: Arc<RunsSnapshot>,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
    pub fn stop(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
    pub fn rerun(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
}
impl RunSettingsView {
    pub fn frame(&self) -> RunSettingsFrame {
        self.frame.clone()
    }
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    pub fn document(&self) -> Option<DocumentId> {
        self.document
    }
    pub fn select_scope(
        &mut self,
        _scope: RunScope,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
    pub fn select_dut(
        &mut self,
        _profile: Arc<Path>,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
    pub fn confirm(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        Err(RunPanelError::NotInThisStage)
    }
}
impl EventEmitter<RunSettingsEvent> for RunSettingsView {}
impl EventEmitter<RunPanelEvent> for RunPanel {}
impl Focusable for RunPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Focusable for RunSettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Render for RunPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = RunPanelError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope(
            "run-panel",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .size_full()
        .child(STAGE)
        .child(message)
    }
}
impl Render for RunSettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message: SharedString = RunPanelError::NotInThisStage.to_string().into();
        self.frame.message = Some(message.clone());
        focus_scope(
            "run-settings",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .size_full()
        .child(STAGE)
        .child(BENCH_UNAVAILABLE)
        .child(message)
    }
}
