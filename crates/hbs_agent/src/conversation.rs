//! One ACP session and one workspace, driven by the caller without an executor.
use crate::filesystem::OwnedSnapshot;
use crate::{
    Attachment, AttachmentId, CleanupError, Collection, ExtraEntry, ExtraListing,
    KNOWLEDGE_SERVER_NAME, Resync, ResyncError, ResyncErrorKind, Workspace, WorkspaceError,
    WorkspaceErrorKind, acp,
};
use futures::{Future, FutureExt, future::BoxFuture};
use hbs_rpc::{Exit, RawValue};
use hbs_wire::knowledge::{Error as SnapshotError, Snapshot};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    pin::Pin,
    task::{Context, Poll},
};

/// All paths and isolation options are supplied by the caller. No discovery.
pub struct Open {
    pub launch: acp::Launch,
    pub knowledge_executable: PathBuf,
    pub snapshot_path: PathBuf,
    pub snapshot: Snapshot,
    pub meta: Option<Box<RawValue>>,
}

/// Contract 59 (6.1, 6.2): the operation server given in `session/new` after the knowledge
/// server, and the ticket this crate writes into the conversation folder for it. The caller
/// (`hbs_assist`) made the pipe and the ticket's bytes (`hbs_control_mcp::host`).
pub struct OpenControl {
    /// The absolute path of `hbs_control_mcp.exe` beside the installed engine.
    pub executable: PathBuf,
    /// `<conversation folder>\control\ticket.json`: a sibling folder of the copies and the
    /// knowledge snapshot, under the same conversation folder.
    pub ticket_path: PathBuf,
    /// The ticket file's bytes (`hbs_wire::operate::Ticket::encode`).
    pub ticket: Vec<u8>,
}

/// Why the operation server could not be given (`OpenFailure::Control`).
#[derive(Debug)]
pub enum ControlFailure {
    /// The opening with the operation server is not written yet (package A of the AIC-C plan).
    NotInThisStage,
    /// The server's executable is not an absolute path of an existing `.exe` file.
    Executable(WorkspaceError),
    /// The ticket could not be written beside the copies and the snapshot.
    Ticket(WorkspaceError),
}

/// Drive completion AND events, including during initialize/session/new.
pub struct Opening {
    pub abort: futures::channel::oneshot::Sender<()>,
    pub completion: BoxFuture<'static, Result<Conversation, OpenError>>,
    pub events: acp::Events,
}

#[derive(Clone, Debug)]
pub enum Step<T, E> {
    NotNeeded,
    Finished(Result<T, E>),
    /// No proof of process/IO reclamation: never delete a live session's root.
    ProcessNotReaped,
}

#[derive(Clone, Debug)]
pub struct CloseReport {
    pub workspace_path: PathBuf,
    pub snapshot_path: PathBuf,
    pub process: Step<Exit, acp::Error>,
    /// Rollback of a marker created by a failed empty-workspace preparation.
    /// The caller's original empty directory is retained in this case.
    pub preparation: Step<(), WorkspaceError>,
    pub workspace: Step<(), CleanupError>,
    pub snapshot: Step<(), WorkspaceError>,
}

#[derive(Debug)]
pub enum OpenFailure {
    Closed,
    ConfirmationRequired,
    KnowledgeExecutable(WorkspaceError),
    SnapshotEncoding(SnapshotError),
    Workspace(WorkspaceError),
    Snapshot(WorkspaceError),
    Acp(acp::Error),
    /// Contract 59: the operation server or its ticket.
    Control(ControlFailure),
}

#[derive(Debug)]
pub struct OpenError {
    pub cause: OpenFailure,
    pub cleanup: Box<CloseReport>,
}
impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "conversation unavailable: {:?}", self.cause)
    }
}
impl std::error::Error for OpenError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnStartError {
    TurnInProgress,
    NoPendingTurn,
    ConversationUnavailable,
}
impl std::fmt::Display for TurnStartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "conversation turn: {self:?}")
    }
}
impl std::error::Error for TurnStartError {}

#[derive(Clone, Debug)]
pub struct AttachedPath {
    pub id: AttachmentId,
    pub path: PathBuf,
}

/// A display group, in addition to the unmodified Collection. No agent authorship
/// is inferred from presence. An entry and its later error remain together.
#[derive(Clone, Debug)]
pub struct ExtraGroup {
    pub path: PathBuf,
    pub entries: Vec<ExtraEntry>,
    pub errors: Vec<WorkspaceError>,
    pub preparation_failure: Option<ResyncError>,
}

