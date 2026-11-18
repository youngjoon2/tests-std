//! Workspace connection orchestration. Construction opens storage, never a session.
//! Session truth remains RunService::connection; explicit actions use its sole queue.
use crate::{
    knowledge::KnowledgeSupply,
    run::{ConnectionSnapshot, ConnectionState, DisconnectReason, RunError, StoreError},
    run_service::{RunService, RunServiceError},
    service::ServiceError,
    settings::{
        ItemState, PathState, SettingKey, SettingsLocations, SettingsProblem, SettingsService,
    },
    workspace::{ProjectGeneration, Workspace},
};
use gpui::{Context, Entity, Subscription, Task};
use std::{path::PathBuf, sync::Arc};

/// Called once per opening, on the foreground; only allocate a memory peer here.
/// Storage and all backend operations run on the background executor.
pub type BackendFactory = Arc<dyn Fn() -> Box<dyn crate::run::backend::Backend> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionAction {
    Connect,
    Disconnect,
}

#[derive(Clone, Debug)]
pub enum ConnectionUnavailable {
    NoProject,
    Opening,
    Location(SettingsProblem),
    Storage(Arc<StoreError>),
    SettingChecking,
    SettingUnavailable {
        path: Option<PathBuf>,
        reason: String,
        item: Box<ItemState>,
    },
    MissingSetting,
    InProgress(ConnectionAction),
    OpenFailed(ServiceError),
    Operation(Arc<ConnectionFailure>),
}

#[derive(Clone, Debug)]
pub enum ConnectionFailureCause {
    Run(RunError),
    Service(RunServiceError),
}

#[derive(Clone, Debug)]
pub struct ConnectionFailure {
    pub action: ConnectionAction,
    pub cause: ConnectionFailureCause,
    /// Original error's Display, prepared off the foreground, with no rewriting.
    pub description: String,
}

