//! The analysis of open documents (contract 27 row b; S2-CG plan 4.2 "analysis", 4.3 items 18
//! to 24; `hbs_workspace.md` 27.31 to 27.34).
//!
//! `Analysis` schedules the pure functions of contracts 22, 23 and 25 on the background
//! executor for each open document and publishes the result keyed by what it was made from:
//! the revision, the registry generation, the workspace input generation and the context
//! generation (S2-CG plan G-11). It parses nothing itself and reorders nothing.
//!
//! Package S2-G8 wrote the text layer, the key, the schedule, the fixes and the completion
//! without a profile (27.39). Package S2-G11 wrote the registry and bench layers, the derived
//! plan, the files read beside a document with the ones open with unsaved edits, the packs a
//! document uses and the completion with the context's profile (27.40; `derived.rs`,
//! `beside.rs`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_catalog::{Generation, PackState};
use hbs_files::{
    ChainError, Excerpt, FileKind, FindProjectError, InputError, TomlError, kind_of, parse_toml,
};
use hbs_plan::Plan;
use hbs_schema::{Diagnostic, Digest, TypeName};
use hbs_script::{FixRefusal, Script};
use hbs_text::{ByteRange, LineId, Patch, Revision, TextDocument};

use crate::beside::{Beside, Read};
use crate::completion::{self, Ask, Asked, CompletionList, CompletionRequest};
use crate::declaration::{DeclarationAnswer, DeclarationRequest};
use crate::derived;
use crate::project_check::ProjectCheck;
use crate::registry::{
    FileFindings, ProjectFileProblem, ProjectFileState, Registries, RegistryEvent, RegistryReady,
    RegistryState,
};
use crate::schedule::Schedule;
use crate::text_layer::{Language, TextLayer, language};
use crate::{
    ContextEvent, ContextSnapshot, DocumentEvent, DocumentId, DocumentSnapshot, Documents, Project,
    ProjectEvent, ProjectState, TestKey, WorkspaceContext,
};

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
    /// The procedure file it names (`procedures`) could not be used, so the profile is not used
    /// without it (`hbs_workspace.md` 27.40 reading 4; package S2-CG decision 32 item 3).
    Procedures(ProcedureProblem),
}

/// Why the procedure file a profile names could not be used: the steps of `hbs_cli.md` 20.4 A6
/// before the parse, which takes any text (`hbs_files::resolve_sibling`, the read,
/// `hbs_text::TextDocument::parse`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcedureProblem {
    /// The path rule refused the text written (`InputError::PathForm`), or the file at the
    /// path it gave could not be read (`InputError::Read`) or is over its input limit
    /// (`InputError::Limit`, the value; package FU-LIM).
    Input(InputError),
    /// The bytes of the file at `path` are not UTF-8 from byte `valid_up_to` on; `excerpt` is
    /// the excerpt at that byte (`hbs_files::excerpt`).
    NotText {
        path: Arc<Path>,
        valid_up_to: usize,
        excerpt: Option<Box<Excerpt>>,
    },
    /// The path of the file is not Unicode and the file has an `import` line: its imports cannot
    /// be read (the reader of `hbs_plan::close_imports` names files by text), so the procedure
    /// file is not used without them (judgment D-22; the rule of a document, 27.42 item 2).
    NotUnicode { path: Arc<Path> },
}

/// What made the project file unusable, as the registry supply found it (`ProjectFileState`):
/// the cause `LayerReason::ProjectFile` carries (package FX-GEN-W; FX-UI1b request 2).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFileFault {
    /// The project folder could not be looked for (`ProjectFileState::SearchFailed`).
    Search(FindProjectError),
    /// `hbstudio.toml` at `path` is there and cannot be used (`ProjectFileState::Problem`).
    File {
        path: Arc<Path>,
        problem: ProjectFileProblem,
    },
}

impl ProjectFileFault {
    /// The fault of a project file state that makes nothing bind (27.30 item 3); `None` for a
    /// state documents bind with.
    pub(crate) fn of(state: &ProjectFileState) -> Option<ProjectFileFault> {
        match state {
            ProjectFileState::NoFolder | ProjectFileState::NotFound | ProjectFileState::Read(_) => {
                None
            }
            ProjectFileState::SearchFailed(error) => Some(ProjectFileFault::Search(error.clone())),
            ProjectFileState::Problem { path, problem } => Some(ProjectFileFault::File {
                path: Arc::clone(path),
                problem: problem.clone(),
            }),
        }
    }
}

/// Why a layer did not run. A consumer shows it as `쓸 수 없음(이유)` and never as "no
/// problems" (AGENTS 2.6).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerReason {
    /// The offered pack files conflict about the owner of a group.
    PackGroups(hbs_plan::ReachError),
    /// The file's kind has no such layer (a TOML file has no bench layer, a file of no kind has
    /// none at all).
    NotThisKind,
    /// The document is no TOML tree (`DocumentAnalysis::not_toml`), so the decoder of its kind
    /// has nothing to read.
    NotToml,
    /// The first registry is still being loaded.
    RegistryLoading,
    /// The project file has a problem or could not be looked for (`ProjectFileState`), for the
    /// cause it carries: nothing is bound against the registry built without it.
    ProjectFile(ProjectFileFault),
    /// The context names no DUT profile.
    NoDutProfile,
    /// The context's DUT profile could not be used. A profile a `duts` line names that cannot
    /// be found or used is no reason: the bench layer runs and says it on the name (judgment
    /// D-21).
    DutProfileNotLoaded(ProfileProblem),
    /// The document's path is not Unicode and it has an `import` line: its imports cannot be
    /// read (the reader of `hbs_plan::close_imports` names files by text), so the layers that
    /// bind it with them do not run (`hbs_workspace.md` 27.42 item 2; package S2-RF-G).
    PathNotUnicode,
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

impl OutlineKind {
    /// Source keyword of a setup or teardown section.
    pub fn lifecycle_keyword(&self) -> Option<&'static str> {
        match self {
            Self::Script(hbs_script::OutlineKind::Setup) => Some("setup"),
            Self::Script(hbs_script::OutlineKind::Teardown) => Some("teardown"),
            _ => None,
        }
    }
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
    /// The `unconverted-line` of a row line of a CSV draft (ADR 0056, package CSVD-G): its fix
    /// is to convert that line again, worked out only when asked ([`Analysis::reconvert`]),
    /// with the packs' maps of that moment. A `hold` line has none (it stays until a person
    /// removes it): its finding is `NoFixFunction`.
    ConvertAgain(LineId),
    /// An unresolved name whose kind has declared names (`ux.md` 4.9 「빠른 수정」, package
    /// UXR-FIN): its fix is `선언된 이름에서 고르기…`, the person's choice among the declared
    /// names of its kind (`Analysis::declaration` at the name), which replaces only these bytes
    /// of the name in one edit. The app never chooses the name.
    ChooseDeclared(ByteRange),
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
    /// The `unconverted` lines of a CSV draft (ADR 0056), in line order, as the text layer
    /// read them; empty for a document that holds none and for the other kinds (package
    /// CSVD-G).
    pub unconverted: Arc<[crate::UnconvertedLine]>,
    /// The plan of contract 25; only when all three layers are `Done`.
    pub plan: Option<Arc<Plan>>,
    /// The static card/timeline projection of this key (contract 27 part 4).
    /// `None` is unavailable, never an empty successful projection.
    pub projection: Option<Arc<hbs_plan::Projection>>,
    /// A projection refusal, including its source. Mutually exclusive with `projection`.
    pub projection_error: Option<hbs_plan::ProjectionError>,
    /// The DUT profile the bench layer checked this document against: the context's profile
    /// (`ContextSnapshot::dut`) when that layer ran, else `None` (GEN-R-7: a summary says which
    /// profile its findings are of).
    pub profile: Option<Arc<Path>>,
}

/// Why `Analysis::complete` asked for nothing.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisError {
    /// The current analysis has not published its inputs yet.
    AnalysisPending,
    UnknownDocument,
    /// `base` is not the document's current revision.
    StaleBase {
        base: Revision,
        current: Revision,
    },
    /// Completion needs the registry layer's inputs; this one is why there are none.
    Unavailable(LayerReason),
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
    /// The answer to one `declaration` request (package UXR-NAV).
    Declaration(Arc<DeclarationAnswer>),
    /// The answer to a keyed, single-line form request (contract 27 part 4).
    Form(Arc<crate::FormAnswer>),
}

