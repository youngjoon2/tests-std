//! The registry and bench layers of an analysis, the derived plan, the files read beside the
//! document and the packs it uses (`hbs_workspace.md` 27.32; package S2-G11). Pure but for the
//! reads of a [`Reader`], and blocking: the analysis service and the completion run it on the
//! background executor.
//!
//! This crate binds, decodes and orders nothing itself: the binding is contract 25's
//! (`hbs_plan::build`, `close_imports`, `listed_profiles`), the profile chain and the import
//! reads are `hbs_files`'s, the decoders those of contracts 23 and 24. The layers are told
//! apart by binding twice (27.38 reading 5): the registry layer is what the binding without a
//! profile adds to the parse, the bench layer what the binding with the context's profile adds
//! to the binding without one.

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
    ChainError, TomlError, excerpt, parse_toml, profile_beside, profile_name_of, resolve_sibling,
};
use hbs_plan::{
    Closure, DutInput, Listed, Plan, PlanInput, RootFile, SourceFile, build, close_imports,
    listed_profiles,
};
use hbs_schema::{Diagnostic, Digest, Tree, TypeName, UnitTable};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::{ByteRange, TextDocument, TextError};

use crate::analysis::{
    AnalysisInput, CheckLayer, Finding, FixState, LayerReason, LayerState, PackNote,
    ProcedureProblem, ProfileProblem,
};
use crate::beside::Reader;
use crate::registry::{FileFindings, RegistryReady};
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
    pub(crate) procedures: Option<usize>,
}

/// One file per reached physical group source, after the optional procedure.
pub(crate) fn with_pack_groups<'a>(
    mut files: Vec<SourceFile<'a>>,
    procedure: Option<&'a Procedure>,
    ready: &'a RegistryReady,
) -> Result<GroupInputs<'a>, hbs_plan::ReachError> {
    if let Some(error) = ready.group_problem() {
        return Err(error.clone());
    }
    let procedures = procedure.map(|p| {
        files.push(SourceFile::new(&p.document, &p.script, &p.digest));
        files.len() - 1
    });
    let offered: Vec<_> = ready
        .offers()
        .iter()
        .map(|offer| hbs_plan::OfferedGroup {
            script: &ready.pack_groups()[offer.first].script,
            ids: &offer.ids,
        })
        .collect();
    let scripts: Vec<_> = files.iter().map(|file| file.script).collect();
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
    Ok(GroupInputs {
        files,
        groups,
        procedures,
    })
}

