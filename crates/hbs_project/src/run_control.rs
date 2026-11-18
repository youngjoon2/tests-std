//! Explicit mock-run actions and event-driven observation for one Workspace.
//! Wire interpretation stays in the client; all job contracts remain unverified.
use crate::{
    connection::{ConnectionService, ConnectionStatus},
    results::{JobClass, RunResult},
    run::{
        CancelOutcome, GetJobOutcome, Observation, QUERY_INTERVAL, ResultState, RunError, RunId,
        RunModel, StartState, SummaryOutcome,
    },
    run_service::RunService,
    service::{DocumentSnapshot, OpenDocument},
    workspace::{ProjectGeneration, Workspace},
};
use futures::{channel::oneshot, future::BoxFuture};
use gpui::{Context, Entity, Subscription, Task};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

/// Only explicitly confirmed optional inputs. No default values are supplied.
#[derive(Clone, Debug, Default)]
pub struct ConfirmedInputs {
    pub bench_config: Option<PathBuf>,
    pub elf_path: Option<PathBuf>,
    pub report: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Start,
    Query(RunId),
    Cancel(RunId),
    StopObserving,
    Forget(RunId),
    Resume(RunId),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionPhase {
    Queued,
    Waiting,
    Applying,
}
#[derive(Clone, Debug)]
pub struct ActionProgress {
    pub action: Action,
    pub phase: ActionPhase,
    pub description: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnavailableKind {
    Checking,
    NoDocument,
    AuthoringDocument,
    NotConnected,
    ConnectionBusy,
    Unsaved,
    ExternalChange,
    RetainedRun,
    StartTool,
    Storage,
    InProgress,
    MissingRun,
    NoJob,
    AlreadyCancelled,
    Terminal,
    AlreadyWatching,
    NotWatching,
    ServiceClosed,
    Other,
}
/// Model-owned branch and human text, alongside the untouched model error.
#[derive(Clone, Debug)]
pub struct Rejection {
    pub kind: UnavailableKind,
    pub description: String,
    pub original: Option<Arc<RunError>>,
}
impl Rejection {
    fn new(kind: UnavailableKind, description: impl Into<String>) -> Self {
        Self {
            kind,
            description: description.into(),
            original: None,
        }
    }
}
pub type Availability = Result<(), Rejection>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartDisplay {
    Requesting,
    Started,
    NotStarted,
    Unknown,
    Unavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationDisplay {
    Stopped,
    Watching,
    NotFound,
    Terminal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelDisplay {
    NotRequested,
    Queued,
    Waiting,
    Accepted,
    Rejected,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryDisplay {
    BeforeSummary,
    Requested,
    PreviousAttempt,
    Unavailable,
    Received,
    NotFound,
    Rejected,
    Unknown,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgressValues {
    pub progress: Option<String>,
    pub phase: Option<String>,
    pub current_tc: Option<String>,
    pub current_sequence: Option<String>,
}
#[derive(Clone, Debug)]
pub struct RecordActions {
    pub cancel: Availability,
    pub resume: Availability,
    pub stop: Availability,
    pub forget: Availability,
}
#[derive(Clone, Debug)]
pub struct RecordView {
    pub id: RunId,
    pub start: StartDisplay,
    pub start_text: String,
    pub job_class: JobClass,
    pub job_status: Option<String>,
    pub job_text: String,
    pub observation: ObservationDisplay,
    pub observation_text: String,
    /// Time of the last query submission on this service's monotonic clock.
    /// Restored observations have no local timestamp.
    pub last_query_at: Option<Duration>,
    pub last_query_elapsed: Option<Duration>,
    pub query_text: String,
    pub cancel: CancelDisplay,
    pub cancel_text: String,
    pub summary: SummaryDisplay,
    pub summary_text: String,
    pub progress: ProgressValues,
    pub actions: RecordActions,
    /// All five T101 stages and original record/evidence, unchanged.
    pub result: Arc<RunResult>,
}
#[derive(Clone, Debug)]
pub struct ControlSnapshot {
    pub start: Availability,
    pub records: Vec<RecordView>,
    pub operations: Vec<ActionProgress>,
    /// None means no timer is retained. A waiting request is in operations.
    pub next_query_at: Option<Duration>,
    pub sampled_at: Duration,
    pub failure: Option<Rejection>,
    pub integration_notice: &'static str,
    pub result_notice: &'static str,
}

struct Pending {
    action: Action,
    phase: ActionPhase,
    _task: Task<()>,
}

/// Keep one next to the matching ConnectionService, even while its view is hidden.
pub struct RunControlService {
    workspace: Entity<Workspace>,
    connection: Entity<ConnectionService>,
    generation: ProjectGeneration,
    run: Option<Entity<RunService>>,
    document: Option<Entity<OpenDocument>>,
    origin: Instant,
    pending: Vec<Pending>,
    times: Vec<(RunId, Duration)>,
    due: Option<Duration>,
    timer: Option<Task<()>>,
    availability: Availability,
    checking: Option<Task<()>>,
    check_again: bool,
    prepared: Option<Task<()>>,
    snapshot: Arc<ControlSnapshot>,
    failure: Option<Rejection>,
    _observations: Vec<Subscription>,
    run_observation: Option<Subscription>,
    document_observation: Option<Subscription>,
}

impl RunControlService {
    pub fn new(
        workspace: Entity<Workspace>,
        connection: Entity<ConnectionService>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observations = vec![
            cx.observe(&workspace, |this, _, cx| this.refresh(cx)),
            cx.observe(&connection, |this, _, cx| this.refresh(cx)),
        ];
        let generation = workspace.read(cx).project_generation().clone();
        let availability = Err(Rejection::new(
            UnavailableKind::Checking,
            "실행 조건 확인 중",
        ));
        let mut this = Self {
            workspace,
            connection,
            generation,
            run: None,
            document: None,
            origin: cx.background_executor().now(),
            pending: Vec::new(),
            times: Vec::new(),
            due: None,
            timer: None,
            availability: availability.clone(),
            checking: None,
            check_again: false,
            prepared: None,
            failure: None,
            snapshot: Arc::new(ControlSnapshot {
                start: availability,
                records: vec![],
                operations: vec![],
                next_query_at: None,
                sampled_at: Duration::ZERO,
                failure: None,
                integration_notice: crate::run::INTEGRATION_NOTICE,
                result_notice: crate::results::MOCK_NOTICE,
            }),
            _observations: observations,
            run_observation: None,
            document_observation: None,
        };
        this.refresh(cx);
        this
    }
    pub fn snapshot(&self) -> &Arc<ControlSnapshot> {
        &self.snapshot
    }
    fn now(&self, cx: &Context<Self>) -> Duration {
        cx.background_executor().now().duration_since(self.origin)
    }

    fn reconcile(&mut self, cx: &mut Context<Self>) {
        let generation = self.workspace.read(cx).project_generation().clone();
        if self.generation != generation {
            self.generation = generation;
            self.pending.clear();
            self.checking = None;
            self.prepared = None;
            self.check_again = false;
            self.times.clear();
            self.timer = None;
            self.due = None;
            self.run = None;
            self.run_observation = None;
            self.failure = None;
            self.availability = Err(Rejection::new(
                UnavailableKind::Checking,
                "실행 조건 확인 중",
            ));
        }
        // ConnectionService can still hold the old project until its observer runs.
        let current = self
            .workspace
            .read(cx)
            .project()
            .and_then(|p| p.read(cx).run())
            .cloned();
        let connected_owner = self.connection.read(cx).run().cloned();
        let run = current.filter(|r| Some(r) == connected_owner.as_ref());
        if self.run != run {
            self.run = run;
            self.run_observation = self
                .run
                .as_ref()
                .map(|r| cx.observe(r, |this, _, cx| this.refresh(cx)));
        }
        let document = self.workspace.read(cx).visible().cloned();
        if self.document != document {
            self.document = document;
            self.document_observation = self
                .document
                .as_ref()
                .map(|d| cx.observe(d, |this, _, cx| this.refresh(cx)));
        }
    }
    fn connected(&self, cx: &Context<Self>) -> Availability {
        match &self.connection.read(cx).snapshot().status {
            ConnectionStatus::Connected if self.run.is_some() => Ok(()),
            ConnectionStatus::Connecting | ConnectionStatus::Disconnecting => Err(Rejection::new(
                UnavailableKind::ConnectionBusy,
                "연결 동작 진행 중",
            )),
            _ => Err(Rejection::new(
                UnavailableKind::NotConnected,
                "연결 안 됨: hilbench 연결 후 실행",
            )),
        }
    }
    fn source(&self, cx: &Context<Self>) -> Result<DocumentSnapshot, Rejection> {
        let document = self
            .document
            .as_ref()
            .ok_or_else(|| Rejection::new(UnavailableKind::NoDocument, "보이는 CSV 문서 없음"))?;
        let source = document.read(cx).snapshot();
        if crate::authoring::is_authoring(source.disk.path()) {
            return Err(Rejection::new(
                UnavailableKind::AuthoringDocument,
                "형식 문서 실행은 지원하지 않음",
            ));
        }
        Ok(source.clone())
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.reconcile(cx);
        self.check_start(cx);
        self.schedule(cx);
        self.publish(cx);
    }
    fn check_start(&mut self, cx: &mut Context<Self>) {
        // Even an immediate rejection supersedes an older queued file check.
        // In particular, hiding a document must not later publish its old Ok.
        if self.checking.is_some() {
            self.check_again = true;
        }
        let source = match self.source(cx).and_then(|s| self.connected(cx).map(|()| s)) {
            Ok(source) => source,
            Err(error) => {
                self.availability = Err(error);
                return;
            }
        };
        if self
            .pending
            .iter()
            .any(|p| !matches!(p.action, Action::Query(_)))
        {
            self.availability = Err(Rejection::new(
                UnavailableKind::InProgress,
                "실행 조작 진행 중",
            ));
            return;
        }
        if self.checking.is_some() {
            return;
        }
        let Some(run) = &self.run else {
            return;
        };
        self.check_again = false;
        self.availability = Err(Rejection::new(
            UnavailableKind::Checking,
            "실행 조건 확인 중",
        ));
        let receipt = run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model
                        .start_availability(&source.disk, &source.document)
                        .map_err(rejection)
                })
            },
            cx,
        );
        let generation = self.generation.clone();
        self.checking = Some(cx.spawn(async move |entity, cx| {
            let result = receipt.await.unwrap_or_else(|_| Err(closed()));
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if this.generation != generation {
                    return;
                }
                this.checking = None;
                if this.check_again {
                    this.check_start(cx);
                } else {
                    this.availability = result;
                }
                this.publish(cx);
            });
        }));
    }