/// The analysis service as a gpui entity (S2-CG plan G-10).
pub struct Analysis {
    documents: Entity<Documents>,
    /// The services whose events this service follows, held as long as it lives.
    _project: Entity<Project>,
    _registries: Entity<Registries>,
    _context: Entity<WorkspaceContext>,
    /// The subscriptions to the events of the four services (27.31 item 1).
    _events: [Subscription; 4],
    /// The open documents, in the order this service first saw each.
    open: Vec<Open>,
    schedule: Schedule<DocumentId, Want>,
    /// The completions that wait for the parse of a running analysis, by its job number.
    attached: HashMap<u64, Vec<Asked>>,
    next_job: u64,
    next_request: u64,
    /// The registry supply's state, as its last event carried it.
    registry: Arc<RegistryState>,
    /// The workspace input generation, as the project's last `InputsChanged` carried it.
    inputs: u64,
    /// The context, as its last `Changed` carried it.
    context: Arc<ContextSnapshot>,
    /// What the analyses and the completions read beside the documents, for the current input
    /// generation (27.31 item 7).
    beside: Beside,
    /// The canonical file of each open document with unsaved edits, among which the files
    /// `unsaved_inputs` names are found.
    dirty: HashMap<DocumentId, PathBuf>,
    /// The check of every test file of the project, run on request over the same services
    /// (package FX-PRJ; `hbs_workspace.md` 27.32.1).
    project_check: Entity<ProjectCheck>,
    /// The project search (package UXR-NAV, 27.51).
    project_search: Entity<crate::ProjectSearch>,
}

/// What the current inputs make of a document: the key, and the reason when it binds against
/// no registry. Two reasons share the key's `registry: None`, and a change from one to the
/// other changes what the layers say (a first build that ends with a project file that cannot
/// be used), so it is asked for again.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Want {
    key: AnalysisKey,
    unbound: Option<LayerReason>,
}

/// One open document as the analysis service holds it.
struct Open {
    id: DocumentId,
    /// The path as the document was opened: its kind and the importing file of its imports.
    path: Arc<Path>,
    kind: FileKind,
    /// The current text and its revision, from the document's last snapshot.
    text: Arc<TextDocument>,
    revision: Revision,
    /// What was asked for last: what the current inputs make.
    wanted: Want,
    published: Option<Arc<DocumentAnalysis>>,
    forms: Option<Arc<crate::form::FormSources>>,
    run_inputs: Option<crate::RunInputsState>,
    run_paths: Vec<Option<Arc<Path>>>,
    /// The canonical path of each input of the published analysis, in the order of its
    /// `inputs`; `None` where none could be made.
    canonical: Arc<[Option<Arc<Path>>]>,
    /// The inputs of the published analysis that are open with unsaved edits.
    unsaved: Arc<[Arc<Path>]>,
    /// The job number and the revision of the analysis that runs.
    running: Option<(u64, Revision)>,
    /// The completions that wait for the parse of the revision of the waiting key.
    asked: Vec<Asked>,
}

/// One analysis to make on the background executor.
struct Job {
    root: Option<Arc<Path>>,
    /// The project's state: the profiles a bench file is held against (GEN-X-05).
    project: Arc<ProjectState>,
    key: AnalysisKey,
    kind: FileKind,
    path: Arc<Path>,
    text: Arc<TextDocument>,
    /// A published analysis of the same revision, whose text layer is taken as it is.
    reuse: Option<Arc<DocumentAnalysis>>,
    /// The registry the document binds against, or why it binds against none.
    registry: Result<RegistryReady, LayerReason>,
    /// The context's DUT profile.
    dut: Option<Arc<Path>>,
    /// What was read beside the documents for the key's input generation.
    beside: Beside,
}

/// What one job made.
struct Made {
    run_inputs: crate::RunInputsState,
    run_paths: Vec<Option<Arc<Path>>>,
    forms: Option<Arc<crate::form::FormSources>>,
    analysis: DocumentAnalysis,
    /// The canonical path of each input of the analysis, in the order of its `inputs`.
    canonical: Vec<Option<Arc<Path>>>,
    /// The input generation of the table the job read through.
    generation: u64,
    /// What it read that the table did not hold.
    read: Read,
}

/// The layers of an analysis past the text layer, and what they read and found.
struct Beyond {
    projection: Option<Result<hbs_plan::Projection, hbs_plan::ProjectionError>>,
    forms: Option<Arc<crate::form::FormSources>>,
    layers: [LayerState; 3],
    findings: Vec<Finding>,
    inputs: Vec<AnalysisInput>,
    pack_notes: Vec<PackNote>,
    plan: Option<Plan>,
}

impl Beyond {
    /// Layers that read and found nothing.
    fn only(layers: [LayerState; 3]) -> Beyond {
        Beyond {
            layers,
            projection: None,
            forms: None,
            findings: Vec::new(),
            inputs: Vec::new(),
            pack_notes: Vec::new(),
            plan: None,
        }
    }
}

impl Job {
    fn saved_inputs(
        &self,
        text: &TextLayer,
        beyond: &Beyond,
        reader: &mut crate::beside::Reader<'_>,
    ) -> crate::RunInputsState {
        use crate::{RunInputsReason as Reason, RunInputsState as State};
        let Some(script) = text.script.as_ref() else {
            return State::Unavailable(Reason::NotATest);
        };
        let Some(leaf) = self.dut.as_ref() else {
            return State::Unavailable(Reason::NoDutProfile);
        };
        if let Some(reason) = beyond.layers.iter().find_map(|layer| match layer {
            LayerState::Unavailable(reason) => Some(reason),
            _ => None,
        }) {
            return State::Unavailable(Reason::Layer(reason.clone()));
        }
        let ready = match &self.registry {
            Ok(ready) => ready,
            Err(reason) => return State::Unavailable(Reason::Layer(reason.clone())),
        };
        let Some(out) = self
            .root
            .as_deref()
            .and_then(|root| crate::run_folder(root, ready))
        else {
            return State::Unavailable(Reason::NoRunFolder);
        };
        match crate::run_inputs::saved(
            crate::run_inputs::Source {
                key: self.key,
                path: &self.path,
                text: &self.text,
                script,
                leaf,
                ready,
                out,
            },
            reader,
        ) {
            Ok(inputs) => State::Ready(inputs),
            Err(reason) => State::Unavailable(reason),
        }
    }

