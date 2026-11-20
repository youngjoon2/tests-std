//! The assembly entity, its models, its records and its start (`hbstudio.md` 49.2 to 49.13;
//! S2-CG plan 7.4).
//!
//! Real in contract row c1: the types, the accessors and `open_folder` (it asks the project).
//! The stage stub until package S2-G7 (plan G-1): `Assembly::start` answers
//! `StartError::NotInThisStage`, so no `Assembly` exists yet and `open_document` does nothing
//! (49.17).

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use gpui::{AnyWindowHandle, App, Context, Entity, EventEmitter, SharedString};
use hbs_shell::{RegistrationError, Shell, TabId};
use hbs_view_explorer::ExplorerView;
use hbs_view_settings::SettingsView;
use hbs_view_source::SourceView;
use hbs_workspace::{
    DocumentId, Documents, NavTarget, Navigator, Project, ProjectError, Settings, UiStateStore,
    WorkspaceContext,
};

use crate::inputs::AppInputs;
use crate::notices::NoticeLog;
use crate::status::StatusFrame;

/// Why the assembly did not start (49.3). Only `Window` comes after `Assembly::start`
/// returned, as `AssemblyEvent::WindowFailed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    /// The kit refused the key protection (`hbs_ui::install_text_input_keymap`): its text.
    Keymap(SharedString),
    /// The shell refused a registration of the assembly's fixed tables.
    Registration(RegistrationError),
    /// The main window did not open: gpui's text. The one failure no window can show; the
    /// executable then exits with a code that is not zero (49.3).
    Window(SharedString),
    /// The stage stub of contract row c1 (plan G-1). Package S2-G7 removes it.
    NotInThisStage,
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::Keymap(text) => write!(f, "키를 등록하지 못함: {text}"),
            StartError::Registration(error) => write!(f, "등록하지 못함: {error}"),
            StartError::Window(text) => write!(f, "창을 열지 못함: {text}"),
            StartError::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for StartError {}

/// What the assembly tells its owner (49.3, 49.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssemblyEvent {
    /// The main window did not open (`StartError::Window`). The assembly quits the app right
    /// after.
    WindowFailed(StartError),
    /// The quit order ended (49.6): the assembly calls `App::quit` right after. A test sees
    /// the quit through this event (the test platform's quit does nothing).
    Quit,
}

/// The model entities of one run, made by `Assembly::start` before the window (49.3). The
/// fields are private (plan G-14): contract row c2 adds `registries()` and `analysis()`.
#[derive(Clone)]
pub struct Models {
    documents: Entity<Documents>,
    project: Entity<Project>,
    context: Entity<WorkspaceContext>,
    navigator: Entity<Navigator>,
    settings: Entity<Settings>,
    ui_state: Entity<UiStateStore>,
}

impl Models {
    /// The document service.
    pub fn documents(&self) -> &Entity<Documents> {
        &self.documents
    }

    /// The open folder and its scan.
    pub fn project(&self) -> &Entity<Project> {
        &self.project
    }

    /// The workspace state (DUT profile, bench, target).
    pub fn context(&self) -> &Entity<WorkspaceContext> {
        &self.context
    }

    /// The shared selection and "go to position".
    pub fn navigator(&self) -> &Entity<Navigator> {
        &self.navigator
    }

    /// The app settings.
    pub fn settings(&self) -> &Entity<Settings> {
        &self.settings
    }

    /// The UI state kept between starts.
    pub fn ui_state(&self) -> &Entity<UiStateStore> {
        &self.ui_state
    }
}

/// The assembly of one run (49.2): the models, the shell and its window once open, the tab
/// map, the settings window, the status items and the notice log. An entity: it emits
/// [`AssemblyEvent`] and its state changes on the foreground only.
pub struct Assembly {
    models: Models,
    shell: Option<Entity<Shell>>,
    main_window: Option<AnyWindowHandle>,
    explorer: Option<Entity<ExplorerView>>,
    settings_window: Option<AnyWindowHandle>,
    settings_view: Option<Entity<SettingsView>>,
    /// The tab map (49.4): per document, the shell's id of its one tab and the view it holds.
    tabs: HashMap<DocumentId, (TabId, Entity<SourceView>)>,
    status: StatusFrame,
    notices: NoticeLog,
}

impl EventEmitter<AssemblyEvent> for Assembly {}

impl Assembly {
    /// Starts one run over `inputs` (49.3): the keymaps, the registrations, the models and the
    /// UI-state read. The main window opens when that read answers, so it does not exist yet
    /// when this returns; `Err` is only what fails before: the key protection or a
    /// registration.
    ///
    /// Stage stub until package S2-G7: `Err(StartError::NotInThisStage)`, and nothing is
    /// installed, made or read.
    pub fn start(inputs: AppInputs, cx: &mut App) -> Result<Entity<Assembly>, StartError> {
        let _ = (inputs, cx);
        Err(StartError::NotInThisStage)
    }

    /// The model entities.
    pub fn models(&self) -> &Models {
        &self.models
    }

    /// The shell of the main window; `None` until the window opened.
    pub fn shell(&self) -> Option<Entity<Shell>> {
        self.shell.clone()
    }

    /// The main window; `None` until it opened and after it closed.
    pub fn main_window(&self) -> Option<AnyWindowHandle> {
        self.main_window
    }

    /// The explorer panel's view; `None` until the main window opened.
    pub fn explorer(&self) -> Option<Entity<ExplorerView>> {
        self.explorer.clone()
    }

    /// The settings window; `None` while it is not open.
    pub fn settings_window(&self) -> Option<AnyWindowHandle> {
        self.settings_window
    }

    /// The settings window's view; `None` while the window is not open.
    pub fn settings_view(&self) -> Option<Entity<SettingsView>> {
        self.settings_view.clone()
    }

    /// The tab of the document `id`, when it has one (49.4).
    pub fn tab_of(&self, id: DocumentId) -> Option<TabId> {
        self.tabs.get(&id).map(|(tab, _)| tab.clone())
    }

    /// The view the tab `tab` holds: the one way to reach a document's view (49.15).
    pub fn source_view(&self, tab: &TabId) -> Option<Entity<SourceView>> {
        self.tabs
            .values()
            .find(|(id, _)| id == tab)
            .map(|(_, view)| view.clone())
    }

    /// What the three status items hold now (49.7).
    pub fn status(&self) -> StatusFrame {
        self.status.clone()
    }

    /// The notice log (49.8).
    pub fn notices(&self) -> &NoticeLog {
        &self.notices
    }

    /// Opens the folder `root` (49.10, 49.11): `Project::open_folder`; from package S2-G7 on the
    /// folder also becomes the first recent folder and the session's folder. The project's
    /// refusal is returned and nothing else changes. In contract row c1 it asks the project
    /// only.
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError> {
        self.models
            .project
            .update(cx, |project, cx| project.open_folder(root, cx))
    }

    /// Opens the document at `path`, or activates its tab, and reveals `target` (49.4): what a
    /// `NavigatorEvent::Requested` does.
    ///
    /// Stage stub until package S2-G7: nothing happens.
    pub fn open_document(&mut self, path: &Path, target: NavTarget, cx: &mut Context<Self>) {
        let _ = (path, target, cx);
    }
}