#[derive(Clone, Debug)]
pub struct TurnReport {
    pub workspace: PathBuf,
    pub attachments: Vec<AttachedPath>,
    pub preparation: Result<Resync, WorkspaceError>,
    /// None means preparation prevented the prompt from being sent.
    pub prompt: Option<Result<acp::TurnResult, acp::Error>>,
    /// None means this turn did not reach the collection phase.
    pub collection: Option<Result<Collection, WorkspaceError>>,
    pub extras: Vec<ExtraGroup>,
    pub cancelled: bool,
    pub usable: bool,
}

struct PendingTurn {
    report: TurnReport,
    response: Option<BoxFuture<'static, Result<acp::TurnResult, acp::Error>>>,
}

pub struct Conversation {
    client: acp::Client,
    workspace: Workspace,
    snapshot: OwnedSnapshot,
    snapshot_path: PathBuf,
    pub initialization: acp::Initialization,
    pub session: acp::SessionInfo,
    pending: Option<PendingTurn>,
    // Last failed preparation per path, until a successful replacement/removal.
    // Like Workspace's managed-name history this scales with caller attachments,
    // never with agent filesystem content or number of repeated failures.
    failed_preparations: BTreeMap<PathBuf, ResyncError>,
    reclaimed: Option<Result<Exit, acp::Error>>,
}