    /// The analysis of the job (27.32): the text layer, then the registry and the bench layer
    /// with what they read beside the document, the packs it uses and the plan.
    fn run(self) -> Made {
        let mut reader = self.beside.reader();
        let reused = self.reuse.as_deref().map(TextLayer::from_analysis);
        let unavailable = |reason: &LayerReason| LayerState::Unavailable(reason.clone());
        let not_this_kind = || LayerState::Unavailable(LayerReason::NotThisKind);
        let (text, beyond) = match language(self.kind) {
            Language::Script => {
                let text = reused.unwrap_or_else(|| TextLayer::of_script(&self.text));
                let beyond = script_beyond(
                    &self.path,
                    &self.text,
                    &text,
                    &self.registry,
                    self.dut.as_deref(),
                    &mut reader,
                );
                (text, beyond)
            }
            Language::Toml(decoder) => {
                let parsed = parse_toml(self.text.as_bytes());
                let text = reused.unwrap_or_else(|| TextLayer::of_toml(&self.text, &parsed));
                // A document that is no tree gives its decoder nothing to read, whatever the
                // registry (27.32 item 2; `hbs_workspace.md` 27.40 reading 5).
                let beyond = match (&parsed, &self.registry) {
                    (Err(_), _) => Beyond::only([
                        LayerState::Done,
                        LayerState::Unavailable(LayerReason::NotToml),
                        not_this_kind(),
                    ]),
                    (Ok(_), Err(reason)) => {
                        Beyond::only([LayerState::Done, unavailable(reason), not_this_kind()])
                    }
                    (Ok(tree), Ok(ready)) => {
                        let mut beyond =
                            Beyond::only([LayerState::Done, LayerState::Done, not_this_kind()]);
                        (beyond.findings, beyond.inputs) = derived::toml_findings(
                            decoder,
                            &self.path,
                            tree,
                            ready,
                            &self.project,
                            &mut reader,
                        );
                        beyond
                    }
                };
                (text, beyond)
            }
            Language::Unread => (
                reused.unwrap_or_else(TextLayer::unread),
                Beyond::only([not_this_kind(), not_this_kind(), not_this_kind()]),
            ),
        };
        let run_inputs = self.saved_inputs(&text, &beyond, &mut reader);
        let run_paths = match &run_inputs {
            crate::RunInputsState::Ready(ready) => ready
                .files
                .iter()
                .map(|input| reader.canonical(&input.path))
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        let findings: Arc<[Finding]> = if beyond.findings.is_empty() {
            text.findings
        } else {
            text.findings
                .iter()
                .cloned()
                .chain(beyond.findings)
                .collect()
        };
        let canonical = beyond
            .inputs
            .iter()
            .map(|input| reader.canonical(&input.path))
            .collect();
        // The plan of contract 25 only when all three layers ran (27.32 item 1): only the bench
        // layer makes one, and it runs only when the text and registry layers did.
        let plan = beyond.plan.map(Arc::new);
        let (projection, projection_error) = match beyond.projection {
            Some(Ok(p)) => (Some(Arc::new(p)), None),
            Some(Err(e)) => (None, Some(e)),
            None => (None, None),
        };
        let profile = checked_profile(&beyond.layers, self.dut.as_ref());
        let unconverted = text
            .script
            .as_deref()
            .map_or_else(|| Arc::from([]), crate::draft::unconverted_lines);
        let analysis = DocumentAnalysis {
            key: self.key,
            kind: self.kind,
            unconverted,
            script: text.script,
            not_toml: text.not_toml,
            tokens: text.tokens,
            outline: text.outline,
            indent_unit: text.indent_unit,
            findings,
            layers: beyond.layers,
            inputs: beyond.inputs.into(),
            pack_notes: beyond.pack_notes.into(),
            plan,
            projection,
            projection_error,
            profile,
        };
        let read = reader.learned();
        Made {
            run_inputs,
            run_paths,
            forms: beyond.forms,
            analysis,
            canonical,
            generation: self.beside.generation(),
            read,
        }
    }
}

/// The layers past the text layer of the `.hbt` document at `path` (`document`, whose text
/// layer is `text`) against `registry`, with the context's DUT profile `dut` (27.32 item 1): the
/// registry and the bench layer of `derived::script_layers`, or, when the document binds
/// against no registry, both not run for that reason. The analysis of an open document and the
/// project check (`project_check.rs`, package FX-PRJ) run this one function.
fn script_beyond(
    path: &Path,
    document: &Arc<TextDocument>,
    text: &TextLayer,
    registry: &Result<RegistryReady, LayerReason>,
    dut: Option<&Path>,
    reader: &mut crate::beside::Reader<'_>,
) -> Beyond {
    // The text layer of a `.hbt` document holds its parse; were it to hold none, the document
    // is parsed here.
    let script = match &text.script {
        Some(script) => Arc::clone(script),
        None => Arc::new(hbs_script::parse(document)),
    };
    match registry {
        Ok(ready) => {
            let layers = derived::script_layers(path, document, &script, ready, dut, reader);
            Beyond {
                layers: [LayerState::Done, layers.registry, layers.bench],
                findings: layers.findings,
                inputs: layers.inputs,
                pack_notes: layers.pack_notes,
                plan: layers.plan,
                projection: layers.projection,
                forms: layers.forms,
            }
        }
        // The bench layer does not run when the registry layer does not, for the same reason
        // (27.32 item 1).
        Err(reason) => Beyond::only([
            LayerState::Done,
            LayerState::Unavailable(reason.clone()),
            LayerState::Unavailable(reason.clone()),
        ]),
    }
}

/// The DUT profile the bench layer checked against: `dut` when that layer ran (GEN-R-7).
fn checked_profile(layers: &[LayerState; 3], dut: Option<&Arc<Path>>) -> Option<Arc<Path>> {
    match layers[CheckLayer::Bench.index()] {
        LayerState::Done => dut.cloned(),
        LayerState::Unavailable(_) => None,
    }
}

/// What the three layers of one `.hbt` text found (package FX-PRJ): the findings of the text
/// layer, then those of the registry and the bench layer, whether each layer ran, and the DUT
/// profile the bench layer checked against.
pub(crate) struct ScriptCheck {
    pub(crate) findings: Arc<[Finding]>,
    pub(crate) layers: [LayerState; 3],
    pub(crate) profile: Option<Arc<Path>>,
}

/// The check of the `.hbt` text `document` of the file at `path` that the analysis of an open
/// document makes (27.32 item 1): its text layer (`TextLayer::of_script`) and the layers past it
/// ([`script_beyond`]), against `registry` with the context's DUT profile `dut`, reading beside
/// it through `reader`. The project check runs it for every test file (package FX-PRJ), so a
/// file's findings there are those its open document would have.
pub(crate) fn check_script(
    path: &Path,
    document: &Arc<TextDocument>,
    registry: &Result<RegistryReady, LayerReason>,
    dut: Option<&Arc<Path>>,
    reader: &mut crate::beside::Reader<'_>,
) -> ScriptCheck {
    let text = TextLayer::of_script(document);
    let beyond = script_beyond(
        path,
        document,
        &text,
        registry,
        dut.map(|dut| &**dut),
        reader,
    );
    let findings: Arc<[Finding]> = text
        .findings
        .iter()
        .cloned()
        .chain(beyond.findings)
        .collect();
    ScriptCheck {
        findings,
        profile: checked_profile(&beyond.layers, dut),
        layers: beyond.layers,
    }
}

/// The registry a document binds against (27.31 item 3): the one of `Ready` or of
/// `Loading { previous: Some }`, unless the project file cannot be used (27.30 item 3).
pub(crate) fn usable(state: &RegistryState) -> Result<&RegistryReady, LayerReason> {
    let ready = match state {
        RegistryState::Ready(ready)
        | RegistryState::Loading {
            previous: Some(ready),
        } => ready,
        RegistryState::Loading { previous: None } => return Err(LayerReason::RegistryLoading),
    };
    if let Some(error) = ready.group_problem() {
        return Err(LayerReason::PackGroups(error.clone()));
    }
    match ProjectFileFault::of(ready.project_file()) {
        None => Ok(ready),
        Some(fault) => Err(LayerReason::ProjectFile(fault)),
    }
}

/// The inputs of `analysis` whose canonical path (`canonical`, in the order of its inputs) is
/// the file of an open document with unsaved edits (`dirty`), in the order of its inputs.
fn unsaved_of(
    analysis: &DocumentAnalysis,
    canonical: &[Option<Arc<Path>>],
    dirty: &HashMap<DocumentId, PathBuf>,
) -> Arc<[Arc<Path>]> {
    analysis
        .inputs
        .iter()
        .zip(canonical)
        .filter(|(_, file)| {
            file.as_deref()
                .is_some_and(|file| dirty.values().any(|open| open.as_path() == file))
        })
        .map(|(input, _)| Arc::clone(&input.path))
        .collect()
}

impl EventEmitter<AnalysisEvent> for Analysis {}

impl Analysis {
    /// The service over the open documents of `documents`, the folder of `project`, the
    /// registry of `registries` and the context of `context`, whose events it follows. The
    /// documents open already are analysed at once.
    pub fn new(
        documents: Entity<Documents>,
        project: Entity<Project>,
        registries: Entity<Registries>,
        context: Entity<WorkspaceContext>,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = [
            cx.subscribe(&documents, |analysis, _, event: &DocumentEvent, cx| {
                analysis.document_event(event, cx);
            }),
            cx.subscribe(&project, |analysis, _, event: &ProjectEvent, cx| {
                if let ProjectEvent::InputsChanged(inputs) = event {
                    analysis.inputs = *inputs;
                    analysis.beside = Beside::new(*inputs);
                    analysis.refresh(cx);
                }
            }),
            cx.subscribe(&registries, |analysis, _, event: &RegistryEvent, cx| {
                let RegistryEvent::Changed(state) = event;
                analysis.registry = Arc::clone(state);
                analysis.refresh(cx);
            }),
            cx.subscribe(&context, |analysis, _, event: &ContextEvent, cx| {
                let ContextEvent::Changed(snapshot) = event;
                analysis.context = Arc::clone(snapshot);
                analysis.refresh(cx);
            }),
        ];
        let project_check = cx.new(|cx| {
            ProjectCheck::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        let project_search = cx.new(|cx| {
            crate::ProjectSearch::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        let inputs = project.read(cx).inputs();
        let registry = registries.read(cx).state();
        let snapshot = context.read(cx).snapshot();
        let ids = documents.read(cx).ids();
        // The documents that were open before the service, with unsaved edits.
        let dirty = {
            let open = documents.read(cx);
            ids.iter()
                .filter_map(|id| {
                    let dirty = open.snapshot(*id)?.dirty;
                    let file = open.file(*id)?;
                    dirty.then(|| (*id, file.to_path_buf()))
                })
                .collect()
        };
        let mut analysis = Analysis {
            documents,
            _project: project,
            _registries: registries,
            _context: context,
            _events: events,
            open: Vec::new(),
            schedule: Schedule::new(ANALYSES_RUNNING_MAX),
            attached: HashMap::new(),
            next_job: 1,
            next_request: 1,
            registry,
            inputs,
            context: snapshot,
            beside: Beside::new(inputs),
            dirty,
            project_check,
            project_search,
        };
        for id in ids {
            analysis.track(id, cx);
        }
        analysis
    }

    /// The check of every test file of the project over the same services, which runs when it
    /// is asked to (package FX-PRJ; `hbs_workspace.md` 27.32.1). The same entity for as long as
    /// this service lives.
    pub fn project_root(&self, cx: &gpui::App) -> Option<Arc<std::path::Path>> {
        match self._project.read(cx).state().as_ref() {
            ProjectState::NoFolder => None,
            ProjectState::Ready(snapshot) => Some(snapshot.root().clone()),
            ProjectState::Scanning { root, .. } | ProjectState::Failed { root, .. } => {
                Some(root.clone())
            }
        }
    }
    pub fn project_check(&self) -> Entity<ProjectCheck> {
        self.project_check.clone()
    }

    /// The project search over the same services, which runs when it is asked to (package
    /// UXR-NAV; `hbs_workspace.md` 27.51). The same entity for as long as the service lives.
    pub fn project_search(&self) -> Entity<crate::ProjectSearch> {
        self.project_search.clone()
    }

    /// The published analysis of `id`; `None`: not analysed yet (never "nothing found").
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentAnalysis>> {
        self.find(id)?.published.clone()
    }

    /// The values `freshness` compares the published key of `id` against; `None` while the
    /// service holds no state for `id` (not open).
    pub fn now(&self, id: DocumentId) -> Option<Now> {
        let open = self.find(id)?;
        let key = self.want_of(open.id, open.revision, open.kind).key;
        Some(Now {
            revision: key.revision,
            registry: key.registry,
            inputs: key.inputs,
            context: key.context,
        })
    }

    pub fn run_inputs(&self, id: DocumentId) -> crate::RunInputsState {
        use crate::{RunInputsReason as Reason, RunInputsState as State};
        let Some(open) = self.find(id) else {
            return State::Unavailable(Reason::NotATest);
        };
        if open.kind != FileKind::Test {
            return State::Unavailable(Reason::NotATest);
        }
        if open.running.is_some()
            || self.schedule.waiting(id).is_some()
            || matches!(self.registry.as_ref(), RegistryState::Loading { .. })
            || open
                .published
                .as_ref()
                .is_none_or(|a| a.key != open.wanted.key)
        {
            return State::Unavailable(Reason::Stale);
        }
        // A CSV draft runs on no target while it holds `unconverted` lines (ADR 0056 decision
        // 8): said before any save is asked for, since saving would not make it run.
        if let Some(published) = &open.published
            && !published.unconverted.is_empty()
        {
            return State::Unavailable(Reason::Draft {
                path: open.path.clone(),
                lines: published.unconverted.len(),
            });
        }
        let mut files: Vec<_> = self
            .dirty
            .contains_key(&id)
            .then(|| open.path.clone())
            .into_iter()
            .collect();
        // A saved import can name the same file differently from Documents::open. Return
        // the path of the open editor that can actually save it.
        for input in open.canonical.iter().chain(&open.run_paths).flatten() {
            if let Some(doc) = self
                .dirty
                .iter()
                .find(|(_, file)| file.as_path() == input.as_ref())
                .and_then(|(id, _)| self.find(*id))
                && !files.contains(&doc.path)
            {
                files.push(doc.path.clone());
            }
        }
        if !files.is_empty() {
            return State::Unavailable(Reason::Unsaved(files.into()));
        }
        open.run_inputs
            .clone()
            .unwrap_or(State::Unavailable(Reason::Stale))
    }

    /// The files of the published analysis of `id` that are open with unsaved edits: the
    /// analysis was made from saved bytes the user no longer sees (27.31 item 7). Empty when
    /// none is, when nothing is published and when `id` is not open.
    pub fn unsaved_inputs(&self, id: DocumentId) -> Arc<[Arc<Path>]> {
        match self.find(id) {
            Some(open) => Arc::clone(&open.unsaved),
            None => Arc::from([]),
        }
    }

    /// Asks for the completion at `offset` of revision `base` of `id` (27.33). The answer is
    /// one `AnalysisEvent::Completions` with the request, also when the document changed or
    /// closed in between: it is the answer for `base`. A refused call changes nothing and
    /// emits nothing.
    pub fn complete(
        &mut self,
        id: DocumentId,
        base: Revision,
        offset: usize,
        cx: &mut Context<Self>,
    ) -> Result<CompletionRequest, AnalysisError> {
        self.ask(Ask::Complete, id, base, offset, cx)
    }

    /// Asks where the name at `offset` of revision `base` of `id` is declared (contract change
    /// UXR-C2, `ux.md` 4.9 「선언으로 가기」; package UXR-NAV, 27.50). The answer is one
    /// `AnalysisEvent::Declaration` with the request, worked out the way a completion is (27.33
    /// item 2): for `base`, also when the document changed or closed in between. A refused call
    /// changes nothing and emits nothing.
    pub fn declaration(
        &mut self,
        id: DocumentId,
        base: Revision,
        offset: usize,
        cx: &mut Context<Self>,
    ) -> Result<DeclarationRequest, AnalysisError> {
        self.ask(Ask::Declare, id, base, offset, cx)
            .map(|request| DeclarationRequest::from_raw(request.raw()))
    }

    /// Asks `what` at `offset` of revision `base` of `id`: a completion or a declaration.
    fn ask(
        &mut self,
        what: Ask,
        id: DocumentId,
        base: Revision,
        offset: usize,
        cx: &mut Context<Self>,
    ) -> Result<CompletionRequest, AnalysisError> {
        let Some(index) = self.index(id) else {
            return Err(AnalysisError::UnknownDocument);
        };
        let open = &self.open[index];
        if base != open.revision {
            return Err(AnalysisError::StaleBase {
                base,
                current: open.revision,
            });
        }
        if language(open.kind) != Language::Script {
            return Err(AnalysisError::Unavailable(LayerReason::NotThisKind));
        }
        let registry = usable(&self.registry)
            .map_err(AnalysisError::Unavailable)?
            .clone();
        let request = CompletionRequest::from_raw(self.next_request);
        self.next_request += 1;
        let asked = Asked {
            what,
            request,
            document: id,
            base,
            offset,
            text: Arc::clone(&open.text),
            path: Arc::clone(&open.path),
            registry,
            dut: self.context.dut.clone(),
            context: self.context.generation,
        };
        // The parse of `base` that is published or running is the one the answer uses; one
        // that waits is used when it runs (27.33 item 2: no revision is parsed twice).
        let published = open
            .published
            .as_ref()
            .filter(|published| published.key.revision == base)
            .map(|published| published.script.clone());
        let running = open
            .running
            .filter(|(_, revision)| *revision == base)
            .map(|(job, _)| job);
        if let Some(script) = published {
            self.answer(asked, script, cx);
        } else if let Some(job) = running {
            self.attached.entry(job).or_default().push(asked);
        } else if self
            .schedule
            .waiting(id)
            .is_some_and(|want| want.key.revision == base)
        {
            self.open[index].asked.push(asked);
        } else {
            self.answer(asked, None, cx);
        }
        Ok(request)
    }

    /// Converts the `unconverted` line `line` of the current revision of the test document `id`
    /// again with the packs' maps of the registry it binds against (ADR 0056 decision 9,
    /// `hbs_plan::scenario_csv::reconvert`; package CSVD-G), on the background executor. The
    /// answer names the revision it read: its patches are against that revision only, and an
    /// edit made since refuses them (`EditFailure::StaleBase`). `UnknownDocument` for a document
    /// that is not open, `Unavailable(NotThisKind)` for one that is no test file, and
    /// `Unavailable` with the reason while no registry can be used. Emits no event.
    pub fn reconvert(
        &self,
        id: DocumentId,
        line: LineId,
        cx: &gpui::App,
    ) -> Result<gpui::Task<crate::ReconvertAnswer>, AnalysisError> {
        let open = self.find(id).ok_or(AnalysisError::UnknownDocument)?;
        if open.kind != FileKind::Test {
            return Err(AnalysisError::Unavailable(LayerReason::NotThisKind));
        }
        let registry = Arc::clone(
            &usable(&self.registry)
                .map_err(AnalysisError::Unavailable)?
                .snapshot()
                .registry,
        );
        let text = Arc::clone(&open.text);
        let revision = open.revision;
        Ok(cx.background_spawn(async move {
            crate::ReconvertAnswer {
                revision,
                answer: hbs_plan::scenario_csv::reconvert(&text, line, &registry),
            }
        }))
    }

    /// What the structure edits of the test document `id` read (`AuthorSource`): the key of its
    /// current published analysis and that analysis's form sources. `UnknownDocument` for a
    /// document that is not open, `Unavailable(NotThisKind)` for one that is no test file, and
    /// `AnalysisPending` while the published analysis is not the one its inputs want (one runs
    /// or waits) or has no form sources. Emits no event.
    pub fn author_source(&self, id: DocumentId) -> Result<crate::AuthorSource, AnalysisError> {
        let open = self.find(id).ok_or(AnalysisError::UnknownDocument)?;
        if open.kind != FileKind::Test {
            return Err(AnalysisError::Unavailable(LayerReason::NotThisKind));
        }
        let analysis = open
            .published
            .as_ref()
            .filter(|a| {
                a.key == open.wanted.key
                    && open.running.is_none()
                    && self.schedule.waiting(id).is_none()
            })
            .ok_or(AnalysisError::AnalysisPending)?;
        let inputs = open.forms.clone().ok_or(AnalysisError::AnalysisPending)?;
        Ok(crate::AuthorSource::new(analysis.key, inputs))
    }

    /// Asks for the form of `line` at `base`. A refusal emits no event.
    pub fn form(
        &mut self,
        id: DocumentId,
        base: Revision,
        line: LineId,
        cx: &mut Context<Self>,
    ) -> Result<crate::FormRequest, AnalysisError> {
        let open = self.find(id).ok_or(AnalysisError::UnknownDocument)?;
        if base != open.revision {
            return Err(AnalysisError::StaleBase {
                base,
                current: open.revision,
            });
        }
        if language(open.kind) != Language::Script {
            return Err(AnalysisError::Unavailable(LayerReason::NotThisKind));
        }
        let key = open.wanted.key;
        let analysis = open
            .published
            .as_ref()
            .filter(|a| {
                a.key == key && open.running.is_none() && self.schedule.waiting(id).is_none()
            })
            .ok_or(AnalysisError::AnalysisPending)?;
        for layer in &analysis.layers[..2] {
            if let LayerState::Unavailable(reason) = layer {
                return Err(AnalysisError::Unavailable(reason.clone()));
            }
        }
        let sources = open.forms.clone().ok_or(AnalysisError::AnalysisPending)?;
        let request = crate::FormRequest::from_raw(self.next_request);
        self.next_request += 1;
        let working =
            cx.background_spawn(async move { Arc::new(sources.answer(request, key, line)) });
        cx.spawn(async move |this, cx| -> Option<()> {
            let answer = working.await;
            this.update(cx, |this, cx| {
                if this.find(id).is_some_and(|open| open.wanted.key == key) {
                    cx.emit(AnalysisEvent::Form(answer));
                }
            })
            .ok()
        })
        .detach();
        Ok(request)
    }

    fn find(&self, id: DocumentId) -> Option<&Open> {
        self.open.iter().find(|open| open.id == id)
    }

    fn index(&self, id: DocumentId) -> Option<usize> {
        self.open.iter().position(|open| open.id == id)
    }

    /// What the current inputs make of a document (27.31 item 3): its revision, the registry it
    /// binds against when its language has a registry layer (or the reason it binds against
    /// none), the input generation, the context generation.
    fn want_of(&self, document: DocumentId, revision: Revision, kind: FileKind) -> Want {
        let (registry, unbound) = match language(kind) {
            Language::Script | Language::Toml(_) => match usable(&self.registry) {
                Ok(ready) => (Some(ready.snapshot().generation), None),
                Err(reason) => (None, Some(reason)),
            },
            Language::Unread => (None, None),
        };
        Want {
            key: AnalysisKey {
                document,
                revision,
                registry,
                inputs: self.inputs,
                context: self.context.generation,
            },
            unbound,
        }
    }

    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        match event {
            DocumentEvent::Opened { id, .. } | DocumentEvent::Created { id, .. } => {
                self.track(*id, cx);
                self.follow(*id, cx);
            }
            DocumentEvent::Changed { id, snapshot } => {
                self.changed(*id, snapshot, cx);
                self.follow(*id, cx);
            }
            DocumentEvent::Closed { id } => {
                self.closed(*id, cx);
                self.follow(*id, cx);
            }
            DocumentEvent::Saved { id, .. }
            | DocumentEvent::SaveFailed { id, .. }
            | DocumentEvent::Reloaded { id }
            | DocumentEvent::ReloadFailed { id, .. } => self.follow(*id, cx),
            DocumentEvent::OpenFailed { .. } | DocumentEvent::CreateFailed { .. } => {}
        }
    }

    /// Starts following an open document: its first analysis is asked for. A document followed
    /// already (an `Opened` that answers with an open document) changes nothing.
    fn track(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        if self.index(id).is_some() {
            return;
        }
        let Some(snapshot) = self.documents.read(cx).snapshot(id) else {
            return;
        };
        let kind = kind_of(&snapshot.path);
        let wanted = self.want_of(id, snapshot.revision, kind);
        self.schedule.want(id, wanted.clone());
        self.open.push(Open {
            id,
            path: Arc::clone(&snapshot.path),
            kind,
            text: Arc::clone(&snapshot.text),
            revision: snapshot.revision,
            wanted,
            published: None,
            forms: None,
            run_inputs: None,
            run_paths: Vec::new(),
            canonical: Arc::from([]),
            unsaved: Arc::from([]),
            running: None,
            asked: Vec::new(),
        });
        self.pump(cx);
    }

    /// Notes whether document `id` has unsaved edits now. When that changed, the documents
    /// whose published analysis read its file beside them say so (27.31 item 7).
    fn follow(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let now = {
            let documents = self.documents.read(cx);
            documents
                .snapshot(id)
                .filter(|snapshot| snapshot.dirty)
                .and_then(|_| documents.file(id).map(Path::to_path_buf))
        };
        if self.dirty.get(&id) == now.as_ref() {
            return;
        }
        match now {
            Some(file) => {
                self.dirty.insert(id, file);
            }
            None => {
                self.dirty.remove(&id);
            }
        }
        for index in 0..self.open.len() {
            self.place_unsaved(index, cx);
        }
    }

    /// Works out the inputs of the published analysis of the document at `index` that are
    /// open with unsaved edits, and emits `UnsavedInputs` when that set changed.
    fn place_unsaved(&mut self, index: usize, cx: &mut Context<Self>) {
        let open = &mut self.open[index];
        let Some(published) = &open.published else {
            return;
        };
        let unsaved = unsaved_of(published, &open.canonical, &self.dirty);
        if *unsaved == *open.unsaved {
            return;
        }
        open.unsaved = Arc::clone(&unsaved);
        cx.emit(AnalysisEvent::UnsavedInputs {
            id: open.id,
            paths: unsaved,
        });
    }

    /// A new revision: the published analysis is stale at once, and the new revision's
    /// analysis waits in place of what waited (27.31 items 1, 2, 5).
    fn changed(&mut self, id: DocumentId, snapshot: &DocumentSnapshot, cx: &mut Context<Self>) {
        let Some(index) = self.index(id) else {
            return;
        };
        let open = &mut self.open[index];
        open.text = Arc::clone(&snapshot.text);
        open.revision = snapshot.revision;
        if open.published.is_some() {
            cx.emit(AnalysisEvent::Stale { id });
        }
        let want = self.want_of(id, snapshot.revision, self.open[index].kind);
        self.want(index, want, cx);
        self.pump(cx);
    }

    /// A closed document leaves nothing behind (27.31 item 1). What waited does not run; a
    /// completion that waited for it is answered with a parse of its own. An analysis that runs
    /// keeps its place until it ends, and its result is not published.
    fn closed(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some(index) = self.index(id) else {
            return;
        };
        let open = self.open.remove(index);
        self.schedule.close(id);
        for asked in open.asked {
            self.answer(asked, None, cx);
        }
    }

    /// One of the inputs that are not the revision changed (the input generation, the registry,
    /// the context): every document whose key, or the reason it binds against no registry, it
    /// changes is stale at once and its analysis is asked for again (27.31 item 5).
    fn refresh(&mut self, cx: &mut Context<Self>) {
        for index in 0..self.open.len() {
            let open = &self.open[index];
            let want = self.want_of(open.id, open.revision, open.kind);
            if want == open.wanted {
                continue;
            }
            if open.published.is_some() {
                cx.emit(AnalysisEvent::Stale { id: open.id });
            }
            self.want(index, want, cx);
        }
        self.pump(cx);
    }

    /// Asks the schedule for an analysis of the document at `index` with `want`. The
    /// completions that waited for the parse of the waiting key's revision follow that parse:
    /// they keep waiting when the new waiting key has the same revision, wait for the running
    /// analysis when it has it, and are answered with a parse of their own otherwise.
    fn want(&mut self, index: usize, want: Want, cx: &mut Context<Self>) {
        let open = &mut self.open[index];
        open.wanted = want.clone();
        let id = open.id;
        self.schedule.want(id, want);
        let open = &mut self.open[index];
        let Some(base) = open.asked.first().map(|asked| asked.base) else {
            return;
        };
        if self
            .schedule
            .waiting(id)
            .is_some_and(|waiting| waiting.key.revision == base)
        {
            return;
        }
        let asked = std::mem::take(&mut open.asked);
        match open.running.filter(|(_, revision)| *revision == base) {
            Some((job, _)) => self.attached.entry(job).or_default().extend(asked),
            None => {
                for asked in asked {
                    self.answer(asked, None, cx);
                }
            }
        }
    }

    /// Starts the analyses the schedule allows (27.31 item 2).
    fn pump(&mut self, cx: &mut Context<Self>) {
        while let Some((id, want)) = self.schedule.next() {
            self.start(id, want.key, cx);
        }
    }

    /// Starts the analysis of `id` with `key` on the background executor, with the registry,
    /// the context's profile and the table of files read beside the documents that the current
    /// inputs make. The key the schedule gives is the waiting one, whose revision is the
    /// document's current one: every new revision, and every change of these inputs, replaces
    /// what waits.
    fn start(&mut self, id: DocumentId, key: AnalysisKey, cx: &mut Context<Self>) {
        let Some(index) = self.index(id) else {
            // A closed document has nothing waiting, so the schedule gives none; were it to,
            // its place is freed at once.
            self.schedule.finished(id);
            return;
        };
        let job = self.next_job;
        self.next_job += 1;
        let open = &mut self.open[index];
        open.running = Some((job, key.revision));
        let asked = std::mem::take(&mut open.asked);
        if !asked.is_empty() {
            self.attached.insert(job, asked);
        }
        let open = &self.open[index];
        let project = self._project.read(cx).state();
        let root = match project.as_ref() {
            ProjectState::Ready(snapshot) => Some(snapshot.root().clone()),
            ProjectState::Scanning { root, .. } => Some(root.clone()),
            _ => None,
        };
        let work = Job {
            root,
            project,
            key,
            kind: open.kind,
            path: Arc::clone(&open.path),
            text: Arc::clone(&open.text),
            reuse: open
                .published
                .as_ref()
                .filter(|published| published.key.revision == key.revision)
                .cloned(),
            registry: usable(&self.registry).cloned(),
            dut: self.context.dut.clone(),
            beside: self.beside.clone(),
        };
        let working = cx.background_spawn(async move { work.run() });
        // `update` answers `None` when the service was released before the analysis ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let made = working.await;
            this.update(cx, |this, cx| this.finish(id, job, made, cx))
                .ok()
        })
        .detach();
    }

    /// An analysis ended (27.31 item 4): what it read beside the document is kept for its input
    /// generation, the completions that waited for its parse are answered with it, and it is
    /// published when the document's revision is still its key's, with the inputs that are open
    /// with unsaved edits. Otherwise it is dropped. Then the waiting analyses start.
    fn finish(&mut self, id: DocumentId, job: u64, made: Made, cx: &mut Context<Self>) {
        self.schedule.finished(id);
        let Made {
            run_inputs,
            run_paths,
            forms,
            analysis,
            canonical,
            generation,
            read,
        } = made;
        self.beside.learn(generation, read);
        if let Some(asked) = self.attached.remove(&job) {
            for asked in asked {
                self.answer(asked, analysis.script.clone(), cx);
            }
        }
        if let Some(index) = self.index(id) {
            let open = &mut self.open[index];
            if open.running.is_some_and(|(running, _)| running == job) {
                open.running = None;
            }
            if open.revision == analysis.key.revision {
                let analysis = Arc::new(analysis);
                let canonical: Arc<[Option<Arc<Path>>]> = canonical.into();
                let unsaved = unsaved_of(&analysis, &canonical, &self.dirty);
                let changed = *unsaved != *open.unsaved;
                open.published = Some(Arc::clone(&analysis));
                open.forms = forms;
                open.run_inputs = Some(run_inputs);
                open.run_paths = run_paths;
                open.canonical = canonical;
                open.unsaved = Arc::clone(&unsaved);
                cx.emit(AnalysisEvent::Updated { id, analysis });
                if changed {
                    cx.emit(AnalysisEvent::UnsavedInputs { id, paths: unsaved });
                }
            }
        }
        self.pump(cx);
    }

    /// Works out the answer to `asked` on the background executor and emits it (27.33 item 2).
    /// `script` is the parse of its revision when an analysis made one.
    fn answer(&mut self, asked: Asked, script: Option<Arc<Script>>, cx: &mut Context<Self>) {
        let beside = self.beside.clone();
        let generation = beside.generation();
        if asked.what == Ask::Declare {
            let working =
                cx.background_spawn(
                    async move { crate::declaration::answer(&asked, script, &beside) },
                );
            cx.spawn(async move |this, cx| -> Option<()> {
                let (answer, read) = working.await;
                this.update(cx, |this, cx| {
                    this.beside.learn(generation, read);
                    cx.emit(AnalysisEvent::Declaration(Arc::new(answer)));
                })
                .ok()
            })
            .detach();
            return;
        }
        let working =
            cx.background_spawn(async move { completion::answer(&asked, script, &beside) });
        // `update` answers `None` when the service was released before the answer was made.
        cx.spawn(async move |this, cx| -> Option<()> {
            let (list, read) = working.await;
            this.update(cx, |this, cx| {
                this.beside.learn(generation, read);
                cx.emit(AnalysisEvent::Completions(Arc::new(list)));
            })
            .ok()
        })
        .detach();
    }
}

/// Shared words of the layers shown by the source, problems and run views, in the window's
/// language `language`.
pub fn layer_reason_text_in(
    reason: &LayerReason,
    language: hbs_schema::language::Language,
) -> String {
    let label = |en, ko| language.text(hbs_schema::language::Phrase::new(en, ko));
    match reason {
        LayerReason::NotThisKind => label("unsupported file type", "이 파일 종류에는 없음").into(),
        LayerReason::NotToml => label("could not read as TOML", "TOML로 읽지 못함").into(),
        LayerReason::RegistryLoading => label("loading registry", "레지스트리를 읽는 중").into(),
        LayerReason::ProjectFile(_) => label(
            "problem with the project file",
            "프로젝트 파일에 문제가 있음",
        )
        .into(),
        LayerReason::NoDutProfile => {
            label("no DUT profile selected", "DUT 프로필을 고르지 않음").into()
        }
        LayerReason::DutProfileNotLoaded(problem) => match problem {
            ProfileProblem::Chain(_) | ProfileProblem::Findings(_) => {
                label("could not read the DUT profile", "DUT 프로필을 읽지 못함").into()
            }
            ProfileProblem::Procedures(_) => label(
                "could not read the DUT procedure file",
                "DUT 절차 파일을 읽지 못함",
            )
            .into(),
        },
        LayerReason::PathNotUnicode => label(
            "could not read imported file: path is not Unicode",
            "들여올 파일을 읽지 못함: 경로가 유니코드가 아님",
        )
        .into(),
        LayerReason::PackGroups(hbs_plan::ReachError::OfferedTwice { id }) => {
            hbs_schema::human_format!(
                language,
                "multiple files declare the same pack group · {}",
                "둘 이상의 파일이 같은 팩 그룹을 선언함 · {}",
                id.as_text()
            )
        }
    }
}

/// `layer_reason_text_in` with what made a profile or the project file unusable after ` · `
/// (FR-UXA-44; the project file's since package FX-GEN-W): the file and the line are on screen
/// without opening it. The views that show the reason of one document's layer (the source
/// view's strip and completion, the problems panel) use it; a reason without a cause is
/// `layer_reason_text_in`'s words.
pub fn layer_reason_with_cause_in(
    reason: &LayerReason,
    language: hbs_schema::language::Language,
) -> String {
    layer_reason_with_paths(reason, language, &|path| path.display().to_string())
}

/// Builds the layer diagnostic with the caller's display names for filesystem roles.
pub fn layer_reason_with_paths(
    reason: &LayerReason,
    language: hbs_schema::language::Language,
    show: &dyn Fn(&Path) -> String,
) -> String {
    let words = layer_reason_text_in(reason, language);
    let cause = match reason {
        LayerReason::DutProfileNotLoaded(problem) => profile_problem_cause(problem, language, show),
        LayerReason::ProjectFile(fault) => Some(project_file_cause(fault, language, show)),
        _ => None,
    };
    with_cause(&words, cause)
}

/// The reason a `duts` line's profile that could not be used gives the plan
/// (`hbs_plan::ListedSource::Unreadable`, judgment D-21): what made it unusable, as the bench
/// layer's cause says it, in both languages (FX-GEN-W request 2; package FX-GEN-W2): the plan
/// puts each language's reason in its sentence of that language.
pub(crate) fn listed_reason(problem: &ProfileProblem) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|language| {
        profile_problem_cause(problem, language, &|p| p.display().to_string()).unwrap_or_else(
            || layer_reason_text_in(&LayerReason::DutProfileNotLoaded(problem.clone()), language),
        )
    })
}

