//! The analysis of open documents (contract 27 row b; S2-CG plan 4.2 "analysis", 4.3 items 18
//! to 24; `hbs_workspace.md` 27.31 to 27.34).
//!
//! `Analysis` schedules the pure functions of contracts 22, 23 and 25 on the background
//! executor for each open document and publishes the result keyed by what it was made from:
//! the revision, the registry generation, the workspace input generation and the context
//! generation (S2-CG plan G-11). It parses nothing itself and reorders nothing.

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, Entity, EventEmitter};
use hbs_catalog::{Generation, PackState};
use hbs_files::{ChainError, FileKind, TomlError};
use hbs_plan::Plan;
use hbs_schema::{Diagnostic, Digest, Name, TypeName};
use hbs_script::{FixRefusal, Script};
use hbs_text::{ByteRange, LineId, Patch, Revision};

use crate::completion::{CompletionList, CompletionRequest};
use crate::registry::{FileFindings, Registries};
use crate::{DocumentId, Documents, Project, TestKey, WorkspaceContext};

/// The most analyses that run on the background executor at one time, all documents together
/// ([출발점], S2-CG plan 4.2). gpui does not stop a running closure, so the bound is on what is
/// started.
pub const ANALYSES_RUNNING_MAX: usize = 2;

/// What one published analysis was made from (S2-CG plan G-11). The four counters are never
/// compared with each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnalysisKey {
    pub document: DocumentId,
    pub revision: Revision,
    /// The generation of the registry it bound against; `None`: it bound against none.
    pub registry: Option<Generation>,
    /// The workspace input generation (`Project::inputs`) when it read the files beside the
    /// document.
    pub inputs: u64,
    /// The generation of the workspace context (`ContextSnapshot::generation`).
    pub context: u64,
}

/// The values a published key is compared against: the current ones of the same document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Now {
    pub revision: Revision,
    pub registry: Option<Generation>,
    pub inputs: u64,
    pub context: u64,
}

/// Which check pass of design 6.10 (and CHK-1) a layer is: the text only, the registry, the
/// DUT profile and the bench. Not `hbs_schema::Layer`, which says what kind of rule made a
/// diagnostic (S2-CG plan 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckLayer {
    Text,
    Registry,
    Bench,
}

/// The three layers in the order of `DocumentAnalysis::layers` and of `freshness`.
pub const CHECK_LAYERS: [CheckLayer; 3] =
    [CheckLayer::Text, CheckLayer::Registry, CheckLayer::Bench];

impl CheckLayer {
    /// The place of this layer in [`CHECK_LAYERS`].
    pub const fn index(self) -> usize {
        match self {
            CheckLayer::Text => 0,
            CheckLayer::Registry => 1,
            CheckLayer::Bench => 2,
        }
    }
}

/// Why a profile the bench layer needs could not be used.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileProblem {
    /// Its chain could not be read (`hbs_files::read_profile_chain`).
    Chain(ChainError),
    /// Its layers or their resolution gave findings with an error (`hbs_bench::decode_dut_layer`,
    /// `resolve_profile`), each with the file it is about.
    Findings(Arc<[FileFindings]>),
}

/// Why a layer did not run. A consumer shows it as `쓸 수 없음(이유)` and never as "no
/// problems" (AGENTS 2.6).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerReason {
    /// The file's kind has no such layer (a TOML file has no bench layer, a file of no kind has
    /// none at all).
    NotThisKind,
    /// The document is no TOML tree (`DocumentAnalysis::not_toml`), so the decoder of its kind
    /// has nothing to read.
    NotToml,
    /// The first registry is still being loaded.
    RegistryLoading,
    /// The project file has a problem or could not be looked for (`ProjectFileState`): nothing
    /// is bound against the registry built without it.
    ProjectFile,
    /// The context names no DUT profile.
    NoDutProfile,
    /// The context's DUT profile could not be used.
    DutProfileNotLoaded(ProfileProblem),
    /// A profile a `duts` line names could not be found or used.
    ProfileNotLoaded { name: Name, problem: ProfileProblem },
    /// The layer is not in this stage yet: packages S2-G8 (registry supply) and S2-G11 (the
    /// registry and bench layers) write it; S2-G11 removes this variant (S2-CG plan G-1).
    NotInThisStage,
}

