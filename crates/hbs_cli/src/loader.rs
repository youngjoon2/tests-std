//! The loader of contract 50 (`hbs_cli.md` 20.4): steps A0 to A10, which `hbs check`, `hbs
//! plan` and `hbs run` share. It reads the test files and the files their imports reach, finds
//! the project, loads the registry from the product and the project pack place, reads the
//! chain of the DUT profile and of every profile a `duts` line lists, the model, the procedure
//! file and the images, and builds the plan. What only `hbs run` does with the inputs (A11,
//! A12, 20.8) is the module `run_inputs`.
//!
//! Nothing is written but the error stream: the diagnostics of the files (`hbs_cli.md` 7.3) and
//! the registry problem lines (20.9), in the order of 20.5 item 2. A load that stops writes
//! those of the files read so far and then its message (8.2, 20.9), and returns the error: no
//! folder exists after it (OD-26). The paths are the ones received; only the project search
//! makes them absolute. It reads no environment variable, no setting and not the user pack
//! place (OD-62 (a)).

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::reading::{read_import, read_input_limited, read_profile_chain};
use hbs_bench::{DutProfile, Image, Project, SimModel, decode_project, decode_sim_model};
use hbs_catalog::{
    CommandId, CommandKind, CommandOrigin, Generation, PackPlace, Registry, RegistrySnapshot,
};
use hbs_files::{
    ImportRead, InputClass, InputError, InputFile, PROJECT_FILE, PackPlaces, ProfileDecodeError,
    TomlError, decode_profile_chain, find_project, image_segments, import_source, parse_toml,
    profile_beside, profile_name_of, project_pack_place, registry_content_digest, resolve_sibling,
};
use hbs_plan::{
    DutInput, ImageFact, ImageState, ImportTarget, Listed, Plan, PlanInput, ProcedureLayers,
    RootFile, SourceFile, close_imports, listed_profiles,
};
use hbs_schema::{
    Diagnostic, Digest, Name, Severity, Spanned, Tree, TreeKind, TypeName, UnitTable,
};
use hbs_script::Script;
use hbs_text::{LineId, TextDocument, TextError};

use crate::command::InputRef;
use crate::diagnostic::{count_errors, line, place, utf8_place};
use crate::error::CliError;
use crate::install::Install;
use crate::load_text::{self, ProblemLines};
use crate::text::{self, say};

/// The test files of a load, and which plan is built of them (`hbs_cli.md` 20.4 A10).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Tests<'a> {
    /// `hbs_plan::build_run` over the files, in the order received (`hbs check`, `hbs run`).
    Run(&'a [InputRef]),
    /// `hbs_plan::build` of the one file (`hbs plan`).
    One(&'a InputRef),
}

/// What one load reads: the test files and the DUT profile of the run, and the output folder
/// of `hbs run`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Request<'a> {
    pub(crate) tests: Tests<'a>,
    pub(crate) dut: &'a InputRef,
    /// `hbs run`'s `out`: A0 sees that it and the simulator host of the install are Unicode
    /// and makes it absolute. `None` for `hbs check` and `hbs plan`, which write no folder and
    /// start no simulator.
    pub(crate) out: Option<&'a Path>,
}

/// A load that finished: the plan, whether a diagnostic it wrote counts against a check, the
/// output folder made absolute, and the inputs it read. The diagnostics and the registry
/// problem lines are already written.
#[derive(Debug)]
pub(crate) struct Loaded {
    pub(crate) plan: Plan,
    /// Some diagnostic written has severity `error` or `unresolved` (`hbs_cli.md` 20.5 item 4).
    /// The registry problem lines are not counted.
    pub(crate) findings: bool,
    /// [`Request::out`] made absolute (`std::path::absolute`); `None` when it was not given.
    pub(crate) out: Option<PathBuf>,
    pub(crate) inputs: Inputs,
}

/// The inputs a load read, each with its bytes and digest: what `hbs run` gives the simulator,
/// stores, digests and checks before it runs (`hbs_cli.md` 20.4 A11, A12, 20.7, 20.8). `hbs
/// check` and `hbs plan` need the plan only.
#[derive(Debug)]
pub(crate) struct Inputs {
    /// The test files in the order received, each with the files its imports reach, in the
    /// order of its closure (the test file itself left out).
    pub(crate) tests: Vec<(InputFile, Vec<InputFile>)>,
    /// Generation 1, the registry content digest, the registry.
    pub(crate) snapshot: RegistrySnapshot,
    /// The type files of every pack folder the registry was built from, in the loader's order
    /// (A11 takes the bytes the load read from here).
    pub(crate) packs: Vec<PackFiles>,
    pub(crate) drivers: Vec<hbs_files::LoadedDescriptor>,
    /// The files of the run's profile chain, leaf first.
    pub(crate) dut: Vec<InputFile>,
    pub(crate) profile: DutProfile,
    /// The model with its decoded value (preflight looks at its conditions).
    pub(crate) model: Option<(InputFile, SimModel)>,
    /// The procedure file of the run's profile: the one its nearest layer that writes
    /// `procedures` names. `hbs run` stops before it runs when the profile's procedures are in
    /// more files (its farther layers' files, the files their imports reach): the record of
    /// this version names one procedure file (judgment D-22, `hbs_cli.md` 20.4 A6).
    pub(crate) procedure: Option<InputFile>,
    /// The files of each listed profile that was read, in the order of A8: its chain, leaf
    /// first, then its procedure files with the files their imports reach (judgment D-19).
    pub(crate) listed: Vec<Vec<InputFile>>,
    /// The packs the project file pins (`[pack]`), in its order (GEN-V-13: `hbs check` counts
    /// their registry problems).
    pub(crate) pinned_packs: Vec<TypeName>,
    /// The fact of each image of the profile, in the profile's order.
    pub(crate) images: Vec<ImageFact>,
    /// The files of the plan by its file number (`Plan::files`): the path and the text of the
    /// first input file with that digest (the order of `plan_shown`), for the place of a
    /// refusing diagnostic or of a refusal of preflight.
    pub(crate) plan_files: Vec<(PathBuf, TextDocument)>,
}

/// The type files of one pack folder the registry was built from (`hbs_cli.md` 20.4 A11):
/// where the folder is, the id and the digest of its pack as the loader read them, and its
/// `[[type]]` files.
#[derive(Debug)]
pub(crate) struct PackFiles {
    pub(crate) programs: Vec<hbs_bench::DriverDecl>,
    pub(crate) state: hbs_catalog::PackState,
    pub(crate) place: PackPlace,
    /// The pack folder: the place's folder joined with the folder's name.
    pub(crate) folder: PathBuf,
    /// The manifest's id; `None` when the manifest did not decode.
    pub(crate) id: Option<TypeName>,
    /// The pack digest; `None` when a listed file could not be read.
    pub(crate) digest: Option<Digest>,
    pub(crate) types: Vec<TypeFile>,
}

/// One `[[type]]` file of a pack folder, with the bytes the load read (the part's text: never
/// read again, `hbs_cli.md` 20.4).
#[derive(Debug)]
pub(crate) struct TypeFile {
    /// The path as the manifest writes it, `/` between segments.
    pub(crate) file: String,
    /// The text of the file's top-level `type` key, the type id it declares; `None` when the
    /// key is not a text.
    pub(crate) declares: Option<String>,
    pub(crate) digest: Digest,
    pub(crate) text: String,
}

/// The diagnostics of one file, with the text their positions are counted in.
struct Shown {
    path: PathBuf,
    document: TextDocument,
    diagnostics: Vec<Diagnostic>,
}

