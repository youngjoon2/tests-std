use crate::{ConfirmState, Placed, RunPanelError, RunServices, WorkStep};
use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_runs::{
    EndCause, Phase, RunChoices, RunImage, RunInputFile, RunMoreFile, RunRequest, RunScope, Runs,
    RunsEvent, StartSession,
};
use hbs_station::{SessionEnd, SessionState, Station, StationEvent};
use hbs_text::Revision;
use hbs_workspace::{
    Analysis, AnalysisEvent, AnalysisInput, AnalysisKey, DocumentEvent, DocumentId, Documents,
    OpenRequest, RunInputs, RunInputsReason, RunInputsState, Target, WorkspaceContext,
};
use std::{collections::HashMap, path::Path, sync::Arc};

pub(super) fn error(s: hbs_schema::language::LocalizedText) -> RunPanelError {
    RunPanelError::Unavailable(s)
}
pub(super) fn reason(lang: hbs_ui::UiLanguage, r: &RunInputsReason) -> String {
    reason_with_paths(lang, r, &|path, _| path.display().to_string())
}
/// [`reason`] with each location named as `show` names it in the words' language.
pub(super) fn reason_with_paths(
    lang: hbs_ui::UiLanguage,
    r: &RunInputsReason,
    show: &Placed<'_>,
) -> String {
    let model = crate::model_language(lang);
    match r {
        RunInputsReason::NotATest => lang.label("not a test file", "테스트 파일이 아님").into(),
        RunInputsReason::Stale => lang.label("stale analysis", "분석이 낡음").into(),
        RunInputsReason::Unsaved(paths) => hbs_ui::ui_format!(
            lang,
            "unsaved · {}",
            "저장 안 됨 · {}",
            paths
                .iter()
                .map(|p| show(p, model))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        RunInputsReason::NoDutProfile => lang
            .label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            .into(),
        RunInputsReason::NoRunFolder => lang
            .label("no run record folder", "실행 기록 폴더가 없음")
            .into(),
        RunInputsReason::Layer(r) => hbs_workspace::layer_reason_text_in(r, model),
        RunInputsReason::Input(problem) => {
            problem.message_with_paths(model, &|path| show(path, model))
        }
        // A CSV draft with `unconverted` lines runs on no target (ADR 0056, package CSVD-G).
        RunInputsReason::Draft { path, lines } => format!(
            "{} · {}",
            show(path, model),
            hbs_workspace::draft_label(*lines, model)
        ),
        other => hbs_ui::ui_format!(
            lang,
            "value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}
/// Why the last run cannot be run again as it is: the DUT profile or the target the workspace
/// has chosen is not the last run's (FR-UXB-28). The words name the last run's profile and
/// target, so the person can choose them again. `None`: the same DUT and target.
pub(super) fn rerun_differs(
    lang: hbs_ui::UiLanguage,
    request: &RunRequest,
    context: &hbs_workspace::ContextSnapshot,
) -> Option<String> {
    let profile = request.profile_chain.first()?;
    let (target, stage) = match request.target {
        hbs_runs::RunTarget::Simulated => (
            Target::Simulation,
            hbs_schema::language::StatusWord::SimulationRun.label_with(lang.labels()),
        ),
        hbs_runs::RunTarget::Bench { .. } => (
            Target::Bench,
            hbs_schema::language::StatusWord::BenchRun.label_with(lang.labels()),
        ),
    };
    if context.dut.as_ref() == Some(&profile.path) && context.target == Some(target) {
        return None;
    }
    let name = profile.path.file_name().map_or_else(
        || profile.path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Some(hbs_ui::ui_format!(
        lang,
        "DUT profile or target differs from the last run · Last run · {name} · {stage}",
        "DUT 프로필 또는 대상이 마지막 실행과 다름 · 마지막 실행 · {name} · {stage}"
    ))
}
/// The host observation and the selected paths must refer to the same open session.
pub(super) fn authorized_target(
    station: &Station,
    context: &hbs_workspace::ContextSnapshot,
) -> Result<hbs_runs::RunTarget, RunPanelError> {
    let snap = station.snapshot();
    if context.target != Some(Target::Bench) {
        if snap.bench.connection.is_some() || snap.bench.pending.is_some() || snap.bench.stale {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "check bench connection before simulation",
                    "시뮬레이션 전에 벤치 연결 상태를 확인해야 함",
                )
            })));
        }
        return Ok(hbs_runs::RunTarget::Simulated);
    }
    let bench = &snap.bench;
    let id = bench.connection.ok_or_else(|| {
        error(crate::words(|lang| {
            lang.label("no bench connection", "벤치 연결 없음")
        }))
    })?;
    let files = bench.files.as_deref().ok_or_else(|| {
        error(crate::words(|lang| {
            lang.label(
                "cannot verify connection files",
                "연결 파일을 확인할 수 없음",
            )
        }))
    })?;
    if context.bench.as_deref() != Some(Path::new(&files.bench.path))
        || context.dut.as_deref() != files.profile_chain.first().map(|f| Path::new(&f.path))
    {
        return Err(error(crate::words(|lang| {
            lang.label(
                "selected DUT or bench differs from the connection",
                "선택한 DUT 또는 벤치가 연결과 다름",
            )
        })));
    }
    if !bench.current_observation().is_some_and(|r| {
        r.fingerprint.is_some()
            && r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed)
    }) {
        return Err(error(crate::words(|lang| {
            lang.label(
                "Cannot verify the current bench is armed",
                "현재 벤치의 무장을 확인할 수 없음",
            )
        })));
    }
    Ok(hbs_runs::RunTarget::Bench { session: id })
}

#[derive(Clone)]
pub(super) enum LaunchEvent {
    State(WorkStep),
    /// A rerun on the bench waits for the person's answer to its confirmation (judgment J133).
    ConfirmBenchRerun(crate::BenchRerun),
    Started,
    Failed(hbs_schema::language::LocalizedText),
    /// A fact the start says without failing: the breakpoints whose location is lost and so do
    /// not stop (package UXR-W3M, `ux.md` 7.2 「닫힌 파일의 중단점」).
    Notice(hbs_schema::language::LocalizedText),
    Idle,
}
/// What the run settings start (FX-START; FR-UXB-25, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27,
/// judgment D-28): the test files of one run, the scope over them, the DUT profiles (one run
/// each, in this order), the image overrides, real speed and the debug mode.
#[derive(Clone, Debug)]
pub(super) struct LaunchChoice {
    /// The run is this run suite's (ADR 0058): `files` are its entries' test files.
    pub suite: Option<SuiteLaunch>,
    pub files: Vec<Arc<Path>>,
    pub scope: RunScope,
    pub profiles: Vec<Arc<Path>>,
    pub images: Arc<[RunImage]>,
    pub real_time: bool,
    pub mode: Option<bool>,
    /// The start is a direct start (contract change UXR-C2, `ux.md` 7 「직행 시작」): it saves
    /// nothing. An input with unsaved edits leaves it unavailable, as an AI operation's.
    pub direct: bool,
}
/// The run suite a launch runs (ADR 0058, `hbs_view_run.md` "P2-C"): the suite file, its
/// entries' test files in entry order as the run settings knew them, and its scope file. The
/// suite is read again when its run starts (`hbs_workspace::read_suite`): the entries it then
/// names must be these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SuiteLaunch {
    pub path: Arc<Path>,
    pub files: Vec<Arc<Path>>,
    pub scope: Option<Arc<Path>>,
}
/// The image overrides and real speed of a launch, the same for each of its runs, and whether
/// the launch is the person's rerun of the last run.
#[derive(Clone, Debug, Default)]
struct Extras {
    images: Arc<[RunImage]>,
    real_time: bool,
    /// The launch is the person's rerun (judgment J149 on review KEY-G1 F1 and F2): when the
    /// target it starts on is the bench, it asks before its start request. It belongs to the
    /// launch and ends with it, so no other start asks.
    rerun: bool,
    /// The run suite of each run of the launch.
    suite: Option<Arc<SuiteLaunch>>,
    /// A direct start: it saves nothing for the person ([`LaunchChoice::direct`]).
    direct: bool,
    /// The line of a rerun of the failed tests (package UXR-RUN2), shown by the bench rerun
    /// confirmation ([`crate::BenchRerun::tests_line`]).
    rerun_line: Option<hbs_schema::language::LocalizedText>,
}
struct Pending {
    mode: Option<bool>,
    resolving: Option<Arc<()>>,
    resolved: Option<Arc<hbs_workspace::RunBreakpoints>>,
    /// The test files of the run, in the order chosen (one in a debug run).
    documents: Vec<DocumentId>,
    scope: RunScope,
    saving: HashMap<DocumentId, Revision>,
    saved: bool,
    extras: Extras,
    /// The analysis key of each document's inputs, the request and its choices, while the
    /// session opens.
    request: Option<(Vec<AnalysisKey>, RunRequest, RunChoices)>,
    /// The run suite's read for this run (ADR 0058), once it came; and the ticket of the read
    /// under way.
    suite_read: Option<Arc<hbs_workspace::SuiteRead>>,
    suite_reading: Option<Arc<()>>,
}
/// The test files of a launch being opened as documents (a file the person chose that no tab
/// holds, or the files of a rerun).
struct Opening {
    files: Vec<Arc<Path>>,
    /// Each open request with the chosen file it opens: the document it answers is that file's,
    /// whatever spelling of the path its tab has (`fix.md` F7).
    waiting: Vec<(OpenRequest, Arc<Path>)>,
    opened: Vec<(Arc<Path>, DocumentId)>,
    scope: RunScope,
    mode: Option<bool>,
    extras: Extras,
}
/// The one line a debug start or a plan replay's start says when breakpoints of its input files are on and stand on no
/// line (package UXR-W3M, `ux.md` 7.2): `위치를 잃은 중단점 {n}개는 멈추지 않음` /
/// `{n} breakpoints whose location is lost will not stop` (singular for one).
pub(crate) fn lost_breakpoints(count: usize) -> hbs_schema::language::LocalizedText {
    crate::words(|lang| {
        let noun = hbs_ui::english_noun(count, "breakpoint", "breakpoints");
        hbs_ui::ui_format!(
            lang,
            "{count} {noun} whose location is lost will not stop",
            "위치를 잃은 중단점 {count}개는 멈추지 않음"
        )
    })
}

