use super::*;
use gpui::AppContext;
use hbs_engine_client::{
    ClientError, Finished, InputFile, Selection, StartOutcome, StartRequest, Target,
};

pub(super) struct Active {
    id: RunId,
    generation: u64,
    control: Rc<RefCell<EngineControl>>,
    engine_run: Option<String>,
    starting: bool,
    /// A stop was sent and its reply has not been applied yet.
    stopping: bool,
    /// Published as `RunView::stops` whenever it changes.
    stops: AcceptedStops,
    finishing: bool,
    waiting: Vec<ClientEvent>,
    /// The run is one of the series of DUT profiles under way (FX-START): its end is added to it.
    in_series: bool,
    /// The limit of the person line asked now, measured in real time on the model's clock
    /// (FX-ASK2): at its end the model answers `timeout`. Dropped with the asking.
    person_timer: Option<gpui::Task<()>>,
    /// The token of the engine's last asking (FX-ASK3): a reply that comes after a later asking
    /// does not stand as the end of the line asked now.
    person_last: u64,
}
impl AcceptedStops {
    fn accepted(self) -> Self {
        match self {
            Self::None => Self::Cleanup,
            Self::Cleanup | Self::SkippingCleanup => Self::SkippingCleanup,
        }
    }
}
fn wire_path(path: &Path) -> Result<String, RunError> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        RunError::InvalidInput(hbs_schema::human_text!(
            "Path cannot be sent on the control channel",
            "경로를 제어 통로에 보낼 수 없음"
        ))
    })
}
fn input(file: &RunInputFile) -> Result<InputFile, RunError> {
    Ok(InputFile {
        path: wire_path(&file.path)?,
        sha256: file.digest.hex().into(),
    })
}
fn message(
    request: &RunRequest,
    choices: &RunChoices,
    monitored: bool,
) -> Result<StartRequest, RunError> {
    let (tests, tags) = match &request.scope {
        RunScope::File => (Vec::new(), Vec::new()),
        RunScope::Test(title) => (vec![title.to_string()], Vec::new()),
        RunScope::Tag(name) => (Vec::new(), vec![name.as_str().into()]),
        RunScope::Tests(names) => (
            names.iter().map(|name| name.to_string()).collect(),
            Vec::new(),
        ),
    };
    // A simulated run of a model that shows run monitors subscribes its monitor (FX-SIMMON). A
    // bench run's evidence is its connection's monitor (`bench.observe`). Real speed is a
    // simulated run's (FX-START): a bench run is in real time.
    let (target, bench_session, monitor, real_time) = match request.target {
        RunTarget::Simulated => (
            Target::Simulated,
            None,
            monitored.then_some(true),
            choices.real_time.then_some(true),
        ),
        RunTarget::Bench { session } => (Target::Bench, Some(session), None, None),
    };
    let mut first = input(&request.file)?;
    if let Some(physical) = &choices.selected_file {
        first.path = wire_path(physical)?;
    }
    let mut files = vec![first];
    for more in choices.more.iter() {
        files.push(input(&more.file)?);
    }
    // A run suite: its one run input digest, the suite's (ADR 0058, `hbs_wire.md` "P2-C"); its
    // entries select the tests, so the start selects none. One file: the run input digest of
    // the run, as before. Several: each file's own, the digests the workspace made of each
    // (FX-START, `hbs_wire.md` 25.1.1).
    let suite = match &choices.suite {
        Some(_) if request.scope != RunScope::File => {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "A run suite's entries select its tests",
                "실행 묶음의 항목이 테스트를 고름"
            )));
        }
        Some(suite) => Some(input(&suite.file)?),
        None => None,
    };
    let (input_sha256, test_inputs) = if let Some(suite) = &choices.suite {
        (Some(suite.input_digest.hex().into()), Vec::new())
    } else if choices.more.is_empty() {
        (Some(request.input_digest.hex().into()), Vec::new())
    } else {
        let mut each = vec![request.input_digest.hex().to_owned()];
        each.extend(choices.more.iter().map(|m| m.input_digest.hex().to_owned()));
        (None, each)
    };
    let images = choices
        .images
        .iter()
        .map(|image| {
            Ok(hbs_engine_client::ImageInput {
                name: image.name.as_str().to_owned(),
                path: wire_path(&image.path)?,
            })
        })
        .collect::<Result<_, RunError>>()?;
    Ok(StartRequest {
        monitor,
        bench_session,
        tests: files,
        profile_chain: request
            .profile_chain
            .iter()
            .map(input)
            .collect::<Result<_, _>>()?,
        input_sha256,
        test_inputs,
        target: Known::Known(target),
        selection: Selection { tests, tags },
        output_parent: wire_path(&request.out)?,
        images,
        real_time,
        // Only a start an AI operation makes says who started it (contract 59, 8): a person's
        // start has no member, its bytes those of before.
        requested_by: choices.started_by.map(Known::Known),
        suite,
    })
}

