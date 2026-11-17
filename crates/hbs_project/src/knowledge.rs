//! Event-driven installation knowledge supply. No timers, automatic retry or path discovery.
mod backend;
mod cards;
pub use backend::{KnowledgeBackend, KnowledgeQuery, QueryFuture, QueryResponse};
pub use cards::{
    CARD_CACHE_LIMIT, CardFailure, CardFuture, CardQuery, CardQueryError, CardQueryErrorKind,
    CardReply, CardRequest, CardResult, CardSelection, CardSnapshot, CardState, CardUnavailable,
    Continuation,
};

use crate::{
    service::Project,
    settings::{PathState, SettingKey, SettingsService},
    workspace::{ProjectGeneration, Workspace},
};
use gpui::{AppContext, Context, Entity, Subscription};
use hbs_catalog::Catalog;
use std::{path::PathBuf, sync::Arc, time::SystemTime};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeSource {
    pub executable: PathBuf,
    pub root: PathBuf,
    pub default_location: bool,
    pub profile: KnowledgeProfile,
}

/// ADR 0013: no profile inference from features, names or version strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeProfile {
    Unsupported,
}
impl KnowledgeProfile {
    pub fn description(self) -> &'static str {
        "사용 불가(설치본에 프로필 기능 없음)"
    }
}

#[derive(Clone, Debug)]
pub struct LoadedKnowledge {
    pub source: KnowledgeSource,
    pub catalog: Arc<Catalog>,
    pub snapshot: Arc<hbs_hilbench::KnowledgeSnapshot>,
    pub surrogate: Option<String>,
    pub contracts: Vec<hbs_hilbench::Contract>,
}

#[derive(Clone, Debug)]
pub struct KnowledgeFailure {
    pub query: KnowledgeQuery,
    pub source: KnowledgeSource,
    /// Original typed error, including unmodified byte excerpts and observations.
    pub error: Option<Arc<hbs_hilbench::Error>>,
    /// Prepared off the foreground. Invalid UTF-8 is shown as escaped bytes.
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KnowledgeState {
    Absent,
    Unavailable {
        path: Option<PathBuf>,
        reason: String,
    },
    Querying,
    Loaded,
    Failed,
}

#[derive(Clone, Debug)]
pub struct KnowledgeFlight {
    pub source: KnowledgeSource,
    pub started_at: SystemTime,
}

#[derive(Clone, Debug)]
pub struct KnowledgeSupplySnapshot {
    pub state: KnowledgeState,
    pub has_project: bool,
    pub profile: KnowledgeProfile,
    /// Retained only during a reload of the same source.
    pub loaded: Option<Arc<LoadedKnowledge>>,
    pub failure: Option<Arc<KnowledgeFailure>>,
    /// Can still be present after the desired path/project becomes unavailable.
    pub flight: Option<KnowledgeFlight>,
    /// New source waiting for an obsolete flight to finish.
    pub queued: Option<KnowledgeSource>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReloadRejected {
    QueryInProgress,
    NoProject,
    PathUnavailable(String),
}
impl std::fmt::Display for ReloadRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::QueryInProgress => f.write_str("조회 중: 다시 불러오기 거절"),
            Self::NoProject => f.write_str("프로젝트 없음"),
            Self::PathUnavailable(reason) => write!(f, "사용 불가: {reason}"),
        }
    }
}

/// Keep one supply per Workspace and retain it independently of status views.
pub struct KnowledgeSupply {
    settings: Entity<SettingsService>,
    workspace: Entity<Workspace>,
    backend: Arc<dyn KnowledgeBackend>,
    project: Option<Entity<Project>>,
    project_generation: ProjectGeneration,
    path: PathState,
    generation: Arc<()>,
    pending: bool,
    snapshot: KnowledgeSupplySnapshot,
    cards: cards::Cards,
    _observations: Vec<Subscription>,
}
impl KnowledgeSupply {
    /// Construction only subscribes. Create before installing the first project;
    /// if a project already exists, explicitly call reload after construction.
    pub fn new(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_backend(settings, workspace, Arc::new(backend::Installed), cx)
    }

