//! The run, bench and safe-side operations (contract 59, 3.3 to 3.5) and the person's windows
//! they open (4.3): the arming dialog of an unarmed bench, the bench run confirmation of an
//! armed one (every bench run an operation starts passes one of the two, whatever the
//! approval), the confirmation of accepted review lines and the new project wizard.
use super::{Held, Wait, localized, phrase, text, unwritable, word};
use crate::assembly::Assembly;
use gpui::{App, AppContext, Context, Subscription};
use hbs_assist::operate::{
    Approval, Arming, CardWait, DebugAction, Fact, Facts, Operation, Outcome, RunStarted, SafeVia,
    Words,
};
use hbs_schema::language::StatusWord;
use hbs_view_bench::{BenchRunAnswer, BenchRunConfirmation, BenchRunRequest, BenchRunSelection};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The id of the bench run confirmation in the shell's dialog layer (55.5).
const BENCH_RUN_DIALOG: &str = "hbstudio.bench.run-confirm";

/// A run's start an operation asked for.
pub(in crate::assembly) struct Starting {
    /// The confirmation of accepted review lines is on the panel.
    pub(super) review: bool,
    /// The model's run once the panel started it.
    pub(super) run: Option<hbs_runs::RunId>,
    /// How the person confirmed a bench run; `None` for a simulation.
    pub(super) arming: Option<Arming>,
    pub(super) debug: bool,
}

/// One of the person's windows a held card waits on.
pub(in crate::assembly) enum Window {
    /// The arming dialog, the person's own; `sent` once the person armed and the request runs.
    Arming { sent: bool },
    /// The bench run confirmation, only this card's.
    BenchRun,
    /// The new project wizard, the person's own.
    Wizard,
}

/// What a bench operation waits for on the station.
pub(in crate::assembly) enum BenchWait {
    /// The bench panel's [연결]; `reviewed` once the person's connection review was open.
    Connect {
        reviewed: bool,
    },
    /// The bench panel's [사전 점검], with the preflight the station held before the press: its
    /// answer is a new one.
    Preflight {
        before: Option<Arc<hbs_station::BenchObservation>>,
    },
    Close,
    Discover(hbs_station::DiscoveryQuery),
}

/// Which of the person's bench presses ended before the engine's answer, with a notice.
pub(in crate::assembly) enum BenchPress {
    /// The inspection of [연결] or [사전 점검]: its files' read, its session, its staleness.
    Inspection,
    /// The discovery's engine session.
    Discovery,
}

/// The palette id of a debug key of the debug toolbar (`hbs_shell::DEBUG_COMMANDS`).
pub(super) fn debug_command(action: DebugAction) -> &'static str {
    let index = match action {
        DebugAction::Continue => 0,
        DebugAction::StepOver => 3,
        DebugAction::StepIn => 4,
        DebugAction::StepOut => 5,
    };
    hbs_shell::DEBUG_COMMANDS[index].1
}

impl Assembly {
    /// The same start refusal supplies the operation reply and the text of the disabled control.
    pub(super) fn start_available(&self, cx: &App) -> Result<(), super::OperationRefusal> {
        if let Some(panel) = self.parts.run.borrow().as_ref()
            && let Some(cause) = panel.read(cx).start_block(cx)
        {
            return Err(super::OperationRefusal::RunStart(cause));
        }
        super::reason_of(self.command_availability(hbs_shell::RUN_START, cx))
            .map_err(super::OperationRefusal::Words)
    }

    /// `stop_run`: `shell.run.stop`'s judgment (`RunPanel::stop_reason`); the operation stops
    /// only once: a second stop, which skips cleanup, is the person's (3.5, 3.6).
    pub(super) fn stop_available(&self, cx: &App) -> Result<(), Words> {
        let Some(panel) = self.parts.run.borrow().clone() else {
            return Err(no_run_panel());
        };
        if let Some(reason) = panel.read(cx).stop_reason(cx) {
            return Err(localized(&reason));
        }
        let runs = self.models.runs.read(cx).snapshot();
        let in_progress = runs
            .current
            .as_deref()
            .filter(|run| run.phase != hbs_runs::Phase::Ended);
        match in_progress {
            None => Err(word(StatusWord::NoActiveRun)),
            Some(run) if run.stops != hbs_runs::AcceptedStops::None || run.stop_pending => {
                Err(word(StatusWord::StopRequested))
            }
            Some(_) => Ok(()),
        }
    }