/// The words of a direct start that ended with no start request for `why` (`ux.md` 7 「준비 중의
/// 바뀜」): `직행 시작이 시작 요청 없이 끝남 · {까닭}`.
fn direct_ended(
    english: &'static str,
    korean: &'static str,
) -> hbs_schema::language::LocalizedText {
    crate::words(|lang| {
        hbs_ui::ui_format!(
            lang,
            "The direct start ended with no start request · {}",
            "직행 시작이 시작 요청 없이 끝남 · {}",
            lang.label(english, korean)
        )
    })
}

/// A launch of several DUT profiles (judgment D-28): one run per profile, in order, each its own
/// record. The workspace's DUT profile is each run's in turn (its analysis is the run's inputs)
/// and is `restore` again at the end.
struct Series {
    profiles: Vec<Arc<Path>>,
    next: usize,
    files: Vec<Arc<Path>>,
    /// The tests each profile's run takes, by the profile's place: the same choice for every
    /// profile, or each profile's own (the failed tests of its record again, package UXR-FIN2).
    scopes: Vec<RunScope>,
    /// The workspace's DUT profile again when the series ends or stops: the first profile of a
    /// series the run settings chose, the profile chosen before a series that runs failed tests
    /// again (package UXR-FIN2: that series may not start with it).
    restore: Option<Arc<Path>>,
    mode: Option<bool>,
    extras: Extras,
}
struct LiveMarks {
    run: hbs_runs::RunId,
    accepted: Arc<hbs_workspace::RunBreakpoints>,
    busy: bool,
    changed: bool,
    started: bool,
}
/// A rerun on the bench prepared up to its start request, waiting for the person's answer to
/// the bench rerun confirmation (judgment J133, `hbs_view_run.md` KEY-C).
struct BenchRerunWait {
    request: RunRequest,
    choices: RunChoices,
    mode: Option<bool>,
    resolved: Option<Arc<hbs_workspace::RunBreakpoints>>,
}
pub(super) struct Launch {
    pub(super) review_for_rerun: bool,
    /// The direct start being prepared (contract change UXR-C2, fix round 2): the DUT profile it
    /// started with, and the run inputs' keys it first had ready. Right before its review and
    /// its start request the target must still be the simulation, the profile this one, no bench
    /// connected and the inputs these; else it ends with no request ([`Launch::direct_moved`]).
    direct: Option<(Arc<Path>, Option<Vec<AnalysisKey>>)>,
    /// The rerun that waits for the person's answer.
    confirming: Option<BenchRerunWait>,
    pub(super) review: Option<std::rc::Rc<crate::review::Prompt>>,
    live: Option<LiveMarks>,
    last_mode: Option<bool>,
    station: Entity<Station>,
    runs: Entity<Runs>,
    analysis: Entity<Analysis>,
    documents: Entity<Documents>,
    context: Entity<WorkspaceContext>,
    project: Entity<hbs_workspace::Project>,
    pub work: Option<WorkStep>,
    pending: Option<Pending>,
    opening: Option<Opening>,
    series: Option<Series>,
    /// The run this launch started and has not seen end.
    running: Option<hbs_runs::RunId>,
    generation: Option<u64>,
    owns_session: bool,
    /// The start an AI operation asked for and that has not started or failed yet (contract 59,
    /// 4.3): who started it (its `started_by` goes into the run's choices); its steps are told
    /// as [`crate::OperationStep`].
    operation: Option<crate::OperationStart>,
    /// Keep the physical name stable until the engine has consumed its inputs.
    starting_file: Option<(hbs_runs::RunId, Arc<hbs_workspace::HeldPath>)>,
    /// Whether that operation's target is the bench (`OperationStart::bench`).
    operation_bench: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<LaunchEvent> for Launch {}
impl EventEmitter<crate::OperationStep> for Launch {}
impl Launch {
    pub fn new(s: &RunServices, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.subscribe(&s.station, Self::station_event),
            cx.subscribe(&s.runs, Self::runs_event),
            cx.subscribe(&s.documents, Self::doc_event),
            cx.subscribe(&s.documents, Self::breakpoint_event),
            cx.subscribe(&s.documents, Self::kept_event),
            cx.subscribe(&s.analysis, Self::analysis_event),
        ];
        Self {
            live: None,
            last_mode: None,
            review: None,
            review_for_rerun: false,
            confirming: None,
            station: s.station.clone(),
            runs: s.runs.clone(),
            analysis: s.analysis.clone(),
            documents: s.documents.clone(),
            context: s.context.clone(),
            project: s.project.clone(),
            work: None,
            pending: None,
            opening: None,
            series: None,
            running: None,
            generation: None,
            owns_session: false,
            operation: None,
            direct: None,
            starting_file: None,
            operation_bench: false,
            _subscriptions: subscriptions,
        }
    }
    /// The start of an AI operation (contract 59, 3.3, 3.4): one test file, the workspace's DUT
    /// profile and target, on the run settings' own path (the inputs, the review of accepted
    /// lines, the session, `Runs::start_with`). Its review is shown on the panel, as a rerun's
    /// is, so the person sees it with no settings window open. `who` gives the run's
    /// `started_by`; the steps are told as [`crate::OperationStep`].
    pub(super) fn start_operation(
        &mut self,
        start: crate::OperationStart,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        if !start.selected.is_file() {
            return Err(error(crate::words(|lang| {
                hbs_schema::language::StatusWord::NoSuchFileInTheProject.label_with(lang.labels())
            })));
        }
        let Some(profile) = self.context.read(cx).snapshot().dut.clone() else {
            return Err(error(crate::words(|lang| {
                lang.label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            })));
        };
        self.review_for_rerun = true;
        self.operation_bench = start.bench;
        let choice = LaunchChoice {
            suite: None,
            files: vec![start.file.clone()],
            scope: start.scope.clone(),
            profiles: vec![profile],
            images: Arc::from([]),
            real_time: false,
            mode: start.debug.then_some(false),
            direct: false,
        };
        self.operation = Some(start);
        if let Err(RunPanelError::Unavailable(why)) = self.confirm(choice, cx)
            && self.operation.take().is_some()
        {
            cx.emit(crate::OperationStep::Failed(why));
        }
        // Once the start began, its end is told by its step (`Failed`, `Unavailable` or
        // `Started`), also when it ends at once: its operation answers as that step says (an
        // unavailable input is no failure, judgment J89). The call answers the refusals before.
        Ok(())
    }
    /// A direct start of the person (contract change UXR-C2, `ux.md` 7 「직행 시작」): the whole
    /// test file `file` with the workspace's DUT profile, debug or not, on the run settings' own
    /// path (the inputs, the review of accepted lines shown on the panel, the session,
    /// `Runs::start_with`), with none of their options. It saves nothing: an input with unsaved
    /// edits leaves it unavailable. It starts no bench run: the bench's direct start is the run
    /// settings' window, whose [시작] the person presses.
    pub(super) fn start_direct(
        &mut self,
        file: Arc<Path>,
        test: Option<hbs_workspace::TestKey>,
        debug: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        // The one test of a test row, a run marker or the cursor (package UXR-TEST): the name
        // that selects exactly it in the file's saved tests, or why there is none.
        let scope = match &test {
            None => RunScope::File,
            Some(key) => {
                let project = self.project.read(cx).state();
                match crate::settings::test_scope(hbs_ui::UiLanguage::English, &project, &file, key)
                {
                    Ok(scope) => scope,
                    Err(_) => {
                        return Err(error(crate::words(|lang| {
                            crate::settings::test_scope(lang, &project, &file, key)
                                .err()
                                .unwrap_or_default()
                        })));
                    }
                }
            }
        };
        let context = self.context.read(cx).snapshot();
        // The second defence after the host's judgment: a direct start never is a bench run.
        if context.target != Some(Target::Simulation) {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "a bench run starts in the run settings",
                    "벤치 실행은 실행 설정 창에서 시작함",
                )
            })));
        }
        authorized_target(self.station.read(cx), &context)?;
        let Some(profile) = context.dut.clone() else {
            return Err(error(crate::words(|lang| {
                lang.label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            })));
        };
        self.direct = Some((profile.clone(), None));
        let started = self.confirm(
            LaunchChoice {
                suite: None,
                files: vec![file],
                scope,
                profiles: vec![profile],
                images: Arc::from([]),
                real_time: false,
                mode: debug.then_some(false),
                direct: true,
            },
            cx,
        );
        if started.is_err() {
            self.direct = None;
        }
        started
    }
    /// Why the direct start being prepared must end now with no request (contract change
    /// UXR-C2, fix round 2; `hbs_view_run.md` 「꾸러미 UXR-RUN」): the target is no longer the
    /// simulation or the start would be a bench run, the DUT profile is another, a bench is
    /// connected or being connected, or the run inputs are other than the ones it first had
    /// ready (`keys`, when given). `None` for a start that is no direct start, or one that may go
    /// on. The first keys given are kept as the start's.
    fn direct_moved(
        &mut self,
        target: Option<&hbs_runs::RunTarget>,
        keys: Option<Vec<AnalysisKey>>,
        cx: &Context<Self>,
    ) -> Option<hbs_schema::language::LocalizedText> {
        let (profile, first) = self.direct.as_mut()?;
        let context = self.context.read(cx).snapshot();
        let bench = &self.station.read(cx).snapshot().bench;
        let why = if context.target != Some(Target::Simulation)
            || matches!(target, Some(hbs_runs::RunTarget::Bench { .. }))
        {
            Some(("target changed", "대상이 바뀜"))
        } else if context.dut.as_ref() != Some(profile) {
            Some(("DUT profile changed", "DUT 프로필이 바뀜"))
        } else if bench.connection.is_some() || bench.pending.is_some() || bench.stale {
            Some(("bench connection changed", "벤치 연결이 바뀜"))
        } else {
            match (first.as_ref(), keys) {
                (Some(first), Some(now)) if *first != now => {
                    Some(("run inputs changed", "실행 입력이 바뀜"))
                }
                (None, Some(now)) => {
                    *first = Some(now);
                    None
                }
                _ => None,
            }
        };
        let (english, korean) = why?;
        Some(direct_ended(english, korean))
    }
    /// Why the operation's start cannot run on `target`: another target than its own.
    fn wrong_target(
        &self,
        target: &hbs_runs::RunTarget,
    ) -> Option<hbs_schema::language::LocalizedText> {
        self.operation.as_ref()?;
        let bench = matches!(target, hbs_runs::RunTarget::Bench { .. });
        if bench == self.operation_bench {
            return None;
        }
        let (english, korean) = if bench {
            ("Target · Bench run", "대상 · 벤치 실행")
        } else {
            ("Target · Simulation run", "대상 · 시뮬레이션 실행")
        };
        Some(crate::words(move |lang| lang.label(english, korean)))
    }
    /// The operation's start ends unavailable: nothing starts, the launch is idle again.
    fn operation_unavailable(
        &mut self,
        why: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) {
        let operation = self.operation.take();
        self.fail(why.clone(), cx);
        if operation.is_some() {
            cx.emit(crate::OperationStep::Unavailable(why));
        }
    }
    /// The open project's root of the operation whose start runs, for its words' places.
    fn operation_root(&self) -> Option<Arc<Path>> {
        self.operation
            .as_ref()
            .and_then(|start| start.project.clone())
    }
    /// [`Launch::operation_unavailable`] whose words name host locations, made for the screen
    /// (by their paths) and for the operation (by their places, [`crate::operation_place`]).
    /// The answer is the operation's words.
    fn operation_unavailable_placed(
        &mut self,
        words: impl Fn(&Placed<'_>) -> hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) -> hbs_schema::language::LocalizedText {
        let screen = words(&|path, _| path.display().to_string());
        let root = self
            .operation
            .as_ref()
            .and_then(|start| start.project.clone());
        let operation = words(&|path, lang| crate::operation_place(root.as_deref(), path, lang));
        let started = self.operation.take();
        self.fail(screen, cx);
        if started.is_some() {
            cx.emit(crate::OperationStep::Unavailable(operation.clone()));
        }
        operation
    }
    /// The operation's start began a run with `id`.
    fn operation_started(&mut self, id: hbs_runs::RunId, cx: &mut Context<Self>) {
        if let Some(start) = self.operation.take() {
            self.starting_file = Some((id, start.selected));
            cx.emit(crate::OperationStep::Started(id));
        }
    }
    pub(super) fn answer_review(
        &mut self,
        shown: &std::rc::Rc<crate::review::Prompt>,
        accepted: bool,
        cx: &mut Context<Self>,
    ) {
        if !self
            .review
            .as_ref()
            .is_some_and(|p| std::rc::Rc::ptr_eq(p, shown))
        {
            return;
        }
        self.review = None;
        if !accepted {
            self.runs.update(cx, |runs, _| runs.cancel_review());
            self.pending = None;
            self.work = None;
            self.direct = None;
            if self.operation.take().is_some() {
                cx.emit(crate::OperationStep::ReviewCancelled);
            }
            cx.emit(LaunchEvent::Idle);
            return;
        }
        self.runs
            .update(cx, |runs, _| runs.confirm_review(shown.review()));
        if self.operation.is_some() {
            cx.emit(crate::OperationStep::Reviewed);
        }
        let _outcome = self.advance(true, cx);
    }
    pub(super) fn dismiss_review(&mut self, cx: &mut Context<Self>) {
        if let Some(review) = self.review.clone() {
            self.answer_review(&review, false, cx);
        }
    }
    /// Cancels the review of an AI operation's start; nothing for a person's own.
    pub(super) fn dismiss_operation_review(&mut self, cx: &mut Context<Self>) {
        if self.operation.is_some() {
            self.dismiss_review(cx);
        }
    }
    fn set_work(&mut self, w: WorkStep, cx: &mut Context<Self>) {
        self.work = Some(w.clone());
        cx.emit(LaunchEvent::State(w));
    }
    fn fail(&mut self, detail: hbs_schema::language::LocalizedText, cx: &mut Context<Self>) {
        self.fail_with(detail.clone(), detail, cx);
    }
    /// A failure whose words name host locations, `words` made once for the screen (each
    /// location by its path) and once for an AI operation's start it ends (each by its place in
    /// the open project, [`crate::operation_place`]: contract 59, 7; judgment J84). The answer
    /// is the words of whoever started: the operation's while one starts, else the screen's.
    fn fail_placed(
        &mut self,
        words: impl Fn(&Placed<'_>) -> hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) -> hbs_schema::language::LocalizedText {
        let screen = words(&|path, _| path.display().to_string());
        let operation = match &self.operation {
            Some(start) => {
                let root = start.project.clone();
                words(&|path, lang| crate::operation_place(root.as_deref(), path, lang))
            }
            None => screen.clone(),
        };
        self.fail_with(screen, operation, cx)
    }
    /// A failure whose words hold the engine's own words (an end of the control, an error of
    /// the client): the screen shows them as written, and an AI operation's start it ends is told
    /// them with each host location by its place ([`crate::operation_place`]; judgment J91:
    /// `hbs.exe` is the product, so its words are the host's).
    fn fail_engine(
        &mut self,
        words: impl Fn(hbs_ui::UiLanguage, hbs_station::Places<'_>) -> String,
        cx: &mut Context<Self>,
    ) {
        let screen = crate::words(|lang| words(lang, hbs_station::Places::Written));
        let operation = match &self.operation {
            Some(start) => crate::engine_words_placed(start.project.as_deref(), &words),
            None => screen.clone(),
        };
        self.fail_with(screen, operation, cx);
    }
    /// A failure, its words on the screen `detail`, and to an AI operation's start it ends
    /// `operation` (the same words, but for the locations they name). The answer is the words
    /// of whoever started ([`Launch::fail_placed`]).
    fn fail_with(
        &mut self,
        detail: hbs_schema::language::LocalizedText,
        operation: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) -> hbs_schema::language::LocalizedText {
        let answer = match &self.operation {
            Some(_) => operation.clone(),
            None => detail.clone(),
        };
        self.work = None;
        self.pending = None;
        self.opening = None;
        self.review = None;
        self.confirming = None;
        self.direct = None;
        self.runs.update(cx, |runs, _| runs.cancel_review());
        // A series of DUT profiles stops: the profiles after this one do not run (FX-START).
        if let Some(series) = self.series.take() {
            let why = detail.clone();
            self.runs.update(cx, |runs, cx| runs.stop_series(why, cx));
            self.choose_profile(series.restore, cx);
        }
        let owned = std::mem::take(&mut self.owns_session);
        if self.generation.take().is_some()
            && owned
            && matches!(
                self.station.read(cx).snapshot().session,
                SessionState::Starting | SessionState::Ready
            )
        {
            let _ = self.station.update(cx, |s, cx| s.end_session(cx));
        }
        if self.operation.take().is_some() {
            cx.emit(crate::OperationStep::Failed(operation));
        }
        cx.emit(LaunchEvent::Failed(detail));
        answer
    }
    /// Why a launch that is busy refuses another start, with no run of the panel in progress: a
    /// series of DUT profiles is runs in progress; any other work is a start being prepared
    /// (judgment on UXR-RUN's request 2: `실행 시작을 준비하는 중`, not another run).
    pub(super) fn busy_block(&self) -> crate::RunStartBlock {
        if self.series.is_some() {
            crate::RunStartBlock::RunInProgress
        } else {
            crate::RunStartBlock::Preparing
        }
    }
    fn available(&self, cx: &Context<Self>) -> Result<(), RunPanelError> {
        let running = self
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .is_some_and(|r| r.phase != Phase::Ended);
        let busy = self.pending.is_some()
            || self.opening.is_some()
            || self.series.is_some()
            || self.generation.is_some();
        if running || busy {
            let block = if running {
                crate::RunStartBlock::RunInProgress
            } else {
                self.busy_block()
            };
            return Err(error(crate::words(|lang| block.clause_in(lang))));
        }
        Ok(())
    }
    /// Starts what the run settings chose (FX-START). A choice of several DUT profiles is one
    /// run per profile in their order (judgment D-28), each its own record, and is a
    /// simulation's only: a bench run takes the profile of its board. A debug run takes one test
    /// file and one profile: its breakpoints are resolved against that file's plan.
    pub fn confirm(
        &mut self,
        choice: LaunchChoice,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        let refuse = |english: &'static str, korean: &'static str| {
            Err(error(crate::words(|lang| lang.label(english, korean))))
        };
        if choice.files.is_empty() {
            return refuse("no test file chosen", "고른 테스트 파일 없음");
        }
        if choice.profiles.is_empty() {
            return refuse("no DUT profile selected", "DUT 프로필을 고르지 않음");
        }
        if choice.suite.is_some() && choice.mode.is_some() {
            return refuse(
                "a run suite has no debug run",
                "실행 묶음은 디버그 실행이 없음",
            );
        }
        if choice.mode.is_some() && (choice.files.len() > 1 || choice.profiles.len() > 1) {
            return refuse(
                "a debug run takes one test file and one DUT profile",
                "디버그 실행은 테스트 파일 하나와 DUT 프로필 하나로 돈다",
            );
        }
        let context = self.context.read(cx).snapshot();
        if choice.profiles.len() > 1 && context.target == Some(Target::Bench) {
            return refuse(
                "a bench run takes one DUT profile",
                "벤치 실행은 DUT 프로필 하나로 돈다",
            );
        }
        // A person's confirm shows its review in the run settings; an AI operation's start
        // (`start_operation`) shows it on the panel, as a rerun's is: no settings window is open
        // for it (contract 59, 4.3).
        // A direct start has no settings window either: its review is the panel's (fix round 2).
        self.review_for_rerun = self.operation.is_some() || choice.direct;
        if !choice.direct {
            self.direct = None;
        }
        let extras = Extras {
            images: choice.images.clone(),
            real_time: choice.real_time,
            rerun: false,
            suite: choice.suite.map(Arc::new),
            direct: choice.direct,
            rerun_line: None,
        };
        if choice.profiles.len() > 1 {
            let profiles: Arc<[Arc<Path>]> = choice.profiles.iter().cloned().collect();
            self.runs
                .update(cx, |runs, cx| runs.begin_series(profiles, cx));
            self.series = Some(Series {
                scopes: vec![choice.scope; choice.profiles.len()],
                restore: choice.profiles.first().cloned(),
                profiles: choice.profiles,
                next: 0,
                files: choice.files,
                mode: choice.mode,
                extras,
            });
            return self.series_run(cx);
        }
        if context.dut.as_ref() != choice.profiles.first() {
            return refuse(
                "the chosen DUT profile is not the workspace's",
                "고른 DUT 프로필이 작업공간의 것이 아님",
            );
        }
        self.prepare(choice.files, choice.scope, choice.mode, extras, false, cx)
    }
    /// The next run of the series: the workspace's DUT profile becomes that run's, and the run
    /// waits for the analysis of its files with it.
    fn series_run(&mut self, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let Some(series) = &self.series else {
            return Ok(());
        };
        let (Some(profile), Some(scope)) = (
            series.profiles.get(series.next).cloned(),
            series.scopes.get(series.next).cloned(),
        ) else {
            return Ok(());
        };
        let (files, mode, extras) = (series.files.clone(), series.mode, series.extras.clone());
        self.choose_profile(Some(profile), cx);
        self.prepare(files, scope, mode, extras, true, cx)
    }
    /// The workspace's DUT profile is `profile` for a simulation, when it is not already.
    fn choose_profile(&mut self, profile: Option<Arc<Path>>, cx: &mut Context<Self>) {
        let context = self.context.read(cx).snapshot();
        if profile.is_none() || context.dut == profile {
            return;
        }
        self.context.update(cx, |c, cx| {
            c.set(
                profile,
                context.bench.clone(),
                context.target.or(Some(Target::Simulation)),
                cx,
            )
        });
    }
    /// The run of `files`: each one's document, opened when no tab holds it, then its inputs.
    fn prepare(
        &mut self,
        files: Vec<Arc<Path>>,
        scope: RunScope,
        mode: Option<bool>,
        extras: Extras,
        wait_stale: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let mut opened = Vec::new();
        let mut waiting = Vec::new();
        for path in &files {
            let selected = self.operation.as_ref().map(|start| start.selected.clone());
            let open = match &selected {
                Some(file) => self.documents.read(cx).selected_document(file),
                None => self.id(path, cx),
            };
            if let Some(id) = open {
                opened.push((path.clone(), id));
                continue;
            }
            let opening = match self
                .documents
                .update(cx, |d, cx| d.open_selected(path, selected, cx))
            {
                Ok(opening) => opening,
                Err(e) => {
                    let words = |show: &Placed<'_>| {
                        crate::words(|lang| {
                            let model = crate::model_language(lang);
                            format!(
                                "{} · {}",
                                show(path, model),
                                hbs_workspace::document_words::open_error_system_text_in(model, &e)
                            )
                        })
                    };
                    return Err(error(self.fail_placed(words, cx)));
                }
            };
            waiting.push((opening, path.clone()));
        }
        let opening = Opening {
            files,
            waiting,
            opened,
            scope,
            mode,
            extras,
        };
        if !opening.waiting.is_empty() {
            self.opening = Some(opening);
            self.set_work(WorkStep::Analysis, cx);
            return Ok(());
        }
        self.pend(opening, wait_stale, cx)
    }
    /// Every document of `opening` is open: its inputs are prepared.
    fn pend(
        &mut self,
        opening: Opening,
        wait_stale: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        // Every chosen file is a document of the run, each a document of its own (`fix.md` F7):
        // a file left without one, or two chosen paths that are one document (one file spelled
        // twice), is said and the run does not start.
        let mut documents: Vec<DocumentId> = Vec::new();
        for path in &opening.files {
            let Some(id) = opening
                .opened
                .iter()
                .find(|(opened, _)| opened == path)
                .map(|(_, id)| *id)
            else {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let shown = show(path, crate::model_language(lang));
                        hbs_ui::ui_format!(
                            lang,
                            "The chosen test file was not opened · {shown}",
                            "고른 테스트 파일이 열리지 않음 · {shown}"
                        )
                    })
                };
                return Err(error(self.fail_placed(words, cx)));
            };
            if documents.contains(&id) {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let shown = show(path, crate::model_language(lang));
                        hbs_ui::ui_format!(
                            lang,
                            "The same test file is chosen twice · {shown}",
                            "같은 테스트 파일을 두 번 고름 · {shown}"
                        )
                    })
                };
                return Err(error(self.fail_placed(words, cx)));
            }
            documents.push(id);
        }
        if let Some(first) = documents.first() {
            let selection = debug_selection(&opening.scope);
            self.documents.update(cx, |docs, cx| {
                docs.select_debug_scope(*first, selection, cx)
            });
        }
        self.pending = Some(Pending {
            mode: opening.mode,
            resolving: None,
            resolved: None,
            documents,
            scope: opening.scope,
            saving: HashMap::new(),
            saved: false,
            extras: opening.extras,
            request: None,
            suite_read: None,
            suite_reading: None,
        });
        self.advance(wait_stale, cx)
    }
    /// The last run again (`request`, `choices`); `line` is the line of a rerun of the failed
    /// tests, which the bench rerun confirmation shows.
    pub fn rerun(
        &mut self,
        request: &RunRequest,
        choices: &RunChoices,
        line: Option<hbs_schema::language::LocalizedText>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        self.review_for_rerun = true;
        let profile = request.profile_chain.first().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label(
                    "Previous run has no DUT profile",
                    "마지막 실행의 DUT 프로필 없음",
                )
            }))
        })?;
        let context = self.context.read(cx).snapshot();
        if let hbs_runs::RunTarget::Bench { .. } = request.target {
            let current = authorized_target(self.station.read(cx), &context)?;
            if current != request.target || context.dut.as_ref() != Some(&profile.path) {
                return Err(error(crate::words(|lang| {
                    lang.label(
                        "Bench session or DUT changed since the last run",
                        "다시 실행할 벤치 세션 또는 DUT가 달라짐",
                    )
                })));
            }
        } else if rerun_differs(hbs_ui::UiLanguage::English, request, &context).is_some() {
            // The workspace's DUT and target are the person's choice: a rerun does not change
            // them in silence (design 1, principle 7; FR-UXB-28). It says which they were.
            return Err(error(crate::words(|lang| {
                rerun_differs(lang, request, &context).unwrap_or_default()
            })));
        }
        // The last run's files, images and speed again (FX-START); the launch is a rerun, which
        // asks the person right before its start request when that start is on the bench
        // (judgment J133, J149), whatever the last run's target was.
        let mut files = vec![request.file.path.clone()];
        files.extend(choices.more.iter().map(|more| more.file.path.clone()));
        // A suite's run again is its suite's (ADR 0058): read again, its entries the files.
        let suite = choices.suite.as_ref().map(|suite| {
            Arc::new(SuiteLaunch {
                path: suite.file.path.clone(),
                files: files.clone(),
                scope: None,
            })
        });
        let extras = Extras {
            images: choices.images.clone(),
            real_time: choices.real_time,
            rerun: true,
            suite,
            direct: false,
            rerun_line: line,
        };
        self.prepare(
            files,
            request.scope.clone(),
            self.last_mode,
            extras,
            true,
            cx,
        )
    }
    /// The last run of several DUT profiles again, each profile with its own tests (package
    /// UXR-FIN2, `ux.md` 7 「실패한 것만 다시 실행」): `runs` are the profiles in their order, each
    /// with the scope of its run; a profile with nothing to run again is not among them. It is a
    /// series as the run settings start one, a simulation's only (a bench run takes one DUT
    /// profile): with the workspace's target or the last run's on the bench nothing starts.
    pub fn rerun_series(
        &mut self,
        request: &RunRequest,
        choices: &RunChoices,
        runs: Vec<(Arc<Path>, RunScope)>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        let context = self.context.read(cx).snapshot();
        if matches!(request.target, hbs_runs::RunTarget::Bench { .. })
            || context.target == Some(Target::Bench)
        {
            return Err(error(crate::words(|lang| {
                lang.label(
                    "a bench run takes one DUT profile",
                    "벤치 실행은 DUT 프로필 하나로 돈다",
                )
            })));
        }
        // No target is chosen for the person (principle 7).
        if context.target.is_none() {
            return Err(error(crate::words(|lang| {
                lang.label("no target selected", "대상을 고르지 않음")
            })));
        }
        if runs.is_empty() || choices.suite.is_some() {
            return Err(error(crate::words(|lang| {
                lang.label("no test to run again", "다시 돌릴 테스트 없음")
            })));
        }
        self.review_for_rerun = true;
        let mut files = vec![request.file.path.clone()];
        files.extend(choices.more.iter().map(|more| more.file.path.clone()));
        let extras = Extras {
            images: choices.images.clone(),
            real_time: choices.real_time,
            rerun: true,
            suite: None,
            direct: false,
            rerun_line: None,
        };
        let (profiles, scopes): (Vec<Arc<Path>>, Vec<RunScope>) = runs.into_iter().unzip();
        let shown: Arc<[Arc<Path>]> = profiles.iter().cloned().collect();
        self.runs
            .update(cx, |runs, cx| runs.begin_series(shown, cx));
        self.series = Some(Series {
            profiles,
            next: 0,
            files,
            scopes,
            restore: context.dut.clone(),
            mode: None,
            extras,
        });
        self.series_run(cx)
    }
    fn id(&self, path: &Path, cx: &Context<Self>) -> Option<DocumentId> {
        let docs = self.documents.read(cx);
        docs.ids()
            .into_iter()
            .find(|id| docs.snapshot(*id).is_some_and(|s| s.path.as_ref() == path))
    }
    fn advance(&mut self, wait_stale: bool, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        let Some(p) = &self.pending else {
            return Ok(());
        };
        if self.review.is_some()
            || self.confirming.is_some()
            || p.request.is_some()
            || p.resolving.is_some()
            || p.suite_reading.is_some()
            || !p.saving.is_empty()
        {
            return Ok(());
        }
        let documents = p.documents.clone();
        let saved = p.saved;
        let scope = p.scope.clone();
        let extras = p.extras.clone();
        // Every file of the run (FX-START): its inputs, the unsaved ones saved first (EXE-8).
        let mut readies: Vec<Arc<RunInputs>> = Vec::new();
        let mut unsaved: Vec<Arc<Path>> = Vec::new();
        for &doc in &documents {
            match self.analysis.read(cx).run_inputs(doc) {
                RunInputsState::Unavailable(RunInputsReason::Stale) if wait_stale || saved => {
                    self.set_work(WorkStep::Analysis, cx);
                    return Ok(());
                }
                RunInputsState::Unavailable(RunInputsReason::Unsaved(paths)) if !saved => {
                    for path in paths.iter() {
                        if !unsaved.contains(path) {
                            unsaved.push(path.clone());
                        }
                    }
                }
                RunInputsState::Unavailable(r) => {
                    let words =
                        |show: &Placed<'_>| crate::words(|lang| reason_with_paths(lang, &r, show));
                    return Err(error(self.fail_placed(words, cx)));
                }
                RunInputsState::Ready(ready) => {
                    // Project and context changes can precede Analysis's delivery of their events.
                    if !self.current_inputs(doc, &ready, cx) {
                        self.set_work(WorkStep::Analysis, cx);
                        return Ok(());
                    }
                    readies.push(ready);
                }
            }
        }
        // A run suite reads the saved bytes of its file and its scope file (ADR 0058): open ones
        // with unsaved edits are saved first, as the run's other inputs are.
        if let Some(suite) = &extras.suite
            && !saved
        {
            for path in std::iter::once(&suite.path).chain(suite.scope.iter()) {
                let dirty = self
                    .id(path, cx)
                    .and_then(|id| self.documents.read(cx).snapshot(id))
                    .is_some_and(|d| d.dirty);
                if dirty && !unsaved.contains(path) {
                    unsaved.push(path.clone());
                }
            }
        }
        match unsaved.is_empty() {
            // Judgment C4 (contract 59, 4.4; J89): a run an AI operation starts saves nothing for
            // the person. Any input of the run with unsaved edits leaves it unavailable, each
            // input named by its place in the open project; a person's start saves them first.
            // A direct start (contract change UXR-C2) saves nothing either: no key saves in
            // silence. Its judgment opened the run settings for unsaved inputs; inputs that
            // became unsaved since leave it unavailable, each named by its path.
            false if extras.direct && self.operation.is_none() => {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let model = crate::model_language(lang);
                        let places = unsaved
                            .iter()
                            .map(|path| show(path, model))
                            .collect::<Vec<_>>()
                            .join(", ");
                        hbs_ui::ui_format!(
                            lang,
                            "Unsaved edits {places}",
                            "저장 안 된 편집 {places}"
                        )
                    })
                };
                Err(error(self.fail_placed(words, cx)))
            }
            false if self.operation.is_some() => {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let model = crate::model_language(lang);
                        let places = unsaved
                            .iter()
                            .map(|path| show(path, model))
                            .collect::<Vec<_>>()
                            .join(", ");
                        hbs_ui::ui_format!(
                            lang,
                            "Unsaved edits {places}",
                            "저장 안 된 편집 {places}"
                        )
                    })
                };
                Err(error(self.operation_unavailable_placed(words, cx)))
            }
            false => {
                let mut saving = HashMap::new();
                for path in unsaved.iter() {
                    let Some(id) = self.id(path, cx) else {
                        let words = |show: &Placed<'_>| {
                            crate::words(|lang| {
                                hbs_ui::ui_format!(
                                    lang,
                                    "Document to save closed · {}",
                                    "저장할 문서가 닫힘 · {}",
                                    show(path, crate::model_language(lang))
                                )
                            })
                        };
                        return Err(error(self.fail_placed(words, cx)));
                    };
                    if saving.contains_key(&id) {
                        continue;
                    }
                    match self.documents.update(cx, |d, cx| d.save(id, cx)) {
                        Ok(revision) => {
                            saving.insert(id, revision);
                        }
                        Err(e) => {
                            let words = |show: &Placed<'_>| {
                                crate::words(|lang| {
                                    let model = crate::model_language(lang);
                                    format!(
                                        "{} · {}",
                                        show(path, model),
                                        hbs_workspace::document_words::save_cause_system_text_with_paths(
                                            model,
                                            &e,
                                            &|p| show(p, model)
                                        )
                                    )
                                })
                            };
                            return Err(error(self.fail_placed(words, cx)));
                        }
                    }
                }
                if saving.is_empty() {
                    let r = error(crate::words(|lang| {
                        lang.label("No inputs to save", "저장할 입력 목록이 비어 있음")
                    }));
                    self.fail(crate::words(|lang| r.text(lang)), cx);
                    return Err(r);
                }
                if let Some(p) = &mut self.pending {
                    p.saved = true;
                    p.saving = saving;
                }
                self.set_work(WorkStep::Saving, cx);
                Ok(())
            }
            true => {
                let (Some(&id), Some(ready)) = (documents.first(), readies.first().cloned()) else {
                    let r = error(crate::words(|lang| {
                        lang.label("no test file chosen", "고른 테스트 파일 없음")
                    }));
                    self.fail(crate::words(|lang| r.text(lang)), cx);
                    return Err(r);
                };
                // A direct start whose target, profile or bench moved while it was prepared ends
                // here, before the checks of its breakpoints (fix round 2).
                if let Some(why) = self.direct_moved(None, None, cx) {
                    self.fail(why.clone(), cx);
                    return Err(RunPanelError::Unavailable(why));
                }
                let Some(p) = &self.pending else {
                    return Ok(());
                };
                let mode = p.mode;
                let resolved = p.resolved.clone();
                if mode.is_some() {
                    if let Some(r) = &resolved {
                        if r.basis.saved.key != ready.key || !r.current(self.documents.read(cx)) {
                            self.fail(
                                crate::words(|lang| {
                                    lang.label(
                                        "Breakpoints or run inputs changed",
                                        "중단점 또는 실행 입력이 바뀜",
                                    )
                                }),
                                cx,
                            );
                            return Err(error(crate::words(|lang| {
                                lang.label(
                                    "Breakpoints or run inputs changed",
                                    "중단점 또는 실행 입력이 바뀜",
                                )
                            })));
                        }
                    } else {
                        let Some(analysis) = self.analysis.read(cx).snapshot(id) else {
                            self.fail(
                                crate::words(|lang| {
                                    lang.label("no runnable analysis", "실행 가능한 분석 없음")
                                }),
                                cx,
                            );
                            return Err(error(crate::words(|lang| {
                                lang.label("no runnable analysis", "실행 가능한 분석 없음")
                            })));
                        };
                        let basis = Arc::new(hbs_workspace::BreakpointBasis {
                            analysis,
                            saved: ready.clone(),
                            selection: debug_selection(&scope),
                        });
                        let marks = basis.capture(self.documents.read(cx));
                        let ticket = Arc::new(());
                        if let Some(p) = &mut self.pending {
                            p.resolving = Some(ticket.clone());
                            p.mode = mode;
                        }
                        self.set_work(WorkStep::Analysis, cx);
                        let task = cx.background_spawn(async move { basis.resolve(marks) });
                        cx.spawn(async move |this, cx| {
                            let result = task.await;
                            let _ = this.update(cx, |this, cx| {
                                let Some(p) = this.pending.as_mut().filter(|p| {
                                    p.resolving
                                        .as_ref()
                                        .is_some_and(|t| Arc::ptr_eq(t, &ticket))
                                }) else {
                                    return;
                                };
                                p.resolving = None;
                                match result {
                                    Ok(resolved) => {
                                        let lost = resolved.lost;
                                        p.resolved = Some(Arc::new(resolved));
                                        if lost > 0 {
                                            cx.emit(LaunchEvent::Notice(lost_breakpoints(lost)));
                                        }
                                        let _ = this.advance(true, cx);
                                    }
                                    Err(e) => this.fail(
                                        crate::words(|lang| {
                                            e.message_in(crate::model_language(lang))
                                        }),
                                        cx,
                                    ),
                                }
                            });
                        })
                        .detach();
                        return Ok(());
                    }
                }
                // A run suite's file and scope are read now, after every save (ADR 0058).
                let suite_read = match &extras.suite {
                    Some(suite) => match p.suite_read.clone() {
                        Some(read) => Some(read),
                        None => {
                            self.read_suite(suite.path.clone(), cx);
                            return Ok(());
                        }
                    },
                    None => None,
                };
                let context = self.context.read(cx).snapshot();
                let target = match authorized_target(self.station.read(cx), &context) {
                    Ok(t) => t,
                    Err(e) => {
                        self.fail(crate::words(|lang| e.text(lang)), cx);
                        return Err(e);
                    }
                };
                let made =
                    make_request(&readies, scope, &extras).and_then(|made| match &suite_read {
                        Some(read) => with_suite(made, read, &readies, &extras),
                        None => Ok(made),
                    });
                let (mut request, mut choices) = match made {
                    Ok(made) => made,
                    Err(e) => {
                        self.fail(crate::words(|lang| e.text(lang)), cx);
                        return Err(e);
                    }
                };
                // An AI operation's start says who started it (contract 59, 8).
                if let Some(start) = &self.operation {
                    choices.started_by = start.who.started_by;
                }
                // A direct start whose target, profile, bench or inputs moved while it was
                // prepared ends here with no request (fix round 2): it is never a bench run.
                let keys = readies.iter().map(|ready| ready.key).collect();
                if let Some(why) = self.direct_moved(Some(&target), Some(keys), cx) {
                    self.fail(why.clone(), cx);
                    return Err(RunPanelError::Unavailable(why));
                }
                // An AI operation runs only on its own target (contract 59, 4.3): the person may
                // have changed it while the start waited; a bench run never starts without the
                // person's arming or bench run confirmation of that operation.
                if let Some(why) = self.wrong_target(&target) {
                    self.operation_unavailable(why.clone(), cx);
                    return Err(RunPanelError::Unavailable(why));
                }
                request.target = target;
                if let Some(review) = self
                    .runs
                    .update(cx, |r, _| r.run_review(&request, mode.is_some()))
                {
                    self.review = Some(crate::review::Prompt::new(review));
                    self.set_work(WorkStep::Review, cx);
                    if self.operation.is_some() {
                        cx.emit(crate::OperationStep::Review);
                    }
                    return Ok(());
                }
                if let Some(start) = &self.operation {
                    choices.selected_file = Some(Arc::from(start.selected.path()));
                }
                let bench_run = matches!(request.target, hbs_runs::RunTarget::Bench { .. });
                // Judgment J133 (`hbs_view_run.md` KEY-C 1): a person's rerun whose start is on
                // the bench opens the bench rerun confirmation right before its start request,
                // whatever way it came (button, palette, key). The target is the one computed
                // just above for this start, not the last run's (J149): a target changed to the
                // bench while the rerun was prepared asks too. Nothing goes to the engine before
                // [시작].
                if bench_run && extras.rerun && self.operation.is_none() {
                    let shown =
                        crate::BenchRerun::of(&request, mode.is_some(), extras.rerun_line.clone());
                    self.confirming = Some(BenchRerunWait {
                        request,
                        choices,
                        mode,
                        resolved,
                    });
                    self.work = None;
                    cx.emit(LaunchEvent::ConfirmBenchRerun(shown));
                    return Ok(());
                }
                if bench_run || self.station.read(cx).snapshot().session == SessionState::Ready {
                    return self.start_now(request, choices, mode, resolved, cx);
                }
                match self.station.update(cx, |s, cx| s.start_session(cx)) {
                    Ok(()) => {
                        self.owns_session = true;
                        self.generation = Some(self.station.read(cx).snapshot().generation);
                        if let Some(p) = &mut self.pending {
                            let keys = readies.iter().map(|ready| ready.key).collect();
                            p.request = Some((keys, request, choices));
                        }
                        self.set_work(WorkStep::Session, cx);
                        Ok(())
                    }
                    Err(e) => {
                        let screen = crate::words(|lang| e.message_in(crate::model_language(lang)));
                        let root = self.operation_root();
                        let operation = crate::words(|lang| {
                            let model = crate::model_language(lang);
                            e.message_with_paths(model, &|path| {
                                crate::engine_place(
                                    model,
                                    root.as_deref(),
                                    crate::station_engine(&e),
                                    path,
                                    crate::RUN_INPUT,
                                )
                            })
                        });
                        Err(error(self.fail_with(screen, operation, cx)))
                    }
                }
            }
        }
    }
    /// Reads the run suite at `path` on the background executor for the pending run (ADR 0058);
    /// the run goes on when the read comes, or fails with its words.
    fn read_suite(&mut self, path: Arc<Path>, cx: &mut Context<Self>) {
        let ticket = Arc::new(());
        if let Some(p) = &mut self.pending {
            p.suite_reading = Some(ticket.clone());
        }
        self.set_work(WorkStep::Inputs, cx);
        let task = cx.background_spawn(async move { hbs_workspace::read_suite(&path) });
        cx.spawn(async move |this, cx| {
            let read = task.await;
            let _ = this.update(cx, |this, cx| {
                let Some(p) = this.pending.as_mut().filter(|p| {
                    p.suite_reading
                        .as_ref()
                        .is_some_and(|t| Arc::ptr_eq(t, &ticket))
                }) else {
                    return;
                };
                p.suite_reading = None;
                match read {
                    Ok(read) => {
                        p.suite_read = Some(Arc::new(read));
                        let _ = this.advance(true, cx);
                    }
                    Err(words) => this.fail(words, cx),
                }
            });
        })
        .detach();
    }
    /// Starts the prepared run on the session that is ready now (a bench run's session is the
    /// bench's): `Runs::start_with`, the one start request of a launch.
    fn start_now(
        &mut self,
        request: RunRequest,
        choices: RunChoices,
        mode: Option<bool>,
        resolved: Option<Arc<hbs_workspace::RunBreakpoints>>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        // The last look of a direct start right before its request (fix round 2).
        if let Some(why) = self.direct_moved(Some(&request.target), None, cx) {
            self.fail(why.clone(), cx);
            return Err(RunPanelError::Unavailable(why));
        }
        self.direct = None;
        let bench_run = matches!(request.target, hbs_runs::RunTarget::Bench { .. });
        let Some((generation, control)) = self.station.read(cx).ready_control() else {
            let e = error(crate::words(|lang| {
                lang.label("No open bench control channel", "열린 벤치 제어 통로 없음")
            }));
            self.fail(crate::words(|lang| e.text(lang)), cx);
            return Err(e);
        };
        // The session of the series' first run stays the session of its next ones.
        self.owns_session |= !bench_run;
        self.generation = Some(generation);
        self.pending = None;
        let debug = match (mode, &resolved) {
            (Some(pause), Some(r)) => Some((r.steps.to_vec(), pause)),
            _ => None,
        };
        // The station's next run monitor number now: the run's own monitor has it or a later one,
        // and a monitor of its engine session and id the station holds now is an earlier run's
        // (MON-FIX2).
        let session = StartSession {
            generation,
            monitor_from: self.station.read(cx).snapshot().next_run_monitor(),
        };
        let result = self.runs.update(cx, |s, cx| {
            s.start_with(session, control, request, choices, debug, cx)
        });
        match result {
            Ok(id) => {
                self.running = Some(id);
                self.begin_live(id, resolved, cx);
                self.last_mode = mode;
                self.work = None;
                self.operation_started(id, cx);
                cx.emit(LaunchEvent::Started);
                Ok(())
            }
            Err(e) => {
                let e = error(crate::words(|lang| {
                    e.reason_in(crate::model_language(lang))
                }));
                self.fail(crate::words(|lang| e.text(lang)), cx);
                Err(e)
            }
        }
    }

    /// The person answered the bench rerun confirmation (judgment J133, `hbs_view_run.md`
    /// KEY-C 2): [취소] or Escape (`start` false) starts nothing and the launch is idle again;
    /// [시작] checks again that the bench session, its arming and the DUT profile are still
    /// those of the start the window showed, and only then sends the one start request. Nothing
    /// when no rerun waits.
    pub(super) fn answer_bench_rerun(&mut self, start: bool, cx: &mut Context<Self>) {
        let Some(wait) = self.confirming.take() else {
            return;
        };
        if !start {
            self.pending = None;
            self.work = None;
            cx.emit(LaunchEvent::Idle);
            return;
        }
        let context = self.context.read(cx).snapshot();
        let target = match authorized_target(self.station.read(cx), &context) {
            Ok(target) => target,
            Err(e) => {
                self.fail(crate::words(|lang| e.text(lang)), cx);
                return;
            }
        };
        let profile = wait.request.profile_chain.first().map(|p| p.path.clone());
        if target != wait.request.target || context.dut != profile {
            self.fail(
                crate::words(|lang| {
                    lang.label(
                        "Bench session or DUT changed while the confirmation waited",
                        "확인을 기다리는 사이 벤치 세션 또는 DUT가 달라짐",
                    )
                }),
                cx,
            );
            return;
        }
        let _started = self.start_now(wait.request, wait.choices, wait.mode, wait.resolved, cx);
    }

    fn current_inputs(&self, id: DocumentId, ready: &RunInputs, cx: &Context<Self>) -> bool {
        let context = self.context.read(cx).snapshot();
        ready.key.inputs == self.project.read(cx).inputs()
            && ready.key.context == context.generation
            && context.dut.as_ref() == Some(&ready.dut)
            && self.documents.read(cx).snapshot(id).is_some_and(|doc| {
                doc.revision == ready.key.revision && !doc.dirty && doc.path == ready.test.path
            })
    }
    fn doc_event(&mut self, _: Entity<Documents>, event: &DocumentEvent, cx: &mut Context<Self>) {
        match event {
            DocumentEvent::Opened { request, id }
                if self
                    .opening
                    .as_ref()
                    .is_some_and(|o| o.waiting.iter().any(|(r, _)| r == request)) =>
            {
                let Some(opening) = &mut self.opening else {
                    return;
                };
                // The document answers the chosen file its request opened, whatever spelling of
                // the path its tab has (`Documents::open` answers an open tab of the file).
                if let Some(at) = opening.waiting.iter().position(|(r, _)| r == request) {
                    let (_, chosen) = opening.waiting.remove(at);
                    opening.opened.push((chosen, *id));
                }
                if opening.waiting.is_empty()
                    && let Some(opening) = self.opening.take()
                {
                    // A refusal of `pend` was said by it (`fail`).
                    let _refused = self.pend(opening, true, cx);
                }
            }
            DocumentEvent::OpenFailed {
                request,
                path,
                error,
            } if self
                .opening
                .as_ref()
                .is_some_and(|o| o.waiting.iter().any(|(r, _)| r == request)) =>
            {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let model = crate::model_language(lang);
                        format!(
                            "{} · {}",
                            show(path, model),
                            hbs_workspace::document_words::open_error_system_text_in(model, error)
                        )
                    })
                };
                self.fail_placed(words, cx);
            }
            DocumentEvent::Saved { id, revision }
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.saving.get(id) == Some(revision)) =>
            {
                if let Some(p) = &mut self.pending {
                    p.saving.remove(id);
                }
                let _ = self.advance(true, cx);
            }
            DocumentEvent::SaveFailed {
                id,
                revision,
                error,
            } if self
                .pending
                .as_ref()
                .is_some_and(|p| p.saving.get(id) == Some(revision)) =>
            {
                let words = |show: &Placed<'_>| {
                    crate::words(|lang| {
                        let model = crate::model_language(lang);
                        hbs_ui::ui_format!(
                            lang,
                            "Could not save · {}",
                            "저장하지 못함 · {}",
                            hbs_workspace::document_words::save_cause_system_text_with_paths(
                                model,
                                error,
                                &|p| show(p, model)
                            )
                        )
                    })
                };
                self.fail_placed(words, cx);
            }
            DocumentEvent::Closed { id }
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.documents.contains(id) || p.saving.contains_key(id)) =>
            {
                self.fail(
                    crate::words(|lang| lang.label("Input document closed", "입력 문서가 닫힘")),
                    cx,
                )
            }
            _ => {}
        }
    }
    fn analysis_event(
        &mut self,
        _: Entity<Analysis>,
        event: &AnalysisEvent,
        cx: &mut Context<Self>,
    ) {
        if let AnalysisEvent::Updated { id, .. } | AnalysisEvent::UnsavedInputs { id, .. } = event
            && self
                .pending
                .as_ref()
                .is_some_and(|p| p.documents.contains(id))
        {
            let _ = self.advance(true, cx);
        }
    }
    fn station_event(&mut self, _: Entity<Station>, e: &StationEvent, cx: &mut Context<Self>) {
        match e {
            StationEvent::SessionReady {
                generation,
                control,
            } if self.generation == Some(*generation) => {
                let Some(p) = self.pending.take() else {
                    return;
                };
                let Some((keys, request, choices)) = p.request else {
                    self.fail(
                        crate::words(|lang| {
                            lang.label("No prepared run inputs", "준비한 실행 입력 없음")
                        }),
                        cx,
                    );
                    return;
                };
                // A direct start whose target, profile or bench moved while its session started
                // ends with no request, in its own words (fix round 2).
                if let Some(why) = self.direct_moved(Some(&request.target), None, cx) {
                    self.fail(why, cx);
                    return;
                }
                // Each file's inputs are still those the request names (FX-START).
                let digests = std::iter::once(&request.input_digest)
                    .chain(choices.more.iter().map(|more| &more.input_digest));
                let unchanged = p.documents.len() == keys.len()
                    && p.documents.iter().zip(&keys).zip(digests).all(|((doc, key), digest)| {
                        matches!(self.analysis.read(cx).run_inputs(*doc), RunInputsState::Ready(now)
                            if now.key == *key && now.digest == *digest
                                && self.current_inputs(*doc, &now, cx))
                    });
                if !unchanged {
                    // A direct start says it in its own words (`ux.md` 7 「준비 중의 바뀜」,
                    // package UXR-FIN2): the inputs moved while its session started.
                    let why = if self.direct.is_some() {
                        direct_ended("run inputs changed", "실행 입력이 바뀜")
                    } else {
                        crate::words(|lang| lang.label("Run inputs changed", "실행 입력이 바뀜"))
                    };
                    self.fail(why, cx);
                    return;
                }
                let still_same = p.resolved.as_ref().map_or(p.mode.is_none(), |r| {
                    keys.first() == Some(&r.basis.saved.key) && r.current(self.documents.read(cx))
                });
                if !still_same
                    || authorized_target(self.station.read(cx), &self.context.read(cx).snapshot())
                        != Ok(request.target.clone())
                {
                    self.fail(
                        crate::words(|lang| {
                            lang.label(
                                "Breakpoints or run target changed",
                                "중단점 또는 실행 대상이 바뀜",
                            )
                        }),
                        cx,
                    );
                    return;
                }
                let debug = match (p.mode, &p.resolved) {
                    (Some(pause), Some(r)) => Some((r.steps.to_vec(), pause)),
                    _ => None,
                };
                let session = StartSession {
                    generation: *generation,
                    monitor_from: self.station.read(cx).snapshot().next_run_monitor(),
                };
                match self.runs.update(cx, |s, cx| {
                    s.start_with(session, control.clone(), request, choices, debug, cx)
                }) {
                    Ok(id) => {
                        self.running = Some(id);
                        self.begin_live(id, p.resolved, cx);
                        self.last_mode = p.mode;
                        self.work = None;
                        self.operation_started(id, cx);
                        cx.emit(LaunchEvent::Started);
                    }
                    Err(e) => self.fail(
                        crate::words(|lang| e.message_in(crate::model_language(lang))),
                        cx,
                    ),
                }
            }
            StationEvent::Control { generation, event } if self.generation == Some(*generation) => {
                if let Err(e) = self
                    .runs
                    .update(cx, |r, cx| r.receive(*generation, event, cx))
                {
                    cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                        e.message_in(crate::model_language(lang))
                    })));
                }
            }
            StationEvent::Changed(s)
                if self.generation == Some(s.generation) && self.pending.is_some() =>
            {
                match &s.session {
                    SessionState::Ended(SessionEnd::Unavailable(reason)) => {
                        let screen =
                            crate::words(|lang| reason.message_in(crate::model_language(lang)));
                        let root = self.operation_root();
                        let operation = crate::words(|lang| {
                            let model = crate::model_language(lang);
                            reason.message_with_paths(model, &|path| {
                                crate::engine_place(
                                    model,
                                    root.as_deref(),
                                    reason.path(),
                                    path,
                                    crate::RUN_INPUT,
                                )
                            })
                        });
                        self.fail_with(screen, operation, cx);
                    }
                    SessionState::Ended(end) => self.fail(
                        crate::words(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Engine ended · {}",
                                "엔진 종료 · {}",
                                end.message_in(crate::model_language(lang))
                            )
                        }),
                        cx,
                    ),
                    SessionState::ControlEnded(reason) => self.fail_engine(
                        |lang, places| {
                            hbs_ui::ui_format!(
                                lang,
                                "Control channel ended · {}",
                                "제어 통로 끝남 · {}",
                                reason.detail_with(crate::model_language(lang), places)
                            )
                        },
                        cx,
                    ),
                    _ => {}
                }
            }
            StationEvent::ClientError { generation, error }
                if self.generation == Some(*generation) =>
            {
                if self.pending.is_some() {
                    self.fail_engine(
                        |lang, places| error.detail_with(crate::model_language(lang), places),
                        cx,
                    );
                } else {
                    cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                        error.detail_in(crate::model_language(lang))
                    })));
                }
            }
            _ => {}
        }
    }
    fn begin_live(
        &mut self,
        id: hbs_runs::RunId,
        resolved: Option<Arc<hbs_workspace::RunBreakpoints>>,
        cx: &mut Context<Self>,
    ) {
        self.live = resolved.map(|accepted| LiveMarks {
            run: id,
            accepted,
            busy: false,
            changed: false,
            started: false,
        });
        // Until the start is accepted the marks in participating files remain pending.
        if let Some(l) = &self.live {
            let pending = Arc::new(hbs_workspace::RunBreakpoints {
                sources: Default::default(),
                steps: Vec::new(),
                basis: l.accepted.basis.clone(),
                kept: l.accepted.kept,
                lost: l.accepted.lost,
            });
            self.documents
                .update(cx, |d, cx| d.set_live_breakpoints(Some(pending), cx));
        }
    }
    fn breakpoint_event(
        &mut self,
        _: Entity<Documents>,
        change: &hbs_workspace::BreakpointChange,
        cx: &mut Context<Self>,
    ) {
        if let Some(l) = &mut self.live
            && l.accepted
                .basis
                .participates(self.documents.read(cx), change.document)
        {
            l.changed = true;
            self.replace_live(cx);
        }
    }
    /// The kept breakpoints changed (package UXR-W3M): a kept one of a closed input file is
    /// part of the run's set, so the set is sent again as after F9.
    fn kept_event(
        &mut self,
        _: Entity<Documents>,
        _: &hbs_workspace::KeptBreakpointsChanged,
        cx: &mut Context<Self>,
    ) {
        if let Some(l) = &mut self.live {
            l.changed = true;
            self.replace_live(cx);
        }
    }
    fn replace_live(&mut self, cx: &mut Context<Self>) {
        let Some(l) = &mut self.live else { return };
        if l.busy || !l.changed || !l.started {
            return;
        }
        let run = l.run;
        let Some(token) = self
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .filter(|r| r.id == run && r.phase != Phase::Ended)
            .and_then(|r| r.debug.as_ref())
            .map(|d| d.token)
        else {
            return;
        };
        l.busy = true;
        l.changed = false;
        let basis = l.accepted.basis.clone();
        let capture = basis.capture(self.documents.read(cx));
        let work = cx.background_spawn(async move { basis.resolve(capture) });
        cx.spawn(async move |this, cx| {
            let resolved = work.await;
            let dispatch = this.update(cx, |owner, cx| {
                if owner.live.as_ref().is_none_or(|s| s.run != run) {
                    return None;
                }
                let set = match resolved {
                    // The engine holds these very steps already (a document of the run opened
                    // and took its kept breakpoints, package UXR-W3M): the new set is the one it
                    // accepted, and no request is sent.
                    Ok(r)
                        if r.current(owner.documents.read(cx))
                            && owner
                                .live
                                .as_ref()
                                .is_some_and(|l| l.accepted.steps == r.steps) =>
                    {
                        owner.finish_marks(run, Some(Arc::new(r)), cx);
                        return None;
                    }
                    Ok(r) if r.current(owner.documents.read(cx)) => Arc::new(r),
                    Ok(_) => {
                        owner.finish_marks(run, None, cx);
                        return None;
                    }
                    Err(e) => {
                        cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                            e.message_in(crate::model_language(lang))
                        })));
                        owner.finish_marks(run, None, cx);
                        return None;
                    }
                };
                let ack = owner.runs.update(cx, |r, cx| {
                    r.request_debug_control(
                        run,
                        token,
                        hbs_runs::DebugOperation::ReplaceBreakpoints,
                        Some(set.steps.clone()),
                        cx,
                    )
                });
                match ack {
                    Ok(task) => Some((set, task)),
                    Err(e) => {
                        cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                            e.message_in(crate::model_language(lang))
                        })));
                        owner.finish_marks(run, None, cx);
                        None
                    }
                }
            });
            if let Ok(Some((set, task))) = dispatch {
                let reply = task.await;
                let _ = this.update(cx, |owner, cx| {
                    if owner.live.as_ref().is_none_or(|s| s.run != run) {
                        return;
                    }
                    let accepted = match reply {
                        Ok(()) => Some(set),
                        Err(e) => {
                            cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                                e.message_in(crate::model_language(lang))
                            })));
                            None
                        }
                    };
                    owner.finish_marks(run, accepted, cx);
                });
            }
        })
        .detach();
    }
    fn finish_marks(
        &mut self,
        run: hbs_runs::RunId,
        accepted: Option<Arc<hbs_workspace::RunBreakpoints>>,
        cx: &mut Context<Self>,
    ) {
        if let Some(l) = &mut self.live
            && l.run == run
        {
            l.busy = false;
            if let Some(set) = accepted {
                l.accepted = set.clone();
                self.documents
                    .update(cx, |d, cx| d.set_live_breakpoints(Some(set), cx));
            }
            self.replace_live(cx);
        }
    }
    fn runs_event(&mut self, _: Entity<Runs>, e: &RunsEvent, cx: &mut Context<Self>) {
        if let RunsEvent::Changed(s) = e {
            if let Some((id, _)) = &self.starting_file
                && s.current.as_ref().is_some_and(|run| {
                    run.id == *id && (run.engine_run.is_some() || run.phase == Phase::Ended)
                })
            {
                self.starting_file = None;
            }
            if let Some(l) = &mut self.live
                && let Some(r) = s.current.as_ref().filter(|r| r.id == l.run)
            {
                if r.phase == Phase::Ended {
                    self.live = None;
                    self.documents
                        .update(cx, |d, cx| d.set_live_breakpoints(None, cx));
                } else if !l.started && r.debug.is_some() {
                    l.started = true;
                    let accepted = l.accepted.clone();
                    self.documents
                        .update(cx, |d, cx| d.set_live_breakpoints(Some(accepted), cx));
                    self.replace_live(cx);
                }
            }
            let step = s
                .current
                .as_ref()
                .filter(|r| r.phase != Phase::Ended)
                .and_then(|r| r.debug.as_ref())
                .and_then(|d| d.step.as_ref());
            self.documents
                .update(cx, |docs, cx| docs.set_live_step(step, cx));
        }
        if let RunsEvent::Changed(s) = e
            && let Some(ended) = s
                .current
                .as_ref()
                .filter(|r| Some(r.id) == self.running && r.phase == Phase::Ended)
        {
            self.running = None;
            // A series of DUT profiles goes on with its next profile in the same session,
            // unless the person stopped this run: then the others do not run (FX-START, the
            // command line's rule for a person's signal, `hbs_cli.md` 20.7.1 item 7).
            let stopped = ended
                .outcome
                .as_ref()
                .is_some_and(|o| o.cause == EndCause::Stopped);
            let more = self.series.as_mut().map(|series| {
                series.next += 1;
                (series.next < series.profiles.len(), series.restore.clone())
            });
            match more {
                Some((true, _)) if !stopped => {
                    let _ = self.series_run(cx);
                    return;
                }
                Some((_, first)) => {
                    self.series = None;
                    if stopped {
                        self.runs.update(cx, |runs, cx| {
                            runs.stop_series(
                                crate::words(|lang| {
                                    hbs_schema::language::StatusWord::Stopped
                                        .label_with(lang.labels())
                                }),
                                cx,
                            )
                        });
                    }
                    self.choose_profile(first, cx);
                }
                None => {}
            }
        }
        if self.generation.is_some()
            && self.pending.is_none()
            && self.opening.is_none()
            && self.series.is_none()
            && self.running.is_none()
            && let RunsEvent::Changed(s) = e
            && s.current.as_ref().is_some_and(|r| r.phase == Phase::Ended)
        {
            self.generation = None;
            if std::mem::take(&mut self.owns_session)
                && matches!(
                    self.station.read(cx).snapshot().session,
                    SessionState::Ready | SessionState::Starting
                )
                && let Err(e) = self.station.update(cx, |s, cx| s.end_session(cx))
            {
                cx.emit(LaunchEvent::Failed(crate::words(|lang| {
                    e.message_in(crate::model_language(lang))
                })));
            }
            cx.emit(LaunchEvent::Idle);
        }
    }
}
fn file(input: &AnalysisInput) -> RunInputFile {
    RunInputFile {
        path: input.path.clone(),
        digest: input.digest.clone(),
    }
}
/// The request of a run of the files whose inputs are `readies`, in order (FX-START): the first
/// is the request's file and its run input digest the request's; each other file goes with its
/// own (the engine checks each, `test_inputs`). The inputs are every file's, each once. The
/// files of one run share their DUT profile chain and record folder, which the workspace gives
/// each from the same choice; files that do not are no run.
fn make_request(
    readies: &[Arc<RunInputs>],
    scope: RunScope,
    extras: &Extras,
) -> Result<(RunRequest, RunChoices), RunPanelError> {
    let Some(first) = readies.first() else {
        return Err(error(crate::words(|lang| {
            lang.label("no test file chosen", "고른 테스트 파일 없음")
        })));
    };
    if readies
        .iter()
        .any(|other| other.profile_chain != first.profile_chain || other.out != first.out)
    {
        return Err(error(crate::words(|lang| {
            lang.label(
                "The chosen files have different run inputs of the DUT profile",
                "고른 파일들의 DUT 프로필 실행 입력이 다름",
            )
        })));
    }
    let mut inputs: Vec<RunInputFile> = Vec::new();
    for ready in readies {
        for input in ready.files.iter().map(file) {
            if !inputs.contains(&input) {
                inputs.push(input);
            }
        }
    }
    let request = RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: file(&first.test),
        scope,
        profile_chain: first.profile_chain.iter().map(file).collect(),
        inputs: inputs.into(),
        input_digest: first.digest.clone(),
        out: first.out.clone(),
    };
    let choices = RunChoices {
        selected_file: None,
        more: readies[1..]
            .iter()
            .map(|ready| RunMoreFile {
                file: file(&ready.test),
                input_digest: ready.digest.clone(),
            })
            .collect(),
        images: extras.images.clone(),
        real_time: extras.real_time,
        // The run panel's start and "마지막 실행 다시" are a person's (contract 59, 8): the
        // start says nobody else started it.
        started_by: None,
        suite: None,
    };
    Ok((request, choices))
}
/// The request of a run suite's run (ADR 0058, `hbs_runs.md` "P2-C") made of the request of its
/// entries' run: the suite as `read` now names it, its entries the run's files in entry order
/// (each by the path the engine resolves from the suite, its bytes those the workspace prepared),
/// the suite's files among the run's inputs, and the run input digest of the whole suite. The
/// entries `read` names must be the launch's files: a suite changed since it was chosen is said,
/// not run.
fn with_suite(
    (mut request, mut choices): (RunRequest, RunChoices),
    read: &hbs_workspace::SuiteRead,
    readies: &[Arc<RunInputs>],
    extras: &Extras,
) -> Result<(RunRequest, RunChoices), RunPanelError> {
    let changed = || {
        error(crate::words(|lang| {
            lang.label(
                "The run suite changed since it was chosen",
                "고른 뒤에 실행 묶음이 바뀜",
            )
        }))
    };
    let entries: Vec<&Arc<Path>> = read.facts.entries.iter().map(|e| &e.file).collect();
    let chosen: Vec<&Arc<Path>> = extras
        .suite
        .as_ref()
        .map(|suite| suite.files.iter().collect())
        .unwrap_or_default();
    if entries != chosen || entries.len() != readies.len() {
        return Err(changed());
    }
    let input_digest = hbs_workspace::suite_run_digest(read, readies).ok_or_else(changed)?;
    request.file.path = entries[0].clone();
    let more: Vec<RunMoreFile> = choices
        .more
        .iter()
        .zip(&entries[1..])
        .map(|(more, path)| RunMoreFile {
            file: RunInputFile {
                path: (*path).clone(),
                digest: more.file.digest.clone(),
            },
            input_digest: more.input_digest.clone(),
        })
        .collect();
    choices.more = more.into();
    let mut inputs = request.inputs.to_vec();
    for input in read.files().map(file) {
        if !inputs.contains(&input) {
            inputs.push(input);
        }
    }
    request.inputs = inputs.into();
    choices.suite = Some(hbs_runs::RunSuite {
        file: file(&read.file),
        name: read.facts.name.clone(),
        input_digest,
    });
    Ok((request, choices))
}
pub(super) fn confirm_state(lang: hbs_ui::UiLanguage, state: RunInputsState) -> ConfirmState {
    match state {
        RunInputsState::Ready(_) => ConfirmState::Run,
        RunInputsState::Unavailable(RunInputsReason::Unsaved(_)) => ConfirmState::SaveAndRun,
        RunInputsState::Unavailable(r) => ConfirmState::Unavailable(reason(lang, &r).into()),
    }
}

pub(super) fn debug_selection(scope: &RunScope) -> hbs_workspace::DebugSelection {
    match scope {
        RunScope::File => hbs_workspace::DebugSelection::default(),
        RunScope::Test(test) => hbs_workspace::DebugSelection {
            tests: vec![test.to_string()],
            tags: vec![],
        },
        RunScope::Tag(tag) => hbs_workspace::DebugSelection {
            tests: vec![],
            tags: vec![tag.clone()],
        },
        RunScope::Tests(names) => hbs_workspace::DebugSelection {
            tests: names.iter().map(|name| name.to_string()).collect(),
            tags: vec![],
        },
    }
}