/// One registry problem as the stream shows it: a line, or the diagnostics of a pack file.
enum ProblemShown {
    Line(String),
    File(Shown),
}

/// What the stream shows of the files read so far, by part (20.5 item 2).
#[derive(Default)]
struct Read {
    /// The test files with their digests and the script's diagnostics. Once the plan is built,
    /// the plan's diagnostics of the plan's files stand in their place.
    tests: Vec<(Digest, Shown)>,
    project: Vec<Shown>,
    dut: Vec<Shown>,
    listed: Vec<Shown>,
    model: Vec<Shown>,
    registry: Vec<ProblemShown>,
}

/// Why a load stops: the message (8.2 or 20.9; two lines with an excerpt) and the error.
struct Stop {
    message: String,
    error: CliError,
}

impl Stop {
    fn new(message: String, error: CliError) -> Stop {
        Stop { message, error }
    }

    fn input(error: InputError) -> Stop {
        Stop::new(text::input(&error), CliError::Input(error))
    }
}

/// One test file as read.
struct Test {
    path: PathBuf,
    /// The path as text (A0 saw it is Unicode): the closure's name for the file.
    text: String,
    file: InputFile,
    document: TextDocument,
    script: Script,
}

/// A file of a plan input other than the test file: a file an import reached, the procedure
/// file, a pack group's command file. Owned, so the plan inputs can be made of borrows of it.
struct PlanFile {
    path: PathBuf,
    file: InputFile,
    document: TextDocument,
    script: Script,
    imports: Vec<(LineId, ImportTarget)>,
}

impl PlanFile {
    fn source(&self) -> SourceFile<'_> {
        self.source_at(0)
    }

    /// The input file of a closure that stands at index `base` of the input's files: its
    /// imports name the files of that closure, which follow it in the closure's order.
    fn source_at(&self, base: usize) -> SourceFile<'_> {
        SourceFile {
            document: &self.document,
            script: &self.script,
            digest: &self.file.digest,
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
}

/// A procedure file and the files its `import` lines reach (judgment D-22): `files[0]` is the
/// procedure file, and the imports of each file name indices of `files`.
struct Procedures {
    files: Vec<PlanFile>,
}

/// A test file with its closure: the test's own import lines resolved and the files they
/// reach.
struct Closed {
    imports: Vec<(LineId, ImportTarget)>,
    files: Vec<PlanFile>,
}

/// A pack group's command file and the group commands of the registry it defines.
struct GroupFile {
    file: PlanFile,
    ids: Vec<CommandId>,
}

/// What A3 gives: the registry's snapshot, the type files of its pack folders, the command
/// files of its pack groups.
pub(crate) struct Registered {
    pub(crate) snapshot: RegistrySnapshot,
    pub(crate) packs: Vec<PackFiles>,
    pub(crate) drivers: Vec<hbs_files::LoadedDescriptor>,
    groups: Vec<GroupFile>,
}

/// The pack groups one test file's input reaches: the command files, as indexes into the group
/// files, in the order first named, and each group command reached with its file.
struct Reach {
    files: Vec<usize>,
    ids: Vec<(CommandId, usize)>,
}

/// One file of a profile chain: its bytes, its text, the name its file name gives, and the
/// findings of its layer (for the leaf, then those of the resolve).
struct Layer {
    file: InputFile,
    document: TextDocument,
    name: String,
    diagnostics: Vec<Diagnostic>,
    /// The `procedures` the layer writes (judgment D-22).
    procedures: Option<Spanned<String>>,
}

/// The files of a chain as read, whatever the outcome.
struct Chain {
    layers: Vec<Layer>,
}

impl Chain {
    /// The file of the layer that wrote an item whose ancestor is `source` (`source_of`): the
    /// leaf when `source` is `None`.
    fn layer_of(&self, source: Option<&Name>) -> &Layer {
        let found = match source {
            None => self.layers.first(),
            Some(name) => self.layers.iter().find(|layer| layer.name == name.as_str()),
        };
        match found {
            Some(layer) => layer,
            None => unreachable!(
                "the resolved profile names a layer its chain does not hold: {source:?}"
            ),
        }
    }

    fn shown(&self) -> impl Iterator<Item = Shown> + '_ {
        self.layers.iter().map(|layer| Shown {
            path: layer.file.path.clone(),
            document: layer.document.clone(),
            diagnostics: layer.diagnostics.clone(),
        })
    }

    fn files(&self) -> Vec<InputFile> {
        self.layers.iter().map(|layer| layer.file.clone()).collect()
    }
}

/// A listed profile as A8 loaded it.
struct ListedProfile {
    name: Name,
    state: ListedState,
}

/// What A8 found for a listed profile (judgment D-21: the cause tells "not there" from "could
/// not read").
enum ListedState {
    /// The profile, read and resolved, with its procedure files, nearest layer first
    /// (judgment D-19).
    Loaded {
        profile: Box<DutProfile>,
        procedures: Vec<Procedures>,
    },
    /// The profile file or its chain or its procedure files could not be read: the reason.
    Unreadable(String),
    /// No file `<name>.dut.toml` is beside the run's profile. The plan says
    /// `dut-profile-unknown`.
    Missing,
}

/// The files of the plan inputs besides the registry and the run's profile (A10).
#[derive(Clone, Copy)]
struct Files<'a> {
    tests: &'a [Test],
    closed: &'a [Closed],
    /// The procedure files of the run's profile, nearest layer first (judgment D-22).
    procedures: &'a [Procedures],
    /// The listed profiles of every test file, as A8 loaded them.
    listed: &'a [ListedProfile],
    /// The run's profile name: a `duts` name of it is no listed profile.
    run: &'a Name,
    groups: &'a [GroupFile],
    /// For each test file, the pack groups its input reaches.
    reaches: &'a [Reach],
}

/// The lines of the error stream: the diagnostics of the files in order, a diagnostic written
/// once, and the registry problem lines.
struct Lines<'a> {
    /// The files the data of a diagnostic may name by digest (`hbs_cli.md` 7.3).
    files: &'a [(Digest, PathBuf)],
    /// Every diagnostic written, with its file's path.
    written: Vec<(PathBuf, Diagnostic)>,
    lines: Vec<String>,
    findings: bool,
}

impl<'a> Lines<'a> {
    fn new(files: &'a [(Digest, PathBuf)]) -> Lines<'a> {
        Lines {
            files,
            written: Vec::new(),
            lines: Vec::new(),
            findings: false,
        }
    }

    /// The diagnostics of one file, in their order, but those an earlier file's list already
    /// wrote at the same path (the same file in two chains, a pack file's warning both in the
    /// plan and in the registry): no diagnostic is written twice (20.5 item 2). Two equal
    /// diagnostics of one list are two (`hbs_plan.md` 4.10 item 13). `counted`: the
    /// diagnostic counts for the exit code of a check.
    fn file(&mut self, shown: &Shown, counted: bool) {
        let before = self.written.len();
        for diagnostic in &shown.diagnostics {
            let seen = self.written[..before]
                .iter()
                .any(|(path, earlier)| *path == shown.path && earlier == diagnostic);
            if seen {
                continue;
            }
            self.lines
                .push(line(&shown.path, &shown.document, diagnostic, self.files));
            self.written.push((shown.path.clone(), diagnostic.clone()));
            if counted && matches!(diagnostic.severity, Severity::Error | Severity::Unresolved) {
                self.findings = true;
            }
        }
    }

    fn problems(&mut self, problems: &[ProblemShown]) {
        for problem in problems {
            match problem {
                ProblemShown::Line(text) => self.lines.push(text.clone()),
                ProblemShown::File(shown) => self.file(shown, false),
            }
        }
    }
}

/// The loader of one request: what was read so far, and the error stream.
struct Loader<'e, 'w> {
    read: Read,
    err: &'e mut (dyn Write + 'w),
}

