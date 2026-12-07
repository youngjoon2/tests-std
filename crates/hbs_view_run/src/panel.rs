use crate::{
    ActionState, RunFrame, RunPanelError, RunPanelEvent, RunServices,
    launch::{Launch, LaunchEvent, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Subscription, Window, div, prelude::*,
};
use hbs_runs::{AcceptedStops, FrameKind, Known, Phase, RunScope, RunsEvent, RunsSnapshot};
use hbs_station::{SessionState, StationEvent};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope, icons::Icon};
use hbs_workspace::scenario_file::RegistrySnapshot;
use std::sync::Arc;

/// What the lines of a series of DUT profiles were made from: the series, the run under way
/// (its id and whether it ended) and the language.
type SeriesBasis = (
    Arc<hbs_runs::RunSeries>,
    Option<(hbs_runs::RunId, Phase)>,
    hbs_ui::UiLanguage,
);

mod inspect_table;

/// One refused start, rendered as an independent operation answer or a screen clause.
pub enum RunStartBlock {
    RunInProgress,
    /// A start is being prepared and no run of it is in progress yet (judgment on UXR-RUN's
    /// request 2): its inputs, its review of accepted lines, its session. Said as it is, not as
    /// another run in progress.
    Preparing,
    Engine(hbs_station::EngineUnavailable),
    SessionOpen,
}

/// The words of [`RunStartBlock::Preparing`], as the run settings' choices say them while a start
/// is being prepared.
pub(crate) const PREPARING: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Preparing to start the run", "실행 시작을 준비하는 중");

impl RunStartBlock {
    pub fn answer_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::RunInProgress => lang
                .label("Another run is in progress", "다른 실행이 진행 중임")
                .into(),
            Self::Preparing => PREPARING.text(lang).into(),
            Self::Engine(cause) => cause.message_in(crate::model_language(lang)),
            Self::SessionOpen => lang
                .label("Engine session open", "엔진 세션이 열려 있음")
                .into(),
        }
    }

    pub fn clause_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::RunInProgress => lang
                .label("another run is in progress", "다른 실행이 진행 중임")
                .into(),
            Self::Preparing => lang
                .label("preparing to start the run", "실행 시작을 준비하는 중")
                .into(),
            Self::Engine(cause) => hbs_station::StationError::Unavailable(cause.clone())
                .reason_in(crate::model_language(lang)),
            Self::SessionOpen => lang
                .label("engine session open", "엔진 세션이 열려 있음")
                .into(),
        }
    }

    /// [`RunStartBlock::answer_in`] with each location the engine's cause names as `show` names
    /// it (`EngineUnavailable::message_with_paths`): an AI operation's answer names them by
    /// their place ([`crate::engine_place`], contract 59, 7).
    pub fn answer_with_paths(
        &self,
        lang: hbs_ui::UiLanguage,
        show: &dyn Fn(&std::path::Path) -> String,
    ) -> String {
        match self {
            Self::Engine(cause) => cause.message_with_paths(crate::model_language(lang), show),
            _ => self.answer_in(lang),
        }
    }

    /// [`RunStartBlock::clause_in`] with each location the engine's cause names as `show`
    /// names it (`StationError::reason_with_paths`).
    pub fn clause_with_paths(
        &self,
        lang: hbs_ui::UiLanguage,
        show: &dyn Fn(&std::path::Path) -> String,
    ) -> String {
        match self {
            Self::Engine(cause) => hbs_station::StationError::Unavailable(cause.clone())
                .reason_with_paths(crate::model_language(lang), show),
            _ => self.clause_in(lang),
        }
    }

    /// The engine's file the block names, for [`crate::engine_place`].
    pub fn engine(&self) -> Option<&std::path::Path> {
        match self {
            Self::Engine(cause) => cause.path(),
            _ => None,
        }
    }
}

struct PositionRow {
    axis: SharedString,
    place: SharedString,
    full: SharedString,
}

impl PositionRow {
    fn new(axis: impl Into<SharedString>, place: impl Into<SharedString>) -> Self {
        let axis = axis.into();
        let place = place.into();
        let full = format!("{axis} · {place}").into();
        Self { axis, place, full }
    }
}

pub struct RunPanel {
    last_notice: Option<hbs_schema::language::LocalizedText>,
    pub(super) services: RunServices,
    pub(super) appearance: Entity<UiAppearance>,
    pub(super) focus: [FocusHandle; 9],
    pub(super) tick: Option<gpui::Task<()>>,
    pub(super) clock: Option<(std::time::Instant, std::time::Duration)>,
    pub(super) frame: RunFrame,
    pub(super) snapshot: Arc<RunsSnapshot>,
    launch: Entity<Launch>,
    positions: Arc<[PositionRow]>,
    rounds: Option<crate::LoopRounds>,
    /// The facts of the finished run's record beside its status (judgment D-1), made from
    /// `end_basis` when the outcome or the language changes, never while drawing.
    end_facts: Arc<[(SharedString, Icon)]>,
    /// The verdicts of the finished run's record counted (FX-RES), made with `end_facts`.
    end_summary: Option<(SharedString, Icon)>,
    end_basis: Option<(Arc<hbs_runs::RunOutcome>, hbs_ui::UiLanguage)>,
    /// The runs of a choice of several DUT profiles (FX-START, judgment D-28), made in `show`
    /// from `series_basis` when it changes.
    series_lines: Arc<[(SharedString, SharedString, Icon)]>,
    series_basis: Option<SeriesBasis>,
    /// The focus of [결과 보기] (FX-RES).
    /// The Output tab: the console lines the run's monitor keeps (UXR-C4).
    console: Entity<crate::console::Console>,
    tab: PanelTab,
    tab_focus: [FocusHandle; 3],
    docked_tools: bool,
    /// The inspection of the run's halt (FX-LIVE), made in `show`; empty unless halted.
    inspection: crate::inspection::InspectionView,
    /// The sections `멈춘 까닭` and `이름` of the Inspect tab (package UXR-T1).
    inspect_rows: Entity<crate::inspect_rows::InspectRows>,
    /// The source the debug run under way ran (package UXR-T1), read once for each run.
    run_texts: Option<RunSource>,
    /// The jump to a row's line that waits for its answer, and the words of that line.
    going: Option<(
        hbs_workspace::NavRequestId,
        hbs_schema::language::LocalizedText,
    )>,
    summary_scroll: gpui::ScrollHandle,
    summary_bar: hbs_ui::scrollbar::Scrollbar,
    inspect_vertical_scroll: gpui::ScrollHandle,
    inspect_vertical_bar: hbs_ui::scrollbar::Scrollbar,
    inspection_scroll: gpui::ScrollHandle,
    inspection_bar: hbs_ui::scrollbar::Scrollbar,
    /// The breakpoint list (FX-BRK).
    breakpoints: Entity<crate::BreakpointList>,
    /// The plan replay the debug keys walk while there is no run (FX-REPLAY), and what the
    /// panel shows of it, made in `show`.
    pub(super) replaying: Option<crate::replay::Replaying>,
    pub(super) replay_frame: Option<crate::ReplayFrame>,
    /// The person line the run's engine asks now (FX-ASK2), made in `show`, its answers'
    /// focus and the refresh of its time left.
    pub(super) person: Option<crate::person::PersonFrame>,
    pub(super) person_focus: [FocusHandle; 2],
    pub(super) person_tick: Option<gpui::Task<()>>,
    /// How the last line ended without the person's answer (FX-ASK3), made in `show`.
    pub(super) person_end: Option<crate::person::PersonEndFrame>,
    /// The host's wording of who started a run (contract 59, 8), and the row it gave for the
    /// current run, made in `show`.
    started_by_words: Option<crate::StartedByWords>,
    started_by: Option<(SharedString, Icon)>,
    /// The registry the host gives (FU-RUN2): which capability each bench reading belongs to,
    /// for the verification level of a bench value at a halt. `None` while the host gives none.
    registry: Option<Arc<RegistrySnapshot>>,
    /// The keys the stop and rerun buttons show, as the reader writes them, from the table the
    /// host registered (contract change KEY-C, judgment J153); `None` shows no key.
    shown_keys: [Option<SharedString>; 2],
    /// Why [정지] and [마지막 실행 다시] are off, in both languages, made in `show` with the frame
    /// whose buttons show them: `[stop, rerun]`, `None` while the action is on. The key and the
    /// command answer with this reason, so it reads in the window's language at any later time
    /// (`ux.md` 13.1: no one text for both languages).
    off_reasons: [Option<hbs_schema::language::LocalizedText>; 2],
    /// The direct start's entries in the head, [실행] and [디버그] (contract change UXR-C2,
    /// `ux.md` 7): their focus, the keys the host's table shows for their commands, and the
    /// host's judgment of why each is off (`None` while it can start), as the host last gave
    /// it. The panel does not judge a direct start: the active tab and the shell are the
    /// host's, and the host judges outside any drawing (package UXR-FIN2).
    start_focus: [FocusHandle; 2],
    start_keys: [Option<SharedString>; 2],
    start_reasons: Option<StartReasons>,
    /// The splitter after the summary column and the width a person dragged it to, in DIP at
    /// the default UI size (package UXR-WORK); `None` keeps the first width (the mock's share).
    summary_split: Entity<hbs_ui::split::Splitter>,
    summary_width: Option<u32>,
    /// The summary column's width as last painted, in pixels: the first width a drag starts
    /// from while no width was dragged.
    summary_painted: std::rc::Rc<std::cell::Cell<f32>>,
    _subscriptions: Vec<Subscription>,
}

/// The source of one run: its texts once the background executor read them.
struct RunSource {
    run: hbs_runs::RunId,
    texts: Option<Arc<hbs_workspace::RunTexts>>,
    _read: gpui::Task<()>,
}

