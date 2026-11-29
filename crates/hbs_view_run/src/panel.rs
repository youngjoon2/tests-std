use crate::{
    ActionState, RunFrame, RunPanelError, RunPanelEvent, RunServices,
    launch::{Launch, LaunchEvent, error},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Subscription, Window, div, prelude::*,
};
use hbs_runs::{AcceptedStops, FrameKind, Known, Phase, RunsEvent, RunsSnapshot};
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
    positions: Arc<[gpui::SharedString]>,
    rounds: Option<crate::LoopRounds>,
    /// The facts of the finished run's record beside its status (judgment D-1), made from
    /// `end_basis` when the outcome or the language changes, never while drawing.
    end_facts: Arc<[(SharedString, Icon)]>,
    /// The verdicts of the finished run's record counted (FX-RES), made with `end_facts`.
    end_summary: Option<(SharedString, Icon)>,
    end_basis: Option<(Arc<hbs_runs::RunOutcome>, hbs_ui::UiLanguage)>,
    /// The runs of a choice of several DUT profiles (FX-START, judgment D-28), made in `show`
    /// from `series_basis` when it changes.
    series_lines: Arc<[(SharedString, Icon)]>,
    series_basis: Option<SeriesBasis>,
    /// The focus of [결과 보기] (FX-RES).
    results_focus: FocusHandle,
    /// The inspection of the run's halt (FX-LIVE), made in `show`; empty unless halted.
    inspection: Arc<[(SharedString, Icon)]>,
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
    _subscriptions: Vec<Subscription>,
}

