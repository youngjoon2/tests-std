//! The analysis of open documents (contract 27 row b; S2-CG plan 4.2 "analysis", 4.3 items 18
//! to 24; `hbs_workspace.md` 27.31 to 27.34).
//!
//! `Analysis` schedules the pure functions of contracts 22, 23 and 25 on the background
//! executor for each open document and publishes the result keyed by what it was made from:
//! the revision, the registry generation, the workspace input generation and the context
//! generation (S2-CG plan G-11). It parses nothing itself and reorders nothing.
//!
//! Package S2-G8 wrote the text layer, the key, the schedule, the fixes and the completion
//! without a profile. The registry and bench layers answer `NotInThisStage` until package
//! S2-G11 (`hbs_workspace.md` 27.37).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, EventEmitter, Subscription};
use hbs_catalog::{Generation, PackState};
use hbs_files::{ChainError, FileKind, TomlError, kind_of};
use hbs_plan::Plan;
use hbs_schema::{Diagnostic, Digest, Name, TypeName};
use hbs_script::{FixRefusal, Script};
use hbs_text::{ByteRange, LineId, Patch, Revision, TextDocument};

use crate::completion::{self, Asked, CompletionList, CompletionRequest, ImportCache};
use crate::registry::{
    FileFindings, ProjectFileState, Registries, RegistryEvent, RegistryReady, RegistryState,
};
use crate::schedule::Schedule;
use crate::text_layer::{Language, TextLayer, language};
use crate::{
    ContextEvent, DocumentEvent, DocumentId, DocumentSnapshot, Documents, Project, ProjectEvent,
    TestKey, WorkspaceContext,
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
    /// The layer is not in this stage yet: the registry and bench layers of a `.hbt` document
    /// and the registry layer of a TOML document, until package S2-G11 writes them and removes
    /// this variant (S2-CG plan G-1).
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
    documents: Entity<Documents>,
    /// The services whose events this service follows, held as long as it lives.
    _project: Entity<Project>,
    _registries: Entity<Registries>,
    _context: Entity<WorkspaceContext>,
    /// The subscriptions to the events of the four services (27.31 item 1).
    _events: [Subscription; 4],
    /// The open documents, in the order this service first saw each.
    open: Vec<Open>,
    schedule: Schedule<DocumentId, AnalysisKey>,
    /// The completions that wait for the parse of a running analysis, by its job number.
    attached: HashMap<u64, Vec<Asked>>,
    next_job: u64,
    next_request: u64,
    /// The registry supply's state, as its last event carried it.
    registry: Arc<RegistryState>,
    /// The workspace input generation, as the project's last `InputsChanged` carried it.
    inputs: u64,
    /// The context generation, as the context's last `Changed` carried it.
    context: u64,
    /// What the closures of completion read, for the current input generation.
    imports: ImportCache,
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
    /// The key last asked for: what the current inputs make.
    wanted: AnalysisKey,
    published: Option<Arc<DocumentAnalysis>>,
    /// The job number and the revision of the analysis that runs.
    running: Option<(u64, Revision)>,
    /// The completions that wait for the parse of the revision of the waiting key.
    asked: Vec<Asked>,
}

/// One analysis to make on the background executor.
struct Job {
    key: AnalysisKey,
    kind: FileKind,
    text: Arc<TextDocument>,
    /// A published analysis of the same revision, whose text layer is taken as it is.
    reuse: Option<Arc<DocumentAnalysis>>,
}

impl Job {
    /// The analysis of the job (27.32): the text layer, and the state of the other two
    /// layers, which package S2-G11 makes.
    fn run(self) -> DocumentAnalysis {
        let language = language(self.kind);
        let text = match &self.reuse {
            Some(published) => TextLayer::from_analysis(published),
            None => TextLayer::of(&self.text, language),
        };
        let stage = || LayerState::Unavailable(LayerReason::NotInThisStage);
        let other = || LayerState::Unavailable(LayerReason::NotThisKind);
        let layers = match language {
            Language::Script => [LayerState::Done, stage(), stage()],
            Language::Toml => [LayerState::Done, stage(), other()],
            Language::Unread => [other(), other(), other()],
        };
        DocumentAnalysis {
            key: self.key,
            kind: self.kind,
            script: text.script,
            not_toml: text.not_toml,
            tokens: text.tokens,
            outline: text.outline,
            indent_unit: text.indent_unit,
            findings: text.findings,
            layers,
            inputs: Arc::from([]),
            pack_notes: Arc::from([]),
            plan: None,
        }
    }
}