impl Conversation {
    pub async fn open(options: Open) -> Result<Opening, OpenError> {
        let root = options.launch.workspace.clone();
        let mut cleanup = empty_close(&root, &options.snapshot_path);
        let failure = |cause, cleanup| OpenError {
            cause,
            cleanup: Box::new(cleanup),
        };
        if options.launch.confirmation.is_none() {
            return Err(failure(OpenFailure::ConfirmationRequired, cleanup));
        }
        validate_executable(&options.knowledge_executable)
            .map_err(|e| failure(OpenFailure::KnowledgeExecutable(e), cleanup.clone()))?;
        let Some(snapshot_dir) = options.snapshot_path.parent().filter(|p| p.is_absolute()) else {
            return Err(failure(
                OpenFailure::Snapshot(WorkspaceError::new(
                    &options.snapshot_path,
                    WorkspaceErrorKind::InvalidRoot,
                )),
                cleanup,
            ));
        };
        if root.parent().is_none() || root == snapshot_dir || root.parent() != snapshot_dir.parent()
        {
            return Err(failure(
                OpenFailure::Snapshot(WorkspaceError::new(
                    &options.snapshot_path,
                    WorkspaceErrorKind::InvalidRoot,
                )),
                cleanup,
            ));
        }
        let args = vec![
            hbs_wire::knowledge::SNAPSHOT_ARG.into(),
            options.snapshot_path.as_os_str().to_owned(),
        ];
        let bytes = options
            .snapshot
            .encode()
            .map_err(|e| failure(OpenFailure::SnapshotEncoding(e), cleanup.clone()))?;
        let workspace = match Workspace::prepare_empty_for_conversation(&root) {
            Ok(workspace) => workspace,
            Err(error) => {
                if let Some(result) = error.cleanup {
                    cleanup.preparation = Step::Finished(result.map_err(|error| *error));
                }
                return Err(failure(OpenFailure::Workspace(error.cause), cleanup));
            }
        };
        let snapshot = match OwnedSnapshot::create(&options.snapshot_path, &root, &bytes) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                cleanup.workspace = Step::Finished(Workspace::cleanup(&root));
                cleanup.snapshot = match error.snapshot {
                    Some(snapshot) => Step::Finished((*snapshot).remove()),
                    None => Step::NotNeeded,
                };
                return Err(failure(OpenFailure::Snapshot(error.cause), cleanup));
            }
        };
        let (mut client, events) = match acp::Client::launch(options.launch).await {
            Ok(pair) => pair,
            Err(error) => {
                cleanup.workspace = Step::Finished(Workspace::cleanup(&root));
                cleanup.snapshot = Step::Finished(snapshot.remove());
                return Err(failure(OpenFailure::Acp(error), cleanup));
            }
        };
        let (abort, cancelled) = futures::channel::oneshot::channel();
        let completion = async move {
            let stop=async move {if cancelled.await.is_err(){futures::future::pending::<()>().await;}}.fuse();
            futures::pin_mut!(stop);
            // Keep the pending response guard alive until close has reaped the process.
            macro_rules! handshake {
                ($request:expr)=>{{
                    let mut pending=match $request {
                        Ok(response)=>response.fuse(),Err(error)=>return Err(startup_failure(client,workspace,snapshot,cleanup,error).await),
                    };
                    futures::select_biased!{
                        ()=stop=>{
                            let mut report=startup_failure(client,workspace,snapshot,cleanup,acp::Error::new(acp::ErrorKind::WrongPhase)).await;
                            report.cause=OpenFailure::Closed;return Err(report);
                        },
                        result=pending=>match result{Ok(value)=>value,Err(error)=>return Err(startup_failure(client,workspace,snapshot,cleanup,error).await)},
                    }
                }};
            }
            let initialization=handshake!(client.initialize());
            let session_options=acp::SessionOptions{
                mcp_servers:vec![acp::StdioMcpServer{name:KNOWLEDGE_SERVER_NAME.into(),command:options.knowledge_executable,args,env:vec![]}],
                meta:options.meta,
            };
            let session=handshake!(client.new_session(session_options));
            Ok(Self {
                client,
                workspace,
                snapshot,
                snapshot_path: options.snapshot_path,
                initialization,
                session,
                pending: None,
                failed_preparations: BTreeMap::new(),
                reclaimed: None,
            })
        }
        .boxed();
        Ok(Opening {
            abort,
            completion,
            events,
        })
    }

    /// Contract 59: opens like [`Conversation::open`] and gives the agent the operation server
    /// as the second MCP server of `session/new` (name `OPERATE_SERVER_NAME`, arguments
    /// `--ticket <ticket_path>`), after writing the ticket. Closing removes the ticket with the
    /// snapshot, only after the agent's process was reaped.
    pub async fn open_with_control(
        options: Open,
        _control: OpenControl,
    ) -> Result<Opening, OpenError> {
        Err(OpenError {
            cause: OpenFailure::Control(ControlFailure::NotInThisStage),
            cleanup: Box::new(empty_close(
                &options.launch.workspace,
                &options.snapshot_path,
            )),
        })
    }

    pub fn configuration(&self) -> Option<Vec<acp::ConfigOption>> {
        self.client.configuration()
    }
    pub async fn set_config(
        &mut self,
        id: &str,
        value: &str,
    ) -> Result<Option<Vec<acp::ConfigOption>>, acp::Error> {
        self.client.set_config(id, value).await
    }
    pub fn workspace(&self) -> &Path {
        self.workspace.root()
    }
    pub fn pid(&self) -> u32 {
        self.client.pid()
    }
    pub fn is_usable(&self) -> bool {
        self.client.is_usable()
    }

    pub fn turn(
        &mut self,
        attachments: Vec<Attachment>,
        blocks: &[Box<RawValue>],
    ) -> Result<Turn<'_>, TurnStartError> {
        if self.pending.is_some() {
            return Err(TurnStartError::TurnInProgress);
        }
        if !self.is_usable() {
            return Err(TurnStartError::ConversationUnavailable);
        }
        let paths = attachments
            .iter()
            .map(|a| AttachedPath {
                id: a.id,
                path: self.workspace.root().join(&a.name),
            })
            .collect();
        let preparation = self.workspace.resync(attachments);
        if let Ok(report) = &preparation {
            for item in &report.documents {
                let path = self.workspace.root().join(&item.name);
                self.forget_failure(&item.name);
                match &item.result {
                    Ok(()) => {}
                    Err(error) => {
                        self.failed_preparations.insert(path, error.clone());
                    }
                }
            }
            for item in &report.retired {
                if item.result.is_ok() {
                    self.forget_failure(&item.name);
                }
            }
        }
        let ready = preparation.as_ref().is_ok_and(prepared);
        let mut report = TurnReport {
            workspace: self.workspace.root().to_owned(),
            attachments: paths,
            preparation,
            prompt: None,
            collection: None,
            extras: vec![],
            cancelled: false,
            usable: self.is_usable(),
        };
        let response = if ready {
            match self.client.prompt(blocks) {
                Ok(response) => Some(response),
                Err(error) => {
                    report.prompt = Some(Err(error));
                    None
                }
            }
        } else {
            None
        };
        self.pending = Some(PendingTurn { report, response });
        Ok(Turn {
            conversation: self,
            completed: None,
        })
    }

    pub fn resume_turn(&mut self) -> Result<Turn<'_>, TurnStartError> {
        if self.pending.is_none() {
            return Err(TurnStartError::NoPendingTurn);
        }
        Ok(Turn {
            conversation: self,
            completed: None,
        })
    }

    fn forget_failure(&mut self, name: &str) {
        self.failed_preparations.retain(|path, _| {
            !path.file_name().is_some_and(|actual| {
                matches!(crate::filesystem::same_name(actual, name), Ok(true))
            })
        });
    }

    pub async fn close(self) -> CloseReport {
        let mut report = empty_close(self.workspace.root(), &self.snapshot_path);
        report.process = Step::Finished(match self.reclaimed {
            Some(result) => result,
            None => self.client.close().await,
        });
        if process_reaped(&report.process) {
            report.workspace = Step::Finished(Workspace::cleanup(self.workspace.root()));
            report.snapshot = Step::Finished(self.snapshot.remove());
        } else {
            report.workspace = Step::ProcessNotReaped;
            report.snapshot = Step::ProcessNotReaped;
        }
        report
    }
}

