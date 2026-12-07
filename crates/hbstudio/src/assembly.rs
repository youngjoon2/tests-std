//! The assembly entity, its models, its records and its start (`hbstudio.md` 49.2 to 49.13;
//! S2-CG plan 7.4).
//!
//! The entity and what every part of it shares live here: the start (49.3), the accessors,
//! `open_folder` and `open_document`, the notice log and the three status items' lines, the
//! title. The parts live in child modules, one file each beside this one:
//!
//! - `register` (`assembly_register.rs`): the fixed registrations held until the window
//!   (panels, status items, commands, menu) and what their factories leave for the assembly.
//! - `window` (`assembly_window.rs`): the main window when the UI state answers, the
//!   session restore, the settings window and the appearance (49.3, 49.9, 49.10, 49.13).
//! - `tabs` (`assembly_tabs.rs`): documents and their tabs, saves, the changed-on-disk
//!   question, closing a tab (49.4, 49.5, 49.6 item 1).
//! - `quit` (`assembly_quit.rs`): the window close and the quit order (49.6 item 2).
//! - `finder` (`assembly_finder.rs`): the file finder's list and its flow (49.12).
//! - `commands` (`assembly_commands.rs`): what the commands and the menu entries do (49.11).

#[path = "assembly_assist.rs"]
mod assist;
#[path = "assembly_author.rs"]
mod author;
#[path = "assembly_bench.rs"]
mod bench;
#[path = "assembly_commands.rs"]
mod commands;
#[path = "assembly_direct.rs"]
mod direct;
#[path = "assembly_finder.rs"]
mod finder;
#[path = "assembly_flow.rs"]
pub(crate) mod flow;
#[path = "assembly_keys.rs"]
pub(crate) mod keys;
#[path = "assembly_live_line.rs"]
mod live_line;
#[path = "assembly_marks.rs"]
mod marks;
#[path = "assembly_menu.rs"]
pub(crate) mod menu;
#[path = "assembly_menu_help.rs"]
mod menu_help;
// The navigation of package UXR-NAV (`ux.md` 4.9).
#[path = "assembly_nav.rs"]
pub(crate) mod nav;
#[path = "assembly_nav_line.rs"]
mod nav_line;
#[path = "assembly_operate.rs"]
mod operate;
#[path = "assembly_quit.rs"]
mod quit;
#[path = "assembly_register.rs"]
mod register;
#[path = "assembly_rerun_failed.rs"]
mod rerun_failed;
// The breakpoints the project keeps (package UXR-W3M, `ux.md` 7.2).
#[path = "assembly_kept.rs"]
mod kept;
#[path = "assembly_run.rs"]
mod run;
#[path = "assembly_selection.rs"]
mod selection;
#[path = "assembly_stage5.rs"]
mod stage5;
#[path = "assembly_tabs.rs"]
mod tabs;
#[path = "assembly_test_file.rs"]
mod test_file;
// The open record walk's following in the source (package UXR-W3K, `ux.md` 7.2).
#[path = "assembly_walk.rs"]
mod walk;
// The review's and the conversation's flow of wave 3 (package UXR-W3N, `ux.md` 8.2, 11).
#[path = "assembly_w3n.rs"]
mod w3n;
// The bench setup wizard as one flow (package UXR-W3H, `ux.md` 2.3).
#[path = "assembly_w3h.rs"]
mod w3h;
#[path = "assembly_w3i.rs"]
mod w3i;
// The pack manager's conformance test and allow flow (package UXR-W3O, `ux.md` 2.4).
#[path = "assembly_w3o.rs"]
mod w3o;
#[path = "assembly_welcome.rs"]
mod welcome;
#[path = "assembly_window.rs"]
mod window;
#[path = "assembly_work.rs"]
mod work;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyWindowHandle, App, AppContext, Context, Entity, EventEmitter, SharedString, Subscription,
    Window,
};
use hbs_shell::{RegistrationError, Registry, Shell, TabId};
use hbs_ui::UiAppearance;
use hbs_view_explorer::ExplorerView;
use hbs_view_settings::SettingsView;
use hbs_view_source::{OutlineView, SourceServices, SourceView};
use hbs_workspace::{
    Analysis, AppFolders, DocumentId, Documents, FolderError, NavTarget, Navigator, NavigatorEvent,
    OpenRequest, Project, ProjectError, ProjectState, RECENT_FOLDERS_MAX, Registries, ScanLimits,
    Settings, UiStateStore, WorkspaceContext,
};

use crate::inputs::AppInputs;
use crate::items::{Item, StatusItemView};
use crate::notices::{Notice, NoticeLevel, NoticeLog};
use crate::status::{StatusFrame, StatusLine, document_status_in, settings_status_in};
use crate::text::{app_folders_notice_in, open_failed_text_in};

use self::finder::FinderState;
use self::quit::QuitStep;
use self::register::{Fixed, Look, WindowParts};
use self::tabs::{OpenTab, Opening, Purpose, Question};
use self::window::Restore;

/// Why the assembly did not start (49.3). Only `Window` comes after `Assembly::start`
/// returned, as `AssemblyEvent::WindowFailed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    Fonts(hbs_ui::FontInstallError),
    /// The keys could not be registered (contract change KEY-C, `hbstudio.md` KEY-C 1 and 2): the
    /// catalog's defect or the first application's cause.
    Keymap(SharedString),
    /// The shell refused a registration of the assembly's fixed tables.
    Registration(RegistrationError),
    /// The main window did not open: gpui's text. The one failure no window can show; the
    /// executable then exits with a code that is not zero (49.3).
    Window(SharedString),
}