/// Why the direct start's entries `[run, debug]` cannot start now, as the host judged it
/// (contract change UXR-C2): for each, the words its button shows, `쓸 수 없음(이유)`, in English
/// and in Korean; `None` while it can. A value, judged by the host outside any drawing: the head
/// reads it and asks nobody while it draws (package UXR-FIN2).
pub type StartReasons = [Option<[SharedString; 2]>; 2];

/// The DUT profiles of a run of several again, in their order, each with the names of its tests
/// to run again ([`RunPanel::rerun_failed_series`], package UXR-FIN2).
pub type ProfileTests = Vec<(Arc<std::path::Path>, Arc<[Arc<str>]>)>;

/// The panel's places in the Tab order, after its own `tab_index` (FX-ASK3 F2): no two handles
/// share one. The panel's own nine, [결과 보기], the breakpoint list and its three buttons, then
/// the answers of a person line.
const BREAKPOINTS_TAB: isize = 10;
const PERSON_TAB: isize = BREAKPOINTS_TAB + crate::breakpoints::TAB_STOPS;
pub fn create_run_panel(
    s: RunServices,
    a: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RunPanel> {
    let lang = a.read(cx).snapshot().language;
    let launch = s.launch(cx);
    cx.new(|cx| {
        let mut previous = lang;
        let breakpoints = cx.new(|cx| {
            crate::BreakpointList::new(s.clone(), a.clone(), tab_index + BREAKPOINTS_TAB, cx)
        });
        let subs = vec![
            cx.subscribe(
                &breakpoints,
                |this: &mut RunPanel, _, e: &crate::BreakpointListEvent, cx| {
                    if let crate::BreakpointListEvent::Notice(text) = e {
                        this.notice(text.clone(), cx);
                    }
                },
            ),
            cx.observe(&a, move |v: &mut RunPanel, look, cx| {
                let language = look.read(cx).snapshot().language;
                if language != previous {
                    previous = language;
                    let _ = v.show(v.snapshot.clone(), cx);
                }
            }),
            cx.subscribe(
                &s.runs,
                |this: &mut RunPanel, _, e: &RunsEvent, cx| match e {
                    RunsEvent::Changed(snapshot) => {
                        let _ = this.show(snapshot.clone(), cx);
                    }
                    RunsEvent::ControlError { detail, .. } => this.notice(detail.clone(), cx),
                    _ => {}
                },
            ),
            cx.subscribe(&s.context, |this: &mut RunPanel, _, _, cx| {
                let _ = this.show(this.snapshot.clone(), cx);
            }),
            // The basis of a plan replay (FX-REPLAY, `hbs_debug.md` 4.3): an edit of one of its
            // documents, or another analysis of its test document, makes it stale.
            cx.subscribe(
                &s.documents,
                |this: &mut RunPanel, _, e: &hbs_workspace::DocumentEvent, cx| {
                    this.replay_document_event(e, cx)
                },
            ),
            cx.subscribe(
                &s.analysis,
                |this: &mut RunPanel, _, e: &hbs_workspace::AnalysisEvent, cx| {
                    this.replay_analysis_event(e, cx)
                },
            ),
            cx.subscribe(
                &s.station,
                |this: &mut RunPanel, _, _: &StationEvent, cx| {
                    let _ = this.show(this.snapshot.clone(), cx);
                },
            ),
            cx.subscribe_in(
                &launch,
                window,
                |this: &mut RunPanel, _, e: &LaunchEvent, window, cx| match e {
                    LaunchEvent::State(crate::WorkStep::Review)
                        if this.launch.read(cx).review_for_rerun =>
                    {
                        this.focus[1].focus(window, cx);
                        cx.emit(RevealReview);
                        // The entries are off while the review waits, as every other step of a
                        // start being prepared makes them (package UXR-RUN2).
                        let _ = this.show(this.snapshot.clone(), cx);
                        cx.notify();
                    }
                    LaunchEvent::Failed(msg) | LaunchEvent::Notice(msg) => {
                        this.notice(msg.clone(), cx)
                    }
                    LaunchEvent::ConfirmBenchRerun(rerun) => {
                        cx.emit(RunPanelEvent::BenchRerun(rerun.clone()));
                        let _ = this.show(this.snapshot.clone(), cx);
                    }
                    _ => {
                        let _ = this.show(this.snapshot.clone(), cx);
                    }
                },
            ),
            // The steps of an AI operation's start go to the host (contract 59, 4.3).
            cx.subscribe(
                &launch,
                |_: &mut RunPanel, _, step: &crate::OperationStep, cx| cx.emit(step.clone()),
            ),
        ];
        let snapshot = s.runs.read(cx).snapshot();
        let summary_scroll = gpui::ScrollHandle::new();
        let inspect_vertical_scroll = gpui::ScrollHandle::new();
        let inspection_scroll = gpui::ScrollHandle::new();
        // After the splitter (FX-ASK3 F2: a place of its own).
        let console =
            cx.new(|cx| crate::console::Console::new(a.clone(), tab_index + PERSON_TAB + 8, cx));
        // After the console.
        let inspect_rows = cx.new(|cx| {
            crate::inspect_rows::InspectRows::new(
                a.clone(),
                inspect_vertical_scroll.clone(),
                tab_index + PERSON_TAB + 9,
                cx,
            )
        });
        let summary_split = cx.new(|cx| {
            hbs_ui::split::Splitter::new(
                hbs_ui::split::SplitAxis::Horizontal,
                hbs_ui::split::column_extent(SUMMARY_MIN_WIDTH as u32, SUMMARY_MIN_WIDTH as u32),
                a.clone(),
                // After the start entries (FX-ASK3 F2: a place of its own).
                tab_index + PERSON_TAB + 7,
                cx,
            )
        });
        let mut subs = subs;
        subs.push(cx.subscribe(
            &inspect_rows,
            |v: &mut RunPanel, _, row: &crate::inspect_rows::RowActivated, cx| {
                if let Err(error) = v.go_to_inspected(row.0, cx) {
                    v.notice(crate::words(|lang| error.text(lang)), cx);
                }
            },
        ));
        subs.push(cx.subscribe(
            &s.navigator,
            |v: &mut RunPanel, _, e: &hbs_workspace::NavLineEvent, cx| v.line_answered(e, cx),
        ));
        subs.push(cx.subscribe(
            &summary_split,
            |v: &mut RunPanel, _, changed: &hbs_ui::split::SplitChanged, cx| {
                v.summary_width = Some(hbs_ui::split::column_width_of(changed.first_rem));
                cx.notify();
            },
        ));
        let mut view = RunPanel {
            last_notice: None,
            services: s,
            appearance: a,
            focus: std::array::from_fn(|i| focus_handle(tab_index + i as isize, cx)),
            launch,
            snapshot: snapshot.clone(),
            positions: Arc::from([]),
            rounds: None,
            end_facts: Arc::from([]),
            end_summary: None,
            end_basis: None,
            series_lines: Arc::from([]),
            series_basis: None,
            console,
            tab: PanelTab::Inspect,
            tab_focus: std::array::from_fn(|i| {
                focus_handle(tab_index + PERSON_TAB + 2 + i as isize, cx)
            }),
            docked_tools: false,
            inspection: Default::default(),
            inspect_rows,
            run_texts: None,
            going: None,
            inspection_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Horizontal,
                inspection_scroll.clone(),
            ),
            inspection_scroll,
            summary_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                summary_scroll.clone(),
            ),
            summary_scroll,
            inspect_vertical_bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                inspect_vertical_scroll.clone(),
            ),
            inspect_vertical_scroll,
            breakpoints,
            replaying: None,
            replay_frame: None,
            person: None,
            person_focus: std::array::from_fn(|i| {
                focus_handle(tab_index + PERSON_TAB + i as isize, cx)
            }),
            person_tick: None,
            person_end: None,
            started_by_words: None,
            started_by: None,
            registry: None,
            shown_keys: [None, None],
            off_reasons: [None, None],
            start_focus: std::array::from_fn(|i| {
                focus_handle(tab_index + PERSON_TAB + 5 + i as isize, cx)
            }),
            start_keys: [None, None],
            start_reasons: None,
            tick: None,
            clock: None,
            frame: RunFrame {
                debug: None,
                stage: next_target(lang, None),
                phase: None,
                status: None,
                dut: None,
                frames: None,
                start: None,
                stop: None,
                rerun: None,
                message: None,
                suite: None,
            },
            summary_split,
            summary_width: None,
            summary_painted: std::rc::Rc::default(),
            _subscriptions: subs,
        };
        let _ = view.show(snapshot, cx);
        view
    })
}
impl RunPanel {
    pub fn services(&self) -> &RunServices {
        &self.services
    }
    pub fn frame(&self) -> RunFrame {
        self.frame.clone()
    }
    /// The panel's breakpoint list (FX-BRK): every breakpoint of the open documents.
    pub fn breakpoints(&self) -> Entity<crate::BreakpointList> {
        self.breakpoints.clone()
    }
    /// The lines of the running frames as the panel draws them: kind, title, file and line,
    /// and each round with its loop's total (FR-UXB-26, FR-GAP-20 (3)).
    pub fn positions(&self) -> Arc<[gpui::SharedString]> {
        self.positions.iter().map(|row| row.full.clone()).collect()
    }
    /// The facts of the finished run's record the panel shows under its status, with their
    /// icons (judgment D-1, FX-STOP's request 3): each test a person's stop cut
    /// (`중단(정지) · <제목>`), each selected test it left unrun (`미평가(정지) · <제목>`), each
    /// node error (`노드 오류 · <파일> · <n>줄 · <단계> · <원인>`) and each accepted stop
    /// (`정지 · <파일> · <n>줄`, `두 번째 정지 · 위치 없음`). At most
    /// [`crate::END_FACTS_MAX`] of each of the first three kinds, then how many more the results
    /// hold. Empty while the run is not finished or has no record.
    pub fn end_facts(&self) -> Arc<[(SharedString, Icon)]> {
        self.end_facts.clone()
    }
    /// The verdicts of the finished run's tests counted, with its icon, the line under its
    /// status (FX-RES, judgment 97 1; FR-UXB-33): `판정 · 통과 2 · 실패 1`. `결과 · <why>` when the
    /// run has no record; `None` while the run is not finished and for a record without tests.
    pub fn end_summary(&self) -> Option<(SharedString, Icon)> {
        self.end_summary.clone()
    }
    /// The runs of the last choice of several DUT profiles (FX-START, judgment D-28): a head
    /// line, each ended run as `<profile> · <state> · <stage> · 판정 · …`, the worst first, the
    /// run under way, then the profiles still to run or that did not. Empty without a series.
    pub fn series_lines(&self) -> Arc<[(SharedString, Icon)]> {
        self.series_lines
            .iter()
            .map(|(key, value, icon)| (format!("{key} · {value}").into(), *icon))
            .collect()
    }
    /// The live inspection of the run's debug halt, with its icons (FX-LIVE, FR-GAP-5, FR-UXB-1;
    /// design 8 "실시간 들여다보기"): each held resource with its line
    /// (`잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · 테스트 · <파일> · 8줄`), each debugger
    /// target's last `state` read or why it is not known (`타깃 상태 · 쓸 수 없음(이 실행에 디버거
    /// 역할 없음)`), each armed observer with the start of its interval, and the last value of each
    /// role reading of the run's monitor with its origin, source and age (`역할 읽기 · <역할>.<읽기>.
    /// <필드> · <값> · <출처> · <원천> · 나이 <n> · <시계> 시계`). Empty while the run is not halted.
    pub fn inspection(&self) -> Arc<[(SharedString, Icon)]> {
        self.inspection.lines.clone()
    }
    /// The rows of the sections `멈춘 까닭` and `이름` of the run's halt (package UXR-T1, `ux.md`
    /// 7.2), as the Inspect tab draws them; empty while the run is not halted.
    pub fn inspect_rows(&self, cx: &App) -> Arc<[crate::InspectRow]> {
        self.inspect_rows.read(cx).rows().clone()
    }
    /// The selected row of [`Self::inspect_rows`]: what Enter goes to and Ctrl+C copies.
    pub fn inspect_selected(&self, cx: &App) -> Option<usize> {
        self.inspect_rows.read(cx).selected()
    }
    /// Goes to the line of the row `row` of [`Self::inspect_rows`] (Enter and a double press):
    /// the file the run read and, in its text now, the line the run ran, as the results go to a
    /// recorded line. The host opens it and keeps the place before in the location history. A
    /// line the engine did not give, a file no input of the run has, and a line whose source as
    /// the run read it is not held are refused with their reason: no other line is gone to.
    pub fn go_to_inspected(
        &mut self,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let rows = self.inspect_rows.read(cx).rows().clone();
        let (Some(row), Some(run)) = (rows.get(row), self.snapshot.current.clone()) else {
            return Ok(());
        };
        let refused = |english: &'static str, korean: &'static str| {
            Err(error(crate::words(|lang| lang.label(english, korean))))
        };
        let Some(step) = &row.step else {
            return refused("line unknown", "줄 알 수 없음");
        };
        let Some(path) = crate::input_path(&run.request, &step.input) else {
            return refused("file unknown", "파일 알 수 없음");
        };
        let texts = self.run_texts.as_ref().and_then(|of| of.texts.as_ref());
        let Some(text) = texts.and_then(|texts| texts.text(&step.input)).cloned() else {
            let why = crate::inspection::NO_BYTES;
            return refused(why.english, why.korean);
        };
        let place = crate::words(|lang| crate::line_place(lang, &run.request, step));
        let line = step.line;
        let number = self
            .services
            .navigator
            .update(cx, |n, cx| n.request_line(path, text, line, cx));
        self.going = Some((number, place));
        Ok(())
    }
    /// The host's answer to a jump of [`Self::go_to_inspected`]: one that did not reach its line
    /// is said with the line and the host's reason.
    fn line_answered(&mut self, event: &hbs_workspace::NavLineEvent, cx: &mut Context<Self>) {
        let hbs_workspace::NavLineEvent::Answered { number, result } = event else {
            return;
        };
        let Some((_, place)) = self.going.take_if(|(going, _)| going == number) else {
            return;
        };
        if let Err(why) = result {
            let said = hbs_schema::language::LocalizedText {
                english: format!("{} · {}", place.english, why.english),
                korean: format!("{} · {}", place.korean, why.korean),
            };
            self.notice(said, cx);
        }
    }
    /// Reads the source of the debug run under way once, when the run is first seen: what the
    /// run ran, kept whatever the documents become after (AGENTS.md 2, 4).
    fn follow_run_texts(&mut self, run: Option<&hbs_runs::RunView>, cx: &mut Context<Self>) {
        let Some(run) = run.filter(|r| r.debug.is_some() && r.phase != Phase::Ended) else {
            self.run_texts = None;
            return;
        };
        if self.run_texts.as_ref().is_some_and(|of| of.run == run.id) {
            return;
        }
        let id = run.id;
        let files = std::iter::once(&run.request.file).chain(run.request.inputs.iter());
        let sources = hbs_workspace::RunTextSources::capture(
            self.services.documents.read(cx),
            files.map(|f| (f.path.clone(), f.digest.clone())),
        );
        let read = cx.background_spawn(async move { sources.read() });
        let task = cx.spawn(async move |this, cx| {
            let texts = read.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(of) = this.run_texts.as_mut().filter(|of| of.run == id) {
                    of.texts = Some(Arc::new(texts));
                    let _ = this.show(this.snapshot.clone(), cx);
                }
            });
        });
        self.run_texts = Some(RunSource {
            run: id,
            texts: None,
            _read: task,
        });
    }
    /// The Output tab's vertical bar as last painted (BB3-FIX-REST): `None` while the tab is
    /// not shown or its lines fit it.
    pub fn output_scrollbar(&self, cx: &App) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.console.read(cx).scrollbar()
    }
    /// The summary column's vertical bar as last painted (package UXR-RUN: the end facts stand
    /// there): `None` while its lines fit it.
    pub fn summary_scrollbar(&self) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.summary_bar.frame()
    }
    /// The vertical bar of the list of accepted lines to confirm before a run, as last painted
    /// where the confirmation is shown (this panel or the run settings, BB3-FIX-REST): `None`
    /// without a confirmation or while its lines fit their box.
    pub fn review_scrollbar(&self, cx: &App) -> Option<hbs_ui::scrollbar::ScrollbarFrame> {
        self.launch
            .read(cx)
            .review
            .as_ref()
            .and_then(|prompt| prompt.scrollbar_frame())
    }
    /// The host's answer to how many rounds each loop around a running line has
    /// ([`crate::LoopRounds`]): the iteration of a running frame is shown with its total.
    pub fn set_loop_rounds(&mut self, rounds: crate::LoopRounds, cx: &mut Context<Self>) {
        self.rounds = Some(rounds);
        let _ = self.show(self.snapshot.clone(), cx);
    }
    /// The host's wording of who started a run (contract 59, 8): the panel shows its row
    /// (`시작 · AI 에이전트 · …`) under the run's DUT profile, as the results do.
    /// The keys the buttons [정지] and [마지막 실행 다시] show beside their names, as the host's
    /// registered key table runs them (`hbs_keymap.md` 9.3; judgment J153): `None` shows none.
    /// Until a first call no key is shown.
    pub fn set_shown_keys(
        &mut self,
        stop: Option<SharedString>,
        rerun: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let keys = [stop, rerun];
        if self.shown_keys != keys {
            self.shown_keys = keys;
            cx.notify();
        }
    }
    /// The keys of the direct start's entries, `[run, debug]`, as the host's registered table
    /// shows them for `실행: 디버그 없이 실행` and `디버그: 디버그 시작` (contract change UXR-C2).
    pub fn set_start_keys(&mut self, keys: [Option<SharedString>; 2], cx: &mut Context<Self>) {
        if self.start_keys != keys {
            self.start_keys = keys;
            cx.notify();
        }
    }
    /// The host's judgment of the direct start's entries ([`StartReasons`]), given again each
    /// time something it reads changed. The same judgment again changes nothing.
    pub fn set_start_reasons(&mut self, reasons: StartReasons, cx: &mut Context<Self>) {
        if self.start_reasons.as_ref() != Some(&reasons) {
            self.start_reasons = Some(reasons);
            cx.notify();
        }
    }
    /// Why the entry [실행] (`debug` false) or [디버그] (`debug` true) is off now, in `lang`, as
    /// the head draws it; `None` while it is on. Without the host's judgment the entry is off
    /// with `찾는 중`: the panel does not judge a start itself.
    pub fn start_entry_reason(
        &self,
        debug: bool,
        lang: hbs_ui::UiLanguage,
    ) -> Option<SharedString> {
        match &self.start_reasons {
            Some(reasons) => reasons[usize::from(debug)]
                .as_ref()
                .map(|[english, korean]| lang.select(english.clone(), korean.clone())),
            None => Some(lang.label("Searching", "찾는 중").into()),
        }
    }
    /// The direct start of the person (contract change UXR-C2, `ux.md` 7 「직행 시작」): the whole
    /// test file `file` with the workspace's DUT profile, debug or not, on a simulation. The
    /// button's judgment ([`Self::start_block`]) and the simulation's target check come first;
    /// the start then goes the run settings' own path with none of their options, its review of
    /// accepted lines shown on the panel. It saves nothing and starts no bench run: the host
    /// opens the run settings for those. `Err` is a refusal before the start began.
    pub fn start_direct(
        &mut self,
        file: Arc<std::path::Path>,
        test: Option<hbs_workspace::TestKey>,
        debug: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if let Some(cause) = self.start_block(cx) {
            return Err(RunPanelError::Unavailable(crate::words(|lang| {
                cause.answer_in(lang)
            })));
        }
        self.launch
            .update(cx, |l, cx| l.start_direct(file, test, debug, cx))
    }
    /// The keys [`Self::set_shown_keys`] gave: `[stop, rerun]`.
    pub fn shown_keys(&self) -> &[Option<SharedString>; 2] {
        &self.shown_keys
    }
    pub fn set_started_by_words(&mut self, words: crate::StartedByWords, cx: &mut Context<Self>) {
        self.started_by_words = Some(words);
        let _ = self.show(self.snapshot.clone(), cx);
    }
    /// The registry the host's monitor has (FU-RUN2): the inspection of a bench halt says each
    /// bench value's verification level, the level of the capability its role's type puts the
    /// reading in (`hbs_station::monitor::bench_readings`). Without one a bench driver's value
    /// says `검증 수준 알 수 없음`. The same registry again (its content and generation) changes
    /// nothing.
    pub fn set_registry(
        &mut self,
        registry: Option<Arc<RegistrySnapshot>>,
        cx: &mut Context<Self>,
    ) {
        let key = |r: &Option<Arc<RegistrySnapshot>>| {
            r.as_ref().map(|r| (r.content.clone(), r.generation))
        };
        if key(&self.registry) == key(&registry) {
            return;
        }
        self.registry = registry;
        let _ = self.show(self.snapshot.clone(), cx);
    }
    /// The row of who started the current run, with its icon; `None` without a run or for a run
    /// no AI operation started.
    pub fn started_by_line(&self) -> Option<(SharedString, Icon)> {
        self.started_by.clone()
    }
    /// Starts what an AI operation asked for (contract 59, 3.3, 3.4) on the run settings' own
    /// path, with [`Self::start_reason`] checked first as the button checks it. Its review of
    /// accepted lines is shown on the panel; its steps are told as [`crate::OperationStep`].
    /// `Err` is a refusal before the start began; once it began, its end is a step.
    pub fn start_for_operation(
        &mut self,
        start: crate::OperationStart,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        // The button's judgment, in the operation's words: the locations it names by their
        // places (contract 59, 7).
        if let Some(cause) = self.start_block(cx) {
            let root = start.project.clone();
            return Err(RunPanelError::Unavailable(crate::words(|lang| {
                let model = crate::model_language(lang);
                cause.answer_with_paths(lang, &|path| {
                    crate::engine_place(
                        model,
                        root.as_deref(),
                        cause.engine(),
                        path,
                        crate::RUN_INPUT,
                    )
                })
            })));
        }
        self.launch.update(cx, |l, cx| l.start_operation(start, cx))
    }
    /// Closes the confirmation of accepted review lines that an AI operation's start shows, as
    /// its [취소] does: the operation's card ended (contract 59, 4.3). A review of the person's
    /// own start is left as it is.
    pub fn cancel_operation_review(&mut self, cx: &mut Context<Self>) {
        self.launch
            .update(cx, |l, cx| l.dismiss_operation_review(cx));
    }
    pub fn show(
        &mut self,
        snapshot: Arc<RunsSnapshot>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        let lang = self.appearance.read(cx).snapshot().language;
        let current = snapshot.current.as_deref();
        let phase = current.map(|r| r.phase);
        let status = current.map(|r| r.state_words(crate::model_language(lang)));
        let st = self.services.station.read(cx).snapshot();
        let start_block = self.start_block_for(&snapshot, cx);
        let start_in = |lang: hbs_ui::UiLanguage| match &start_block {
            Some(cause) => disabled(&cause.clause_in(lang)),
            None => ActionState::Enabled,
        };
        let start = start_in(lang);
        let debug = current.and_then(|r| crate::debug_controls::frame(lang, r));
        // A run takes the debug keys from a plan replay: the replay ends and the position is the
        // run's (FX-REPLAY). Without a run in progress the stop ends the replay.
        let in_progress = current.is_some_and(|r| r.phase != Phase::Ended);
        let replay_ended = in_progress && self.replaying.take().is_some();
        self.replay_frame = self.replay_frame_in(lang);
        let stop_in = |lang: hbs_ui::UiLanguage| {
            let debug = current.and_then(|r| crate::debug_controls::frame(lang, r));
            let replay = self.replay_frame_in(lang);
            stop_state_in(lang, current, debug.as_ref(), replay.as_ref())
        };
        let stop = stop_state_in(lang, current, debug.as_ref(), self.replay_frame.as_ref());
        // A rerun runs the last DUT and target or nothing: one the workspace no longer has is
        // off with the last run's DUT and target, before the key is pressed (FR-UXB-28).
        let context = self.services.context.read(cx).snapshot();
        let rerun_in = |lang: hbs_ui::UiLanguage| match snapshot.last.as_deref() {
            None => disabled(lang.label("no previous run", "마지막 실행 없음")),
            Some(last) => match crate::launch::rerun_differs(lang, last, &context) {
                Some(reason) => disabled(&reason),
                None => start_in(lang),
            },
        };
        let rerun = rerun_in(lang);
        self.off_reasons = [off_reason(stop_in), off_reason(rerun_in)];
        // Made again only when the series, the run under way or the language changes.
        let basis = snapshot.series.clone().map(|series| {
            let running = current.map(|r| (r.id, r.phase));
            (series, running, lang)
        });
        let same = match (&self.series_basis, &basis) {
            (Some((a, ra, la)), Some((b, rb, lb))) => Arc::ptr_eq(a, b) && ra == rb && la == lb,
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.series_lines = match &snapshot.series {
                Some(series) => crate::series::lines(lang, series, current),
                None => Arc::from([]),
            };
            self.series_basis = basis;
        }
        // The record's facts of a finished run, made again only for a new outcome or language.
        match current
            .filter(|r| r.phase == Phase::Ended)
            .and_then(|r| r.outcome.clone())
        {
            Some(outcome) => {
                let made = self.end_basis.as_ref().is_some_and(|(basis, made_in)| {
                    Arc::ptr_eq(basis, &outcome) && *made_in == lang
                });
                if !made {
                    self.end_facts = crate::end_facts::lines(lang, &outcome);
                    self.end_summary = crate::end_facts::summary(lang, &outcome);
                    self.end_basis = Some((outcome, lang));
                }
            }
            None => {
                self.end_facts = Arc::from([]);
                self.end_summary = None;
                self.end_basis = None;
            }
        }
        // A finished run has no execution position: the frames of its last debug report are
        // not shown as running (the record holds where it ended).
        self.positions = current
            .filter(|r| r.phase != Phase::Ended)
            .map(|r| {
                let frames = debug
                    .as_ref()
                    .map(|d| d.observation.frames.as_slice())
                    .unwrap_or(r.frames.as_ref());
                let rounds = self.rounds.clone();
                let app: &App = cx;
                frames
                    .iter()
                    .map(|f| {
                        let kind = match &f.kind {
                            Known::Known(FrameKind::Test) => "test",
                            Known::Known(FrameKind::Group) => "group",
                            Known::Known(FrameKind::Step) => "step",
                            Known::Unrecognized(word) => {
                                return PositionRow::new(
                                    hbs_ui::ui_format!(
                                        lang,
                                        "Value unknown to this version {word}",
                                        "이 버전이 모르는 값 {word}"
                                    ),
                                    f.title.to_string(),
                                );
                            }
                        };
                        // The file and line of the frame (FR-UXB-26), then each round with the
                        // loop's total (FR-GAP-20 (3)): `iteration 37 / 1000`, `37회 / 1000회`.
                        let mut label = format!(
                            "{kind} · {} · {}",
                            f.title,
                            crate::line_place(lang, &r.request, &f.step)
                        );
                        // An answer that does not name every loop of the frame is no answer.
                        let totals = (!f.iteration.is_empty())
                            .then(|| rounds.as_ref().and_then(|of| of(&r.request, &f.step, app)))
                            .flatten()
                            .filter(|t| t.len() == f.iteration.len());
                        for (depth, n) in f.iteration.iter().enumerate() {
                            label.push_str(&round_text(
                                lang,
                                *n,
                                totals.as_ref().map(|t| t.get(depth).copied().flatten()),
                            ));
                        }
                        PositionRow::new(lang.label("Running", "실행 중"), label)
                    })
                    .collect()
            })
            .unwrap_or_default();
        // No run: no stage happened, so no stage word stands alone. The line names the target
        // the next run is set to, as the run settings do, or that none is chosen.
        let stage = current.map_or_else(
            || next_target(lang, self.services.context.read(cx).snapshot().target),
            |run| {
                let recorded = run.outcome.as_ref().and_then(|o| o.results.as_ref().ok());
                match recorded {
                    Some(record) => hbs_runs::stage_text_in(
                        crate::model_language(lang),
                        record.header().target,
                        record.refusal().map(|r| r.stage),
                    ),
                    None => hbs_runs::stage_text_in(
                        crate::model_language(lang),
                        run.request.target.source(),
                        None,
                    ),
                }
            },
        );
        let frames = current.map(|r| {
            debug
                .as_ref()
                .filter(|_| r.phase != Phase::Ended)
                .map_or_else(
                    || r.frames.clone(),
                    |d| Arc::from(d.observation.frames.as_slice()),
                )
        });
        // Who started the run, when an AI operation did (contract 59, 8), in the host's words.
        self.started_by = current
            .zip(self.started_by_words.as_ref())
            .and_then(|(run, words)| words(run, lang));
        // The inspection of a halt (FX-LIVE): the run's observation and its monitor's values.
        let monitor = current.and_then(|r| crate::inspection::monitor_of(r, &st));
        self.console
            .update(cx, |c, cx| c.show(current.map(|r| r.id), monitor, cx));
        self.follow_run_texts(current, cx);
        let texts = self.run_texts.as_ref().and_then(|of| of.texts.as_deref());
        let inspection = current.map_or_else(Default::default, |r| {
            crate::inspection::lines(lang, r, &st, self.registry.as_deref(), texts)
        });
        self.inspect_rows.update(cx, |list, cx| {
            list.show(inspection.rows.clone(), inspection.more.clone(), cx)
        });
        self.inspection = inspection;
        // The person line asked now (FX-ASK2), its time left on the model's clock; or, while
        // none is asked, how the last line ended without the person's answer (FX-ASK3).
        let person =
            current.and_then(|r| crate::person::frame(lang, r, cx.background_executor().now()));
        self.person_end = current.and_then(|r| crate::person::end_frame(lang, r));
        let clock = current
            .and_then(|r| {
                debug
                    .as_ref()
                    .and_then(|d| d.hold_interval(r))
                    .zip(r.debug_received)
            })
            .map(|(interval, received)| (received, interval));
        self.frame = RunFrame {
            debug,
            stage,
            phase,
            status: status.map(Into::into),
            dut: current.map_or_else(
                || self.services.context.read(cx).snapshot().dut.clone(),
                |r| r.request.profile_chain.first().map(|f| f.path.clone()),
            ),
            frames,
            start: Some(start),
            stop: Some(stop),
            rerun: Some(rerun),
            message: self
                .last_notice
                .as_ref()
                .map(|s| s.text(crate::model_language(lang)).to_owned().into()),
            // The run suite the run is (ADR 0058): `실행 묶음 · nightly`.
            suite: current.and_then(|r| r.choices.suite.as_ref()).map(|suite| {
                hbs_ui::ui_format!(lang, "Run suite · {}", "실행 묶음 · {}", suite.name).into()
            }),
        };
        self.snapshot = snapshot;
        let asked = person.as_ref().map(|p| p.token);
        let shown = self.person.as_ref().map(|p| p.token);
        self.person = person;
        if asked != shown {
            self.refresh_person(cx);
        }
        if self.clock != clock {
            self.clock = clock;
            self.refresh_clock(std::time::Instant::now(), cx);
        } else if let Some(d) = &mut self.frame.debug {
            d.remaining = self.clock.map(|(at, span)| {
                crate::debug_controls::remaining(
                    lang,
                    span,
                    std::time::Instant::now().saturating_duration_since(at),
                )
            });
        }
        if replay_ended {
            cx.emit(crate::ReplayChanged);
        }
        cx.notify();
        Ok(())
    }
    /// Why [시작] cannot start a run now, in both languages; `None` while it can (contract 59,
    /// 3.3; `plan.md` 「가용성 판단의 자리」). The panel's button, `shell.run.start` and an AI
    /// operation's `start_simulation` and `start_bench_run` give this one judgment: a run or a
    /// launch in progress, the engine that cannot be launched, an engine session that is open.
    pub fn start_reason(&self, cx: &App) -> Option<hbs_schema::language::LocalizedText> {
        let cause = self.start_block(cx)?;
        Some(crate::words(|lang| cause.answer_in(lang)))
    }
    /// The same typed judgment for both the card's displayed reason and its protocol answer.
    pub fn start_block(&self, cx: &App) -> Option<RunStartBlock> {
        self.start_block_for(&self.services.runs.read(cx).snapshot(), cx)
    }

    fn start_block_for(&self, snapshot: &RunsSnapshot, cx: &App) -> Option<RunStartBlock> {
        let phase = snapshot.current.as_deref().map(|r| r.phase);
        let station = self.services.station.read(cx);
        let st = station.snapshot();
        if phase.is_some_and(|p| p != Phase::Ended) {
            Some(RunStartBlock::RunInProgress)
        } else if self.launch.read(cx).work.is_some() {
            Some(self.launch.read(cx).busy_block())
        } else if !station.can_attempt_launch()
            && let Err(cause) = &st.engine
        {
            Some(RunStartBlock::Engine(cause.clone()))
        } else if !matches!(
            st.session,
            SessionState::Idle | SessionState::Ended(_) | SessionState::Ready
        ) {
            Some(RunStartBlock::SessionOpen)
        } else {
            None
        }
    }
    /// Why [정지] stops nothing now, in both languages; `None` while it stops the run (or, with
    /// no run in progress, ends the plan replay). The panel's button, `shell.run.stop` and an AI
    /// operation's `stop_run` give this one judgment (contract 59, 3.5).
    pub fn stop_reason(&self, cx: &App) -> Option<hbs_schema::language::LocalizedText> {
        let snapshot = self.services.runs.read(cx).snapshot();
        let current = snapshot.current.as_deref();
        off_reason(|lang| {
            let debug = current.and_then(|r| crate::debug_controls::frame(lang, r));
            let replay = self.replay_frame_in(lang);
            stop_state_in(lang, current, debug.as_ref(), replay.as_ref())
        })
    }
    pub fn stop(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        // The key and the command answer as the button shows: off, with its reason.
        available(self.frame.stop.as_ref(), self.off_reasons[0].as_ref())?;
        // Without a run in progress the stop is the plan replay's: it ends the replay.
        if !self.run_in_progress() && self.replaying.is_some() {
            return self.replay_command(hbs_runs::debug::DebugCommand::Stop, cx);
        }
        if let Some(d) = &self.frame.debug {
            return self.send_debug(
                d.id,
                d.observation.token,
                hbs_runs::DebugOperation::Stop,
                cx,
            );
        }
        let id = self
            .snapshot
            .current
            .as_ref()
            .ok_or_else(|| {
                error(crate::words(|lang| {
                    lang.label("no run to stop", "정지할 실행 없음")
                }))
            })?
            .id;
        self.services
            .runs
            .update(cx, |r, cx| r.stop(id, cx))
            .map_err(|e| {
                error(crate::words(|lang| {
                    e.reason_in(crate::model_language(lang))
                }))
            })
    }
    pub fn rerun(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        available(self.frame.rerun.as_ref(), self.off_reasons[1].as_ref())?;
        let last = self.snapshot.last.as_ref().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("no previous run", "마지막 실행 없음")
            }))
        })?;
        let choices = self.snapshot.last_choices.clone();
        self.launch
            .update(cx, |l, cx| l.rerun(last, &choices, None, cx))
    }
    /// Why [마지막 실행 다시] cannot run now, in both languages, as its button says it; `None`
    /// while it can (package UXR-TEST: `실행: 실패한 것만 다시 실행` gives the same reason).
    pub fn rerun_reason(&self) -> Option<&hbs_schema::language::LocalizedText> {
        match self.frame.rerun {
            Some(ActionState::Enabled) => None,
            _ => self.off_reasons[1].as_ref(),
        }
    }
    /// `실행: 실패한 것만 다시 실행` (package UXR-TEST, `ux.md` 7): the last run again, its files,
    /// DUT profile, target and choices, with only the tests `names` select (the host found them
    /// in the last run's record). The rerun's own path: the same judgment as [마지막 실행 다시]
    /// and, on the bench, the same confirmation before any start request, which shows `line`
    /// (the line the host said: `다시 돌릴 테스트 {n}개 · …`, package UXR-RUN2) and the names.
    pub fn rerun_failed(
        &mut self,
        names: Arc<[Arc<str>]>,
        line: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        available(self.frame.rerun.as_ref(), self.off_reasons[1].as_ref())?;
        let mut last = self.snapshot.last.as_deref().cloned().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("no previous run", "마지막 실행 없음")
            }))
        })?;
        last.scope = RunScope::Tests(names);
        let choices = self.snapshot.last_choices.clone();
        self.launch
            .update(cx, |l, cx| l.rerun(&last, &choices, Some(line), cx))
    }
    /// The last run of several DUT profiles again with the failed tests of each profile's
    /// record (package UXR-FIN2): `runs` are the profiles in their order, each with the names
    /// of its tests to run again; the host leaves out a profile with none. The start judgment
    /// first (a run in progress, an engine that cannot start one), then the launch's: each run
    /// chooses its own profile, so the workspace's profile is not the last run's as
    /// [마지막 실행 다시] wants it; the target must be the simulation.
    pub fn rerun_failed_series(
        &mut self,
        runs: ProfileTests,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if let Some(cause) = self.start_block(cx) {
            return Err(RunPanelError::Unavailable(crate::words(|lang| {
                cause.answer_in(lang)
            })));
        }
        let last = self.snapshot.last.as_deref().cloned().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("no previous run", "마지막 실행 없음")
            }))
        })?;
        let choices = self.snapshot.last_choices.clone();
        let runs = runs
            .into_iter()
            .map(|(profile, names)| (profile, RunScope::Tests(names)))
            .collect();
        self.launch
            .update(cx, |l, cx| l.rerun_series(&last, &choices, runs, cx))
    }
    /// The person's answer to the bench rerun confirmation the panel asked for
    /// ([`RunPanelEvent::BenchRerun`]; judgment J133, `hbs_view_run.md` KEY-C 2): `start` false
    /// ([취소], Escape) starts nothing and the panel is as before the rerun; `start` true ([시작])
    /// checks the bench session, its arming and the DUT profile again and sends the one start
    /// request. Nothing when no rerun waits.
    pub fn answer_bench_rerun(&mut self, start: bool, cx: &mut Context<Self>) {
        self.launch
            .update(cx, |l, cx| l.answer_bench_rerun(start, cx));
    }
    pub(super) fn notice(
        &mut self,
        s: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) {
        self.frame.message = Some(
            s.text(crate::model_language(
                self.appearance.read(cx).snapshot().language,
            ))
            .to_owned()
            .into(),
        );
        self.last_notice = Some(s.clone());
        cx.emit(RunPanelEvent::Notice(s));
        cx.notify();
    }
}
/// One round of a running loop with its total: known, given by the run, or unknown because no
/// plan of the run's bytes is at hand (`모름(이유)`, ux.md 3; never a bare count).
fn round_text(lang: hbs_ui::UiLanguage, round: u32, total: Option<Option<u32>>) -> String {
    match total {
        Some(Some(total)) => hbs_ui::ui_format!(
            lang,
            " · iteration {round} / {total}",
            " · {round}회 / {total}회"
        ),
        Some(None) => hbs_ui::ui_format!(
            lang,
            " · iteration {round} / Unknown duration or count (count given by the run)",
            " · {round}회 / 모름(실행이 정하는 횟수)"
        ),
        None => hbs_ui::ui_format!(
            lang,
            " · iteration {round} / Unknown duration or count (no plan of this run)",
            " · {round}회 / 모름(이 실행의 계획 없음)"
        ),
    }
}
fn disabled(s: &str) -> ActionState {
    ActionState::Unavailable(Arc::from(s))
}
/// [정지]'s judgment in `lang`: of the run `current` with its debug toolbar `debug`, or, with no
/// run in progress, of the plan replay `replay`.
fn stop_state_in(
    lang: hbs_ui::UiLanguage,
    current: Option<&hbs_runs::RunView>,
    debug: Option<&crate::DebugFrame>,
    replay: Option<&crate::ReplayFrame>,
) -> ActionState {
    // The first accepted stop goes through cleanup; the second skips cleanup and goes to the
    // safe sequence. Stop stays on until the engine has accepted that one too (ux 7).
    // A sent stop whose reply has not come takes no other stop (one at a time): Stop is off
    // with that reason until the engine answers. A run that is starting has no engine run
    // to stop yet.
    let stop = match current {
        Some(r) if r.phase != Phase::Ended && r.stop_pending => {
            disabled(AWAITING_ENGINE.text(lang))
        }
        _ => match (debug, current.map(|r| (r.phase, r.stops))) {
            (Some(frame), _) => frame.stop.clone(),
            (None, Some((Phase::Running, _))) => ActionState::Enabled,
            (None, Some((Phase::StopRequested, AcceptedStops::SkippingCleanup))) => {
                disabled(STOP_ALREADY_REQUESTED.text(lang))
            }
            (None, Some((Phase::StopRequested, _))) => ActionState::Enabled,
            (None, Some((Phase::Starting, _))) => {
                disabled(hbs_schema::language::StatusWord::Starting.label_with(lang.labels()))
            }
            _ => disabled(lang.label("no run to stop", "정지할 실행 없음")),
        },
    };
    let in_progress = current.is_some_and(|r| r.phase != Phase::Ended);
    match replay {
        Some(replay) if !in_progress => replay.stop.clone(),
        _ => stop,
    }
}
/// The panel's first line while there is no run: the target of the next run, labelled as the
/// settings label it (FR-ALL-11).
fn next_target(lang: hbs_ui::UiLanguage, target: Option<hbs_workspace::Target>) -> SharedString {
    match target {
        Some(hbs_workspace::Target::Simulation) => {
            lang.label("Target · Simulation run", "대상 · 시뮬레이션 실행")
        }
        Some(hbs_workspace::Target::Bench) => lang.label("Target · Bench run", "대상 · 벤치 실행"),
        None => lang.label("Target not selected", "대상을 고르지 않음"),
    }
    .into()
}
/// Why Stop is off while the stop the person sent awaits the engine's reply (ux 3, the bench
/// request axis: the same meaning).
pub(crate) const AWAITING_ENGINE: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("awaiting engine response", "엔진 응답 대기");
/// Why Stop is off once the engine accepted the second stop, of a debug run or not (ux 7,
/// S3-C decisions 93.3).
pub(crate) const STOP_ALREADY_REQUESTED: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("stop already requested", "정지가 이미 요청됨");
/// Whether the action the frame `shown` shows is on, as its button shows it: `off` is its
/// reason in both languages, made in `show` with that frame (`RunPanel::off_reasons`).
fn available(
    shown: Option<&ActionState>,
    off: Option<&hbs_schema::language::LocalizedText>,
) -> Result<(), RunPanelError> {
    match (shown, off) {
        (None, _) => Err(error(crate::words(|lang| {
            lang.label("Searching", "찾는 중")
        }))),
        (Some(_), Some(reason)) => Err(error(reason.clone())),
        (Some(_), None) => Ok(()),
    }
}
/// The reason of an action that is off in both languages, from its judgment in each
/// (`state_in`); `None` while it is on.
fn off_reason(
    state_in: impl Fn(hbs_ui::UiLanguage) -> ActionState,
) -> Option<hbs_schema::language::LocalizedText> {
    let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
        match state_in(lang) {
            ActionState::Enabled => None,
            ActionState::Unavailable(reason) => Some(reason.to_string()),
        }
    });
    Some(hbs_schema::language::LocalizedText {
        english: english?,
        korean: korean?,
    })
}
pub(super) fn button_text(
    lang: hbs_ui::UiLanguage,
    label: &str,
    s: Option<&ActionState>,
) -> String {
    match s {
        Some(ActionState::Enabled) => label.into(),
        Some(ActionState::Unavailable(r)) => hbs_ui::ui_format!(
            lang,
            "{label} · Unavailable ({r})",
            "{label} · 쓸 수 없음({r})"
        ),
        None => hbs_ui::ui_format!(lang, "{label} · Searching", "{label} · 찾는 중"),
    }
}
impl EventEmitter<RunPanelEvent> for RunPanel {}
impl EventEmitter<crate::OperationStep> for RunPanel {}
/// The panel shows the confirmation of a rerun (Ctrl+Shift+F5) and has moved focus into it: the
/// host brings the panel forward, or the prompt stays hidden behind another panel (FR-UXB-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevealReview;
impl EventEmitter<RevealReview> for RunPanel {}
/// [실행] or [디버그] of the panel's head was pressed (contract change UXR-C2, `ux.md` 7): the
/// host runs the direct start's command (`실행: 디버그 없이 실행`, `디버그: 디버그 시작`) the way
/// its key does, through the same judgment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartEntry {
    pub debug: bool,
}
impl EventEmitter<StartEntry> for RunPanel {}
/// [결과 보기] of a finished run was pressed: the host brings the results panel forward with
/// the focus in it (FX-RES, FR-UXB-33). The results view shows the finished run's record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShowResults;
impl EventEmitter<ShowResults> for RunPanel {}
impl Focusable for RunPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus[0].clone()
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PanelTab {
    Inspect,
    Breakpoints,
    Output,
}
struct RunTools {
    panel: Entity<RunPanel>,
    _updated: Subscription,
}
impl Render for RunTools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The host's judgment of the direct start's entries is the value it last gave: nothing
        // is asked while the head draws (package UXR-FIN2: a judgment asked here read the shell,
        // which may be in its own update when a frame is drawn).
        self.panel.update(cx, |v, cx| {
            let lang = v.appearance.read(cx).snapshot().language;
            let reasons = [false, true].map(|debug| v.start_entry_reason(debug, lang));
            v.toolbar(reasons, cx)
        })
    }
}
/// Why an action of the panel (its stop, its rerun, a debug control) cannot run now, as its
/// button says it in `lang`: `쓸 수 없음(이유)`, `찾는 중` while the state is not known, `None`
/// while it can run. The panel's More menu says the same (package UXR-VIS fix 1).
pub fn action_reason(
    lang: hbs_ui::UiLanguage,
    state: Option<&ActionState>,
) -> Option<SharedString> {
    reason(lang, state)
}