impl Loader<'_, '_> {
    /// Ends the load: the diagnostics of the files read so far (the test files, the project
    /// file, the profile chain, the model), the registry problem lines when the registry was
    /// loaded, then the message.
    fn stop(&mut self, stop: Stop) -> CliError {
        let files: Vec<(Digest, PathBuf)> = self
            .read
            .tests
            .iter()
            .map(|(digest, shown)| (digest.clone(), shown.path.clone()))
            .collect();
        let mut lines = Lines::new(&files);
        for (_, shown) in &self.read.tests {
            lines.file(shown, true);
        }
        for shown in self.read.project.iter().chain(&self.read.dut) {
            lines.file(shown, true);
        }
        for shown in &self.read.model {
            lines.file(shown, true);
        }
        lines.problems(&self.read.registry);
        for line in &lines.lines {
            say(self.err, line);
        }
        say(self.err, &stop.message);
        stop.error
    }

    /// The path as text; a path that is not Unicode ends the load.
    fn unicode(&mut self, path: &Path) -> Result<String, CliError> {
        match path.to_str() {
            Some(text) => Ok(text.to_owned()),
            None => Err(self.stop(Stop::new(
                text::not_unicode(path),
                CliError::NotUnicode {
                    path: path.to_path_buf(),
                },
            ))),
        }
    }

    /// A1: one test file, read, as text and as a script.
    fn test(&mut self, test: &InputRef, text: String) -> Result<Test, CliError> {
        let file = read_input_limited(
            &test.path,
            test.expected.as_ref(),
            InputClass::Test.limits(),
        )
        .map_err(|error| self.stop(Stop::input(error)))?;
        let document = text_of(&test.path, &file).map_err(|stop| self.stop(stop))?;
        let script = hbs_script::parse(&document);
        self.read.tests.push((
            file.digest.clone(),
            Shown {
                path: test.path.clone(),
                document: document.clone(),
                diagnostics: script.diagnostics.clone(),
            },
        ));
        Ok(Test {
            path: test.path.clone(),
            text,
            file,
            document,
            script,
        })
    }

    /// A2: the project of the test files, the same for all of them, and its project file.
    fn project(&mut self, paths: &[&Path]) -> Result<Option<(PathBuf, Project)>, CliError> {
        let Some(folder) = project_of(paths).map_err(|stop| self.stop(stop))? else {
            return Ok(None);
        };
        let path = folder.join(PROJECT_FILE);
        let file = read_input_limited(&path, None, InputClass::Project.limits())
            .map_err(|error| self.stop(Stop::input(error)))?;
        let (tree, document) = toml(&file).map_err(|stop| self.stop(stop))?;
        let decoded = decode_project(&tree);
        let errors = count_errors(&decoded.diagnostics);
        self.read.project.push(Shown {
            path: path.clone(),
            document,
            diagnostics: decoded.diagnostics,
        });
        match decoded.value {
            Some(project) => Ok(Some((folder, project))),
            None => Err(self.stop(Stop::new(
                text::decode(&path, errors),
                CliError::Decode { path },
            ))),
        }
    }

    /// A3: the registry of the product place, of the user place the install names (contract
    /// change S3-CS: its packs the project pins), and of the project place when it is there, its
    /// problems as the stream shows them, its snapshot (generation 1, the content digest of
    /// the selected packs and the type pins), and the command files of its pack groups.
    fn registry(
        &mut self,
        install: &Install,
        project: Option<&(PathBuf, Project)>,
        root: Option<&hbs_machine_store::read::StoreRoot>,
    ) -> Result<Registered, CliError> {
        let mut places = vec![(PackPlace::Product, install.packs().to_path_buf())];
        if let Some(user) = install.user_packs() {
            places.push((PackPlace::User, user.to_path_buf()));
        }
        if let Some(place) = project
            .map(|(folder, _)| project_pack_place(folder))
            .filter(|place| is_given(place))
        {
            places.push((PackPlace::Project, place));
        }
        let given = |wanted: PackPlace| {
            places
                .iter()
                .find(|(place, _)| *place == wanted)
                .map(|(_, folder)| folder.clone())
        };
        let hbs_files::LoadedRegistry {
            mut parts,
            drivers,
            programs,
        } = hbs_files::load_registry_with_drivers_in(
            &PackPlaces {
                product: given(PackPlace::Product),
                user: given(PackPlace::User),
                project: given(PackPlace::Project),
            },
            project.map(|(_, project)| project),
            &[],
            crate::presentation::language(),
        );
        if let Some(root) = root {
            crate::packs::apply_trust(&mut parts, root, given(PackPlace::Project).as_deref())?;
        }
        let group_parts: Vec<(PackPlace, String, Option<TypeName>, _)> = parts
            .packs
            .iter()
            .flat_map(|part| {
                part.groups.iter().map(|group| {
                    (
                        part.place,
                        part.folder.clone(),
                        part.manifest.as_ref().map(|manifest| manifest.id.clone()),
                        group.clone(),
                    )
                })
            })
            .collect();
        let folder_of = |place: PackPlace, folder: &str| -> PathBuf {
            match places.iter().find(|(given, _)| *given == place) {
                Some((_, path)) => path.join(folder),
                None => unreachable!(
                    "load_registry reads no place it was not given (hbs_files.md 29.1): {place:?}"
                ),
            }
        };
        // The type files as the load read them, before `build` takes the parts: `hbs run` gives
        // the simulator these bytes (A11).
        let packs = parts
            .packs
            .iter()
            .map(|part| PackFiles {
                programs: programs
                    .iter()
                    .filter(|p| p.place == part.place && p.folder == part.folder)
                    .map(|p| p.declaration.clone())
                    .collect(),
                state: part.state,
                place: part.place,
                folder: folder_of(part.place, &part.folder),
                id: part.manifest.as_ref().map(|manifest| manifest.id.clone()),
                digest: part.digest.clone(),
                types: part
                    .types
                    .iter()
                    .map(|file| TypeFile {
                        file: file.file.clone(),
                        declares: match file.tree.root.get("type").map(|entry| &entry.value.kind) {
                            Some(TreeKind::Text(text)) => Some(text.clone()),
                            _ => None,
                        },
                        digest: file.digest.clone(),
                        text: file.text.clone(),
                    })
                    .collect(),
            })
            .collect();
        let registry = Registry::build(parts, UnitTable::product());
        self.read.registry = registry
            .problems()
            .iter()
            .map(
                |problem| match load_text::registry_problem(problem, &folder_of) {
                    ProblemLines::Line(text) => ProblemShown::Line(text),
                    ProblemLines::Diagnostics {
                        path,
                        text,
                        diagnostics,
                    } => ProblemShown::File(Shown {
                        path,
                        document: document_of(text),
                        diagnostics: diagnostics.to_vec(),
                    }),
                },
            )
            .collect();
        // The command files of the pack groups the registry holds, each file once (A10).
        let mut groups: Vec<GroupFile> = Vec::new();
        for (place, folder, pack, group) in group_parts {
            let held = registry.commands().iter().any(|command| {
                command.id == group.id
                    && matches!(command.kind, CommandKind::Group)
                    && pack
                        .as_ref()
                        .is_some_and(|pack| command.origin == CommandOrigin::Pack(pack.clone()))
            });
            let known = groups.iter().any(|known| known.ids.contains(&group.id));
            if !held || known {
                continue;
            }
            let path = load_text::pack_file(&folder_of(place, &folder), &group.file);
            if let Some(same) = groups.iter_mut().find(|known| known.file.path == path) {
                same.ids.push(group.id);
                continue;
            }
            let document = document_of(&group.text);
            let script = hbs_script::parse(&document);
            groups.push(GroupFile {
                file: PlanFile {
                    file: InputFile {
                        path: path.clone(),
                        bytes: group.text.into_bytes(),
                        digest: group.digest,
                    },
                    path,
                    document,
                    script,
                    imports: Vec::new(),
                },
                ids: vec![group.id],
            });
        }
        let selected: Vec<_> = registry
            .packs()
            .iter()
            .filter(|pack| pack.selected)
            .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
            .collect();
        let snapshot = RegistrySnapshot {
            generation: Generation(1),
            content: registry_content_digest(&selected, registry.pins()),
            registry: Arc::new(registry),
        };
        Ok(Registered {
            snapshot,
            packs,
            drivers,
            groups,
        })
    }

