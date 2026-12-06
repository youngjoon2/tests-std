//! The registry and bench layers of an analysis, the derived plan, the files read beside the
//! document and the packs it uses (`hbs_workspace.md` 27.32; package S2-G11). Pure but for the
//! reads of a [`Reader`], and blocking: the analysis service and the completion run it on the
//! background executor.
//!
//! This crate binds, decodes and orders nothing itself: the binding is contract 25's
//! (`hbs_plan::assemble`, `build_assembled`, `close_imports`, `listed_profiles`), the profile
//! chain and the import reads are `hbs_files`'s, the decoders those of contracts 23 and 24. The
//! layers are told apart by binding twice (27.38 reading 5): the registry layer is what the
//! binding without a profile adds to the parse, the bench layer what the binding with the
//! context's profile adds to the binding without one.
//!
//! The bench layer gives the plan what the command line's loader gives it (`hbs_cli.md` 20.4
//! A6, A8, A10; judgments D-19, D-21, D-22): every procedure file of every layer of the
//! context's profile and of each profile a `duts` line names, each with the closure of its
//! imports, put together by the one function the loader calls (`hbs_plan::assemble`, package
//! FX-GEN-W2); a named profile that is not there is left out of the input and one that cannot
//! be used is `Listed::NotLoaded` with its reason in both languages, so the plan says both on
//! the name and the layer runs. The completion, the structural editor's check and the saved run
//! inputs put their input together with the same read ([`read_bench`]) and the same function
//! ([`assembled`]).

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_bench::{
    DutLayer, DutProfile, decode_bench, decode_dut_layer, decode_manifest, decode_project,
    decode_sim_model, resolve_profile,
};
use hbs_catalog::{CommandLookup, CommandOrigin, PackState, Registry, TypeLookup, decode_type};
use hbs_files::{
    ChainError, FileKind, InputClass, InputFile, PROFILE_CHAIN_MAX, TomlError, excerpt, parse_toml,
    profile_beside, profile_name_of, resolve_sibling,
};
use hbs_plan::{
    Assembly, Closure, ImportTarget, ListedSource, OfferedGroup, Plan, ProfileProcedures,
    ReachError, RootFile, Selection, SourceFile, build_assembled, close_imports, listed_profiles,
};
use hbs_schema::language::LocalizedText;
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, Name, Severity, Tree, TreeEntry,
    TreeKind, TypeName, UnitTable,
};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::{ByteRange, LineId, TextDocument, TextError};

use crate::ProjectState;
use crate::analysis::{
    AnalysisInput, CheckLayer, Finding, FixState, LayerReason, LayerState, PackNote,
    ProcedureProblem, ProfileProblem, listed_reason,
};
use crate::beside::Reader;
use crate::project::ScanState;
use crate::registry::{FileFindings, ProjectFileState, RegistryReady};
use crate::text_layer::Decoder;

/// Whether the imports of the document at `path` cannot be read: its path is not Unicode and
/// `script` has an `import` line (the lines `close_imports` follows, at file level). The reader
/// of `close_imports` names files by text, so such a path cannot be the importing file; a
/// document without an `import` line reads nothing beside it and binds as it is
/// (`hbs_workspace.md` 27.42 item 2).
pub(crate) fn imports_unreadable(path: &Path, script: &Script) -> bool {
    path.to_str().is_none()
        && script
            .nodes
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Import(_)))
}

/// The closure of the imports of the document at `path` (27.32 item 1, 27.33 item 3): each
/// import read by `reader` from the saved bytes (`hbs_files::read_import`, OD-34 (a)). A path
/// that is not Unicode cannot be the importing file of `close_imports` (its reader names files
/// by text): such a document's imports are not read (`None`), and its own groups are the only
/// file groups. The layers of such a document with an `import` line do not run
/// ([`imports_unreadable`]); the completion offers its own groups.
pub(crate) fn closure<'a>(
    path: &'a Path,
    document: &'a TextDocument,
    script: &'a Script,
    digest: &'a Digest,
    reader: &mut Reader<'_>,
) -> Option<Closure<'a>> {
    let path = path.to_str()?;
    let mut read = |importing: &str, written: &str| reader.import(importing, written);
    Some(close_imports(
        RootFile {
            path,
            document,
            script,
            digest,
        },
        &mut read,
    ))
}

/// The files of a plan input that `closure` gives: the document first, then the files its
/// imports reach; the document alone when its imports are not read.
pub(crate) fn files_of<'a>(
    closure: Option<&'a Closure<'a>>,
    document: &'a TextDocument,
    script: &'a Script,
    digest: &'a Digest,
) -> Vec<SourceFile<'a>> {
    match closure {
        Some(closure) => closure.files(),
        None => vec![SourceFile::new(document, script, digest)],
    }
}

/// A DUT profile resolved from its chain (27.32 item 1: `hbs_files::read_profile_chain`,
/// `hbs_bench::decode_dut_layer` with the registry's unit table and the name each file's name
/// gives, `resolve_profile`).
pub(crate) struct LoadedProfile {
    pub(crate) profile: DutProfile,
    /// Each file of the chain, leaf first: its name by its file name, its path, its digest.
    layers: Vec<(String, PathBuf, Digest)>,
    /// The `procedures` each layer writes, leaf first, with the file of that layer: a layer that
    /// writes none has no entry (judgment D-22, `hbs_cli.md` 20.4 A6).
    procedures: Vec<(PathBuf, String)>,
}

impl LoadedProfile {
    /// The file of the layer that wrote an item whose ancestor is `source`
    /// (`DutProfile::source_of`): the leaf's when `source` is `None` (`hbs_cli.md` 20.4,
    /// "조상이 쓴 경로").
    pub(crate) fn layer_of(&self, source: Option<&hbs_schema::Name>) -> &Path {
        let found = match source {
            None => self.layers.first(),
            Some(name) => self
                .layers
                .iter()
                .find(|(layer, ..)| layer.as_str() == name.as_str()),
        };
        match found {
            Some((_, path, _)) => path,
            None => unreachable!(
                "the resolved profile names a layer its chain does not hold: {source:?}"
            ),
        }
    }
}