/// What made the project file unusable, in `language`: the search's failure, or the file's
/// exceeded input limit, read error or TOML refusal after `{file}: `, or its first error finding
/// as `{file}:{line}: {message}`.
fn project_file_cause(
    fault: &ProjectFileFault,
    language: hbs_schema::language::Language,
    show: &dyn Fn(&Path) -> String,
) -> String {
    match fault {
        ProjectFileFault::Search(FindProjectError::NotAbsolute) => language
            .text(hbs_schema::language::Phrase::new(
                "The open folder's path is not absolute",
                "연 폴더의 경로가 절대 경로가 아님",
            ))
            .to_owned(),
        ProjectFileFault::Search(FindProjectError::ParentSegment) => language
            .text(hbs_schema::language::Phrase::new(
                "The open folder's path has a .. segment",
                "연 폴더의 경로에 .. 조각이 있음",
            ))
            .to_owned(),
        // The system's message after the operating system's raw marker (package UXR-FIN2,
        // `ux.md` 13.1), as every system text is said.
        ProjectFileFault::Search(FindProjectError::Read { path, detail }) => format!(
            "{}: {}",
            show(path),
            hbs_schema::language::RawSource::Os.marked_in(language, detail)
        ),
        ProjectFileFault::File { path, problem } => match problem {
            // The limit's own words in the screen's language, not the system's message
            // (package FU-LANG).
            ProjectFileProblem::Limit(exceeded) => {
                format!("{}: {}", show(path), exceeded.message_in(language))
            }
            ProjectFileProblem::Unreadable(failure) => format!(
                "{}: {}",
                show(path),
                crate::document_words::system_text_in(language, failure)
            ),
            ProjectFileProblem::NotToml(error) => {
                format!("{}: {}", show(path), error.message_in(language))
            }
            ProjectFileProblem::Decode(file) => {
                first_error(std::slice::from_ref(file), language, show)
                    .unwrap_or_else(|| show(path))
            }
        },
    }
}