    /// Recheck external file changes explicitly; there is no idle file polling.
    pub fn refresh_availability(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
    }

    /// Enqueue one start using the currently published CSV snapshot. The worker
    /// rechecks storage/file/session conditions; this method never saves the file.
    pub fn start(&mut self, inputs: ConfirmedInputs, cx: &mut Context<Self>) -> Availability {
        self.reconcile(cx);
        let source = self.source(cx)?;
        self.connected(cx)?;
        if !self.pending.is_empty() {
            return Err(in_progress());
        }
        let input = crate::run::MockRun {
            script: source.disk.path().to_owned(),
            bench_config: inputs.bench_config,
            elf_path: inputs.elf_path,
            report: inputs.report,
        };
        self.operation(
            Action::Start,
            move |model, now| {
                Box::pin(async move {
                    model
                        .start(&source.disk, &source.document, source.stamp, input, now)
                        .await
                        .map(|_| ())
                })
            },
            cx,
        )
    }
    pub fn resume_observing(&mut self, id: RunId, cx: &mut Context<Self>) -> Availability {
        self.reconcile(cx);
        self.record_actions(id, cx)?.resume?;
        self.operation(
            Action::Resume(id),
            move |model, now| Box::pin(async move { model.resume_observing(id, now).await }),
            cx,
        )
    }
    pub fn stop_observing(&mut self, cx: &mut Context<Self>) -> Availability {
        self.reconcile(cx);
        let Some(id) = self
            .records(cx)
            .iter()
            .find(|r| matches!(r.run.observation, Observation::Watching))
            .map(|r| r.run.id)
        else {
            return Err(Rejection::new(
                UnavailableKind::NotWatching,
                "관찰 중인 job 없음",
            ));
        };
        self.record_actions(id, cx)?.stop?;
        self.operation(
            Action::StopObserving,
            |model, _| {
                Box::pin(async move {
                    model.stop_observing();
                    Ok(())
                })
            },
            cx,
        )
    }
    pub fn forget(&mut self, id: RunId, cx: &mut Context<Self>) -> Availability {
        self.reconcile(cx);
        self.record_actions(id, cx)?.forget?;
        self.operation(
            Action::Forget(id),
            move |model, _| Box::pin(async move { model.forget(id).map(|_| ()) }),
            cx,
        )
    }
    pub fn cancel(&mut self, id: RunId, cx: &mut Context<Self>) -> Availability {
        self.reconcile(cx);
        self.record_actions(id, cx)?.cancel?;
        let Some(run) = self.run.clone() else {
            return Err(closed());
        };
        let (send, started) = oneshot::channel();
        let receipt = run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    let _ = send.send(());
                    model.request_cancel(id).map_err(rejection)
                })
            },
            cx,
        );
        let generation = self.generation.clone();
        let action = Action::Cancel(id);
        let task = cx.spawn(async move |entity, cx| {
            let _ = started.await;
            let _ = entity.update(cx, |this, cx| {
                this.phase(&generation, action, ActionPhase::Waiting, None, cx)
            });
            let result = match receipt.await {
                Ok(Ok(pending)) => {
                    // Await outside RunService's serial queue. Job queries continue.
                    let reply = cx.background_executor().spawn(pending).await;
                    let finish = entity
                        .update(cx, |this, cx| {
                            this.reconcile(cx);
                            if this.generation != generation {
                                return None;
                            }
                            this.phase(&generation, action, ActionPhase::Applying, None, cx);
                            Some(run.read(cx).execute(
                                move |model| {
                                    Box::pin(async move {
                                        model.finish_cancel(reply).map_err(rejection)
                                    })
                                },
                                cx,
                            ))
                        })
                        .ok()
                        .flatten();
                    match finish {
                        Some(receipt) => receipt.await.unwrap_or_else(|_| Err(closed())),
                        None => return,
                    }
                }
                Ok(Err(error)) => Err(error),
                Err(_) => Err(closed()),
            };
            let _ = entity.update(cx, |this, cx| this.finish(&generation, action, result, cx));
        });
        self.pending.push(Pending {
            action,
            phase: ActionPhase::Queued,
            _task: task,
        });
        self.failure = None;
        self.refresh(cx);
        Ok(())
    }

    fn operation<F>(&mut self, action: Action, op: F, cx: &mut Context<Self>) -> Availability
    where
        F: for<'a> FnOnce(&'a mut RunModel, Duration) -> BoxFuture<'a, Result<(), RunError>>
            + Send
            + 'static,
    {
        let Some(run) = &self.run else {
            return Err(closed());
        };
        let (send, started) = oneshot::channel();
        let clock = cx.background_executor().clone();
        let origin = self.origin;
        let receipt = run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    let now = clock.now().duration_since(origin);
                    if matches!(action, Action::Query(_)) && !model.query_due(now) {
                        return Ok(());
                    }
                    let querying = match action {
                        Action::Query(_) => true,
                        Action::Resume(id) => {
                            matches!(
                                model.connection().state,
                                crate::run::ConnectionState::Connected
                            ) && model.record(id).is_some_and(|r| r.job.is_some())
                        }
                        _ => false,
                    };
                    let _ = send.send(querying.then_some(now));
                    op(model, now).await.map_err(rejection)
                })
            },
            cx,
        );
        let generation = self.generation.clone();
        let task = cx.spawn(async move |entity, cx| {
            if let Ok(now) = started.await {
                let _ = entity.update(cx, |this, cx| {
                    this.phase(&generation, action, ActionPhase::Waiting, now, cx)
                });
            }
            let result = receipt.await.unwrap_or_else(|_| Err(closed()));
            let _ = entity.update(cx, |this, cx| this.finish(&generation, action, result, cx));
        });
        self.pending.push(Pending {
            action,
            phase: ActionPhase::Queued,
            _task: task,
        });
        self.failure = None;
        self.refresh(cx);
        Ok(())
    }
    fn phase(
        &mut self,
        generation: &ProjectGeneration,
        action: Action,
        phase: ActionPhase,
        now: Option<Duration>,
        cx: &mut Context<Self>,
    ) {
        self.reconcile(cx);
        if &self.generation != generation {
            return;
        }
        if let Some(pending) = self.pending.iter_mut().find(|p| p.action == action) {
            pending.phase = phase;
        }
        if let (Action::Query(id) | Action::Resume(id), Some(now)) = (action, now) {
            self.times.retain(|(key, _)| *key != id);
            self.times.push((id, now));
        }
        self.publish(cx);
    }
    fn finish(
        &mut self,
        generation: &ProjectGeneration,
        action: Action,
        result: Availability,
        cx: &mut Context<Self>,
    ) {
        self.reconcile(cx);
        if &self.generation != generation {
            return;
        }
        self.pending.retain(|p| p.action != action);
        if let Action::Forget(id) = action
            && result.is_ok()
        {
            self.times.retain(|(key, _)| *key != id);
        }
        if let Err(error) = result {
            self.failure = Some(error);
        }
        self.refresh(cx);
    }
    fn records(&self, cx: &Context<Self>) -> Vec<Arc<RunResult>> {
        self.run
            .as_ref()
            .map(|r| r.read(cx).snapshot().results.clone())
            .unwrap_or_default()
    }
    fn record_actions(&self, id: RunId, cx: &Context<Self>) -> Result<RecordActions, Rejection> {
        let records = self.records(cx);
        let record = records
            .iter()
            .find(|r| r.run.id == id)
            .ok_or_else(|| Rejection::new(UnavailableKind::MissingRun, "실행 기록 없음"))?;
        Ok(actions(
            &record.run,
            self.connected(cx),
            &self
                .pending
                .iter()
                .map(|p| (p.action, p.phase))
                .collect::<Vec<_>>(),
        ))
    }
    fn schedule(&mut self, cx: &mut Context<Self>) {
        let active = self
            .records(cx)
            .iter()
            .find(|r| {
                matches!(r.run.observation, Observation::Watching)
                    && !r.run.terminal_observed()
                    && r.run.job.is_some()
            })
            .map(|r| r.run.id);
        let paused = self
            .pending
            .iter()
            .any(|p| !matches!(p.action, Action::Cancel(_)));
        let Some(id) = active.filter(|_| self.connected(cx).is_ok() && !paused) else {
            self.timer = None;
            self.due = None;
            return;
        };
        let now = self.now(cx);
        let due = self
            .times
            .iter()
            .find(|(key, _)| *key == id)
            .map(|(_, at)| at.saturating_add(QUERY_INTERVAL))
            .unwrap_or(now);
        if self.timer.is_some() && self.due == Some(due) {
            return;
        }
        self.due = Some(due);
        let timer = cx.background_executor().timer(due.saturating_sub(now));
        let generation = self.generation.clone();
        self.timer = Some(cx.spawn(async move |entity, cx| {
            timer.await;
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if this.generation != generation {
                    return;
                }
                this.timer = None;
                this.due = None;
                if this.connected(cx).is_err() {
                    this.publish(cx);
                    return;
                }
                let _ = this.operation(
                    Action::Query(id),
                    |model, now| {
                        Box::pin(async move {
                            if model.query_due(now) {
                                model.poll_job(now).await?;
                            }
                            Ok(())
                        })
                    },
                    cx,
                );
            });
        }));
    }
    fn publish(&mut self, cx: &mut Context<Self>) {
        let results = self.records(cx);
        let connected = self.connected(cx);
        let times = self.times.clone();
        let pending: Vec<_> = self.pending.iter().map(|p| (p.action, p.phase)).collect();
        let mut snapshot = ControlSnapshot {
            start: self.availability.clone(),
            records: vec![],
            operations: vec![],
            next_query_at: self.due,
            sampled_at: self.now(cx),
            failure: self.failure.clone(),
            integration_notice: crate::run::INTEGRATION_NOTICE,
            result_notice: crate::results::MOCK_NOTICE,
        };
        let work = cx.background_executor().spawn(async move {
            snapshot.records = results
                .into_iter()
                .map(|r| record_view(r, &connected, &pending, &times, snapshot.sampled_at))
                .collect();
            snapshot.operations = pending
                .into_iter()
                .map(|(action, phase)| ActionProgress {
                    action,
                    phase,
                    description: action_text(action, phase).into(),
                })
                .collect();
            Arc::new(snapshot)
        });
        let generation = self.generation.clone();
        self.prepared = Some(cx.spawn(async move |entity, cx| {
            let snapshot = work.await;
            let _ = entity.update(cx, |this, cx| {
                if this.generation != generation
                    || this.workspace.read(cx).project_generation() != &generation
                {
                    return;
                }
                let retired = std::mem::replace(&mut this.snapshot, snapshot);
                cx.background_executor()
                    .spawn(async move {
                        drop(retired);
                    })
                    .detach();
                cx.notify();
            });
        }));
    }
}