impl StartError {
    /// The text in `lang`. The kit's, the shell's and gpui's own words are given once and stand
    /// in both languages.
    pub fn message_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            StartError::Fonts(fault) => fault.message_in(lang),
            StartError::Keymap(text) => {
                hbs_ui::ui_format!(
                    lang,
                    "Could not register keys: {text}",
                    "키를 등록하지 못함: {text}"
                )
            }
            StartError::Registration(error) => {
                hbs_ui::ui_format!(
                    lang,
                    "Could not register: {}",
                    "등록하지 못함: {}",
                    error.text_in(lang)
                )
            }
            StartError::Window(text) => {
                hbs_ui::ui_format!(
                    lang,
                    "Could not open the window: {text}",
                    "창을 열지 못함: {text}"
                )
            }
        }
    }
}

/// What the assembly tells its owner (49.3, 49.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssemblyEvent {
    /// The main window did not open (`StartError::Window`). The assembly quits the app right
    /// after.
    WindowFailed(StartError),
    /// A refused key table could not be undone: the table before could not be registered again
    /// (`hbstudio.md` KEY-C 2). The assembly quits the app right after: it never runs without
    /// keys or without the safety key.
    KeysLost(StartError),
    /// The quit order ended (49.6): the assembly calls `App::quit` right after. A test sees
    /// the quit through this event (the test platform's quit does nothing).
    Quit,
}

/// The model entities of one run, made by `Assembly::start` before the window (49.3). The
/// fields are private (plan G-14): part 2 added `registries()` and `analysis()` (49.20).
#[derive(Clone)]
pub struct Models {
    assist: Entity<hbs_assist::Assist>,
    conversation_places: Result<crate::ConversationPlaces, crate::ConversationPlaceError>,
    machine_root: Option<Result<hbs_workspace::StoreRoot, hbs_workspace::StoreError>>,
    station: Entity<hbs_station::Station>,
    runs: Entity<hbs_runs::Runs>,
    documents: Entity<Documents>,
    project: Entity<Project>,
    context: Entity<WorkspaceContext>,
    navigator: Entity<Navigator>,
    settings: Entity<Settings>,
    /// The user key file (contract change KEY-C).
    keymap: Entity<hbs_workspace::Keymap>,
    ui_state: Entity<UiStateStore>,
    /// The registry supply and the analysis, made when the inputs name pack places (49.20).
    language: Option<Language>,
    /// The manual in the app folder, or why there is none (package UXR-FLOW): looked for once
    /// at the start, beside the engine (`manual\README.md`). A manual elsewhere (the source
    /// tree's `docs\manual`) is not opened instead.
    manual: Result<Arc<Path>, flow::ManualAbsent>,
}

/// The two services of part 2 (49.20): made together, over the same documents and project.
#[derive(Clone)]
struct Language {
    registries: Entity<Registries>,
    analysis: Entity<Analysis>,
    /// The user pack place of the inputs' pack places, when they name one.
    user_packs: Option<std::sync::Arc<std::path::Path>>,
}

impl Models {
    pub fn assist(&self) -> &Entity<hbs_assist::Assist> {
        &self.assist
    }
    /// Session service of part 4, when it has been installed.
    pub fn station(&self) -> Option<&Entity<hbs_station::Station>> {
        Some(&self.station)
    }
    pub fn runs(&self) -> Option<&Entity<hbs_runs::Runs>> {
        Some(&self.runs)
    }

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

    /// The user key file's model (contract change KEY-C).
    pub fn keymap(&self) -> &Entity<hbs_workspace::Keymap> {
        &self.keymap
    }

    /// The UI state kept between starts.
    pub fn ui_state(&self) -> &Entity<UiStateStore> {
        &self.ui_state
    }

    /// The registry supply over the inputs' pack places (49.20); `None` when the inputs named
    /// none (`AppInputs::with_pack_places`).
    pub fn registries(&self) -> Option<&Entity<Registries>> {
        self.language.as_ref().map(|language| &language.registries)
    }

    /// The user pack place of the inputs' pack places (`PackPlaceInputs::user`): the pack
    /// manager names it in an off button's next step (package PKG-HINT-G). `None` when the
    /// inputs named no pack places or no user place.
    pub fn user_packs(&self) -> Option<&std::sync::Arc<std::path::Path>> {
        self.language.as_ref()?.user_packs.as_ref()
    }

    /// The analysis of the open documents (49.20); `None` exactly when
    /// [`Models::registries`] is `None`.
    pub fn analysis(&self) -> Option<&Entity<Analysis>> {
        self.language.as_ref().map(|language| &language.analysis)
    }
}