/// One file of a profile's procedures: a procedure file, or a file its imports reach, read and
/// parsed.
pub(crate) struct ProcedureFile {
    path: PathBuf,
    digest: Digest,
    document: TextDocument,
    script: Script,
    /// Its `import` lines resolved; a `File` target counts from the procedure file of its
    /// [`ProcedureFiles`] (index 0), as `hbs_plan::ProfileProcedures` takes a layer's files.
    imports: Vec<(LineId, ImportTarget)>,
}

impl ProcedureFile {
    /// The file's path as read (package UXR-NAV: the place of a declaration in it).
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The file as one file of a layer of `hbs_plan::ProfileProcedures`: its imports count from
    /// the layer's procedure file (`assemble` places them).
    fn source(&self) -> SourceFile<'_> {
        SourceFile {
            document: &self.document,
            script: &self.script,
            digest: &self.digest,
            imports: self.imports.clone(),
        }
    }

    /// The file as a run input: its path, its bytes, its digest.
    pub(crate) fn input_file(&self) -> InputFile {
        InputFile {
            path: self.path.clone(),
            bytes: self.document.as_bytes().to_vec(),
            digest: self.digest.clone(),
        }
    }
}

/// A procedure file and the files its `import` lines reach, in the order read: the procedure
/// file's import closure, read as a test file's is (judgment D-22, `hbs_cli.md` 20.4 A6, A7).
pub(crate) struct ProcedureFiles {
    pub(crate) procedure: ProcedureFile,
    pub(crate) reached: Vec<ProcedureFile>,
}

impl ProcedureFiles {
    /// The procedure file, then the files it reaches.
    pub(crate) fn files(&self) -> impl Iterator<Item = &ProcedureFile> {
        std::iter::once(&self.procedure).chain(&self.reached)
    }
}

/// A DUT profile with its procedure files, nearest layer first, each with the files its imports
/// reach: what the plan is given for a profile (`hbs_cli.md` 20.4 A4, A6).
pub(crate) struct ProfileInput {
    pub(crate) loaded: LoadedProfile,
    pub(crate) procedures: Vec<ProcedureFiles>,
}

/// The profile chain at `leaf`, read by `reader` and resolved with `units`. A chain that cannot
/// be read is `Chain`; findings with an error of a layer or of the resolution are `Findings`,
/// with every file of the chain that has a finding (the resolution's are the leaf's). A profile
/// whose findings are warnings only is used.
pub(crate) fn load_profile(
    leaf: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
) -> Result<LoadedProfile, ProfileProblem> {
    let chain = reader.chain(leaf);
    let chain = match &*chain {
        Ok(chain) => chain,
        Err(error) => return Err(ProfileProblem::Chain(error.clone())),
    };
    let mut layers = Vec::with_capacity(chain.files.len());
    let mut found: Vec<(PathBuf, Vec<Diagnostic>, Arc<str>)> = Vec::new();
    let mut decoded = Vec::with_capacity(chain.files.len());
    // The `procedures` each decoded layer writes, with its file.
    let mut procedures = Vec::new();
    let mut whole = true;
    for file in &chain.files {
        let name = profile_name_of(&file.path)
            .map_err(|error| ProfileProblem::Chain(ChainError::Input(error)))?;
        let tree = parse_toml(&file.bytes)
            .map_err(|error| ProfileProblem::Chain(chain_toml(&file.path, &file.bytes, error)))?;
        let layer = decode_dut_layer(&tree, units, Some(&name));
        // `parse_toml` took the bytes as UTF-8, so the text is all of them.
        let text: Arc<str> = Arc::from(String::from_utf8_lossy(&file.bytes).as_ref());
        found.push((file.path.clone(), layer.diagnostics, text));
        match layer.value {
            Some(layer) => {
                if let Some(written) = layer.procedures() {
                    procedures.push((file.path.clone(), written.value.clone()));
                }
                decoded.push(layer);
            }
            None => whole = false,
        }
        layers.push((name, file.path.clone(), file.digest.clone()));
    }
    let resolved = if whole {
        let resolved = resolve_profile(&decoded);
        if let Some((_, leaf, _)) = found.first_mut() {
            leaf.extend(resolved.diagnostics);
        }
        resolved.value
    } else {
        None
    };
    match resolved {
        Some(profile) => Ok(LoadedProfile {
            profile,
            layers,
            procedures,
        }),
        None => Err(ProfileProblem::Findings(
            found
                .into_iter()
                .filter(|(_, diagnostics, _)| !diagnostics.is_empty())
                .map(|(path, diagnostics, text)| FileFindings {
                    path: Arc::from(path.as_path()),
                    diagnostics: diagnostics.into(),
                    text,
                })
                .collect(),
        )),
    }
}

/// The chain error of a chain file `parse_toml` refused. `read_profile_chain` parsed the same
/// bytes and answers these itself, so this is its own reading of the refusal.
fn chain_toml(path: &Path, bytes: &[u8], error: TomlError) -> ChainError {
    match error {
        TomlError::InvalidUtf8 { valid_up_to } => ChainError::NotText {
            path: path.to_path_buf(),
            valid_up_to,
            excerpt: not_text_excerpt(bytes, valid_up_to),
        },
        error => ChainError::Toml {
            path: path.to_path_buf(),
            error,
        },
    }
}

/// The excerpt at the first byte that is not UTF-8, as `read_profile_chain` makes it.
fn not_text_excerpt(bytes: &[u8], valid_up_to: usize) -> Option<Box<hbs_files::Excerpt>> {
    excerpt(
        bytes,
        ByteRange {
            start: valid_up_to,
            end: valid_up_to,
        },
    )
    .map(Box::new)
}