/// The panel's places in the Tab order, after its own `tab_index` (FX-ASK3 F2): no two handles
/// share one. The panel's own nine, [결과 보기], the breakpoint list and its three buttons, then
/// the answers of a person line.
const RESULTS_TAB: isize = 9;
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
                        cx.notify();
                    }
                    LaunchEvent::Failed(msg) => this.notice(msg.clone(), cx),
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
            results_focus: focus_handle(tab_index + RESULTS_TAB, cx),
            inspection: Arc::from([]),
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
            },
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
        self.positions.clone()
    }
    /// The facts of the finished run's record the panel shows under its status, with their
    /// icons (judgment D-1, FX-STOP's request 3): each test a person's stop cut
    /// (`중단(정지) · <제목>`), each selected test it left unrun (`미평가(정지) · <제목>`), each
    /// node error (`노드 오류 · <파일> · 줄 <n> · <단계> · <원인>`) and each accepted stop
    /// (`정지 · <파일> · 줄 <n>`, `두 번째 정지 · 위치 없음`). At most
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
        self.series_lines.clone()
    }
    /// The live inspection of the run's debug halt, with its icons (FX-LIVE, FR-GAP-5, FR-UXB-1;
    /// design 8 "실시간 들여다보기"): each held resource with its line
    /// (`잡고 있는 자원 · main · 상태 쌍 output · 놓는 동작 off · 테스트 · <파일> · 줄 8`), each debugger
    /// target's last `state` read or why it is not known (`타깃 상태 · 쓸 수 없음(이 실행에 디버거
    /// 역할 없음)`), each armed observer with the start of its interval, and the last value of each
    /// role reading of the run's monitor with its origin, source and age (`역할 읽기 · <역할>.<읽기>.
    /// <필드> · <값> · <출처> · <원천> · 나이 <n> · <시계> 시계`). Empty while the run is not halted.
    pub fn inspection(&self) -> Arc<[(SharedString, Icon)]> {
        self.inspection.clone()
    }
    /// The host's answer to how many rounds each loop around a running line has
    /// ([`crate::LoopRounds`]): the iteration of a running frame is shown with its total.
    pub fn set_loop_rounds(&mut self, rounds: crate::LoopRounds, cx: &mut Context<Self>) {
        self.rounds = Some(rounds);
        let _ = self.show(self.snapshot.clone(), cx);
    }
    /// The host's wording of who started a run (contract 59, 8): the panel shows its row
    /// (`시작 · AI 에이전트 · …`) under the run's DUT profile, as the results do.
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
    pub fn start_for_operation(
        &mut self,
        start: crate::OperationStart,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        if let Some(reason) = self.start_reason(cx) {
            return Err(RunPanelError::Unavailable(reason));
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
        let start = match self.start_reason_in(lang, &snapshot, cx) {
            Some(reason) => disabled(&reason),
            None => ActionState::Enabled,
        };
        let debug = current.and_then(|r| crate::debug_controls::frame(lang, r));
        // A run takes the debug keys from a plan replay: the replay ends and the position is the
        // run's (FX-REPLAY). Without a run in progress the stop ends the replay.
        let in_progress = current.is_some_and(|r| r.phase != Phase::Ended);
        let replay_ended = in_progress && self.replaying.take().is_some();
        self.replay_frame = self.replay_frame_in(lang);
        let stop = stop_state_in(lang, current, debug.as_ref(), self.replay_frame.as_ref());
        // A rerun runs the last DUT and target or nothing: one the workspace no longer has is
        // off with the last run's DUT and target, before the key is pressed (FR-UXB-28).
        let context = self.services.context.read(cx).snapshot();
        let rerun = match snapshot.last.as_deref() {
            None => disabled(lang.label("No previous run", "마지막 실행 없음")),
            Some(last) => match crate::launch::rerun_differs(lang, last, &context) {
                Some(reason) => disabled(&reason),
                None => start.clone(),
            },
        };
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
                            Known::Known(FrameKind::Test) => lang.label("Test", "테스트"),
                            Known::Known(FrameKind::Group) => lang.label("Group", "그룹"),
                            Known::Known(FrameKind::Step) => "step",
                            Known::Unrecognized(word) => {
                                return hbs_ui::ui_format!(
                                    lang,
                                    "Value unknown to this version {word} · {}",
                                    "이 버전이 모르는 값 {word} · {}",
                                    f.title
                                )
                                .into();
                            }
                        };
                        // The file and line of the frame (FR-UXB-26), then each round with the
                        // loop's total (FR-GAP-20 (3)): `iteration 37 / 1000`, `37회 / 1000회`.
                        let mut label = hbs_ui::ui_format!(
                            lang,
                            "Running · {kind} · {} · {}",
                            "실행 중 · {kind} · {} · {}",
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
                        label.into()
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
        self.inspection = current.map_or_else(
            || Arc::from([]),
            |r| crate::inspection::lines(lang, r, &st, self.registry.as_deref()),
        );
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
        let snapshot = self.services.runs.read(cx).snapshot();
        let [english, korean] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| self.start_reason_in(lang, &snapshot, cx));
        Some(hbs_schema::language::LocalizedText {
            english: english?,
            korean: korean?,
        })
    }
    /// [시작]'s judgment in `lang` over the runs snapshot `snapshot`.
    fn start_reason_in(
        &self,
        lang: hbs_ui::UiLanguage,
        snapshot: &RunsSnapshot,
        cx: &App,
    ) -> Option<String> {
        let phase = snapshot.current.as_deref().map(|r| r.phase);
        let station = self.services.station.read(cx);
        let st = station.snapshot();
        if phase.is_some_and(|p| p != Phase::Ended) || self.launch.read(cx).work.is_some() {
            Some(
                lang.label("Another run is in progress", "다른 실행이 진행 중임")
                    .to_owned(),
            )
        } else if !station.can_attempt_launch()
            && let Err(e) = &st.engine
        {
            Some(e.message_in(crate::model_language(lang)))
        } else if !matches!(
            st.session,
            SessionState::Idle | SessionState::Ended(_) | SessionState::Ready
        ) {
            Some(
                lang.label("Engine session open", "엔진 세션이 열려 있음")
                    .to_owned(),
            )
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
        let [english, korean] =
            [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
                let debug = current.and_then(|r| crate::debug_controls::frame(lang, r));
                let replay = self.replay_frame_in(lang);
                match stop_state_in(lang, current, debug.as_ref(), replay.as_ref()) {
                    ActionState::Enabled => None,
                    ActionState::Unavailable(reason) => Some(reason.to_string()),
                }
            });
        Some(hbs_schema::language::LocalizedText {
            english: english?,
            korean: korean?,
        })
    }
    pub fn stop(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Result<(), RunPanelError> {
        // The key and the command answer as the button shows: off, with its reason.
        available(self.frame.stop.as_ref())?;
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
                    lang.label("No run to stop", "정지할 실행 없음")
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
        available(self.frame.rerun.as_ref())?;
        let last = self.snapshot.last.as_ref().ok_or_else(|| {
            error(crate::words(|lang| {
                lang.label("No previous run", "마지막 실행 없음")
            }))
        })?;
        let choices = self.snapshot.last_choices.clone();
        self.launch.update(cx, |l, cx| l.rerun(last, &choices, cx))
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
            _ => disabled(lang.label("No run to stop", "정지할 실행 없음")),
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
    hbs_ui::UiPhrase::new("Awaiting engine response", "엔진 응답 대기");
/// Why Stop is off once the engine accepted the second stop, of a debug run or not (ux 7,
/// S3-C decisions 93.3).
pub(crate) const STOP_ALREADY_REQUESTED: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Stop already requested", "정지가 이미 요청됨");
fn available(s: Option<&ActionState>) -> Result<(), RunPanelError> {
    match s {
        Some(ActionState::Enabled) => Ok(()),
        Some(ActionState::Unavailable(r)) => Err(error(hbs_schema::language::LocalizedText::same(
            r.to_string(),
        ))),
        None => Err(error(crate::words(|lang| {
            lang.label("Searching", "찾는 중")
        }))),
    }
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
impl Render for RunPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.appearance.read(cx).snapshot().language;
        let style = self.appearance.read(cx).snapshot();
        if let Some(surface) = crate::review::surface(
            true,
            &self.launch,
            &self.appearance,
            &self.focus[0],
            &self.focus[1],
            cx,
        ) {
            return surface;
        }
        let mut toolbar = div().flex().flex_wrap();
        let cells = [
            (lang.label("Start", "시작"), self.frame.start.as_ref()),
            (lang.label("Stop", "정지"), self.frame.stop.as_ref()),
            (
                lang.label("Rerun last", "마지막 실행 다시"),
                self.frame.rerun.as_ref(),
            ),
        ];
        // A finished run's results are one press away (FX-RES, FR-UXB-33): the host brings the
        // results panel forward, which shows that run's record.
        let ended = self
            .snapshot
            .current
            .as_deref()
            .is_some_and(|run| run.phase == Phase::Ended);
        for (i, (label, state)) in cells.into_iter().enumerate() {
            let this = cx.weak_entity();
            // The token drawn is the one the press sends; a finished run's last report sends
            // nothing (its Stop is off, or the plan replay's).
            let drawn = self
                .frame
                .debug
                .as_ref()
                .filter(|_| self.run_in_progress())
                .map(|d| (d.id, d.observation.token));
            toolbar = toolbar.child(
                Button::new(
                    ["run-start", "run-stop", "run-rerun"][i],
                    button_text(lang, label, state),
                    &self.focus[i],
                    self.appearance.clone(),
                )
                .disabled(state != Some(&ActionState::Enabled))
                .on_activate(move |w, cx| {
                    let _ = this.update(cx, |v, cx| {
                        let result = match i {
                            0 => {
                                cx.emit(RunPanelEvent::Settings);
                                Ok(())
                            }
                            1 => match drawn {
                                Some((id, token)) => {
                                    v.send_debug(id, token, hbs_runs::DebugOperation::Stop, cx)
                                }
                                None => v.stop(w, cx),
                            },
                            _ => v.rerun(w, cx),
                        };
                        if let Err(e) = result {
                            v.notice(crate::words(|lang| e.text(lang)), cx);
                        }
                    });
                }),
            );
        }
        if ended {
            let this = cx.weak_entity();
            toolbar = toolbar.child(
                Button::new(
                    "run-results",
                    lang.label("Show results", "결과 보기"),
                    &self.results_focus,
                    self.appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = this.update(cx, |_, cx| cx.emit(ShowResults));
                }),
            );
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
        focus_scope("run-panel", &self.focus[0], style)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            // The person line the run asks now and its answers (FX-ASK2): first, as the run
            // waits for nothing else.
            .children(self.person_area(cx))
            .child(crate::label(
                lang,
                self.frame.stage.clone(),
                Icon::Info,
                &self.appearance,
            ))
            .child(
                self.frame
                    .dut
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| {
                        lang.label("No DUT profile selected", "DUT 프로필을 고르지 않음")
                            .into()
                    }),
            )
            .children(
                self.started_by
                    .iter()
                    .map(|(text, icon)| crate::label(lang, text.clone(), *icon, &self.appearance)),
            )
            .child(crate::label(
                lang,
                status.to_owned(),
                icon,
                &self.appearance,
            ))
            .children(
                self.end_summary
                    .iter()
                    .map(|(text, icon)| crate::label(lang, text.clone(), *icon, &self.appearance)),
            )
            .children(
                self.end_facts
                    .iter()
                    .map(|(text, icon)| crate::label(lang, text.clone(), *icon, &self.appearance)),
            )
            .children(
                self.series_lines
                    .iter()
                    .map(|(text, icon)| crate::label(lang, text.clone(), *icon, &self.appearance)),
            )
            .child(toolbar)
            // One source of a position at a time (FX-REPLAY): the plan replay's toolbar in place of
            // a finished run's debug toolbar; a run in progress has ended the replay.
            .children(if self.replay_frame.is_some() {
                self.replay_toolbar(cx)
            } else {
                self.debug_toolbar(cx)
            })
            .children(
                self.frame
                    .message
                    .clone()
                    .map(|text| crate::label(lang, text, Icon::Warning, &self.appearance)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!self.positions.is_empty(), |area| {
                        area.child(
                            style
                                .section(lang.label("Position", "위치"))
                                .id("debug-position")
                                .min_w_0()
                                .flex_1()
                                .overflow_y_scroll()
                                .children(self.positions.iter().cloned().map(|text| {
                                    crate::label(lang, text, Icon::Info, &self.appearance)
                                })),
                        )
                    })
                    .when(!self.inspection.is_empty(), |area| {
                        area.child(
                            style
                                .section(lang.label("Halt inspection", "멈춤 들여다보기"))
                                .id("debug-inspect")
                                .min_w_0()
                                .flex_1()
                                .overflow_y_scroll()
                                .children(self.inspection.iter().map(|(text, icon)| {
                                    crate::label(lang, text.clone(), *icon, &self.appearance)
                                })),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(self.breakpoints.clone()),
                    ),
            )
            .into_any_element()
    }
}