    /// A5: the model the profile names, beside the layer that wrote it, with its value.
    fn model(
        &mut self,
        chain: &Chain,
        profile: &DutProfile,
        units: &UnitTable,
    ) -> Result<Option<(InputFile, SimModel)>, CliError> {
        let Some(sim) = &profile.sim else {
            return Ok(None);
        };
        let layer = chain.layer_of(profile.source_of("sim"));
        let path = resolve_sibling(&layer.file.path, &sim.value).map_err(|error| {
            let message = match &error {
                InputError::PathForm { text } => text::model_path(
                    &layer.file.path,
                    &place(&layer.document, sim.range.start),
                    text,
                ),
                InputError::Read { .. } | InputError::DigestMismatch { .. } => text::input(&error),
            };
            self.stop(Stop::new(message, CliError::Input(error)))
        })?;
        let file = read_input_limited(&path, None, InputClass::SimModel.limits())
            .map_err(|error| self.stop(Stop::input(error)))?;
        let (tree, document) = toml(&file).map_err(|stop| self.stop(stop))?;
        let decoded = decode_sim_model(&tree, units);
        let errors = count_errors(&decoded.diagnostics);
        self.read.model.push(Shown {
            path: path.clone(),
            document,
            diagnostics: decoded.diagnostics,
        });
        match decoded.value {
            Some(model) => Ok(Some((file, model))),
            None => Err(self.stop(Stop::new(
                text::decode(&path, errors),
                CliError::Decode { path },
            ))),
        }
    }
}

/// Steps A0 to A10 of `hbs_cli.md` 20.4. On success every diagnostic and every registry
/// problem line is written to `err` in the order of 20.5 item 2.
pub(crate) fn load(
    request: &Request<'_>,
    install: &Install,
    err: &mut dyn Write,
) -> Result<Loaded, CliError> {
    load_at(request, install, err, None)
}

/// Discovery before choosing a project reads only the install and explicitly enabled user packs.
pub(crate) fn installed_equipment(
    install: &Install,
    root: &hbs_machine_store::read::StoreRoot,
    err: &mut dyn Write,
) -> Result<Registered, CliError> {
    Loader {
        read: Read::default(),
        err,
    }
    .registry(install, None, Some(root))
}

pub(crate) fn equipment_registry(
    bench: &Path,
    install: &Install,
    root: &hbs_machine_store::read::StoreRoot,
    err: &mut dyn Write,
) -> Result<Registered, CliError> {
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    let project = loader.project(&[bench])?;
    loader.registry(install, project.as_ref(), Some(root))
}