/// Exclusive borrow serializes resync/collect/cleanup. Dropping this handle does
/// not abandon the pending response: use resume_turn, or close the conversation.
pub struct Turn<'a> {
    conversation: &'a mut Conversation,
    completed: Option<TurnReport>,
}
impl Turn<'_> {
    pub fn decide(
        &mut self,
        token: acp::PermissionToken,
        decision: acp::Decision,
    ) -> Result<BoxFuture<'static, acp::DecisionResult>, acp::Error> {
        self.conversation.client.decide(token, decision)
    }
    pub fn cancel(&mut self) -> Result<BoxFuture<'static, acp::Cancellation>, acp::Error> {
        self.conversation.client.cancel()
    }
}
impl Future for Turn<'_> {
    type Output = Result<TurnReport, TurnStartError>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Some(report) = &this.completed {
            return Poll::Ready(Ok(report.clone()));
        }
        let conversation = &mut this.conversation;
        let Some(pending) = &mut conversation.pending else {
            return Poll::Ready(Err(TurnStartError::NoPendingTurn));
        };
        if let Some(response) = &mut pending.response {
            let result = match response.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(result) => result,
            };
            pending.report.cancelled = conversation.client.is_cancelled()
                || result
                    .as_ref()
                    .is_ok_and(|r| r.stop_reason == acp::StopReason::Cancelled);
            if let Err(error) = &result {
                conversation.reclaimed = reclaimed(error);
            }
            pending.report.prompt = Some(result);
            let collection = conversation.workspace.collect();
            if let Ok(collection) = &collection {
                pending.report.extras = group_extras(
                    conversation.workspace.root(),
                    &collection.extras,
                    &conversation.failed_preparations,
                );
            }
            pending.report.collection = Some(collection);
            pending.response = None;
        }
        pending.report.usable = conversation.client.is_usable();
        let Some(pending) = conversation.pending.take() else {
            return Poll::Ready(Err(TurnStartError::NoPendingTurn));
        };
        this.completed = Some(pending.report.clone());
        Poll::Ready(Ok(pending.report))
    }
}

fn prepared(report: &Resync) -> bool {
    report.documents.iter().all(|item| item.result.is_ok())
        && report.retired.iter().all(|item| match &item.result {
            Ok(()) => true,
            Err(error) => error.kind == ResyncErrorKind::Directory,
        })
}

fn group_extras(
    root: &Path,
    listing: &ExtraListing,
    failures: &BTreeMap<PathBuf, ResyncError>,
) -> Vec<ExtraGroup> {
    let mut groups = BTreeMap::new();
    for entry in &listing.entries {
        let path = root.join(&entry.relative_path);
        groups
            .entry(path.clone())
            .or_insert_with(|| ExtraGroup {
                path,
                entries: vec![],
                errors: vec![],
                preparation_failure: None,
            })
            .entries
            .push(entry.clone());
    }
    for error in &listing.errors {
        groups
            .entry(error.path.clone())
            .or_insert_with(|| ExtraGroup {
                path: error.path.clone(),
                entries: vec![],
                errors: vec![],
                preparation_failure: None,
            })
            .errors
            .push(error.clone());
    }
    for (path, group) in &mut groups {
        if path.parent() != Some(root) {
            continue;
        }
        for (failed_path, failure) in failures {
            let (Some(actual), Some(expected)) = (
                path.file_name(),
                failed_path.file_name().and_then(|n| n.to_str()),
            ) else {
                continue;
            };
            match crate::filesystem::same_name(actual, expected) {
                Ok(true) => {
                    group.preparation_failure = Some(failure.clone());
                    break;
                }
                Ok(false) => {}
                Err(error) => group.errors.push(WorkspaceError::io(path, error)),
            }
        }
    }
    groups.into_values().collect()
}