impl Runs {
    pub(super) fn changed(&self, cx: &mut Context<Self>) {
        cx.emit(RunsEvent::Changed(self.snapshot()));
    }
    fn update_current(&mut self, change: impl FnOnce(&mut RunView), cx: &mut Context<Self>) {
        if let Some(current) = &mut Arc::make_mut(&mut self.snapshot).current {
            change(Arc::make_mut(current));
            self.changed(cx);
        }
    }
    pub fn start(
        &mut self,
        session: StartSession,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
        cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        self.start_with(session, control, request, RunChoices::default(), None, cx)
    }
    pub fn start_debug(
        &mut self,
        session: StartSession,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
        breakpoints: Vec<hbs_schema::StepRef>,
        pause_on_failure: bool,
        cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        self.start_with(
            session,
            control,
            request,
            RunChoices::default(),
            Some((breakpoints, pause_on_failure)),
            cx,
        )
    }
    /// A start with the run's other test files, image overrides and real speed (FX-START), and
    /// with the debugger's breakpoints and pause-on-failure when `debug` is given. `session` is
    /// what the station knows of the engine session of `control` right before this start
    /// (MON-FIX2).
    pub fn start_with(
        &mut self,
        session: StartSession,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
        choices: RunChoices,
        debug: Option<(Vec<hbs_schema::StepRef>, bool)>,
        cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        if self.active.is_some() {
            return Err(RunError::Busy);
        }
        let debugging = debug.is_some();
        if let Some(review) = self.run_review(&request, debugging) {
            return Err(RunError::ReviewRequired(review));
        }
        let message = message(&request, &choices, self.monitor_runs)?;
        let choices = Arc::new(choices);
        self.next_id = self.next_id.checked_add(1).ok_or_else(|| {
            RunError::InvalidInput(hbs_schema::human_text!(
                "Run identifiers exhausted",
                "실행 번호를 모두 사용함"
            ))
        })?;
        let id = RunId(self.next_id);
        let StartSession {
            generation,
            monitor_from,
        } = session;
        let request = Arc::new(request);
        let reply = match debug {
            Some((breakpoints, pause_on_failure)) => {
                control
                    .borrow_mut()
                    .start_debug(hbs_engine_client::DebugStart {
                        start: message,
                        breakpoints,
                        pause_on_failure,
                        inspect: self.inspect_halts.then_some(true),
                        // The names ride with the inspection only (the wire refuses `values`
                        // without it).
                        values: (self.inspect_halts && self.halt_values).then_some(true),
                    })
            }
            None => control.borrow_mut().start(message),
        };
        if self.reviewed.dispatched(request.as_ref(), debugging) {
            self.save_reviews(cx);
        }
        let snapshot = Arc::make_mut(&mut self.snapshot);
        // A run started while a series of DUT profiles goes on is one of its runs (FX-START).
        // Any other run ends what the panel showed of the series before: its lines belong to
        // that series' runs, not to this one.
        let in_series = snapshot.series.as_ref().is_some_and(|series| {
            series.stopped.is_none() && series.ended.len() < series.profiles.len()
        });
        if !in_series {
            snapshot.series = None;
        }
        self.active = Some(Active {
            id,
            generation,
            control,
            engine_run: None,
            starting: true,
            stopping: false,
            stops: AcceptedStops::None,
            finishing: false,
            waiting: Vec::new(),
            in_series,
            person_timer: None,
            person_last: 0,
        });
        snapshot.last = Some(request.clone());
        // "마지막 실행 다시" is a person's button: it runs the same files, images and speed, and
        // does not take over who started the run before (contract 59, 8).
        snapshot.last_choices = if choices.started_by.is_some() || choices.selected_file.is_some() {
            Arc::new(RunChoices {
                started_by: None,
                selected_file: None,
                ..(*choices).clone()
            })
        } else {
            choices.clone()
        };
        snapshot.current = Some(Arc::new(RunView {
            debug: None,
            debug_received: None,
            id,
            generation,
            engine_run: None,
            monitor_from,
            request,
            choices,
            in_series,
            phase: Phase::Starting,
            stops: AcceptedStops::None,
            stop_pending: false,
            frames: Arc::from([]),
            folder: None,
            outcome: None,
            person: None,
            person_end: None,
        }));
        self.changed(cx);
        cx.spawn(async move |this, cx| {
            let answer = reply.await;
            let _ = this.update(cx, |s, cx| s.started(id, answer, cx));
        })
        .detach();
        Ok(id)
    }
    fn started(
        &mut self,
        id: RunId,
        answer: Result<StartOutcome, ClientError>,
        cx: &mut Context<Self>,
    ) {
        let Some(active) = self.active.as_mut().filter(|a| a.id == id) else {
            return;
        };
        active.starting = false;
        match answer {
            Ok(StartOutcome::Started(started)) => {
                let engine_run: Arc<str> = started.run.as_str().into();
                active.engine_run = Some(started.run);
                let folder = std::path::PathBuf::from(started.directory);
                self.update_current(
                    |run| {
                        run.phase = Phase::Running;
                        run.folder = Some(folder.into());
                        run.engine_run = Some(engine_run);
                    },
                    cx,
                );
                self.drain(cx);
            }
            Ok(StartOutcome::NotStarted(reason)) => self.end(
                EndCause::Refused(reason),
                None,
                Err(ResultsError::NoRecord),
                cx,
            ),
            Ok(StartOutcome::OutcomeUnknown { reason }) => self.end(
                EndCause::OutcomeUnknown(reason),
                None,
                Err(ResultsError::NoRecord),
                cx,
            ),
            Err(error) => self.end(
                EndCause::ClientError(Arc::new(error)),
                None,
                Err(ResultsError::NoRecord),
                cx,
            ),
        }
    }
    /// The view supplies the token it drew. A delayed click may never borrow a
    /// newer token from the current snapshot.
    pub fn debug_control(
        &mut self,
        id: RunId,
        token: u64,
        operation: DebugOperation,
        breakpoints: Option<Vec<hbs_schema::StepRef>>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        let reply = self.request_debug_control(id, token, operation, breakpoints, cx)?;
        cx.spawn(async move |this, cx| {
            if let Err(e) = reply.await {
                let _ = this.update(cx, |s, cx| {
                    if s.active.as_ref().is_some_and(|a| a.id == id) {
                        cx.emit(RunsEvent::ControlError {
                            id,
                            detail: hbs_schema::language::LocalizedText::render(|lang| {
                                e.message_in(lang)
                            }),
                        });
                    }
                });
            }
        })
        .detach();
        Ok(())
    }
    /// The caller that owns gutter marks observes acceptance of this exact request.
    pub fn request_debug_control(
        &mut self,
        id: RunId,
        token: u64,
        operation: DebugOperation,
        breakpoints: Option<Vec<hbs_schema::StepRef>>,
        cx: &mut Context<Self>,
    ) -> Result<gpui::Task<Result<(), RunError>>, RunError> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.id == id && !a.finishing && !a.starting)
            .ok_or(RunError::NoActiveRun)?;
        let stop = operation == DebugOperation::Stop;
        // While a stop awaits its reply nothing is sent. Once the engine accepted a stop, only
        // the second stop may still go, and only once; no other operation takes a stop back.
        if active.stopping
            || (active.stops != AcceptedStops::None && !stop)
            || active.stops == AcceptedStops::SkippingCleanup
        {
            return Err(RunError::StopAlreadyRequested);
        }
        let debug = self
            .snapshot
            .current
            .as_ref()
            .and_then(|v| v.debug.as_ref())
            .ok_or(RunError::NoActiveRun)?;
        if token != debug.token {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "Debug state changed",
                "디버그 상태가 바뀜"
            )));
        }
        let reply = active
            .control
            .borrow_mut()
            .debug_control(hbs_engine_client::DebugControl {
                run: debug.run.clone(),
                token,
                operation: Known::Known(operation),
                breakpoints,
            });
        if !stop {
            return Ok(cx.background_spawn(async move {
                reply.await.map(|_| ()).map_err(|e| {
                    RunError::InvalidInput(hbs_schema::language::LocalizedText::render(|lang| {
                        e.detail_in(lang)
                    }))
                })
            }));
        }
        active.stopping = true;
        self.update_current(|r| r.stop_pending = true, cx);
        let (send, receive) = futures::channel::oneshot::channel();
        cx.spawn(async move |this, cx| {
            let result = reply.await.map(|_| ()).map_err(|e| {
                RunError::InvalidInput(hbs_schema::language::LocalizedText::render(|lang| {
                    e.detail_in(lang)
                }))
            });
            let _ = this.update(cx, |s, cx| {
                if let Some(active) = s.active.as_mut().filter(|a| a.id == id) {
                    active.stopping = false;
                    if result.is_ok() {
                        s.stop_accepted(cx);
                    } else {
                        s.update_current(|r| r.stop_pending = false, cx);
                    }
                    s.drain(cx);
                }
            });
            let _ = send.send(result);
        })
        .detach();
        Ok(cx.background_spawn(async move { receive.await.map_err(|_| RunError::NoActiveRun)? }))
    }
    pub fn stop(&mut self, id: RunId, cx: &mut Context<Self>) -> Result<(), RunError> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.id == id && !a.finishing)
            .ok_or(RunError::NoActiveRun)?;
        let run = active.engine_run.as_deref().ok_or(RunError::NoActiveRun)?;
        // The same rule as a debug run's Stop: nothing is sent while a stop awaits its reply,
        // and once the engine accepted the first stop the second goes once (ux 7, design 7).
        if active.stopping || active.stops == AcceptedStops::SkippingCleanup {
            return Err(RunError::StopAlreadyRequested);
        }
        active.stopping = true;
        let reply = active.control.borrow_mut().stop(run);
        self.update_current(|r| r.stop_pending = true, cx);
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |s, cx| {
                let Some(active) = s.active.as_mut().filter(|a| a.id == id) else {
                    return;
                };
                active.stopping = false;
                match result {
                    Ok(_) => s.stop_accepted(cx),
                    Err(error) => {
                        s.update_current(|r| r.stop_pending = false, cx);
                        cx.emit(RunsEvent::ControlError {
                            id,
                            detail: hbs_schema::language::LocalizedText::render(|lang| {
                                error.detail_in(lang)
                            }),
                        })
                    }
                }
                s.drain(cx);
            });
        })
        .detach();
        Ok(())
    }
    /// FX-ASK2: the run's person answers the person line asked now: `예` or `아니요` to an `ask`,
    /// `확인` to an `operator` (the answers [`PersonWait::answers`] gives). The view supplies the
    /// asking's token it drew: a delayed press never answers a newer asking. One answer at a
    /// time; the asking goes when the engine says it ended. Only a person answers: no AI or
    /// automation calls this (ADR 0043); the model itself answers only `timeout`, at the limit.
    pub fn answer_person(
        &mut self,
        id: RunId,
        token: u64,
        answer: PersonReply,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        let fits = self
            .snapshot
            .current
            .as_ref()
            .and_then(|r| r.person.as_ref())
            .is_some_and(|p| p.answers().contains(&answer));
        if !fits {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "The line does not take this answer",
                "이 줄이 받지 않는 답"
            )));
        }
        self.send_person_answer(id, token, answer, cx)
    }

    /// The limit of the asking `token` of run `id` was reached on the model's clock: unless it
    /// ended or was answered meanwhile, or the run is ending, the model answers `timeout`
    /// (FX-ASK2).
    fn person_timed_out(&mut self, id: RunId, token: u64, cx: &mut Context<Self>) {
        let running = self
            .active
            .as_ref()
            .is_some_and(|a| a.id == id && !a.finishing && !a.starting);
        let open = self.snapshot.current.as_ref().is_some_and(|r| {
            r.id == id
                && r.person
                    .as_ref()
                    .is_some_and(|p| p.asked.token == token && p.answering.is_none())
        });
        if running
            && open
            && let Err(error) = self.send_person_answer(id, token, PersonReply::Timeout, cx)
        {
            cx.emit(RunsEvent::ControlError {
                id,
                detail: hbs_schema::language::LocalizedText::render(|lang| error.reason_in(lang)),
            });
        }
    }

    fn send_person_answer(
        &mut self,
        id: RunId,
        token: u64,
        answer: PersonReply,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.id == id && !a.finishing && !a.starting)
            .ok_or(RunError::NoActiveRun)?;
        let run = active.engine_run.clone().ok_or(RunError::NoActiveRun)?;
        let asked = self
            .snapshot
            .current
            .as_ref()
            .and_then(|r| r.person.as_ref())
            .filter(|p| p.asked.token == token)
            .ok_or_else(|| {
                RunError::InvalidInput(hbs_schema::human_text!(
                    "The question changed",
                    "물음이 바뀜"
                ))
            })?;
        if asked.answering.is_some() {
            return Err(RunError::InvalidInput(hbs_schema::human_text!(
                "An answer is awaiting the engine",
                "답이 엔진 응답을 기다림"
            )));
        }
        let line = asked.asked.clone();
        let reply = active
            .control
            .borrow_mut()
            .answer_person(hbs_engine_client::PersonAnswer {
                run,
                token,
                answer: Known::Known(answer),
            });
        self.update_current(
            |r| {
                if let Some(p) = &mut r.person {
                    Arc::make_mut(p).answering = Some(answer);
                }
            },
            cx,
        );
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |s, cx| match result {
                Ok(_) => s.person_answer_taken(id, &line, answer, cx),
                // FX-ASK3 (F1): the asking had ended before the answer reached it (the engine's
                // limit, a stop, a pause, the run's end): no failure of the answer's, and no
                // notice. The question stays without its answers until the engine says the end,
                // which names the line's answer when the engine gave it one (`timeout`).
                Err(error) if error.person_asking_ended() => {}
                Err(error) => s.person_answer_refused(id, token, answer, &error, cx),
            });
        })
        .detach();
        Ok(())
    }

    /// The engine took `answer` for the asking `line` (FX-ASK3): the model's own `timeout` is
    /// the line's end without the person's answer, and stands as such (`RunView::person_end`)
    /// unless the engine asked again meanwhile. The person's answer leaves no end to show.
    fn person_answer_taken(
        &mut self,
        id: RunId,
        line: &Arc<PersonAsked>,
        answer: PersonReply,
        cx: &mut Context<Self>,
    ) {
        if answer != PersonReply::Timeout {
            return;
        }
        // The asking is still the engine's last one: no asking came after it.
        let last = self
            .active
            .as_ref()
            .is_some_and(|a| a.id == id && a.person_last == line.token);
        if last && self.snapshot.current.as_ref().is_some_and(|r| r.id == id) {
            let end = Arc::new(PersonEnd {
                asked: line.clone(),
                answer: Known::Known(PersonReply::Timeout),
            });
            self.update_current(|r| r.person_end = Some(end), cx);
        }
    }

    /// The engine refused `answer` to the asking `token` and still asks it (an answer it did not
    /// take, one at a time): the question takes an answer again, the refusal is said, and a limit
    /// reached while the refused answer was on its way is not lost.
    fn person_answer_refused(
        &mut self,
        id: RunId,
        token: u64,
        answer: PersonReply,
        error: &ClientError,
        cx: &mut Context<Self>,
    ) {
        self.update_current(
            |r| {
                if let Some(p) = r.person.as_mut().filter(|p| p.asked.token == token) {
                    Arc::make_mut(p).answering = None;
                }
            },
            cx,
        );
        if self.active.as_ref().is_some_and(|a| a.id == id) {
            cx.emit(RunsEvent::ControlError {
                id,
                detail: hbs_schema::language::LocalizedText::render(|lang| error.detail_in(lang)),
            });
        }
        let now = cx.background_executor().now();
        let late = self.snapshot.current.as_ref().is_some_and(|r| {
            r.person.as_ref().is_some_and(|p| {
                p.asked.token == token && p.deadline.is_some_and(|deadline| deadline <= now)
            })
        });
        if late && answer != PersonReply::Timeout {
            self.person_timed_out(id, token, cx);
        }
    }

    /// The engine accepted a stop of the person's, sent by `stop` or as a debug Stop; the engine
    /// counts both alike. Either way the phase is `StopRequested`; the published stops tell the
    /// first from the second. The callers hold the active run.
    fn stop_accepted(&mut self, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        active.stops = active.stops.accepted();
        let stops = active.stops;
        self.update_current(
            |run| {
                run.phase = Phase::StopRequested;
                run.stops = stops;
                run.stop_pending = false;
            },
            cx,
        );
    }
    /// The station's single event consumer forwards notifications in order, on this foreground.
    pub fn receive(
        &mut self,
        generation: u64,
        event: &ClientEvent,
        cx: &mut Context<Self>,
    ) -> Result<(), RunError> {
        let Some(active) = self
            .active
            .as_mut()
            .filter(|a| a.generation == generation && !a.finishing)
        else {
            return Ok(());
        };
        // Diagnostics stay on the Station event and are not run progress.
        if !matches!(
            event,
            ClientEvent::Progress(_)
                | ClientEvent::Debug(_)
                | ClientEvent::Inspection(_)
                | ClientEvent::Person(_)
                | ClientEvent::PersonEnded(_)
                | ClientEvent::Finished(_)
                | ClientEvent::Ended(_)
        ) {
            return Ok(());
        }
        if active.starting || (active.stopping && !matches!(event, ClientEvent::Progress(_))) {
            active.waiting.push(event.clone());
        } else {
            self.apply(event, cx);
        }
        Ok(())
    }
    fn drain(&mut self, cx: &mut Context<Self>) {
        if let Some(active) = &mut self.active {
            for event in std::mem::take(&mut active.waiting) {
                self.apply(&event, cx);
            }
        }
    }
    fn apply(&mut self, event: &ClientEvent, cx: &mut Context<Self>) {
        let Some(active) = self.active.as_ref().filter(|a| !a.finishing) else {
            return;
        };
        match event {
            ClientEvent::Debug(report)
                if active.engine_run.as_ref() == Some(&report.run)
                    && self.snapshot.current.as_ref().is_some_and(|r| {
                        r.debug.as_ref().is_none_or(|d| d.token < report.token)
                    }) =>
            {
                self.update_current(
                    |r| {
                        if report.state == Known::Known(DebugState::StopRequested) {
                            r.phase = Phase::StopRequested;
                        }
                        r.debug = Some(report.clone());
                        r.debug_received = Some(std::time::Instant::now());
                    },
                    cx,
                );
            }
            // FX-LIVE fix round 1: the halt's inspection now. The halt and its receipt time are
            // the observation's; only what it shows of the run is replaced, so no row of the
            // panel shows what the engine no longer holds.
            ClientEvent::Inspection(again)
                if active.engine_run.as_ref() == Some(&again.run)
                    && self.snapshot.current.as_ref().is_some_and(|r| {
                        r.debug.as_ref().is_some_and(|d| d.token == again.token)
                    }) =>
            {
                self.update_current(
                    |r| {
                        if let Some(halt) = &r.debug {
                            let mut now = DebugChanged::clone(halt);
                            now.inspection = Some(again.inspection.clone());
                            r.debug = Some(Arc::new(now));
                        }
                    },
                    cx,
                );
            }
            // FX-ASK2: the engine asks the run's person. Its limit is measured from now in real
            // time on the model's clock; at its end the model answers `timeout`.
            ClientEvent::Person(asked) if active.engine_run.as_ref() == Some(&asked.run) => {
                let (id, token) = (active.id, asked.token);
                let received = cx.background_executor().now();
                // The wire gives `until >= at` (and the wait at most its limit).
                let left =
                    std::time::Duration::from_nanos(asked.until.0.saturating_sub(asked.at.1.0));
                // FX-ASK3 (F3): an instant the clock cannot hold is no deadline: the limit is not
                // measured, no `timeout` goes, and the model says why. Nothing stands in its
                // place.
                let deadline = person_deadline(received, left);
                let wait = Arc::new(PersonWait {
                    asked: asked.clone(),
                    received,
                    deadline,
                    answering: None,
                });
                // The timer starts here, at the receipt, so that it ends at `deadline` (package
                // LOAD-8). Made inside the task it started when the task first ran, which can be
                // after the clock moved: the `timeout` then came that much after the published
                // limit (a test clock moved by hand before any task ran: a whole limit late).
                let timer = deadline.map(|_| {
                    let limit = cx.background_executor().timer(left);
                    cx.spawn(async move |this, cx| {
                        limit.await;
                        let _ = this.update(cx, |s, cx| s.person_timed_out(id, token, cx));
                    })
                });
                if let Some(active) = &mut self.active {
                    active.person_timer = timer;
                    active.person_last = token;
                }
                self.update_current(
                    |r| {
                        r.person = Some(wait);
                        r.person_end = None;
                    },
                    cx,
                );
                if deadline.is_none() {
                    let nanos = left.as_nanos();
                    cx.emit(RunsEvent::ControlError {
                        id,
                        detail: hbs_schema::human_text!(
                            "The limit of the person line cannot be measured on this clock · {nanos} ns left",
                            "사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 {nanos} ns"
                        ),
                    });
                }
            }
            // The engine no longer asks that asking: the question goes, with its limit. An end
            // that names the line's answer (FX-ASK3: the engine's `timeout`) stands as the
            // line's end.
            ClientEvent::PersonEnded(ended)
                if active.engine_run.as_ref() == Some(&ended.run)
                    && self.snapshot.current.as_ref().is_some_and(|r| {
                        r.person
                            .as_ref()
                            .is_some_and(|p| p.asked.token == ended.token)
                    }) =>
            {
                if let Some(active) = &mut self.active {
                    active.person_timer = None;
                }
                self.update_current(
                    |r| {
                        let wait = r.person.take();
                        if let (Some(wait), Some(answer)) = (wait, &ended.answer) {
                            r.person_end = Some(Arc::new(PersonEnd {
                                asked: wait.asked.clone(),
                                answer: answer.clone(),
                            }));
                        }
                    },
                    cx,
                );
            }
            ClientEvent::Progress(progress)
                if active.engine_run.as_ref() == Some(&progress.run) =>
            {
                let frames = Arc::from(progress.frames.clone());
                self.update_current(|r| r.frames = frames, cx);
            }
            ClientEvent::Finished(finished)
                if active.engine_run.as_ref() == Some(&finished.run) =>
            {
                self.finished(finished, cx);
            }
            ClientEvent::Ended(reason) => {
                self.read_end(EndCause::EngineEnded(reason.clone()), None, cx)
            }
            _ => {}
        }
    }
    fn finished(&mut self, finished: &Finished, cx: &mut Context<Self>) {
        let Some(active) = self.active.as_ref() else {
            return;
        };
        let cause = if active.stops != AcceptedStops::None {
            EndCause::Stopped
        } else {
            EndCause::Finished
        };
        let exit = match finished.exit_code {
            0 => Some(ExitCode::Clean),
            1 => Some(ExitCode::Failed),
            2 => Some(ExitCode::Errored),
            3 => Some(ExitCode::NothingRan),
            4 => Some(ExitCode::Unconfirmed),
            code => {
                cx.emit(RunsEvent::ControlError {
                    id: active.id,
                    detail: hbs_schema::human_text!(
                        "Unknown exit code {code}",
                        "알 수 없는 종료 코드 {code}"
                    ),
                });
                None
            }
        };
        self.read_end(cause, exit, cx);
    }
    fn read_end(&mut self, cause: EndCause, exit: Option<ExitCode>, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        let id = active.id;
        active.finishing = true;
        let Some(folder) = self
            .snapshot
            .current
            .as_ref()
            .and_then(|r| r.folder.clone())
        else {
            self.end(cause, exit, Err(ResultsError::NoRecord), cx);
            return;
        };
        let work = cx.background_spawn(async move { super::load::record(&folder) });
        cx.spawn(async move |this, cx| {
            let results = work.await;
            let _ = this.update(cx, |s, cx| {
                if s.active.as_ref().is_some_and(|a| a.id == id) {
                    s.end(cause, exit, results, cx);
                }
            });
        })
        .detach();
    }
    fn end(
        &mut self,
        cause: EndCause,
        exit: Option<ExitCode>,
        results: Result<Arc<RunResults>, ResultsError>,
        cx: &mut Context<Self>,
    ) {
        let in_series = self.active.take().is_some_and(|active| active.in_series);
        let cause = match (&cause, results.as_ref().ok().and_then(|r| r.control_loss)) {
            (EndCause::Finished | EndCause::Stopped, Some(reason)) => EndCause::ControlLost(reason),
            _ => cause,
        };
        let snapshot = Arc::make_mut(&mut self.snapshot);
        let Some(current) = &mut snapshot.current else {
            return;
        };
        let run = Arc::make_mut(current);
        run.phase = Phase::Ended;
        run.stop_pending = false;
        run.frames = Arc::from([]);
        // No question outlives its run (FX-ASK2): the engine's rules decide what an unanswered
        // line became, and the record says it. Nor does a line's end (FX-ASK3).
        run.person = None;
        run.person_end = None;
        run.outcome = Some(Arc::new(RunOutcome {
            cause,
            exit,
            results,
        }));
        // The series of DUT profiles keeps the run's end (FX-START), in the order of the runs.
        if in_series && let Some(series) = &mut snapshot.series {
            let series = Arc::make_mut(series);
            let mut ended = series.ended.to_vec();
            ended.push(current.clone());
            series.ended = ended.into();
        }
        self.changed(cx);
    }

    /// A choice of several DUT profiles starts (FX-START, judgment D-28): the runs started from
    /// now on are its runs, one per profile in `profiles`' order, until each has ended or
    /// [`Runs::stop_series`]. The series before is replaced.
    pub fn begin_series(&mut self, profiles: Arc<[Arc<Path>]>, cx: &mut Context<Self>) {
        Arc::make_mut(&mut self.snapshot).series = Some(Arc::new(RunSeries {
            profiles,
            ended: Arc::from([]),
            stopped: None,
        }));
        self.changed(cx);
    }

    /// The series of DUT profiles under way stops for `why` (a person's stop, a start that could
    /// not be made): the profiles that did not run do not. A series that ended or none changes
    /// nothing.
    pub fn stop_series(
        &mut self,
        why: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) {
        let snapshot = Arc::make_mut(&mut self.snapshot);
        let Some(series) = &mut snapshot.series else {
            return;
        };
        if series.stopped.is_some() || series.ended.len() >= series.profiles.len() {
            return;
        }
        Arc::make_mut(series).stopped = Some(why);
        self.changed(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_single_test_and_tag_send_the_saved_paths_and_unchanged_digests() {
        let sha = "a".repeat(64);
        let digest = Digest::new(&format!("sha256:{sha}")).unwrap_or_else(|| panic!("hand digest"));
        let file = RunInputFile {
            path: Path::new("example/test.hbt").into(),
            digest: digest.clone(),
        };
        let leaf = RunInputFile {
            path: Path::new("example/leaf.dut.toml").into(),
            digest: digest.clone(),
        };
        let parent = RunInputFile {
            path: Path::new("example/parent.dut.toml").into(),
            digest: digest.clone(),
        };
        let mut request = RunRequest {
            target: RunTarget::Simulated,
            file: file.clone(),
            scope: RunScope::File,
            inputs: Arc::from([file, leaf.clone(), parent.clone()]),
            profile_chain: Arc::from([leaf, parent]),
            input_digest: digest,
            out: Path::new("example/out").into(),
        };
        let tag = Name::new("fast").unwrap_or_else(|| panic!("hand tag"));
        for (scope, tests, tags) in [
            (RunScope::File, vec![], vec![]),
            (
                RunScope::Test("Example one".into()),
                vec!["Example one"],
                vec![],
            ),
            (RunScope::Tag(tag), vec![], vec!["fast"]),
        ] {
            request.scope = scope;
            let none = RunChoices::default();
            let header = message(&request, &none, false)
                .unwrap_or_else(|error| panic!("request: {error:?}"));
            assert_eq!(header.selection.tests, tests);
            assert_eq!(header.selection.tags, tags);
            assert_eq!(header.tests.len(), 1);
            assert_eq!(header.tests[0].path, "example/test.hbt");
            assert_eq!(header.tests[0].sha256, sha);
            assert_eq!(
                header
                    .profile_chain
                    .iter()
                    .map(|f| f.path.as_str())
                    .collect::<Vec<_>>(),
                ["example/leaf.dut.toml", "example/parent.dut.toml"]
            );
            assert_eq!(header.input_sha256.as_deref(), Some(sha.as_str()));
            assert!(header.test_inputs.is_empty());
            assert!(header.images.is_empty());
            assert_eq!(header.real_time, None);
            assert_eq!(header.output_parent, "example/out");
            assert_eq!(header.target, Known::Known(Target::Simulated));
            assert_eq!(header.bench_session, None);
            // FX-SIMMON: a simulated run subscribes its monitor only for a model that shows run
            // monitors; a bench run never does (its connection's monitor is subscribed apart).
            assert_eq!(header.monitor, None);
            let monitored = message(&request, &none, true).unwrap();
            assert_eq!(monitored.monitor, Some(true));
            assert_eq!(
                StartRequest {
                    monitor: None,
                    ..monitored
                },
                header
            );
            request.target = RunTarget::Bench { session: 42 };
            let bench = message(&request, &none, false).unwrap();
            assert_eq!(bench.target, Known::Known(Target::Bench));
            assert_eq!(bench.bench_session, Some(42));
            assert_eq!(message(&request, &none, true).unwrap().monitor, None);
            assert_eq!(bench.selection, header.selection);
            assert_eq!(bench.tests, header.tests);
            assert_eq!(bench.profile_chain, header.profile_chain);
            assert_eq!(bench.input_sha256, header.input_sha256);
            request.target = RunTarget::Simulated;
        }
    }

    /// FX-START: a run of two test files, a tag, an image override and real speed is the start
    /// of the hand transcript `fixtures/s9/start/start.transcript` (its paths masked): each
    /// file's own run digest in `test_inputs` and no whole-run digest, the image's name and
    /// path, `real_time`. A bench run of the same choices drops real speed. The slips: the other
    /// files dropped or reordered, the first file's digest sent as the whole run's, the image
    /// lost, real speed on a bench start or on a start that did not ask for it.
    #[test]
    fn a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start() {
        const TRANSCRIPT: &str = include_str!("../../../fixtures/s9/start/start.transcript");
        let digest = |fill: char| {
            Digest::new(&format!("sha256:{}", fill.to_string().repeat(64)))
                .unwrap_or_else(|| panic!("hand digest"))
        };
        let file = |path: &str, fill: char| RunInputFile {
            path: Path::new(path).into(),
            digest: digest(fill),
        };
        let request = RunRequest {
            target: RunTarget::Simulated,
            file: file("C:/EXAMPLE/project/tests/boot.hbt", '1'),
            scope: RunScope::Tag(Name::new("smoke").unwrap_or_else(|| panic!("hand tag"))),
            inputs: Arc::from([]),
            profile_chain: Arc::from([file("C:/EXAMPLE/project/duts/board_a.dut.toml", '3')]),
            input_digest: digest('4'),
            out: Path::new("C:/EXAMPLE/project/.hbstudio/runs").into(),
        };
        let choices = RunChoices {
            selected_file: None,
            more: Arc::from([RunMoreFile {
                file: file("C:/EXAMPLE/project/tests/power.hbt", '2'),
                input_digest: digest('5'),
            }]),
            images: Arc::from([RunImage {
                name: Name::new("app").unwrap_or_else(|| panic!("hand name")),
                path: Path::new("C:/EXAMPLE/build/app.elf").into(),
            }]),
            real_time: true,
            started_by: None,
            suite: None,
        };
        let start =
            message(&request, &choices, false).unwrap_or_else(|error| panic!("request: {error:?}"));
        let physical = "C:/EXAMPLE/project/scenarios/boot.hbt";
        let selected = RunChoices {
            selected_file: Some(Path::new(physical).into()),
            ..choices.clone()
        };
        let engine = message(&request, &selected, false).unwrap();
        assert_eq!(engine.tests[0].path, physical);
        assert_eq!(engine.tests[0].sha256, start.tests[0].sha256);
        assert_eq!(engine.tests[1], start.tests[1]);
        use hbs_wire::device::Body;
        let method = hbs_engine_client::ControlMethod::Start.as_str();
        let expected = TRANSCRIPT
            .lines()
            .find_map(|line| {
                line.strip_prefix("> ")
                    .filter(|line| line.contains(&format!("\"{method}\"")))
            })
            .unwrap_or_else(|| panic!("the transcript starts a run"));
        // The request's envelope is the transcript's (its id, its method), up to its params:
        // the second object of the line.
        let params = 1 + expected[1..]
            .find('{')
            .unwrap_or_else(|| panic!("the start line has its params"));
        let line = format!(
            "{}{}}}",
            &expected[..params],
            start
                .encode()
                .unwrap_or_else(|error| panic!("{error:?}"))
                .get()
        );
        assert_eq!(
            hbs_engine_client::mask_transcript_line(&line)
                .unwrap_or_else(|error| panic!("{error:?}")),
            expected
        );
        // Without the choices the start is the one file's, as before.
        let one = message(&request, &RunChoices::default(), false)
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!((one.tests.len(), one.input_sha256.is_some()), (1, true));
        assert_eq!((one.images.len(), one.real_time), (0, None));
        let mut bench = request;
        bench.target = RunTarget::Bench { session: 3 };
        let bench = message(&bench, &choices, false).unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(bench.real_time, None);
        assert_eq!(bench.test_inputs, start.test_inputs);
        assert_eq!(bench.images, start.images);
    }

    /// SUITE-G (ADR 0058, `hbs_runs.md` "P2-C"): a run suite's start is the hand body that the
    /// engine accepts, the first body of `fixtures/s11/suites/start.lines`, byte for byte: the
    /// entries' test files in entry order, an empty selection, the suite's one run input digest
    /// as `input_sha256`, no `test_inputs`, and the suite file last. A suite whose run selects a
    /// test is refused before any start. The slips: each file's digest sent (`test_inputs`, which
    /// the engine does not read with a suite), the first file's digest sent as the suite's, the
    /// suite member left out, a selection the engine refuses (`suite_selection`).
    #[test]
    fn a_run_suites_start_is_the_hand_body_the_engine_accepts() {
        const START: &str = include_str!("../../../fixtures/s11/suites/start.lines");
        let file = |path: &str, hex: &str| RunInputFile {
            path: Path::new(path).into(),
            digest: Digest::new(&format!("sha256:{hex}")).unwrap_or_else(|| panic!("hand digest")),
        };
        let fail = "66cf99ca6ebfdf8de40e57e477f62e12cc38f402433fd85a304e0214cdaab7f7";
        let pass = "c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e";
        let mut request = RunRequest {
            target: RunTarget::Simulated,
            file: file("tests/fail_current.hbt", fail),
            scope: RunScope::File,
            inputs: Arc::from([]),
            profile_chain: Arc::from([file(
                "duts/board_a.dut.toml",
                "3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c",
            )]),
            input_digest: file("", fail).digest,
            out: Path::new("runs").into(),
        };
        let choices = RunChoices {
            more: Arc::from([RunMoreFile {
                file: file("tests/pass.hbt", pass),
                input_digest: file("", pass).digest,
            }]),
            suite: Some(RunSuite {
                file: file(
                    "suites/nightly.suite.toml",
                    "4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5",
                ),
                name: Arc::from("nightly"),
                input_digest: file(
                    "",
                    "25d0d49a8d26c5d6ec953b9879adf5b03c7b09c1b54c07dd46c7a0a2dee50181",
                )
                .digest,
            }),
            ..RunChoices::default()
        };
        use hbs_wire::device::Body;
        let start = message(&request, &choices, false).unwrap_or_else(|error| panic!("{error:?}"));
        let body = start.encode().unwrap_or_else(|error| panic!("{error:?}"));
        let lines: Vec<&str> = START.lines().collect();
        assert_eq!(lines[0], "hbs-lines 1 control");
        assert_eq!(body.get(), lines[1]);
        request.scope = RunScope::Tag(Name::new("smoke").unwrap_or_else(|| panic!("hand tag")));
        assert!(matches!(
            message(&request, &choices, false),
            Err(RunError::InvalidInput(_))
        ));
    }
}
