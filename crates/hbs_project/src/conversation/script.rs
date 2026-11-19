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
    /// Prepare the active turn's real attachments, edit only the fake workspace,
    /// then use Workspace::collect. Other finish steps remain memory-only.
    Collect {
        response: String,
        edits: Vec<ScriptEdit>,
    },
}
/// Explicit fake filesystem actions. Extra names are single path components;
/// files use create_new, and no action can address the ownership marker.
pub enum ScriptEdit {
    WriteAttachment {
        id: AttachmentId,
        bytes: Vec<u8>,
    },
    RemoveAttachment {
        id: AttachmentId,
    },
    /// Sparse length change permits the collection size-limit scene without a
    /// size-proportional allocation. Contents are deliberately unspecified.
    ResizeAttachment {
        id: AttachmentId,
        size: u64,
    },
    ExtraFile {
        name: String,
        bytes: Vec<u8>,
    },
    ExtraDirectory {
        name: String,
    },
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
            let mut request = None;
            let mut files = ScriptFiles::default();
            updates.change(|s| {
                s.stage = Stage::Open;
                s.opened = Some(Arc::new(OpenedConversation { workspace: root.clone(), snapshot_path: close.snapshot_path.clone(), initialization, session }));
            });
            loop {
                futures::select_biased! {
                    command = commands.next().fuse() => match command {
                        Some(BackendCommand::Turn(turn)) => { updates.begin_turn(&turn); request = Some(turn); },
                        Some(BackendCommand::Decide(id, token, decision)) => decide(&updates, id, token, decision),
                        Some(BackendCommand::Cancel(id)) => cancel(&updates, id),
                        Some(BackendCommand::Forget(id)) => updates.forget(id),
                        Some(BackendCommand::Close) | None => { updates.closed(files.close(close)); break; }
                    },
                    step = steps.next().fuse() => match step {
                        Some(ScriptStep::Event(json)) => match decoder.event(&json) {
                            Ok(event) => updates.event(event),
                            Err(error) => updates.event(acp::Event::Transport(rpc::Event::Fault(error))),
                        },
                        Some(ScriptStep::Finish(json)) => finish(&updates, &root, acp::ReplayDecoder::turn(&json), true),
                        Some(ScriptStep::Collect { response, edits }) => {
                            if let Some(turn) = request.take().filter(|turn| updates.snapshot().active.is_some_and(|active| active.id == turn.id)) {
                                files.collect(&updates, &root, turn, response, edits);
                            }
                        }
                        Some(ScriptStep::Disconnect) => {
                            updates.event(acp::Event::Transport(rpc::Event::Ended(rpc::EndReason::StdoutClosed)));
                            finish(&updates, &root, Err(acp::Error { kind: acp::ErrorKind::NoResponse(Box::new(rpc::EndReason::StdoutClosed)), message: None, cleanup: None }), false);
                        }
                        None => { updates.closed(files.close(close)); break; }
                    }
                }
            }
        }.boxed()
    }
}

