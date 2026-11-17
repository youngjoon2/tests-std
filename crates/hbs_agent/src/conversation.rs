//! One ACP session and one workspace, driven by the caller without an executor.
use crate::filesystem::OwnedSnapshot;
use crate::{
    Attachment, AttachmentId, AttachmentScope, CleanupError, Collection, ExtraEntry, ExtraListing,
    KNOWLEDGE_SERVER_NAME, PreparedPrompt, PromptError, Resync, ResyncError, ResyncErrorKind,
    Workspace, WorkspaceError, WorkspaceErrorKind, acp,
};
use futures::{Future, FutureExt, future::BoxFuture};
use hbs_knowledge_mcp::{Snapshot, SnapshotError, encode_snapshot, server_args};
use hbs_rpc::{Exit, RawValue};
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

/// Drive completion AND events, including during initialize/session/new.
pub struct Opening {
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
    ConfirmationRequired,
    KnowledgeExecutable(WorkspaceError),
    SnapshotEncoding(SnapshotError),
    SnapshotArguments(hbs_knowledge_mcp::LaunchArgsError),
    Workspace(WorkspaceError),
    Snapshot(WorkspaceError),
    Acp(acp::Error),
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

/// Prompt validation happens before workspace resync or ACP transmission.
#[derive(Debug)]
pub enum ContextTurnError {
    Prompt(PromptError),
    Start(TurnStartError),
}
impl std::fmt::Display for ContextTurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Prompt(error) => error.fmt(f),
            Self::Start(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for ContextTurnError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Prompt(error) => Some(error),
            Self::Start(error) => Some(error),
        }
    }
}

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
        let args = server_args(&options.snapshot_path)
            .map_err(|e| failure(OpenFailure::SnapshotArguments(e), cleanup.clone()))?;
        let bytes = encode_snapshot(&options.snapshot)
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
        let completion = async move {
            let initialization = match client.initialize() {
                Ok(pending) => pending.await,
                Err(error) => Err(error),
            };
            let initialization = match initialization {
                Ok(info) => info,
                Err(error) => {
                    return Err(startup_failure(client, workspace, snapshot, cleanup, error).await);
                }
            };
            let session_options = acp::SessionOptions {
                mcp_servers: vec![acp::StdioMcpServer {
                    name: KNOWLEDGE_SERVER_NAME.into(),
                    command: options.knowledge_executable,
                    args,
                    env: vec![],
                }],
                meta: options.meta,
            };
            let session = match client.new_session(session_options) {
                Ok(pending) => pending.await,
                Err(error) => Err(error),
            };
            let session = match session {
                Ok(info) => info,
                Err(error) => {
                    return Err(startup_failure(client, workspace, snapshot, cleanup, error).await);
                }
            };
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
        Ok(Opening { completion, events })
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

    /// Build this turn's context from the same snapshots passed to resync.
    /// T062 decisions 4–7: errors send no prompt and perform no workspace IO.
    pub fn turn_with_context(
        &mut self,
        attachments: Vec<Attachment>,
        scopes: &[AttachmentScope],
        message: &str,
    ) -> Result<Turn<'_>, ContextTurnError> {
        let prompt =
            PreparedPrompt::new(attachments, scopes, message).map_err(ContextTurnError::Prompt)?;
        let (attachments, blocks) = prompt.into_parts();
        self.turn(attachments, &blocks)
            .map_err(ContextTurnError::Start)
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
        report.workspace = if process_reaped(&report.process) {
            Step::Finished(Workspace::cleanup(self.workspace.root()))
        } else {
            Step::ProcessNotReaped
        };
        report.snapshot = Step::Finished(self.snapshot.remove());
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
    cleanup.workspace = if process_reaped(&cleanup.process) {
        Step::Finished(Workspace::cleanup(workspace.root()))
    } else {
        Step::ProcessNotReaped
    };
    cleanup.snapshot = Step::Finished(snapshot.remove());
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EntryKind, RetiredAttachment};

    #[test]
    fn only_directory_retirement_failure_can_proceed() {
        // T046 decision 10: Directory has no previous document bytes; every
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
        // T046 decision 13 / T033 r4 observation 1: one path retains BOTH
        // observations, and the Studio write failure is not agent authorship.
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].entries, original.entries);
        assert_eq!(grouped[0].errors, vec![error]);
        assert_eq!(grouped[0].preparation_failure.as_ref(), Some(&failure));
        assert_eq!(listing, original);
    }
}
