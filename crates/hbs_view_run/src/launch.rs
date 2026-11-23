use crate::{ConfirmState, RunPanelError, RunServices, WorkStep};
use gpui::{Context, Entity, EventEmitter, Subscription};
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
#[derive(Clone)]
pub(super) enum LaunchEvent {
    State(WorkStep),
    Started,
    Failed(Arc<str>),
    Idle,
}
struct Pending {
    document: DocumentId,
    scope: RunScope,
    saving: HashMap<DocumentId, Revision>,
    saved: bool,
    request: Option<(AnalysisKey, RunRequest)>,
}
pub(super) struct Launch {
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
        if self.generation.take().is_some()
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
        cx: &mut Context<Self>,
    ) -> Result<(), RunPanelError> {
        self.available(cx)?;
        self.pending = Some(Pending {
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
        if context.dut.as_ref() != Some(&profile.path) || context.target != Some(Target::Simulation)
        {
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
        if p.request.is_some() || !p.saving.is_empty() {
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
                let request = make_request(&ready, scope);
                match self.station.update(cx, |s, cx| s.start_session(cx)) {
                    Ok(()) => {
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
                match self.runs.update(cx, |s, cx| {
                    s.start(*generation, control.clone(), request, cx)
                }) {
                    Ok(_) => {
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
        if self.generation.is_some()
            && self.pending.is_none()
            && let RunsEvent::Changed(s) = e
            && s.current.as_ref().is_some_and(|r| r.phase == Phase::Ended)
        {
            self.generation = None;
            if matches!(
                self.station.read(cx).snapshot().session,
                SessionState::Ready | SessionState::Starting
            ) && let Err(e) = self.station.update(cx, |s, cx| s.end_session(cx))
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