pub(crate) fn load_at(
    request: &Request<'_>,
    install: &Install,
    err: &mut dyn Write,
    root: Option<&hbs_machine_store::read::StoreRoot>,
) -> Result<Loaded, CliError> {
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    let given: Vec<&InputRef> = match request.tests {
        Tests::Run(tests) => tests.iter().collect(),
        Tests::One(test) => vec![test],
    };

    // A0: at least one test file; the paths Unicode, in this order; `run`'s `out` absolute.
    if given.is_empty() {
        return Err(loader.stop(Stop::new(
            load_text::no_test_files().to_owned(),
            CliError::TestCount { count: 0 },
        )));
    }
    let mut texts = Vec::new();
    for test in &given {
        texts.push(loader.unicode(&test.path)?);
    }
    loader.unicode(&request.dut.path)?;
    loader.unicode(install.packs())?;
    let out = match request.out {
        None => None,
        Some(out) => {
            loader.unicode(out)?;
            loader.unicode(install.sim_host())?;
            let absolute = std::path::absolute(out).map_err(|error| {
                let detail = error.to_string();
                loader.stop(Stop::new(
                    text::out_path(out, &detail),
                    CliError::OutPath {
                        path: out.to_path_buf(),
                        detail,
                    },
                ))
            })?;
            Some(absolute)
        }
    };

    // A1: the test files.
    let mut tests = Vec::new();
    for (test, text) in given.iter().zip(texts) {
        tests.push(loader.test(test, text)?);
    }

    // A2: the project.
    let paths: Vec<_> = tests.iter().map(|test| test.path.as_path()).collect();
    let project = loader.project(&paths)?;

    // A3: the registry, from the product place and the project place.
    let Registered {
        snapshot,
        packs,
        groups,
        drivers,
    } = loader.registry(
        install,
        project.as_ref(),
        // A simulation run reads this PC's trust record too (FR-FNB-4), so that its packs are
        // named in the state they are used in; `root` itself says a bench run.
        root.or(install.machine_root()),
    )?;
    let registry = Arc::clone(&snapshot.registry);
    let units = registry.units();

    // A4: the run's profile chain.
    let expected: Vec<Digest> = request.dut.expected.iter().cloned().collect();
    let (chain, profile) = read_chain(&request.dut.path, &expected, units);
    loader.read.dut = chain.shown().collect();
    let profile = profile.map_err(|stop| loader.stop(stop))?;

    // A5, A6: the model and the procedure file.
    let model = if root.is_some() {
        None
    } else {
        loader.model(&chain, &profile, units)?
    };
    let procedures = read_procedures(&chain).map_err(|stop| loader.stop(stop))?;
    // A7: the closure of each test file's imports.
    let closed: Vec<Closed> = tests.iter().map(close).collect();

    // A8: the listed profiles, beside the run's profile, each name once, each with its
    // procedure files (judgment D-19). A name with no file beside the run's profile is
    // missing, one that does not read is unreadable (judgment D-21).
    let mut names: Vec<Name> = Vec::new();
    for test in &tests {
        for name in listed_profiles(&test.script) {
            if name != profile.name && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    let mut listed: Vec<ListedProfile> = Vec::new();
    let mut listed_files: Vec<Vec<InputFile>> = Vec::new();
    for name in names {
        let leaf = profile_beside(&request.dut.path, &name);
        if let Ok(false) = leaf.try_exists() {
            listed.push(ListedProfile {
                name,
                state: ListedState::Missing,
            });
            continue;
        }
        let (read, found) = read_chain(&leaf, &[], units);
        loader.read.listed.extend(read.shown());
        let state = match found.and_then(|found| Ok((found, read_procedures(&read)?))) {
            Ok((found, procedures)) => {
                let mut files = read.files();
                files.extend(
                    procedures
                        .iter()
                        .flat_map(|procedure| procedure.files.iter())
                        .map(|file| file.file.clone()),
                );
                listed_files.push(files);
                ListedState::Loaded {
                    profile: Box::new(found),
                    procedures,
                }
            }
            Err(stop) => ListedState::Unreadable(reason(&stop.message)),
        };
        listed.push(ListedProfile { name, state });
    }

    // A9: the images.
    let images: Vec<ImageFact> = profile
        .images
        .iter()
        .map(|image| ImageFact {
            name: image.name.clone(),
            state: image_state(&chain.layer_of(profile.source_of("image")).file.path, image),
        })
        .collect();

    // A10: the plan.
    let reaches: Vec<Reach> = tests
        .iter()
        .zip(&closed)
        .map(|(test, closed)| {
            let mut scripts: Vec<&Script> = vec![&test.script];
            scripts.extend(closed.files.iter().map(|file| &file.script));
            scripts.extend(
                procedures
                    .iter()
                    .flat_map(|procedure| procedure.files.iter())
                    .map(|file| &file.script),
            );
            let offered = groups
                .iter()
                .map(|group| hbs_plan::OfferedGroup {
                    script: &group.file.script,
                    ids: &group.ids,
                })
                .collect::<Vec<_>>();
            hbs_plan::reached_pack_groups(&scripts, &registry, &offered).map(|reach| Reach {
                files: reach.files,
                ids: reach.groups,
            })
        })
        .collect::<Result<_, _>>()
        .map_err(|error| {
            let hbs_plan::ReachError::OfferedTwice { id } = &error;
            let detail = crate::console_format!(
                "two pack files offer the command group {}",
                "팩 파일 두 개가 명령 그룹 {}을 준다",
                id.as_text()
            );
            loader.stop(Stop::new(
                crate::console_format!(
                    "hbs: pack command reach: Unavailable ({detail})",
                    "hbs: 팩 명령 도달: 쓸 수 없음({detail})"
                ),
                CliError::GroupReach { detail },
            ))
        })?;
    let files = Files {
        tests: &tests,
        closed: &closed,
        procedures: &procedures,
        listed: &listed,
        run: &profile.name,
        groups: &groups,
        reaches: &reaches,
    };
    let mut plan = plan(files, &registry, &profile, request.tests);
    // GEN-R-19: a test whose run writes more lines than a record holds is told so now.
    hbs_plan::warn_record_lines(&mut plan, hbs_record::MAX_RECORD_LINES);

    // The diagnostics of the plan's files, then of the other files read, then the registry
    // problem lines (20.5 item 2).
    let mut data_files: Vec<(Digest, PathBuf)> = Vec::new();
    for (test, closed) in tests.iter().zip(&closed) {
        data_files.push((test.file.digest.clone(), test.path.clone()));
        for file in &closed.files {
            data_files.push((file.file.digest.clone(), file.path.clone()));
        }
    }
    for file in files.others() {
        if !data_files
            .iter()
            .any(|(digest, path)| *digest == file.file.digest && *path == file.path)
        {
            data_files.push((file.file.digest.clone(), file.path.clone()));
        }
    }
    let mut lines = Lines::new(&data_files);
    let shown = plan_shown(&plan, files);
    for shown in &shown {
        lines.file(shown, true);
    }
    let read = &loader.read;
    for shown in read.project.iter().chain(&read.dut).chain(&read.listed) {
        lines.file(shown, true);
    }
    for shown in &read.model {
        lines.file(shown, true);
    }
    lines.problems(&read.registry);
    for line in &lines.lines {
        say(loader.err, line);
    }
    let findings = lines.findings;
    // Judgment D-22: the record of this version names one procedure file, the nearest
    // layer's. A run whose plan runs lines of another procedure file (a farther layer's, one a
    // procedure file imports) stops here, before anything is written or started: those lines
    // would have no input in the record. `check` and `plan` read and show them all.
    if request.out.is_some() {
        let unlisted = unlisted_procedures(&plan, &procedures, &tests, &closed);
        if !unlisted.is_empty() {
            let paths: Vec<String> = unlisted
                .iter()
                .map(|file| file.path.display().to_string())
                .collect();
            let detail = crate::console_format!(
                "the plan runs lines of procedure files the record of this version cannot name (it names the nearest one only): {}",
                "계획이 이 판의 기록이 적지 못하는 절차 파일의 줄을 돌린다(기록은 가장 가까운 것 하나만 적는다): {}",
                paths.join(", ")
            );
            say(
                loader.err,
                &crate::console_format!(
                    "hbs: --dut: Unavailable ({detail})",
                    "hbs: --dut: 쓸 수 없음({detail})"
                ),
            );
            return Err(CliError::RunOption {
                option: "--dut",
                detail,
            });
        }
    }

    let plan_files = shown
        .into_iter()
        .map(|shown| (shown.path, shown.document))
        .collect();
    let inputs = Inputs {
        tests: tests
            .into_iter()
            .zip(closed)
            .map(|(test, closed)| {
                let imports = closed.files.into_iter().map(|file| file.file).collect();
                (test.file, imports)
            })
            .collect(),
        snapshot,
        packs,
        drivers,
        dut: chain.files(),
        profile,
        model,
        procedure: procedures
            .first()
            .and_then(|procedure| procedure.files.first())
            .map(|file| file.file.clone()),
        listed: listed_files,
        pinned_packs: project
            .as_ref()
            .map(|(_, project)| project.packs.iter().map(|pin| pin.id.clone()).collect())
            .unwrap_or_default(),
        images,
        plan_files,
    };
    Ok(Loaded {
        plan,
        findings,
        out,
        inputs,
    })
}

impl<'a> Files<'a> {
    /// The command files the input of test file `index` reaches, in the order first named.
    fn reached(self, index: usize) -> impl Iterator<Item = &'a PlanFile> {
        self.reaches
            .get(index)
            .into_iter()
            .flat_map(|reach| reach.files.iter())
            .map(move |file| &self.groups[*file].file)
    }

    /// The procedure files and the command files the inputs reach, test file after test file:
    /// in a plan input, after the closure.
    fn others(self) -> impl Iterator<Item = &'a PlanFile> {
        (0..self.tests.len()).flat_map(move |index| self.after_closure(index).files)
    }

    /// The files of the input of test file `index` after its closure, in the order of the
    /// input (`hbs_cli.md` 20.4 A10): the procedure files of the run's profile, nearest layer
    /// first, each followed by the files its imports reach; then those of each listed profile
    /// the file's `duts` lines name that was read, in the order of the names; then the command
    /// files the input reaches. With where each procedure file stands, counted from the first
    /// of these files.
    fn after_closure(self, index: usize) -> AfterClosure<'a> {
        let mut placed: Vec<(&'a PlanFile, usize)> = Vec::new();
        let place = |placed: &mut Vec<(&'a PlanFile, usize)>, procedures: &'a [Procedures]| {
            let mut roots = Vec::new();
            for procedure in procedures {
                let base = placed.len();
                roots.push(base);
                placed.extend(procedure.files.iter().map(|file| (file, base)));
            }
            roots
        };
        let run = place(&mut placed, self.procedures);
        let mut listed = Vec::new();
        if let Some(test) = self.tests.get(index) {
            for name in listed_profiles(&test.script) {
                if name == *self.run {
                    continue;
                }
                let Some(entry) = self.listed.iter().find(|entry| entry.name == name) else {
                    unreachable!("A8 did not look at the listed profile {}", name.as_str())
                };
                let roots = match &entry.state {
                    ListedState::Loaded { procedures, .. } => Some(place(&mut placed, procedures)),
                    ListedState::Unreadable(_) => Some(Vec::new()),
                    ListedState::Missing => None,
                };
                listed.push((entry, roots));
            }
        }
        let first = placed.len();
        placed.extend(self.reached(index).map(|file| (file, first)));
        AfterClosure {
            files: placed.iter().map(|(file, _)| *file).collect(),
            bases: placed.iter().map(|(_, base)| *base).collect(),
            run,
            listed,
        }
    }
}

/// The files of one plan input after the test file's closure ([`Files::after_closure`]).
struct AfterClosure<'a> {
    files: Vec<&'a PlanFile>,
    /// For each file, the index (among these files) of the first file of its closure: what its
    /// imports are counted from.
    bases: Vec<usize>,
    /// Where the run's procedure files stand, nearest layer first.
    run: Vec<usize>,
    /// Each listed profile the test file names but the run's, in the order of the names: where
    /// its procedure files stand, or `None` for a missing one (no plan entry).
    listed: Vec<(&'a ListedProfile, Option<Vec<usize>>)>,
}

/// The procedure files of the run's profile but the nearest layer's whose lines the plan runs
/// (judgment D-22), and that no test file's input names otherwise: the files a record of this
/// version cannot name.
fn unlisted_procedures<'a>(
    plan: &Plan,
    procedures: &'a [Procedures],
    tests: &[Test],
    closed: &[Closed],
) -> Vec<&'a PlanFile> {
    let mut used: Vec<&Digest> = Vec::new();
    let mut walk: Vec<&hbs_plan::PlanNode> = Vec::new();
    for scope in plan.scopes() {
        walk.extend(scope.setup.iter().chain(&scope.teardown));
    }
    for test in plan.tests() {
        walk.extend(test.setup.iter().chain(&test.body).chain(&test.teardown));
    }
    while let Some(node) = walk.pop() {
        used.push(&node.step.input);
        match &node.kind {
            hbs_plan::PlanNodeKind::Step(step) => walk.extend(&step.nodes),
            hbs_plan::PlanNodeKind::Call(call) => walk.extend(&call.nodes),
            hbs_plan::PlanNodeKind::Repeat { nodes, .. }
            | hbs_plan::PlanNodeKind::ForEach { nodes, .. } => walk.extend(nodes),
            _ => {}
        }
    }
    let named = |digest: &Digest| {
        let nearest = procedures
            .first()
            .and_then(|procedure| procedure.files.first())
            .is_some_and(|file| file.file.digest == *digest);
        let input = tests.iter().zip(closed).any(|(test, closed)| {
            test.file.digest == *digest
                || closed.files.iter().any(|file| file.file.digest == *digest)
        });
        nearest || input
    };
    let mut unlisted: Vec<&PlanFile> = Vec::new();
    for file in procedures
        .iter()
        .flat_map(|procedure| procedure.files.iter())
    {
        let digest = &file.file.digest;
        if used.contains(&digest)
            && !named(digest)
            && !unlisted.iter().any(|seen| seen.file.digest == *digest)
        {
            unlisted.push(file);
        }
    }
    unlisted
}