/// The assembly of one run (49.2): the models, the shell and its window once open, the tab
/// map, the settings window, the status items and the notice log. An entity: it emits
/// [`AssemblyEvent`] and its state changes on the foreground only.
pub struct Assembly {
    author: Option<(Entity<hbs_view_command::AuthorDialog>, gpui::Subscription)>,
    /// A structure editor asked for while its document's analysis was not done: it opens when
    /// that document's analysis is published (FR-ALL-25).
    author_waiting: Option<(DocumentId, Option<hbs_text::LineId>)>,
    assist: assist::Runtime,
    /// The AI operation the assembly holds (contract 59, `assembly_operate.rs`).
    operate: operate::Runtime,
    runtime: run::Runtime,
    bench: bench::BenchRuntime,
    models: Models,
    /// The source services of the run: the documents, the navigator and, when the models hold
    /// it, the analysis. Every source view and the outline panel get these (49.23 item 1).
    services: SourceServices,
    /// The app folders, or why they are not known, as the inputs gave them.
    folders: Result<AppFolders, FolderError>,
    /// The fixed registrations, held from the start until the main window takes them (49.3).
    registry: Option<Registry>,
    /// What the registrations' factories leave for the assembly when the shell builds them.
    parts: Rc<WindowParts>,
    /// The one-line texts the shell takes, checked once at the start.
    fixed: Rc<Fixed>,
    shell: Option<Entity<Shell>>,
    main_window: Option<AnyWindowHandle>,
    main_appearance: Option<Entity<UiAppearance>>,
    explorer: Option<Entity<ExplorerView>>,
    /// The outline panel's view, when the panel is registered (49.22).
    outline: Option<Entity<OutlineView>>,
    /// The three status item views, in the order of `STATUS_ITEMS`.
    items: Vec<(Item, Entity<StatusItemView>)>,
    settings_window: Option<AnyWindowHandle>,
    settings_view: Option<Entity<SettingsView>>,
    settings_appearance: Option<Entity<UiAppearance>>,
    /// The subscription to the settings view's events, while its window is open.
    settings_events: Option<Subscription>,
    /// The look applied to the windows last (49.9).
    applied: Option<Look>,
    /// The tab map (49.4): per document, the shell's id of its one tab and the view it holds.
    tabs: HashMap<DocumentId, OpenTab>,
    export_document: Option<DocumentId>,
    /// The CSV file an import asks how to convert, with the folder that was open when it was
    /// chosen (package CSVD-G): taken by the answer of that question.
    import_source: Option<(std::path::PathBuf, Option<std::path::PathBuf>)>,
    /// The open requests that wait for their answer, with what to do with it.
    opens: HashMap<OpenRequest, Opening>,
    live_line: live_line::LiveLine,
    line_navigation: nav_line::LineNavigation,
    /// The navigation of package UXR-NAV: requests waiting for answers and the location
    /// history.
    nav: nav::NavState,
    /// Documents that opened before the main window, shown when it opens.
    early: Vec<(DocumentId, NavTarget)>,
    /// The session being restored (49.10).
    restore: Option<Restore>,
    /// The settings file opened as a document by `설정: 설정 파일 열기` (49.5 item 6).
    settings_document: Option<DocumentId>,
    /// Documents whose running save was asked with `then_close` (49.5 item 2).
    then_close: HashSet<DocumentId>,
    /// Documents whose tab closed while a save ran: closed when that save ends (49.6 item 1).
    close_after_save: HashSet<DocumentId>,
    /// The changed-on-disk questions on screen, by their id.
    prompts: HashMap<SharedString, Question>,
    next_prompt: u64,
    quit: QuitStep,
    /// A UI-state write of a confirmed close failed: the next one quits without writing.
    ui_state_failed: bool,
    /// The layout text the shell refused, written back with every save (49.10).
    layout_rejected: Option<String>,
    /// The explorer's expanded rows of each folder the UI state kept, most recent first
    /// (package UXR-WORK); the open folder's are the explorer's own until the next save.
    expansions: Vec<hbs_workspace::TreeExpansion>,
    /// The kept breakpoints of each folder (package UXR-W3M): the UI state's, then each folder's
    /// as the documents held it when another folder opened, most recent first.
    kept_breakpoints: Vec<hbs_workspace::FolderBreakpoints>,
    /// The folder, as it was opened, whose breakpoints the documents keep now.
    kept_folder: Option<Arc<Path>>,
    /// What the last look at the disk found for each open document (package UXR-WORK).
    disk_marks: HashMap<DocumentId, work::DiskMark>,
    /// The tabs closed in this run, the last closed last (package UXR-WORK).
    closed_tabs: Vec<work::ClosedTab>,
    /// Most recent first, each once, at most `RECENT_FOLDERS_MAX` (49.10).
    recent_folders: Vec<Arc<Path>>,
    finder: FinderState,
    status: StatusFrame,
    notices: NoticeLog,
    /// The notice list, the waiting and time signals, the taskbar flash and the first steps
    /// (package UXR-FLOW).
    flow: flow::Flow,
    /// The app's key catalog (contract change KEY-C).
    keys: keys::KeyCatalog,
    /// The registration of keys in force: what every place shows keys from.
    registered: keys::KeyRegistration,
    /// Why the last table was refused, until one is registered.
    key_refusal: Option<keys::KeysRefused>,
    /// The key file opened as a document by `키: 키 파일 열기`.
    keymap_document: Option<DocumentId>,
    /// The answer of the bench rerun confirmation while it is shown (judgment J133).
    bench_rerun: Option<Subscription>,
    /// The bench setup wizard while it lives (package UXR-W3H).
    setup: Option<w3h::SetupDialog>,
    /// This PC's unattended permit list while it lives (package UXR-W3I).
    permits: Option<w3i::PermitsDialog>,
    /// The bench pages of the open tabs, told whether a device can be added to their file
    /// (package UXR-T2).
    bench_pages: Vec<gpui::WeakEntity<hbs_view_bench::BenchEditor>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<AssemblyEvent> for Assembly {}

impl Assembly {
    /// Starts one run over `inputs` (49.3): the keymaps, the models, the registrations and the
    /// UI-state read. The main window opens when that read answers, so it does not exist yet
    /// when this returns; `Err` is only what fails before: the key protection or a
    /// registration.
    pub fn start(inputs: AppInputs, cx: &mut App) -> Result<Entity<Assembly>, StartError> {
        hbs_ui::install_fonts(cx).map_err(StartError::Fonts)?;
        // Contract change KEY-C (`hbstudio.md` KEY-C 1): the catalog and the first application of
        // the default table with the locked binding; the key file is not waited for.
        let (keys, registered) = keys::start_keys(cx)?;
        let folders = inputs.folders().clone();
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let navigator = cx.new(Navigator::new);
        let settings = cx.new(|cx| Settings::new(folders.clone(), cx));
        let ui_state = cx.new(|cx| UiStateStore::new(folders.clone(), cx));
        let keymap = {
            let catalog = keys.catalog.clone();
            cx.new(|_| hbs_workspace::Keymap::new(folders.clone(), catalog))
        };
        // Part 2 (49.20): the registry supply over the pack places and the analysis, after the
        // services they follow.
        let language = inputs.pack_places().map(|places| {
            let user_packs = places.user().cloned();
            let places = places.clone();
            let registries =
                cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
            let analysis = cx.new(|cx| {
                Analysis::new(
                    documents.clone(),
                    project.clone(),
                    registries.clone(),
                    context.clone(),
                    cx,
                )
            });
            Language {
                registries,
                analysis,
                user_packs,
            }
        });
        let models = Models {
            assist: cx.new(hbs_assist::Assist::new),
            conversation_places: inputs.conversation_places(),
            machine_root: inputs
                .pack_places()
                .and_then(|places| places.trust_root())
                .cloned(),
            documents,
            project,
            context,
            navigator,
            settings,
            keymap,
            ui_state,
            language,
            station: cx.new(|cx| hbs_station::Station::new(inputs.engine().cloned(), cx)),
            runs: cx.new(hbs_runs::Runs::new),
            manual: flow::manual_in(inputs.engine().map(|engine| engine.path())),
        };
        // One set of source services for the run (49.23 item 1): with the analysis when there
        // is one, else the view of part 1 (49.20 item 3).
        let plain = SourceServices::new(models.documents.clone(), models.navigator.clone());
        let services = match models.analysis() {
            Some(analysis) => plain.with_analysis(analysis.clone()),
            None => plain,
        };
        let fixed = Rc::new(Fixed::new().map_err(StartError::Registration)?);
        let parts = Rc::new(WindowParts::new(Look::of(
            &models.settings.read(cx).snapshot(),
        )));
        let mut refused = None;
        let assembly = cx.new(|cx| {
            let registry =
                match register::registry(&models, &services, &parts, &fixed, cx.weak_entity()) {
                    Ok(registry) => Some(registry),
                    Err(error) => {
                        refused = Some(error);
                        None
                    }
                };
            Assembly::new(
                models.clone(),
                services,
                folders,
                registry,
                (parts, fixed),
                (keys, registered),
                cx,
            )
        });
        if let Some(error) = refused {
            return Err(StartError::Registration(error));
        }
        // The read answers through the subscription `new` made (activated before the answer).
        models.ui_state.update(cx, |store, cx| store.load(cx));
        // The key file's first read (`hbs_workspace.md` KEY-C 3): its table comes to the apply
        // function when the read ends; the start does not wait for it.
        models.keymap.update(cx, |keymap, cx| keymap.reload(cx));
        let weak = assembly.downgrade();
        cx.on_action(move |_: &hbs_shell::MakeSafe, cx| {
            let _ = weak.update(cx, |a, cx| a.make_safe(cx));
        });
        // In the settings window these actions have no shell ancestor. A main-window
        // action is handled by the shell using the registered command and its checks.
        let weak = assembly.downgrade();
        cx.on_action(move |_: &hbs_shell::ZoomIn, cx| {
            let _ = weak.update(cx, |a, cx| a.apply_zoom(hbs_workspace::FontZoom::In, cx));
        });
        let weak = assembly.downgrade();
        cx.on_action(move |_: &hbs_shell::ZoomOut, cx| {
            let _ = weak.update(cx, |a, cx| a.apply_zoom(hbs_workspace::FontZoom::Out, cx));
        });
        let weak = assembly.downgrade();
        cx.on_action(move |_: &hbs_shell::ResetZoom, cx| {
            let _ = weak.update(cx, |a, cx| a.apply_zoom(hbs_workspace::FontZoom::Reset, cx));
        });
        Ok(assembly)
    }

