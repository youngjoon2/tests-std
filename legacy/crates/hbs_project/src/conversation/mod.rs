//! One Workspace-owned conversation. IO, ACP and comparison stay in its worker.
mod backend;
pub mod launch;
mod transcript;
mod types;
pub use transcript::*;
pub mod script;
// Model boundary: retain the original types and their enum namespaces.
pub use backend::{BackendCommand, BackendOpen, BackendTurn, ConversationBackend, Updates};
pub use hbs_agent::{
    ApplyError, Attachment, AttachmentId, AttachmentScope, CleanupError, CollectedDocument,
    Collection, DocumentResult, EntryKind, ExtraEntry, ExtraListing,
    Freshness as ProposalFreshness, IoFailure, PromptError, PromptScope, Proposal, Resync,
    ResyncError, ResyncErrorKind, ResyncedDocument, RetiredAttachment, ScopeItem, UnknownMarker,
    UnknownReason, WorkspaceError, WorkspaceErrorKind,
};
pub use hbs_agent::{acp, conversation as agent, launch_line};
pub use hbs_knowledge_mcp::{LaunchArgsError, SnapshotError, SnapshotErrorKind};
pub use hbs_rpc as rpc;
pub use types::*;

use crate::{
    knowledge::{KnowledgeState, KnowledgeSupply, LoadedKnowledge},
    revision::{Freshness, RevisionStamp},
    service::{DocumentCommand, OpenDocument, OpenedSource, Project},
    settings::SettingsLocations,
    workspace::{ProjectGeneration, Workspace},
};
use futures::{
    SinkExt, StreamExt,
    channel::{mpsc, oneshot},
};
use gpui::{AppContext, Context, Entity, Subscription, Task, WeakEntity};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
};

pub struct ConversationService {
    workspace: WeakEntity<Workspace>,
    supply: WeakEntity<KnowledgeSupply>,
    local_app_data: Result<PathBuf, crate::settings::SettingsProblem>,
    backend: Arc<dyn ConversationBackend>,
    identity: Arc<()>,
    project: Option<WeakEntity<Project>>,
    generation: Option<ProjectGeneration>,
    knowledge: Option<Arc<LoadedKnowledge>>,
    knowledge_changed: bool,
    notice: Option<LaunchNotice>,
    snapshot: ConversationSnapshot,
    commands: Option<mpsc::UnboundedSender<BackendCommand>>,
    next_attachment: u64,
    next_turn: u64,
    running: Option<TurnId>,
    queued: Option<Draft>,
    drafts: BTreeMap<TurnId, Draft>,
    forgotten: BTreeSet<TurnId>,
    closing: bool,
    cancelling: bool,
    deciding: Vec<acp::PermissionToken>,
    last_rejection: Option<Rejection>,
    last_apply: Option<ApplyResult>,
    apply_task: Option<Task<()>>,
    owner: Option<Task<()>>,
    sampler: Option<Task<()>>,
    publication: Option<Task<()>>,
    _observations: Vec<Subscription>,
}
impl Workspace {
    /// Retain exactly one service per Workspace. Construction performs no IO.
    pub fn conversation(
        &mut self,
        supply: &Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        cx: &mut Context<Self>,
    ) -> Result<Entity<ConversationService>, Rejection> {
        self.conversation_with_backend(supply, locations, Arc::new(backend::Installed), cx)
    }
    /// Consumer tests only; product assembly uses `conversation`.
    pub fn conversation_with_backend(
        &mut self,
        supply: &Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        backend: Arc<dyn ConversationBackend>,
        cx: &mut Context<Self>,
    ) -> Result<Entity<ConversationService>, Rejection> {
        if let Some(service) = &self.conversation {
            return Ok(service.clone());
        }
        let workspace = cx.entity();
        // Only checks identity here: reconciling would reborrow this Workspace.
        if !supply.read(cx).belongs_to_workspace(&workspace) {
            return Err(Rejection::SupplyMismatch);
        }
        let service = cx.new(|cx| {
            ConversationService::new(
                workspace.downgrade(),
                supply,
                locations.local_app_data.clone(),
                backend,
                cx,
            )
        });
        self.conversation = Some(service.clone());
        Ok(service)
    }
}
impl ConversationService {
    fn new(
        workspace: WeakEntity<Workspace>,
        supply: &Entity<KnowledgeSupply>,
        local_app_data: Result<PathBuf, crate::settings::SettingsProblem>,
        backend: Arc<dyn ConversationBackend>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut observations = vec![cx.observe(supply, |this, _, cx| this.refresh_knowledge(cx))];
        if let Some(workspace) = workspace.upgrade() {
            observations.push(cx.observe(&workspace, |this, _, cx| {
                this.refresh_knowledge(cx);
                cx.notify();
            }));
        }
        Self {
            workspace,
            supply: supply.downgrade(),
            local_app_data,
            backend,
            identity: Arc::new(()),
            project: None,
            generation: None,
            knowledge: None,
            knowledge_changed: false,
            notice: None,
            snapshot: Default::default(),
            commands: None,
            next_attachment: 1,
            next_turn: 1,
            running: None,
            queued: None,
            drafts: BTreeMap::new(),
            forgotten: BTreeSet::new(),
            closing: false,
            cancelling: false,
            deciding: vec![],
            last_rejection: None,
            last_apply: None,
            apply_task: None,
            owner: None,
            sampler: None,
            publication: None,
            _observations: observations,
        }
    }
    pub fn snapshot(&self) -> &ConversationSnapshot {
        &self.snapshot
    }
    pub fn launch_notice(&self) -> Option<&LaunchNotice> {
        self.notice.as_ref()
    }
    pub fn opening_knowledge(&self) -> Option<&Arc<LoadedKnowledge>> {
        self.knowledge.as_ref()
    }
    pub fn knowledge_changed(&self) -> bool {
        self.knowledge_changed
    }
    pub fn queued(&self) -> Option<&Draft> {
        self.queued.as_ref()
    }
    pub fn draft(&self, id: TurnId) -> Option<&Draft> {
        self.drafts.get(&id)
    }
    pub fn last_rejection(&self) -> Option<&Rejection> {
        self.last_rejection.as_ref()
    }
    pub fn last_apply(&self) -> Option<&ApplyResult> {
        self.last_apply.as_ref()
    }
    pub fn is_turn_running(&self) -> bool {
        self.running.is_some()
    }

