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

pub(super) fn error(s: impl Into<Arc<str>>) -> RunPanelError {
    RunPanelError::Unavailable(s.into())
}
pub(super) fn reason(r: &RunInputsReason) -> String {
    match r {
        RunInputsReason::NotATest => "테스트 파일이 아님".into(),
        RunInputsReason::Stale => "분석이 낡음".into(),
        RunInputsReason::Unsaved(paths) => format!(
            "저장 안 됨 · {}",
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        RunInputsReason::NoDutProfile => "DUT 프로필을 고르지 않음".into(),
        RunInputsReason::NoRunFolder => "실행 기록 폴더가 없음".into(),
        RunInputsReason::Layer(r) => hbs_workspace::layer_reason_text(r),
        RunInputsReason::Input(s) => s.to_string(),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
/// The host observation and the selected paths must refer to the same open session.
pub(super) fn authorized_target(
    station: &Station,
    context: &hbs_workspace::ContextSnapshot,
) -> Result<hbs_runs::RunTarget, RunPanelError> {
    let snap = station.snapshot();
    if context.target != Some(Target::Bench) {
        if snap.bench.connection.is_some() || snap.bench.pending.is_some() || snap.bench.stale {
            return Err(error("시뮬레이션 전에 벤치 연결 상태를 확인해야 함"));
        }
        return Ok(hbs_runs::RunTarget::Simulated);
    }
    let bench = &snap.bench;
    let id = bench.connection.ok_or_else(|| error("벤치 연결 없음"))?;
    let files = bench
        .files
        .as_deref()
        .ok_or_else(|| error("연결 파일을 확인할 수 없음"))?;
    if context.bench.as_deref() != Some(Path::new(&files.bench.path))
        || context.dut.as_deref() != files.profile_chain.first().map(|f| Path::new(&f.path))
    {
        return Err(error("선택한 DUT 또는 벤치가 연결과 다름"));
    }
    if !bench.current_observation().is_some_and(|r| {
        r.fingerprint.is_some()
            && r.state == hbs_station::Known::Known(hbs_station::BenchPhase::Armed)
    }) {
        return Err(error("현재 벤치의 무장을 확인할 수 없음"));
    }
    Ok(hbs_runs::RunTarget::Bench { session: id })
}

#[derive(Clone)]
pub(super) enum LaunchEvent {
    State(WorkStep),
    Started,
    Failed(Arc<str>),
    Idle,
}
struct Pending {
    mode: Option<bool>,
    resolving: Option<Arc<()>>,
    resolved: Option<Arc<hbs_workspace::SourceBreakpoints>>,
    document: DocumentId,
    scope: RunScope,
    saving: HashMap<DocumentId, Revision>,
    saved: bool,
    request: Option<(AnalysisKey, RunRequest)>,
}
pub(super) struct Launch {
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
            cx.subscribe(&s.analysis, Self::analysis_event),
        ];
        Self {
            last_mode: None,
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
    fn set_work(&mut self, w: WorkStep, cx: &mut Context<Self>) {
        self.work = Some(w.clone());
        cx.emit(LaunchEvent::State(w));
    }
    fn fail(&mut self, detail: impl Into<Arc<str>>, cx: &mut Context<Self>) {
        self.work = None;
        self.pending = None;
        self.opening = None;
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
        cx.emit(LaunchEvent::Failed(detail.into()));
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
            return Err(error("다른 실행이 진행 중임"));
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
        let profile = request
            .profile_chain
            .first()
            .ok_or_else(|| error("마지막 실행의 DUT 프로필 없음"))?;
        let context = self.context.read(cx).snapshot();
        if let hbs_runs::RunTarget::Bench { .. } = request.target {
            let current = authorized_target(self.station.read(cx), &context)?;
            if current != request.target || context.dut.as_ref() != Some(&profile.path) {
                return Err(error("다시 실행할 벤치 세션 또는 DUT가 달라짐"));
            }
        } else if context.dut.as_ref() != Some(&profile.path)
            || context.target != Some(Target::Simulation)
        {
            let b = &self.station.read(cx).snapshot().bench;
            if b.connection.is_some() || b.stale || b.pending.is_some() {
                return Err(error("시뮬레이션 전에 벤치 연결 상태를 확인해야 함"));
            }
            self.context.update(cx, |s, cx| {
                s.set(
                    Some(profile.path.clone()),
                    context.bench.clone(),
                    Some(Target::Simulation),
                    cx,
                )
            });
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
                error(format!(
                    "{} · {}",
                    request.file.path.display(),
                    hbs_workspace::document_words::open_error_text(&e)
                ))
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
        if p.request.is_some() || p.resolving.is_some() || !p.saving.is_empty() {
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
                        let r = error(format!("저장할 문서가 닫힘 · {}", path.display()));
                        self.fail(r.to_string(), cx);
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
                            let r = error(format!(
                                "{} · {}",
                                path.display(),
                                hbs_workspace::document_words::save_cause_text(&e)
                            ));
                            self.fail(r.to_string(), cx);
                            return Err(r);
                        }
                    }
                }
                if saving.is_empty() {
                    let r = error("저장할 입력 목록이 비어 있음");
                    self.fail(r.to_string(), cx);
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
                let r = error(reason(&r));
                self.fail(r.to_string(), cx);
                Err(r)
            }
            RunInputsState::Ready(ready) => {
                // Project and context changes can precede Analysis's delivery of their events.
                if !self.current_inputs(id, &ready, cx) {
                    self.set_work(WorkStep::Analysis, cx);
                    return Ok(());
                }
                let Some(entries) = self.documents.read(cx).breakpoints(id) else {
                    self.fail("입력 문서가 닫힘", cx);
                    return Err(error("입력 문서가 닫힘"));
                };
                let mode = p
                    .mode
                    .or_else(|| (!entries.entries().is_empty()).then_some(false));
                let resolved = p.resolved.clone();
                if mode.is_some() {
                    if let Some(r) = &resolved {
                        if r.key != ready.key || !Arc::ptr_eq(&r.entries, &entries) {
                            self.fail("중단점 또는 실행 입력이 바뀜", cx);
                            return Err(error("중단점 또는 실행 입력이 바뀜"));
                        }
                    } else {
                        let Some(doc) = self.documents.read(cx).snapshot(id) else {
                            return Err(error("입력 문서가 닫힘"));
                        };
                        let Some(analysis) = self.analysis.read(cx).snapshot(id) else {
                            return Err(error("실행 가능한 분석 없음"));
                        };
                        let selection = debug_selection(&scope);
                        let ticket = Arc::new(());
                        if let Some(p) = &mut self.pending {
                            p.resolving = Some(ticket.clone());
                            p.mode = mode;
                        }
                        self.set_work(WorkStep::Analysis, cx);
                        let task = cx.background_spawn(async move {
                            hbs_workspace::resolve_source_breakpoints(
                                &doc, &analysis, &ready, entries, selection,
                            )
                        });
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
                                    Err(e) => this.fail(e.to_string(), cx),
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
                        self.fail(e.to_string(), cx);
                        return Err(e);
                    }
                };
                let mut request = make_request(&ready, scope);
                request.target = target;
                let bench_run = matches!(request.target, hbs_runs::RunTarget::Bench { .. });
                if bench_run || self.station.read(cx).snapshot().session == SessionState::Ready {
                    let Some((generation, control)) = self.station.read(cx).ready_control() else {
                        let e = error("열린 벤치 제어 통로 없음");
                        self.fail(e.to_string(), cx);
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
                        Ok(_) => {
                            self.last_mode = mode;
                            self.work = None;
                            cx.emit(LaunchEvent::Started);
                            return Ok(());
                        }
                        Err(e) => {
                            let e = error(e.to_string());
                            self.fail(e.to_string(), cx);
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
                        let r = error(e.to_string());
                        self.fail(r.to_string(), cx);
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
                format!(
                    "{} · {}",
                    path.display(),
                    hbs_workspace::document_words::open_error_text(error)
                ),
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
                    format!(
                        "저장하지 못함 · {}",
                        hbs_workspace::document_words::save_cause_text(error)
                    ),
                    cx,
                )
            }
            DocumentEvent::Closed { id }
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.document == *id || p.saving.contains_key(id)) =>
            {
                self.fail("입력 문서가 닫힘", cx)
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
                    self.fail("준비한 실행 입력 없음", cx);
                    return;
                };
                if !matches!(self.analysis.read(cx).run_inputs(p.document),RunInputsState::Ready(now) if now.key==key && now.digest==request.input_digest && self.current_inputs(p.document, &now, cx))
                {
                    self.fail("실행 입력이 바뀜", cx);
                    return;
                }
                let marks = self.documents.read(cx).breakpoints(p.document);
                let still_same = match (&p.resolved, marks.as_ref()) {
                    (Some(r), Some(now)) => Arc::ptr_eq(&r.entries, now) && r.key == key,
                    (None, Some(now)) => now.entries().is_empty(),
                    _ => false,
                };
                if !still_same
                    || authorized_target(self.station.read(cx), &self.context.read(cx).snapshot())
                        != Ok(request.target.clone())
                {
                    self.fail("중단점 또는 실행 대상이 바뀜", cx);
                    return;
                }
                match self.runs.update(cx, |s, cx| match (p.mode, p.resolved) {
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
                    Ok(_) => {
                        self.last_mode = p.mode;
                        self.work = None;
                        cx.emit(LaunchEvent::Started);
                    }
                    Err(e) => self.fail(e.to_string(), cx),
                }
            }
            StationEvent::Control { generation, event } if self.generation == Some(*generation) => {
                if let Err(e) = self
                    .runs
                    .update(cx, |r, cx| r.receive(*generation, event, cx))
                {
                    cx.emit(LaunchEvent::Failed(e.to_string().into()));
                }
            }
            StationEvent::Changed(s)
                if self.generation == Some(s.generation) && self.pending.is_some() =>
            {
                match &s.session {
                    SessionState::Ended(SessionEnd::Unavailable(reason)) => {
                        self.fail(reason.to_string(), cx)
                    }
                    SessionState::Ended(end) => self.fail(format!("엔진 종료 · {end}"), cx),
                    SessionState::ControlEnded(reason) => {
                        self.fail(format!("제어 통로 끝남 · {}", reason.detail()), cx)
                    }
                    _ => {}
                }
            }
            StationEvent::ClientError { generation, error }
                if self.generation == Some(*generation) =>
            {
                if self.pending.is_some() {
                    self.fail(error.detail(), cx);
                } else {
                    cx.emit(LaunchEvent::Failed(error.detail().into()));
                }
            }
            _ => {}
        }
    }
    fn runs_event(&mut self, _: Entity<Runs>, e: &RunsEvent, cx: &mut Context<Self>) {
        if let RunsEvent::Changed(s) = e {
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
                cx.emit(LaunchEvent::Failed(e.to_string().into()));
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
pub(super) fn confirm_state(state: RunInputsState) -> ConfirmState {
    match state {
        RunInputsState::Ready(_) => ConfirmState::Run,
        RunInputsState::Unavailable(RunInputsReason::Unsaved(_)) => ConfirmState::SaveAndRun,
        RunInputsState::Unavailable(r) => ConfirmState::Unavailable(reason(&r).into()),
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