    /// Injection seam for deterministic, process-free consumer tests.
    pub fn with_backend(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        backend: Arc<dyn KnowledgeBackend>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(|this, cx| {
            let cards = std::mem::take(&mut this.cards);
            cx.background_executor()
                .spawn(async move { drop(cards) })
                .detach();
        })
        .detach();
        let observations = vec![
            cx.observe(&settings, |this, _, cx| this.reconcile(cx)),
            cx.observe(&workspace, |this, _, cx| this.reconcile(cx)),
        ];
        let project = workspace.read(cx).project().cloned();
        let project_generation = workspace.read(cx).project_generation().clone();
        let path = Self::settings_path(&settings, cx);
        let snapshot = KnowledgeSupplySnapshot {
            state: KnowledgeState::Absent,
            has_project: project.is_some(),
            profile: KnowledgeProfile::Unsupported,
            loaded: None,
            failure: None,
            flight: None,
            queued: None,
        };
        let mut result = Self {
            settings,
            workspace,
            backend,
            project,
            project_generation,
            path,
            generation: Arc::new(()),
            pending: false,
            snapshot,
            cards: cards::Cards::default(),
            _observations: observations,
        };
        result.idle_state();
        result
    }

    pub fn snapshot(&self) -> &KnowledgeSupplySnapshot {
        &self.snapshot
    }

    pub(crate) fn belongs_to_workspace(&self, workspace: &Entity<Workspace>) -> bool {
        &self.workspace == workspace
    }

    pub(crate) fn conversation_knowledge(
        &mut self,
        workspace: &Entity<Workspace>,
        cx: &mut Context<Self>,
    ) -> Option<KnowledgeSupplySnapshot> {
        if &self.workspace != workspace {
            return None;
        }
        self.reconcile(cx);
        Some(self.snapshot.clone())
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) -> Result<(), ReloadRejected> {
        // Read current inputs even if their observe callback has not run yet.
        self.reconcile(cx);
        if self.snapshot.flight.is_some() || self.pending {
            return Err(ReloadRejected::QueryInProgress);
        }
        if self.project.is_none() {
            return Err(ReloadRejected::NoProject);
        }
        if self.source(cx).is_none() {
            let reason = match &self.snapshot.state {
                KnowledgeState::Unavailable { reason, .. } => reason.clone(),
                _ => "설정 경로 확인 중".into(),
            };
            return Err(ReloadRejected::PathUnavailable(reason));
        }
        self.pending = true;
        self.snapshot.queued = self.source(cx);
        self.snapshot.state = KnowledgeState::Querying;
        self.invalidate_cards(cx);
        self.start(cx);
        cx.notify();
        Ok(())
    }

    fn settings_path(settings: &Entity<SettingsService>, cx: &Context<Self>) -> PathState {
        // Hilbench is one of the five path keys; no filesystem read here.
        match settings.read(cx).snapshot().path(SettingKey::Hilbench) {
            Some(path) => path.clone(),
            None => PathState::Unavailable {
                path: None,
                reason: "hilbench 경로 상태가 제공되지 않음".into(),
            },
        }
    }

    fn source(&self, cx: &Context<Self>) -> Option<KnowledgeSource> {
        let project = self.project.as_ref()?;
        let PathState::FilePresent {
            path,
            default_location,
        } = &self.path
        else {
            return None;
        };
        Some(KnowledgeSource {
            executable: path.clone(),
            root: project.read(cx).root().into(),
            default_location: *default_location,
            profile: KnowledgeProfile::Unsupported,
        })
    }