#[derive(Clone, Debug)]
pub enum ConnectionStatus {
    NotConnected,
    Unavailable(ConnectionUnavailable),
    Connecting,
    Connected,
    Disconnecting,
    Disconnected(DisconnectReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurrogateStatus {
    Unchecked,
    /// Matching capabilities did not declare a surrogate. Not real-runner proof.
    NotDeclared,
    Declared(String),
}

#[derive(Clone, Debug)]
pub struct ConnectionViewSnapshot {
    pub status: ConnectionStatus,
    /// Connect rejection, independently of an existing session's connected state.
    pub connect_unavailable: Option<ConnectionUnavailable>,
    /// Executable selected for this session/explicit connection attempt.
    pub executable: Option<PathBuf>,
    pub workspace: Option<PathBuf>,
    pub state_directory: Option<PathBuf>,
    pub surrogate: SurrogateStatus,
    pub integration_notice: &'static str,
    pub contracts: &'static [hbs_hilbench::Contract],
    pub applies_on_reconnect: bool,
    /// Unmodified service connection, recent events and discarded-event count.
    pub connection: Option<ConnectionSnapshot>,
    pub failure: Option<Arc<ConnectionFailure>>,
}

/// Keep one alongside the matching Workspace, SettingsService and KnowledgeSupply.
/// Observe this entity; do not connect from rendering or a project-open callback.
pub struct ConnectionService {
    settings: Entity<SettingsService>,
    workspace: Entity<Workspace>,
    knowledge: Entity<KnowledgeSupply>,
    directory: Result<PathBuf, SettingsProblem>,
    backend: Option<BackendFactory>,
    generation: Option<ProjectGeneration>,
    run: Option<Entity<RunService>>,
    opening_error: Option<ServiceError>,
    pending: Option<ConnectionAction>,
    snapshot: ConnectionViewSnapshot,
    _observations: Vec<Subscription>,
    project_observation: Option<Subscription>,
    run_observation: Option<Subscription>,
    opening: Option<Task<()>>,
    operation: Option<Task<()>>,
}

impl ConnectionService {
    pub fn new(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(settings, workspace, knowledge, locations, None, cx)
    }

    /// Uses the real RunModel, store, event driver and queue with memory-only peers.
    pub fn with_backend(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        backend: BackendFactory,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(settings, workspace, knowledge, locations, Some(backend), cx)
    }

    fn build(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        backend: Option<BackendFactory>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observations = vec![
            cx.observe(&settings, |this, _, cx| this.reconcile(cx)),
            cx.observe(&workspace, |this, _, cx| this.reconcile(cx)),
            cx.observe(&knowledge, |this, _, cx| {
                this.reconcile(cx);
                this.forward_knowledge(cx);
                this.refresh(cx);
            }),
        ];
        let directory = locations
            .local_app_data
            .clone()
            .map(|p| p.join("hbstudio").join("run-state"));
        let mut this = Self {
            settings,
            workspace,
            knowledge,
            backend,
            snapshot: ConnectionViewSnapshot {
                status: ConnectionStatus::NotConnected,
                connect_unavailable: None,
                executable: None,
                workspace: None,
                state_directory: directory.as_ref().ok().cloned(),
                surrogate: SurrogateStatus::Unchecked,
                integration_notice: crate::run::INTEGRATION_NOTICE,
                contracts: crate::run::Feature::Summary.contracts(),
                applies_on_reconnect: false,
                connection: None,
                failure: None,
            },
            directory,
            generation: None,
            run: None,
            opening_error: None,
            pending: None,
            _observations: observations,
            project_observation: None,
            run_observation: None,
            opening: None,
            operation: None,
        };
        this.reconcile(cx);
        this
    }

    pub fn snapshot(&self) -> &ConnectionViewSnapshot {
        &self.snapshot
    }
    pub fn run(&self) -> Option<&Entity<RunService>> {
        self.run.as_ref()
    }

    /// Enqueue exactly once when all current preconditions hold. Completion/errors
    /// are observed in snapshot; rejection never enqueues a future retry.
    pub fn connect(&mut self, cx: &mut Context<Self>) -> Result<(), ConnectionUnavailable> {
        self.reconcile(cx);
        if let Some(reason) = &self.snapshot.connect_unavailable {
            return Err(reason.clone());
        }
        let Some(PathState::FilePresent { path, .. }) =
            self.settings.read(cx).snapshot().path(SettingKey::Hilbench)
        else {
            return Err(ConnectionUnavailable::MissingSetting);
        };
        let executable = path.clone();
        self.snapshot.executable = Some(executable.clone());
        self.snapshot.surrogate = SurrogateStatus::Unchecked;
        self.begin(ConnectionAction::Connect, Some(executable), cx)
    }

    /// Cooperative close. No timeout, remote cancel, kill, or retry.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) -> Result<(), ConnectionUnavailable> {
        self.reconcile(cx);
        if let Some(action) = self.pending {
            return Err(ConnectionUnavailable::InProgress(action));
        }
        if self.snapshot.workspace.is_none() {
            return Err(ConnectionUnavailable::NoProject);
        }
        self.begin(ConnectionAction::Disconnect, None, cx)
    }

    fn begin(
        &mut self,
        action: ConnectionAction,
        executable: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Result<(), ConnectionUnavailable> {
        let Some(run) = &self.run else {
            return Err(ConnectionUnavailable::Opening);
        };
        let receipt = run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    let result = match action {
                        ConnectionAction::Connect => model.connect(executable).await,
                        ConnectionAction::Disconnect => model.close().await,
                    };
                    result.map_err(|error| {
                        Arc::new(ConnectionFailure {
                            action,
                            description: error.to_string(),
                            cause: ConnectionFailureCause::Run(error),
                        })
                    })
                })
            },
            cx,
        );
        self.pending = Some(action);
        self.snapshot.failure = None;
        let generation = self.generation.clone();
        self.operation = Some(cx.spawn(async move |entity, cx| {
            let result = receipt.await;
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if this.generation != generation {
                    return;
                }
                this.pending = None;
                this.snapshot.failure = match result {
                    Ok(result) => result.err(),
                    Err(error) => Some(Arc::new(ConnectionFailure {
                        action,
                        description: error.to_string(),
                        cause: ConnectionFailureCause::Service(error),
                    })),
                };
                this.refresh(cx);
            });
        }));
        self.refresh(cx);
        Ok(())
    }

    fn reconcile(&mut self, cx: &mut Context<Self>) {
        let generation = self.workspace.read(cx).project_generation().clone();
        if self.generation.as_ref() != Some(&generation) {
            self.generation = Some(generation.clone());
            self.opening = None;
            self.operation = None;
            self.pending = None;
            self.run_observation = None;
            self.project_observation = None;
            self.run = None;
            self.opening_error = None;
            self.snapshot.executable = None;
            self.snapshot.failure = None;
            self.snapshot.surrogate = SurrogateStatus::Unchecked;
            let project = self.workspace.read(cx).project().cloned();
            self.snapshot.workspace = project.as_ref().map(|p| p.read(cx).root().to_owned());
            if let (Some(project), Ok(directory)) = (project, &self.directory) {
                self.project_observation =
                    Some(cx.observe(&project, |this, _, cx| this.reconcile(cx)));
                let directory = Some(directory.clone());
                let backend = if project.read(cx).run().is_none() {
                    self.backend.as_ref().map(|factory| factory())
                } else {
                    None
                };
                let receipt = project.update(cx, |p, cx| match backend {
                    Some(backend) => p.open_run_with_backend(directory, backend, cx),
                    None => p.open_run(directory, cx),
                });
                self.opening = Some(cx.spawn(async move |entity, cx| {
                    let result = receipt.await;
                    let _ = entity.update(cx, |this, cx| {
                        this.reconcile(cx);
                        if this.generation.as_ref() != Some(&generation) {
                            return;
                        }
                        if let Err(error) = result
                            && error != ServiceError::RunOpening
                        {
                            this.opening_error = Some(error);
                        }
                        this.refresh(cx);
                    });
                }));
            }
        }
        let current_run = self
            .workspace
            .read(cx)
            .project()
            .and_then(|p| p.read(cx).run().cloned());
        if self.run != current_run {
            self.run = current_run;
            self.run_observation = self
                .run
                .as_ref()
                .map(|run| cx.observe(run, |this, _, cx| this.reconcile(cx)));
            self.forward_knowledge(cx);
        }
        self.refresh(cx);
    }

    fn forward_knowledge(&self, cx: &mut Context<Self>) {
        let Some(run) = &self.run else {
            return;
        };
        let knowledge = self.knowledge.read(cx).snapshot().loaded.clone();
        let inspections = run.update(cx, |run, cx| run.inspections(cx));
        inspections.update(cx, |service, cx| {
            service.set_knowledge(knowledge.clone(), cx)
        });
        run.read(cx)
            .execute(
                move |model| {
                    Box::pin(async move {
                        model.set_debug_knowledge(knowledge);
                    })
                },
                cx,
            )
            .detach();
    }

    fn precondition(&self, cx: &Context<Self>) -> Option<ConnectionUnavailable> {
        if self.snapshot.workspace.is_none() {
            return Some(ConnectionUnavailable::NoProject);
        }
        if let Err(error) = &self.directory {
            return Some(ConnectionUnavailable::Location(error.clone()));
        }
        if let Some(error) = &self.opening_error {
            return Some(ConnectionUnavailable::OpenFailed(error.clone()));
        }
        let Some(run) = &self.run else {
            return Some(ConnectionUnavailable::Opening);
        };
        if let Some(action) = self.pending {
            return Some(ConnectionUnavailable::InProgress(action));
        }
        if let Some(error) = run.read(cx).storage_error() {
            return Some(ConnectionUnavailable::Storage(error.clone()));
        }
        let settings = self.settings.read(cx).snapshot();
        match settings.path(SettingKey::Hilbench) {
            Some(PathState::FilePresent { .. }) => None,
            Some(PathState::Checking) => Some(ConnectionUnavailable::SettingChecking),
            Some(PathState::Unavailable { path, reason }) => {
                Some(ConnectionUnavailable::SettingUnavailable {
                    path: path.clone(),
                    reason: reason.clone(),
                    item: Box::new(settings.item(SettingKey::Hilbench).clone()),
                })
            }
            None => Some(ConnectionUnavailable::MissingSetting),
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        // Restoring/reusing an existing Project must use its actual session path,
        // including sessions explicitly opened through the run-panel queue.
        if self.pending != Some(ConnectionAction::Connect) {
            let executable = self
                .run
                .as_ref()
                .and_then(|r| r.read(cx).snapshot().executable.clone());
            if executable != self.snapshot.executable {
                self.snapshot.executable = executable;
                self.snapshot.surrogate = SurrogateStatus::Unchecked;
            }
        }
        self.snapshot.connection = self.run.as_ref().map(|r| r.read(cx).connection().clone());
        self.snapshot.connect_unavailable = self.precondition(cx);
        let state = self.snapshot.connection.as_ref().map(|c| &c.state);
        self.snapshot.applies_on_reconnect = matches!(state, Some(ConnectionState::Connected))
            && self.snapshot.executable.is_some()
            && !matches!(self.settings.read(cx).snapshot().path(SettingKey::Hilbench),
                Some(PathState::FilePresent { path, .. }) if Some(path) == self.snapshot.executable.as_ref());
        if let Some(loaded) = &self.knowledge.read(cx).snapshot().loaded
            && Some(&loaded.source.executable) == self.snapshot.executable.as_ref()
        {
            self.snapshot.surrogate = match &loaded.surrogate {
                Some(scenario) => SurrogateStatus::Declared(scenario.clone()),
                None => SurrogateStatus::NotDeclared,
            };
        }
        self.snapshot.status = match (self.pending, state, &self.snapshot.failure) {
            (Some(ConnectionAction::Connect), _, _) => ConnectionStatus::Connecting,
            (Some(ConnectionAction::Disconnect), _, _) => ConnectionStatus::Disconnecting,
            (_, Some(ConnectionState::Disconnected(reason)), _) => {
                ConnectionStatus::Disconnected(reason.clone())
            }
            (_, _, Some(error)) => {
                ConnectionStatus::Unavailable(ConnectionUnavailable::Operation(error.clone()))
            }
            (_, Some(ConnectionState::Connected), _) => ConnectionStatus::Connected,
            _ => match &self.snapshot.connect_unavailable {
                Some(reason) => ConnectionStatus::Unavailable(reason.clone()),
                None => ConnectionStatus::NotConnected,
            },
        };
        cx.notify();
    }
}