/// A2: the project folder of the test files at `paths`: `find_project` of each path made
/// absolute (`std::path::absolute`, nothing else changed), and the same answer for all of them
/// (one folder, or none for all): no project wins over another (`hbs_cli.md` 20.4).
fn project_of(paths: &[&Path]) -> Result<Option<PathBuf>, Stop> {
    let mut first: Option<(&Path, Option<PathBuf>)> = None;
    for path in paths {
        let absolute = std::path::absolute(path).map_err(|error| {
            let detail = error.to_string();
            Stop::new(
                load_text::absolute_path(path, &detail),
                CliError::AbsolutePath {
                    path: path.to_path_buf(),
                    detail,
                },
            )
        })?;
        let found = find_project(&absolute).map_err(|error| {
            Stop::new(
                load_text::project(path, &error),
                CliError::Project {
                    path: path.to_path_buf(),
                    error,
                },
            )
        })?;
        match &first {
            None => first = Some((path, found)),
            Some((first_path, first_found)) => {
                if *first_found != found {
                    return Err(Stop::new(
                        load_text::projects_differ(first_path, path),
                        CliError::ProjectsDiffer {
                            first: first_path.to_path_buf(),
                            other: path.to_path_buf(),
                        },
                    ));
                }
            }
        }
    }
    Ok(first.and_then(|(_, found)| found))
}

/// A10: the plan input of each test file and the plan. `files` of an input are the test file
/// and its closure, then the procedure files of the run's profile (each with the files its
/// imports reach), then those of each listed profile the file names that was read, then the
/// command files of the pack groups it reaches (`reach`, [`Files::after_closure`]); `listed`
/// are the profiles that file's `duts` lines name, but the run's and the missing ones, in that
/// order. The farther layers' procedure files of each profile are its
/// [`ProcedureLayers`](hbs_plan::ProcedureLayers) (judgment D-22).
fn plan(files: Files<'_>, registry: &Registry, profile: &DutProfile, which: Tests<'_>) -> Plan {
    let mut sources: Vec<Vec<SourceFile<'_>>> = Vec::new();
    let mut pack_groups: Vec<Vec<(CommandId, usize)>> = Vec::new();
    let mut procedures: Vec<Option<usize>> = Vec::new();
    let mut run_layers: Vec<Vec<usize>> = Vec::new();
    let mut entries: Vec<Vec<Listed<'_>>> = Vec::new();
    let mut listed_layers: Vec<Vec<Vec<usize>>> = Vec::new();
    for (index, (test, closed)) in files.tests.iter().zip(files.closed).enumerate() {
        let mut input = vec![SourceFile {
            document: &test.document,
            script: &test.script,
            digest: &test.file.digest,
            imports: closed.imports.clone(),
        }];
        input.extend(closed.files.iter().map(PlanFile::source));
        let offset = input.len();
        let after = files.after_closure(index);
        input.extend(
            after
                .files
                .iter()
                .zip(&after.bases)
                .map(|(file, base)| file.source_at(offset + base)),
        );
        let at =
            |roots: &[usize]| -> Vec<usize> { roots.iter().map(|root| offset + root).collect() };
        let run = at(&after.run);
        procedures.push(run.first().copied());
        run_layers.push(run.iter().skip(1).copied().collect());
        let first = offset + after.files.len() - files.reached(index).count();
        let mut reached = Vec::new();
        if let Some(reach) = files.reaches.get(index) {
            for (id, file) in &reach.ids {
                let Some(at) = reach.files.iter().position(|known| known == file) else {
                    unreachable!("a group command reached is in a command file reached")
                };
                reached.push((id.clone(), first + at));
            }
        }
        sources.push(input);
        pack_groups.push(reached);
        let mut named = Vec::new();
        let mut farther = Vec::new();
        for (entry, roots) in &after.listed {
            match (&entry.state, roots) {
                (ListedState::Loaded { profile, .. }, Some(roots)) => {
                    let roots = at(roots);
                    named.push(Listed::Profile(DutInput {
                        profile: profile.as_ref(),
                        procedures: roots.first().copied(),
                    }));
                    farther.push(roots.iter().skip(1).copied().collect());
                }
                (ListedState::Unreadable(reason), _) => {
                    named.push(Listed::NotLoaded {
                        name: entry.name.clone(),
                        reason: reason.clone(),
                    });
                    farther.push(Vec::new());
                }
                // Not there: no entry, so the plan says `dut-profile-unknown` (judgment D-21).
                (ListedState::Missing, _) | (ListedState::Loaded { .. }, None) => {}
            }
        }
        entries.push(named);
        listed_layers.push(farther);
    }
    let listed_views: Vec<Vec<&[usize]>> = listed_layers
        .iter()
        .map(|layers| layers.iter().map(Vec::as_slice).collect())
        .collect();
    let layers: Vec<ProcedureLayers<'_>> = run_layers
        .iter()
        .zip(&listed_views)
        .map(|(run, listed)| ProcedureLayers { run, listed })
        .collect();
    let inputs: Vec<PlanInput<'_>> = sources
        .iter()
        .zip(&pack_groups)
        .zip(&procedures)
        .zip(&entries)
        .map(|(((files, pack_groups), procedures), listed)| PlanInput {
            files,
            pack_groups,
            registry,
            dut: Some(DutInput {
                profile,
                procedures: *procedures,
            }),
            listed,
        })
        .collect();
    match (which, inputs.as_slice(), layers.as_slice()) {
        (Tests::One(_), [input], [layers]) => hbs_plan::build_with(input, *layers),
        _ => hbs_plan::build_run_with(&inputs, &layers),
    }
}