/// The procedure file a layer at `layer` names (`written`), with the closure of its imports:
/// the path beside that layer's file (`hbs_files::resolve_sibling`), the saved bytes, the
/// parse, and the import closure read as a test file's (`close_imports`). A path the rule
/// refuses or a file that cannot be read is `Input`, bytes that are not UTF-8 `NotText`
/// (`hbs_workspace.md` 27.40 reading 4), a path that is not Unicode with an `import` line
/// `NotUnicode`.
fn read_procedure(
    layer: &Path,
    written: &str,
    reader: &mut Reader<'_>,
) -> Result<ProcedureFiles, ProcedureProblem> {
    let path = resolve_sibling(layer, written).map_err(ProcedureProblem::Input)?;
    let file = reader.file(&path, InputClass::Procedure);
    let file = match &*file {
        Ok(file) => file,
        Err(error) => return Err(ProcedureProblem::Input(error.clone())),
    };
    let document = match TextDocument::parse(&file.bytes) {
        Ok(document) => document,
        Err(TextError::InvalidUtf8 { valid_up_to, .. }) => {
            return Err(ProcedureProblem::NotText {
                path: Arc::from(path.as_path()),
                valid_up_to,
                excerpt: not_text_excerpt(&file.bytes, valid_up_to),
            });
        }
    };
    let script = hbs_script::parse(&document);
    if imports_unreadable(&path, &script) {
        return Err(ProcedureProblem::NotUnicode {
            path: Arc::from(path.as_path()),
        });
    }
    let digest = file.digest.clone();
    // A path that is not Unicode has no `import` line here: there is nothing to read.
    let (imports, reached) = match path.to_str() {
        None => (Vec::new(), Vec::new()),
        Some(text) => {
            let mut read = |importing: &str, written: &str| reader.import(importing, written);
            let closure = close_imports(
                RootFile {
                    path: text,
                    document: &document,
                    script: &script,
                    digest: &digest,
                },
                &mut read,
            );
            let sources = closure.files();
            let imports = sources
                .first()
                .map(|root| root.imports.clone())
                .unwrap_or_default();
            let reached = sources
                .iter()
                .zip(closure.paths())
                .skip(1)
                .map(|(source, formed)| ProcedureFile {
                    path: PathBuf::from(formed),
                    digest: source.digest.clone(),
                    document: source.document.clone(),
                    script: source.script.clone(),
                    imports: source.imports.clone(),
                })
                .collect();
            (imports, reached)
        }
    };
    Ok(ProcedureFiles {
        procedure: ProcedureFile {
            path,
            digest,
            document,
            script,
            imports,
        },
        reached,
    })
}

/// The profile at `leaf` with every procedure file of its chain, nearest layer first, each with
/// the closure of its imports (27.32 item 1, 27.33 item 3; `hbs_cli.md` 20.4 A4, A6), adding
/// what it reads to `inputs` as it reads it: the chain's files once the profile resolves (also
/// when a procedure file then cannot be used, 27.40 reading 4), then each procedure file with
/// the files its imports reach. A procedure file that cannot be used makes the profile one that
/// cannot be used, for the procedure file's own reason (`Procedures`, not an error of the chain;
/// 27.40 reading 4): the profile is not used without it (AGENTS 2.7).
fn read_profile(
    leaf: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
    inputs: &mut Inputs,
) -> Result<ProfileInput, ProfileProblem> {
    let loaded = load_profile(leaf, units, reader)?;
    for (_, path, digest) in &loaded.layers {
        inputs.add(path, digest);
    }
    let mut procedures = Vec::with_capacity(loaded.procedures.len());
    for (layer, written) in &loaded.procedures {
        let read = read_procedure(layer, written, reader).map_err(ProfileProblem::Procedures)?;
        for file in read.files() {
            inputs.add(&file.path, &file.digest);
        }
        procedures.push(read);
    }
    Ok(ProfileInput { loaded, procedures })
}

/// The files read beside the document, each once, in the order first read.
#[derive(Default)]
pub(crate) struct Inputs {
    read: Vec<AnalysisInput>,
}

impl Inputs {
    fn add(&mut self, path: &Path, digest: &Digest) {
        if self.read.iter().all(|input| *input.path != *path) {
            self.read.push(AnalysisInput {
                path: Arc::from(path),
                digest: digest.clone(),
            });
        }
    }
}

/// What the bench layer reads for a profile a `duts` line names (`hbs_cli.md` 20.4 A8;
/// judgments D-19, D-21).
pub(crate) enum ListedRead {
    /// Read and resolved, with its procedure files.
    Loaded(Box<ProfileInput>),
    /// It is there and could not be used: why, in both languages (FX-GEN-W request 2). The plan
    /// says `dut-profile-unreadable` with it.
    Unreadable(LocalizedText),
    /// No file of that name is beside the context's profile (`try_exists` is false): the plan
    /// says `dut-profile-unknown`.
    Missing,
}

/// What the bench layer reads for the context's DUT profile (`hbs_cli.md` 20.4 A4, A6, A8):
/// the profile with every procedure file of its chain, and each profile the document's `duts`
/// lines name but the context's own, in the order first named (`listed_profiles`), each in the
/// folder of the context's profile (OD-41 = N OD-69 (a), `hbs_files::profile_beside`).
pub(crate) struct BenchRead {
    pub(crate) run: ProfileInput,
    pub(crate) listed: Vec<(Name, ListedRead)>,
}

/// The read of the bench layer for the document whose parse is `script`, with the context's
/// profile at `leaf`; what it reads is added to `inputs`. The context's profile that cannot be
/// used is the answer's problem (the bench layer is `DutProfileNotLoaded`); a listed profile
/// that is not there or cannot be used is its entry (judgment D-21: the layer runs).
pub(crate) fn read_bench(
    script: &Script,
    leaf: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
    inputs: &mut Inputs,
) -> Result<BenchRead, ProfileProblem> {
    let run = read_profile(leaf, units, reader, inputs)?;
    let mut listed = Vec::new();
    for name in listed_profiles(script) {
        if name == run.loaded.profile.name {
            continue;
        }
        let beside = profile_beside(leaf, &name);
        let read = if reader.there(&beside) == Some(false) {
            ListedRead::Missing
        } else {
            match read_profile(&beside, units, reader, inputs) {
                Ok(read) => ListedRead::Loaded(Box::new(read)),
                Err(problem) => ListedRead::Unreadable(listed_reason(&problem)),
            }
        };
        listed.push((name, read));
    }
    Ok(BenchRead { run, listed })
}

