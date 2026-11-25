use crate::{ConfirmState, RunPanelError, RunServices, WorkStep};
use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_runs::{Phase, RunInputFile, RunRequest, RunScope, Runs, RunsEvent};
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
    match r {
        RunInputsReason::NotATest => lang.label("Not a test file", "테스트 파일이 아님").into(),
        RunInputsReason::Stale => lang.label("Stale analysis", "분석이 낡음").into(),
        RunInputsReason::Unsaved(paths) => hbs_ui::ui_format!(
            lang,
            "Unsaved · {}",
            "저장 안 됨 · {}",
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        RunInputsReason::NoDutProfile => lang
            .label("No DUT profile selected", "DUT 프로필을 고르지 않음")
            .into(),
        RunInputsReason::NoRunFolder => lang
            .label("No run record folder", "실행 기록 폴더가 없음")
            .into(),
        RunInputsReason::Layer(r) => {
            hbs_workspace::layer_reason_text_in(r, crate::model_language(lang))
        }
        RunInputsReason::Input(s) => s.text(crate::model_language(lang)).to_owned(),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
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
                    "Check bench connection before simulation",
                    "시뮬레이션 전에 벤치 연결 상태를 확인해야 함",
                )
            })));
        }
        return Ok(hbs_runs::RunTarget::Simulated);
    }
    let bench = &snap.bench;
    let id = bench.connection.ok_or_else(|| {
        error(crate::words(|lang| {
            lang.label("No bench connection", "벤치 연결 없음")
        }))
    })?;
    let files = bench.files.as_deref().ok_or_else(|| {
        error(crate::words(|lang| {
            lang.label(
                "Cannot verify connection files",
                "연결 파일을 확인할 수 없음",
            )
        }))
    })?;
    if context.bench.as_deref() != Some(Path::new(&files.bench.path))
        || context.dut.as_deref() != files.profile_chain.first().map(|f| Path::new(&f.path))
    {
        return Err(error(crate::words(|lang| {
            lang.label(
                "Selected DUT or bench differs from the connection",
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
    Started,
    Failed(hbs_schema::language::LocalizedText),
    Idle,
}
struct Pending {
    mode: Option<bool>,
    resolving: Option<Arc<()>>,
    resolved: Option<Arc<hbs_workspace::RunBreakpoints>>,
    document: DocumentId,
    scope: RunScope,
    saving: HashMap<DocumentId, Revision>,
    saved: bool,
    request: Option<(AnalysisKey, RunRequest)>,
}
struct LiveMarks {
    run: hbs_runs::RunId,
    accepted: Arc<hbs_workspace::RunBreakpoints>,
    busy: bool,
    changed: bool,
    started: bool,
}
pub(super) struct Launch {
    pub(super) review_for_rerun: bool,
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
    opening: Option<(OpenRequest, RunScope)>,
    generation: Option<u64>,
    owns_session: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<LaunchEvent> for Launch {}
impl Launch {
    pub fn new(s: &RunServices, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.subscribe(&s.station, Self::station_event),
            cx.subscribe(&s.runs, Self::runs_event),
            cx.subscribe(&s.documents, Self::doc_event),
            cx.subscribe(&s.documents, Self::breakpoint_event),
            cx.subscribe(&s.analysis, Self::analysis_event),
        ];
        Self {
            live: None,
            last_mode: None,
            review: None,
            review_for_rerun: false,
            station: s.station.clone(),
            runs: s.runs.clone(),
            analysis: s.analysis.clone(),
            documents: s.documents.clone(),
            context: s.context.clone(),
            project: s.project.clone(),
            work: None,
            pending: None,
            opening: None,
            generation: None,
            owns_session: false,
            _subscriptions: subscriptions,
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
            cx.emit(LaunchEvent::Idle);
            return;
        }
        self.runs
            .update(cx, |runs, _| runs.confirm_review(shown.review()));
        let _outcome = self.advance(true, cx);
    }
    pub(super) fn dismiss_review(&mut self, cx: &mut Context<Self>) {
        if let Some(review) = self.review.clone() {
            self.answer_review(&review, false, cx);
        }
    }
    fn set_work(&mut self, w: WorkStep, cx: &mut Context<Self>) {
        self.work = Some(w.clone());
        cx.emit(LaunchEvent::State(w));
    }
    fn fail(&mut self, detail: hbs_schema::language::LocalizedText, cx: &mut Context<Self>) {
        self.work = None;
        self.pending = None;
        self.opening = None;
        self.review = None;
        self.runs.update(cx, |runs, _| runs.cancel_review());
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
        cx.emit(LaunchEvent::Failed(detail));
    }
    fn available(&self, cx: &Context<Self>) -> Result<(), RunPanelError> {
        if self.pending.is_some()
            || self.opening.is_some()
            || self.generation.is_some()
            || self
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != Phase::Ended)
        {
            return Err(error(crate::words(|lang| {
                lang.label("Another run is in progress", "다른 실행이 진행 중임")
            })));
        }
        Ok(())
    }
    pub fn confirm(
        &mut self,
        doc: DocumentId,
        scope: RunScope,
        mode: Option<bool>,
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        self.review_for_rerun = false;
        self.documents.update(cx, |docs, cx| {
            docs.select_debug_scope(doc, debug_selection(&scope), cx)
        });
        self.pending = Some(Pending {
            mode,
            resolving: None,
            resolved: None,
            document: doc,
            scope,
            saving: HashMap::new(),
            saved: false,
            request: None,
        });
        self.advance(false, cx)
    }
    pub fn rerun(
        &mut self,
        request: &RunRequest,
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
        if let Some(id) = self.id(&request.file.path, cx) {
            self.pending = Some(Pending {
                mode: self.last_mode,
                resolving: None,
                resolved: None,
                document: id,
                scope: request.scope.clone(),
                saving: HashMap::new(),
                saved: false,
                request: None,
            });
            return self.advance(true, cx);
        }
        let opening = self
            .documents
            .update(cx, |d, cx| d.open(&request.file.path, cx))
            .map_err(|e| {
                error(crate::words(|lang| {
                    format!(
                        "{} · {}",
                        request.file.path.display(),
                        hbs_workspace::document_words::open_error_text_in(
                            crate::model_language(lang),
                            &e
                        )
                    )
                }))
            })?;
        self.opening = Some((opening, request.scope.clone()));
        self.set_work(WorkStep::Analysis, cx);
        Ok(())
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
            || p.request.is_some()
            || p.resolving.is_some()
            || !p.saving.is_empty()
        {
            return Ok(());
        }
        let id = p.document;
        let saved = p.saved;
        let scope = p.scope.clone();
        match self.analysis.read(cx).run_inputs(id) {
            RunInputsState::Unavailable(RunInputsReason::Stale) if wait_stale || saved => {
                self.set_work(WorkStep::Analysis, cx);
                Ok(())
            }
            RunInputsState::Unavailable(RunInputsReason::Unsaved(paths)) if !saved => {
                let mut saving = HashMap::new();
                for path in paths.iter() {
                    let Some(id) = self.id(path, cx) else {
                        let r = error(crate::words(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Document to save closed · {}",
                                "저장할 문서가 닫힘 · {}",
                                path.display()
                            )
                        }));
                        self.fail(crate::words(|lang| r.text(lang)), cx);
                        return Err(r);
                    };
                    if saving.contains_key(&id) {
                        continue;
                    }
                    match self.documents.update(cx, |d, cx| d.save(id, cx)) {
                        Ok(revision) => {
                            saving.insert(id, revision);
                        }
                        Err(e) => {
                            let r = error(crate::words(|lang| {
                                format!(
                                    "{} · {}",
                                    path.display(),
                                    hbs_workspace::document_words::save_cause_text_in(
                                        crate::model_language(lang),
                                        &e
                                    )
                                )
                            }));
                            self.fail(crate::words(|lang| r.text(lang)), cx);
                            return Err(r);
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
            RunInputsState::Unavailable(r) => {
                let r = error(crate::words(|lang| reason(lang, &r)));
                self.fail(crate::words(|lang| r.text(lang)), cx);
                Err(r)
            }
            RunInputsState::Ready(ready) => {
                // Project and context changes can precede Analysis's delivery of their events.
                if !self.current_inputs(id, &ready, cx) {
                    self.set_work(WorkStep::Analysis, cx);
                    return Ok(());
                }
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
                                    lang.label("No runnable analysis", "실행 가능한 분석 없음")
                                }),
                                cx,
                            );
                            return Err(error(crate::words(|lang| {
                                lang.label("No runnable analysis", "실행 가능한 분석 없음")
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
                                        p.resolved = Some(Arc::new(resolved));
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
                let context = self.context.read(cx).snapshot();
                let target = match authorized_target(self.station.read(cx), &context) {
                    Ok(t) => t,
                    Err(e) => {
                        self.fail(crate::words(|lang| e.text(lang)), cx);
                        return Err(e);
                    }
                };
                let mut request = make_request(&ready, scope);
                request.target = target;
                if let Some(review) = self
                    .runs
                    .update(cx, |r, _| r.run_review(&request, mode.is_some()))
                {
                    self.review = Some(crate::review::Prompt::new(review));
                    self.set_work(WorkStep::Review, cx);
                    return Ok(());
                }
                let bench_run = matches!(request.target, hbs_runs::RunTarget::Bench { .. });
                if bench_run || self.station.read(cx).snapshot().session == SessionState::Ready {
                    let Some((generation, control)) = self.station.read(cx).ready_control() else {
                        let e = error(crate::words(|lang| {
                            lang.label("No open bench control channel", "열린 벤치 제어 통로 없음")
                        }));
                        self.fail(crate::words(|lang| e.text(lang)), cx);
                        return Err(e);
                    };
                    self.owns_session = !bench_run;
                    self.generation = Some(generation);
                    self.pending = None;
                    let result = self.runs.update(cx, |s, cx| match (mode, &resolved) {
                        (Some(pause), Some(r)) => {
                            s.start_debug(generation, control, request, r.steps.to_vec(), pause, cx)
                        }
                        _ => s.start(generation, control, request, cx),
                    });
                    match result {
                        Ok(id) => {
                            self.begin_live(id, resolved, cx);
                            self.last_mode = mode;
                            self.work = None;
                            cx.emit(LaunchEvent::Started);
                            return Ok(());
                        }
                        Err(e) => {
                            let e = error(crate::words(|lang| {
                                e.reason_in(crate::model_language(lang))
                            }));
                            self.fail(crate::words(|lang| e.text(lang)), cx);
                            return Err(e);
                        }
                    }
                }
                match self.station.update(cx, |s, cx| s.start_session(cx)) {
                    Ok(()) => {
                        self.owns_session = true;
                        self.generation = Some(self.station.read(cx).snapshot().generation);
                        if let Some(p) = &mut self.pending {
                            p.request = Some((ready.key, request));
                        }
                        self.set_work(WorkStep::Session, cx);
                        Ok(())
                    }
                    Err(e) => {
                        let r = error(crate::words(|lang| {
                            e.message_in(crate::model_language(lang))
                        }));
                        self.fail(crate::words(|lang| r.text(lang)), cx);
                        Err(r)
                    }
                }
            }
        }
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
                if self.opening.as_ref().is_some_and(|(r, _)| r == request) =>
            {
                if let Some((_, scope)) = self.opening.take() {
                    self.pending = Some(Pending {
                        mode: self.last_mode,
                        resolving: None,
                        resolved: None,
                        document: *id,
                        scope,
                        saving: HashMap::new(),
                        saved: false,
                        request: None,
                    });
                    let _ = self.advance(true, cx);
                }
            }
            DocumentEvent::OpenFailed {
                request,
                path,
                error,
            } if self.opening.as_ref().is_some_and(|(r, _)| r == request) => self.fail(
                crate::words(|lang| {
                    format!(
                        "{} · {}",
                        path.display(),
                        hbs_workspace::document_words::open_error_text_in(
                            crate::model_language(lang),
                            error
                        )
                    )
                }),
                cx,
            ),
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
                self.fail(
                    crate::words(|lang| {
                        hbs_ui::ui_format!(
                            lang,
                            "Save failed · {}",
                            "저장하지 못함 · {}",
                            hbs_workspace::document_words::save_cause_text_in(
                                crate::model_language(lang),
                                error
                            )
                        )
                    }),
                    cx,
                )
            }
            DocumentEvent::Closed { id }
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.document == *id || p.saving.contains_key(id)) =>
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
            && self.pending.as_ref().is_some_and(|p| p.document == *id)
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
                let Some((key, request)) = p.request else {
                    self.fail(
                        crate::words(|lang| {
                            lang.label("No prepared run inputs", "준비한 실행 입력 없음")
                        }),
                        cx,
                    );
                    return;
                };
                if !matches!(self.analysis.read(cx).run_inputs(p.document),RunInputsState::Ready(now) if now.key==key && now.digest==request.input_digest && self.current_inputs(p.document, &now, cx))
                {
                    self.fail(
                        crate::words(|lang| lang.label("Run inputs changed", "실행 입력이 바뀜")),
                        cx,
                    );
                    return;
                }
                let still_same = p.resolved.as_ref().map_or(p.mode.is_none(), |r| {
                    r.basis.saved.key == key && r.current(self.documents.read(cx))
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
                match self.runs.update(cx, |s, cx| match (p.mode, &p.resolved) {
                    (Some(pause), Some(r)) => s.start_debug(
                        *generation,
                        control.clone(),
                        request,
                        r.steps.to_vec(),
                        pause,
                        cx,
                    ),
                    _ => s.start(*generation, control.clone(), request, cx),
                }) {
                    Ok(id) => {
                        self.begin_live(id, p.resolved, cx);
                        self.last_mode = p.mode;
                        self.work = None;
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
                    SessionState::Ended(SessionEnd::Unavailable(reason)) => self.fail(
                        crate::words(|lang| reason.message_in(crate::model_language(lang))),
                        cx,
                    ),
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
                    SessionState::ControlEnded(reason) => self.fail(
                        crate::words(|lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Control channel ended · {}",
                                "제어 통로 끝남 · {}",
                                reason.detail_in(crate::model_language(lang))
                            )
                        }),
                        cx,
                    ),
                    _ => {}
                }
            }
            StationEvent::ClientError { generation, error }
                if self.generation == Some(*generation) =>
            {
                if self.pending.is_some() {
                    self.fail(
                        crate::words(|lang| error.detail_in(crate::model_language(lang))),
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
        if self.generation.is_some()
            && self.pending.is_none()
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
fn make_request(i: &RunInputs, scope: RunScope) -> RunRequest {
    RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: file(&i.test),
        scope,
        profile_chain: i.profile_chain.iter().map(file).collect(),
        inputs: i.files.iter().map(file).collect(),
        input_digest: i.digest.clone(),
        out: i.out.clone(),
    }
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
    }
}