    fn reject<T>(&mut self, error: Rejection, cx: &mut Context<Self>) -> Result<T, Rejection> {
        self.last_rejection = Some(error.clone());
        cx.notify();
        Err(error)
    }
    fn current_project(&self, cx: &gpui::App) -> Result<Entity<Project>, Rejection> {
        let workspace = self.workspace.upgrade().ok_or(Rejection::Closed)?;
        if self
            .generation
            .as_ref()
            .is_some_and(|g| g != workspace.read(cx).project_generation())
        {
            return Err(Rejection::ProjectChanged);
        }
        workspace
            .read(cx)
            .project()
            .cloned()
            .ok_or(Rejection::ProjectNotOpen)
    }
    fn refresh_knowledge(&mut self, cx: &mut Context<Self>) {
        if let Some(original) = &self.knowledge {
            self.knowledge_changed = self.current_project(cx).is_err()
                || self.supply.upgrade().is_none_or(|supply| {
                    let state = supply.read(cx).snapshot();
                    state.state != KnowledgeState::Loaded
                        || state
                            .loaded
                            .as_ref()
                            .is_none_or(|current| !Arc::ptr_eq(original, current))
                });
            cx.notify();
        }
    }
    /// Confirmation is consumed by this request, never stored for the next open.
    pub fn open(
        &mut self,
        launch: LaunchRequest,
        confirmation: Option<acp::LaunchConfirmation>,
        cx: &mut Context<Self>,
    ) -> Result<(), Rejection> {
        if matches!(
            self.snapshot.stage,
            Stage::Opening | Stage::Open | Stage::Unusable | Stage::Closing
        ) {
            return self.reject(Rejection::AlreadyOpen, cx);
        }
        self.notice = Some(launch.notice());
        let Some(confirmation) = confirmation else {
            self.snapshot.stage = Stage::Unavailable(Rejection::ConfirmationRequired);
            return self.reject(Rejection::ConfirmationRequired, cx);
        };
        let workspace = self.workspace.upgrade().ok_or(Rejection::Closed)?;
        let supply = self.supply.upgrade().ok_or(Rejection::Closed)?;
        let supplied = supply
            .update(cx, |s, cx| s.conversation_knowledge(&workspace, cx))
            .ok_or(Rejection::SupplyMismatch)?;
        let knowledge = match (supplied.state.clone(), supplied.loaded) {
            (KnowledgeState::Loaded, Some(knowledge)) => knowledge,
            (state, _) => {
                let reason = Rejection::Knowledge {
                    state,
                    failure: supplied.failure,
                };
                self.snapshot.stage = Stage::Unavailable(reason.clone());
                return self.reject(reason, cx);
            }
        };
        let project = workspace
            .read(cx)
            .project()
            .cloned()
            .ok_or(Rejection::ProjectNotOpen)?;
        self.project = Some(project.downgrade());
        self.generation = Some(workspace.read(cx).project_generation().clone());
        self.knowledge = Some(knowledge.clone());
        self.knowledge_changed = false;
        self.last_rejection = None;
        self.running = None;
        self.queued = None;
        self.cancelling = false;
        self.closing = false;
        self.forgotten.clear();
        self.deciding.clear();
        // New opening retains earlier completed reports/proposals, with their
        // original entity bindings. It never reuses a confirmation or directory.
        let prior = std::mem::take(&mut self.snapshot);
        let (updates, mut changes) = Updates::channel();
        self.snapshot.stage = Stage::Opening;
        let (sender, receiver) = mpsc::unbounded();
        self.commands = Some(sender);
        let input = BackendOpen {
            launch,
            confirmation,
            local_app_data: self.local_app_data.clone(),
            knowledge,
        };
        let executor = cx.background_executor().clone();
        let backend = self.backend.clone();
        let worker_updates = updates.clone();
        let worker_executor = executor.clone();
        self.owner = Some(executor.spawn(async move {
            worker_updates.change(|s| {
                s.turns = prior.turns;
                s.dropped_turns = prior.dropped_turns;
                s.events = prior.events;
                s.dropped_events = prior.dropped_events;
                s.display = prior.display;
                s.display.usage = None;
                s.display.retain(&s.turns, None, None);
            });
            backend
                .run(input, receiver, worker_updates, worker_executor)
                .await;
        }));
        let (mut send, mut receive) = mpsc::channel(0);
        self.sampler = Some(executor.spawn(async move {
            while changes.next().await.is_some() {
                if send.send(updates.snapshot()).await.is_err() {
                    break;
                }
            }
        }));
        self.publication = Some(cx.spawn(async move |entity, cx| {
            while let Some(snapshot) = receive.next().await {
                if entity.update(cx, |s, cx| s.publish(snapshot, cx)).is_err() {
                    break;
                }
            }
        }));
        cx.notify();
        Ok(())
    }
    fn publish(&mut self, mut snapshot: ConversationSnapshot, cx: &mut Context<Self>) {
        self.forgotten
            .retain(|id| snapshot.turns.iter().any(|t| t.id == *id));
        snapshot.turns.retain(|t| !self.forgotten.contains(&t.id));
        snapshot
            .display
            .turns
            .retain(|id, _| !self.forgotten.contains(id));
        if self.closing && !matches!(snapshot.stage, Stage::Ended | Stage::OpenFailed(_)) {
            snapshot.stage = Stage::Closing;
        }
        let finished = self
            .running
            .is_some_and(|id| snapshot.turns.iter().any(|t| t.id == id));
        let old = std::mem::replace(&mut self.snapshot, snapshot);
        cx.background_executor()
            .spawn(async move {
                drop(old);
            })
            .detach();
        let retired_ids: Vec<_> = self
            .drafts
            .keys()
            .copied()
            .filter(|id| {
                self.running != Some(*id) && !self.snapshot.turns.iter().any(|t| t.id == *id)
            })
            .collect();
        let retired: Vec<_> = retired_ids
            .into_iter()
            .filter_map(|id| self.drafts.remove(&id))
            .collect();
        cx.background_executor()
            .spawn(async move {
                drop(retired);
            })
            .detach();
        self.deciding.retain(|token| {
            self.snapshot
                .active
                .as_ref()
                .is_some_and(|a| a.pending_permissions.iter().any(|p| p.token == *token))
        });
        if finished {
            self.running = None;
            self.cancelling = false;
            self.deciding.clear();
            if let Some(queued) = self.queued.take() {
                if matches!(self.snapshot.stage, Stage::Open) {
                    if let Err(error) = self.start(queued.clone(), cx) {
                        self.last_rejection = Some(error);
                        self.queued = Some(queued);
                    }
                } else {
                    self.last_rejection = Some(Rejection::ConversationUnavailable);
                    self.queued = Some(queued);
                }
            }
        }
        if matches!(self.snapshot.stage, Stage::Ended | Stage::OpenFailed(_)) {
            self.running = None;
        }
        cx.notify();
    }
    pub fn capture(
        &mut self,
        source: &OpenedSource,
        scope: hbs_agent::PromptScope,
        cx: &mut Context<Self>,
    ) -> Result<AttachedDocument, Rejection> {
        let project = self.current_project(cx)?;
        let OpenedSource::Csv(entity) = source else {
            return self.reject(Rejection::FormatUndecided, cx);
        };
        if !project.read(cx).documents().contains(entity) {
            return self.reject(Rejection::DocumentClosed, cx);
        }
        let snapshot = entity.read(cx).snapshot();
        if snapshot.stamp.source_revision().is_some()
            || crate::authoring::is_authoring(snapshot.disk.path())
            || project.read(cx).authoring_documents().iter().any(|a| {
                hbs_script::generated_csv_path(a.read(cx).snapshot().disk.path())
                    .is_ok_and(|p| p == snapshot.disk.path())
            })
        {
            return self.reject(Rejection::FormatUndecided, cx);
        }
        let id = AttachmentId(self.next_attachment);
        self.next_attachment = self
            .next_attachment
            .checked_add(1)
            .ok_or(Rejection::IdentifierExhausted)?;
        Ok(AttachedDocument {
            owner: self.identity.clone(),
            entity: entity.downgrade(),
            project: project.downgrade(),
            document: snapshot.document.clone(),
            info: AttachmentInfo {
                id,
                name: format!("document-{}.csv", id.0),
                stamp: snapshot.stamp.clone(),
                scope,
            },
        })
    }
    fn check_draft(&self, draft: &Draft, cx: &gpui::App) -> Result<(), Rejection> {
        let project = self.current_project(cx)?;
        if draft.attachments.len() > ATTACHMENT_LIMIT {
            return Err(Rejection::AttachmentLimit);
        }
        for (index, attachment) in draft.attachments.iter().enumerate() {
            if !Arc::ptr_eq(&attachment.owner, &self.identity) {
                return Err(Rejection::ForeignAttachment);
            }
            let entity = attachment
                .entity
                .upgrade()
                .ok_or(Rejection::DocumentClosed)?;
            if !project.read(cx).documents().contains(&entity) {
                return Err(Rejection::DocumentClosed);
            }
            if draft.attachments[..index]
                .iter()
                .any(|a| a.entity == attachment.entity)
            {
                return Err(Rejection::DuplicateDocument);
            }
        }
        Ok(())
    }
    pub fn send(
        &mut self,
        draft: Draft,
        cx: &mut Context<Self>,
    ) -> Result<Option<TurnId>, Rejection> {
        if let Err(error) = self.check_draft(&draft, cx) {
            return self.reject(error, cx);
        }
        if !matches!(self.snapshot.stage, Stage::Open) {
            return self.reject(Rejection::ConversationUnavailable, cx);
        }
        if self.running.is_some() {
            if self.queued.is_some() {
                return self.reject(Rejection::QueueFull, cx);
            }
            self.queued = Some(draft);
            cx.notify();
            Ok(None)
        } else {
            self.start(draft, cx).map(Some)
        }
    }
    fn start(&mut self, draft: Draft, cx: &mut Context<Self>) -> Result<TurnId, Rejection> {
        self.check_draft(&draft, cx)?;
        let id = TurnId(self.next_turn);
        self.next_turn = self
            .next_turn
            .checked_add(1)
            .ok_or(Rejection::IdentifierExhausted)?;
        let attachments = draft
            .attachments
            .iter()
            .map(|a| hbs_agent::Attachment {
                id: a.info.id,
                name: a.info.name.clone(),
                document: a.document.clone(),
                revision: a.info.stamp.revision(),
            })
            .collect();
        let scopes = draft
            .attachments
            .iter()
            .map(|a| hbs_agent::AttachmentScope {
                id: a.info.id,
                scope: a.info.scope.clone(),
            })
            .collect();
        self.command(BackendCommand::Turn(BackendTurn {
            id,
            attachments,
            scopes,
            message: draft.message.clone(),
            attachment_info: draft.attachments.iter().map(|a| a.info.clone()).collect(),
        }))?;
        self.running = Some(id);
        self.drafts.insert(id, draft);
        self.last_rejection = None;
        cx.notify();
        Ok(id)
    }
    pub fn edit_queued(&mut self, draft: Draft, cx: &mut Context<Self>) -> Result<(), Rejection> {
        if self.queued.is_none() {
            return self.reject(Rejection::QueueEmpty, cx);
        }
        if let Err(error) = self.check_draft(&draft, cx) {
            return self.reject(error, cx);
        }
        self.queued = Some(draft);
        cx.notify();
        Ok(())
    }
    pub fn delete_queued(&mut self, cx: &mut Context<Self>) {
        let old = self.queued.take();
        cx.background_executor()
            .spawn(async move {
                drop(old);
            })
            .detach();
        cx.notify();
    }
    pub fn send_now(&mut self, cx: &mut Context<Self>) -> Result<(), Rejection> {
        if self.queued.is_none() {
            return self.reject(Rejection::QueueEmpty, cx);
        }
        if self.cancelling {
            return Ok(());
        }
        self.cancel(cx)
    }
    pub fn cancel(&mut self, cx: &mut Context<Self>) -> Result<(), Rejection> {
        let Some(turn) = self.running else {
            return self.reject(Rejection::TurnNotRunning, cx);
        };
        if self.cancelling
            || self
                .snapshot
                .active
                .as_ref()
                .is_some_and(|a| !matches!(a.cancellation, CancelState::NotRequested))
        {
            return self.reject(Rejection::AlreadyCancelling, cx);
        }
        self.command(BackendCommand::Cancel(turn))?;
        self.cancelling = true;
        cx.notify();
        Ok(())
    }
    pub fn decide(
        &mut self,
        turn: TurnId,
        token: acp::PermissionToken,
        decision: acp::Decision,
        cx: &mut Context<Self>,
    ) -> Result<(), Rejection> {
        if self.running != Some(turn) || self.snapshot.active.as_ref().is_none_or(|a| a.id != turn)
        {
            return self.reject(Rejection::PermissionNotPending, cx);
        }
        let permission = self
            .snapshot
            .active
            .as_ref()
            .and_then(|a| a.pending_permissions.iter().find(|p| p.token == token));
        let Some(permission) = permission else {
            return self.reject(Rejection::PermissionNotPending, cx);
        };
        if self.deciding.contains(&token) || self.cancelling {
            return self.reject(Rejection::PermissionNotPending, cx);
        }
        if let acp::Decision::Select(id) = &decision
            && !permission.options.iter().any(|o| {
                &o.id == id
                    && matches!(
                        o.kind,
                        acp::OptionKind::AllowOnce | acp::OptionKind::RejectOnce
                    )
            })
        {
            return self.reject(Rejection::OptionNotSelectable, cx);
        }
        self.command(BackendCommand::Decide(turn, token, decision))?;
        self.deciding.push(token);
        cx.notify();
        Ok(())
    }
    fn command(&self, command: BackendCommand) -> Result<(), Rejection> {
        self.commands
            .as_ref()
            .ok_or(Rejection::NotOpen)?
            .unbounded_send(command)
            .map_err(|_| Rejection::Closed)
    }
    pub fn close(&mut self, cx: &mut Context<Self>) -> Result<(), Rejection> {
        if !matches!(
            self.snapshot.stage,
            Stage::Opening | Stage::Open | Stage::Unusable
        ) {
            return self.reject(Rejection::NotOpen, cx);
        }
        self.command(BackendCommand::Close)?;
        self.closing = true;
        self.snapshot.stage = Stage::Closing;
        self.delete_queued(cx);
        cx.notify();
        Ok(())
    }
    pub fn forget_turn(&mut self, id: TurnId, cx: &mut Context<Self>) -> Result<(), Rejection> {
        if self.running == Some(id) {
            return self.reject(Rejection::TurnNotRunning, cx);
        }
        if !self.snapshot.turns.iter().any(|t| t.id == id) {
            return self.reject(Rejection::ProposalNotFound, cx);
        }
        let _ = self.command(BackendCommand::Forget(id));
        self.forgotten.insert(id);
        let draft = self.drafts.remove(&id);
        let display = self.snapshot.display.turns.remove(&id);
        let removed = self
            .snapshot
            .turns
            .iter()
            .position(|t| t.id == id)
            .and_then(|i| self.snapshot.turns.remove(i));
        cx.background_executor()
            .spawn(async move {
                drop((draft, removed, display));
            })
            .detach();
        cx.notify();
        Ok(())
    }
    fn proposal(
        &self,
        turn: TurnId,
        attachment: AttachmentId,
    ) -> Result<(&AttachedDocument, &Arc<hbs_agent::Proposal>), Rejection> {
        let bound = self
            .drafts
            .get(&turn)
            .and_then(|d| d.attachments.iter().find(|a| a.info.id == attachment))
            .ok_or(Rejection::ProposalNotFound)?;
        let proposal = self
            .snapshot
            .turns
            .iter()
            .find(|t| t.id == turn)
            .and_then(|t| t.proposals.get(&attachment))
            .ok_or(Rejection::ProposalNotFound)?;
        Ok((bound, proposal))
    }
    fn attached_is_open(
        &self,
        attached: &AttachedDocument,
        cx: &gpui::App,
    ) -> Option<Entity<OpenDocument>> {
        let project = attached.project.upgrade()?;
        let workspace = self.workspace.upgrade()?;
        if workspace.read(cx).project() != Some(&project) {
            return None;
        }
        let entity = attached.entity.upgrade()?;
        project
            .read(cx)
            .documents()
            .contains(&entity)
            .then_some(entity)
    }
    pub fn proposal_availability(
        &self,
        turn: TurnId,
        attachment: AttachmentId,
        cx: &gpui::App,
    ) -> Result<ProposalAvailability, Rejection> {
        let (bound, proposal) = self.proposal(turn, attachment)?;
        let Some(entity) = self.attached_is_open(bound, cx) else {
            return Ok(ProposalAvailability::DocumentClosed);
        };
        let current = &entity.read(cx).snapshot().stamp;
        Ok(
            if bound.info.stamp.freshness(current) == Freshness::Current
                && proposal.freshness(current.revision()) == hbs_agent::Freshness::Current
            {
                ProposalAvailability::Current
            } else {
                ProposalAvailability::Stale
            },
        )
    }
    pub fn apply(
        &mut self,
        turn: TurnId,
        attachment: AttachmentId,
        selected: Vec<usize>,
        cx: &mut Context<Self>,
    ) -> Task<ApplyResult> {
        let found = self
            .proposal(turn, attachment)
            .and_then(|(bound, proposal)| {
                let entity = self
                    .attached_is_open(bound, cx)
                    .ok_or(Rejection::DocumentClosed)?;
                Ok((entity, bound.info.stamp.clone(), proposal.clone()))
            });
        let (entity, base, proposal) = match found {
            Ok(found) => found,
            Err(error) => {
                let result = ApplyResult::Rejected(error);
                self.last_apply = Some(result.clone());
                cx.notify();
                return Task::ready(result);
            }
        };
        let operation = entity.read(cx).submit(DocumentCommand::ApplyProposal {
            base,
            proposal,
            selected,
        });
        let (send, receive) = oneshot::channel();
        // The document owns the submitted command even if the caller drops its waiter.
        let task = cx.spawn(async move |service, cx| {
            let result = ApplyResult::Applied(operation.await);
            let _ = service.update(cx, |service, cx| {
                service.last_apply = Some(result.clone());
                cx.notify();
            });
            let _ = send.send(result);
        });
        // Applying another proposal does not retract the already submitted edit.
        if let Some(previous) = self.apply_task.replace(task) {
            previous.detach();
        }
        cx.spawn(async move |_, _| {
            receive
                .await
                .unwrap_or(ApplyResult::Rejected(Rejection::Closed))
        })
    }
}

#[cfg(test)]
mod tests;