/// The registry a document binds against (27.31 item 3): the one of `Ready` or of
/// `Loading { previous: Some }`, unless the project file cannot be used (27.30 item 3).
fn usable(state: &RegistryState) -> Result<&RegistryReady, LayerReason> {
    let ready = match state {
        RegistryState::Ready(ready)
        | RegistryState::Loading {
            previous: Some(ready),
        } => ready,
        RegistryState::Loading { previous: None } => return Err(LayerReason::RegistryLoading),
    };
    match ready.project_file() {
        ProjectFileState::NoFolder | ProjectFileState::NotFound | ProjectFileState::Read(_) => {
            Ok(ready)
        }
        ProjectFileState::SearchFailed(_) | ProjectFileState::Problem { .. } => {
            Err(LayerReason::ProjectFile)
        }
    }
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
                    analysis.imports = ImportCache::new(*inputs);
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
                analysis.context = snapshot.generation;
                analysis.refresh(cx);
            }),
        ];
        let inputs = project.read(cx).inputs();
        let registry = registries.read(cx).state();
        let generation = context.read(cx).snapshot().generation;
        let ids = documents.read(cx).ids();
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
            context: generation,
            imports: ImportCache::new(inputs),
        };
        for id in ids {
            analysis.track(id, cx);
        }
        analysis
    }

    /// The published analysis of `id`; `None`: not analysed yet (never "nothing found").
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentAnalysis>> {
        self.find(id)?.published.clone()
    }

    /// The values `freshness` compares the published key of `id` against; `None` while the
    /// service holds no state for `id` (not open).
    pub fn now(&self, id: DocumentId) -> Option<Now> {
        let open = self.find(id)?;
        let key = self.key_of(open.id, open.revision, open.kind);
        Some(Now {
            revision: key.revision,
            registry: key.registry,
            inputs: key.inputs,
            context: key.context,
        })
    }

    /// The files of the published analysis of `id` that are open with unsaved edits.
    ///
    /// Not in this stage yet: no analysis reads a file beside its document, so there are none
    /// (package S2-G11).
    pub fn unsaved_inputs(&self, _id: DocumentId) -> Arc<[Arc<Path>]> {
        Arc::from([])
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
            request,
            document: id,
            base,
            offset,
            text: Arc::clone(&open.text),
            path: Arc::clone(&open.path),
            registry,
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
            .is_some_and(|key| key.revision == base)
        {
            self.open[index].asked.push(asked);
        } else {
            self.answer(asked, None, cx);
        }
        Ok(request)
    }

    fn find(&self, id: DocumentId) -> Option<&Open> {
        self.open.iter().find(|open| open.id == id)
    }

    fn index(&self, id: DocumentId) -> Option<usize> {
        self.open.iter().position(|open| open.id == id)
    }

    /// The key the current inputs make for a document (27.31 item 3): its revision, the
    /// registry it binds against when its language has a registry layer, the input
    /// generation, the context generation.
    fn key_of(&self, document: DocumentId, revision: Revision, kind: FileKind) -> AnalysisKey {
        let registry = match language(kind) {
            Language::Script | Language::Toml => usable(&self.registry)
                .ok()
                .map(|ready| ready.snapshot().generation),
            Language::Unread => None,
        };
        AnalysisKey {
            document,
            revision,
            registry,
            inputs: self.inputs,
            context: self.context,
        }
    }

    fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        match event {
            DocumentEvent::Opened { id, .. } | DocumentEvent::Created { id, .. } => {
                self.track(*id, cx);
            }
            DocumentEvent::Changed { id, snapshot } => self.changed(*id, snapshot, cx),
            DocumentEvent::Closed { id } => self.closed(*id, cx),
            DocumentEvent::OpenFailed { .. }
            | DocumentEvent::Saved { .. }
            | DocumentEvent::SaveFailed { .. }
            | DocumentEvent::CreateFailed { .. }
            | DocumentEvent::Reloaded { .. }
            | DocumentEvent::ReloadFailed { .. } => {}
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
        let wanted = self.key_of(id, snapshot.revision, kind);
        self.open.push(Open {
            id,
            path: Arc::clone(&snapshot.path),
            kind,
            text: Arc::clone(&snapshot.text),
            revision: snapshot.revision,
            wanted,
            published: None,
            running: None,
            asked: Vec::new(),
        });
        self.schedule.want(id, wanted);
        self.pump(cx);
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
        let key = self.key_of(id, snapshot.revision, self.open[index].kind);
        self.want(index, key, cx);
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
    /// the context): every document whose key it changes is stale at once and its analysis is
    /// asked for again (27.31 item 5).
    fn refresh(&mut self, cx: &mut Context<Self>) {
        for index in 0..self.open.len() {
            let open = &self.open[index];
            let key = self.key_of(open.id, open.revision, open.kind);
            if key == open.wanted {
                continue;
            }
            if open.published.is_some() {
                cx.emit(AnalysisEvent::Stale { id: open.id });
            }
            self.want(index, key, cx);
        }
        self.pump(cx);
    }

    /// Asks the schedule for an analysis of the document at `index` with `key`. The completions
    /// that waited for the parse of the waiting key's revision follow that parse: they keep
    /// waiting when the new waiting key has the same revision, wait for the running analysis
    /// when it has it, and are answered with a parse of their own otherwise.
    fn want(&mut self, index: usize, key: AnalysisKey, cx: &mut Context<Self>) {
        let open = &mut self.open[index];
        open.wanted = key;
        let id = open.id;
        self.schedule.want(id, key);
        let open = &mut self.open[index];
        let Some(base) = open.asked.first().map(|asked| asked.base) else {
            return;
        };
        if self
            .schedule
            .waiting(id)
            .is_some_and(|waiting| waiting.revision == base)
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
        while let Some((id, key)) = self.schedule.next() {
            self.start(id, key, cx);
        }
    }

    /// Starts the analysis of `id` with `key` on the background executor. The key the schedule
    /// gives is the waiting one, whose revision is the document's current one: every new
    /// revision replaces what waits.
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
        let work = Job {
            key,
            kind: open.kind,
            text: Arc::clone(&open.text),
            reuse: open
                .published
                .as_ref()
                .filter(|published| published.key.revision == key.revision)
                .cloned(),
        };
        let working = cx.background_spawn(async move { work.run() });
        // `update` answers `None` when the service was released before the analysis ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let analysis = working.await;
            this.update(cx, |this, cx| this.finish(id, job, analysis, cx))
                .ok()
        })
        .detach();
    }

    /// An analysis ended (27.31 item 4): the completions that waited for its parse are
    /// answered with it, and it is published when the document's revision is still its key's.
    /// Otherwise it is dropped. Then the waiting analyses start.
    fn finish(
        &mut self,
        id: DocumentId,
        job: u64,
        analysis: DocumentAnalysis,
        cx: &mut Context<Self>,
    ) {
        self.schedule.finished(id);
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
                open.published = Some(Arc::clone(&analysis));
                cx.emit(AnalysisEvent::Updated { id, analysis });
            }
        }
        self.pump(cx);
    }

    /// Works out the answer to `asked` on the background executor and emits it (27.33 item 2).
    /// `script` is the parse of its revision when an analysis made one.
    fn answer(&mut self, asked: Asked, script: Option<Arc<Script>>, cx: &mut Context<Self>) {
        let imports = self.imports.clone();
        let generation = imports.generation();
        let working =
            cx.background_spawn(async move { completion::answer(&asked, script, &imports) });
        // `update` answers `None` when the service was released before the answer was made.
        cx.spawn(async move |this, cx| -> Option<()> {
            let (list, read) = working.await;
            this.update(cx, |this, cx| {
                this.imports.learn(generation, read);
                cx.emit(AnalysisEvent::Completions(Arc::new(list)));
            })
            .ok()
        })
        .detach();
    }
}
