//! The registry and bench layers of an analysis, the derived plan, the files read beside the
//! document and the packs it uses (`hbs_workspace.md` 27.32; package S2-G11). Pure but for the
//! reads of a [`Reader`], and blocking: the analysis service and the completion run it on the
//! background executor.
//!
//! This crate binds, decodes and orders nothing itself: the binding is contract 25's
//! (`hbs_plan::build_with`, `close_imports`, `listed_profiles`), the profile chain and the
//! import reads are `hbs_files`'s, the decoders those of contracts 23 and 24. The layers are
//! told apart by binding twice (27.38 reading 5): the registry layer is what the binding without
//! a profile adds to the parse, the bench layer what the binding with the context's profile adds
//! to the binding without one.
//!
//! The bench layer gives the plan what the command line's loader gives it (`hbs_cli.md` 20.4
//! A6, A8, A10; judgments D-19, D-21, D-22; package FX-GEN-W): every procedure file of every
//! layer of the context's profile and of each profile a `duts` line names, each with the
//! closure of its imports; a named profile that is not there is left out of the input and one
//! that cannot be used is `Listed::NotLoaded`, so the plan says both on the name and the layer
//! runs.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_bench::{
    DutProfile, decode_bench, decode_dut_layer, decode_manifest, decode_project, decode_sim_model,
    resolve_profile,
};
use hbs_catalog::{
    CommandId, CommandLookup, CommandOrigin, PackState, Registry, TypeLookup, decode_type,
};
use hbs_files::{
    ChainError, FileKind, InputClass, InputFile, TomlError, excerpt, parse_toml, profile_beside,
    profile_name_of, resolve_sibling,
};
use hbs_plan::{
    Closure, DutInput, ImportTarget, Listed, Plan, PlanInput, ProcedureLayers, RootFile,
    SourceFile, build, build_with, close_imports, listed_profiles,
};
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

pub(crate) struct GroupInputs<'a> {
    pub(crate) files: Vec<SourceFile<'a>>,
    pub(crate) groups: Vec<(CommandId, usize)>,
}

/// `files` with the command file of every pack group a `call` of its first `reaching` files
/// can reach appended, one file per reached group source (`hbs_plan::reached_pack_groups`). The
/// files after those are the procedure files of the profiles a `duts` line names: the command
/// line does not look for pack groups from them either (`hbs_cli.md` 20.4 A10).
pub(crate) fn with_pack_groups<'a>(
    mut files: Vec<SourceFile<'a>>,
    reaching: usize,
    ready: &'a RegistryReady,
) -> Result<GroupInputs<'a>, hbs_plan::ReachError> {
    if let Some(error) = ready.group_problem() {
        return Err(error.clone());
    }
    let offered: Vec<_> = ready
        .offers()
        .iter()
        .map(|offer| hbs_plan::OfferedGroup {
            script: &ready.pack_groups()[offer.first].script,
            ids: &offer.ids,
        })
        .collect();
    let scripts: Vec<_> = files
        .iter()
        .take(reaching)
        .map(|file| file.script)
        .collect();
    let reached = hbs_plan::reached_pack_groups(&scripts, &ready.snapshot().registry, &offered)?;
    let mut indices = HashMap::new();
    for index in reached.files {
        let group = &ready.pack_groups()[ready.offers()[index].first];
        indices.insert(index, files.len());
        files.push(SourceFile::new(
            &group.document,
            &group.script,
            &group.digest,
        ));
    }
    // Every group index is one of the files of the very same ReachedGroups.
    let groups = reached
        .groups
        .into_iter()
        .map(|(id, index)| (id, indices[&index]))
        .collect();
    Ok(GroupInputs { files, groups })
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
    /// [`ProcedureFiles`] (index 0).
    imports: Vec<(LineId, ImportTarget)>,
}

impl ProcedureFile {
    /// The file as plan input, its imports counted from index `base` of the input's files.
    fn source_at(&self, base: usize) -> SourceFile<'_> {
        SourceFile {
            document: &self.document,
            script: &self.script,
            digest: &self.digest,
            imports: self
                .imports
                .iter()
                .map(|(line, target)| {
                    let target = match target {
                        ImportTarget::File(index) => ImportTarget::File(index + base),
                        other => other.clone(),
                    };
                    (*line, target)
                })
                .collect(),
        }
    }

    /// The file as plan input without its imports: the completion reads its own groups only.
    pub(crate) fn alone(&self) -> SourceFile<'_> {
        SourceFile::new(&self.document, &self.script, &self.digest)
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

    /// The files as plan input, the procedure file at index `base` of the input's files.
    fn sources_at(&self, base: usize) -> impl Iterator<Item = SourceFile<'_>> {
        self.files().map(move |file| file.source_at(base))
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
/// the closure of its imports (27.32 item 1, 27.33 item 3; `hbs_cli.md` 20.4 A4, A6). A
/// procedure file that cannot be used makes the profile one that cannot be used, for the
/// procedure file's own reason (`Procedures`, not an error of the chain; 27.40 reading 4): the
/// profile is not used without it (AGENTS 2.7).
pub(crate) fn profile_input(
    leaf: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
) -> Result<ProfileInput, ProfileProblem> {
    read_profile(leaf, units, reader, &mut Inputs::default())
}