    /// The state a run operation needs, judged before the approval and again right before it
    /// performs (contract 59, 4.1): `start_simulation` on the simulation target with the
    /// workspace's profile, `start_bench_run` on the bench target with a connection, and for a
    /// bench that is not armed the person's [무장] judgment (`BenchAction::Arm`); a tag name
    /// that is one.
    pub(super) fn start_state(&self, operation: &Operation, cx: &App) -> Result<(), Words> {
        let context = self.models.context.read(cx).snapshot();
        match operation {
            Operation::StartSimulation(start) => {
                if context.target == Some(hbs_workspace::Target::Bench) {
                    return Err(phrase("Target · Bench run", "대상 · 벤치 실행"));
                }
                if let Some(profile) = &start.profile
                    && context
                        .dut
                        .as_deref()
                        .and_then(|p| super::look::chosen_name(p, ".dut.toml"))
                        .as_deref()
                        != Some(profile.as_str())
                {
                    return Err(phrase(
                        "The chosen DUT profile is not the workspace's",
                        "고른 DUT 프로필이 작업공간의 것이 아님",
                    ));
                }
                scope_of(start.test.as_deref(), start.tag.as_deref()).map(|_| ())
            }
            Operation::StartBenchRun(start) => {
                match context.target {
                    Some(hbs_workspace::Target::Bench) => {}
                    None => return Err(phrase("Target not selected", "대상을 고르지 않음")),
                    Some(_) => {
                        return Err(phrase("Target · Simulation run", "대상 · 시뮬레이션 실행"));
                    }
                }
                let station = self.models.station.read(cx).snapshot();
                if station.bench.connection.is_none() {
                    return Err(word(StatusWord::Disconnected));
                }
                let armed = station.bench.current_observation().is_some_and(|r| {
                    r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed)
                });
                if !armed {
                    self.bench_reason(hbs_view_bench::BenchAction::Arm, cx)?;
                }
                scope_of(start.test.as_deref(), start.tag.as_deref()).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    /// Marks the held card as waiting for one of the person's windows (4.3).
    pub(super) fn card_waits(
        &mut self,
        card: u64,
        wait: CardWait,
        window: Window,
        subscription: Option<Subscription>,
        cx: &mut Context<Self>,
    ) {
        if let Some(held) = self.operate.held.as_mut().filter(|h| h.card == card) {
            held.wait = Wait::Window {
                window,
                _answer: subscription,
            };
        }
        let waited = self
            .models
            .assist
            .update(cx, |m, cx| m.card_waits(card, wait, cx));
        if let Err(error) = waited {
            self.host_operate_notice(error, cx);
        }
    }

    /// The person answered the card's window: the card performs again. `false` when the model
    /// no longer takes it (it ended the card).
    pub(super) fn card_resumes(&mut self, card: u64, cx: &mut Context<Self>) -> bool {
        match self
            .models
            .assist
            .update(cx, |m, cx| m.card_resumes(card, cx))
        {
            Ok(()) => {
                if let Some(held) = self.operate.held.as_mut().filter(|h| h.card == card) {
                    held.wait = Wait::Performing;
                }
                true
            }
            Err(error) => {
                self.host_operate_notice(error, cx);
                false
            }
        }
    }

    /// Closes a window only an ended card opened (4.3): the bench run confirmation. The arming
    /// dialog and the wizard stay the person's.
    pub(super) fn close_card_window(&mut self, window: Window, cx: &mut Context<Self>) {
        if let Window::BenchRun = window {
            self.close_bench_run_dialog(cx);
        }
    }

    fn close_bench_run_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(id) = hbs_shell::DialogId::new(BENCH_RUN_DIALOG) else {
            return;
        };
        if let Some(Err(error)) = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.close_dialog(&id, w, cx))
        }) {
            self.error_notice(crate::NoticeLevel::Warning, &error, cx);
        }
    }

    pub(super) fn perform_run(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        paths: &[PathBuf],
        cx: &mut Context<Self>,
    ) {
        let unavailable = |reason| hbs_assist::operate::Outcome::Unavailable { card, reason };
        match &**operation {
            Operation::StartSimulation(start) => {
                // The target, the profile and the tag were judged before the approval and again
                // right before this (`start_state`).
                let scope = scope_of(start.test.as_deref(), start.tag.as_deref());
                let planned = Planned {
                    scope,
                    debug: start.debug,
                    arming: None,
                };
                self.start_for(card, approval, paths, planned, cx);
            }
            Operation::StartBenchRun(start) => {
                // The target, the connection and the person's [무장] judgment were judged
                // before the approval and again right before this (`start_state`).
                let bench = self.models.station.read(cx).snapshot().bench.clone();
                let armed = bench.current_observation().is_some_and(|r| {
                    r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed)
                });
                if armed {
                    self.ask_bench_run(card, start, cx);
                } else {
                    self.ask_arming(card, cx);
                }
            }
            Operation::StopRun => {
                let Some(panel) = self.parts.run.borrow().clone() else {
                    self.could_not(card, no_run_panel(), cx);
                    return;
                };
                let stopped =
                    self.in_main_window(cx, |_, w, cx| panel.update(cx, |p, cx| p.stop(w, cx)));
                match stopped {
                    Some(Ok(())) => {
                        self.finish_facts(card, operation, approval, Facts::StopRun, cx)
                    }
                    Some(Err(error)) => self.could_not(card, run_error(&error), cx),
                    None => self.could_not(card, phrase("No window", "창 없음"), cx),
                }
            }
            Operation::PauseRun | Operation::DebugControl { .. } => {
                let id = match &**operation {
                    Operation::DebugControl { action } => debug_command(*action),
                    _ => hbs_shell::DEBUG_COMMANDS[1].1,
                };
                let facts = match &**operation {
                    Operation::PauseRun => Facts::PauseRun,
                    _ => Facts::DebugControl,
                };
                // The debug key's own handling, in the context the availability was judged in: no
                // focused panel, so a recorded walk of the results is never what it moves (3.3).
                let Some(handle) = self.main_window else {
                    self.could_not(card, phrase("No window", "창 없음"), cx);
                    return;
                };
                // The command needs the window and the assembly at once: it runs once this
                // update is done, as a key press's handling would.
                let context = hbs_shell::CommandContext::default();
                let this = cx.entity().downgrade();
                let operation = operation.clone();
                cx.defer(move |cx| {
                    let ran = handle.update(cx, |_, w, cx| {
                        this.update(cx, |a, cx| a.stage5_command(id, &context, w, cx))
                    });
                    // An assembly that is gone took its cards with it: there is no one to answer.
                    let _gone = this.update(cx, |a, cx| match ran {
                        Ok(Ok(true)) => a.finish_facts(card, &operation, approval, facts, cx),
                        Ok(Ok(false)) => {
                            a.could_not(card, phrase("No such command", "명령 없음"), cx)
                        }
                        Ok(Err(_)) | Err(_) => {
                            a.could_not(card, phrase("No window", "창 없음"), cx)
                        }
                    });
                });
            }
            Operation::MakeSafe => {
                let via = if self
                    .models
                    .station
                    .read(cx)
                    .snapshot()
                    .bench
                    .session_safety_available()
                {
                    SafeVia::Connection
                } else {
                    SafeVia::Ledger
                };
                self.make_safe(cx);
                self.finish_facts(card, operation, approval, Facts::MakeSafe { via }, cx);
            }
            Operation::BenchConnect => {
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Bench(BenchWait::Connect { reviewed: false });
                }
                self.operate_bench_action(hbs_view_bench::BenchAction::Connect, cx);
                // A press the person's path refused at once (a notice) ends the card now.
                self.operate_station(cx);
            }
            Operation::BenchClose => {
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Bench(BenchWait::Close);
                }
                self.operate_bench_action(hbs_view_bench::BenchAction::Close, cx);
                self.operate_station(cx);
            }
            Operation::BenchDiscover { driver, transport } => {
                match self.discover_for_operation(driver, transport, cx) {
                    Ok(query) => {
                        if let Some(held) = &mut self.operate.held {
                            held.wait = Wait::Bench(BenchWait::Discover(query));
                        }
                        self.operate_station(cx);
                    }
                    Err(reason) => self.finish(card, unavailable(reason), cx),
                }
            }
            Operation::BenchPreflight => {
                let before = self
                    .models
                    .station
                    .read(cx)
                    .snapshot()
                    .bench
                    .preflight
                    .clone();
                if let Some(held) = &mut self.operate.held {
                    held.wait = Wait::Bench(BenchWait::Preflight { before });
                }
                self.operate_bench_action(hbs_view_bench::BenchAction::Preflight, cx);
                self.operate_station(cx);
            }
            Operation::SetBreakpoint { .. } => self.breakpoint_for(card, operation, approval, cx),
            Operation::ReplayPlan { file, .. } => {
                self.replay_for(card, operation, approval, file, cx)
            }
            _ => self.could_not(card, super::misrouted(), cx),
        }
    }

    /// `set_breakpoint` (3.3): F9's model work on the file's document (`Documents::
    /// toggle_breakpoint` at the line's row) when the line's breakpoint is not already as `on`
    /// asks, then where the run stops for it as the breakpoint list shows it: the line of its
    /// list row (its own line, or the line it moved to), why it stops nowhere (the list's word),
    /// `중단점 확인 대기` while it is not known yet, `null` once it is cleared.
    fn breakpoint_for(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        cx: &mut Context<Self>,
    ) {
        let Operation::SetBreakpoint { file, line, on } = &**operation else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let (line, on) = (*line, *on);
        let Some(doc) = self.selected_document(self.selected_file(card, 0).as_deref(), cx) else {
            self.could_not(card, word(StatusWord::DocumentIsNotOpen), cx);
            return;
        };
        let (Some(row), Some(path)) = ((line as usize).checked_sub(1), text(file.clone())) else {
            self.could_not(card, unwritable("line"), cx);
            return;
        };
        let Some(line_id) = doc.text.lines().get(row).map(|l| l.id) else {
            let error = hbs_workspace::BreakpointError::NoLine;
            self.could_not(card, super::spoken(|lang| error.message_in(lang)), cx);
            return;
        };
        let Some(at) = std::num::NonZeroU32::new(line) else {
            self.could_not(card, unwritable("line"), cx);
            return;
        };
        let (set, enabled) = self
            .models
            .documents
            .read(cx)
            .breakpoints(doc.id)
            .map_or((false, false), |set| {
                (set.contains(line_id), set.is_on(line_id))
            });
        let changed = if set != on {
            self.models.documents.update(cx, |d, cx| {
                d.toggle_breakpoint(doc.id, doc.revision, row, cx)
            })
        } else if on && !enabled {
            // A breakpoint turned off on the line (package UXR-W3M): `on` asks for one that
            // stops, so it is turned on in its place, as the list's [켜기] does.
            self.models.documents.update(cx, |d, cx| {
                d.set_breakpoint_enabled(doc.id, line_id, true, cx)
            })
        } else {
            Ok(())
        };
        if let Err(error) = changed {
            self.could_not(card, super::spoken(|lang| error.message_in(lang)), cx);
            return;
        }
        let facts = move |stops_at| Facts::SetBreakpoint {
            path: path.clone(),
            line: at,
            stops_at,
        };
        if !on {
            self.finish_facts(card, operation, approval, facts(Fact::Known(None)), cx);
            return;
        }
        let shown = {
            let analysis = self.models.analysis().map(|a| a.read(cx));
            self.models
                .documents
                .read(cx)
                .shown_breakpoints(analysis, doc.id)
        };
        let Some(shown) = shown else {
            self.could_not(card, word(StatusWord::DocumentIsNotOpen), cx);
            return;
        };
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Looking;
        }
        let made = cx.background_spawn(async move { shown() });
        let operation = operation.clone();
        cx.spawn(async move |this, cx| {
            let (rows, error) = made.await;
            let _ = this.update(cx, |this, cx| {
                if this
                    .held(card)
                    .is_none_or(|held| !matches!(held.wait, Wait::Looking))
                {
                    return;
                }
                let found = rows
                    .iter()
                    .find(|r| r.entry == hbs_workspace::Breakpoint::Set(line_id));
                let stops_at = match found.map(|r| &r.target) {
                    Some(hbs_workspace::BreakpointTarget::Here) => Fact::Known(Some(at)),
                    Some(hbs_workspace::BreakpointTarget::Moved { row }) => {
                        match u32::try_from(row + 1)
                            .ok()
                            .and_then(std::num::NonZeroU32::new)
                        {
                            Some(moved) => Fact::Known(Some(moved)),
                            None => {
                                this.could_not(card, unwritable("breakpoint.stops_at"), cx);
                                return;
                            }
                        }
                    }
                    // Not confirmed yet: the list's `중단점 확인 대기`, with why the plan could not
                    // place it when that is the reason (the list's words after ` · `).
                    Some(target @ hbs_workspace::BreakpointTarget::Pending) => {
                        Fact::Unknown(super::spoken(|lang| {
                            let word = target.reason_in(lang).unwrap_or_default().to_owned();
                            match &error {
                                Some(error) => format!("{word} · {}", error.message_in(lang)),
                                None => word,
                            }
                        }))
                    }
                    Some(target) => Fact::Unavailable(super::spoken(|lang| {
                        target.reason_in(lang).unwrap_or_default().to_owned()
                    })),
                    None => Fact::Known(None),
                };
                this.finish_facts(card, &operation, approval, facts(stops_at), cx);
            });
        })
        .detach();
    }

    /// `replay_plan` (3.3): the plan replay the debug key opens on the file's tab, opened on the
    /// file's open document (the argument stands for the active tab); the card ends once the run
    /// panel took it, with the freshness the panel's replay band shows.
    fn replay_for(
        &mut self,
        card: u64,
        operation: &Arc<Operation>,
        approval: Approval,
        given: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.selected_document(self.selected_file(card, 0).as_deref(), cx) else {
            self.could_not(card, word(StatusWord::DocumentIsNotOpen), cx);
            return;
        };
        let Some(path) = text(given) else {
            self.could_not(card, unwritable("path"), cx);
            return;
        };
        if let Some(held) = &mut self.operate.held {
            held.wait = Wait::Looking;
        }
        let operation = operation.clone();
        let root = self.project_root(cx);
        // The replay's refusal, a run input it names by its place in the open project (7).
        let refused = move |why: &super::super::stage5::StageFailure| {
            super::render(|lang| {
                why.notice_text_with_paths(lang, &|path, language| {
                    super::paths::place_in(
                        language,
                        root.as_deref(),
                        path,
                        super::paths::role::RUN_INPUT,
                    )
                })
            })
        };
        let refused_now = refused.clone();
        let opened = self.open_plan_replay_of(
            doc.id,
            move |this, opened, cx| {
                if this
                    .held(card)
                    .is_none_or(|held| !matches!(held.wait, Wait::Looking))
                {
                    return;
                }
                if let Err(why) = opened {
                    this.could_not(card, refused(&why), cx);
                    return;
                }
                let frame = this.run_panel().and_then(|panel| panel.read(cx).replay());
                match frame {
                    Some(frame) => {
                        let freshness = if frame.stale {
                            hbs_assist::operate::Freshness::Stale
                        } else {
                            hbs_assist::operate::Freshness::Current
                        };
                        this.finish_facts(
                            card,
                            &operation,
                            approval,
                            Facts::ReplayPlan { path, freshness },
                            cx,
                        );
                    }
                    None => this.could_not(card, word(StatusWord::OutcomeUnknown), cx),
                }
            },
            cx,
        );
        if let Err(why) = opened {
            self.could_not(card, refused_now(&why), cx);
        }
    }

    /// Starts the held card's run on the run panel's path (`RunPanel::start_for_operation`),
    /// with who started it (8).
    fn start_for(
        &mut self,
        card: u64,
        approval: Approval,
        paths: &[PathBuf],
        planned: Planned,
        cx: &mut Context<Self>,
    ) {
        let Planned {
            scope,
            debug,
            arming,
        } = planned;
        let scope = match scope {
            Ok(scope) => scope,
            Err(reason) => {
                self.could_not(card, reason, cx);
                return;
            }
        };
        let (Some(file), Some(panel)) = (paths.first(), self.parts.run.borrow().clone()) else {
            self.could_not(card, super::one_line(&self.fixed.no_packs), cx);
            return;
        };
        let who = hbs_runs::RunChoices {
            started_by: super::conversation_agent(cx, &self.models.assist)
                .and_then(|agent| super::started_by(agent, approval)),
            ..Default::default()
        };
        if let Some(held) = self.operate.held.as_mut().filter(|h| h.card == card) {
            held.wait = Wait::Starting(Starting {
                review: false,
                run: None,
                arming,
                debug,
            });
        }
        let Some(selected) = self.selected_file(card, 0) else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let start = hbs_view_run::OperationStart {
            selected,
            file: Arc::from(file.as_path()),
            scope,
            debug,
            who,
            bench: arming.is_some(),
            project: self.project_root(cx),
        };
        if let Err(error) = panel.update(cx, |p, cx| p.start_for_operation(start, cx))
            && self.held(card).is_some()
        {
            self.could_not(card, run_error(&error), cx);
        }
    }

    /// A step of the operation's start on the run panel (4.3).
    pub(super) fn operate_launch(
        &mut self,
        step: &hbs_view_run::OperationStep,
        cx: &mut Context<Self>,
    ) {
        use hbs_view_run::OperationStep as S;
        let Some(Held {
            card,
            wait: Wait::Starting(starting),
            ..
        }) = &mut self.operate.held
        else {
            return;
        };
        let card = *card;
        match step {
            S::Review => {
                starting.review = true;
                let waited = self
                    .models
                    .assist
                    .update(cx, |m, cx| m.card_waits(card, CardWait::PreRun, cx));
                if let Err(error) = waited {
                    self.host_operate_notice(error, cx);
                }
            }
            S::Reviewed => {
                starting.review = false;
                let resumed = self
                    .models
                    .assist
                    .update(cx, |m, cx| m.card_resumes(card, cx));
                if let Err(error) = resumed {
                    self.host_operate_notice(error, cx);
                }
            }
            S::ReviewCancelled => self.could_not(
                card,
                phrase("Pre-run confirmation cancelled", "실행 전 확인 취소"),
                cx,
            ),
            S::Failed(why) => self.could_not(card, localized(why), cx),
            S::Unavailable(why) => {
                let reason = localized(why);
                self.finish(card, Outcome::Unavailable { card, reason }, cx)
            }
            S::Started(id) => starting.run = Some(*id),
        }
    }

    /// The runs changed: the held start's run answered.
    pub(super) fn operate_runs(&mut self, event: &hbs_runs::RunsEvent, cx: &mut Context<Self>) {
        let hbs_runs::RunsEvent::Changed(snapshot) = event else {
            return;
        };
        let Some(Held {
            card,
            operation,
            approval,
            wait:
                Wait::Starting(Starting {
                    run: Some(id),
                    arming,
                    debug,
                    ..
                }),
            ..
        }) = &self.operate.held
        else {
            return;
        };
        let Some(run) = snapshot.current.as_deref().filter(|run| run.id == *id) else {
            return;
        };
        let (card, operation, approval, arming, debug) = (
            *card,
            operation.clone(),
            approval.unwrap_or(Approval::None),
            *arming,
            *debug,
        );
        if let Some(engine_run) = run.engine_run.as_deref().and_then(text) {
            let started = RunStarted {
                engine_run,
                record: run
                    .folder
                    .as_deref()
                    .and_then(|f| f.file_name())
                    .and_then(|n| n.to_str())
                    .and_then(text),
                debug,
            };
            let facts = match arming {
                None => Facts::StartSimulation(started),
                Some(arming) => Facts::StartBenchRun { started, arming },
            };
            self.finish_facts(card, &operation, approval, facts, cx);
        } else if run.phase == hbs_runs::Phase::Ended {
            // The engine refused the start, or its answer is unknown: the run panel's words, each
            // host location they hold (the input a refusal names, those of the engine's own
            // words) by its place (7, judgment J91).
            let places = self.host_places(cx);
            let reason = match &run.outcome {
                Some(outcome) => super::spoken(|lang| {
                    outcome.message_with_paths(lang, &|path| {
                        places.place(
                            lang,
                            Some(&run.request.out),
                            path,
                            super::paths::role::RUN_INPUT,
                        )
                    })
                }),
                None => word(StatusWord::OutcomeUnknown),
            };
            self.could_not(card, reason, cx);
        }
    }

    /// The station changed: an arming the person sent, a bench request's answer.
    pub(in crate::assembly) fn operate_station(&mut self, cx: &mut Context<Self>) {
        let snapshot = self.models.station.read(cx).snapshot();
        let bench = &snapshot.bench;
        let Some(held) = &self.operate.held else {
            return;
        };
        let card = held.card;
        let (operation, approval) = (
            held.operation.clone(),
            held.approval.unwrap_or(Approval::None),
        );
        let armed = bench
            .current_observation()
            .is_some_and(|r| r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed));
        match &held.wait {
            Wait::Window {
                window: Window::Arming { sent: true },
                ..
            } if bench.pending.is_none() => {
                if armed {
                    self.armed_start(card, cx);
                } else {
                    // The person pressed [무장] and the bench is not armed: why, not a cancel.
                    let reason = match bench.error.as_deref() {
                        Some(fault) => bench_fault(fault, &self.host_places(cx)),
                        None => super::spoken(|lang| bench.status_in(lang.labels())),
                    };
                    self.could_not(card, reason, cx);
                }
            }
            // The bench panel's [연결] (C3): while the person's connection review is open the
            // card performs; its end is the connection, the station's failure, or the review's
            // cancel.
            Wait::Bench(BenchWait::Connect { reviewed })
                if bench.pending.is_none() && !self.inspection_running() =>
            {
                let reviewed = *reviewed;
                if self.connection_review_open() {
                    if let Some(held) = &mut self.operate.held {
                        held.wait = Wait::Bench(BenchWait::Connect { reviewed: true });
                    }
                    return;
                }
                if bench.connection.is_some()
                    && let Some(observation) = bench.current_observation()
                {
                    let name = self
                        .models
                        .context
                        .read(cx)
                        .snapshot()
                        .bench
                        .as_deref()
                        .and_then(|p| super::look::chosen_name(p, ".bench.toml"))
                        .and_then(text);
                    let state = super::spoken(|lang| {
                        hbs_station::status_text_in(lang.labels(), &observation.state).into_owned()
                    });
                    match name {
                        Some(bench) => self.finish_facts(
                            card,
                            &operation,
                            approval,
                            Facts::BenchConnect { bench, state },
                            cx,
                        ),
                        None => self.could_not(card, unwritable("bench.name"), cx),
                    }
                } else if let Some(fault) = bench.error.as_deref() {
                    let reason = bench_fault(fault, &self.host_places(cx));
                    self.could_not(card, reason, cx);
                } else if reviewed {
                    self.could_not(
                        card,
                        phrase("Connection review cancelled", "연결 검토 취소"),
                        cx,
                    );
                } else {
                    // The person's path refused the press at once (its notice says why).
                    self.could_not(card, word(StatusWord::Disconnected), cx);
                }
            }
            // The bench panel's [사전 점검]: the station's new preflight, or its failure.
            Wait::Bench(BenchWait::Preflight { before })
                if bench.pending.is_none() && !self.inspection_running() =>
            {
                let answered = bench
                    .preflight
                    .as_ref()
                    .filter(|_| !bench.preflight_stale)
                    .filter(|now| {
                        before
                            .as_ref()
                            .is_none_or(|before| !Arc::ptr_eq(before, now))
                    });
                if let Some(fault) = bench.error.as_deref() {
                    let reason = bench_fault(fault, &self.host_places(cx));
                    self.could_not(card, reason, cx);
                } else if let Some(report) = answered {
                    match preflight_problems(report, &self.host_places(cx)) {
                        Ok(problems) => self.finish_facts(
                            card,
                            &operation,
                            approval,
                            Facts::BenchPreflight { problems },
                            cx,
                        ),
                        Err(reason) => self.could_not(card, reason, cx),
                    }
                } else {
                    self.could_not(card, word(StatusWord::OutcomeUnknown), cx);
                }
            }
            // The bench panel's [닫기]: closed, the station's failure, or a close that did not go
            // (the person's own prompt about the last channel states answers it).
            Wait::Bench(BenchWait::Close) if bench.pending.is_none() => {
                if bench.connection.is_none() {
                    let state = super::spoken(|lang| bench.status_in(lang.labels()));
                    self.finish_facts(card, &operation, approval, Facts::BenchClose { state }, cx);
                } else if let Some(fault) = bench.error.as_deref() {
                    let reason = bench_fault(fault, &self.host_places(cx));
                    self.could_not(card, reason, cx);
                } else if !self.window_open(cx) {
                    self.could_not(card, phrase("Bench not closed", "벤치를 닫지 않음"), cx);
                }
            }
            // The discovery finder's choice: found, or the station's failure (the session's
            // start too).
            Wait::Bench(BenchWait::Discover(query))
                if bench.pending.is_none() && !self.discovery_waiting() =>
            {
                let (driver, transport) =
                    (text(query.driver.clone()), text(query.transport.clone()));
                let found = (bench.discovery.as_ref() == Some(query))
                    .then_some(bench.candidates.as_ref())
                    .flatten();
                match (found, driver.zip(transport)) {
                    (Some(found), Some((driver, transport))) => self.finish_facts(
                        card,
                        &operation,
                        approval,
                        Facts::BenchDiscover {
                            driver,
                            transport,
                            found: found.len() as u64,
                        },
                        cx,
                    ),
                    (Some(_), None) => self.could_not(card, unwritable("driver, transport"), cx),
                    (None, _) => {
                        let reason = match (bench.error.as_deref(), &snapshot.engine) {
                            (Some(fault), _) => bench_fault(fault, &self.host_places(cx)),
                            // The locations it names by their places (the engine's file and
                            // its folder are in the install, 7).
                            (None, Err(error)) => {
                                let root = self.project_root(cx);
                                super::spoken(|lang| {
                                    error.message_with_paths(lang, &|path| {
                                        hbs_view_run::engine_place(
                                            lang,
                                            root.as_deref(),
                                            error.path(),
                                            path,
                                            super::paths::role::BENCH_INPUT,
                                        )
                                    })
                                })
                            }
                            (None, Ok(_)) => word(StatusWord::OutcomeUnknown),
                        };
                        self.could_not(card, reason, cx);
                    }
                }
            }
            _ => {}
        }
    }

    /// The person's path ended the bench press the held card waits on before the engine's
    /// answer, and said why in a notice: the card does not perform, with the notice's words.
    pub(in crate::assembly) fn operate_bench_failed(
        &mut self,
        press: BenchPress,
        reason: Words,
        cx: &mut Context<Self>,
    ) {
        let Some(held) = &self.operate.held else {
            return;
        };
        let waits = matches!(
            (&held.wait, press),
            (
                Wait::Bench(BenchWait::Connect { .. } | BenchWait::Preflight { .. }),
                BenchPress::Inspection
            ) | (Wait::Bench(BenchWait::Discover(_)), BenchPress::Discovery)
        );
        if waits {
            let card = held.card;
            self.could_not(card, reason, cx);
        }
    }

    /// The arming dialog of an unarmed bench, the person's [무장]'s own (4.3): that run's
    /// confirmation.
    fn ask_arming(&mut self, card: u64, cx: &mut Context<Self>) {
        let Some(dialog) = self.approval(hbs_view_bench::ApprovalPurpose::Arm, cx) else {
            self.could_not(
                card,
                phrase("Arming dialog not opened", "무장 대화상자를 열지 못함"),
                cx,
            );
            return;
        };
        let subscription = cx.subscribe(
            &dialog,
            move |this, _, _: &hbs_view_bench::ApprovalClosed, cx| this.arming_closed(card, cx),
        );
        self.card_waits(
            card,
            CardWait::Arming,
            Window::Arming { sent: false },
            Some(subscription),
            cx,
        );
    }

    /// The arming dialog closed: armed, an arming sent, or cancelled.
    fn arming_closed(&mut self, card: u64, cx: &mut Context<Self>) {
        let Some(held) = self.operate.held.as_mut().filter(|h| h.card == card) else {
            return;
        };
        let bench = self.models.station.read(cx).snapshot().bench.clone();
        if bench.pending == Some(hbs_station::BenchOperation::Arm) {
            if let Wait::Window {
                window: Window::Arming { sent },
                ..
            } = &mut held.wait
            {
                *sent = true;
            }
            return;
        }
        let armed = bench
            .current_observation()
            .is_some_and(|r| r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed));
        if armed {
            self.armed_start(card, cx);
        } else {
            self.could_not(card, phrase("Arming cancelled", "무장 확인 취소"), cx);
        }
    }

    /// The person armed in the card's arming dialog: its run starts.
    fn armed_start(&mut self, card: u64, cx: &mut Context<Self>) {
        let Some(held) = self.held(card) else {
            return;
        };
        let operation = held.operation.clone();
        let approval = held.approval.unwrap_or(Approval::None);
        if !self.card_resumes(card, cx) {
            return;
        }
        self.start_bench_card(card, &operation, approval, Arming::ArmedByPerson, cx);
    }

    /// The bench run's start once the person confirmed it.
    fn start_bench_card(
        &mut self,
        card: u64,
        operation: &Operation,
        approval: Approval,
        arming: Arming,
        cx: &mut Context<Self>,
    ) {
        let Operation::StartBenchRun(start) = operation else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        // The request's file is the workspace's name the check gave (judgment AIC-F's run file,
        // review FU3 A-F3): `get_run`'s `file` is its project path, as a simulation's is. The
        // selected file's final name goes to the engine only (`RunChoices::selected_file`).
        let Some(file) = self.held(card).and_then(|held| held.names.first().cloned()) else {
            self.could_not(card, super::misrouted(), cx);
            return;
        };
        let scope = scope_of(start.test.as_deref(), start.tag.as_deref());
        let planned = Planned {
            scope,
            debug: start.debug,
            arming: Some(arming),
        };
        self.start_for(card, approval, &[file], planned, cx);
    }

    /// The bench run confirmation of an armed bench (4.3): no approval skips it.
    fn ask_bench_run(
        &mut self,
        card: u64,
        start: &hbs_assist::operate::BenchStart,
        cx: &mut Context<Self>,
    ) {
        let (Some(look), Some(id)) = (
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(BENCH_RUN_DIALOG),
        ) else {
            self.could_not(card, phrase("No window", "창 없음"), cx);
            return;
        };
        let context = self.models.context.read(cx).snapshot();
        let name = |path: Option<&std::path::Path>, suffix: &str| {
            path.and_then(|p| super::look::chosen_name(p, suffix))
        };
        let agent = match super::conversation_agent(cx, &self.models.assist) {
            Some(hbs_assist::Agent::Claude) => Some("Claude"),
            Some(hbs_assist::Agent::Codex) => Some("Codex"),
            Some(hbs_assist::Agent::Copilot) => Some("Copilot"),
            None => None,
        };
        // The window shows what runs; a row it cannot name is no confirmation to ask for.
        let (Some(bench), Some(profile), Some(agent)) = (
            name(context.bench.as_deref(), ".bench.toml"),
            name(context.dut.as_deref(), ".dut.toml"),
            agent,
        ) else {
            self.could_not(
                card,
                phrase(
                    "The run's bench, DUT profile or agent is not known",
                    "실행의 벤치, DUT 프로필 또는 에이전트를 모름",
                ),
                cx,
            );
            return;
        };
        let selection = match (&start.test, &start.tag) {
            (Some(test), _) => Some(BenchRunSelection::Test(test.clone().into())),
            (None, Some(tag)) => Some(BenchRunSelection::Tag(tag.clone().into())),
            (None, None) => None,
        };
        let request = BenchRunRequest {
            bench: bench.into(),
            profile: profile.into(),
            file: start.file.clone().into(),
            selection,
            debug: start.debug,
            origin: hbs_view_bench::BenchRunOrigin::Operation {
                agent: agent.into(),
                card,
            },
            rerun_line: None,
        };
        let station = self.models.station.clone();
        let opened = self.in_main_window(cx, |shell, w, cx| {
            let view = cx.new(|cx| BenchRunConfirmation::new(station, request, look, cx));
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map(|_| view)
        });
        let view = match opened {
            Some(Ok(view)) => view,
            Some(Err(error)) => {
                self.could_not(card, super::render(|lang| error.text_in(lang)), cx);
                return;
            }
            None => {
                self.could_not(card, phrase("No window", "창 없음"), cx);
                return;
            }
        };
        let subscription = cx.subscribe(&view, move |this, _, answer: &BenchRunAnswer, cx| {
            this.bench_run_answered(card, *answer, cx)
        });
        self.card_waits(
            card,
            CardWait::BenchRun,
            Window::BenchRun,
            Some(subscription),
            cx,
        );
    }

    fn bench_run_answered(&mut self, card: u64, answer: BenchRunAnswer, cx: &mut Context<Self>) {
        let Some(held) = self.held(card) else {
            return;
        };
        let operation = held.operation.clone();
        let approval = held.approval.unwrap_or(Approval::None);
        self.close_bench_run_dialog(cx);
        match answer {
            BenchRunAnswer::Cancel => self.could_not(
                card,
                phrase("Bench run confirmation cancelled", "벤치 실행 확인 취소"),
                cx,
            ),
            BenchRunAnswer::Start => {
                if self.card_resumes(card, cx) {
                    self.start_bench_card(
                        card,
                        &operation,
                        approval,
                        Arming::ConfirmedByPerson,
                        cx,
                    );
                }
            }
        }
    }
}