fn in_progress() -> Rejection {
    Rejection::new(UnavailableKind::InProgress, "실행 조작 진행 중")
}
fn closed() -> Rejection {
    Rejection::new(UnavailableKind::ServiceClosed, "실행 서비스가 닫힘")
}
fn rejection(error: RunError) -> Rejection {
    let (kind, text) = match &error {
        RunError::UnsavedChanges => (
            UnavailableKind::Unsaved,
            "저장하지 않은 편집 있음: 저장 후 실행".into(),
        ),
        RunError::ExternalChange(_) => (
            UnavailableKind::ExternalChange,
            "파일의 바깥 변경: 확인 후 실행".into(),
        ),
        RunError::Blocked(id) => (
            UnavailableKind::RetainedRun,
            format!("보관 실행 기록 {}이 새 실행을 차단함", id.0),
        ),
        RunError::NotConnected | RunError::DriverStopped => {
            (UnavailableKind::NotConnected, "연결 안 됨".into())
        }
        RunError::Unavailable(value) => (UnavailableKind::StartTool, unavailable_text(value)),
        RunError::Storage(value) => (
            UnavailableKind::Storage,
            format!("실행 기록 저장소 사용 불가: {}", value.reason),
        ),
        RunError::MissingRun(_) => (UnavailableKind::MissingRun, "실행 기록 없음".into()),
        RunError::NoJob(_) => (UnavailableKind::NoJob, "JobId 제공 안 됨".into()),
        RunError::AlreadyRequested => (
            UnavailableKind::AlreadyCancelled,
            "이미 요청했거나 terminal을 관측함".into(),
        ),
        RunError::ScriptMismatch => (UnavailableKind::Other, "시작 경로가 저장 CSV와 다름".into()),
        RunError::NonUnicodePath(path) => (
            UnavailableKind::Other,
            format!("UTF-8로 전달할 수 없는 경로: {}", path.display()),
        ),
        RunError::Close(cause) => (
            UnavailableKind::Other,
            format!("세션 닫기 실패: {}", cause.detail),
        ),
        RunError::IdentifierExhausted => (
            UnavailableKind::Other,
            "실행 기록 식별자를 더 만들 수 없음".into(),
        ),
        RunError::WrongModel => (UnavailableKind::Other, "다른 실행 모델의 응답".into()),
        RunError::Authoring(_) => (
            UnavailableKind::AuthoringDocument,
            "형식 문서 실행은 지원하지 않음".into(),
        ),
        RunError::Debug(_) => (UnavailableKind::Other, "디버그 조작 사용 불가".into()),
    };
    Rejection {
        kind,
        description: text,
        original: Some(Arc::new(error)),
    }
}
fn unavailable_text(value: &crate::run::Unavailable) -> String {
    use crate::run::backend::UnavailableReason as U;
    match value.reason.as_ref() {
        U::ToolAbsent => "실행 도구 제공 안 됨".into(),
        U::AmbiguousTool => "실행 도구 목록이 모호함".into(),
        U::NotPrepared => "세션 준비 안 됨".into(),
        U::ArgumentAbsent(name) => format!("지원하지 않는 입력: {name}"),
        U::MissingRequired(names) => format!("필수 입력 제공 안 됨: {}", names.join(", ")),
        U::UnsupportedRequired(names) => format!("지원하지 않는 필수 입력: {}", names.join(", ")),
        U::MissingExecutable => "실행 파일 제공 안 됨".into(),
        U::Workspace(_) => "작업 폴더 경로를 사용할 수 없음".into(),
        U::File(_) => "입력 파일 경로를 사용할 수 없음".into(),
        U::InputPath { argument, .. } => format!("입력 경로를 사용할 수 없음: {argument}"),
        U::Execution(error) => format!("실행 전송 사용 불가: {}", error.detail),
        U::Mcp(_) => "MCP 요청 사용 불가: 원래 오류 증거를 확인".into(),
        U::Shape(_) => "도구 응답 형태를 해석할 수 없음".into(),
        U::PreparationAlreadyStarted => "세션 준비를 이미 요청함".into(),
        U::JobNotTerminal(status) => format!("terminal job이 아님: {}", status.raw),
    }
}
fn actions(
    record: &crate::run::RunRecord,
    connected: Availability,
    pending: &[(Action, ActionPhase)],
) -> RecordActions {
    let id = record.id;
    let busy = pending.iter().any(|(a, _)| {
        matches!(
            a,
            Action::Start | Action::Resume(_) | Action::StopObserving | Action::Forget(_)
        )
    });
    let job = || {
        if record.job.is_some() {
            Ok(())
        } else {
            Err(Rejection::new(UnavailableKind::NoJob, "JobId 제공 안 됨"))
        }
    };
    let cancel = if record.cancel_attempted || pending.iter().any(|(a, _)| *a == Action::Cancel(id))
    {
        Err(Rejection::new(
            UnavailableKind::AlreadyCancelled,
            "취소 요청은 한 번만 보냄",
        ))
    } else if record.terminal_observed() {
        Err(Rejection::new(
            UnavailableKind::Terminal,
            "terminal 관측: 취소 요청 불가",
        ))
    } else if busy {
        Err(in_progress())
    } else {
        connected.clone().and_then(|()| job())
    };
    let resume = if busy || pending.iter().any(|(a, _)| matches!(a, Action::Query(_))) {
        Err(in_progress())
    } else if matches!(record.observation, Observation::Watching) {
        Err(Rejection::new(
            UnavailableKind::AlreadyWatching,
            "이미 관찰 중",
        ))
    } else {
        connected.and_then(|()| job())
    };
    RecordActions {
        cancel,
        resume,
        stop: if busy {
            Err(in_progress())
        } else if matches!(record.observation, Observation::Watching) {
            Ok(())
        } else {
            Err(Rejection::new(UnavailableKind::NotWatching, "관찰 중 아님"))
        },
        forget: if busy { Err(in_progress()) } else { Ok(()) },
    }
}
fn record_view(
    result: Arc<RunResult>,
    connected: &Availability,
    pending: &[(Action, ActionPhase)],
    times: &[(RunId, Duration)],
    now: Duration,
) -> RecordView {
    let r = &result.run;
    let (start, start_text) = match &r.start {
        StartState::Requesting => (StartDisplay::Requesting, "시작 응답을 기다리는 중".into()),
        StartState::Started => (StartDisplay::Started, "시작됨".into()),
        StartState::NotStarted(reason) => (
            StartDisplay::NotStarted,
            format!("시작되지 않음: {} — {}", reason.code, reason.message),
        ),
        StartState::Unknown => (
            StartDisplay::Unknown,
            "시작 결과 불명: 다시 보내지 않음".into(),
        ),
        StartState::Unavailable(reason) => (StartDisplay::Unavailable, unavailable_text(reason)),
        StartState::DebugUnavailable(_) => {
            (StartDisplay::Unavailable, "디버그 시작 사용 불가".into())
        }
    };
    let (observation, observation_text) = match &r.observation {
        Observation::Stopped => (ObservationDisplay::Stopped, "관찰 멈춤".into()),
        Observation::Watching => (ObservationDisplay::Watching, "관찰 중".into()),
        Observation::NotFound(reason) => (
            ObservationDisplay::NotFound,
            format!("job을 찾지 못함: {} — {}", reason.code, reason.message),
        ),
        Observation::Terminal => (ObservationDisplay::Terminal, "terminal 관측".into()),
    };
    let waiting = pending
        .iter()
        .find(|(a, _)| *a == Action::Cancel(r.id))
        .map(|(_, p)| p);
    let (cancel, cancel_text) = match &r.cancel_outcome {
        Some(CancelOutcome::Accepted { .. }) => (
            CancelDisplay::Accepted,
            "취소 요청 수락: terminal 조회로 끝을 확인".into(),
        ),
        Some(CancelOutcome::Rejected(reason)) => (
            CancelDisplay::Rejected,
            format!("취소 요청 거절: {} — {}", reason.code, reason.message),
        ),
        Some(CancelOutcome::Unknown(_)) => (
            CancelDisplay::Unknown,
            "취소 요청의 결과 불명: 다시 보내지 않음".into(),
        ),
        None if waiting == Some(&ActionPhase::Queued) => (
            CancelDisplay::Queued,
            "취소 요청이 실행 큐에서 기다리는 중".into(),
        ),
        None if waiting.is_some() => (CancelDisplay::Waiting, "취소 응답을 기다리는 중".into()),
        None if r.cancel_attempted => (
            CancelDisplay::Unknown,
            "취소 요청의 결과 불명: 다시 보내지 않음".into(),
        ),
        None => (CancelDisplay::NotRequested, "취소 요청 안 함".into()),
    };
    let (summary, summary_text) = match &r.result {
        ResultState::BeforeSummary => (SummaryDisplay::BeforeSummary, "요약 요청 전".into()),
        ResultState::Requested => (SummaryDisplay::Requested, "요약 응답을 기다리는 중".into()),
        ResultState::PreviousAttempt => (
            SummaryDisplay::PreviousAttempt,
            "이전 요약 시도: 다시 보내지 않음".into(),
        ),
        ResultState::Unavailable(reason) => (SummaryDisplay::Unavailable, unavailable_text(reason)),
        ResultState::Received(value) => match value.as_ref() {
            SummaryOutcome::Summary(_) => {
                (SummaryDisplay::Received, "요약 받음: 종합 판정 아님".into())
            }
            SummaryOutcome::NotFound(reason) => (
                SummaryDisplay::NotFound,
                format!("요약을 찾지 못함: {} — {}", reason.code, reason.message),
            ),
            SummaryOutcome::Envelope(reason) => (
                SummaryDisplay::Rejected,
                format!("요약 요청 거절: {} — {}", reason.code, reason.message),
            ),
            SummaryOutcome::Failed(_) => (SummaryDisplay::Unknown, "요약 결과 불명".into()),
        },
    };
    let job_class = result.job().class;
    let job_text = match (job_class, &r.status) {
        (_, None) => "job 상태 제공 안 됨".into(),
        (JobClass::Unknown, Some(s)) => format!("이 버전이 모르는 job 상태: {}", s.raw),
        (_, Some(s)) => format!("job 상태: {}", s.raw),
    };
    let progress = r
        .snapshot
        .as_ref()
        .map(|s| ProgressValues {
            progress: s.progress.progress.clone(),
            phase: s.progress.phase.clone(),
            current_tc: s.progress.current_tc.clone(),
            current_sequence: s.progress.current_sequence.clone(),
        })
        .unwrap_or_default();
    let query_text = match &r.last_query {
        None => "조회 응답 제공 안 됨".into(),
        Some(GetJobOutcome::Snapshot(_)) => "조회 응답 받음".into(),
        Some(GetJobOutcome::NotFound(reason) | GetJobOutcome::Envelope(reason)) => {
            format!("조회 응답: {} — {}", reason.code, reason.message)
        }
        Some(GetJobOutcome::Failed(_)) => "조회 결과 불명".into(),
    };
    let last_query_at = times.iter().find(|(id, _)| *id == r.id).map(|(_, at)| *at);
    RecordView {
        id: r.id,
        start,
        start_text,
        job_class,
        job_status: r.status.as_ref().map(|s| s.raw.clone()),
        job_text,
        observation,
        observation_text,
        last_query_at,
        last_query_elapsed: last_query_at.map(|at| now.saturating_sub(at)),
        query_text,
        cancel,
        cancel_text,
        summary,
        summary_text,
        progress,
        actions: actions(r, connected.clone(), pending),
        result,
    }
}
fn action_text(action: Action, phase: ActionPhase) -> &'static str {
    if phase == ActionPhase::Queued {
        return "실행 큐에서 기다리는 중";
    }
    match action {
        Action::Start => "시작 응답을 기다리는 중",
        Action::Query(_) | Action::Resume(_) => "조회 응답을 기다리는 중",
        Action::Cancel(_) if phase == ActionPhase::Applying => {
            "취소 응답 적용이 실행 큐에서 기다리는 중"
        }
        Action::Cancel(_) => "취소 응답을 기다리는 중",
        Action::StopObserving => "관찰을 멈추는 중",
        Action::Forget(_) => "기록을 해소하는 중",
    }
}
