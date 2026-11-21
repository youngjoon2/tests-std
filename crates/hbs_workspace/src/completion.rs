//! The completion list of the analysis service (contract 27 row b; S2-CG plan 4.2, 4.3 item
//! 23; `hbs_workspace.md` 27.33). The candidates and their order are contract 25's
//! (`hbs_plan::complete`); this crate maps them and reorders and filters nothing.
//!
//! The answer is worked out on the background executor (`answer`): the closure of the
//! document's imports (`hbs_plan::close_imports`, read with `hbs_files::read_import` from the
//! saved bytes), the command files of the pack groups, the registry, no profile (package S2-G8;
//! S2-G11 adds it), then the mapping of each candidate to an item.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use hbs_catalog::{CommandLookup, CommandOrigin, Generation, Registry, TypeLookup};
use hbs_files::{ImportRead, read_import};
use hbs_plan::{
    Candidate, CandidateKind, CompletionInput, ImportSource, RootFile, SourceFile, close_imports,
    complete,
};
use hbs_schema::TypeName;
use hbs_script::Script;
use hbs_text::{Patch, Revision, TextDocument};

use crate::DocumentId;
use crate::analysis::PackNote;
use crate::registry::RegistryReady;

/// The number `Analysis::complete` answers with. The one `AnalysisEvent::Completions` that
/// answers the request carries it.
///
/// There is no public constructor. A number is never reused in one `Analysis`.
///
/// ```compile_fail
/// let request = hbs_workspace::CompletionRequest(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CompletionRequest(u64);

impl CompletionRequest {
    /// The number with this raw value. Inside the crate only: the analysis service numbers its
    /// requests.
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// The pack of the declaration a completion item names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemPack {
    /// The item names no declaration of a pack: a keyword, a role, a `$` reference, a group of
    /// a file or a procedure, a unit of the product table.
    NoPack,
    /// The item names a declaration of this pack: a type, a group command, a unit a pack
    /// declares. The state is the registry's; a consumer shows it beside the item unless it is
    /// `Product` or `Enabled` (S2-CG plan 4.3 item 16).
    Pack(PackNote),
    /// The item names a declaration of a type (a member, an argument, an enumeration word) and
    /// contract 25 does not name the type (S2-CG plan B-5 (b) is open): its pack is not known
    /// and is never shown as enabled.
    NotNamed,
}

/// One candidate of contract 25 as the menu shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: Arc<str>,
    pub kind: CandidateKind,
    /// The declaration's help; `None` is "제공 안 됨".
    pub help: Option<Arc<str>>,
    pub pack: ItemPack,
    /// Against `CompletionList::revision`, ascending by range; applied together as one
    /// history step.
    pub patches: Arc<[Patch]>,
}

/// The answer to one completion request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionList {
    pub request: CompletionRequest,
    pub document: DocumentId,
    /// The revision the request named; a consumer drops a list of another revision.
    pub revision: Revision,
    /// The registry the candidates bound against; a consumer drops a list of another
    /// generation.
    pub registry: Option<Generation>,
    /// The caret the request named.
    pub offset: usize,
    /// At most `COMPLETION_ITEMS_MAX`, in contract 25's order.
    pub items: Arc<[CompletionItem]>,
    /// How many candidates contract 25 left out past its bound (`Completion::omitted`).
    pub left_out: usize,
}

/// One written import as the reader of a closure is asked for it: the path of the importing
/// file and the path as written.
pub(crate) type ImportAsk = (String, String);

/// What the reader of the closures answered, for one workspace input generation (27.31 item 7:
/// the files beside a document are read when the input generation changes, not on every
/// keystroke). A new generation starts empty; nothing else empties it. Copies share the table.
#[derive(Clone, Debug)]
pub(crate) struct ImportCache {
    generation: u64,
    read: Arc<HashMap<ImportAsk, Arc<ImportSource>>>,
}

impl ImportCache {
    /// An empty table for input generation `generation`.
    pub(crate) fn new(generation: u64) -> ImportCache {
        ImportCache {
            generation,
            read: Arc::new(HashMap::new()),
        }
    }

    /// The input generation of the table.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Adds what an answer read with the table of `generation`. A table of another generation
    /// takes nothing: those reads may be of bytes saved over since.
    pub(crate) fn learn(&mut self, generation: u64, read: Vec<(ImportAsk, Arc<ImportSource>)>) {
        if generation != self.generation || read.is_empty() {
            return;
        }
        let mut table = (*self.read).clone();
        table.extend(read);
        self.read = Arc::new(table);
    }
}

/// One completion request waiting for its answer: what it asked and the registry it binds
/// against, taken when it was asked (27.33 item 2: the answer is the one of `base`).
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub(crate) request: CompletionRequest,
    pub(crate) document: DocumentId,
    pub(crate) base: Revision,
    pub(crate) offset: usize,
    /// The document at `base`.
    pub(crate) text: Arc<TextDocument>,
    /// The document's path as it was opened: the importing file of its imports.
    pub(crate) path: Arc<Path>,
    pub(crate) registry: RegistryReady,
}