/// `words · cause`, or `words` alone without a cause.
fn with_cause(words: &str, cause: Option<String>) -> String {
    match cause {
        Some(cause) => format!("{words} · {cause}"),
        None => words.to_owned(),
    }
}

/// What made a profile unusable, in `language`: the error of its chain or of its procedure
/// file, or its first error finding as `{file}:{line}: {message}` with how many more there are;
/// `None` for a profile with no finding to name.
fn profile_problem_cause(
    problem: &ProfileProblem,
    language: hbs_schema::language::Language,
    show: &dyn Fn(&Path) -> String,
) -> Option<String> {
    match problem {
        ProfileProblem::Chain(error) => Some(error.message_with_paths(language, show)),
        ProfileProblem::Procedures(ProcedureProblem::Input(error)) => {
            Some(error.message_with_paths(language, show))
        }
        ProfileProblem::Procedures(ProcedureProblem::NotText {
            path, valid_up_to, ..
        }) => Some(hbs_schema::human_format!(
            language,
            "{}: Invalid UTF-8 at byte {}",
            "{}: {}바이트에서 올바르지 않은 UTF-8",
            show(path),
            valid_up_to
        )),
        ProfileProblem::Procedures(ProcedureProblem::NotUnicode { path }) => {
            Some(hbs_schema::human_format!(
                language,
                "{}: Could not read imported file: path is not Unicode",
                "{}: 들여올 파일을 읽지 못함: 경로가 유니코드가 아님",
                show(path)
            ))
        }
        ProfileProblem::Findings(files) => first_error(files, language, show),
    }
}