    /// The assembly over its models; subscribes to them. A start problem the window shows is
    /// a notice from here on (49.3 item 3).
    fn new(
        models: Models,
        services: SourceServices,
        folders: Result<AppFolders, FolderError>,
        registry: Option<Registry>,
        (parts, fixed): (Rc<WindowParts>, Rc<Fixed>),
        (keys, registered): (keys::KeyCatalog, keys::KeyRegistration),
        cx: &mut Context<Self>,
    ) -> Assembly {
        let weak = cx.weak_entity();
        let mut subscriptions = vec![
            cx.subscribe(&models.documents, |this, _, event, cx| {
                this.document_event(event, cx)
            }),
            cx.subscribe(&models.project, |this, _, event, cx| {
                this.project_event(event, cx)
            }),
            cx.subscribe(&models.settings, |this, _, event, cx| {
                this.settings_event(event, cx)
            }),
            cx.subscribe(&models.ui_state, |this, _, event, cx| {
                this.ui_state_event(event, cx)
            }),
            cx.subscribe(&models.keymap, |this, _, event, cx| {
                this.keymap_event(event, cx)
            }),
            // A run that starts or ends changes what the welcome page offers (FR-UXA-18).
            cx.subscribe(&models.runs, |this, _, _: &hbs_runs::RunsEvent, cx| {
                this.refresh_welcome(cx)
            }),
            cx.subscribe(&models.navigator, |this, _, event, cx| match event {
                // A jump: the place before it goes to the location history (package UXR-NAV).
                NavigatorEvent::Requested(request) => {
                    this.remember_place(cx);
                    this.open_document(&request.path, request.target.clone(), cx)
                }
                NavigatorEvent::SelectionChanged(_) => {}
            }),
            cx.subscribe(
                &models.navigator,
                |this, _, event: &hbs_workspace::NavLineEvent, cx| {
                    if let hbs_workspace::NavLineEvent::Requested {
                        number,
                        path,
                        recorded,
                        line,
                    } = event
                    {
                        this.remember_place(cx);
                        this.open_recorded_line(*number, path, recorded.clone(), *line, cx);
                    }
                },
            ),
            // The DUT profiles and bench files are read-only while the bench is not known to be
            // safe, whichever view edits or saves them (design 10, FR-UXA-2).
            cx.subscribe(
                &models.station,
                |this, _, event: &hbs_station::StationEvent, cx| {
                    if let hbs_station::StationEvent::Changed(_) = event {
                        this.sync_safety_lock(cx);
                        this.sync_bench_chrome(cx);
                        this.refresh_welcome(cx);
                    }
                },
            ),
            // A window that closes: the settings window by its own close button, or either
            // window when the assembly removes it. The callback runs inside the update that
            // removed the window, maybe one of this entity's, so it defers.
            cx.on_window_closed(move |cx, id| {
                let weak = weak.clone();
                cx.defer(move |cx| {
                    // `Err` only when the assembly is gone: nothing is left to tell.
                    let _ = weak.update(cx, |this, cx| this.window_closed(id, cx));
                });
            }),
        ];
        // The navigator reports line changes. The editor also reports moves within the
        // same line; use its selection event so every visible caret position is current.
        let host = cx.weak_entity();
        subscriptions.push(
            cx.observe_new(move |_: &mut hbs_ui::editor::DocumentEditor, _, cx| {
                let host = host.clone();
                cx.subscribe_self(move |_, event: &hbs_ui::editor::EditorEvent, cx| {
                    if matches!(event, hbs_ui::editor::EditorEvent::SelectionChanged(_)) {
                        let host = host.clone();
                        cx.defer(move |cx| {
                            let _ = host.update(cx, |app, cx| app.refresh_document_indicators(cx));
                        });
                    }
                })
                .detach();
            }),
        );
        // A structure editor waiting for its document's analysis opens with it (FR-ALL-25).
        if let Some(analysis) = models.analysis() {
            subscriptions.push(cx.subscribe(analysis, |this, _, event, cx| {
                if let hbs_workspace::AnalysisEvent::Updated { id, .. } = event {
                    this.author_analysed(*id, cx);
                    // A CSV draft's tab says how many lines did not convert (package CSVD-G).
                    this.mark_draft(*id, cx);
                }
                // 선언으로 가기 (package UXR-NAV).
                if let hbs_workspace::AnalysisEvent::Declaration(answer) = event {
                    this.declaration_answered(answer, cx);
                }
            }));
        }
        let mut assembly = Assembly {
            models,
            services,
            folders,
            registry,
            parts,
            fixed,
            shell: None,
            main_window: None,
            main_appearance: None,
            explorer: None,
            outline: None,
            items: Vec::new(),
            settings_window: None,
            settings_view: None,
            settings_appearance: None,
            settings_events: None,
            applied: None,
            tabs: HashMap::new(),
            export_document: None,
            import_source: None,
            opens: HashMap::new(),
            live_line: Default::default(),
            line_navigation: nav_line::LineNavigation::default(),
            nav: nav::NavState::default(),
            early: Vec::new(),
            restore: None,
            settings_document: None,
            then_close: HashSet::new(),
            close_after_save: HashSet::new(),
            prompts: HashMap::new(),
            next_prompt: 1,
            quit: QuitStep::Idle,
            ui_state_failed: false,
            layout_rejected: None,
            expansions: Vec::new(),
            kept_breakpoints: Vec::new(),
            kept_folder: None,
            disk_marks: HashMap::new(),
            closed_tabs: Vec::new(),
            recent_folders: Vec::new(),
            finder: FinderState::default(),
            author: None,
            author_waiting: None,
            assist: Default::default(),
            operate: Default::default(),
            runtime: run::Runtime::default(),
            bench: Default::default(),
            status: StatusFrame::default(),
            notices: NoticeLog::new(),
            flow: Default::default(),
            keys,
            registered,
            key_refusal: None,
            keymap_document: None,
            bench_rerun: None,
            setup: None,
            permits: None,
            bench_pages: Vec::new(),
            _subscriptions: subscriptions,
        };
        if let Err(error) = &assembly.folders {
            let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                .map(|lang| app_folders_notice_in(lang, error));
            assembly.translated_notice(
                NoticeLevel::Error,
                |lang| lang.select(&english, &korean).clone(),
                cx,
            );
        }
        let snapshot = assembly.models.settings.read(cx).snapshot();
        assembly.status.settings = settings_status_in(assembly.parts.look().language, &snapshot);
        assembly.sync_safety_lock(cx);
        assembly
    }

