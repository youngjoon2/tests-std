//! Authoring sources and their optional generated plans. CSV document services stay separate.
use crate::revision::{DocumentId, EditorId, Freshness, RevisionStamp};
use crate::{Detection, DiskSnapshot, FileError, SaveError, Saved};
use hbs_doc::{Document, GeneratedDocumentError};
use hbs_script::{GeneratedCsv, LineId};
use std::{
    ops::Range,
    path::{Path, PathBuf},
    sync::Arc,
};

mod import;
mod io;
mod locations;
mod service;
pub use locations::{SourceLocation, SourceLocationError};
mod warnings;
pub use warnings::{UncheckedWait, WaitWarning, WaitWarnings};
mod slot_edits;
pub use import::{ImportChange, ImportError, ImportPreview, ImportResult};
pub(crate) use import::{apply_import, prepare_import};
pub(crate) use service::Worker;
pub use service::{
    AuthoringCommand, AuthoringEvent, AuthoringOperation, AuthoringReceipt, AuthoringResult,
    AuthoringSlotPreviewState, OpenAuthoring,
};
pub use slot_edits::{AuthoringSlotPreview, PreviewSourceLine, SourceLineChange};

/// Unlike RevisionStamp, this exists even before any CSV has ever been generated.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceStamp {
    document: DocumentId,
    editor: EditorId,
    revision: hbs_script::Revision,
}

impl SourceStamp {
    pub fn document_id(&self) -> &DocumentId {
        &self.document
    }
    pub fn editor_id(&self) -> &EditorId {
        &self.editor
    }
    pub fn revision(&self) -> hbs_script::Revision {
        self.revision
    }
    pub fn freshness(&self, current: &Self) -> Freshness {
        if self == current {
            Freshness::Current
        } else {
            Freshness::Stale
        }
    }
    fn plan_stamp(&self, revision: hbs_doc::Revision) -> RevisionStamp {
        RevisionStamp::new(self.document.clone(), self.editor.clone(), revision)
            .with_source_revision(self.revision)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    Diagnostics(hbs_script::GenerateError),
    MissingSourceLine(usize),
    Generated(GeneratedDocumentError),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Diagnostics(error) => write!(
                f,
                "형식 오류 {}개로 CSV를 만들 수 없음: {error:?}",
                error.diagnostics.len()
            ),
            other => write!(f, "생성 문서 대응 오류: {other:?}"),
        }
    }
}
impl std::error::Error for PlanError {}

#[derive(Clone, Debug)]
pub struct GeneratedPlan {
    pub stamp: RevisionStamp,
    pub document: Arc<Document>,
    pub csv: Arc<GeneratedCsv>,
    /// Entry i is the source LineId for CSV physical line i+1; only header is None.
    pub source_lines: Arc<[Option<LineId>]>,
}

pub type PlanState = Result<Arc<GeneratedPlan>, Arc<PlanError>>;

#[derive(Clone, Debug)]
pub struct AuthoringSnapshot {
    pub stamp: SourceStamp,
    pub source: Arc<hbs_script::Document>,
    pub plan: PlanState,
    /// These two snapshots refer to the same last successfully saved source.
    pub saved_source: Arc<hbs_script::Document>,
    pub saved_plan: PlanState,
    pub disk: Arc<DiskSnapshot>,
    pub artifact: Arc<ArtifactObservation>,
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub saving: bool,
}

#[derive(Clone, Debug)]
pub enum AuthoringError {
    Closed,
    File(FileError),
    Edit(hbs_script::EditError),
    Plan(Arc<PlanError>),
    Stale {
        requested: SourceStamp,
        current: SourceStamp,
    },
    SaveInProgress,
    GeneratedCsvNotEditable,
    NotAuthoringPath(PathBuf),
}

impl std::fmt::Display for AuthoringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "authoring: {self:?}")
    }
}
impl std::error::Error for AuthoringError {}

/// Exact byte ranges and 1-based, half-open physical-line ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteRange {
    pub lines: Range<usize>,
    pub bytes: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteChange {
    pub part: hbs_doc::ChangePart,
    pub before: ByteRange,
    pub after: ByteRange,
}

/// Line comparison accepts even non-UTF-8 disk CSV. Missing is distinct from an empty file.
/// Keeps equal prefix/suffix lines; the intervening range is one exact replacement.
#[derive(Clone, Debug)]
pub struct ByteDiff {
    before: Option<Arc<[u8]>>,
    after: Arc<[u8]>,
    changes: Vec<ByteChange>,
}