/// The diagnostics of the plan's files, by the plan's file number: each file is the first
/// input file with that digest, in the order of the inputs (the test file, its closure, the
/// procedure files, the command files; test file after test file). The first test file's are
/// `Plan::diagnostics`, every other file's `Plan::foreign_diagnostics`.
fn plan_shown(plan: &Plan, files: Files<'_>) -> Vec<Shown> {
    let mut sources: Vec<(&Digest, &Path, &TextDocument)> = Vec::new();
    for (index, (test, closed)) in files.tests.iter().zip(files.closed).enumerate() {
        sources.push((&test.file.digest, &test.path, &test.document));
        let after = files.after_closure(index);
        for file in closed.files.iter().chain(after.files) {
            sources.push((&file.file.digest, &file.path, &file.document));
        }
    }
    plan.files()
        .iter()
        .enumerate()
        .map(|(index, digest)| {
            let Some((_, path, document)) = sources.iter().find(|(seen, _, _)| *seen == digest)
            else {
                unreachable!("the plan's file {index} is no file of its inputs")
            };
            let diagnostics = if index == 0 {
                plan.diagnostics().to_vec()
            } else {
                plan.foreign_diagnostics()
                    .iter()
                    .filter(|(file, _)| usize::try_from(*file).is_ok_and(|file| file == index))
                    .map(|(_, diagnostic)| diagnostic.clone())
                    .collect()
            };
            Shown {
                path: path.to_path_buf(),
                document: (*document).clone(),
                diagnostics,
            }
        })
        .collect()
}

/// A7: the closure of one test file's imports, read from the disk (`read_import`).
fn close(test: &Test) -> Closed {
    closure_of(&test.text, &test.document, &test.script, &test.file.digest)
}

/// The closure of the imports of the file at `path` (as text), read from the disk: the root's
/// own import lines resolved and the files they reach, each with its own.
fn closure_of(path: &str, document: &TextDocument, script: &Script, digest: &Digest) -> Closed {
    let mut read: Vec<InputFile> = Vec::new();
    let mut reader = |importing: &str, written: &str| {
        let result = read_import(Path::new(importing), written);
        let source = import_source(&result);
        if let ImportRead::File { file, .. } = result {
            read.push(file);
        }
        source
    };
    let closure = close_imports(
        RootFile {
            path,
            document,
            script,
            digest,
        },
        &mut reader,
    );
    let sources = closure.files();
    let paths = closure.paths();
    let imports = sources
        .first()
        .map(|root| root.imports.clone())
        .unwrap_or_default();
    let files = sources
        .iter()
        .zip(&paths)
        .skip(1)
        .map(|(source, path)| {
            let Some(file) = read
                .iter()
                .find(|file| file.path.to_string_lossy() == *path)
            else {
                unreachable!("the closure holds {path}, which the reader did not read")
            };
            PlanFile {
                path: PathBuf::from(path),
                file: file.clone(),
                document: source.document.clone(),
                script: source.script.clone(),
                imports: source.imports.clone(),
            }
        })
        .collect();
    Closed { imports, files }
}

/// A6: the procedure files of a profile chain, nearest layer first (judgment D-22): for each
/// layer that writes `procedures`, the file it names beside that layer's file, read, as text
/// and a script, with the closure of its imports (A7, the rule of a test file's). A path
/// outside the rule or a file that does not read stops with the message of 20.9.
fn read_procedures(chain: &Chain) -> Result<Vec<Procedures>, Stop> {
    let mut found = Vec::new();
    for layer in &chain.layers {
        let Some(procedures) = &layer.procedures else {
            continue;
        };
        let path = resolve_sibling(&layer.file.path, &procedures.value).map_err(|error| {
            let message = match &error {
                InputError::PathForm { text } => load_text::procedure_path(
                    &layer.file.path,
                    &place(&layer.document, procedures.range.start),
                    text,
                ),
                InputError::Read { .. } | InputError::DigestMismatch { .. } => text::input(&error),
            };
            Stop::new(message, CliError::Input(error))
        })?;
        let file =
            read_input_limited(&path, None, InputClass::Procedure.limits()).map_err(Stop::input)?;
        let document = text_of(&path, &file)?;
        let script = hbs_script::parse(&document);
        let Some(text) = path.to_str() else {
            return Err(Stop::new(
                text::not_unicode(&path),
                CliError::NotUnicode { path: path.clone() },
            ));
        };
        let closed = closure_of(text, &document, &script, &file.digest);
        let mut files = vec![PlanFile {
            path,
            file,
            document,
            script,
            imports: closed.imports,
        }];
        files.extend(closed.files);
        found.push(Procedures { files });
    }
    Ok(found)
}

/// A4 for the profile file `leaf`: its name, its chain (`expected`: the digests of the files,
/// or none), each file decoded as a layer with the name its file name gives, the layers
/// resolved. The files read are in the answer whatever the outcome.
fn read_chain(
    leaf: &Path,
    expected: &[Digest],
    units: &UnitTable,
) -> (Chain, Result<DutProfile, Stop>) {
    let mut layers = Vec::new();
    let profile = chain_profile(leaf, expected, units, &mut layers);
    (Chain { layers }, profile)
}

fn chain_profile(
    leaf: &Path,
    expected: &[Digest],
    units: &UnitTable,
    layers: &mut Vec<Layer>,
) -> Result<DutProfile, Stop> {
    profile_name_of(leaf).map_err(Stop::input)?;
    let chain = read_profile_chain(leaf, expected)
        .map_err(|error| Stop::new(load_text::chain(&error, leaf), CliError::Chain(error)))?;
    let decoded = decode_profile_chain(&chain, units).map_err(|error| match error {
        ProfileDecodeError::File(error) => {
            Stop::new(load_text::chain(&error, leaf), CliError::Chain(error))
        }
        ProfileDecodeError::EmptyChain => unreachable!("a chain read has its leaf"),
    })?;
    for (file, findings) in chain.files.into_iter().zip(decoded.layers) {
        let document = text_of(&file.path, &file)?;
        layers.push(Layer {
            file,
            document,
            name: findings.name,
            diagnostics: findings.diagnostics,
            procedures: findings.procedures,
        });
    }
    match decoded.profile {
        Some(profile) => Ok(profile),
        None => {
            let Some(first) = layers
                .iter()
                .find(|layer| count_errors(&layer.diagnostics) != 0)
            else {
                unreachable!("a refused decoded chain has an error finding")
            };
            Err(Stop::new(
                text::decode(&first.file.path, count_errors(&first.diagnostics)),
                CliError::Decode {
                    path: first.file.path.clone(),
                },
            ))
        }
    }
}