fn empty_close(root: &Path, snapshot: &Path) -> CloseReport {
    CloseReport {
        workspace_path: root.to_owned(),
        snapshot_path: snapshot.to_owned(),
        process: Step::NotNeeded,
        preparation: Step::NotNeeded,
        workspace: Step::NotNeeded,
        snapshot: Step::NotNeeded,
    }
}
fn reclaimed(error: &acp::Error) -> Option<Result<Exit, acp::Error>> {
    error.cleanup.as_ref().map(|result| match result {
        Ok(exit) => Ok(*exit),
        Err(error) => Err((**error).clone().into()),
    })
}
fn process_reaped(step: &Step<Exit, acp::Error>) -> bool {
    matches!(step, Step::Finished(Ok(_)))
}
async fn startup_failure(
    client: acp::Client,
    workspace: Workspace,
    snapshot: OwnedSnapshot,
    mut cleanup: CloseReport,
    error: acp::Error,
) -> OpenError {
    cleanup.process = Step::Finished(match reclaimed(&error) {
        Some(result) => result,
        None => client.close().await,
    });
    if process_reaped(&cleanup.process) {
        cleanup.workspace = Step::Finished(Workspace::cleanup(workspace.root()));
        cleanup.snapshot = Step::Finished(snapshot.remove());
    } else {
        cleanup.workspace = Step::ProcessNotReaped;
        cleanup.snapshot = Step::ProcessNotReaped;
    }
    OpenError {
        cause: OpenFailure::Acp(error),
        cleanup: Box::new(cleanup),
    }
}
fn validate_executable(path: &Path) -> Result<(), WorkspaceError> {
    if !path.is_absolute()
        || path.to_str().is_none()
        || path
            .extension()
            .is_none_or(|extension| !extension.eq_ignore_ascii_case("exe"))
    {
        return Err(WorkspaceError::new(path, WorkspaceErrorKind::InvalidRoot));
    }
    let meta = std::fs::metadata(path).map_err(|e| WorkspaceError::io(path, e))?;
    if !meta.is_file() {
        return Err(WorkspaceError::new(path, WorkspaceErrorKind::NotFile));
    }
    Ok(())
}

/// Construct one protocol content block from user text.
pub fn text_block(text: &str) -> Result<Box<RawValue>, String> {
    RawValue::from_string(hbs_wire::acp::prompt_text(text).to_string()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EntryKind, RetiredAttachment};

    #[test]
    fn only_directory_retirement_failure_can_proceed() {
        // Directory has no previous document bytes; every
        // other retirement failure blocks the prompt, preserving its cause.
        for kind in [
            ResyncErrorKind::Directory,
            ResyncErrorKind::Changed,
            ResyncErrorKind::Occupied,
            ResyncErrorKind::Other,
            ResyncErrorKind::Workspace(WorkspaceErrorKind::NotOwned),
            ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(
                std::io::Error::from(std::io::ErrorKind::PermissionDenied).into(),
            )),
        ] {
            let expected = kind == ResyncErrorKind::Directory;
            let report = Resync {
                documents: vec![],
                retired: vec![RetiredAttachment {
                    id: AttachmentId(1),
                    name: "old.csv".into(),
                    result: Err(ResyncError {
                        path: "old.csv".into(),
                        kind,
                    }),
                }],
            };
            assert_eq!(prepared(&report), expected, "{report:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn extras_preserve_entry_error_and_case_aliased_preparation_failure() {
        let root = Path::new(r"C:\fictional\workspace");
        let error = WorkspaceError::new(&root.join("Failed.csv"), WorkspaceErrorKind::Link);
        let listing = ExtraListing {
            entries: vec![ExtraEntry {
                relative_path: "Failed.csv".into(),
                kind: EntryKind::Directory,
                size: None,
            }],
            errors: vec![error.clone()],
            truncated: true,
        };
        let failure = ResyncError {
            path: root.join("failed.csv"),
            kind: ResyncErrorKind::Workspace(WorkspaceErrorKind::Io(
                std::io::Error::from(std::io::ErrorKind::WriteZero).into(),
            )),
        };
        let failures = BTreeMap::from([(failure.path.clone(), failure.clone())]);
        let original = listing.clone();
        let grouped = group_extras(root, &listing, &failures);
        // one path retains BOTH
        // observations, and the Studio write failure is not agent authorship.
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].entries, original.entries);
        assert_eq!(grouped[0].errors, vec![error]);
        assert_eq!(grouped[0].preparation_failure.as_ref(), Some(&failure));
        assert_eq!(listing, original);
    }
    #[test]
    fn cleanup_requires_positive_process_reclamation_even_when_exit_was_unsuccessful() {
        assert!(!process_reaped(&Step::NotNeeded));
        assert!(!process_reaped(&Step::ProcessNotReaped));
        assert!(!process_reaped(&Step::Finished(Err(acp::Error::new(
            acp::ErrorKind::WrongPhase
        )))));
        assert!(process_reaped(&Step::Finished(Ok(Exit { code: Some(7) }))));
    }
}