/// The procedure files of `profile` as `hbs_plan::ProfileProcedures` takes them: per layer,
/// nearest first, the procedure file and the files its imports reach.
fn layers_of(profile: &ProfileInput) -> Vec<Vec<SourceFile<'_>>> {
    profile
        .procedures
        .iter()
        .map(|read| read.files().map(ProcedureFile::source).collect())
        .collect()
}

/// The plan input of the document whose closure is `closure` (`Closure::files`: the document
/// first), put together by the command line's function (`hbs_plan::assemble`, `hbs_cli.md`
/// 20.4 A10; package FX-GEN-W2): with `bench`, the context profile's procedure files by layer
/// and each profile a `duts` line names; without, the registry layer's input, which has no
/// profile. The pack group files are those of `ready` (27.30 item 9), reached from the closure
/// and the context profile's procedure files. A registry whose pack groups cannot be offered
/// (`RegistryReady::group_problem`) gives no input.
///
/// A name `bench` did not read (a `duts` line of a document edited after the read, the
/// structural editor's check) is a profile not read for this input: `Unreadable` with that
/// reason, never a profile that is missing.
pub(crate) fn assembled<'a>(
    closure: &[SourceFile<'a>],
    bench: Option<&'a BenchRead>,
    ready: &'a RegistryReady,
) -> Result<Assembly<'a>, ReachError> {
    if let Some(error) = ready.group_problem() {
        return Err(error.clone());
    }
    let offered: Vec<OfferedGroup<'a>> = ready
        .offers()
        .iter()
        .map(|offer| OfferedGroup {
            script: &ready.pack_groups()[offer.first].script,
            ids: &offer.ids,
        })
        .collect();
    let run_layers: Vec<Vec<SourceFile<'a>>> =
        bench.map(|read| layers_of(&read.run)).unwrap_or_default();
    let listed_layers: Vec<Vec<Vec<SourceFile<'a>>>> = bench
        .map(|read| {
            read.listed
                .iter()
                .map(|(_, listed)| match listed {
                    ListedRead::Loaded(profile) => layers_of(profile),
                    ListedRead::Unreadable(_) | ListedRead::Missing => Vec::new(),
                })
                .collect()
        })
        .unwrap_or_default();
    let not_read = hbs_schema::human_text!(
        "the analysis did not read this profile for this check",
        "분석이 이 검사를 위해 이 프로필을 읽지 않았다"
    );
    hbs_plan::assemble(
        closure,
        bench.map(|read| ProfileProcedures {
            profile: &read.run.loaded.profile,
            layers: &run_layers,
        }),
        |name| listed_source(bench, &listed_layers, &not_read, name),
        &ready.snapshot().registry,
        &offered,
        |offer| {
            let group = &ready.pack_groups()[ready.offers()[offer].first];
            SourceFile::new(&group.document, &group.script, &group.digest)
        },
    )
}

/// What `bench` read for the profile `name` names, as `assemble` takes it: `layers` holds the
/// procedure files of each listed profile in the order of `bench`'s list, and a name `bench`
/// did not read is `not_read`'s.
fn listed_source<'s, 'a>(
    bench: Option<&'a BenchRead>,
    layers: &'s [Vec<Vec<SourceFile<'a>>>],
    not_read: &'s LocalizedText,
    name: &Name,
) -> ListedSource<'s, 'a> {
    let found = bench.and_then(|read| {
        read.listed
            .iter()
            .position(|(listed, _)| listed == name)
            .map(|at| (&read.listed[at].1, at))
    });
    match found {
        // `layers` was made from `bench`'s list, one entry per name.
        Some((ListedRead::Loaded(profile), at)) => ListedSource::Profile(ProfileProcedures {
            profile: &profile.loaded.profile,
            layers: &layers[at],
        }),
        Some((ListedRead::Unreadable(reason), _)) => ListedSource::Unreadable(reason),
        Some((ListedRead::Missing, _)) => ListedSource::Missing,
        None => ListedSource::Unreadable(not_read),
    }
}

/// The plan of one assembled input: `hbs_plan::build_assembled` without a selection (the
/// analysis checks every test, as `hbs check` without `--test` does).
pub(crate) fn plan_of(assembly: &Assembly<'_>) -> Plan {
    build_assembled(std::slice::from_ref(assembly), &Selection::default())
}

/// What the registry and bench layers of a `.hbt` document give (27.32 item 1).
pub(crate) struct ScriptLayers {
    pub(crate) projection: Option<Result<hbs_plan::Projection, hbs_plan::ProjectionError>>,
    pub(crate) forms: Option<Arc<crate::form::FormSources>>,
    pub(crate) registry: LayerState,
    pub(crate) bench: LayerState,
    /// The findings of the registry layer, then those of the bench layer.
    pub(crate) findings: Vec<Finding>,
    /// The files read beside the document: the files its imports reach, the chain of the
    /// context's profile with its procedure files, then those of each profile a `duts` line
    /// names that was read.
    pub(crate) inputs: Vec<AnalysisInput>,
    pub(crate) pack_notes: Vec<PackNote>,
    /// The bench layer's plan, when both layers ran.
    pub(crate) plan: Option<Plan>,
}