/// A9: the fact of one image, its path relative to the file of the layer that wrote it, read
/// with the format and the base its entry declares (a raw binary only where it is declared,
/// `hbs_files.md` 22). The absence of a file is told by the file system, not by the words of
/// the read's error (`hbs_cli.md` 8.2: those are the system's).
pub(crate) fn image_state(layer: &Path, image: &Image) -> ImageState {
    let Ok(path) = resolve_sibling(layer, &image.path.value) else {
        return ImageState::Unreadable {
            detail: load_text::image_path(&image.path.value),
        };
    };
    image_at(&path, image)
}

pub(crate) fn image_at(path: &Path, image: &Image) -> ImageState {
    match read_input_limited(path, None, InputClass::Image.limits()) {
        Ok(file) => match image_segments(&file.bytes, image.format, image.base) {
            Ok(segments) => ImageState::Present {
                digest: file.digest,
                segments: segments.segments,
            },
            Err(error) => ImageState::Unreadable {
                detail: load_text::image(&error),
            },
        },
        Err(InputError::Read { detail, .. }) => match path.try_exists() {
            Ok(false) => ImageState::Missing,
            Ok(true) | Err(_) => ImageState::Unreadable {
                detail: load_text::image_unread(&format!("{}: {detail}", path.display())),
            },
        },
        Err(InputError::DigestMismatch { .. } | InputError::PathForm { .. }) => unreachable!(
            "read_input without an expected digest only fails to read (hbs_files.md 4)"
        ),
    }
}

/// The reason of a listed profile that was not loaded: the first line of the message the
/// same failure of the run's profile writes, without its `hbs: ` (`hbs_cli.md` 20.4 A8).
fn reason(message: &str) -> String {
    let first = message.lines().next().unwrap_or_default();
    // Every message of 8.2 and 20.9 starts with `hbs: `.
    first.strip_prefix("hbs: ").unwrap_or(first).to_owned()
}

/// A TOML file as a tree, and its text for the positions of its diagnostics (8.2 rows `Toml`).
fn toml(file: &InputFile) -> Result<(Tree, TextDocument), Stop> {
    let toml_stop = |error: TomlError| {
        Stop::new(
            text::toml_message(&file.path, &file.bytes, &error),
            CliError::Toml {
                path: file.path.clone(),
                error,
            },
        )
    };
    let tree = parse_toml(&file.bytes).map_err(toml_stop)?;
    match TextDocument::parse(&file.bytes) {
        Ok(document) => Ok((tree, document)),
        // `parse_toml` read the same bytes as UTF-8 first; were they not, this is the error it
        // would have given.
        Err(TextError::InvalidUtf8 { valid_up_to, .. }) => {
            Err(toml_stop(TomlError::InvalidUtf8 { valid_up_to }))
        }
    }
}

/// A test or procedure file as text (8.2 row `Text`).
fn text_of(path: &Path, file: &InputFile) -> Result<TextDocument, Stop> {
    TextDocument::parse(&file.bytes).map_err(|error| {
        let TextError::InvalidUtf8 {
            valid_up_to,
            error_len,
        } = error;
        Stop::new(
            text::not_utf8(
                path,
                &utf8_place(&file.bytes, valid_up_to),
                &text::bytes_shown(&file.bytes, valid_up_to, error_len),
            ),
            CliError::Text {
                path: path.to_path_buf(),
                error,
            },
        )
    })
}

/// The document of a text a registry part carries (a `String`, so UTF-8).
fn document_of(text: &str) -> TextDocument {
    match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => unreachable!("a string is UTF-8: {error:?}"),
    }
}

/// The project pack place is given to the loader only when it is there (S2-C decisions 32
/// item 2): a folder, or a place the file system cannot say about (then discovery names the
/// failure). A missing one, or a file of that name, is no place.
fn is_given(place: &Path) -> bool {
    match fs::metadata(place) {
        Ok(found) => found.is_dir(),
        Err(error) => error.kind() != ErrorKind::NotFound,
    }
}

#[cfg(test)]
mod tests {
    //! The project search of A2 on paths no readable test file can have: the refusals of
    //! `find_project` and of `std::path::absolute` reach the load as the rows of 20.9. The
    //! slips these catch: a refusal answered with another error, another path in the error or
    //! the message, and a refusal looked past.

    use std::path::{Path, PathBuf};

    use hbs_files::FindProjectError;
    use hbs_testkit::scratch_dir;

    use super::project_of;
    use crate::error::CliError;

    /// The stop of `project_of` for one path: its message and error.
    fn refused(path: &Path) -> (String, CliError) {
        match project_of(&[path]) {
            Ok(found) => panic!("{} found {found:?}", path.display()),
            Err(stop) => (stop.message, stop.error),
        }
    }

    /// `\\?\` paths are not resolved by `std::path::absolute`, so a `..` in one is
    /// `ParentSegment` (`hbs_cli.md` 20.4).
    #[test]
    fn a_parent_segment_the_absolute_path_keeps_is_refused() {
        crate::presentation::korean_transcript();
        let path = Path::new(r"\\?\C:\프로젝트 폴더\tests\..\t 1.hbt");
        assert_eq!(
            refused(path),
            (
                r"hbs: \\?\C:\프로젝트 폴더\tests\..\t 1.hbt: 프로젝트를 찾지 않았다: ..가 든 경로"
                    .to_owned(),
                CliError::Project {
                    path: path.to_path_buf(),
                    error: FindProjectError::ParentSegment,
                }
            )
        );
    }

    /// A folder name the file system takes as no name (`<`): looking for `hbstudio.toml` in it
    /// fails otherwise than "not found", and that is `Read` with the path looked at. Nothing is
    /// there to read; the look fails at once.
    #[test]
    fn a_failed_look_for_the_project_file_is_a_read_error_of_that_path() {
        crate::presentation::korean_transcript();
        let folder = scratch_dir("cli-loader-look").join("a<b");
        let (message, error) = refused(&folder.join("t 1.hbt"));
        let looked = folder.join("hbstudio.toml");
        match error {
            CliError::Project {
                path,
                error: FindProjectError::Read { path: at, detail },
            } => {
                assert_eq!(path, folder.join("t 1.hbt"));
                assert_eq!(at, looked);
                assert_eq!(
                    message,
                    format!(
                        "hbs: {}: 프로젝트 파일인지 보지 못했다: {detail}",
                        looked.display()
                    )
                );
            }
            other => panic!("{other:?}"),
        }
    }

    /// `std::path::absolute` refuses the empty path: `AbsolutePath` with its detail.
    #[test]
    fn a_path_that_cannot_be_made_absolute_is_absolute_path() {
        crate::presentation::korean_transcript();
        let (message, error) = refused(Path::new(""));
        let CliError::AbsolutePath { path, detail } = error else {
            panic!("{error:?}");
        };
        assert_eq!(path, PathBuf::new());
        assert_eq!(
            message,
            format!("hbs: : 절대 경로로 만들지 못했다: {detail}")
        );
    }
}