/// [`profile_input`] that adds what it read to `inputs` as it reads it: the chain's files once
/// the profile resolves (also when a procedure file then cannot be used, 27.40 reading 4), then
/// each procedure file with the files its imports reach.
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
struct Inputs {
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
/// theirs, as the command line's loader does (`hbs_cli.md` 20.4 A8, A10), and its findings are
/// the diagnostics that binding has and the one without a profile has not. A named profile that
/// is not there or cannot be used is said by the plan on its name, a warning (judgment D-21).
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
    let GroupInputs {
        files,
        groups: pack_groups,
    } = match with_pack_groups(closed.clone(), closed.len(), ready) {
        Ok(grouped) => grouped,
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
    let unbound_input = PlanInput {
        files: &files,
        pack_groups: &pack_groups,
        registry,
        dut: None,
        listed: &[],
    };
    let unbound = build(&unbound_input);
    let mut findings: Vec<Finding> = found(
        difference(unbound.diagnostics(), &script.diagnostics),
        CheckLayer::Registry,
    )
    .collect();
    let bench = bench_plan(
        &closed,
        script,
        ready,
        dut,
        &mut inputs,
        reader,
        |input, layers| crate::form::FormSources::capture(input, layers, ready, document, script),
    );
    let (bench, plan, projection, forms) = match bench {
        Ok((plan, forms)) => {
            findings.extend(found(
                difference(plan.diagnostics(), unbound.diagnostics()),
                CheckLayer::Bench,
            ));
            let projection = hbs_plan::project(&plan, 0);
            (LayerState::Done, Some(plan), Some(projection), Some(forms))
        }
        Err(reason) => (
            LayerState::Unavailable(reason),
            None,
            Some(hbs_plan::project(&unbound, 0)),
            Some(crate::form::FormSources::capture(
                &unbound_input,
                ProcedureLayers::default(),
                ready,
                document,
                script,
            )),
        ),
    };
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

/// What the bench layer read for a profile a `duts` line names (`hbs_cli.md` 20.4 A8). One that
/// is not there has no entry: the plan says `dut-profile-unknown` on its name (judgment D-21).
enum ListedRead {
    Loaded(Box<ProfileInput>),
    /// It is there and could not be used: the plan says `dut-profile-unreadable` with the
    /// reason.
    NotLoaded {
        name: Name,
        reason: String,
    },
}

/// Appends each procedure file of `procedures` with the files its imports reach to `files`
/// (`hbs_cli.md` 20.4 A10: the closure counted from where it stands); answers where each
/// procedure file stands, nearest layer first.
fn place<'a>(files: &mut Vec<SourceFile<'a>>, procedures: &'a [ProcedureFiles]) -> Vec<usize> {
    let mut roots = Vec::with_capacity(procedures.len());
    for read in procedures {
        let base = files.len();
        roots.push(base);
        files.extend(read.sources_at(base));
    }
    roots
}

/// The binding of the bench layer, or why it does not run: no profile in the context, or the
/// context's profile or one of its procedure files cannot be used (27.32 item 1). The input is
/// the command line's (`hbs_cli.md` 20.4 A8, A10): the document's closure, the context
/// profile's procedure files (nearest layer first, each followed by its import closure), the
/// procedure files of each profile the document's `duts` lines name that was read, in the order
/// named, then the command files of the pack groups the document and the context profile's
/// procedure files reach. The farther layers' procedure files are the plan's
/// [`ProcedureLayers`] (judgment D-22). The files it reads are added to `inputs` as they are
/// read.
fn bench_plan<T>(
    closed: &[SourceFile<'_>],
    script: &Script,
    ready: &RegistryReady,
    dut: Option<&Path>,
    inputs: &mut Inputs,
    reader: &mut Reader<'_>,
    capture: impl FnOnce(&PlanInput<'_>, ProcedureLayers<'_>) -> T,
) -> Result<(Plan, T), LayerReason> {
    let Some(leaf) = dut else {
        return Err(LayerReason::NoDutProfile);
    };
    let registry: &Registry = &ready.snapshot().registry;
    let units = registry.units();
    let context =
        read_profile(leaf, units, reader, inputs).map_err(LayerReason::DutProfileNotLoaded)?;
    // Every profile a `duts` line names but the context's own, in the order first named, each
    // in the folder of the context's profile (OD-41 = N OD-69 (a), `hbs_files::profile_beside`).
    let mut listed = Vec::new();
    for name in listed_profiles(script) {
        if name == context.loaded.profile.name {
            continue;
        }
        let leaf = profile_beside(leaf, &name);
        if reader.there(&leaf) == Some(false) {
            continue;
        }
        match read_profile(&leaf, units, reader, inputs) {
            Ok(read) => listed.push(ListedRead::Loaded(Box::new(read))),
            Err(problem) => listed.push(ListedRead::NotLoaded {
                name,
                reason: listed_reason(&problem),
            }),
        }
    }
    let mut files: Vec<SourceFile<'_>> = closed.to_vec();
    let run = place(&mut files, &context.procedures);
    let reaching = files.len();
    let mut entries = Vec::with_capacity(listed.len());
    let mut farther: Vec<Vec<usize>> = Vec::with_capacity(listed.len());
    for read in &listed {
        match read {
            ListedRead::Loaded(read) => {
                let roots = place(&mut files, &read.procedures);
                entries.push(Listed::Profile(DutInput {
                    profile: &read.loaded.profile,
                    procedures: roots.first().copied(),
                }));
                farther.push(roots.iter().skip(1).copied().collect());
            }
            ListedRead::NotLoaded { name, reason } => {
                entries.push(Listed::NotLoaded {
                    name: name.clone(),
                    reason: reason.clone(),
                });
                farther.push(Vec::new());
            }
        }
    }
    let GroupInputs {
        files,
        groups: pack_groups,
    } = with_pack_groups(files, reaching, ready).map_err(LayerReason::PackGroups)?;
    let farther: Vec<&[usize]> = farther.iter().map(Vec::as_slice).collect();
    let layers = ProcedureLayers {
        run: run.get(1..).unwrap_or_default(),
        listed: &farther,
    };
    let input = PlanInput {
        files: &files,
        pack_groups: &pack_groups,
        registry,
        dut: Some(DutInput {
            profile: &context.loaded.profile,
            procedures: run.first().copied(),
        }),
        listed: &entries,
    };
    Ok((build_with(&input, layers), capture(&input, layers)))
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
                "DUT 프로필 `{profile}`이 없다(프로젝트에 이 이름의 프로필이 없다)."
            );
            Diagnostic {
                severity: Severity::Warning,
                layer: Layer::Binding,
                kind: DUT_PROFILE_UNKNOWN,
                range: entry.key_range,
                message: text.korean,
                translation: Some((hbs_schema::language::Language::English, text.english.into())),
                data: DiagnosticData::None,
            }
        })
        .collect()
}