/// The registry and bench layers of the `.hbt` document at `path` (`document` with its parse
/// `script`) against `ready`, with the context's DUT profile at `dut` (27.32 item 1).
///
/// The registry layer binds without a profile (OD-45 (a), N OD-70 (a)): its findings are the
/// diagnostics of the plan that are not the parse's. The bench layer needs a profile in the
/// context; it binds with it, its procedure files and every profile a `duts` line names with
/// theirs, the input put together as the command line's loader puts it ([`read_bench`],
/// [`assembled`]; `hbs_cli.md` 20.4 A8, A10), and its findings are the diagnostics that binding
/// has and the one without a profile has not. A named profile that is not there or cannot be
/// used is said by the plan on its name, a warning (judgment D-21).
///
/// A document whose imports cannot be read ([`imports_unreadable`]) is bound by neither layer:
/// both are `PathNotUnicode`, with no finding, nothing read and no plan. Binding it without its
/// imports would make findings that are not facts (an `import-missing` for a file that is
/// there, every call of a group it imports unresolved; AGENTS 2.1). Its pack notes are those
/// of its own lines.
pub(crate) fn script_layers(
    path: &Path,
    document: &Arc<TextDocument>,
    script: &Arc<Script>,
    ready: &RegistryReady,
    dut: Option<&Path>,
    reader: &mut Reader<'_>,
) -> ScriptLayers {
    let registry: &Registry = &ready.snapshot().registry;
    if imports_unreadable(path, script) {
        let not_read = || LayerState::Unavailable(LayerReason::PathNotUnicode);
        return ScriptLayers {
            registry: not_read(),
            bench: not_read(),
            findings: Vec::new(),
            inputs: Vec::new(),
            pack_notes: pack_notes(script, registry),
            plan: None,
            projection: None,
            forms: None,
        };
    }
    let digest = hbs_files::digest(document.as_bytes());
    let closure = closure(path, document, script, &digest, reader);
    let closed = files_of(closure.as_ref(), document, script, &digest);
    let mut inputs = Inputs::default();
    if let Some(closure) = &closure {
        for (read, file) in closure.paths().into_iter().zip(&closed).skip(1) {
            inputs.add(Path::new(read), file.digest);
        }
    }
    let unbound_input = match assembled(&closed, None, ready) {
        Ok(assembly) => assembly,
        Err(error) => {
            let reason = LayerReason::PackGroups(error);
            return ScriptLayers {
                registry: LayerState::Unavailable(reason.clone()),
                bench: LayerState::Unavailable(reason),
                findings: vec![],
                inputs: inputs.read,
                pack_notes: pack_notes(script, registry),
                plan: None,
                projection: None,
                forms: None,
            };
        }
    };
    let unbound = plan_of(&unbound_input);
    let mut findings: Vec<Finding> = found(
        difference(unbound.diagnostics(), &script.diagnostics),
        CheckLayer::Registry,
    )
    .collect();
    choose_declared(&mut findings, &unbound_input);
    // The bench layer: the context's profile, read as the command line reads it.
    let read = match dut {
        Some(leaf) => read_bench(script, leaf, registry.units(), reader, &mut inputs)
            .map(Arc::new)
            .map_err(LayerReason::DutProfileNotLoaded),
        None => Err(LayerReason::NoDutProfile),
    };
    let bench = read.and_then(|read| {
        let assembly = assembled(&closed, Some(&*read), ready).map_err(LayerReason::PackGroups)?;
        let plan = plan_of(&assembly);
        let forms = crate::form::FormSources::capture(
            &assembly,
            Some(read.clone()),
            ready,
            document,
            script,
        );
        let mut found_here: Vec<Finding> = found(
            difference(plan.diagnostics(), unbound.diagnostics()),
            CheckLayer::Bench,
        )
        .collect();
        choose_declared(&mut found_here, &assembly);
        Ok((plan, forms, found_here))
    });
    let (bench, plan, projection, forms) = match bench {
        Ok((plan, forms, found_here)) => {
            findings.extend(found_here);
            let projection = hbs_plan::project(&plan, 0);
            (LayerState::Done, Some(plan), Some(projection), Some(forms))
        }
        Err(reason) => (
            LayerState::Unavailable(reason),
            None,
            Some(hbs_plan::project(&unbound, 0)),
            Some(crate::form::FormSources::capture(
                &unbound_input,
                None,
                ready,
                document,
                script,
            )),
        ),
    };
    convert_again(&mut findings, script);
    ScriptLayers {
        registry: LayerState::Done,
        bench,
        findings,
        projection,
        forms,
        inputs: inputs.read,
        pack_notes: pack_notes(script, registry),
        plan,
    }
}

/// The fix `선언된 이름에서 고르기…` of each unresolved finding of `findings` (`ux.md` 4.9
/// 「빠른 수정」, package UXR-FIN): a finding of severity `unresolved` whose range holds a name of
/// the document that `assembly` binds to no declaration, when names of its kind are declared
/// (`hbs_plan::declared_names`). Without a declared name the finding keeps its state: there is
/// no fix to offer, and none is made up.
fn choose_declared(findings: &mut [Finding], assembly: &hbs_plan::Assembly<'_>) {
    if !findings
        .iter()
        .any(|finding| finding.diagnostic.severity == hbs_schema::Severity::Unresolved)
    {
        return;
    }
    let choices: Vec<ByteRange> = assembly.with_input(|input, layers| {
        hbs_plan::name_uses(input, layers, 0)
            .iter()
            .filter(|found| {
                !found.declaration
                    && matches!(found.declared, hbs_plan::Declared::Unknown)
                    && !hbs_plan::declared_names(input, layers, 0, found).is_empty()
            })
            .map(|found| found.range)
            .collect()
    });
    for finding in findings.iter_mut() {
        if finding.diagnostic.severity != hbs_schema::Severity::Unresolved {
            continue;
        }
        let at = finding.diagnostic.range;
        if let Some(range) = choices
            .iter()
            .find(|range| range.start < at.end.max(at.start + 1) && at.start < range.end)
        {
            finding.fix = FixState::ChooseDeclared(*range);
        }
    }
}

/// The fix of each `unconverted-line` of a row line of a CSV draft: converting the line again
/// (ADR 0056, package CSVD-G). The finding's range is the line's node range (`hbs_plan` 4.12).
/// A `hold` line keeps `NoFixFunction`: it is never converted again.
fn convert_again(findings: &mut [Finding], script: &Script) {
    let lines = crate::draft::unconverted_lines(script);
    if lines.is_empty() {
        return;
    }
    let kind = hbs_plan::PlanKind::UnconvertedLine.as_str();
    for finding in findings.iter_mut() {
        if finding.diagnostic.kind.0 != kind {
            continue;
        }
        if let Some(line) = lines.iter().find(|line| {
            line.range == finding.diagnostic.range
                && line.reason != hbs_script::UnconvertedReason::Hold
        }) {
            finding.fix = FixState::ConvertAgain(line.line);
        }
    }
}