pub(crate) fn reason(
    lang: hbs_ui::UiLanguage,
    state: Option<&ActionState>,
) -> Option<SharedString> {
    match state {
        Some(ActionState::Enabled) => None,
        Some(ActionState::Unavailable(r)) => {
            Some(hbs_ui::ui_format!(lang, "Unavailable ({r})", "쓸 수 없음({r})").into())
        }
        None => Some(lang.label("Searching", "찾는 중").into()),
    }
}
impl RunPanel {
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_tools = true;
        let panel = cx.entity();
        cx.notify();
        cx.new(|cx| RunTools {
            _updated: cx.observe(&panel, |_, _, cx| cx.notify()),
            panel,
        })
        .into()
    }
    pub fn select_tab(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.notify();
    }
    pub fn show_results(&mut self, cx: &mut Context<Self>) {
        if self
            .snapshot
            .current
            .as_ref()
            .is_some_and(|r| r.phase == Phase::Ended)
        {
            cx.emit(ShowResults);
        }
    }
    /// The head's state and actions; `start` is why [실행] and [디버그] are off (`None`: on).
    fn toolbar(
        &self,
        start: [Option<SharedString>; 2],
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let d = self.frame.debug.as_ref();
        // The state the header shows comes first and the actions after it (review L11): a
        // narrow header hides whole actions from the end, never the state, and every action is
        // also in the panel's More menu (the Debug menu's commands, Stop and Rerun last).
        let style = self.appearance.read(cx).snapshot();
        let separator = || {
            div()
                .w(gpui::px(style.metrics.line()))
                .h(gpui::px(style.metrics.icon_size()))
                .mx(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .bg(style.theme.color(hbs_ui::theme::Token::BorderVariant))
        };
        let mut bar = style.header_tools();
        bar = bar.children(self.toolbar_state(cx)).child(separator());
        if self.replay_frame.is_some() {
            bar = bar.children(self.replay_toolbar(cx));
        } else {
            bar = bar.children(self.debug_toolbar(cx));
        }
        bar = bar.child(separator());
        let drawn = d
            .filter(|_| self.run_in_progress())
            .map(|d| (d.id, d.observation.token));
        for (i, id, label, icon, key, state) in [
            (
                1,
                "run-stop",
                lang.label("Stop", "정지"),
                Icon::Square,
                self.shown_keys[0].clone(),
                self.frame.stop.as_ref(),
            ),
            (
                2,
                "run-rerun",
                lang.label("Rerun last", "마지막 실행 다시"),
                Icon::Rerun,
                self.shown_keys[1].clone(),
                self.frame.rerun.as_ref(),
            ),
        ] {
            let v = cx.weak_entity();
            bar = bar.child(
                Button::new(
                    id,
                    match &key {
                        Some(key) => format!("{label}  {key}"),
                        None => label.to_owned(),
                    },
                    &self.focus[i],
                    self.appearance.clone(),
                )
                .icon_only(icon)
                .disabled_reason(reason(lang, state))
                .on_activate(move |w, cx| {
                    let _ = v.update(cx, |v, cx| {
                        let result = if i == 2 {
                            v.rerun(w, cx)
                        } else if let Some((id, token)) = drawn {
                            v.send_debug(id, token, hbs_runs::DebugOperation::Stop, cx)
                        } else {
                            v.stop(w, cx)
                        };
                        if let Err(e) = result {
                            v.notice(crate::words(|lang| e.text(lang)), cx);
                        }
                    });
                }),
            );
        }
        // The direct start's entries last (contract change UXR-C2): [실행] and [디버그], off
        // with the host's reason, the same as their commands' and keys'. A narrow header hides
        // them before Stop; they are in the panel's More menu too.
        bar = bar.child(separator());
        for (i, debug, id, label, icon) in [
            (
                0,
                false,
                "run-start-direct",
                lang.label("Run", "실행"),
                Icon::Run,
            ),
            (
                1,
                true,
                "run-debug-direct",
                lang.label("Debug", "디버그"),
                Icon::StepInto,
            ),
        ] {
            let v = cx.weak_entity();
            let key = self.start_keys[i].clone();
            bar = bar.child(
                Button::new(
                    id,
                    match &key {
                        Some(key) => format!("{label}  {key}"),
                        None => label.to_owned(),
                    },
                    &self.start_focus[i],
                    self.appearance.clone(),
                )
                .icon_only(icon)
                .disabled_reason(start[i].clone())
                .on_activate(move |_, cx| {
                    let _ = v.update(cx, |_, cx| cx.emit(StartEntry { debug }));
                }),
            );
        }
        bar.into_any_element()
    }
    /// The run's state in the header: the walk's or the debug position, or the run's state word.
    fn toolbar_state(&self, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        let lang = self.appearance.read(cx).snapshot().language;
        let d = self.frame.debug.as_ref();
        let mut bar: Vec<gpui::AnyElement> = Vec::new();
        if let Some(replay) = &self.replay_frame {
            bar.push(crate::status_label(
                lang,
                replay.position.clone(),
                if replay.stale {
                    Icon::Refresh
                } else {
                    Icon::Info
                },
                &self.appearance,
                true,
            ));
        } else if let Some(debug) = d {
            bar.push(crate::status_label(
                lang,
                debug.position.clone(),
                if self.clock.is_some()
                    || matches!(debug.observation.state, Known::Known(state) if state.is_halt())
                {
                    Icon::Warning
                } else {
                    Icon::Info
                },
                &self.appearance,
                true,
            ));
            bar.extend(
                debug
                    .bench_power
                    .iter()
                    .chain(&debug.remaining)
                    .map(|t| crate::label(lang, t.clone(), Icon::Warning, &self.appearance)),
            );
        }
        if d.is_none() && self.replay_frame.is_none() {
            let state =
                self.frame.status.as_deref().unwrap_or(
                    hbs_schema::language::StatusWord::NoActiveRun.label_with(lang.labels()),
                );
            // A run's state at rest, 「진행 중인 실행 없음」 and the like, is neutral, not the
            // accent (review L16, ADR 0052 decision 5); the words and the icon stay.
            bar.push(crate::rest_chip(
                lang,
                state.to_owned(),
                Icon::Info,
                &self.appearance,
            ));
        }
        bar
    }
}
impl Render for RunPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let style = self.appearance.read(cx).snapshot();
        // The Output tab behind another tab or under the confirmation is not drawn: its bar
        // holds no frame of an earlier paint.
        if self.tab != PanelTab::Output {
            self.console.read(cx).hidden();
        }
        if let Some(surface) = crate::review::surface(
            true,
            &self.launch,
            &self.appearance,
            &self.focus[0],
            &self.focus[1],
            cx,
        ) {
            self.console.read(cx).hidden();
            return surface;
        }
        let status = self
            .frame
            .status
            .as_deref()
            .unwrap_or(hbs_schema::language::StatusWord::NoActiveRun.label_with(lang.labels()));
        // The run's state words and their icon level are the run's (`RunView::state_tone`), as
        // the monitor's head draws them (FX-SIMMON fix F3).
        let icon = match self.snapshot.current.as_deref().map(|run| run.state_tone()) {
            Some(hbs_runs::RunTone::Warning) => Icon::Warning,
            Some(hbs_runs::RunTone::Error) => Icon::Error,
            Some(hbs_runs::RunTone::Info) | None => Icon::Info,
        };
        let (status, icon) = match &self.frame.debug {
            Some(debug)
                if self.frame.phase == Some(Phase::Running)
                    && matches!(debug.observation.state, Known::Known(state) if state.is_halt()) =>
            {
                (debug.state.as_str(), Icon::Warning)
            }
            _ => (status, icon),
        };
        let path = self
            .frame
            .dut
            .as_ref()
            .map(|p| p.to_string_lossy().to_string());
        let profile = path
            .as_ref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .map(|n| n.to_string_lossy())
            .map(|name| name.strip_suffix(".dut.toml").unwrap_or(&name).to_owned())
            .unwrap_or_else(|| {
                lang.label("No DUT profile selected", "DUT 프로필을 고르지 않음")
                    .to_owned()
            });
        let active_profile = self
            .snapshot
            .current
            .as_ref()
            .and_then(|r| r.request.profile_chain.first())
            .and_then(|p| p.path.file_name())
            .and_then(|n| n.to_str());
        let key_width = hbs_ui::metrics::KeyWidth::Short;
        let run = style
            .section(lang.label("Run", "실행"))
            .child(
                style.section_row_with_label_width(
                    lang.label("Kind", "종류"),
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .min_w_0()
                        .child(hbs_ui::painted_text(self.frame.stage.clone()).flex_none())
                        .children(
                            self.frame.suite.clone().map(|suite| {
                                hbs_ui::painted_text(format!(" · {suite}")).flex_none()
                            }),
                        )
                        .children(active_profile.map(|p| {
                            div()
                                .min_w(style.metrics.scaled_px(PROFILE_NAME_MIN_WIDTH))
                                .flex_1()
                                .child(
                                    hbs_ui::TruncatedLabel::new(
                                        "run-profile-name",
                                        format!(" · {}", p.strip_suffix(".dut.toml").unwrap_or(p)),
                                        self.appearance.clone(),
                                    )
                                    .with_tooltip(p.to_owned()),
                                )
                        })),
                    key_width,
                ),
            )
            .child(style.section_row_with_label_width(
                lang.label("State", "상태"),
                crate::label(lang, status.to_owned(), icon, &self.appearance),
                key_width,
            ))
            .when_some(self.frame.debug.as_ref(), |section, debug| {
                section.child(
                    style.section_row_with_label_width(
                        lang.label("Clock", "시계"),
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(gpui::px(style.metrics.space()))
                            .child(
                                hbs_ui::painted_text(debug.time.clone())
                                    .flex_none()
                                    .whitespace_nowrap(),
                            )
                            .children(debug.clock_suffix.clone().map(|clock| {
                                hbs_ui::painted_text(clock)
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                            })),
                        key_width,
                    ),
                )
            })
            .when_some(self.replay_frame.as_ref(), |section, replay| {
                // The position word is the plan's, made in one place (`hbs_plan::words`,
                // BB3-FIX-REST after BB3-UI F6).
                let key = hbs_workspace::plan_words::POSITION.label_with(lang.labels());
                let clock = replay.clock.clone();
                section.child(
                    style
                        .section_row_with_label_width(key, replay.clock.clone(), key_width)
                        .debug_selector(move || format!("run-plan-row:{key} · {clock}")),
                )
            });
        // Places on one axis share one key with a line each (review L9); every place keeps its
        // words and its selector.
        let mut groups: Vec<(SharedString, Vec<(usize, &PositionRow)>)> = Vec::new();
        for (i, row) in self.positions.iter().enumerate() {
            match groups.last_mut() {
                Some((axis, rows)) if *axis == row.axis => rows.push((i, row)),
                _ => groups.push((row.axis.clone(), vec![(i, row)])),
            }
        }
        let run = run.children(groups.into_iter().map(|(axis, rows)| {
            style.section_row_with_label_width(
                axis,
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .children(rows.into_iter().map(|(i, row)| {
                        let position = row.full.clone();
                        div()
                            .debug_selector(move || format!("run-position:{position}"))
                            .min_w_0()
                            .flex()
                            .child(
                                hbs_ui::TruncatedLabel::new(
                                    ("run-position", i),
                                    row.place.clone(),
                                    self.appearance.clone(),
                                )
                                .with_tooltip(row.full.clone()),
                            )
                    })),
                key_width,
            )
        }));
        let profile_row = |index, file: &str, state: SharedString, icon, width| {
            let name = file.strip_suffix(".dut.toml").unwrap_or(file).to_owned();
            let file: SharedString = file.to_owned().into();
            let look = self.appearance.clone();
            style
                .section_row_with_label_width(name, crate::label(lang, state, icon, &look), width)
                .id(("run-profile", index))
                .tooltip(move |_, cx| {
                    cx.new(|cx| hbs_ui::Tooltip::new(file.clone(), look.clone(), cx))
                        .into()
                })
        };
        let profiles = style
            .section_with_hint(
                lang.label("DUT profiles", "DUT 프로필"),
                self.series_lines.first().map(|(_, count, _)| count.clone()),
            )
            .when(self.series_lines.is_empty(), |d| {
                if let Some(file) = active_profile {
                    d.child(profile_row(
                        0usize,
                        file,
                        status.to_owned().into(),
                        icon,
                        key_width,
                    ))
                } else {
                    d.child(
                        div()
                            .min_h(gpui::px(style.metrics.section_row_height()))
                            .px(style.section_text_inset())
                            .flex()
                            .items_center()
                            .child(
                                hbs_ui::TruncatedLabel::new(
                                    "idle-dut-profile",
                                    profile.clone(),
                                    self.appearance.clone(),
                                )
                                .with_tooltip(path.clone().unwrap_or_else(|| profile.clone())),
                            ),
                    )
                }
            })
            .children(self.series_lines.iter().skip(1).enumerate().map(
                |(i, (file, state, icon))| profile_row(i, file, state.clone(), *icon, key_width),
            ));
        // While no width was dragged the column has the mock's share: a drag starts from the
        // width the last frame painted (package UXR-WORK).
        if self.summary_width.is_none()
            && let Some(painted) =
                hbs_ui::split::column_width_of_px(style.metrics, self.summary_painted.get())
        {
            let extent = hbs_ui::split::column_extent(painted, SUMMARY_MIN_WIDTH as u32);
            self.summary_split
                .update(cx, |split, cx| split.set_extent(extent, cx));
        }
        let painted = std::rc::Rc::clone(&self.summary_painted);
        let summary = div()
            .relative()
            .debug_selector(|| "run-summary-column".into())
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| painted.set(f32::from(bounds.size.width)),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .map(|column| match self.summary_width {
                Some(width) => column.w(hbs_ui::split::column_px(style.metrics, width)),
                None => column.w(gpui::relative(SUMMARY_SHARE)),
            })
            .min_w(style.metrics.scaled_px(SUMMARY_MIN_WIDTH))
            .max_w(gpui::px(style.metrics.rem_pixels(SUMMARY_MAX_WIDTH_REM)))
            .min_h_0()
            .child(
                div()
                    .id("run-summary")
                    .size_full()
                    .track_scroll(&self.summary_scroll)
                    .overflow_y_scroll()
                    // The mock's inset and gaps around the sections (review L9), then the
                    // status lines under them in the one form of the kit (review L10).
                    .child(style.section_stack().child(run).child(profiles))
                    // The end facts stand under the verdicts' summary, in whatever tab the right
                    // side shows (contract change UXR-C2, `ux.md` 7; before, in Output only).
                    .children(
                        self.started_by
                            .iter()
                            .chain(self.end_summary.iter())
                            .chain(self.end_facts.iter())
                            .map(|(text, icon)| {
                                crate::label(lang, text.clone(), *icon, &self.appearance)
                            })
                            .chain(self.frame.message.clone().map(|text| {
                                crate::label(lang, text, Icon::Warning, &self.appearance)
                            }))
                            .map(|line| style.status_line().child(line)),
                    ),
            )
            .child(self.summary_bar.element(style));
        let stop_table = self
            .inspection
            .rows
            .first()
            .is_some_and(|row| row.kind == crate::InspectRowKind::Stop);
        let details = div()
            .debug_selector(|| "run-tabs-column".into())
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                style.panel_tabs().children(
                    [
                        (
                            PanelTab::Inspect,
                            lang.label("Inspect", "들여다보기").to_owned(),
                        ),
                        (
                            PanelTab::Breakpoints,
                            format!(
                                "{} {}",
                                lang.label("Breakpoints", "중단점"),
                                self.breakpoints.read(cx).rows().len()
                            ),
                        ),
                        (PanelTab::Output, lang.label("Output", "출력").to_owned()),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (tab, name))| {
                        let view = cx.weak_entity();
                        Button::new(
                            ("run-panel-tab", i),
                            name,
                            &self.tab_focus[i],
                            self.appearance.clone(),
                        )
                        .kind(hbs_ui::ButtonKind::PanelTab)
                        .selected(tab == self.tab)
                        .on_activate(move |_, cx| {
                            let _ = view.update(cx, |v, cx| {
                                v.select_tab(tab, cx);
                            });
                        })
                    }),
                ),
            )
            .child(match self.tab {
                PanelTab::Breakpoints => div()
                    .flex_1()
                    .min_h_0()
                    .child(self.breakpoints.clone())
                    .into_any_element(),
                PanelTab::Output => div()
                    .flex_1()
                    .min_h_0()
                    .child(self.console.clone())
                    .into_any_element(),
                PanelTab::Inspect => div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("debug-inspect")
                            .size_full()
                            .track_scroll(&self.inspect_vertical_scroll)
                            .flex()
                            .flex_col()
                            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                            .pb(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            // UXR-W3J: the section `멈춘 까닭` heads the tab (ux 7.2); one line
                            // when the engine reported no cause, else the table (UXR-T1).
                            .children(
                                self.inspection.lines[..self.inspection.stop_rows]
                                    .iter()
                                    .enumerate()
                                    .filter(|_| !stop_table)
                                    .map(|(i, (t, _))| {
                                        div().flex_none().px(style.metrics.start_line()).child(
                                            hbs_ui::TruncatedLabel::new(
                                                ("inspect-stop", i),
                                                t.clone(),
                                                self.appearance.clone(),
                                            )
                                            .secondary(),
                                        )
                                    }),
                            )
                            .when(!self.inspection.rows.is_empty(), |d| {
                                d.child(self.inspect_rows.clone())
                            })
                            .when(
                                !self.inspection.readings.is_empty()
                                    || !self.inspection.unknown_targets.is_empty(),
                                |d| {
                                    d.child(
                                        div()
                                            .flex_none()
                                            .px(style.metrics.start_line())
                                            .child(self.inspect_table(style, window)),
                                    )
                                },
                            )
                            .children(
                                self.inspection
                                    .lines
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, _)| {
                                        *i >= self.inspection.stop_rows
                                            && !self.inspection.name_lines.contains(i)
                                            && !self
                                                .inspection
                                                .unknown_targets
                                                .iter()
                                                .any(|(t, _)| t == i)
                                            && !(self.inspection.first_reading
                                                ..self.inspection.first_reading
                                                    + self.inspection.readings.len())
                                                .contains(i)
                                    })
                                    .map(|(i, (t, _))| {
                                        let label = hbs_ui::TruncatedLabel::new(
                                            ("inspect-note", i),
                                            t.clone(),
                                            self.appearance.clone(),
                                        )
                                        .secondary()
                                        .color(hbs_ui::theme::Token::TextMuted);
                                        div()
                                            .flex_none()
                                            .px(style.metrics.start_line())
                                            .child(label)
                                    }),
                            )
                            .when(
                                self.inspection.lines.is_empty() && self.positions.is_empty(),
                                |d| {
                                    d.child(style.empty_state(
                                        lang.label("No halt inspection", "멈춤 들여다보기 없음"),
                                    ))
                                },
                            ),
                    )
                    .child(self.inspect_vertical_bar.element(style))
                    .into_any_element(),
            });
        focus_scope("run-panel", &self.focus[0], style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            // Undocked, the head is drawn here with the host's last judgment (the app docks the
            // head, `header_tools`).
            .when(!self.docked_tools, |body| {
                let reasons = [false, true].map(|debug| self.start_entry_reason(debug, lang));
                body.child(self.toolbar(reasons, cx))
            })
            .children(self.person_area(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(summary)
                    // The line between the columns is the splitter's (package UXR-WORK).
                    .child(
                        div()
                            .debug_selector(|| "run-summary-split".into())
                            .flex_shrink_0()
                            .h_full()
                            .child(self.summary_split.clone()),
                    )
                    .child(details),
            )
            .into_any_element()
    }
}