    /// Locks the DUT profiles and bench files in the documents service exactly while the
    /// bench's safety fields are not editable (`BenchState::safety_editable`, the rule the DUT
    /// and bench setting views follow): then no view edits or saves them (FR-UXA-2).
    fn sync_safety_lock(&mut self, cx: &mut Context<Self>) {
        let locked = !self
            .models
            .station
            .read(cx)
            .snapshot()
            .bench
            .safety_editable();
        if self.models.documents.read(cx).safety_locked() != locked {
            self.models
                .documents
                .update(cx, |documents, _| documents.set_safety_locked(locked));
        }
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

    /// The 「찾기」 panel's view (package UXR-NAV); `None` until the main window opened, and
    /// always `None` when the models hold no analysis: then the panel is not registered.
    pub fn search_panel(&self) -> Option<Entity<hbs_view_explorer::SearchView>> {
        self.search_view()
    }

    /// The outline panel's view; `None` until the main window opened, and always `None` when
    /// the models hold no analysis: then the panel is not registered (49.22).
    pub fn outline(&self) -> Option<Entity<OutlineView>> {
        self.outline.clone()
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
        self.tabs.get(&id).map(|open| open.tab.clone())
    }

    /// The view the tab `tab` holds: the one way to reach a document's view (49.15).
    pub fn source_view(&self, tab: &TabId) -> Option<Entity<SourceView>> {
        self.parts
            .documents
            .borrow()
            .get(tab)
            .map(|doc| doc.source.clone())
    }

    /// Steps subview of this tab, once installed by assembly part 3.
    pub fn steps_view(&self, tab: &TabId) -> Option<Entity<hbs_view_steps::StepsView>> {
        self.tabs.get(&self.document_of(tab)?)?.steps.clone()
    }

    /// Diagram subview of this tab, once installed by assembly part 3.
    pub fn diagram_view(&self, tab: &TabId) -> Option<Entity<hbs_view_diagram::DiagramView>> {
        self.tabs.get(&self.document_of(tab)?)?.diagram.clone()
    }

    /// Command panel of the main window.
    pub fn command_view(&self) -> Option<Entity<hbs_view_command::CommandView>> {
        self.parts.command.borrow().clone()
    }

    /// Problems panel of the main window.
    pub fn problems_view(&self) -> Option<Entity<hbs_view_problems::ProblemsView>> {
        self.parts.problems.borrow().clone()
    }

    /// The two run panels and the settings dialog, when installed or open.
    pub fn run_panel(&self) -> Option<Entity<hbs_view_run::RunPanel>> {
        self.parts.run.borrow().clone()
    }
    pub fn results_view(&self) -> Option<Entity<hbs_view_results::ResultsView>> {
        self.parts.results.borrow().clone()
    }
    pub fn run_settings(&self) -> Option<Entity<hbs_view_run::RunSettingsView>> {
        self.runtime.dialog.as_ref().map(|(v, _)| v.clone())
    }

    /// What the three status items hold now (49.7).
    pub fn status(&self) -> StatusFrame {
        self.status.clone()
    }

    /// The notice log (49.8).
    pub fn notices(&self) -> &NoticeLog {
        &self.notices
    }

    /// Opens the folder `root` (49.10, 49.11): `Project::open_folder`; the folder becomes the
    /// first recent folder and the session's folder. The project's refusal is returned and
    /// nothing else changes. A root that cannot be listed is a notice when the scan says so.
    pub fn open_folder(&mut self, root: &Path, cx: &mut Context<Self>) -> Result<(), ProjectError> {
        let before = folder_root(&self.models.project.read(cx).state()).cloned();
        self.models
            .project
            .update(cx, |project, cx| project.open_folder(root, cx))?;
        if before.as_deref() != Some(root) {
            self.leave_other_folder_choices(root, cx);
            // The explorer's rows are the folder's it opens (package UXR-WORK).
            self.switch_expansion(before.as_deref(), root, cx);
        }
        let root: Arc<Path> = Arc::from(root);
        self.recent_folders.retain(|folder| **folder != *root);
        self.recent_folders.insert(0, root);
        self.recent_folders.truncate(RECENT_FOLDERS_MAX);
        self.refresh_welcome(cx);
        self.refresh_title(cx);
        Ok(())
    }

    /// The welcome page's recent folders and why its example and bench setup cannot be used
    /// now (FR-UXA-18, FR-UXA-36); the palette's check of `프로젝트: 최근 폴더 열기` reads the
    /// count.
    pub(super) fn refresh_welcome(&mut self, cx: &mut App) {
        self.parts.recent.set(self.recent_folders.len());
        let paths: Vec<SharedString> = self
            .recent_folders
            .iter()
            .map(|p| SharedString::from(p.display().to_string()))
            .collect();
        if *self.parts.recent_paths.borrow() != paths {
            *self.parts.recent_paths.borrow_mut() = paths;
            if let Some(shell) = &self.shell {
                shell.update(cx, |s, cx| s.sync_menu_later(cx));
            }
        }
        let Some(welcome) = self.parts.welcome.borrow().clone() else {
            return;
        };
        let recent = self
            .recent_folders
            .iter()
            .map(|folder| {
                (
                    name_of(folder),
                    SharedString::from(folder.display().to_string()),
                )
            })
            .collect();
        let busy = self.welcome_busy(cx).then_some(hbs_ui::UiPhrase::new(
            "bench connected or run in progress",
            "벤치 연결 또는 실행 중",
        ));
        welcome.update(cx, |view, cx| {
            view.set_recent(recent, cx);
            view.set_unavailable(busy, cx);
        });
    }

    /// A bench is connected or a run has not ended: the welcome actions do not change the
    /// workspace under them.
    pub(super) fn welcome_busy(&self, cx: &App) -> bool {
        self.models
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some()
            || self
                .models
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
    }

    /// The bench's state label style and the safety button's reason, in the status bar and the
    /// settings window (FR-UXA-24, FX-UI2 request 4): what the bench's words say, with an icon,
    /// and why a press of `안전 상태로` would send nothing now. The status bar draws the button
    /// without a connection while the station's last ledger read holds channels (FX-SAFE2): a
    /// press makes them safe through the engine, and its reason is the same judgment's. A
    /// ledger that could not be read keeps it drawn, off with that reason (FX-SAFE3). The
    /// settings window draws it when the status bar does.
    pub(super) fn sync_bench_chrome(&mut self, cx: &mut App) {
        let bench = &self.models.station.read(cx).snapshot().bench;
        let language = self.parts.look().language;
        let (icon, tone) = bench_style(bench);
        let safety: Option<SharedString> = bench.make_safe_unavailable().map(|reason| {
            language
                .select(&reason.english, &reason.korean)
                .clone()
                .into()
        });
        let offered = bench.safety_offered();
        self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| {
                s.set_bench_status_style(hbs_shell::BenchStatusStyle { icon, tone }, cx);
                s.set_safety_unavailable(safety.clone(), cx);
                s.set_safety_offered(offered, w, cx);
            })
        });
        if let Some(view) = &self.settings_view {
            view.update(cx, |v, cx| {
                v.set_bench_status_style(icon, tone, cx);
                v.set_safety_unavailable(safety, cx);
            });
        }
        self.sync_settings_safety(cx);
    }

    /// A folder other than the open one was opened (FR-UXA-3): a DUT profile or bench file
    /// chosen outside `root` is no choice of this project, so it is cleared, and the target
    /// goes with them. The target stays only beside a chosen file that is inside `root`; a
    /// target chosen with no file is cleared too. Nothing chosen stays as it is (no new
    /// generation).
    fn leave_other_folder_choices(&mut self, root: &Path, cx: &mut Context<Self>) {
        let context = self.models.context.read(cx).snapshot();
        let inside =
            |path: &Option<Arc<Path>>| path.as_ref().filter(|path| path.starts_with(root)).cloned();
        let dut = inside(&context.dut);
        let bench = inside(&context.bench);
        let kept_all = dut == context.dut && bench == context.bench;
        let target = context
            .target
            .filter(|_| kept_all && (dut.is_some() || bench.is_some()));
        if dut != context.dut || bench != context.bench || target != context.target {
            self.models
                .context
                .update(cx, |context, cx| context.set(dut, bench, target, cx));
        }
    }

    /// Opens the document at `path`, or activates its tab, and reveals `target` (49.4): what a
    /// `NavigatorEvent::Requested` does. A refused or failed open is a notice and opens no
    /// tab.
    pub fn open_document(&mut self, path: &Path, target: NavTarget, cx: &mut Context<Self>) {
        // A refusal was said in a notice.
        let _ = self.open_document_request(path, target, cx);
    }

    /// [`Self::open_document`], with the open request whose answer opens the tab, or the
    /// refusal that was said in a notice: the AI operation `open_document` waits for that answer
    /// (contract 59, 3.2).
    pub(super) fn open_document_request(
        &mut self,
        path: &Path,
        target: NavTarget,
        cx: &mut Context<Self>,
    ) -> Result<OpenRequest, hbs_workspace::OpenError> {
        self.live_line.supersede();
        self.line_navigation.latest = None;
        self.open(path, target, Purpose::Navigate, None, cx)
    }

    /// Asks the documents service to open `path`; its answer does what `purpose` says. The
    /// refusal of the call when it refused at once (a notice).
    fn open(
        &mut self,
        path: &Path,
        target: NavTarget,
        purpose: Purpose,
        selected: Option<Arc<hbs_workspace::HeldPath>>,
        cx: &mut Context<Self>,
    ) -> Result<OpenRequest, hbs_workspace::OpenError> {
        match self.models.documents.update(cx, |documents, cx| {
            documents.open_selected(path, selected, cx)
        }) {
            Ok(request) => {
                self.opens.insert(request, Opening { target, purpose });
                Ok(request)
            }
            Err(error) => {
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| open_failed_text_in(lang, path, &error),
                    cx,
                );
                Err(error)
            }
        }
    }

    /// Adds a notice to the log; the message item shows it (49.8).
    fn notice(&mut self, level: NoticeLevel, text: impl Into<SharedString>, cx: &mut App) {
        self.notices.push(Notice::new(level, text));
        self.refresh_message(cx);
    }

    fn error_notice(
        &mut self,
        level: NoticeLevel,
        error: &impl crate::notices::NoticeError,
        cx: &mut App,
    ) {
        self.translated_notice(level, |lang| error.notice_text(lang), cx)
    }
    fn translated_notice<T: Into<SharedString>>(
        &mut self,
        level: NoticeLevel,
        render: impl Fn(hbs_ui::UiLanguage) -> T,
        cx: &mut App,
    ) {
        self.acting_notice(level, render, None, cx)
    }

    /// [`Self::translated_notice`] whose reason has a next action (package UXR-FLOW): the
    /// notice list offers it beside the notice.
    fn acting_notice<T: Into<SharedString>>(
        &mut self,
        level: NoticeLevel,
        render: impl Fn(hbs_ui::UiLanguage) -> T,
        action: Option<crate::NextAction>,
        cx: &mut App,
    ) {
        let strings = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| render(lang).into());
        let notice = Notice::localized(level, self.parts.look().language, strings);
        self.notices.push(match action {
            Some(action) => notice.with_action(action),
            None => notice,
        });
        self.refresh_message(cx);
    }

    /// A key's refusal (contract change UXR-C2, `ux.md` 2.1.2): as [`Self::acting_notice`], but
    /// not kept again while the newest unseen notice is the same.
    fn key_notice<T: Into<SharedString>>(
        &mut self,
        render: impl Fn(hbs_ui::UiLanguage) -> T,
        action: Option<crate::NextAction>,
        cx: &mut App,
    ) {
        let strings = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| render(lang).into());
        let notice = Notice::localized(NoticeLevel::Warning, self.parts.look().language, strings);
        let notice = match action {
            Some(action) => notice.with_action(action),
            None => notice,
        };
        if self.notices.push_unless_newest(notice) {
            self.refresh_message(cx);
        }
    }

    /// The message item's line from the log.
    fn refresh_message(&mut self, cx: &mut App) {
        self.status.message = self.notices.line_in(self.parts.look().language);
        self.show_item(Item::Message, cx);
    }

    /// The document item's lines from the active document tab's snapshot (49.7 item 1).
    fn refresh_document_status(&mut self, cx: &mut App) {
        self.refresh_document_indicators(cx);
        let snapshot = self
            .active_document(cx)
            .and_then(|id| self.models.documents.read(cx).snapshot(id));
        let lang = self.parts.look().language;
        let mut lines = document_status_in(lang, snapshot.as_deref());
        // The disk's change found when the window became active (package UXR-WORK).
        if let Some(mark) = self.active_disk_mark(cx) {
            let words = mark.words(lang);
            lines.push(crate::status::StatusLine::new(
                crate::StatusKind::ChangedOnDisk,
                words,
                words,
            ));
        }
        if lines != self.status.document {
            self.status.document = lines;
            self.show_item(Item::Document, cx);
        }
    }

    /// Use the source view’s current, prepared diagnostics strip. Its count rules distinguish
    /// unchecked layers from a checked layer with zero problems. Position is the source
    /// selection head, in the text snapshot it belongs to, measured in Unicode scalars.
    fn refresh_document_indicators(&self, cx: &mut App) {
        use hbs_schema::Severity;
        use hbs_view_source::StripKind;
        let Some(shell) = &self.shell else { return };
        let mut diagnostics: [Option<hbs_shell::DiagnosticCount>; 4] = Default::default();
        let mut caret = None;
        let mut facts = None;
        if let Some(tab) = shell.read(cx).active_tab()
            && let Some(source) = self.source_view(&tab)
        {
            // The rest of the document group: the check state, the packs, the breakpoints'
            // note, moved from the tool bar (contract change UXR-C2, `ux.md` 1 「문서 묶음」;
            // package UXR-RUN2).
            facts = Some(source.update(cx, |source, cx| source.status_facts(cx)));
            let frame = source.read(cx).frame(cx);
            let stale = frame
                .strip()
                .iter()
                .find(|item| matches!(item.kind, StripKind::Stale(_)));
            for item in frame.strip() {
                if let StripKind::Count(severity) = item.kind {
                    let kind = match severity {
                        Severity::Error => hbs_ui::icons::DiagnosticKind::Error,
                        Severity::Warning => hbs_ui::icons::DiagnosticKind::Warning,
                        Severity::Unresolved => hbs_ui::icons::DiagnosticKind::Unresolved,
                        Severity::Hint => hbs_ui::icons::DiagnosticKind::Hint,
                    };
                    // The source's count item consists of its localized severity and a decimal count.
                    if let Some((_, number)) = item.text.rsplit_once(' ') {
                        diagnostics[kind as usize] = Some(hbs_shell::DiagnosticCount {
                            number: number.to_owned().into(),
                            tooltip: match stale {
                                Some(reason) => format!("{} · {}", item.text, reason.text).into(),
                                None => item.text.clone(),
                            },
                        });
                    }
                }
            }
            if shell
                .read(cx)
                .subview(&tab)
                .as_ref()
                .is_none_or(|id| *id == self.fixed.view_ids[0])
            {
                caret = frame
                    .text()
                    .and_then(|text| text.position(frame.selection().head))
                    .map(|position| (position.line, position.column));
            }
        }
        shell.update(cx, |shell, cx| {
            shell.set_document_indicators(diagnostics, caret, cx);
            shell.set_document_facts(facts, cx);
        });
    }

    /// Gives an item view the lines the frame holds for it.
    fn show_item(&self, item: Item, cx: &mut App) {
        let lines: Vec<StatusLine> = match item {
            Item::Document => self.status.document.clone(),
            Item::Settings => self.status.settings.iter().cloned().collect(),
            Item::Message => self.status.message.iter().cloned().collect(),
            Item::Signals => self.status.signals.clone(),
        };
        if let Some((_, view)) = self.items.iter().find(|(shown, _)| *shown == item) {
            view.update(cx, |view, cx| view.set_lines(lines, cx));
        }
    }

    /// The document of the active document tab, if a document tab is active.
    fn active_document(&self, cx: &App) -> Option<DocumentId> {
        let tab = self.shell.as_ref()?.read(cx).active_tab()?;
        self.document_of(&tab)
    }

    /// The document whose tab is `tab`.
    fn document_of(&self, tab: &TabId) -> Option<DocumentId> {
        self.tabs
            .iter()
            .find(|(_, open)| open.tab == *tab)
            .map(|(id, _)| *id)
    }

    /// The title: the open folder's name and the active document's file name (49.4 item 6).
    fn refresh_title(&mut self, cx: &mut App) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let state = self.models.project.read(cx).state();
        let folder = folder_root(&state).map(|root| name_of(root));
        let file = self
            .active_document(cx)
            .and_then(|id| self.models.documents.read(cx).snapshot(id))
            .map(|snapshot| name_of(&snapshot.path));
        shell.update(cx, |shell, cx| shell.set_title(folder, file, cx));
    }

    /// Runs `update` in the main window with its shell. `None` when there is no main window or
    /// it is gone (the quit removed it). The assembly's event handlers use it; a command or a
    /// menu entry already runs in the window and passes that window on instead.
    fn in_main_window<R>(
        &self,
        cx: &mut App,
        update: impl FnOnce(&Entity<Shell>, &mut Window, &mut App) -> R,
    ) -> Option<R> {
        let (Some(handle), Some(shell)) = (self.main_window, self.shell.clone()) else {
            return None;
        };
        handle
            .update(cx, |_, window, cx| update(&shell, window, cx))
            .ok()
    }
}