/// The first error finding of `files` as `{file}:{line}: {message}`, with how many more there
/// are; `None` when no finding is an error.
fn first_error(
    files: &[FileFindings],
    language: hbs_schema::language::Language,
    show: &dyn Fn(&Path) -> String,
) -> Option<String> {
    let mut errors = files.iter().flat_map(|file| {
        file.diagnostics
            .iter()
            .filter(|d| d.severity == hbs_schema::Severity::Error)
            .map(move |d| (file, d))
    });
    let (file, first) = errors.next()?;
    let more = errors.count();
    let line = file
        .text
        .get(..first.range.start)
        .map_or(1, |head| head.matches('\n').count() + 1);
    let name = file
        .path
        .file_name()
        .map_or_else(|| show(&file.path), |n| n.to_string_lossy().into_owned());
    let found = format!("{name}:{line}: {}", first.message_in(language));
    Some(if more == 0 {
        found
    } else {
        hbs_schema::human_format!(language, "{found} and {more} more", "{found} 외 {more}건")
    })
}

/// Fixed editor inputs for isolated before/after bindings on a worker.
#[derive(Clone)]
pub struct ReviewContext {
    registry: Arc<RegistryState>,
    ready: RegistryReady,
    context: Arc<ContextSnapshot>,
    beside: Beside,
    project: Arc<ProjectState>,
    open: Vec<Arc<DocumentSnapshot>>,
}
impl Analysis {
    pub fn review_context(&self, cx: &gpui::App) -> Result<ReviewContext, LayerReason> {
        let RegistryState::Ready(ready) = self.registry.as_ref() else {
            return Err(LayerReason::RegistryLoading);
        };
        if let Some(fault) = ProjectFileFault::of(ready.project_file()) {
            return Err(LayerReason::ProjectFile(fault));
        }
        Ok(ReviewContext {
            registry: self.registry.clone(),
            ready: ready.clone(),
            context: self.context.clone(),
            beside: self.beside.clone(),
            project: self._project.read(cx).state(),
            open: {
                let docs = self.documents.read(cx);
                docs.ids()
                    .into_iter()
                    .filter_map(|id| docs.snapshot(id))
                    .collect()
            },
        })
    }
}
impl ReviewContext {
    /// Revalidate the identities used by a background comparison on the UI thread.
    pub fn is_current(&self, analysis: &Analysis, cx: &gpui::App) -> bool {
        let docs = analysis.documents.read(cx);
        Arc::ptr_eq(&self.registry, &analysis._registries.read(cx).state())
            && Arc::ptr_eq(&self.context, &analysis._context.read(cx).snapshot())
            && Arc::ptr_eq(&self.project, &analysis._project.read(cx).state())
            && self.beside.generation() == analysis.beside.generation()
            && docs.ids().len() == self.open.len()
            && self.open.iter().all(|doc| {
                docs.snapshot(doc.id)
                    .is_some_and(|now| now.revision == doc.revision)
            })
    }
    pub fn knowledge(
        &self,
        bindings: &std::collections::BTreeMap<hbs_schema::Name, bool>,
    ) -> Result<hbs_wire::knowledge::Snapshot, LayerReason> {
        let profile = self
            .context
            .dut
            .as_deref()
            .map(|path| {
                crate::derived::load_profile(
                    path,
                    self.ready.snapshot().registry.units(),
                    &mut self.beside.reader(),
                )
            })
            .transpose()
            .map_err(LayerReason::DutProfileNotLoaded)?;
        Ok(hbs_wire::knowledge::project(
            self.ready.snapshot(),
            profile.as_ref().map(|p| &p.profile),
            bindings,
        ))
    }
    /// Substitute another selected source only for a private, combined review.
    pub fn with_edit(&mut self, id: DocumentId, text: Arc<TextDocument>) {
        if let Some(doc) = self.open.iter_mut().find(|doc| doc.id == id) {
            let changed = Arc::make_mut(doc);
            changed.text = text;
            changed.dirty = true;
        }
    }
    fn dirty_inputs(&self, except: &Path) -> Vec<hbs_files::InputFile> {
        self.open
            .iter()
            .filter(|d| d.dirty && d.path.as_ref() != except)
            .filter(|d| matches!(kind_of(&d.path), FileKind::Test | FileKind::DutProfile))
            .map(|d| hbs_files::InputFile {
                path: d.path.to_path_buf(),
                bytes: d.text.as_bytes().to_vec(),
                digest: hbs_files::digest(d.text.as_bytes()),
            })
            .collect()
    }
    /// Never changes a document or the shared input cache.
    pub fn compare(
        &self,
        root: &Path,
        root_document: &hbs_text::TextDocument,
        path: &Path,
        before: &hbs_text::TextDocument,
        after: &hbs_text::TextDocument,
    ) -> Result<hbs_plan::impact::PlanImpact, LayerReason> {
        self.compare_inputs(root, root_document, path, before, after)
            .map(|(impact, _)| impact)
    }
    /// Comparison and the ordered digests to which its after-side file indices refer.
    pub fn compare_inputs(
        &self,
        root: &Path,
        root_document: &hbs_text::TextDocument,
        path: &Path,
        before: &hbs_text::TextDocument,
        after: &hbs_text::TextDocument,
    ) -> Result<(hbs_plan::impact::PlanImpact, Vec<hbs_schema::Digest>), LayerReason> {
        let other = self.dirty_inputs(path);
        let bind = |candidate: &hbs_text::TextDocument| {
            let mut reader = self.beside.reader();
            let overlay = hbs_files::InputFile {
                path: path.to_owned(),
                bytes: candidate.as_bytes().to_vec(),
                digest: hbs_files::digest(candidate.as_bytes()),
            };
            for input in &other {
                reader.substitute(input);
            }
            reader.substitute(&overlay);
            crate::derived::review_plan(
                root,
                if root == path {
                    candidate
                } else {
                    root_document
                },
                &self.ready,
                self.context.dut.as_deref(),
                &mut reader,
            )
        };
        let (old, before_profile) = bind(before)?;
        let (new, after_profile) = bind(after)?;
        if root != path && old == new {
            return Ok((hbs_plan::impact::PlanImpact::default(), vec![]));
        }
        let registry = &self.ready.snapshot().registry;
        let mut impact = hbs_plan::impact::compare_plans(
            hbs_plan::impact::ImpactInput {
                plan: &old,
                registry,
                profile: before_profile.as_ref(),
            },
            hbs_plan::impact::ImpactInput {
                plan: &new,
                registry,
                profile: after_profile.as_ref(),
            },
        );
        review_delta::attribute(
            &mut impact,
            &old,
            &new,
            before,
            after,
            kind_of(path) == FileKind::Test,
        );
        Ok((impact, new.files().to_vec()))
    }
}