/// The station's bench fault as an operation's reason: the person's words of it with each host
/// location the engine's words of it hold by its place (7, judgment J91), any other by
/// `벤치 입력`.
fn bench_fault(fault: &hbs_station::BenchFault, places: &super::paths::HostPlaces) -> Words {
    super::spoken(|lang| {
        let show = |path: &Path| places.place(lang, None, path, super::paths::role::BENCH_INPUT);
        fault.description_with(lang, hbs_station::Places::Shown(&show))
    })
}

/// The engine's observation `report` with the engine's own words its rows show (each channel's
/// detail: a spelling the rows word, or the engine's text of a spelling this version does not
/// know) naming their host locations as `places` names them (judgment J91). The other values
/// stay: the rows show no other text of the engine's.
fn placed_observation(
    report: &hbs_station::BenchObservation,
    places: hbs_station::Places<'_>,
) -> hbs_station::BenchObservation {
    let mut placed = report.clone();
    for channel in &mut placed.channels {
        if let Some(words) = &mut channel.detail {
            *words = places.engine(words).into_owned();
        }
    }
    placed
}

/// `bench_preflight`'s problems (3.4, package AIC-F fix round 1, G5): the rows the bench panel
/// shows of the preflight's observation whose icon is a warning or an error, each by its kind,
/// the name it points at and its detail in both languages. The engine's words in them name
/// each host location by its place (7, judgment J91), any other by `벤치 입력`.
fn preflight_problems(
    report: &hbs_station::BenchObservation,
    places: &super::paths::HostPlaces,
) -> Result<Vec<hbs_assist::operate::PreflightProblem>, Words> {
    let [en, ko] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
        let model = crate::text::model_language(lang);
        let show = |path: &Path| places.place(model, None, path, super::paths::role::BENCH_INPUT);
        let placed = placed_observation(report, hbs_station::Places::Shown(&show));
        hbs_view_bench::observed_rows(lang, &placed)
    });
    let mut problems = Vec::new();
    for (en, ko) in en.into_iter().zip(ko) {
        if !matches!(
            en.icon,
            hbs_ui::icons::Icon::Warning | hbs_ui::icons::Icon::Error
        ) {
            continue;
        }
        problems.push(hbs_assist::operate::PreflightProblem {
            kind: text(en.kind.as_str()).ok_or_else(|| unwritable("problems[].kind"))?,
            subject: text(en.subject).ok_or_else(|| unwritable("problems[].subject"))?,
            text: Words {
                en: en.detail.to_string(),
                ko: ko.detail.to_string(),
            },
        });
    }
    Ok(problems)
}