/// The root of the open folder, whatever its scan says; `None` when no folder is open.
fn folder_root(state: &ProjectState) -> Option<&Arc<Path>> {
    match state {
        ProjectState::NoFolder => None,
        ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => Some(root),
        ProjectState::Ready(snapshot) => Some(snapshot.root()),
    }
}

/// The last segment of `path` as text, or the whole path when it has none (a drive's root).
fn name_of(path: &Path) -> SharedString {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned().into(),
        None => path.display().to_string().into(),
    }
}

/// The icon and tone of the bench's state label (`ux.md` 3: every state label is an icon and
/// words; FR-UXA-24, FR-UXB-10). A stale state, one not observed, and a known state in which
/// the bench may be powered are warnings; disarmed, confirmed safe and no connection are
/// information. The words say which state it is; the icon is not the only sign.
fn bench_style(bench: &hbs_station::BenchSnapshot) -> (hbs_ui::icons::Icon, hbs_ui::StatusTone) {
    use hbs_station::{BenchPhase, Known};
    use hbs_ui::{StatusTone, icons::Icon};
    if bench.stale || bench.selection_changed {
        return (Icon::Refresh, StatusTone::Warning);
    }
    // The state the words name: the last observation of the open connection, also while a
    // request waits for its answer.
    let state = bench
        .observation
        .as_ref()
        .filter(|r| !r.closed && bench.connection == Some(r.session))
        .map(|r| &r.state);
    match state {
        None | Some(Known::Known(BenchPhase::Disarmed)) => (Icon::Info, StatusTone::Info),
        Some(Known::Known(BenchPhase::SafeConfirmed)) => (Icon::Success, StatusTone::Info),
        Some(_) => (Icon::Warning, StatusTone::Warning),
    }
}
