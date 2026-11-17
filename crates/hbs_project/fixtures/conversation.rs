#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Shared headless fixture; no real settings, agent or knowledge process.
use futures::{FutureExt, StreamExt};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_project::{conversation::*, knowledge::*, service::*, settings::*, workspace::Workspace};
use std::sync::{Arc, Mutex};
#[path = "knowledge.rs"]
pub mod knowledge;

pub struct Harness {
    pub cx: TestAppContext,
    pub settings: Entity<SettingsService>,
    pub workspace: Entity<Workspace>,
    pub supply: Entity<KnowledgeSupply>,
    pub project: Entity<Project>,
    pub service: Entity<ConversationService>,
    pub queries: knowledge::Queries,
    pub tree: knowledge::Sandbox,
}
impl Harness {
    pub fn new(backend: Option<Arc<dyn ConversationBackend>>) -> Self {
        Self::with_local(backend, None)
    }
    pub fn with_local(
        backend: Option<Arc<dyn ConversationBackend>>,
        local: Option<Result<std::path::PathBuf, SettingsProblem>>,
    ) -> Self {
        let tree = knowledge::Sandbox::default();
        let cx = TestAppContext::single();
        let queries = knowledge::Queries::default();
        let (settings, workspace, supply, project, service) = cx.update(|cx| {
            let locations = SettingsLocations {
                settings_directory: Ok(tree.0.join("settings")),
                local_app_data: local.unwrap_or_else(|| Ok(tree.0.clone())),
            };
            let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
            let workspace = cx.new(|_| Workspace::default());
            let supply = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(queries.clone()),
                    cx,
                )
            });
            let project = cx.new(|cx| Project::new(tree.0.clone(), cx));
            let service = workspace
                .update(cx, |w, cx| match backend {
                    Some(backend) => w.conversation_with_backend(&supply, &locations, backend, cx),
                    None => w.conversation(&supply, &locations, cx),
                })
                .unwrap();
            workspace.update(cx, |w, cx| w.set_project(Some(project.clone()), cx));
            (settings, workspace, supply, project, service)
        });
        Self {
            cx,
            settings,
            workspace,
            supply,
            project,
            service,
            queries,
            tree,
        }
    }
    pub fn load(&self, surrogate: bool) {
        let request = self
            .cx
            .read(|cx| self.settings.read(cx).submit(SettingsCommand::Reload));
        self.cx.run_until_parked();
        request.now_or_never().unwrap().unwrap();
        let request = self.cx.read(|cx| {
            self.settings.read(cx).submit(SettingsCommand::Set(
                SettingKey::Hilbench,
                Some(SettingValue::Path(
                    self.tree.0.join("FAKE-a.exe").to_str().unwrap().into(),
                )),
            ))
        });
        self.cx.run_until_parked();
        request.now_or_never().unwrap().unwrap();
        self.loaded(surrogate);
    }
    pub fn loaded(&self, surrogate: bool) {
        for _ in 0..3 {
            self.queries.succeed(surrogate);
            self.cx.run_until_parked();
        }
        assert_eq!(
            self.cx
                .read(|cx| self.supply.read(cx).snapshot().state.clone()),
            KnowledgeState::Loaded
        );
    }
    pub fn request(&self) -> LaunchRequest {
        LaunchRequest {
            agent_name: "FAKE agent".into(),
            executable: self.tree.0.join("FAKE-a.exe"),
            args: vec![],
            environment: vec![],
            meta: None,
            isolation_options: vec!["FAKE unverified option".into()],
            knowledge_executable: self.tree.0.join("FAKE-b.exe"),
        }
    }
    pub fn open(&self, request: LaunchRequest, confirmed: bool) -> Result<(), Rejection> {
        self.cx.update(|cx| {
            self.service.update(cx, |s, cx| {
                s.open(
                    request,
                    confirmed
                        .then_some(hbs_agent::acp::LaunchConfirmation::UserConfirmedMcpInheritance),
                    cx,
                )
            })
        })
    }
    pub fn snapshot(&self) -> ConversationSnapshot {
        self.cx.read(|cx| self.service.read(cx).snapshot().clone())
    }
    pub fn document(&self, text: &str) -> Entity<OpenDocument> {
        let path = self.tree.0.join("original.csv");
        std::fs::write(&path, text).unwrap();
        let task = self
            .cx
            .update(|cx| self.project.update(cx, |p, cx| p.open(path, cx)));
        self.cx.run_until_parked();
        task.now_or_never().unwrap().unwrap()
    }
    pub fn attach(
        &self,
        document: &Entity<OpenDocument>,
        scope: hbs_agent::PromptScope,
    ) -> AttachedDocument {
        self.cx
            .update(|cx| {
                self.service.update(cx, |s, cx| {
                    s.capture(&OpenedSource::Csv(document.clone()), scope, cx)
                })
            })
            .unwrap()
    }
    pub fn send(&self, draft: Draft) -> Result<Option<TurnId>, Rejection> {
        self.cx
            .update(|cx| self.service.update(cx, |s, cx| s.send(draft, cx)))
    }
    pub fn close(&self) {
        self.cx
            .update(|cx| self.service.update(cx, |s, cx| s.close(cx)))
            .unwrap();
    }
    /// Test supervisor supplies the wall-clock upper bound. Await actual entity
    /// notifications, without polling a process/window or sleeping.
    pub fn until(&mut self, predicate: impl Fn(&ConversationSnapshot) -> bool) {
        let mut notifications = self.cx.notifications(&self.service);
        self.cx.executor().allow_parking();
        self.cx.foreground_executor().block_test(async {
            loop {
                if predicate(&self.snapshot()) {
                    break;
                }
                notifications.next().await.expect("service notification");
            }
        });
    }
}

#[derive(Clone, Default)]
pub struct Manual(pub Arc<Mutex<ManualState>>);
#[derive(Default)]
pub struct ManualState {
    pub opens: usize,
    pub updates: Option<Updates>,
    pub turns: Vec<BackendTurn>,
    pub cancellations: usize,
}
impl ConversationBackend for Manual {
    fn run(
        &self,
        _: BackendOpen,
        mut commands: futures::channel::mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        _: gpui::BackgroundExecutor,
    ) -> futures::future::BoxFuture<'static, ()> {
        let state = self.0.clone();
        async move {
            {
                let mut state = state.lock().unwrap();
                state.opens += 1;
                state.updates = Some(updates.clone());
            }
            updates.change(|s| s.stage = Stage::Open);
            while let Some(command) = commands.next().await {
                match command {
                    BackendCommand::Turn(turn) => {
                        updates.begin(turn.id);
                        state.lock().unwrap().turns.push(turn);
                    }
                    BackendCommand::Cancel(_) => {
                        state.lock().unwrap().cancellations += 1;
                    }
                    BackendCommand::Close => {
                        updates.change(|s| {
                            s.stage = Stage::Ended;
                            s.active = None;
                        });
                        break;
                    }
                    BackendCommand::Forget(id) => {
                        updates.change(|s| s.turns.retain(|t| t.id != id))
                    }
                    BackendCommand::Decide(_, _, _) => {}
                }
            }
        }
        .boxed()
    }
}