mod review_delta;

pub type ReviewRoots = Vec<(Arc<Path>, Arc<TextDocument>)>;
impl ReviewContext {
    /// A private set of executable test roots for resolving group and profile changes.
    /// File contents never enter the conversation snapshot through this path.
    pub fn roots(&self) -> Result<ReviewRoots, ReviewIssue> {
        let mut roots = std::collections::BTreeMap::new();
        for doc in &self.open {
            if kind_of(&doc.path) == FileKind::Test {
                roots.insert(doc.path.clone(), doc.text.clone());
            }
        }
        match self.project.as_ref() {
            ProjectState::Ready(snapshot) => {
                if snapshot.scan() != crate::ScanState::Complete {
                    return Err(ReviewIssue::new(
                        "Project scan is incomplete",
                        "프로젝트 탐색이 불완전함",
                        String::new(),
                    ));
                }
                for file in snapshot
                    .files()
                    .iter()
                    .filter(|f| snapshot.kind(f.entry) == Some(FileKind::Test))
                {
                    let entry = &snapshot.entries()[file.entry as usize];
                    let path: Arc<Path> = snapshot.root().join(&entry.path).into();
                    if let std::collections::btree_map::Entry::Vacant(entry) = roots.entry(path) {
                        let input = hbs_files::read_input_limited(
                            entry.key(),
                            None,
                            hbs_files::InputClass::Test.limits(),
                        )
                        .map_err(ReviewIssue::read)?;
                        let text = TextDocument::parse(&input.bytes).map_err(
                            |hbs_text::TextError::InvalidUtf8 { valid_up_to, .. }| {
                                ReviewIssue::new(
                                    "Invalid UTF-8 at byte",
                                    "잘못된 UTF-8 바이트 위치",
                                    format!("{} · {valid_up_to}", entry.key().display()),
                                )
                            },
                        )?;
                        entry.insert(Arc::new(text));
                    }
                }
            }
            ProjectState::NoFolder => {}
            _ => {
                return Err(ReviewIssue::new(
                    "Project scan unavailable",
                    "프로젝트 탐색을 쓸 수 없음",
                    String::new(),
                ));
            }
        }
        Ok(roots.into_iter().collect())
    }
    pub fn check_review_data(
        &self,
        path: &Path,
        base: &TextDocument,
        text: &TextDocument,
    ) -> Result<Vec<hbs_schema::language::LocalizedText>, ReviewIssue> {
        let kind = kind_of(path);
        if kind == FileKind::Test {
            return Ok(Vec::new());
        }
        let diagnostics =
            |text: &TextDocument| -> Result<Vec<hbs_schema::Diagnostic>, ReviewIssue> {
                let tree = parse_toml(text.as_bytes()).map_err(ReviewIssue::toml)?;
                let ds = if kind == FileKind::DriverDescriptor {
                    hbs_bench::descriptor::decode_descriptor(
                        &tree,
                        self.ready.snapshot().registry.units(),
                    )
                    .diagnostics
                } else if let Language::Toml(decoder) = language(kind) {
                    crate::derived::toml_findings(
                        decoder,
                        path,
                        &tree,
                        &self.ready,
                        &self.project,
                        &mut self.beside.reader(),
                    )
                    .0
                    .into_iter()
                    .map(|f| f.diagnostic)
                    .collect()
                } else {
                    return Err(ReviewIssue::new(
                        "Unknown source type",
                        "알 수 없는 원문 형식",
                        path.display().to_string(),
                    ));
                };
                Ok(ds
                    .into_iter()
                    .filter(|d| {
                        matches!(
                            d.severity,
                            hbs_schema::Severity::Error | hbs_schema::Severity::Unresolved
                        )
                    })
                    .collect())
            };
        let old = diagnostics(base)?;
        let new = diagnostics(text)?;
        let changes = hbs_text::changed_lines(base, text).map_err(
            |hbs_text::CompareError::OverLimit {
                 old_lines,
                 new_lines,
             }| {
                ReviewIssue::new(
                    "Unavailable (comparison limit exceeded)",
                    "쓸 수 없음(비교 한도를 넘음)",
                    format!("{old_lines} × {new_lines}"),
                )
            },
        )?;
        Ok(new
            .into_iter()
            .filter(|d| {
                review_delta::old_range(&changes, d.range).is_none_or(|range| {
                    !old.iter().any(|o| {
                        o.range == range
                            && o.kind == d.kind
                            && o.severity == d.severity
                            && o.words() == d.words()
                    })
                })
            })
            .map(|d| {
                hbs_schema::language::LocalizedText::render(|lang| d.message_in(lang).to_owned())
            })
            .collect())
    }
}

