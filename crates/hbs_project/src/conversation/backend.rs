use super::*;
use futures::{FutureExt, StreamExt, channel::mpsc, future::BoxFuture, stream::FuturesUnordered};
use hbs_agent::{acp, conversation as agent};
use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

/// Background-only interface for process-free consumer fixtures.
pub trait ConversationBackend: Send + Sync + 'static {
    fn run(
        &self,
        input: BackendOpen,
        commands: mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        executor: gpui::BackgroundExecutor,
    ) -> BoxFuture<'static, ()>;
}
pub struct BackendOpen {
    pub launch: LaunchRequest,
    pub confirmation: acp::LaunchConfirmation,
    pub local_app_data: Result<PathBuf, crate::settings::SettingsProblem>,
    pub knowledge: Arc<LoadedKnowledge>,
}
pub struct BackendTurn {
    pub id: TurnId,
    pub attachments: Vec<hbs_agent::Attachment>,
    pub scopes: Vec<hbs_agent::AttachmentScope>,
    pub message: String,
    pub attachment_info: Vec<AttachmentInfo>,
}
pub enum BackendCommand {
    Turn(BackendTurn),
    Decide(TurnId, acp::PermissionToken, acp::Decision),
    Cancel(TurnId),
    Forget(TurnId),
    Close,
}

