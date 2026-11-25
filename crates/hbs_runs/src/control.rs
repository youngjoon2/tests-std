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
fn message(request: &RunRequest, monitored: bool) -> Result<StartRequest, RunError> {
    let (tests, tags) = match &request.scope {
        RunScope::File => (Vec::new(), Vec::new()),
        RunScope::Test(title) => (vec![title.to_string()], Vec::new()),
        RunScope::Tag(name) => (Vec::new(), vec![name.as_str().into()]),
    };
    // A simulated run of a model that shows run monitors subscribes its monitor (FX-SIMMON). A
    // bench run's evidence is its connection's monitor (`bench.observe`).
    let (target, bench_session, monitor) = match request.target {
        RunTarget::Simulated => (Target::Simulated, None, monitored.then_some(true)),
        RunTarget::Bench { session } => (Target::Bench, Some(session), None),
    };
    Ok(StartRequest {
        monitor,
        bench_session,
        tests: vec![input(&request.file)?],
        profile_chain: request
            .profile_chain
            .iter()
            .map(input)
            .collect::<Result<_, _>>()?,
        input_sha256: request.input_digest.hex().into(),
        target: Known::Known(target),
        selection: Selection { tests, tags },
        output_parent: wire_path(&request.out)?,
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
        generation: u64,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
        cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        self.start_selection(generation, control, request, None, cx)
    }
    pub fn start_debug(
        &mut self,
        generation: u64,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
        breakpoints: Vec<hbs_schema::StepRef>,
        pause_on_failure: bool,
        cx: &mut Context<Self>,
    ) -> Result<RunId, RunError> {
        self.start_selection(
            generation,
            control,
            request,
            Some((breakpoints, pause_on_failure)),
            cx,
        )
    }
    fn start_selection(
        &mut self,
        generation: u64,
        control: Rc<RefCell<EngineControl>>,
        request: RunRequest,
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
        let message = message(&request, self.monitor_runs)?;
        self.next_id = self.next_id.checked_add(1).ok_or_else(|| {
            RunError::InvalidInput(hbs_schema::human_text!(
                "Run identifiers exhausted",
                "실행 번호를 모두 사용함"
            ))
        })?;
        let id = RunId(self.next_id);
        let request = Arc::new(request);
        let reply = match debug {
            Some((breakpoints, pause_on_failure)) => {
                control
                    .borrow_mut()
                    .start_debug(hbs_engine_client::DebugStart {
                        start: message,
                        breakpoints,
                        pause_on_failure,
                    })
            }
            None => control.borrow_mut().start(message),
        };
        if self.reviewed.dispatched(request.as_ref(), debugging) {
            self.save_reviews(cx);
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
        });
        let snapshot = Arc::make_mut(&mut self.snapshot);
        snapshot.last = Some(request.clone());
        snapshot.current = Some(Arc::new(RunView {
            debug: None,
            debug_received: None,
            id,
            generation,
            engine_run: None,
            request,
            phase: Phase::Starting,
            stops: AcceptedStops::None,
            stop_pending: false,
            frames: Arc::from([]),
            folder: None,
            outcome: None,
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
        self.active.take();
        let cause = match (&cause, results.as_ref().ok().and_then(|r| r.control_loss)) {
            (EndCause::Finished | EndCause::Stopped, Some(reason)) => EndCause::ControlLost(reason),
            _ => cause,
        };
        self.update_current(
            |run| {
                run.phase = Phase::Ended;
                run.stop_pending = false;
                run.frames = Arc::from([]);
                run.outcome = Some(Arc::new(RunOutcome {
                    cause,
                    exit,
                    results,
                }));
            },
            cx,
        );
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
            let header =
                message(&request, false).unwrap_or_else(|error| panic!("request: {error:?}"));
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
            assert_eq!(header.input_sha256, sha);
            assert_eq!(header.output_parent, "example/out");
            assert_eq!(header.target, Known::Known(Target::Simulated));
            assert_eq!(header.bench_session, None);
            // FX-SIMMON: a simulated run subscribes its monitor only for a model that shows run
            // monitors; a bench run never does (its connection's monitor is subscribed apart).
            assert_eq!(header.monitor, None);
            let monitored = message(&request, true).unwrap();
            assert_eq!(monitored.monitor, Some(true));
            assert_eq!(
                StartRequest {
                    monitor: None,
                    ..monitored
                },
                header
            );
            request.target = RunTarget::Bench { session: 42 };
            let bench = message(&request, false).unwrap();
            assert_eq!(bench.target, Known::Known(Target::Bench));
            assert_eq!(bench.bench_session, Some(42));
            assert_eq!(message(&request, true).unwrap().monitor, None);
            assert_eq!(bench.selection, header.selection);
            assert_eq!(bench.tests, header.tests);
            assert_eq!(bench.profile_chain, header.profile_chain);
            assert_eq!(bench.input_sha256, header.input_sha256);
            request.target = RunTarget::Simulated;
        }
    }
}