/// The DUT profiles of the project, by name: the profile files the complete scan of the open
/// folder lists inside the project folder (GEN-X-05, package FX-GEN-W).
pub(crate) struct ProjectProfiles {
    /// The project folder: the folder of the project file, or the open folder when there is
    /// none.
    folder: PathBuf,
    /// The name of each profile file (`hbs_files::profile_name_of`), in the scan's order.
    names: Vec<String>,
}

/// The profiles of the project of `ready` that the scan of `project` lists, when that is known:
/// the scan is complete and covers the project folder (the open folder is that folder or holds
/// it). `None` otherwise: a profile that is not listed then is not known to be missing.
fn project_profiles(project: &ProjectState, ready: &RegistryReady) -> Option<ProjectProfiles> {
    let ProjectState::Ready(snapshot) = project else {
        return None;
    };
    if snapshot.scan() != ScanState::Complete {
        return None;
    }
    let root: &Path = snapshot.root();
    let folder = match ready.project_file() {
        ProjectFileState::Read(found) => found.path.parent()?.to_path_buf(),
        ProjectFileState::NotFound => root.to_path_buf(),
        _ => return None,
    };
    if !folder.starts_with(root) {
        return None;
    }
    let mut names = Vec::new();
    for item in snapshot.files().iter() {
        if snapshot.kind(item.entry) != Some(FileKind::DutProfile) {
            continue;
        }
        let Some(entry) = usize::try_from(item.entry)
            .ok()
            .and_then(|at| snapshot.entries().get(at))
        else {
            continue;
        };
        let path = root.join(&entry.path);
        if !path.starts_with(&folder) {
            continue;
        }
        if let Ok(name) = profile_name_of(&path) {
            names.push(name);
        }
    }
    Some(ProjectProfiles { folder, names })
}

/// The kind of the finding on a bench file's name of a DUT profile the project does not have
/// (GEN-X-05): the spelling the plan gives a `duts` name without a profile (`hbs_plan.md`
/// 4.12), the same fact.
const DUT_PROFILE_UNKNOWN: DiagnosticKind = DiagnosticKind("dut-profile-unknown");

/// GEN-X-05: a warning on each name of the `dut` table of the bench file at `path` (the keys of
/// `[dut.<name>.wiring]`) that no DUT profile of the project has. Not looked at when the
/// profiles of the project are not known or the bench file is outside the project folder, and a
/// key that is no name is the decoder's finding alone.
fn bench_profiles(tree: &Tree, path: &Path, profiles: &ProjectProfiles) -> Vec<Diagnostic> {
    if !path.starts_with(&profiles.folder) {
        return Vec::new();
    }
    let Some(TreeEntry {
        value:
            hbs_schema::TreeValue {
                kind: TreeKind::Table(table),
                ..
            },
        ..
    }) = tree.root.get("dut")
    else {
        return Vec::new();
    };
    table
        .entries
        .iter()
        .filter(|entry| Name::new(&entry.key).is_some() && !profiles.names.contains(&entry.key))
        .map(|entry| {
            let profile = &entry.key;
            let text = hbs_schema::human_text!(
                "DUT profile {profile}: missing (there is no profile of this name in the project).",
                "`{profile}` DUT 프로필이 없다(프로젝트에 이 이름의 프로필이 없다)."
            );
            Diagnostic::paired(
                Severity::Warning,
                Layer::Binding,
                DUT_PROFILE_UNKNOWN,
                entry.key_range,
                text,
                DiagnosticData::None,
            )
        })
        .collect()
}

/// The procedure file the DUT profile file at `path` declares itself (its own `procedures`, not
/// its ancestors'; `hbs_bench::DutLayer::procedures`), beside it (`hbs_files::resolve_sibling`):
/// the declaration by which the project check leaves the file out of the test files it checks
/// on their own (FX-UI3, FR judgment 96 on the FX-PRJ request 3). `None` when it declares none,
/// or when its bytes, its TOML or its layer cannot be read: it then declares nothing that is
/// known (its own document says why).
pub(crate) fn declared_procedures(
    path: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
) -> Option<PathBuf> {
    let name = profile_name_of(path).ok()?;
    let file = reader.file(path, InputClass::DutLayer);
    let file = file.as_ref().as_ref().ok()?;
    let tree = parse_toml(&file.bytes).ok()?;
    let layer = decode_dut_layer(&tree, units, Some(&name)).value?;
    let written = layer.procedures()?;
    resolve_sibling(path, &written.value).ok()
}

/// The kind of the finding on the `extends` value of a profile document whose chain cannot be
/// resolved (FX-UI3, FR judgment 96 on the FX-GEN-W2 request 4): a farther layer cannot be read,
/// cannot be decoded, the chain comes back to a name it holds, or it is longer than
/// `PROFILE_CHAIN_MAX`. The profile cannot be used; a test checked against it says so in its
/// bench layer (`DutProfileNotLoaded`).
pub const PROFILE_CHAIN_UNRESOLVED: DiagnosticKind = DiagnosticKind("profile-chain-unresolved");

/// Why the chain of a profile document cannot be resolved, with what the reader or the decoder
/// said of it.
enum Unresolved {
    /// A farther layer cannot be read: the reader's words.
    Unreadable(ChainError),
    /// A farther layer is not a profile file the reader parses (its words), or not one the
    /// decoder takes (the layer's file, whose own findings say why).
    Undecoded(Result<ChainError, PathBuf>),
    /// The chain comes back to a name it holds: its names in order, the repeated one last.
    Cycle(Vec<String>),
    /// The chain is longer than its limit of layers.
    TooLong(usize),
}