/// Bounded shared evidence plus a coalescing wakeup. Slow foreground publication
/// never stops the independent ACP event driver (including idle permissions).
#[derive(Clone)]
pub struct Updates {
    state: Arc<Mutex<ConversationSnapshot>>,
    changed: Arc<Mutex<mpsc::Sender<()>>>,
}
impl Updates {
    pub(super) fn channel() -> (Self, mpsc::Receiver<()>) {
        let (changed, receiver) = mpsc::channel(0);
        (
            Self {
                state: Arc::new(Mutex::new(ConversationSnapshot {
                    stage: Stage::Opening,
                    ..Default::default()
                })),
                changed: Arc::new(Mutex::new(changed)),
            },
            receiver,
        )
    }
    pub fn change(&self, change: impl FnOnce(&mut ConversationSnapshot)) {
        change(&mut self.state.lock().unwrap_or_else(|error| error.into_inner()));
        let _ = self
            .changed
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .try_send(());
    }
    pub fn snapshot(&self) -> ConversationSnapshot {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }
    pub fn event(&self, event: acp::Event) {
        // Called by the independent background event driver, never render.
        let event = Arc::new(event);
        let display = Arc::new(acp::DisplayEvent::decode(event.clone()));
        self.change(|s| {
            if matches!(event.as_ref(), acp::Event::Update { kind: acp::UpdateKind::Known(k), .. } if k == "usage_update") {
                s.display.usage = Some(display.clone());
            }
            let id = s.active.as_ref().map(|a| a.id);
            s.display.transcript(id).event(display);
            if matches!(event.as_ref(), acp::Event::Transport(hbs_rpc::Event::Ended(_))) && matches!(s.stage, Stage::Open) { s.stage = Stage::Unusable; }
            if matches!(event.as_ref(), acp::Event::Update { kind: acp::UpdateKind::Known(k), .. } if k == "usage_update") { s.usage = Some(event.clone()); }
            if let acp::Event::Permission { permission, resolution } = event.as_ref()
                && let Some(active) = &mut s.active {
                match resolution {
                    acp::Resolution::AwaitingDecision => active.pending_permissions.push(Arc::new(permission.clone())),
                    acp::Resolution::NoRejectOption { cancellation, .. } => {
                        active.pending_permissions.clear();
                        active.cancellation = CancelState::Written(Ok(cancellation.clone()));
                    }
                    _ => {}
                }
            }
            if s.events.len() == EVENT_LIMIT { s.events.pop_front(); s.dropped_events += 1; }
            s.events.push_back(RecordedEvent { turn: s.active.as_ref().map(|a| a.id), event });
        });
    }
    pub fn begin_turn(&self, request: &BackendTurn) {
        self.change(|s| {
            s.active = Some(active_turn(request.id));
            s.display.transcript(Some(request.id)).user(request);
        });
    }
    pub fn begin(&self, id: TurnId) {
        self.change(|s| s.active = Some(active_turn(id)));
    }
    pub fn finish(&self, id: TurnId, result: Result<Arc<agent::TurnReport>, TurnFailure>) {
        let proposals = result
            .as_ref()
            .ok()
            .and_then(|r| r.collection.as_ref())
            .and_then(|r| r.as_ref().ok())
            .map(|c| {
                c.documents
                    .iter()
                    .filter_map(|d| match &d.result {
                        hbs_agent::DocumentResult::Proposal(p) => Some((d.id, Arc::new(p.clone()))),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.change(|s| {
            if let Some(active) = &s.active {
                s.last_cancellation = Some((id, active.cancellation.clone()));
            }
            if result.as_ref().is_ok_and(|r| !r.usable) {
                s.stage = Stage::Unusable;
            }
            if s.turns.len() == TURN_LIMIT {
                s.turns.pop_front();
                s.dropped_turns += 1;
            }
            let mut controls = s.active.take();
            if let Some(controls) = &mut controls {
                controls.pending_permissions.clear();
            }
            s.turns.push_back(CompletedTurn {
                id,
                result,
                controls,
                proposals,
            });
            sync_result(s, id);
            s.display
                .retain(&s.turns, None, s.closed_turn.as_ref().map(|t| t.id));
        });
    }
    pub fn decision(
        &self,
        turn: TurnId,
        token: acp::PermissionToken,
        result: Result<acp::DecisionResult, acp::Error>,
    ) {
        self.change(|s| {
            if let Some(active) = controls(s, turn) {
                if let Ok(acp::DecisionResult::NoRejectOption(cancellation)) = &result {
                    active.cancellation = CancelState::Written(Ok(cancellation.clone()));
                    active.pending_permissions.clear();
                }
                active.pending_permissions.retain(|p| p.token != token);
                if active.decisions.len() == EVENT_LIMIT {
                    active.decisions.remove(0);
                    active.dropped_decisions += 1;
                }
                active.decisions.push(Arc::new(DecisionReceipt {
                    token,
                    result: result.clone(),
                }));
            }
            if s.display.turns.contains_key(&turn) {
                let transcript = s.display.transcript(Some(turn));
                if let Ok(acp::DecisionResult::NoRejectOption(cancel)) = &result {
                    transcript.cancellation(cancel);
                }
                transcript.receipt(Arc::new(DecisionReceipt { token, result }));
                sync_result(s, turn);
            }
        });
    }
    pub fn cancelled(&self, turn: TurnId, result: Result<acp::Cancellation, acp::Error>) {
        self.change(|s| {
            if let Some(active) = controls(s, turn) {
                active.pending_permissions.clear();
                active.cancellation = CancelState::Written(result.clone());
            }
            if s.display.turns.contains_key(&turn) {
                if let Ok(cancellation) = &result {
                    s.display.transcript(Some(turn)).cancellation(cancellation);
                }
                sync_result(s, turn);
            }
        });
    }
    pub fn forget(&self, id: TurnId) {
        self.change(|s| {
            s.turns.retain(|t| t.id != id);
            s.display.turns.remove(&id);
        });
    }
    pub fn closed(&self, close: Arc<agent::CloseReport>) {
        self.change(|s| {
            s.close = Some(close);
            s.stage = Stage::Ended;
            s.closed_turn = s.active.take();
            if let Some(turn) = &s.closed_turn {
                sync_result(s, turn.id);
            }
        });
    }
}

fn active_turn(id: TurnId) -> ActiveTurn {
    ActiveTurn {
        id,
        cancellation: CancelState::NotRequested,
        pending_permissions: vec![],
        decisions: vec![],
        dropped_decisions: 0,
    }
}

fn sync_result(s: &mut ConversationSnapshot, id: TurnId) {
    let result = if let Some(turn) = s.turns.iter().find(|t| t.id == id) {
        Some(TurnDisplayResult {
            report: Some(turn.result.clone()),
            cancellation: turn.controls.as_ref().map(|a| a.cancellation.clone()),
            cancellation_confirmed: turn.cancellation_confirmed(),
            closed: false,
        })
    } else {
        s.closed_turn
            .as_ref()
            .filter(|t| t.id == id)
            .map(|turn| TurnDisplayResult {
                report: None,
                cancellation: Some(turn.cancellation.clone()),
                cancellation_confirmed: false,
                closed: true,
            })
    };
    if let Some(result) = result {
        s.display.transcript(Some(id)).result(result);
    }
}

pub(super) struct Installed;
impl ConversationBackend for Installed {
    fn run(
        &self,
        input: BackendOpen,
        mut commands: mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        executor: gpui::BackgroundExecutor,
    ) -> BoxFuture<'static, ()> {
        async move {
            let paths = match reserve(&input.local_app_data) {
                Ok(paths) => paths,
                Err(error) => {
                    updates.change(|s| {
                        s.stage = Stage::OpenFailed(Arc::new(OpenFailure::Location(error)))
                    });
                    return;
                }
            };
            let (root, snapshot_path) = paths;
            let snapshot = hbs_knowledge_mcp::Snapshot {
                catalog: (*input.knowledge.catalog).clone(),
                surrogate: match &input.knowledge.surrogate {
                    Some(scenario) => hbs_knowledge_mcp::Surrogate::Declared {
                        scenario: scenario.clone(),
                    },
                    None => hbs_knowledge_mcp::Surrogate::NotDeclared,
                },
            };
            let options = agent::Open {
                launch: acp::Launch {
                    executable: input.launch.executable,
                    args: input.launch.args,
                    workspace: root.clone(),
                    environment: input.launch.environment,
                    confirmation: Some(input.confirmation),
                },
                knowledge_executable: input.launch.knowledge_executable,
                snapshot_path: snapshot_path.clone(),
                snapshot,
                meta: input.launch.meta,
            };
            let opening = match agent::Conversation::open(options).await {
                Ok(opening) => opening,
                Err(error) => {
                    failed_open(&updates, error, &root);
                    return;
                }
            };
            let mut events = opening.events;
            let event_updates = updates.clone();
            let driver = executor.spawn(async move {
                while let Some(event) = events.next().await {
                    event_updates.event(event);
                }
            });
            let mut conversation = match opening.completion.await {
                Ok(conversation) => conversation,
                Err(error) => {
                    failed_open(&updates, error, &root);
                    drop(driver);
                    return;
                }
            };
            updates.change(|s| {
                s.stage = Stage::Open;
                s.opened = Some(Arc::new(OpenedConversation {
                    workspace: root,
                    snapshot_path,
                    initialization: conversation.initialization.clone(),
                    session: conversation.session.clone(),
                }));
            });
            let mut closing_writes = None;
            while let Some(command) = commands.next().await {
                match command {
                    BackendCommand::Turn(request) => {
                        let id = request.id;
                        updates.begin_turn(&request);
                        let close = match conversation.turn_with_context(
                            request.attachments,
                            &request.scopes,
                            &request.message,
                        ) {
                            Ok(mut turn) => {
                                drive_turn(&mut turn, &mut commands, &updates, id).await
                            }
                            Err(error) => {
                                updates.finish(id, Err(TurnFailure::Context(Arc::new(error))));
                                None
                            }
                        };
                        if let Some(writes) = close {
                            closing_writes = Some((id, writes));
                            break;
                        }
                    }
                    BackendCommand::Close => break,
                    BackendCommand::Forget(id) => updates.forget(id),
                    // Foreground only sends controls for the currently published turn.
                    // A racing completion never sends a control to a later turn.
                    BackendCommand::Decide(turn, token, _) => updates.decision(
                        turn,
                        token,
                        Err(local_error(acp::ErrorKind::PermissionNotPending)),
                    ),
                    BackendCommand::Cancel(turn) => {
                        updates.cancelled(turn, Err(local_error(acp::ErrorKind::WrongPhase)))
                    }
                }
            }
            updates.change(|s| s.stage = Stage::Closing);
            let close = Arc::new(conversation.close().await);
            if let Some((id, mut writes)) = closing_writes {
                while let Some(write) = writes.next().await {
                    record_write(&updates, id, write);
                }
            }
            updates.closed(close);
            drop(driver);
        }
        .boxed()
    }
}

enum Written {
    Decision(
        acp::PermissionToken,
        Result<acp::DecisionResult, acp::Error>,
    ),
    Cancel(Result<acp::Cancellation, acp::Error>),
}
type Writes = FuturesUnordered<BoxFuture<'static, Written>>;
fn record_write(updates: &Updates, id: TurnId, write: Written) {
    match write {
        Written::Decision(token, result) => updates.decision(id, token, result),
        Written::Cancel(result) => updates.cancelled(id, result),
    }
}
async fn drive_turn(
    turn: &mut agent::Turn<'_>,
    commands: &mut mpsc::UnboundedReceiver<BackendCommand>,
    updates: &Updates,
    id: TurnId,
) -> Option<Writes> {
    let mut writes = Writes::new();
    let mut outcome = None;
    loop {
        // Preserve write receipts before publishing completion, without waiting
        // for another peer response or blocking the separately owned event stream.
        if outcome.is_some() && writes.is_empty() {
            break;
        }
        futures::select_biased! {
            write = async { if writes.is_empty() { futures::future::pending().await } else { writes.next().await } }.fuse() => if let Some(write) = write { record_write(updates, id, write); },
            result = async { if outcome.is_none() { (&mut *turn).await } else { futures::future::pending().await } }.fuse() => outcome = Some(result),
            command = commands.next().fuse() => match command {
                Some(BackendCommand::Decide(request_turn, token, decision)) if request_turn == id => {
                    let pending = turn.decide(token, decision);
                    writes.push(async move { Written::Decision(token, match pending { Ok(p) => Ok(p.await), Err(e) => Err(e) }) }.boxed());
                }
                Some(BackendCommand::Cancel(request_turn)) if request_turn == id => {
                    if updates.snapshot().active.as_ref().is_some_and(|a| !matches!(a.cancellation, CancelState::NotRequested)) { continue; }
                    let pending = turn.cancel();
                    updates.change(|s| if let Some(a) = &mut s.active { a.cancellation = CancelState::Sending; });
                    writes.push(async move { Written::Cancel(match pending { Ok(p) => Ok(p.await), Err(e) => Err(e) }) }.boxed());
                }
                Some(BackendCommand::Forget(id)) => updates.forget(id),
                Some(BackendCommand::Close) | None => return Some(writes),
                Some(BackendCommand::Turn(_)) => {} // the service owns exactly one pending draft
                Some(BackendCommand::Cancel(_) | BackendCommand::Decide(_, _, _)) => {}
            }
        }
    }
    if let Some(result) = outcome {
        updates.finish(id, result.map(Arc::new).map_err(TurnFailure::Start));
    }
    None
}
fn controls(snapshot: &mut ConversationSnapshot, id: TurnId) -> Option<&mut ActiveTurn> {
    if snapshot
        .active
        .as_ref()
        .is_some_and(|active| active.id == id)
    {
        snapshot.active.as_mut()
    } else {
        snapshot
            .turns
            .iter_mut()
            .find(|turn| turn.id == id)
            .and_then(|turn| turn.controls.as_mut())
    }
}
fn local_error(kind: acp::ErrorKind) -> acp::Error {
    acp::Error {
        kind,
        message: None,
        cleanup: None,
    }
}
fn failed_open(updates: &Updates, error: agent::OpenError, root: &std::path::Path) {
    // Conversation never owned this empty reservation if validation failed.
    // remove_dir is non-recursive: never claim or remove foreign contents.
    let cleanup = if matches!(error.cleanup.workspace, agent::Step::NotNeeded) {
        Some(std::fs::remove_dir(root).map_err(|e| location(root, e)))
    } else {
        None
    };
    updates.change(|s| {
        s.empty_root_cleanup = cleanup;
        s.stage = Stage::OpenFailed(Arc::new(OpenFailure::Agent(error)));
    });
}
fn location(path: &std::path::Path, error: impl std::fmt::Display) -> LocationError {
    LocationError {
        path: Some(path.into()),
        reason: error.to_string(),
    }
}
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
fn reserve(
    base: &Result<PathBuf, crate::settings::SettingsProblem>,
) -> Result<(PathBuf, PathBuf), LocationError> {
    let base = base.as_ref().map_err(|e| LocationError {
        path: None,
        reason: e.to_string(),
    })?;
    if !base.is_absolute() {
        return Err(location(base, "Local AppData 절대 경로가 아님"));
    }
    let metadata = std::fs::metadata(base).map_err(|e| location(base, e))?;
    if !metadata.is_dir() {
        return Err(location(base, "Local AppData가 폴더가 아님"));
    }
    let parent = base.join("hbstudio").join("conversations");
    std::fs::create_dir_all(&parent).map_err(|e| location(&parent, e))?;
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| location(&parent, e))?
        .as_nanos();
    let sequence = NEXT_DIRECTORY
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| location(&parent, "대화 이름 번호 소진"))?;
    let name = format!("{ticks}-{sequence}");
    let root = parent.join(&name);
    std::fs::create_dir(&root).map_err(|e| location(&root, e))?;
    Ok((root, parent.join(format!("{name}.json"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_control_receipt_stays_with_its_completed_turn() {
        let (updates, _changes) = Updates::channel();
        updates.begin(TurnId(1));
        updates.finish(
            TurnId(1),
            Err(TurnFailure::Start(
                agent::TurnStartError::ConversationUnavailable,
            )),
        );
        updates.begin(TurnId(2));
        updates.cancelled(TurnId(1), Err(local_error(acp::ErrorKind::WrongPhase)));
        let snapshot = updates.snapshot();
        assert!(matches!(
            snapshot.active.as_ref().map(|a| &a.cancellation),
            Some(CancelState::NotRequested)
        ));
        assert!(
            matches!(snapshot.turns.front().and_then(|t| t.controls.as_ref()).map(|a| &a.cancellation), Some(CancelState::Written(Err(error))) if matches!(error.kind, acp::ErrorKind::WrongPhase))
        );
    }
}