/// Whether a layer ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerState {
    /// It ran: its findings are in `DocumentAnalysis::findings` (none is a value).
    Done,
    /// It did not run: no finding of it is there.
    Unavailable(LayerReason),
}

/// Whether a derived value is about the current inputs (`ux.md` 3: `현재` / `낡음`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Freshness {
    Current,
    Stale,
}

/// The freshness of each layer of a value made from `of`, against `now`, in the order of
/// [`CHECK_LAYERS`] (S2-CG plan 4.3 item 19): the text layer is current when the revision is;
/// the registry layer also needs the registry generation and the input generation; the bench
/// layer also the context generation.
pub fn freshness(of: &AnalysisKey, now: &Now) -> [Freshness; 3] {
    let text = of.revision == now.revision;
    let registry = text && of.registry == now.registry && of.inputs == now.inputs;
    let bench = registry && of.context == now.context;
    [text, registry, bench].map(|current| {
        if current {
            Freshness::Current
        } else {
            Freshness::Stale
        }
    })
}

/// What a byte range of a TOML document is in its tree (`hbs_files::parse_toml`). The tree
/// gives no ranges of comments, so there is no comment class (S2-CG plan B-3 (a)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TomlTokenClass {
    /// A key whose value is a table or an array of tables (a header, a dotted or an inline
    /// table).
    TableKey,
    /// Any other key.
    Key,
    /// A string value.
    Text,
    Integer,
    Bool,
    /// A scalar of another kind (a float, a date), as the tree keeps it.
    Other,
}

/// What a byte range of a document is in its language. A class, never a colour (S2-CG plan
/// 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    /// Contract 22's class of a `.hbt` token.
    Script(hbs_script::TokenClass),
    Toml(TomlTokenClass),
}

/// One token: a byte range of the analysed revision and its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceToken {
    pub range: ByteRange,
    pub class: TokenClass,
}

/// What an outline entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineKind {
    /// Contract 22's kind of a `.hbt` entry.
    Script(hbs_script::OutlineKind),
    /// A table of a TOML document.
    Table,
}

/// One entry of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineEntry {
    pub kind: OutlineKind,
    /// The title contract 22 gives (a test, a titled step, a group), the key path of a table;
    /// `None` for an entry without one.
    pub title: Option<Arc<str>>,
    pub line: LineId,
    /// The content of that line in the analysed revision; entries ascend by it.
    pub range: ByteRange,
    /// How many entries hold this one.
    pub depth: u32,
    /// The name design 6.7 gives a test entry (its first `id`, else its title); `None` for the
    /// other entries.
    pub test: Option<TestKey>,
}

/// The fix of one finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixState {
    /// `hbs_script::quick_fix` gave these patches: one fix, against the analysed revision.
    Fix(Arc<[Patch]>),
    /// `quick_fix` answered `NoFix`.
    NoFix,
    /// `quick_fix` refused otherwise (`NotOfThisDocument`): an internal mismatch, shown as a
    /// notice and never as "no fix" (ER-4).
    Refused(FixRefusal),
    /// No fix function exists for this finding's layer in this stage (the registry and bench
    /// layers).
    NoFixFunction,
}

/// One diagnostic with the layer that found it and its fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub diagnostic: Diagnostic,
    pub layer: CheckLayer,
    pub fix: FixState,
}

/// A file read beside the document (S2-CG plan OD-34 (a)): the saved bytes on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisInput {
    pub path: Arc<Path>,
    pub digest: Digest,
}

/// A pack and the state the registry carries for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackNote {
    pub pack: TypeName,
    pub state: PackState,
}