/// The answer to `asked` (27.33 items 3 to 6), with `script` the parse of `asked.text` from the
/// analysis of that revision; `None` when no analysis parses it, and the answer parses it once.
/// Blocking: it reads the imports the table does not hold. The second value is what it read,
/// for the table of the analysis service.
pub(crate) fn answer(
    asked: &Asked,
    script: Option<Arc<Script>>,
    imports: &ImportCache,
) -> (CompletionList, Vec<(ImportAsk, Arc<ImportSource>)>) {
    let script = script.unwrap_or_else(|| Arc::new(hbs_script::parse(&asked.text)));
    let digest = hbs_files::digest(asked.text.as_bytes());
    let mut learned = Vec::new();
    // A path that is not Unicode cannot be the importing file of `close_imports` (its reader
    // names files by text): such a document's imports are not read and its own groups are the
    // only file groups.
    let closure = asked.path.to_str().map(|path| {
        let mut reader = |importing: &str, written: &str| -> ImportSource {
            let ask = (importing.to_owned(), written.to_owned());
            if let Some(known) = imports.read.get(&ask) {
                return (**known).clone();
            }
            let source = Arc::new(import_source(read_import(Path::new(importing), written)));
            let answer = (*source).clone();
            learned.push((ask, source));
            answer
        };
        close_imports(
            RootFile {
                path,
                document: &asked.text,
                script: &script,
                digest: &digest,
            },
            &mut reader,
        )
    });
    let mut files: Vec<SourceFile<'_>> = match &closure {
        Some(closure) => closure.files(),
        None => vec![SourceFile::new(&asked.text, &script, &digest)],
    };
    let ready = &asked.registry;
    let mut pack_groups = Vec::with_capacity(ready.pack_groups().len());
    for group in ready.pack_groups().iter() {
        pack_groups.push((group.id.clone(), files.len()));
        files.push(SourceFile::new(
            &group.document,
            &group.script,
            &group.digest,
        ));
    }
    let registry: &Registry = &ready.snapshot().registry;
    let completion = complete(&CompletionInput {
        files: &files,
        file: 0,
        offset: asked.offset,
        pack_groups: &pack_groups,
        registry,
        dut: None,
    });
    let items = completion
        .candidates
        .into_iter()
        .map(|candidate| item(candidate, registry))
        .collect();
    let list = CompletionList {
        request: asked.request,
        document: asked.document,
        revision: asked.base,
        registry: Some(ready.snapshot().generation),
        offset: asked.offset,
        items,
        left_out: completion.omitted,
    };
    (list, learned)
}

/// What `read_import` read, as the reader of `close_imports` answers it.
fn import_source(read: ImportRead) -> ImportSource {
    match read {
        ImportRead::File { path, file } => ImportSource::File {
            // The formed path is the importing file's folder joined with the written segments:
            // both are Unicode, so the text is the whole path.
            path: path.to_string_lossy().into_owned(),
            bytes: file.bytes,
            digest: file.digest,
        },
        ImportRead::Missing => ImportSource::Missing,
        ImportRead::CaseMismatch { on_disk } => ImportSource::CaseMismatch { on_disk },
        ImportRead::NotText { .. } => ImportSource::NotText,
        ImportRead::PathForm { text } => ImportSource::PathForm { text },
        ImportRead::Unreadable { detail, .. } => ImportSource::Unreadable { detail },
    }
}

/// One candidate of contract 25 as an item, with the pack of the declaration it names.
fn item(candidate: Candidate, registry: &Registry) -> CompletionItem {
    let pack = item_pack(candidate.kind, &candidate.label, registry);
    CompletionItem {
        label: Arc::from(candidate.label),
        kind: candidate.kind,
        help: candidate.help.map(Arc::from),
        pack,
        patches: candidate.patches.into(),
    }
}

/// The pack of the declaration an item names (27.33 item 5): found in the registry from the
/// candidate's kind and label only.
fn item_pack(kind: CandidateKind, label: &str, registry: &Registry) -> ItemPack {
    match kind {
        CandidateKind::Type => {
            let pack = TypeName::new(label).and_then(|name| match registry.lookup(&name) {
                TypeLookup::Found(found) => registry.pack_of_type(&found.id),
                TypeLookup::Missing | TypeLookup::Ambiguous(_) => None,
            });
            match pack {
                Some(pack) => ItemPack::Pack(PackNote {
                    pack: pack.id.clone(),
                    state: pack.state,
                }),
                None => ItemPack::NoPack,
            }
        }
        CandidateKind::Group => {
            let found = TypeName::new(label).and_then(|name| match registry.command(&name) {
                CommandLookup::Found(command) => match &command.origin {
                    CommandOrigin::Pack(pack) => Some(pack.clone()),
                    CommandOrigin::Type(_)
                    | CommandOrigin::ProjectFile
                    | CommandOrigin::DutProcedure => None,
                },
                CommandLookup::Missing | CommandLookup::Ambiguous(_) => None,
            });
            match found {
                Some(pack) => pack_of(registry, &pack),
                None => ItemPack::NoPack,
            }
        }
        CandidateKind::Unit => match registry
            .pack_units()
            .iter()
            .find(|(_, declared)| declared.symbol == label)
        {
            Some((pack, _)) => pack_of(registry, pack),
            None => ItemPack::NoPack,
        },
        CandidateKind::Member | CandidateKind::Argument | CandidateKind::Word => ItemPack::NotNamed,
        // `Keyword`, `Role`, `DutValue`, `Reference`, and the kinds a later contract 25 adds:
        // "그 밖" of the table of 27.33 item 5.
        _ => ItemPack::NoPack,
    }
}

/// The pack `id` of the registry with its state. A pack the registry does not list among its
/// selected packs has no state to show: the item is not shown as allowed (`NotNamed`).
fn pack_of(registry: &Registry, id: &TypeName) -> ItemPack {
    match registry
        .packs()
        .iter()
        .find(|pack| pack.selected && pack.id == *id)
    {
        Some(pack) => ItemPack::Pack(PackNote {
            pack: pack.id.clone(),
            state: pack.state,
        }),
        None => ItemPack::NotNamed,
    }
}