    fn reconcile(&mut self, cx: &mut Context<Self>) {
        let project = self.workspace.read(cx).project().cloned();
        let project_generation = self.workspace.read(cx).project_generation().clone();
        let path = Self::settings_path(&self.settings, cx);
        let same_path = match (&path, &self.path) {
            (PathState::FilePresent { path: a, .. }, PathState::FilePresent { path: b, .. }) => {
                a == b
            }
            _ => path == self.path,
        };
        if self.project_generation == project_generation && same_path {
            self.path = path;
            return;
        }
        // Invalidate before launching, including A -> B -> A transitions.
        if let Some(previous) = &self.project {
            previous.update(cx, |p, cx| p.set_catalog(None, cx));
        }
        if project != self.project
            && let Some(next) = &project
        {
            next.update(cx, |p, cx| p.set_catalog(None, cx));
        }
        self.project = project;
        self.project_generation = project_generation;
        self.path = path;
        self.generation = Arc::new(());
        self.snapshot.has_project = self.project.is_some();
        self.retire_loaded(cx);
        self.invalidate_cards(cx);
        self.snapshot.failure = None;
        self.snapshot.queued = self.source(cx);
        self.pending = self.snapshot.queued.is_some();
        self.idle_state();
        self.start(cx);
        cx.notify();
    }

    fn idle_state(&mut self) {
        self.snapshot.state = if self.project.is_none() {
            KnowledgeState::Absent
        } else {
            match &self.path {
                PathState::Checking => KnowledgeState::Unavailable {
                    path: None,
                    reason: "설정 경로 확인 중".into(),
                },
                PathState::Unavailable { path, reason } => KnowledgeState::Unavailable {
                    path: path.clone(),
                    reason: reason.clone(),
                },
                PathState::FilePresent { .. } if self.pending => KnowledgeState::Querying,
                PathState::FilePresent { .. } => KnowledgeState::Absent,
            }
        };
    }

    fn retire_loaded(&mut self, cx: &mut Context<Self>) {
        let old = self.snapshot.loaded.take();
        // Catalog destruction can scale with command count (PF-3).
        cx.background_spawn(async move { drop(old) }).detach();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if !self.pending || self.snapshot.flight.is_some() || self.cards.snapshot.flight.is_some() {
            return;
        }
        let Some(source) = self.source(cx) else {
            return;
        };
        self.pending = false;
        self.snapshot.queued = None;
        self.snapshot.failure = None;
        self.snapshot.state = KnowledgeState::Querying;
        self.snapshot.flight = Some(KnowledgeFlight {
            source: source.clone(),
            started_at: SystemTime::now(),
        });
        let generation = self.generation.clone();
        let backend = self.backend.clone();
        // Parsing, snapshot construction and catalog cloning all run here.
        let task = cx.background_spawn(backend::load(backend, source));
        // Detached only to finish an already issued cooperative query if the
        // service is dropped. Publication uses a weak entity, never a new request.
        cx.spawn(async move |entity, cx| {
            let mut result = Some(task.await);
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                this.snapshot.flight = None;
                if Arc::ptr_eq(&generation, &this.generation)
                    && let Some(result) = result.take()
                {
                    match result {
                        Ok(loaded) => {
                            if let Some(project) = &this.project {
                                project.update(cx, |p, cx| {
                                    p.set_catalog(Some(loaded.catalog.clone()), cx)
                                });
                            }
                            this.retire_loaded(cx);
                            this.snapshot.loaded = Some(loaded);
                            this.snapshot.state = KnowledgeState::Loaded;
                        }
                        Err(failure) => {
                            if let Some(project) = &this.project {
                                project.update(cx, |p, cx| p.set_catalog(None, cx));
                            }
                            this.retire_loaded(cx);
                            this.snapshot.failure = Some(Arc::new(failure));
                            this.snapshot.state = KnowledgeState::Failed;
                        }
                    }
                }
                this.start(cx);
                this.start_card(cx);
                cx.notify();
            });
            // Includes a stale completion or a dropped service; release large
            // snapshots on the background executor without issuing another query.
            cx.background_executor()
                .spawn(async move { drop(result) })
                .detach();
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "knowledge/cards_tests.rs"]
mod cards_tests;