/// A product explanation and the original location or source value for review.
pub struct ReviewIssue {
    pub label: hbs_schema::language::Phrase,
    pub raw: String,
}
impl ReviewIssue {
    fn new(en: &'static str, ko: &'static str, raw: String) -> Self {
        Self {
            label: hbs_schema::language::Phrase::new(en, ko),
            raw,
        }
    }
    fn toml(e: hbs_files::TomlError) -> Self {
        match e {
            hbs_files::TomlError::InvalidUtf8 { valid_up_to } => Self::new(
                "Invalid UTF-8 at byte",
                "잘못된 UTF-8 바이트 위치",
                valid_up_to.to_string(),
            ),
            hbs_files::TomlError::Syntax { range, detail, .. } => Self::new(
                "Invalid TOML",
                "TOML 문법 오류",
                match range {
                    Some(r) => format!("{}..{} · {detail}", r.start, r.end),
                    None => detail,
                },
            ),
        }
    }
    fn read(e: hbs_files::InputError) -> Self {
        match e {
            hbs_files::InputError::Read { path, detail } => Self::new(
                "Cannot read test input",
                "테스트 입력을 읽지 못함",
                format!("{} · {detail}", path.display()),
            ),
            // The limit in the caption's two languages; the raw part is the file (and its line)
            // with the size over the limit, in no language (package FU-LIM).
            hbs_files::InputError::Limit { path, exceeded } => match exceeded {
                hbs_files::InputLimitExceeded::Bytes { size, limit } => Self::new(
                    "Unavailable (input limit): file size",
                    "쓸 수 없음(입력 한도): 파일 크기",
                    format!("{} · {size} > {limit}", path.display()),
                ),
                hbs_files::InputLimitExceeded::Line { line, size, limit } => Self::new(
                    "Unavailable (input limit): line length",
                    "쓸 수 없음(입력 한도): 줄 길이",
                    format!("{}:{line} · {size} > {limit}", path.display()),
                ),
            },
            hbs_files::InputError::PathForm { text } => {
                Self::new("Invalid path", "잘못된 경로", text)
            }
            hbs_files::InputError::DigestMismatch {
                path,
                expected,
                actual,
            } => Self::new(
                "Input digest mismatch",
                "입력 다이제스트가 다름",
                format!("{} · {} / {}", path.display(), expected.hex(), actual.hex()),
            ),
        }
    }
}

#[cfg(test)]
mod layer_reason_paths {
    use super::*;

    /// Review FU3 A-F4 (b): every location a layer's reason names goes through the caller's
    /// `show`, the procedure file whose path is not Unicode too, in both languages. Catches a
    /// branch that writes the path itself (`path.display()`): an AI operation's words would carry
    /// the absolute path.
    #[test]
    fn every_location_of_a_layer_reason_is_the_callers_to_name() {
        let path: Arc<Path> = Path::new(r"C:\EXAMPLE\outside\duts\proc.hbt").into();
        let reasons = [
            ProcedureProblem::NotUnicode { path: path.clone() },
            ProcedureProblem::NotText {
                path: path.clone(),
                valid_up_to: 3,
                excerpt: None,
            },
            ProcedureProblem::Input(hbs_files::InputError::Read {
                path: path.to_path_buf(),
                detail: "EXAMPLE system text".into(),
            }),
        ];
        for problem in reasons {
            let reason = LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(problem));
            for language in hbs_schema::language::Language::ALL {
                let shown = layer_reason_with_paths(&reason, language, &|_| "SHOWN".into());
                assert!(shown.contains("SHOWN"), "{shown}");
                assert!(!shown.contains("outside"), "{shown}");
            }
        }
    }
}
