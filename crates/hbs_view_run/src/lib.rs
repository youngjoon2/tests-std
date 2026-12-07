//! Contract 58. The simulation run panel and its settings dialog.
use gpui::{App, AppContext, Entity, SharedString};
use hbs_runs::{Frame, Phase, RunScope, Runs};
use hbs_station::Station;
use hbs_workspace::{Analysis, Documents, Navigator, Project, WorkspaceContext};
use std::{cell::RefCell, rc::Rc};
use std::{path::Path, sync::Arc};

pub const STAGE: &str = "시뮬레이션 실행";
pub const BENCH_UNAVAILABLE: &str = "쓸 수 없음(연결된 벤치 없음)";
#[derive(Clone)]
pub struct RunServices {
    station: Entity<Station>,
    runs: Entity<Runs>,
    documents: Entity<Documents>,
    analysis: Entity<Analysis>,
    navigator: Entity<Navigator>,
    context: Entity<WorkspaceContext>,
    project: Entity<Project>,
    coordinator: Rc<RefCell<Option<Entity<launch::Launch>>>>,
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
            coordinator: Rc::default(),
        }
    }
    fn launch(&self, cx: &mut App) -> Entity<launch::Launch> {
        if let Some(value) = self.coordinator.borrow().as_ref() {
            return value.clone();
        }
        let value = cx.new(|cx| launch::Launch::new(self, cx));
        self.coordinator.replace(Some(value.clone()));
        value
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
    Unavailable(hbs_schema::language::LocalizedText),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionState {
    Enabled,
    Unavailable(Arc<str>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFrame {
    pub debug: Option<DebugFrame>,
    pub stage: gpui::SharedString,
    pub phase: Option<Phase>,
    pub status: Option<Arc<str>>,
    pub dut: Option<Arc<Path>>,
    pub frames: Option<Arc<[Frame]>>,
    pub start: Option<ActionState>,
    pub stop: Option<ActionState>,
    pub rerun: Option<ActionState>,
    pub message: Option<SharedString>,
    /// The run suite of the current run (ADR 0058, `hbs_view_run.md` "P2-C"): `실행 묶음 ·
    /// <이름>` / `Run suite · <name>`; `None` for a run that is no suite's, and with no run.
    pub suite: Option<SharedString>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkStep {
    Review,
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
/// A run suite file of the project the run settings offer (ADR 0058): its path and what the
/// project's scan read of it (`hbs_workspace::ProjectSuite`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteChoice {
    pub path: Arc<Path>,
    pub suite: hbs_workspace::ProjectSuite,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSettingsFrame {
    language: hbs_ui::UiLanguage,
    pub debug: bool,
    pub pause_on_failure: bool,
    pub choices: Option<Arc<[ScopeChoice]>>,
    pub scope: Option<RunScope>,
    pub profiles: Option<Arc<[Arc<Path>]>>,
    pub dut: Option<Arc<Path>>,
    pub target: &'static str,
    pub bench: &'static str,
    pub confirm: Option<ConfirmState>,
    pub message: Option<SharedString>,
    /// The unsaved documents [Save and run] saves first (FR-UXB-27); see
    /// [`RunSettingsFrame::save_list`].
    pub saves: Arc<[Arc<Path>]>,
    /// The project's test files (FX-START, FR-UXB-25); `None` before they are known.
    pub files: Option<Arc<[Arc<Path>]>>,
    /// The test files of the run, in the order chosen: the active test file at first.
    pub chosen_files: Arc<[Arc<Path>]>,
    /// The DUT profiles of the run, in the order of the list: one run each (judgment D-28).
    pub chosen_profiles: Arc<[Arc<Path>]>,
    /// The images the first chosen DUT profile declares, or why they are not known; `None`
    /// before the answer.
    pub images: Option<Result<Arc<[hbs_schema::Name]>, Arc<str>>>,
    /// The image files chosen in place of the profile's (`--image <name>=<path>`).
    pub image_overrides: Arc<[hbs_runs::RunImage]>,
    /// Real speed of a simulation run (FR-GAP-14).
    pub real_time: bool,
    /// The project's run suite files (ADR 0058), in the project's order; `None` before they are
    /// known.
    pub suites: Option<Arc<[SuiteChoice]>>,
    /// The run suite the run is (`hbs_view_run.md` "P2-C"): its entries are then the test files
    /// ([`RunSettingsFrame::chosen_files`]) and their selections, read only, and the scope is the
    /// whole of each entry ([`RunScope::File`]). `None`: the person chooses the files.
    pub chosen_suite: Option<Arc<Path>>,
    /// The chosen suite declares the run's DUT profiles (`duts`): they are
    /// [`RunSettingsFrame::chosen_profiles`] and no other can be chosen (`묶음이 정함` / `Set by
    /// the suite`).
    pub profiles_set_by_suite: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunSettingsEvent {
    Close,
}
/// The run settings ask their host for the file to run with in place of the DUT profile's image
/// `name` (FX-START, FR-FNB-27): the system path window is the host's. The host gives the answer
/// back with [`RunSettingsView::set_image`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageFileWanted {
    pub name: hbs_schema::Name,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunPanelEvent {
    Settings,
    Notice(hbs_schema::language::LocalizedText),
    /// A person's rerun on the bench is prepared up to its start request and waits for the
    /// bench rerun confirmation (judgment J133, `hbs_view_run.md` KEY-C 2): the host shows the
    /// window and gives the answer back with [`RunPanel::answer_bench_rerun`]. Nothing went to
    /// the engine.
    BenchRerun(BenchRerun),
}
/// The rerun on the bench that waits for the person (judgment J133, `hbs_view_run.md` KEY-C 2):
/// what the confirmation shows of it besides the bench, which the host names from the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchRerun {
    /// The DUT profile of the last run.
    pub profile: Arc<Path>,
    /// The test file of the last run.
    pub file: Arc<Path>,
    /// What of the file runs.
    pub scope: hbs_runs::RunScope,
    pub debug: bool,
    /// The line `실행: 실패한 것만 다시 실행` said before this rerun (`다시 돌릴 테스트 {n}개 ·
    /// …`, package UXR-RUN2), as its host gave it to [`RunPanel::rerun_failed`]; `None` for
    /// any other rerun.
    pub tests_line: Option<hbs_schema::language::LocalizedText>,
}
impl BenchRerun {
    pub(crate) fn of(
        request: &hbs_runs::RunRequest,
        debug: bool,
        tests_line: Option<hbs_schema::language::LocalizedText>,
    ) -> Self {
        BenchRerun {
            profile: request
                .profile_chain
                .first()
                .map_or_else(|| Arc::from(Path::new("")), |p| p.path.clone()),
            file: request.file.path.clone(),
            scope: request.scope.clone(),
            debug,
            tests_line,
        }
    }
}
/// What became of a start an AI operation asked for with [`RunPanel::start_for_operation`]
/// (contract 59, 4.3): the host moves the operation's card along. The person's own starts tell
/// none of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationStep {
    /// The confirmation of accepted review lines (AST-9) is on the panel, as a rerun's is
    /// ([`RevealReview`]): the person answers it.
    Review,
    /// The person confirmed the review lines: the start goes on.
    Reviewed,
    /// The person cancelled the review lines' confirmation: no run starts.
    ReviewCancelled,
    /// The start did not go on, and why.
    Failed(hbs_schema::language::LocalizedText),
    /// The start met a state its operation cannot run in, right before the start (contract 59,
    /// 4.1): the run target is no longer the operation's own. No run starts.
    Unavailable(hbs_schema::language::LocalizedText),
    /// The run started on the model with this id; the engine's answer to the start comes on
    /// the runs' snapshot.
    Started(hbs_runs::RunId),
}
/// What an AI operation starts (contract 59, 3.3, 3.4): one saved test file of the project, the
/// test or tag it is chosen by, debug or not, and who starts it. The workspace's DUT profile and
/// target are the run's, as for a person's start from the run settings.
#[derive(Clone, Debug)]
pub struct OperationStart {
    pub file: Arc<Path>,
    /// The project file opened and checked for this operation.
    pub selected: Arc<hbs_workspace::HeldPath>,
    pub scope: RunScope,
    pub debug: bool,
    /// The start's choices that are the operation's own: its `started_by` (the rest of the
    /// run's choices are the launch's, as for the run settings).
    pub who: hbs_runs::RunChoices,
    /// The operation's own target (contract 59, 4.3): a bench run (`start_bench_run`, after the
    /// person's arming or bench run confirmation) or a simulation (`start_simulation`). The run
    /// starts only on that target: a target the person changed meanwhile ends it unavailable.
    pub bench: bool,
    /// The open project's root (the folder the app opened, judgment J84): the words of a failed
    /// start the operation is told ([`OperationStep::Failed`]) name a host location below it by
    /// its path from it and any other by its role ([`operation_place`]), while the panel shows
    /// the location's path (contract 59, 7).
    pub project: Option<Arc<Path>>,
}

/// How a failure's words name a host location in the words' language: the screen's by its path,
/// an AI operation's by [`operation_place`].
pub(crate) type Placed<'a> = dyn Fn(&Path, hbs_schema::language::Language) -> String + 'a;

/// How the words an AI operation's start is told name a host location (contract 59, 7; judgment
/// J84): its path from the open project's root when it is below it (`hbs_workspace::
/// relative_in`), else its role, `Run input` / `실행 입력`.
pub(crate) fn operation_place(
    root: Option<&Path>,
    path: &Path,
    lang: hbs_schema::language::Language,
) -> String {
    let [english, korean] = RUN_INPUT;
    root.and_then(|root| hbs_workspace::relative_in(root, path))
        .map_or_else(
            || lang.label(english, korean).to_owned(),
            |relative| relative.display().to_string(),
        )
}

/// The role `Run input` / `실행 입력` (contract 59, 7): a run's input outside the open project, and
/// the location a start's words name that is no other role's.
pub const RUN_INPUT: [&str; 2] = ["Run input", "실행 입력"];

/// The words `words` of a failure that hold the engine's own words (an end of the control, an
/// error of the client), as an AI operation's start is told them: each host location by
/// [`operation_place`] from the open project `root` (contract 59, 7; judgment J91: `hbs.exe` is
/// the product, so its words are the host's).
pub(crate) fn engine_words_placed(
    root: Option<&Path>,
    words: &dyn Fn(hbs_ui::UiLanguage, hbs_station::Places<'_>) -> String,
) -> hbs_schema::language::LocalizedText {
    crate::words(|lang| {
        let model = model_language(lang);
        let show = |path: &Path| operation_place(root, path, model);
        words(lang, hbs_station::Places::Shown(&show))
    })
}

/// How an AI operation's words name a location an engine that cannot be used names (contract
/// 59, 7; judgment J84; the station's `*_with_paths` words): a place below the open project
/// `root` by its path from the root; the engine's file `engine` by `Engine program` / `엔진
/// 프로그램`; the folder the engine is started in (`hbs_engine_client::launch`: the program's
/// folder, which a failed launch's error names as its working folder) by `Engine folder` /
/// `엔진 폴더`; any other location by the caller's role `other` (judgment J96 7).
///
/// The words those callers name are an engine that cannot be used (`EngineUnavailable`: the
/// engine's file that is missing, or the launch's error with the program it started and the
/// folder it started it in, and the system's text of it) and the station's refusals that hold
/// one; none of them holds another host location (no PC store, no run record: a start's own
/// refusal is the engine's words of a run, named by [`operation_place`] and the host's places).
/// A location found in those words that is neither is not called the engine's folder.
pub fn engine_place(
    lang: hbs_schema::language::Language,
    root: Option<&Path>,
    engine: Option<&Path>,
    path: &Path,
    [english, korean]: [&'static str; 2],
) -> String {
    if let Some(relative) = root.and_then(|root| hbs_workspace::relative_in(root, path)) {
        return relative.display().to_string();
    }
    // The same place in another spelling (letter case, a final name's `\\?\`) is that place:
    // a name below `path` is the same name below `place`.
    let same = |place: &Path| {
        hbs_workspace::relative_in(place, &path.join("_"))
            .is_some_and(|rest| rest == Path::new("_"))
    };
    if engine.is_some_and(same) {
        lang.label("Engine program", "엔진 프로그램").to_owned()
    } else if engine.and_then(Path::parent).is_some_and(same) {
        lang.label("Engine folder", "엔진 폴더").to_owned()
    } else {
        lang.label(english, korean).to_owned()
    }
}

/// The engine's file a station's refusal names, for [`engine_place`].
pub fn station_engine(error: &hbs_station::StationError) -> Option<&Path> {
    match error {
        hbs_station::StationError::Unavailable(reason) => reason.path(),
        _ => None,
    }
}
/// The row that says an AI operation started the run (contract 59, 8; ux 3:
/// `시작 · AI 에이전트 · <이름> · <승인>`), as the host words it from the run's
/// `RunView::started_by()` with its icon: this crate does not read the record's types. `None`
/// for a run no AI operation started: no row.
pub type StartedByWords = Rc<
    dyn Fn(&hbs_runs::RunView, hbs_ui::UiLanguage) -> Option<(SharedString, hbs_ui::icons::Icon)>,
>;
fn label(
    lang: hbs_ui::UiLanguage,
    text: impl Into<SharedString>,
    icon: hbs_ui::icons::Icon,
    appearance: &Entity<hbs_ui::UiAppearance>,
) -> gpui::AnyElement {
    status_label(lang, text, icon, appearance, false)
}
fn status_label(
    lang: hbs_ui::UiLanguage,
    text: impl Into<SharedString>,
    icon: hbs_ui::icons::Icon,
    appearance: &Entity<hbs_ui::UiAppearance>,
    chip: bool,
) -> gpui::AnyElement {
    use hbs_ui::{StatusTone, icons::Icon};
    let tone = match icon {
        Icon::Warning => StatusTone::Warning,
        Icon::Error => StatusTone::Error,
        Icon::Success => StatusTone::Success,
        _ => StatusTone::Info,
    };
    toned_label(lang, text, icon, tone, appearance, chip)
}
/// A run's state at rest as a neutral chip (review L16): its words and icon, the muted colour.
fn rest_chip(
    lang: hbs_ui::UiLanguage,
    text: impl Into<SharedString>,
    icon: hbs_ui::icons::Icon,
    appearance: &Entity<hbs_ui::UiAppearance>,
) -> gpui::AnyElement {
    toned_label(
        lang,
        text,
        icon,
        hbs_ui::StatusTone::Neutral,
        appearance,
        true,
    )
}
fn toned_label(
    lang: hbs_ui::UiLanguage,
    text: impl Into<SharedString>,
    icon: hbs_ui::icons::Icon,
    tone: hbs_ui::StatusTone,
    appearance: &Entity<hbs_ui::UiAppearance>,
    chip: bool,
) -> gpui::AnyElement {
    use gpui::{IntoElement, ParentElement};
    use hbs_ui::StatusLabel;
    match StatusLabel::new(text, icon, tone, appearance.clone()) {
        Ok(label) => if chip { label.chip() } else { label }.into_any_element(),
        Err(reason) => gpui::div()
            .child(hbs_ui::ui_format!(
                lang,
                "Unavailable ({reason})",
                "쓸 수 없음({reason})"
            ))
            .into_any_element(),
    }
}
mod breakpoints;
pub use breakpoints::{
    BreakpointAction, BreakpointHome, BreakpointList, BreakpointListEvent, BreakpointListRow,
    BreakpointPrompt, LINE_TEXT_CHARS_MAX,
};
mod console;
mod debug_controls;
pub use debug_controls::DebugFrame;
mod person;
pub use person::{PersonEndFrame, PersonFrame};
mod end_facts;
pub use end_facts::{END_FACTS_MAX, ended_unclean};
mod inspect_rows;
mod inspection;
pub use inspection::{INSPECTION_ROWS_MAX, InspectRow, InspectRowKind};
mod launch;
mod panel;
mod replay;
pub use replay::{PLAN_REPLAY, ReplayChanged, ReplayFrame, ReplayStart};
mod review;
mod series;
mod settings;
pub use panel::{
    PanelTab, ProfileTests, RevealReview, RunPanel, RunStartBlock, ShowResults, StartEntry,
    StartReasons, action_reason, create_run_panel,
};
pub use settings::{RunSettingsView, create_run_settings};
/// Why a document has no run inputs, in the words of the run settings: the bench approval
/// dialog says why it cannot offer a test bundle with them (FR-UXB-8).
pub fn run_inputs_reason(
    lang: hbs_ui::UiLanguage,
    reason: &hbs_workspace::RunInputsReason,
) -> String {
    launch::reason(lang, reason)
}

/// [`run_inputs_reason`] with each location named as `show` names it in the words' language:
/// the words an AI operation is told name a place in the open project by its path from the
/// project's root and any other by its role (contract 59, 7).
pub fn run_inputs_reason_with_paths(
    lang: hbs_ui::UiLanguage,
    reason: &hbs_workspace::RunInputsReason,
    show: &dyn Fn(&Path, hbs_schema::language::Language) -> String,
) -> String {
    launch::reason_with_paths(lang, reason, show)
}

/// The declared number of rounds of each loop around a running line, outermost first, as the
/// plan of the run's own bytes says (FR-GAP-20 (3)): `Some(n)` when the plan writes the count,
/// `None` when the run gives it (a loop over a name). The whole answer is `None` when no plan
/// of the run's bytes is at hand. The host gives it ([`RunPanel::set_loop_rounds`]): the plan
/// is the workspace's.
pub type LoopRounds =
    Rc<dyn Fn(&hbs_runs::RunRequest, &hbs_schema::StepRef, &App) -> Option<Arc<[Option<u32>]>>>;
/// The name of the run's input `digest`: the file that holds a line of the run. `None` when no
/// input of the request has those bytes, or two inputs with other names do.
fn input_name(request: &hbs_runs::RunRequest, digest: &hbs_schema::Digest) -> Option<String> {
    let mut names = request
        .inputs
        .iter()
        .chain(std::iter::once(&request.file))
        .filter(|f| &f.digest == digest)
        .map(|f| {
            f.path.file_name().map_or_else(
                || f.path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            )
        });
    let first = names.next()?;
    names.all(|n| n == first).then_some(first)
}
/// The one file of the run's input `digest`: the file a line of the run is gone to in. `None`
/// when no input of the request has those bytes, or two files do.
fn input_path(request: &hbs_runs::RunRequest, digest: &hbs_schema::Digest) -> Option<Arc<Path>> {
    let mut paths = std::iter::once(&request.file)
        .chain(request.inputs.iter())
        .filter(|f| &f.digest == digest)
        .map(|f| &f.path);
    let first = paths.next()?;
    paths.all(|p| p == first).then(|| first.clone())
}
/// Where a running line is: its file and its line (FR-UXB-26).
fn line_place(
    lang: hbs_ui::UiLanguage,
    request: &hbs_runs::RunRequest,
    step: &hbs_schema::StepRef,
) -> String {
    let file = input_name(request, &step.input)
        .unwrap_or_else(|| lang.label("File unknown", "파일 알 수 없음").into());
    hbs_ui::ui_format!(lang, "{file} · line {}", "{file} · {}줄", step.line)
}
fn words<T: AsRef<str>>(
    render: impl Fn(hbs_ui::UiLanguage) -> T,
) -> hbs_schema::language::LocalizedText {
    let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
        .map(|lang| render(lang).as_ref().to_owned());
    hbs_schema::language::LocalizedText { english, korean }
}
fn model_language(lang: hbs_ui::UiLanguage) -> hbs_schema::language::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_schema::language::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_schema::language::Language::Korean,
    }
}
impl RunPanelError {
    pub fn text(&self, lang: hbs_ui::UiLanguage) -> String {
        let Self::Unavailable(value) = self;
        let reason = value.text(model_language(lang));
        hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
    }
}

#[cfg(test)]
mod operation_words {
    use super::*;
    use hbs_schema::language::Language;

    /// Judgment J91: the engine's own words in a failure the run panel tells an AI operation's
    /// start (an end of the control, an error of the client) name each host location by its
    /// place: in the open project by its path from there, any other `실행 입력`; the screen's
    /// words keep them as written. Catches the engine's words told to an operation as written.
    #[test]
    fn the_engines_words_of_a_start_failure_are_told_with_their_places() {
        let root = Path::new(r"C:\EXAMPLE\project");
        let words = |lang: hbs_ui::UiLanguage, places: hbs_station::Places<'_>| {
            hbs_ui::ui_format!(
                lang,
                "Control channel ended · {}",
                "제어 통로 끝남 · {}",
                places.engine(r#"["\\\\?\\C:\\EXAMPLE\\project\\a.hbt","C:\\EXAMPLE\\runs"]"#)
            )
        };
        let told = engine_words_placed(Some(root), &words);
        assert_eq!(
            told.english,
            r#"Control channel ended · ["a.hbt","Run input"]"#
        );
        assert_eq!(told.korean, r#"제어 통로 끝남 · ["a.hbt","실행 입력"]"#);
        let screen = words(hbs_ui::UiLanguage::English, hbs_station::Places::Written);
        assert!(screen.contains(r"C:\\EXAMPLE\\runs"), "{screen}");
    }

    /// Review FU3 A-F1 and fix round 2 (N2, N3): an AI operation's words name the engine's file
    /// `엔진 프로그램`, the folder it is started in `엔진 폴더` (only that folder: judgment J96 7,
    /// any other location by the caller's role), and a place in the open project by its path
    /// from the root; the start's refusal as the panel gives it to an operation names them so,
    /// made by the station's own words (with the path as `show`'s answer they are the screen's).
    /// Catches the engine's path or its folder's in an operation's words, a role for the wrong
    /// location (a file of the install, this PC's store or a record called the engine's folder),
    /// and the operation's words drifting from the screen's.
    #[test]
    fn an_engines_locations_are_named_by_their_places_in_an_operations_words() {
        let program = Path::new(r"C:\EXAMPLE\install\hbs.exe");
        let folder = Path::new(r"C:\EXAMPLE\install");
        let root = Path::new(r"C:\EXAMPLE\project");
        for (lang, [engine, place, other]) in [
            (
                Language::English,
                ["Engine program", "Engine folder", "Run input"],
            ),
            (
                Language::Korean,
                ["엔진 프로그램", "엔진 폴더", "실행 입력"],
            ),
        ] {
            let placed =
                |path: &Path| engine_place(lang, Some(root), Some(program), path, RUN_INPUT);
            assert_eq!(placed(program), engine);
            assert_eq!(placed(folder), place);
            assert_eq!(placed(Path::new(r"\\?\c:\example\install\HBS.EXE")), engine);
            assert_eq!(placed(Path::new(r"\\?\C:\EXAMPLE\INSTALL")), place);
            assert_eq!(
                placed(&root.join("tools").join("hbs.exe")),
                r"tools\hbs.exe"
            );
            // Judgment J96 7: only the folder the engine is started in is the engine's folder;
            // a file beside the engine, this PC's store and a run's records are not.
            for elsewhere in [
                r"C:\EXAMPLE\install\hbs-sim.exe",
                r"C:\EXAMPLE\install\packs\demo\pack.toml",
                r"C:\EXAMPLE\local\station\trust.json",
                r"C:\EXAMPLE\project-runs\r1\run.jsonl",
                r"C:\EXAMPLE",
            ] {
                assert_eq!(placed(Path::new(elsewhere)), other, "{elsewhere}");
            }
            assert_eq!(
                engine_place(lang, None, None, folder, RUN_INPUT),
                other,
                "no engine: no engine's folder"
            );
        }
        let missing = hbs_station::EngineUnavailable::Missing {
            path: program.into(),
        };
        let block = RunStartBlock::Engine(missing.clone());
        assert_eq!(block.engine(), Some(program));
        assert_eq!(
            station_engine(&hbs_station::StationError::Unavailable(missing)),
            Some(program)
        );
        for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
            let model = model_language(lang);
            let placed = |p: &Path| engine_place(model, Some(root), block.engine(), p, RUN_INPUT);
            let display = |p: &Path| p.display().to_string();
            assert_eq!(
                block.answer_with_paths(lang, &display),
                block.answer_in(lang)
            );
            assert_eq!(
                block.clause_with_paths(lang, &display),
                block.clause_in(lang)
            );
            for words in [
                block.answer_with_paths(lang, &placed),
                block.clause_with_paths(lang, &placed),
            ] {
                assert!(!words.contains("install"), "{words}");
                assert!(
                    words.contains(&engine_place(
                        model,
                        None,
                        Some(program),
                        program,
                        RUN_INPUT
                    )),
                    "{words}"
                );
            }
        }
    }

    /// Judgment J84: the words an AI operation's start is told name a run input below the open
    /// project by its path from the project's root, and any other (the project's parent, the
    /// folder above the open one) by `실행 입력`; a run input's reason names its paths so.
    /// Catches an absolute path in an operation's words, and a file of the project named only
    /// by its role.
    #[test]
    fn a_run_input_is_named_from_the_open_project_or_by_its_role() {
        let root = Path::new(r"C:\EXAMPLE\project\opened");
        let inside = root.join("tests").join("a.hbt");
        let outside = Path::new(r"C:\EXAMPLE\project\lib.hbt");
        assert_eq!(
            operation_place(Some(root), &inside, Language::English),
            r"tests\a.hbt"
        );
        assert_eq!(
            operation_place(Some(root), outside, Language::Korean),
            "실행 입력"
        );
        assert_eq!(
            operation_place(None, &inside, Language::English),
            "Run input"
        );
        let unsaved = hbs_workspace::RunInputsReason::Unsaved(
            vec![Arc::from(inside.as_path()), Arc::from(outside)].into(),
        );
        let problem =
            hbs_workspace::RunInputsReason::Input(Arc::new(hbs_workspace::InputProblem {
                path: Arc::from(outside),
                cause: hbs_workspace::InputCause::Input(hbs_workspace::InputError::Read {
                    path: outside.to_owned(),
                    detail: "EXAMPLE system".into(),
                }),
            }));
        let placed = |path: &Path, lang: Language| operation_place(Some(root), path, lang);
        for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
            for reason in [&unsaved, &problem] {
                let words = run_inputs_reason_with_paths(lang, reason, &placed);
                assert!(!words.contains(r"C:\EXAMPLE"), "{words}");
            }
        }
        let words = run_inputs_reason_with_paths(hbs_ui::UiLanguage::English, &unsaved, &placed);
        assert!(
            words.contains(r"tests\a.hbt") && words.contains("Run input"),
            "{words}"
        );
    }
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_run_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // a profile name's least width
                "PROFILE_NAME_MIN_WIDTH",
                // the summary column's least width
                "SUMMARY_MIN_WIDTH",
                // the summary column's greatest width
                "SUMMARY_MAX_WIDTH_REM",
                // the reviewed run's list height
                "LIST_HEIGHT",
                // the settings dialog's greatest height
                "DIALOG_HEIGHT_REM",
                // the room of its header and footer
                "DIALOG_CHROME_REM",
                // its greatest width
                "DIALOG_WIDTH_REM",
                // the readings table's fixed columns
                "READING_WIDTH",
                "VALUE_MIN_WIDTH",
                "ORIGIN_WIDTH",
                "SOURCE_WIDTH",
                "CLOCK_WIDTH",
                // the columns of the tables of a halt's cause and names
                "column.width",
                "columns_width",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