impl Unresolved {
    /// The finding on the leaf's `extends` value at `range`, in both languages.
    fn finding(&self, range: ByteRange) -> Diagnostic {
        let cause = |lang| match self {
            Self::Unreadable(error) => hbs_schema::human_format!(
                lang,
                "a farther layer cannot be read ({})",
                "먼 층을 읽지 못한다({})",
                error.message_in(lang)
            ),
            Self::Undecoded(why) => {
                let detail = match why {
                    Ok(error) => error.message_in(lang),
                    Err(file) => file.display().to_string(),
                };
                hbs_schema::human_format!(
                    lang,
                    "a farther layer cannot be decoded ({detail})",
                    "먼 층을 복호하지 못한다({detail})"
                )
            }
            Self::Cycle(names) => hbs_schema::human_format!(
                lang,
                "the chain comes back to a profile it holds ({})",
                "사슬이 돈다({})",
                names.join(" → ")
            ),
            Self::TooLong(limit) => hbs_schema::human_format!(
                lang,
                "the chain is longer than its limit of {limit} layers",
                "사슬이 길이 한도 {limit}층을 넘는다"
            ),
        };
        let text = LocalizedText::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "The profile chain cannot be resolved: {}",
                "프로필 사슬을 풀 수 없다: {}",
                cause(lang)
            )
        });
        Diagnostic::paired(
            Severity::Error,
            Layer::Binding,
            PROFILE_CHAIN_UNRESOLVED,
            range,
            text,
            DiagnosticData::None,
        )
    }
}

/// The findings of the resolution of the profile chain whose leaf is the profile document at
/// `path`, decoded as `leaf` (FX-GEN-W request 5; package FX-GEN-W2): the leaf is the document
/// as it is in the editor, the layers it extends are read from their saved bytes beside it, as
/// `read_profile_chain` follows `extends` (`hbs_files::profile_beside`), and decoded with the
/// name each file's name gives. `resolve_profile` puts its findings (the warnings and hints of
/// the chain, `features-dropped` among them) on the leaf's ranges: the lines `hbs check` writes
/// them on (`hbs_cli.md` 20.4 A4, `decode_profile_chain`).
///
/// A chain that cannot be resolved has one finding instead, [`PROFILE_CHAIN_UNRESOLVED`] on the
/// leaf's `extends` value with its cause (FX-UI3): a layer it extends cannot be read or decoded,
/// the chain holds the leaf's name again or comes back to a name it holds (a cycle), or it is
/// longer than `PROFILE_CHAIN_MAX`. The layer that cannot be read or decoded also says so in its
/// own document.
fn chain_findings(
    path: &Path,
    leaf: DutLayer,
    units: &UnitTable,
    reader: &mut Reader<'_>,
    inputs: &mut Inputs,
) -> Vec<Diagnostic> {
    let Some(extends) = leaf.extends().cloned() else {
        return resolve_profile(&[leaf]).diagnostics;
    };
    match chain_layers(path, leaf, &extends.value, units, reader, inputs) {
        Ok(layers) => resolve_profile(&layers).diagnostics,
        Err(why) => vec![why.finding(extends.range)],
    }
}

/// The leaf and the layers its `extends` (`parent`) reaches, read beside `path` and decoded,
/// leaf first; or why they cannot be resolved.
fn chain_layers(
    path: &Path,
    leaf: DutLayer,
    parent: &Name,
    units: &UnitTable,
    reader: &mut Reader<'_>,
    inputs: &mut Inputs,
) -> Result<Vec<DutLayer>, Unresolved> {
    let own = leaf.name().as_str().to_owned();
    let chain = reader.chain(&profile_beside(path, parent));
    let chain = match &*chain {
        Ok(chain) => chain,
        // The names from the leaf: up to the leaf's own name again when the chain comes back to
        // it, else the reader's names, which end with the one that came again.
        Err(ChainError::Cycle { names, .. }) => {
            let back = names.iter().position(|name| *name == own);
            let names = names[..back.map_or(names.len(), |at| at + 1)]
                .iter()
                .cloned();
            return Err(Unresolved::Cycle(
                std::iter::once(own.clone()).chain(names).collect(),
            ));
        }
        Err(ChainError::TooDeep { limit, .. }) => return Err(Unresolved::TooLong(*limit)),
        Err(
            error @ (ChainError::Toml { .. }
            | ChainError::NotText { .. }
            | ChainError::ExtendsForm { .. }),
        ) => return Err(Unresolved::Undecoded(Ok(error.clone()))),
        Err(error) => return Err(Unresolved::Unreadable(error.clone())),
    };
    for file in &chain.files {
        inputs.add(&file.path, &file.digest);
    }
    let mut names = vec![own.clone()];
    let mut layers = vec![leaf];
    for file in &chain.files {
        let undecoded = || Unresolved::Undecoded(Err(file.path.clone()));
        let name = profile_name_of(&file.path).map_err(|_| undecoded())?;
        names.push(name.clone());
        if name == own {
            return Err(Unresolved::Cycle(names));
        }
        if names.len() > PROFILE_CHAIN_MAX {
            return Err(Unresolved::TooLong(PROFILE_CHAIN_MAX));
        }
        let tree = parse_toml(&file.bytes).map_err(|_| undecoded())?;
        let layer = decode_dut_layer(&tree, units, Some(&name))
            .value
            .ok_or_else(undecoded)?;
        layers.push(layer);
    }
    Ok(layers)
}