/// The registry layer of a TOML document (27.32 item 2): the findings of the decoder of its
/// kind over `tree`, with the registry's unit table. A decoder that takes the name it expects
/// is given the one the command line's loader gives (`hbs_cli.md` 20.4): a profile's by its
/// file name, a manifest's the name of its folder; the bench file's decoder is given none
/// (`hbs_workspace.md` 27.40 reading 6). A bench file's findings are followed by the names of
/// its `dut` table that no profile of `project`'s project has (GEN-X-05).
pub(crate) fn toml_findings(
    decoder: Decoder,
    path: &Path,
    tree: &Tree,
    ready: &RegistryReady,
    project: &ProjectState,
) -> Vec<Finding> {
    let registry: &Registry = &ready.snapshot().registry;
    let units = registry.units();
    let diagnostics = match decoder {
        Decoder::DutLayer => {
            let name = profile_name_of(path).ok();
            decode_dut_layer(tree, units, name.as_deref()).diagnostics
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
    };
    found(diagnostics, CheckLayer::Registry).collect()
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
    if dut.is_some() {
        return bench_plan(
            &closed,
            &script,
            ready,
            dut,
            &mut Inputs::default(),
            reader,
            |input, _| input.dut.as_ref().map(|d| d.profile.clone()),
        );
    }
    let reaching = closed.len();
    let groups = with_pack_groups(closed, reaching, ready).map_err(LayerReason::PackGroups)?;
    Ok((
        build(&PlanInput {
            files: &groups.files,
            pack_groups: &groups.groups,
            registry: &ready.snapshot().registry,
            dut: None,
            listed: &[],
        }),
        None,
    ))
}
