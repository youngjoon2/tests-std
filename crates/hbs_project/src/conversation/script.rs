//! Process-free display fixture. All incoming messages use the ACP wire readers.
//! Simulated write receipts are not transport, policy, filesystem or agent evidence.
use super::*;
use futures::{FutureExt, StreamExt, channel::mpsc, future::BoxFuture};
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub struct OpeningScript {
    pub initialization: String,
    pub session: String,
}
pub enum ScriptStep {
    Event(String),
    Finish(String),
    Disconnect,
}
#[derive(Clone)]
pub struct ScriptControl(mpsc::UnboundedSender<ScriptStep>);
impl ScriptControl {
    pub fn push(&self, step: ScriptStep) -> Result<(), mpsc::TrySendError<ScriptStep>> {
        self.0.unbounded_send(step)
    }
}
pub struct ScriptBackend {
    opening: OpeningScript,
    steps: Mutex<Option<mpsc::UnboundedReceiver<ScriptStep>>>,
}
impl ScriptBackend {
    /// A script is single-use. Build another backend/service for another session.
    pub fn new(opening: OpeningScript) -> (Arc<Self>, ScriptControl) {
        let (send, receive) = mpsc::unbounded();
        (
            Arc::new(Self {
                opening,
                steps: Mutex::new(Some(receive)),
            }),
            ScriptControl(send),
        )
    }
}
impl ConversationBackend for ScriptBackend {
    fn run(
        &self,
        input: BackendOpen,
        mut commands: mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        _: gpui::BackgroundExecutor,
    ) -> BoxFuture<'static, ()> {
        let steps = self.steps.lock().unwrap_or_else(|e| e.into_inner()).take();
        let opening = self.opening.clone();
        async move {
            let Some(mut steps) = steps else {
                updates.change(|s| s.stage = Stage::OpenFailed(Arc::new(OpenFailure::Location(LocationError { path: None, reason: "script already consumed".into() }))));
                return;
            };
            let root = match input.local_app_data {
                Ok(path) => path.join("FAKE-script-workspace"),
                Err(error) => {
                    updates.change(|s| s.stage = Stage::OpenFailed(Arc::new(OpenFailure::Location(LocationError { path: None, reason: error.to_string() }))));
                    return;
                }
            };
            let close = Arc::new(agent::CloseReport {
                workspace_path: root.clone(), snapshot_path: root.join("FAKE-snapshot.json"),
                process: agent::Step::NotNeeded, preparation: agent::Step::NotNeeded,
                workspace: agent::Step::NotNeeded, snapshot: agent::Step::NotNeeded,
            });
            let opened = acp::ReplayDecoder::initialization(&opening.initialization).and_then(|initialization| {
                acp::ReplayDecoder::session(&opening.session).map(|session| (initialization, session))
            });
            let (initialization, session) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    updates.change(|s| s.stage = Stage::OpenFailed(Arc::new(OpenFailure::Agent(agent::OpenError { cause: agent::OpenFailure::Acp(error), cleanup: Box::new((*close).clone()) }))));
                    return;
                }
            };
            let mut decoder = acp::ReplayDecoder::new(session.id.clone());
            updates.change(|s| {
                s.stage = Stage::Open;
                s.opened = Some(Arc::new(OpenedConversation { workspace: root.clone(), snapshot_path: close.snapshot_path.clone(), initialization, session }));
            });
            loop {
                futures::select_biased! {
                    command = commands.next().fuse() => match command {
                        Some(BackendCommand::Turn(request)) => updates.begin_turn(&request),
                        Some(BackendCommand::Decide(id, token, decision)) => decide(&updates, id, token, decision),
                        Some(BackendCommand::Cancel(id)) => cancel(&updates, id),
                        Some(BackendCommand::Forget(id)) => updates.forget(id),
                        Some(BackendCommand::Close) | None => { updates.closed(close); break; }
                    },
                    step = steps.next().fuse() => match step {
                        Some(ScriptStep::Event(json)) => match decoder.event(&json) {
                            Ok(event) => updates.event(event),
                            Err(error) => updates.event(acp::Event::Transport(rpc::Event::Fault(error))),
                        },
                        Some(ScriptStep::Finish(json)) => finish(&updates, &root, acp::ReplayDecoder::turn(&json), true),
                        Some(ScriptStep::Disconnect) => {
                            updates.event(acp::Event::Transport(rpc::Event::Ended(rpc::EndReason::StdoutClosed)));
                            finish(&updates, &root, Err(acp::Error { kind: acp::ErrorKind::NoResponse(Box::new(rpc::EndReason::StdoutClosed)), message: None, cleanup: None }), false);
                        }
                        None => { updates.closed(close); break; }
                    }
                }
            }
        }.boxed()
    }
}
fn finish(
    updates: &Updates,
    root: &std::path::Path,
    prompt: Result<acp::TurnResult, acp::Error>,
    usable: bool,
) {
    if let Some(active) = updates.snapshot().active {
        let cancelled = active.cancellation.requested()
            || prompt
                .as_ref()
                .is_ok_and(|r| r.stop_reason == acp::StopReason::Cancelled);
        updates.finish(
            active.id,
            Ok(Arc::new(agent::TurnReport {
                workspace: root.into(),
                attachments: vec![],
                preparation: Ok(Resync {
                    documents: vec![],
                    retired: vec![],
                }),
                prompt: Some(prompt),
                collection: None,
                extras: vec![],
                cancelled,
                usable,
            })),
        );
    }
}
fn cancel(updates: &Updates, id: TurnId) {
    if let Some(active) = updates.snapshot().active.filter(|a| a.id == id) {
        if !matches!(active.cancellation, CancelState::NotRequested) {
            return;
        }
        updates.cancelled(
            id,
            Ok(acp::Cancellation {
                notification: Ok(()),
                permissions: active
                    .pending_permissions
                    .iter()
                    .map(|p| acp::PermissionReply {
                        token: p.token,
                        outcome: acp::PermissionOutcome::Cancelled,
                        written: Ok(()),
                    })
                    .collect(),
            }),
        );
    }
}
fn decide(updates: &Updates, id: TurnId, token: acp::PermissionToken, decision: acp::Decision) {
    let active = updates.snapshot().active.filter(|a| a.id == id);
    let permission = active
        .as_ref()
        .and_then(|a| a.pending_permissions.iter().find(|p| p.token == token));
    let Some(permission) = permission else {
        return;
    };
    let option = match decision {
        acp::Decision::Select(id) => permission.options.iter().find(|o| {
            o.id == id
                && matches!(
                    o.kind,
                    acp::OptionKind::AllowOnce | acp::OptionKind::RejectOnce
                )
        }),
        acp::Decision::Reject => permission
            .options
            .iter()
            .find(|o| o.kind == acp::OptionKind::RejectOnce),
    };
    if let Some(option) = option {
        updates.decision(
            id,
            token,
            Ok(acp::DecisionResult::Replied(acp::PermissionReply {
                token,
                outcome: acp::PermissionOutcome::Selected(option.id.clone()),
                written: Ok(()),
            })),
        );
    } else {
        cancel(updates, id);
        if let Some(active) = updates.snapshot().active
            && let CancelState::Written(Ok(cancel)) = active.cancellation
        {
            updates.decision(id, token, Ok(acp::DecisionResult::NoRejectOption(cancel)));
        }
    }
}