/// The registry layer of a TOML document (27.32 item 2): the findings of the decoder of its
/// kind over `tree`, with the registry's unit table. A decoder that takes the name it expects
/// is given the one the command line's loader gives (`hbs_cli.md` 20.4): a profile's by its
/// file name, a manifest's the name of its folder; the bench file's decoder is given none
/// (`hbs_workspace.md` 27.40 reading 6). A bench file's findings are followed by the names of
/// its `dut` table that no profile of `project`'s project has (GEN-X-05). A profile's findings
/// are followed by those of the resolution of the chain whose leaf it is ([`chain_findings`]),
/// read through `reader`. The second value is the files read beside the document: the layers that
/// profile extends.
pub(crate) fn toml_findings(
    decoder: Decoder,
    path: &Path,
    tree: &Tree,
    ready: &RegistryReady,
    project: &ProjectState,
    reader: &mut Reader<'_>,
) -> (Vec<Finding>, Vec<AnalysisInput>) {
    let registry: &Registry = &ready.snapshot().registry;
    let units = registry.units();
    let mut inputs = Inputs::default();
    let diagnostics = match decoder {
        Decoder::DutLayer => {
            let name = profile_name_of(path).ok();
            let decoded = decode_dut_layer(tree, units, name.as_deref());
            let mut diagnostics = decoded.diagnostics;
            if let Some(leaf) = decoded.value {
                diagnostics.extend(chain_findings(path, leaf, units, reader, &mut inputs));
            }
            diagnostics
        }
        Decoder::SimModel => decode_sim_model(tree, units).diagnostics,
        Decoder::Bench => {
            let mut diagnostics = decode_bench(tree, None).diagnostics;
            if let Some(profiles) = project_profiles(project, ready) {
                diagnostics.extend(bench_profiles(tree, path, &profiles));
            }
            diagnostics
        }
        Decoder::Project => decode_project(tree).diagnostics,
        Decoder::Manifest => {
            let folder = path
                .parent()
                .and_then(Path::file_name)
                .and_then(OsStr::to_str);
            decode_manifest(tree, folder).diagnostics
        }
        Decoder::CsvMap => hbs_catalog::decode_csv_map(tree)
            .err()
            .map(|d| *d)
            .into_iter()
            .collect(),
        Decoder::TypeFile => decode_type(tree, units).diagnostics,
        // A suite file's own name is its file name's (ADR 0058), as the engine decodes it.
        Decoder::Suite => {
            let name = path
                .file_name()
                .and_then(OsStr::to_str)
                .and_then(|name| name.strip_suffix(hbs_bench::suite::SUITE_SUFFIX));
            hbs_bench::suite::decode_suite(tree, name).diagnostics
        }
    };
    (
        found(diagnostics, CheckLayer::Registry).collect(),
        inputs.read,
    )
}

/// Each diagnostic as a finding of `layer`. No layer but the text layer has a fix function in
/// stage 2 (27.34 item 2).
fn found(diagnostics: Vec<Diagnostic>, layer: CheckLayer) -> impl Iterator<Item = Finding> {
    diagnostics.into_iter().map(move |diagnostic| Finding {
        diagnostic,
        layer,
        fix: FixState::NoFixFunction,
    })
}

/// The diagnostics of `of` that `minus` does not hold, in their order: each diagnostic of
/// `minus` takes away one equal diagnostic of `of` (equality leaves the message out,
/// `hbs_schema.md` 9.2).
fn difference(of: &[Diagnostic], minus: &[Diagnostic]) -> Vec<Diagnostic> {
    let mut left: HashMap<(usize, usize), Vec<&Diagnostic>> = HashMap::new();
    for diagnostic in minus {
        left.entry((diagnostic.range.start, diagnostic.range.end))
            .or_default()
            .push(diagnostic);
    }
    let mut kept = Vec::new();
    for diagnostic in of {
        let same = left
            .get_mut(&(diagnostic.range.start, diagnostic.range.end))
            .and_then(|candidates| {
                let at = candidates.iter().position(|other| *other == diagnostic)?;
                Some(candidates.remove(at))
            });
        if same.is_none() {
            kept.push(diagnostic.clone());
        }
    }
    kept
}

/// The packs whose state is not `Enabled` among the packs of the types the `uses` lines of
/// `script` bind (`Registry::lookup`, `pack_of_type`) and of the pack group commands its `call`
/// lines name (`CommandOrigin::Pack`): in the registry's pack order, each once (27.32 item 1,
/// OD-39). A verified product pack (`Product`) is noted since the contract change S3-CS: the
/// strip shows its word `제품 자리(확인됨)` where it showed `제품 자리(미검증)` (`ux.md` 3).
pub(crate) fn pack_notes(script: &Script, registry: &Registry) -> Vec<PackNote> {
    let mut used: Vec<TypeName> = Vec::new();
    let mut nodes: Vec<&Node> = script.nodes.iter().collect();
    while let Some(node) = nodes.pop() {
        match &node.kind {
            NodeKind::Uses(uses) => {
                if let TypeLookup::Found(found) = registry.lookup(&uses.type_name.value)
                    && let Some(pack) = registry.pack_of_type(&found.id)
                {
                    used.push(pack.id.clone());
                }
            }
            NodeKind::Call(call) => {
                if let CommandLookup::Found(command) = registry.command(&call.name.value)
                    && let CommandOrigin::Pack(pack) = &command.origin
                {
                    used.push(pack.clone());
                }
            }
            _ => {}
        }
        nodes.extend(node.children.iter());
    }
    registry
        .packs()
        .iter()
        .filter(|pack| pack.selected && used.contains(&pack.id) && pack.state != PackState::Enabled)
        .map(|pack| PackNote {
            pack: pack.id.clone(),
            state: pack.state,
        })
        .collect()
}

/// Bind the current root and its dependencies using the same two binding paths as the editor.
pub(crate) fn review_plan(
    path: &Path,
    document: &TextDocument,
    ready: &RegistryReady,
    dut: Option<&Path>,
    reader: &mut Reader<'_>,
) -> Result<(Plan, Option<DutProfile>), LayerReason> {
    let script = hbs_script::parse(document);
    if imports_unreadable(path, &script) {
        return Err(LayerReason::PathNotUnicode);
    }
    let digest = hbs_files::digest(document.as_bytes());
    let closure = closure(path, document, &script, &digest, reader);
    let closed = files_of(closure.as_ref(), document, &script, &digest);
    let read = match dut {
        Some(leaf) => Some(
            read_bench(
                &script,
                leaf,
                ready.snapshot().registry.units(),
                reader,
                &mut Inputs::default(),
            )
            .map_err(LayerReason::DutProfileNotLoaded)?,
        ),
        None => None,
    };
    let plan = plan_of(&assembled(&closed, read.as_ref(), ready).map_err(LayerReason::PackGroups)?);
    Ok((plan, read.map(|read| read.run.loaded.profile)))
}