/// The summary column's share of the panel, the mock's (39 %), its least width at the default UI
/// size and its greatest in rem: column widths, not spacing steps.
const SUMMARY_SHARE: f32 = 0.39;

impl RunPanel {
    /// The width a person dragged the summary column to, in DIP at the default UI size (package
    /// UXR-WORK, `ux.md` 1); `None` while it has its first width.
    pub fn summary_width(&self) -> Option<u32> {
        self.summary_width
    }

    /// The splitter after the summary column: a person drags it, or moves it with its keys.
    pub fn summary_split(&self) -> Entity<hbs_ui::split::Splitter> {
        self.summary_split.clone()
    }

    /// Gives the summary column the width the UI state kept (package UXR-WORK); `None` is the
    /// first width. The column keeps its least and greatest width.
    pub fn set_summary_width(&mut self, width: Option<u32>, cx: &mut Context<Self>) {
        let least = SUMMARY_MIN_WIDTH as u32;
        let width = width.map(|width| width.max(least));
        self.summary_width = width;
        let extent = hbs_ui::split::column_extent(width.unwrap_or(least), least);
        self.summary_split
            .update(cx, |split, cx| split.set_extent(extent, cx));
        cx.notify();
    }
}
const SUMMARY_MIN_WIDTH: f32 = 257.;
const SUMMARY_MAX_WIDTH_REM: f32 = 32.;
/// The least width of the profile's name in the Kind row before it wraps, at the default UI size.
const PROFILE_NAME_MIN_WIDTH: f32 = 48.;
