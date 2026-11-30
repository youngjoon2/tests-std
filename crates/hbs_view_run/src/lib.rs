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
    root.and_then(|root| hbs_workspace::relative_in(root, path))
        .map_or_else(
            || lang.label("Run input", "실행 입력").to_owned(),
            |relative| relative.display().to_string(),
        )
}

/// The role an AI operation's words name the engine program by (it is in the install, outside
/// the open project; contract 59, 7): `Engine program` / `엔진 프로그램`.
pub fn engine_role(lang: hbs_schema::language::Language) -> String {
    lang.label("Engine program", "엔진 프로그램").to_owned()
}

/// The words of an engine that cannot be used (`hbs_station::EngineUnavailable::message_in`)
/// with its file named as `show` names it, also where the system's text of a failed start
/// repeats it (the process's own error names the program it started). The station words the
/// value and this crate does not word it again: the engine's path is an exact value of the
/// reason, and only its spelling in those words is named otherwise. With the path as `show`'s
/// answer they are the station's own words.
pub fn engine_unavailable_with_paths(
    lang: hbs_schema::language::Language,
    reason: &hbs_station::EngineUnavailable,
    show: &dyn Fn(&Path) -> String,
) -> String {
    engine_named(reason, reason.message_in(lang), show)
}

/// The words of a station's refusal (`hbs_station::StationError::message_in`) with the engine's
/// file named as `show` names it ([`engine_unavailable_with_paths`]).
pub fn station_error_with_paths(
    lang: hbs_schema::language::Language,
    error: &hbs_station::StationError,
    show: &dyn Fn(&Path) -> String,
) -> String {
    match error {
        hbs_station::StationError::Unavailable(reason) => {
            engine_named(reason, error.message_in(lang), show)
        }
        other => other.message_in(lang),
    }
}

/// `words` of `reason` with the engine file's spelling named as `show` names it.
pub(crate) fn engine_named(
    reason: &hbs_station::EngineUnavailable,
    words: String,
    show: &dyn Fn(&Path) -> String,
) -> String {
    match reason {
        hbs_station::EngineUnavailable::Missing { path }
        | hbs_station::EngineUnavailable::SpawnFailed { path, .. } => {
            words.replace(&path.display().to_string(), &show(path))
        }
        hbs_station::EngineUnavailable::NoPlace => words,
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
    use gpui::{IntoElement, ParentElement};
    use hbs_ui::{StatusLabel, StatusTone, icons::Icon};
    let tone = match icon {
        Icon::Warning => StatusTone::Warning,
        Icon::Error => StatusTone::Error,
        Icon::Success => StatusTone::Success,
        _ => StatusTone::Info,
    };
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
    BreakpointAction, BreakpointList, BreakpointListEvent, BreakpointListRow, BreakpointPrompt,
    LINE_TEXT_CHARS_MAX,
};
mod debug_controls;
pub use debug_controls::DebugFrame;
mod person;
pub use person::{PersonEndFrame, PersonFrame};
mod end_facts;
pub use end_facts::END_FACTS_MAX;
mod inspection;
pub use inspection::INSPECTION_ROWS_MAX;
mod launch;
mod panel;
mod replay;
pub use replay::{PLAN_REPLAY, ReplayChanged, ReplayFrame, ReplayStart};
mod review;
mod series;
mod settings;
pub use panel::{PanelTab, RevealReview, RunPanel, RunStartBlock, ShowResults, create_run_panel};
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

    /// Review FU3 A-F1 (an AI operation's run start): the engine's file is named by its role in
    /// the words an operation is told, and the words are the station's own with its path as
    /// `show`'s answer (the screen's); the start's refusal as the panel gives it to an operation,
    /// and its answer and clause, too. Catches the engine's path left in an operation's words,
    /// and the operation's words drifting from the screen's.
    #[test]
    fn an_engines_file_is_named_by_its_role_in_an_operations_words() {
        let path: Arc<Path> = Path::new(r"C:\EXAMPLE\install\hbs.exe").into();
        let missing = hbs_station::EngineUnavailable::Missing { path: path.clone() };
        let refusal = hbs_station::StationError::Unavailable(missing.clone());
        let block = RunStartBlock::Engine(missing.clone());
        for lang in Language::ALL {
            let display = |p: &Path| p.display().to_string();
            let role = |_: &Path| engine_role(lang);
            assert_eq!(
                engine_unavailable_with_paths(lang, &missing, &display),
                missing.message_in(lang)
            );
            assert_eq!(
                station_error_with_paths(lang, &refusal, &display),
                refusal.message_in(lang)
            );
            for words in [
                engine_unavailable_with_paths(lang, &missing, &role),
                station_error_with_paths(lang, &refusal, &role),
            ] {
                assert!(words.contains(&engine_role(lang)), "{words}");
                assert!(!words.contains("install"), "{words}");
            }
        }
        for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
            let role = |_: &Path| engine_role(model_language(lang));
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
                block.answer_with_paths(lang, &role),
                block.clause_with_paths(lang, &role),
            ] {
                assert!(!words.contains("install"), "{words}");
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
