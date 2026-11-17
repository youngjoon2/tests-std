use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_doc::{DiffApplyError, Document, DocumentDiff, EditOutcome, Editor, Revision};

use crate::filesystem;
use crate::unknown::{UnknownMarker, UnknownReason, collect_unknown};

// ST-3: cap raw result buffers before parsing/diff allocation on a memory-constrained PC.
// This is a Studio collection budget, not a TC/hilbench format limit.
pub const MAX_RESULT_BYTES: u64 = 1024 * 1024;
// ST-3: inventory is an explanatory preview, not an unbounded filesystem index.
pub const MAX_EXTRA_ENTRIES: usize = 256;
pub const MAX_EXTRA_DEPTH: usize = 32;
// ST-3: enough raw evidence for an encoding error without retaining the whole bad file.
pub const INVALID_UTF8_EXCERPT_BYTES: usize = 64;
pub const WORKSPACE_MARKER: &str = "hbstudio-workspace-v1.marker";

/// Caller-assigned identity of one open document. Not a path or a Revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttachmentId(pub u64);

#[derive(Clone, Debug)]
pub struct Attachment {
    pub id: AttachmentId,
    pub name: String,
    pub document: Arc<Document>,
    pub revision: Revision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoFailure {
    pub kind: io::ErrorKind,
    pub raw_os_error: Option<i32>,
    pub message: String,
}

impl From<io::Error> for IoFailure {
    fn from(error: io::Error) -> Self {
        Self {
            kind: error.kind(),
            raw_os_error: error.raw_os_error(),
            message: error.to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceErrorKind {
    InvalidRoot,
    InvalidName,
    DuplicateName,
    DuplicateDocument(AttachmentId),
    NotEmpty,
    Link,
    NotDirectory,
    NotFile,
    NotOwned,
    /// The verified root was closed with delete-on-close, but a root still exists.
    /// Windows does not return a deletion status from File::drop; no cause is invented.
    CleanupIncomplete,
    Io(IoFailure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceError {
    pub path: PathBuf,
    pub kind: WorkspaceErrorKind,
}

impl WorkspaceError {
    pub(crate) fn new(path: &Path, kind: WorkspaceErrorKind) -> Self {
        Self {
            path: path.to_owned(),
            kind,
        }
    }

    pub(crate) fn io(path: &Path, error: io::Error) -> Self {
        Self::new(path, WorkspaceErrorKind::Io(error.into()))
    }
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "workspace {}: {:?}", self.path.display(), self.kind)
    }
}
impl std::error::Error for WorkspaceError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale,
}

#[derive(Clone, Debug)]
pub struct Proposal {
    id: AttachmentId,
    base_revision: Revision,
    diff: DocumentDiff,
    unknown_markers: Vec<UnknownMarker>,
}

impl Proposal {
    pub(crate) fn new(
        id: AttachmentId,
        base_revision: Revision,
        base: &Document,
        target: &Document,
    ) -> Self {
        let diff = base.diff(target);
        let unknown_markers = collect_unknown(&diff, target);
        Self {
            id,
            base_revision,
            diff,
            unknown_markers,
        }
    }

    pub fn id(&self) -> AttachmentId {
        self.id
    }
    pub fn base_revision(&self) -> Revision {
        self.base_revision
    }
    pub fn diff(&self) -> &DocumentDiff {
        &self.diff
    }
    /// Cached markers in change/target-source order, including malformed notation.
    pub fn unknown_markers(&self) -> &[UnknownMarker] {
        &self.unknown_markers
    }
    /// Pass a marker from this proposal. Malformed notation has no reason text.
    pub fn unknown_reason(&self, marker: &UnknownMarker) -> Option<&str> {
        match marker.reason {
            UnknownReason::Text(span) => self.diff.target_source().get(span.start..span.end),
            UnknownReason::Malformed => None,
        }
    }
    pub fn freshness(&self, current: Revision) -> Freshness {
        if self.base_revision == current {
            Freshness::Current
        } else {
            Freshness::Stale
        }
    }

    /// Caller must supply the Editor belonging to `id()`. Revision is editor-local.
    /// No filesystem access; a collected proposal survives workspace cleanup.
    pub fn apply(
        &self,
        editor: &mut Editor,
        selected: &[usize],
    ) -> Result<EditOutcome, ApplyError> {
        if self.freshness(editor.revision()) == Freshness::Stale {
            return Err(ApplyError::Stale {
                base: self.base_revision,
                current: editor.revision(),
            });
        }
        let mut selection = selected.to_vec();
        selection.sort_unstable();
        let mut changes = Vec::new();
        for marker in &self.unknown_markers {
            let index = marker.change_index;
            if changes.last() != Some(&index) && selection.binary_search(&index).is_ok() {
                changes.push(index);
            }
        }
        if !changes.is_empty() {
            // T062 decision 3: reject the complete selection before any Editor
            // mutation. The diff remains an unchanged review-only projection.
            return Err(ApplyError::Unconfirmed { changes });
        }
        editor
            .apply_diff(&self.diff, selected)
            .map_err(ApplyError::Diff)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyError {
    Stale {
        base: Revision,
        current: Revision,
    },
    /// All selected changes containing markers, in ascending order without duplicates.
    Unconfirmed {
        changes: Vec<usize>,
    },
    Diff(DiffApplyError),
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "proposal rejected: {self:?}")
    }
}
impl std::error::Error for ApplyError {}

#[derive(Clone, Debug)]
pub enum DocumentResult {
    Unchanged,
    Proposal(Proposal),
    InvalidUtf8 { size: u64, excerpt: Vec<u8> },
    Missing,
    TooLarge { size: u64, limit: u64 },
    Unreadable(WorkspaceError),
}

#[derive(Clone, Debug)]
pub struct CollectedDocument {
    pub id: AttachmentId,
    pub name: String,
    pub base_revision: Revision,
    pub result: DocumentResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Link,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraEntry {
    pub relative_path: PathBuf,
    pub kind: EntryKind,
    /// Only regular files have a byte length. Directory/link size is not content size.
    pub size: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtraListing {
    pub entries: Vec<ExtraEntry>,
    /// Entry/depth budget exceeded. This is not a complete list.
    pub truncated: bool,
    pub errors: Vec<WorkspaceError>,
}

#[derive(Clone, Debug)]
pub struct Collection {
    pub documents: Vec<CollectedDocument>,
    pub extras: ExtraListing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupError {
    pub cause: WorkspaceError,
    /// The root still exists (or could not be inspected); never silently retried.
    pub remaining_root: PathBuf,
    pub remaining: Box<ExtraListing>,
}

impl fmt::Display for CleanupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.cause.fmt(f)
    }
}
impl std::error::Error for CleanupError {}

#[derive(Debug)]
pub struct Workspace {
    root: PathBuf,
    attachments: Vec<Attachment>,
    // Names written by this Workspace and not yet successfully retired. Failed
    // resyncs retain ownership, but never retain a collectable baseline.
    managed: Vec<ManagedAttachment>,
}

#[derive(Debug)]
pub(crate) struct EmptyPreparationError {
    pub cause: WorkspaceError,
    /// No cleanup is attempted unless this call successfully created the marker.
    pub cleanup: Option<Result<(), Box<WorkspaceError>>>,
}

impl From<WorkspaceError> for EmptyPreparationError {
    fn from(cause: WorkspaceError) -> Self {
        Self {
            cause,
            cleanup: None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ManagedAttachment {
    pub id: AttachmentId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResyncErrorKind {
    Directory,
    Occupied,
    Changed,
    Other,
    Workspace(WorkspaceErrorKind),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResyncError {
    pub path: PathBuf,
    pub kind: ResyncErrorKind,
}

impl From<WorkspaceError> for ResyncError {
    fn from(error: WorkspaceError) -> Self {
        Self {
            path: error.path,
            kind: ResyncErrorKind::Workspace(error.kind),
        }
    }
}

impl fmt::Display for ResyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "resync {}: {:?}", self.path.display(), self.kind)
    }
}
impl std::error::Error for ResyncError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResyncedDocument {
    pub id: AttachmentId,
    pub name: String,
    pub base_revision: Revision,
    pub result: Result<(), ResyncError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetiredAttachment {
    pub id: AttachmentId,
    pub name: String,
    /// Ok also covers an already absent name.
    pub result: Result<(), ResyncError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resync {
    pub documents: Vec<ResyncedDocument>,
    pub retired: Vec<RetiredAttachment>,
}

impl Workspace {
    pub(crate) fn prepare_empty_for_conversation(
        root: &Path,
    ) -> Result<Self, EmptyPreparationError> {
        filesystem::prepare_empty_for_conversation(root)?;
        Ok(Self {
            root: root.to_owned(),
            attachments: Vec::new(),
            managed: Vec::new(),
        })
    }

    /// Root must already exist and be empty. All input validation precedes writes.
    /// An IO failure may leave a marked, partial workspace; call cleanup explicitly.
    pub fn prepare(root: &Path, attachments: Vec<Attachment>) -> Result<Self, WorkspaceError> {
        filesystem::prepare(root, &attachments)?;
        Ok(Self {
            root: root.to_owned(),
            managed: attachments
                .iter()
                .map(|a| ManagedAttachment {
                    id: a.id,
                    name: a.name.clone(),
                })
                .collect(),
            attachments,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Replaces only attached names, keeping the session's root and marker alive.
    /// Validation/ownership errors leave this value and the disk untouched. After
    /// per-name work starts, only successful documents are collectable; failures
    /// remain explicit in the returned report. No automatic rollback or retry.
    pub fn resync(&mut self, attachments: Vec<Attachment>) -> Result<Resync, WorkspaceError> {
        let (report, managed) = filesystem::resync(&self.root, &self.managed, &attachments)?;
        self.attachments = attachments
            .into_iter()
            .zip(&report.documents)
            .filter_map(|(attachment, result)| result.result.is_ok().then_some(attachment))
            .collect();
        self.managed = managed;
        Ok(report)
    }

    /// Collects a turn's files even if the agent still writes. Never infers edits from ACP.
    pub fn collect(&self) -> Result<Collection, WorkspaceError> {
        let guard = filesystem::guard_owned(&self.root)?;
        let documents = self.attachments.iter().map(|attachment| {
            let path = self.root.join(&attachment.name);
            let result = match filesystem::read_result(&path) {
                Ok(filesystem::ReadResult::Bytes(bytes)) if bytes == attachment.document.as_bytes() => DocumentResult::Unchanged,
                Ok(filesystem::ReadResult::Bytes(bytes)) => match Document::parse(&bytes) {
                    Ok(target) => DocumentResult::Proposal(Proposal::new(
                        attachment.id,
                        attachment.revision,
                        &attachment.document,
                        &target,
                    )),
                    Err(_) => DocumentResult::InvalidUtf8 {
                        size: bytes.len() as u64,
                        excerpt: bytes.into_iter().take(INVALID_UTF8_EXCERPT_BYTES).collect(),
                    },
                },
                Ok(filesystem::ReadResult::TooLarge(size)) => DocumentResult::TooLarge { size, limit: MAX_RESULT_BYTES },
                Err(error) if matches!(&error.kind, WorkspaceErrorKind::Io(cause) if cause.kind == io::ErrorKind::NotFound) => DocumentResult::Missing,
                Err(error) => DocumentResult::Unreadable(error),
            };
            CollectedDocument { id: attachment.id, name: attachment.name.clone(), base_revision: attachment.revision, result }
        }).collect();
        let excluded: Vec<_> = self
            .attachments
            .iter()
            .map(|a| a.name.as_str())
            .chain([WORKSPACE_MARKER])
            .collect();
        Ok(Collection {
            documents,
            extras: filesystem::inventory(&self.root, &guard, &excluded),
        })
    }

    /// May be called from a later process, without the original Workspace value.
    /// Checks the on-disk ownership marker before deleting anything.
    pub fn cleanup(root: &Path) -> Result<(), CleanupError> {
        filesystem::cleanup(root)
    }
}