/// What a start runs: the scope (or why the arguments name none), debug or not, and how the
/// person confirmed a bench run (`None` for a simulation).
struct Planned {
    scope: Result<hbs_runs::RunScope, Words>,
    debug: bool,
    arming: Option<Arming>,
}

/// Why a run operation has no run panel to go through: the app opened without one.
fn no_run_panel() -> Words {
    phrase("No run panel", "실행 패널 없음")
}

/// The run scope of an operation's `test` (an id or a title) or `tag`.
fn scope_of(test: Option<&str>, tag: Option<&str>) -> Result<hbs_runs::RunScope, Words> {
    match (test, tag) {
        (Some(test), _) => Ok(hbs_runs::RunScope::Test(Arc::from(test))),
        (None, Some(tag)) => hbs_schema::Name::new(tag)
            .map(hbs_runs::RunScope::Tag)
            .ok_or_else(|| {
                super::render(|lang| {
                    hbs_ui::ui_format!(lang, "Not a tag name {tag}", "태그 이름이 아님 {tag}")
                })
            }),
        (None, None) => Ok(hbs_runs::RunScope::File),
    }
}

/// A run panel's refusal in both languages.
fn run_error(error: &hbs_view_run::RunPanelError) -> Words {
    let hbs_view_run::RunPanelError::Unavailable(why) = error;
    localized(why)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Judgment J91 (the same shape as review FU3 lens A re-review R-F2): `bench_preflight`'s
    /// problems name the host locations of the engine's own words in them (a channel's detail of
    /// a spelling this version does not know) by their places, in both languages, and the bench
    /// panel's rows of the same report keep them as written. Catches the engine's text given to an
    /// AI operation with an absolute path, and the person's rows changed.
    #[test]
    fn a_preflights_problems_name_the_host_locations_of_the_engines_words_by_their_places() {
        let detail = "EXAMPLE_unknown C:/EXAMPLE/vendor/driver.dll";
        let report = hbs_station::BenchObservation {
            session: 1,
            revision: Some(1),
            idle_time: None,
            closed: false,
            state: hbs_station::Known::Known(hbs_station::BenchPhase::Disarmed),
            fingerprint: None,
            devices: Vec::new(),
            channels: vec![hbs_station::BenchChannel {
                device: "EXAMPLE".into(),
                endpoint: "out".into(),
                channel: "1".into(),
                role: None,
                outcome: None,
                detail: Some(detail.into()),
            }],
            permit: None,
            evidence: Vec::new(),
            detail: None,
        };
        let places = super::super::paths::HostPlaces {
            root: Some(PathBuf::from("C:/EXAMPLE/project")),
            store: None,
            engine: None,
        };
        let problems = preflight_problems(&report, &places).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        let text = &problems[0].text;
        assert!(
            text.en.contains("EXAMPLE_unknown Bench input"),
            "{}",
            text.en
        );
        assert!(text.ko.contains("EXAMPLE_unknown 벤치 입력"), "{}", text.ko);
        for words in [&text.en, &text.ko] {
            assert!(!words.contains("vendor"), "{words}");
        }
        let rows = hbs_view_bench::observed_rows(hbs_ui::UiLanguage::English, &report);
        assert!(
            rows.iter().any(|row| row.detail.contains(detail)),
            "{rows:?}"
        );
    }
}