/// A DUT profile resolved from its chain (27.32 item 1: `hbs_files::read_profile_chain`,
/// `hbs_bench::decode_dut_layer` with the registry's unit table and the name each file's name
/// gives, `resolve_profile`).
pub(crate) struct LoadedProfile {
    pub(crate) profile: DutProfile,
    /// Each file of the chain, leaf first: its name by its file name, its path, its digest.
    layers: Vec<(String, PathBuf, Digest)>,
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

/// The procedure file a profile names, read and parsed (`hbs_cli.md` 20.4 A6: beside the file
/// of the layer that wrote it).
pub(crate) struct Procedure {
    path: PathBuf,
    digest: Digest,
    document: TextDocument,
    script: Script,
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
            Some(layer) => decoded.push(layer),
            None => whole = false,
        }
        layers.push((name, file.path.clone(), file.digest.clone()));
    }
    let profile = if whole {
        let resolved = resolve_profile(&decoded);
        if let Some((_, leaf, _)) = found.first_mut() {
            leaf.extend(resolved.diagnostics);
        }
        resolved.value
    } else {
        None
    };
    match profile {
        Some(profile) => Ok(LoadedProfile { profile, layers }),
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

/// The procedure file of `loaded`, when its profile names one: the path beside the file of the
/// layer that wrote it (`hbs_files::resolve_sibling`), the saved bytes, the parse. A file that
/// cannot be used makes the profile one that cannot be used, for the procedure file's own
/// reason (`Procedures`, not an error of the chain): a path the rule refuses or a file that
/// cannot be read is `Input`, bytes that are not UTF-8 `NotText` (`hbs_workspace.md` 27.40
/// reading 4).
fn procedure(
    loaded: &LoadedProfile,
    reader: &mut Reader<'_>,
) -> Result<Option<Procedure>, ProfileProblem> {
    let Some(written) = &loaded.profile.procedures else {
        return Ok(None);
    };
    let layer = loaded.layer_of(loaded.profile.source_of("procedures"));
    let path = resolve_sibling(layer, &written.value)
        .map_err(|error| ProfileProblem::Procedures(ProcedureProblem::Input(error)))?;
    let file = reader.file(&path, hbs_files::InputClass::Procedure);
    let file = match &*file {
        Ok(file) => file,
        Err(error) => {
            return Err(ProfileProblem::Procedures(ProcedureProblem::Input(
                error.clone(),
            )));
        }
    };
    let document = match TextDocument::parse(&file.bytes) {
        Ok(document) => document,
        Err(TextError::InvalidUtf8 { valid_up_to, .. }) => {
            return Err(ProfileProblem::Procedures(ProcedureProblem::NotText {
                path: Arc::from(path.as_path()),
                valid_up_to,
                excerpt: not_text_excerpt(&file.bytes, valid_up_to),
            }));
        }
    };
    let script = hbs_script::parse(&document);
    Ok(Some(Procedure {
        path,
        digest: file.digest.clone(),
        document,
        script,
    }))
}

/// The context's DUT profile at `leaf` with its procedure file, as the bench layer and the
/// completion use it (27.32 item 1, 27.33 item 3).
pub(crate) fn context_profile(
    leaf: &Path,
    units: &UnitTable,
    reader: &mut Reader<'_>,
) -> Result<(LoadedProfile, Option<Procedure>), ProfileProblem> {
    let loaded = load_profile(leaf, units, reader)?;
    let procedure = procedure(&loaded, reader)?;
    Ok((loaded, procedure))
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

    fn add_profile(&mut self, loaded: &LoadedProfile) {
        for (_, path, digest) in &loaded.layers {
            self.add(path, digest);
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
    /// context's profile, its procedure file, the chains of the listed profiles.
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
/// context; it binds with it, its procedure file and every profile a `duts` line names, and its
/// findings are the diagnostics that binding has and the one without a profile has not. A
/// listed profile that cannot be found or used makes the bench layer `ProfileNotLoaded` and no
/// finding of the user's test.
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
        ..
    } = match with_pack_groups(closed.clone(), None, ready) {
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
    let bench = bench_plan(&closed, script, ready, dut, &mut inputs, reader, |input| {
        crate::form::FormSources::capture(input, ready, document, script)
    });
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

/// The binding of the bench layer, or why it does not run: no profile in the context, the
/// context's profile or its procedure file cannot be used, a listed profile cannot be found or
/// used (27.32 item 1). The files it reads are added to `inputs` as they are read.
fn bench_plan<T>(
    closed: &[SourceFile<'_>],
    script: &Script,
    ready: &RegistryReady,
    dut: Option<&Path>,
    inputs: &mut Inputs,
    reader: &mut Reader<'_>,
    capture: impl FnOnce(&PlanInput<'_>) -> T,
) -> Result<(Plan, T), LayerReason> {
    let Some(leaf) = dut else {
        return Err(LayerReason::NoDutProfile);
    };
    let registry: &Registry = &ready.snapshot().registry;
    let units = registry.units();
    let context = load_profile(leaf, units, reader).map_err(LayerReason::DutProfileNotLoaded)?;
    inputs.add_profile(&context);
    let procedure = procedure(&context, reader).map_err(LayerReason::DutProfileNotLoaded)?;
    if let Some(procedure) = &procedure {
        inputs.add(&procedure.path, &procedure.digest);
    }
    // Every profile a `duts` line names but the context's own, in the order first named, each
    // in the folder of the context's profile (OD-41 = N OD-69 (a), `hbs_files::profile_beside`).
    // Their procedure files are not read (`hbs_cli.md` 20.4 A8).
    let mut listed = Vec::new();
    for name in listed_profiles(script) {
        if name == context.profile.name {
            continue;
        }
        let loaded =
            load_profile(&profile_beside(leaf, &name), units, reader).map_err(|problem| {
                LayerReason::ProfileNotLoaded {
                    name: name.clone(),
                    problem,
                }
            })?;
        inputs.add_profile(&loaded);
        listed.push(loaded);
    }
    let listed: Vec<Listed<'_>> = listed
        .iter()
        .map(|loaded| {
            Listed::Profile(DutInput {
                profile: &loaded.profile,
                procedures: None,
            })
        })
        .collect();
    let GroupInputs {
        files,
        groups: pack_groups,
        procedures,
    } = with_pack_groups(closed.to_vec(), procedure.as_ref(), ready)
        .map_err(LayerReason::PackGroups)?;
    let input = PlanInput {
        files: &files,
        pack_groups: &pack_groups,
        registry,
        dut: Some(DutInput {
            profile: &context.profile,
            procedures,
        }),
        listed: &listed,
    };
    Ok((build(&input), capture(&input)))
}

/// The registry layer of a TOML document (27.32 item 2): the findings of the decoder of its
/// kind over `tree`, with the registry's unit table. A decoder that takes the name it expects
/// is given the one the command line's loader gives (`hbs_cli.md` 20.4): a profile's by its
/// file name, a manifest's the name of its folder; the bench file's decoder is given none
/// (`hbs_workspace.md` 27.40 reading 6).
pub(crate) fn toml_findings(
    decoder: Decoder,
    path: &Path,
    tree: &Tree,
    registry: &Registry,
) -> Vec<Finding> {
    let units = registry.units();
    let diagnostics = match decoder {
        Decoder::DutLayer => {
            let name = profile_name_of(path).ok();
            decode_dut_layer(tree, units, name.as_deref()).diagnostics
        }
        Decoder::SimModel => decode_sim_model(tree, units).diagnostics,
        Decoder::Bench => decode_bench(tree, None).diagnostics,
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
            |input| input.dut.as_ref().map(|d| d.profile.clone()),
        );
    }
    let groups = with_pack_groups(closed, None, ready).map_err(LayerReason::PackGroups)?;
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