#[derive(Default)]
struct ScriptFiles {
    workspace: Option<hbs_agent::Workspace>,
    created: bool,
    preparation_failures: BTreeMap<PathBuf, ResyncError>,
}
impl ScriptFiles {
    fn prepare(
        &mut self,
        root: &std::path::Path,
        attachments: Vec<Attachment>,
    ) -> Result<Resync, WorkspaceError> {
        if self.workspace.is_none() {
            // Exclusive creation: never adopt an existing fixture/session root.
            std::fs::create_dir(root).map_err(|error| script_io(root, error))?;
            self.created = true;
            self.workspace = Some(hbs_agent::Workspace::prepare(root, vec![])?);
        }
        match &mut self.workspace {
            Some(workspace) => workspace.resync(attachments),
            None => Err(WorkspaceError {
                path: root.into(),
                kind: WorkspaceErrorKind::NotOwned,
            }),
        }
    }
    fn collect(
        &mut self,
        updates: &Updates,
        root: &std::path::Path,
        turn: BackendTurn,
        response: String,
        edits: Vec<ScriptEdit>,
    ) {
        let mut preparation = self.prepare(root, turn.attachments.clone());
        if let Ok(resync) = &preparation {
            for (name, result) in resync
                .documents
                .iter()
                .map(|d| (&d.name, &d.result))
                .chain(resync.retired.iter().map(|d| (&d.name, &d.result)))
            {
                let path = root.join(name);
                match result {
                    Ok(()) => {
                        self.preparation_failures.remove(&path);
                    }
                    Err(error) => {
                        self.preparation_failures.insert(path, error.clone());
                    }
                }
            }
        }
        let ready = preparation.as_ref().is_ok_and(|r| {
            r.documents.iter().all(|d| d.result.is_ok())
                && r.retired.iter().all(|d| d.result.is_ok())
        });
        if ready {
            for edit in edits {
                if let Err(error) = script_edit(root, &turn.attachments, edit) {
                    preparation = Err(error);
                    break;
                }
            }
        }
        let ready = ready && preparation.is_ok();
        let prompt = ready.then(|| acp::ReplayDecoder::turn(&response));
        let collection = if ready {
            self.workspace.as_ref().map(hbs_agent::Workspace::collect)
        } else {
            None
        };
        let mut groups: BTreeMap<PathBuf, agent::ExtraGroup> = BTreeMap::new();
        if let Some(Ok(collection)) = &collection {
            for entry in &collection.extras.entries {
                let path = root.join(&entry.relative_path);
                groups
                    .entry(path.clone())
                    .or_insert_with(|| self.group(path))
                    .entries
                    .push(entry.clone());
            }
            for error in &collection.extras.errors {
                groups
                    .entry(error.path.clone())
                    .or_insert_with(|| self.group(error.path.clone()))
                    .errors
                    .push(error.clone());
            }
        }
        let cancelled = updates
            .snapshot()
            .active
            .is_some_and(|active| active.cancellation.requested())
            || prompt.as_ref().is_some_and(|p| {
                p.as_ref()
                    .is_ok_and(|r| r.stop_reason == acp::StopReason::Cancelled)
            });
        updates.finish(
            turn.id,
            Ok(Arc::new(agent::TurnReport {
                workspace: root.into(),
                attachments: turn
                    .attachments
                    .iter()
                    .map(|a| agent::AttachedPath {
                        id: a.id,
                        path: root.join(&a.name),
                    })
                    .collect(),
                preparation,
                prompt,
                collection,
                extras: groups.into_values().collect(),
                cancelled,
                usable: true,
            })),
        );
    }
    fn group(&self, path: PathBuf) -> agent::ExtraGroup {
        agent::ExtraGroup {
            preparation_failure: self.preparation_failures.get(&path).cloned(),
            path,
            entries: vec![],
            errors: vec![],
        }
    }
    fn close(self, close: Arc<agent::CloseReport>) -> Arc<agent::CloseReport> {
        if !self.created {
            return close;
        }
        let mut close = (*close).clone();
        close.workspace =
            agent::Step::Finished(hbs_agent::Workspace::cleanup(&close.workspace_path));
        Arc::new(close)
    }
}
fn script_io(path: &std::path::Path, error: std::io::Error) -> WorkspaceError {
    WorkspaceError {
        path: path.into(),
        kind: WorkspaceErrorKind::Io(error.into()),
    }
}
fn script_edit(
    root: &std::path::Path,
    attachments: &[Attachment],
    edit: ScriptEdit,
) -> Result<(), WorkspaceError> {
    use std::io::Write;
    let attachment_path = |id: AttachmentId| {
        attachments
            .iter()
            .find(|a| a.id == id)
            .map(|a| root.join(&a.name))
            .ok_or_else(|| {
                script_io(
                    root,
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("대본 변경 실패: 첨부 {} 없음", id.0),
                    ),
                )
            })
    };
    let extra_path = |name: &str| {
        // Single conservative Windows filename, no traversal, ADS, or aliases.
        let stem = name
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix)
                    .is_some_and(|tail| tail.len() == 1 && tail.as_bytes()[0].is_ascii_digit())
            });
        if name.is_empty()
            || name.ends_with(['.', ' '])
            || name
                .chars()
                .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
            || device
            || name.eq_ignore_ascii_case(hbs_agent::WORKSPACE_MARKER)
            || attachments
                .iter()
                .any(|a| a.name.eq_ignore_ascii_case(name))
        {
            Err(WorkspaceError {
                path: root.join(name),
                kind: WorkspaceErrorKind::InvalidName,
            })
        } else {
            Ok(root.join(name))
        }
    };
    match edit {
        ScriptEdit::WriteAttachment { id, bytes } => {
            let path = attachment_path(id)?;
            std::fs::write(&path, bytes).map_err(|error| script_io(&path, error))
        }
        ScriptEdit::RemoveAttachment { id } => {
            let path = attachment_path(id)?;
            std::fs::remove_file(&path).map_err(|error| script_io(&path, error))
        }
        ScriptEdit::ResizeAttachment { id, size } => {
            let path = attachment_path(id)?;
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .and_then(|f| f.set_len(size))
                .map_err(|error| script_io(&path, error))
        }
        ScriptEdit::ExtraFile { name, bytes } => {
            let path = extra_path(&name)?;
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .and_then(|mut f| f.write_all(&bytes))
                .map_err(|error| script_io(&path, error))
        }
        ScriptEdit::ExtraDirectory { name } => {
            let path = extra_path(&name)?;
            std::fs::create_dir(&path).map_err(|error| script_io(&path, error))
        }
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