impl ByteDiff {
    pub fn before(&self) -> Option<&[u8]> {
        self.before.as_deref()
    }
    pub fn after(&self) -> &[u8] {
        &self.after
    }
    pub fn changes(&self) -> &[ByteChange] {
        &self.changes
    }

    fn new(before: Option<Arc<[u8]>>, after: Arc<[u8]>) -> Self {
        let old = before.as_deref().unwrap_or(&[]);
        let a = physical_lines(old);
        let b = physical_lines(&after);
        let mut prefix = 0;
        while prefix < a.len()
            && prefix < b.len()
            && old[a[prefix].clone()] == after[b[prefix].clone()]
        {
            prefix += 1;
        }
        let mut end_a = a.len();
        let mut end_b = b.len();
        while end_a > prefix
            && end_b > prefix
            && old[a[end_a - 1].clone()] == after[b[end_b - 1].clone()]
        {
            end_a -= 1;
            end_b -= 1;
        }
        let mut changes = Vec::new();
        if bom_len(old) != bom_len(&after) {
            changes.push(ByteChange {
                part: hbs_doc::ChangePart::Bom,
                before: ByteRange {
                    lines: 1..1,
                    bytes: 0..bom_len(old),
                },
                after: ByteRange {
                    lines: 1..1,
                    bytes: 0..bom_len(&after),
                },
            });
        }
        if prefix != end_a || prefix != end_b {
            changes.push(ByteChange {
                part: hbs_doc::ChangePart::Lines,
                before: byte_range(&a, old.len(), prefix..end_a),
                after: byte_range(&b, after.len(), prefix..end_b),
            });
        }
        Self {
            before,
            after,
            changes,
        }
    }
}

fn physical_lines(bytes: &[u8]) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = bom_len(bytes);
    let mut offset = start;
    while offset < bytes.len() {
        let byte = bytes[offset];
        offset += 1;
        if byte == b'\r' && bytes.get(offset) == Some(&b'\n') {
            offset += 1;
        }
        if byte == b'\n' || byte == b'\r' {
            lines.push(start..offset);
            start = offset;
        }
    }
    if start < bytes.len() {
        lines.push(start..bytes.len());
    }
    lines
}

fn bom_len(bytes: &[u8]) -> usize {
    if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        3
    } else {
        0
    }
}

fn byte_range(lines: &[Range<usize>], size: usize, range: Range<usize>) -> ByteRange {
    let start = lines.get(range.start).map_or(size, |line| line.start);
    let end = lines.get(range.end).map_or(size, |line| line.start);
    ByteRange {
        lines: range.start + 1..range.end + 1,
        bytes: start..end,
    }
}

#[derive(Clone, Debug)]
pub enum ArtifactUnavailable {
    Source(Detection),
    Baseline(Arc<PlanError>),
    Csv(FileError),
}

#[derive(Clone, Debug)]
pub enum ArtifactState {
    Matches,
    Differs(Arc<ByteDiff>),
    Missing,
    Unavailable(ArtifactUnavailable),
}

#[derive(Clone, Debug)]
pub struct ArtifactObservation {
    pub path: PathBuf,
    pub source: Detection,
    pub disk: Result<Arc<DiskSnapshot>, FileError>,
    pub state: ArtifactState,
}

#[derive(Clone, Debug)]
pub enum CsvSkip {
    SourceSaveFailed,
    Plan(Arc<PlanError>),
    Artifact(ArtifactState),
}

#[derive(Clone, Debug)]
pub enum CsvSave {
    Written(Result<Saved, SaveError>),
    Skipped(CsvSkip),
}

#[derive(Clone, Debug)]
pub struct SourceSaveResult {
    pub source: Result<Saved, SaveError>,
    pub csv: CsvSave,
    pub artifact: Arc<ArtifactObservation>,
}

#[derive(Clone, Debug)]
pub struct GenerationPreview {
    stamp: SourceStamp,
    disk: Arc<DiskSnapshot>,
    diff: ByteDiff,
}

impl GenerationPreview {
    pub fn stamp(&self) -> &SourceStamp {
        &self.stamp
    }
    pub fn disk(&self) -> &DiskSnapshot {
        &self.disk
    }
    pub fn diff(&self) -> &ByteDiff {
        &self.diff
    }
}

pub(crate) fn is_authoring(path: &Path) -> bool {
    hbs_script::generated_csv_path(path).is_ok()
}

#[cfg(test)]
mod tests;