/// One published analysis of one revision of one document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentAnalysis {
    pub key: AnalysisKey,
    /// `hbs_files::kind_of` of the document's path.
    pub kind: FileKind,
    /// The parse of a `.hbt` document; `None` for the other kinds.
    pub script: Option<Arc<Script>>,
    /// The parser's refusal of a TOML document; `None` for a document that is a TOML tree and
    /// for the other kinds.
    pub not_toml: Option<TomlError>,
    pub tokens: Arc<[SourceToken]>,
    pub outline: Arc<[OutlineEntry]>,
    /// The indentation unit of a `.hbt` document (`Script::indent_unit`).
    pub indent_unit: Option<usize>,
    /// The findings of the layers that ran: the text layer first, then the registry and the
    /// bench layer, each in its function's order.
    pub findings: Arc<[Finding]>,
    /// Indexed by [`CheckLayer::index`].
    pub layers: [LayerState; 3],
    /// The files read beside the document, each once.
    pub inputs: Arc<[AnalysisInput]>,
    /// The packs whose state is neither `Product` nor `Enabled` and whose declarations this
    /// document uses, in the registry's pack order.
    pub pack_notes: Arc<[PackNote]>,
    /// The plan of contract 25; only when all three layers are `Done`.
    pub plan: Option<Arc<Plan>>,
}

/// Why `Analysis::complete` asked for nothing.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisError {
    UnknownDocument,
    /// `base` is not the document's current revision.
    StaleBase {
        base: Revision,
        current: Revision,
    },
    /// Completion needs the registry layer's inputs; this one is why there are none.
    Unavailable(LayerReason),
    /// Completion is not in this stage yet (package S2-G8 removes this variant).
    NotInThisStage,
}

/// What the analysis service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisEvent {
    /// A new analysis of the document is published.
    Updated {
        id: DocumentId,
        analysis: Arc<DocumentAnalysis>,
    },
    /// Something the published analysis of the document depends on changed.
    Stale { id: DocumentId },
    /// The set of files beside the document that are open with unsaved edits changed.
    UnsavedInputs {
        id: DocumentId,
        paths: Arc<[Arc<Path>]>,
    },
    /// The answer to one `complete` request.
    Completions(Arc<CompletionList>),
}

/// The analysis service as a gpui entity (S2-CG plan G-10).
pub struct Analysis {
    _documents: Entity<Documents>,
    _project: Entity<Project>,
    _registries: Entity<Registries>,
    _context: Entity<WorkspaceContext>,
}

impl EventEmitter<AnalysisEvent> for Analysis {}

impl Analysis {
    /// The service over the open documents of `documents`, the folder of `project`, the
    /// registry of `registries` and the context of `context`, whose events it follows.
    ///
    /// Not in this stage yet: nothing is analysed (package S2-G8).
    pub fn new(
        documents: Entity<Documents>,
        project: Entity<Project>,
        registries: Entity<Registries>,
        context: Entity<WorkspaceContext>,
        _cx: &mut Context<Self>,
    ) -> Self {
        Analysis {
            _documents: documents,
            _project: project,
            _registries: registries,
            _context: context,
        }
    }

    /// The published analysis of `id`; `None`: not analysed yet (never "nothing found").
    ///
    /// Not in this stage yet: always `None` (package S2-G8).
    pub fn snapshot(&self, _id: DocumentId) -> Option<Arc<DocumentAnalysis>> {
        None
    }

    /// The values `freshness` compares the published key of `id` against; `None` while the
    /// service holds no state for `id` (not open, or nothing scheduled yet).
    ///
    /// Not in this stage yet: always `None` (package S2-G8).
    pub fn now(&self, _id: DocumentId) -> Option<Now> {
        None
    }

    /// The files of the published analysis of `id` that are open with unsaved edits.
    ///
    /// Not in this stage yet: no analysis is published, so there are none (package S2-G11).
    pub fn unsaved_inputs(&self, _id: DocumentId) -> Arc<[Arc<Path>]> {
        Arc::from([])
    }

    /// Asks for the completion at `offset` of revision `base` of `id`. The answer is one
    /// `AnalysisEvent::Completions` with the request.
    ///
    /// Not in this stage yet: `Err(AnalysisError::NotInThisStage)` and nothing changes
    /// (package S2-G8).
    pub fn complete(
        &mut self,
        _id: DocumentId,
        _base: Revision,
        _offset: usize,
        _cx: &mut Context<Self>,
    ) -> Result<CompletionRequest, AnalysisError> {
        Err(AnalysisError::NotInThisStage)
    }
}
