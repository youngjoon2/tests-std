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

use crate::reading::read_import;
use hbs_bench::{DutProfile, Image, Project, SimModel, decode_project, decode_sim_model};
use hbs_catalog::{
    CommandId, CommandKind, CommandOrigin, Generation, PackPlace, Registry, RegistrySnapshot,
};
use hbs_files::{
    ImportRead, InputClass, InputError, InputFile, PROJECT_FILE, PackPlaces, ProfileDecodeError,
    TomlError, decode_profile_chain, find_project, image_segments, import_source, parse_toml,
    profile_beside, profile_name_of, project_pack_place, read_input_limited, read_profile_chain,
    registry_content_digest, resolve_sibling,
};
use hbs_plan::{
    Assembly, FileOrigin, ImageFact, ImageState, ImportTarget, ListedSource, Plan,
    ProfileProcedures, RootFile, Selection, SourceFile, close_imports, listed_profiles,
};
use hbs_schema::language::LocalizedText;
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
use crate::packs::program::Form;
use crate::text::{self, say};

/// The test files of a load (`hbs_cli.md` 20.4 A10): the plan is built of them in this order.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Tests<'a> {
    /// The files, in the order received (`hbs check`, `hbs run`).
    Run(&'a [InputRef]),
    /// The one file (`hbs plan`).
    One(&'a InputRef),
}

/// What one load reads: the test files and the DUT profile of the run, the selection, and the
/// output folder of `hbs run`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Request<'a> {
    pub(crate) tests: Tests<'a>,
    pub(crate) dut: &'a InputRef,
    /// The tests the request selects (`--test`, `--tag`; judgment D-20): the plan does not
    /// apply a test it leaves out (`hbs_plan::build_run_selected`). Empty: every test.
    pub(crate) selection: &'a Selection,
    /// `hbs run`'s `out`: A0 sees that it and the simulator host of the install are Unicode
    /// and makes it absolute. `None` for `hbs check` and `hbs plan`, which write no folder and
    /// start no simulator.
    pub(crate) out: Option<&'a Path>,
    /// The run suite file of a suite run (ADR 0058): then the test files are its entries' files
    /// in entry order, the selection is empty, and the plan is the suite's. `None`: no suite.
    pub(crate) suite: Option<&'a InputRef>,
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
    /// The procedure files of the run's profile (judgment D-22, `hbs_cli.md` 20.4 A6): the one
    /// of each layer of its chain that writes `procedures`, nearest layer first, each followed
    /// by the files its imports reach, in closure order. The record of version 3 names every
    /// one (20.8).
    pub(crate) procedures: Vec<InputFile>,
    /// The files of each listed profile that was read, in the order of A8: its chain, leaf
    /// first, then its procedure files with the files their imports reach (judgment D-19).
    pub(crate) listed: Vec<Vec<InputFile>>,
    /// For each test file, in the order received, the places in `listed` of the listed profiles
    /// that were read and that file names, in the order it names them (A10's `listed` of its
    /// plan input): the listed profiles of a run of that file alone (FX-START,
    /// `run_inputs::test_digests`).
    pub(crate) listed_of_tests: Vec<Vec<usize>>,
    /// The packs the project file pins (`[pack]`), in its order (GEN-V-13: `hbs check` counts
    /// their registry problems).
    pub(crate) pinned_packs: Vec<TypeName>,
    /// The project folder of the test files (A2), when they are in a project: where `hbs check`
    /// looks for the bench files that name a profile the project does not have (GEN-X-05).
    pub(crate) project: Option<PathBuf>,
    /// The fact of each image of the profile, in the profile's order.
    pub(crate) images: Vec<ImageFact>,
    /// The files of the plan by its file number (`Plan::files`): the path and the text of the
    /// first input file with that digest (the order of `plan_shown`), for the place of a
    /// refusing diagnostic or of a refusal of preflight.
    pub(crate) plan_files: Vec<(PathBuf, TextDocument)>,
    /// The tests of a Python or CSV file (ADR 0076), when the load is of one.
    pub(crate) live: Option<crate::packs::program::Tests>,
    /// The run suite of a suite run (ADR 0058): its file, its decoded value, and its scope file
    /// with the files its imports reach, in closure order.
    pub(crate) suite: Option<SuiteRead>,
}

/// The run suite a suite run read (ADR 0058).
#[derive(Debug)]
pub(crate) struct SuiteRead {
    pub(crate) file: InputFile,
    pub(crate) value: hbs_bench::suite::Suite,
    pub(crate) scope: Option<(InputFile, Vec<InputFile>)>,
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
    /// The run suite file's diagnostics (ADR 0058): the decoder's, then the plan's on it.
    suite: Vec<Shown>,
    project: Vec<Shown>,
    dut: Vec<Shown>,
    listed: Vec<Shown>,
    model: Vec<Shown>,
    registry: Vec<ProblemShown>,
}

/// Why a load stops: the message (8.2 or 20.9; two lines with an excerpt) and the error, and
/// for a stop of a profile's chain or procedure files the message in both languages: the reason
/// of a listed profile that was not loaded is said in both (FX-GEN-W request 2, A8).
struct Stop {
    message: Message,
    error: CliError,
}

/// The message of a stop in both languages (boxed: a stop is the error of many results).
struct Message(Box<LocalizedText>);

impl Message {
    /// The message as the console writes it.
    fn text(&self) -> &str {
        self.0.text(crate::presentation::language())
    }
}

impl Stop {
    /// A stop whose message is `words`, said in the console's language.
    fn words(words: LocalizedText, error: CliError) -> Stop {
        Stop {
            message: Message(Box::new(words)),
            error,
        }
    }

    fn input(error: InputError) -> Stop {
        Stop::words(
            LocalizedText::render(|lang| text::input_in(lang, &error)),
            CliError::Input(error),
        )
    }
}

/// The stop of a run suite that is not the run's (`CliError::Suite`, `hbs_cli.md` 「엔진 제어의
/// 묶음 시작」): `hbs: 실행 묶음: 쓸 수 없음(<까닭>)`, the refusal's spelling `detail`.
fn suite_refused(detail: &'static str, words: LocalizedText) -> Stop {
    let message = hbs_schema::human_text!(
        |lang| "hbs: Run suite: Unavailable ({})",
        "hbs: 실행 묶음: 쓸 수 없음({})",
        words.text(lang)
    );
    Stop::words(message, CliError::Suite { detail, words })
}

/// The name a run suite file's name gives (ADR 0058): its last path component without
/// [`SUITE_SUFFIX`](hbs_bench::suite::SUITE_SUFFIX), letter case included, when a name is left
/// in front of it.
fn suite_name(path: &Path) -> Option<&str> {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(hbs_bench::suite::SUITE_SUFFIX))
        .filter(|name| !name.is_empty())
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

impl Procedures {
    /// The files as the plan input of one layer (`hbs_plan::ProfileProcedures`).
    fn sources(&self) -> Vec<SourceFile<'_>> {
        self.files.iter().map(PlanFile::source).collect()
    }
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
    /// The profile file or its chain or its procedure files could not be read: the reason in
    /// both languages.
    Unreadable(LocalizedText),
    /// No file `<name>.dut.toml` is beside the run's profile. The plan says
    /// `dut-profile-unknown`.
    Missing,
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
        for shown in &self.read.suite {
            lines.file(shown, true);
        }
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
        say(self.err, stop.message.text());
        stop.error
    }

    /// The path as text; a path that is not Unicode ends the load.
    fn unicode(&mut self, path: &Path) -> Result<String, CliError> {
        match path.to_str() {
            Some(text) => Ok(text.to_owned()),
            None => Err(self.stop(Stop::words(
                LocalizedText::render(|lang| text::not_unicode_in(lang, path)),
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

    /// A run suite's file (ADR 0058, `hbs_cli.md` 「엔진 제어의 묶음 시작」): read under its
    /// limits with its digest, decoded with its own name, and held against the request: no
    /// selection beside the suite's (`suite_selection`), the test files its entries name, in
    /// entry order (`suite_entries`), a profile it declares when it declares any (`suite_duts`).
    /// A suite that does not decode is `suite_invalid`, its diagnostics written. Paths are
    /// compared made absolute (`std::path::absolute`: `.` and `..` taken away as written).
    fn suite(
        &mut self,
        suite: &InputRef,
        request: &Request<'_>,
        tests: &[&InputRef],
    ) -> Result<(hbs_bench::suite::Suite, InputFile, Option<PathBuf>), CliError> {
        use hbs_wire::control::{SUITE_DUTS, SUITE_ENTRIES, SUITE_INVALID, SUITE_SELECTION};
        if !request.selection.tests.is_empty() || !request.selection.tags.is_empty() {
            return Err(self.stop(suite_refused(
                SUITE_SELECTION,
                hbs_schema::human_text!(
                    "a suite's entries select its tests: the start gives no selection",
                    "묶음의 항목이 테스트를 고른다. 시작은 선택을 주지 않는다"
                ),
            )));
        }
        let (decoded, file) = self.suite_file(suite)?;
        let Some(value) = decoded else {
            let path = suite.path.display().to_string();
            let errors = self
                .read
                .suite
                .last()
                .map_or(0, |shown| count_errors(&shown.diagnostics));
            let noun = text::plural(errors, "decode error", "decode errors");
            return Err(self.stop(suite_refused(
                SUITE_INVALID,
                hbs_schema::human_text!("{path}: {errors} {noun}", "{path}: 복호 오류 {errors}개"),
            )));
        };
        let place = |relative: &str| {
            resolve_sibling(&suite.path, relative)
                .ok()
                .and_then(|path| std::path::absolute(path).ok())
        };
        let given = |path: &Path| std::path::absolute(path).ok();
        let entries_fit = value.entries.len() == tests.len()
            && value.entries.iter().zip(tests).all(|(entry, test)| {
                place(&entry.file.value).is_some_and(|at| Some(at) == given(&test.path))
            });
        if !entries_fit {
            return Err(self.stop(suite_refused(
                SUITE_ENTRIES,
                hbs_schema::human_text!(
                    "the test files are not the suite's entries in entry order",
                    "테스트 파일이 묶음의 항목을 항목 차례로 푼 것이 아니다"
                ),
            )));
        }
        if let Some(duts) = &value.duts {
            let leaf = given(&request.dut.path);
            let declared = duts
                .iter()
                .any(|dut| place(&dut.value).is_some_and(|at| Some(at) == leaf));
            if !declared {
                return Err(self.stop(suite_refused(
                    SUITE_DUTS,
                    hbs_schema::human_text!(
                        "the run's profile is none of the profiles the suite declares",
                        "실행의 프로필이 묶음이 선언한 프로필이 아니다"
                    ),
                )));
            }
        }
        let scope = match &value.scope {
            Some(scope) => Some(
                resolve_sibling(&suite.path, &scope.value)
                    .map_err(|error| self.stop(Stop::input(error)))?,
            ),
            None => None,
        };
        Ok((value, file, scope))
    }

    /// The run suite file `suite`, read under its limits (`InputClass::Suite`) with the digest it
    /// must have when one is given, as TOML, and decoded with the name its file name gives: the
    /// decoded value, `None` when the decoder found an error (its diagnostics are the last of
    /// [`Read::suite`], written by the next stop), and the file. A read or a TOML error is the
    /// load error of 8.2; then a file whose name is not `<name>.suite.toml` is `suite_invalid`
    /// (ADR 0058: the name is the file's own). The order is the one of SUITE-N1's start.
    fn suite_file(
        &mut self,
        suite: &InputRef,
    ) -> Result<(Option<hbs_bench::suite::Suite>, InputFile), CliError> {
        use hbs_bench::suite::decode_suite;
        let file = read_input_limited(
            &suite.path,
            suite.expected.as_ref(),
            InputClass::Suite.limits(),
        )
        .map_err(|error| self.stop(Stop::input(error)))?;
        let (tree, document) = toml(&file).map_err(|stop| self.stop(stop))?;
        let Some(name) = suite_name(&suite.path) else {
            return Err(self.stop(suite_refused(
                hbs_wire::control::SUITE_INVALID,
                hbs_schema::human_text!(
                    "the name of a suite file ends with .suite.toml",
                    "묶음 파일의 이름은 .suite.toml로 끝난다"
                ),
            )));
        };
        let decoded = decode_suite(&tree, Some(name));
        self.read.suite.push(Shown {
            path: suite.path.clone(),
            document,
            diagnostics: decoded.diagnostics,
        });
        Ok((decoded.value, file))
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
            None => Err(self.stop(Stop::words(
                LocalizedText::render(|lang| text::decode_in(lang, &path, errors)),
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
            let at = place(&layer.document, sim.range.start);
            let message = LocalizedText::render(|lang| match &error {
                InputError::PathForm { text } => {
                    text::model_path_in(lang, &layer.file.path, &at, text)
                }
                InputError::Read { .. }
                | InputError::Limit { .. }
                | InputError::DigestMismatch { .. } => text::input_in(lang, &error),
            });
            self.stop(Stop::words(message, CliError::Input(error)))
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
            None => Err(self.stop(Stop::words(
                LocalizedText::render(|lang| text::decode_in(lang, &path, errors)),
                CliError::Decode { path },
            ))),
        }
    }
}

/// A9: the facts of the profile's images.
fn image_facts(chain: &Chain, profile: &DutProfile) -> Vec<ImageFact> {
    profile
        .images
        .iter()
        .map(|image| ImageFact {
            name: image.name.clone(),
            state: image_state(&chain.layer_of(profile.source_of("image")).file.path, image),
        })
        .collect()
}

impl Loader<'_, '_> {
    /// A Python or CSV test that this load does not take, with why.
    fn live_refused(&mut self, detail: LocalizedText) -> CliError {
        self.stop(Stop::words(
            hbs_schema::human_text!(
                |lang| "hbs: Python or CSV test: Unavailable ({})",
                "hbs: 파이썬·CSV 테스트: 쓸 수 없음({})",
                detail.text(lang)
            ),
            CliError::LiveTest { detail },
        ))
    }

    /// The steps A1 to A10 for a Python or CSV test (ADR 0076): the file, its project, the
    /// registry, the profile, its model and its images as for every test; then the tests of the
    /// file, held against the command sets the profile names, and the plan whose lines the tests
    /// ask for as they run. A file with a line that does not resolve has a plan that refuses.
    fn live(
        mut self,
        form: Form,
        test: &InputRef,
        request: &Request<'_>,
        install: &Install,
        root: Option<&hbs_machine_store::read::StoreRoot>,
        out: Option<PathBuf>,
    ) -> Result<Loaded, CliError> {
        let file = read_input_limited(
            &test.path,
            test.expected.as_ref(),
            InputClass::Test.limits(),
        )
        .map_err(|error| self.stop(Stop::input(error)))?;
        let document = text_of(&test.path, &file).map_err(|stop| self.stop(stop))?;
        let project = self.project(&[test.path.as_path()])?;
        let trusted = root.or(install.machine_root());
        let Registered {
            snapshot,
            packs,
            drivers,
            ..
        } = self.registry(install, project.as_ref(), trusted)?;
        let registry = Arc::clone(&snapshot.registry);
        let units = registry.units();
        let expected: Vec<Digest> = request.dut.expected.iter().cloned().collect();
        let (chain, profile) = read_chain(&request.dut.path, &expected, units);
        self.read.dut = chain.shown().collect();
        let profile = profile.map_err(|stop| self.stop(stop))?;
        let model = self.model(&chain, &profile, units)?;
        let images = image_facts(&chain, &profile);
        let live = crate::packs::program::read(
            form,
            document.as_str(),
            &profile,
            &registry,
            &packs,
            trusted,
        );
        let plan = hbs_plan::program::live::live_plan(
            &document,
            &file.digest,
            &live.tests,
            &live.findings,
            &profile,
            &registry,
        )
        .map_err(|why| self.live_refused(why))?;
        let named = [(file.digest.clone(), test.path.clone())];
        let mut lines = Lines::new(&named);
        lines.file(
            &Shown {
                path: test.path.clone(),
                document: document.clone(),
                diagnostics: plan.diagnostics().to_vec(),
            },
            true,
        );
        let read = &self.read;
        for shown in read.project.iter().chain(&read.dut).chain(&read.model) {
            lines.file(shown, true);
        }
        lines.problems(&read.registry);
        for line in &lines.lines {
            say(self.err, line);
        }
        Ok(Loaded {
            plan,
            findings: lines.findings,
            out,
            inputs: Inputs {
                tests: vec![(file, Vec::new())],
                snapshot,
                packs,
                drivers,
                dut: chain.files(),
                profile,
                model,
                procedures: Vec::new(),
                listed: Vec::new(),
                listed_of_tests: vec![Vec::new()],
                pinned_packs: project
                    .as_ref()
                    .map(|(_, project)| project.packs.iter().map(|pin| pin.id.clone()).collect())
                    .unwrap_or_default(),
                project: project.map(|(folder, _)| folder),
                images,
                plan_files: vec![(test.path.clone(), document)],
                live: Some(live),
                suite: None,
            },
        })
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

/// One layer of a bench file read for `hbs check --bench`: its bytes, its tree and its text.
pub(crate) struct BenchText {
    pub(crate) file: InputFile,
    pub(crate) tree: Tree,
    pub(crate) document: TextDocument,
}

/// `hbs check --bench` (`hbs_cli.md` 20.5.2, and "P2-C · 로컬 벤치 층"): the bench file at
/// `path` and the local layer beside it (`hbs_files::read_bench_layers`, unchecked) read as
/// TOML, after the path and the product place of the install are seen to be Unicode (as A0).
/// Once both layers were read, the first line names the local layer. A stop writes its message
/// (8.2, or the bench layers' table) and is the error.
pub(crate) fn bench_file(
    path: &Path,
    install: &Install,
    err: &mut dyn Write,
) -> Result<(BenchText, Option<BenchText>), CliError> {
    use hbs_files::bench_layers::{BenchLayerError, LocalExpect, read_bench_layers};
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    loader.unicode(path)?;
    loader.unicode(install.packs())?;
    let files = match read_bench_layers(path, None, &LocalExpect::Unchecked) {
        Ok(files) => files,
        Err(BenchLayerError::Shared(error)) => return Err(loader.stop(Stop::input(error))),
        Err(error) => {
            let fault = match error {
                BenchLayerError::NotBenchName { path } => {
                    crate::BenchLayerFault::NotBenchName { path }
                }
                BenchLayerError::Local(error) => {
                    let place = match &error {
                        InputError::Read { path, .. }
                        | InputError::Limit { path, .. }
                        | InputError::DigestMismatch { path, .. } => path.clone(),
                        InputError::PathForm { text } => PathBuf::from(text),
                    };
                    crate::BenchLayerFault::Unreadable { path: place, error }
                }
                // The command line expects nothing of the local layer: no presence differs.
                BenchLayerError::Shared(_) | BenchLayerError::LocalPresence { .. } => {
                    unreachable!("an unchecked read of the layers gives no presence mismatch")
                }
            };
            let error = CliError::from(fault);
            text::say(loader.err, &text::bench_error(&error));
            return Err(error);
        }
    };
    text::say(
        loader.err,
        &crate::bench::layers::first_line_in(
            crate::presentation::language(),
            files.local.as_ref().map(|file| file.path.as_path()),
        ),
    );
    let mut layer = |file: InputFile| {
        toml(&file)
            .map(|(tree, document)| BenchText {
                file,
                tree,
                document,
            })
            .map_err(|stop| loader.stop(stop))
    };
    let shared = layer(files.shared)?;
    let local = files.local.map(&mut layer).transpose()?;
    Ok((shared, local))
}

/// What `hbs check --bench` loads beside the bench file (20.5.2): the registry, the project
/// folder of the bench file when it is in one, the packs its project file pins, and whether the
/// project file's diagnostics hold an error.
pub(crate) struct BenchContext {
    pub(crate) registry: Arc<Registry>,
    pub(crate) project: Option<PathBuf>,
    pub(crate) pinned: Vec<TypeName>,
    pub(crate) findings: bool,
}

/// A2 and A3 for the bench file at `bench`, as for a test file there: its project and project
/// file, and the registry of the product place, the user place of the install and the project
/// place, with this PC's trust record as a check reads it. The project file's diagnostics and
/// the registry problem lines are written (20.9); a stop writes its message and is the error.
pub(crate) fn bench_context(
    bench: &Path,
    install: &Install,
    err: &mut dyn Write,
) -> Result<BenchContext, CliError> {
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    let project = loader.project(&[bench])?;
    let Registered { snapshot, .. } =
        loader.registry(install, project.as_ref(), install.machine_root())?;
    let mut lines = Lines::new(&[]);
    for shown in &loader.read.project {
        lines.file(shown, true);
    }
    lines.problems(&loader.read.registry);
    for line in &lines.lines {
        say(loader.err, line);
    }
    Ok(BenchContext {
        registry: snapshot.registry,
        pinned: project
            .as_ref()
            .map(|(_, project)| project.packs.iter().map(|pin| pin.id.clone()).collect())
            .unwrap_or_default(),
        project: project.map(|(folder, _)| folder),
        findings: lines.findings,
    })
}

/// What `hbs convert` reads beside the CSV file (ADR 0056, `hbs_cli.md` 23): A2 and A3 for the
/// new `.hbt` file at `destination`, as for a test file there: its project and project file, and
/// the registry of the product place, the user place of the install and the project place, with
/// this PC's trust record as a check reads it. The project file's diagnostics and the registry
/// problem lines are written (20.9); a stop writes its message and is the error. `destination`
/// is the file to be made: it need not be there.
pub(crate) fn conversion_registry(
    destination: &Path,
    install: &Install,
    err: &mut dyn Write,
) -> Result<Arc<Registry>, CliError> {
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    loader.unicode(destination)?;
    loader.unicode(install.packs())?;
    let project = loader.project(&[destination])?;
    let Registered { snapshot, .. } =
        loader.registry(install, project.as_ref(), install.machine_root())?;
    let mut lines = Lines::new(&[]);
    for shown in &loader.read.project {
        lines.file(shown, true);
    }
    lines.problems(&loader.read.registry);
    for line in &lines.lines {
        say(loader.err, line);
    }
    Ok(snapshot.registry)
}

/// A profile a bench file names, read as A8 reads a listed profile (20.5.2): its chain from the
/// file `leaf`, each file's diagnostics written and counted (the second value: one is an error),
/// the layers resolved. A profile that cannot be read or used is its reason in both languages
/// (FX-GEN-W request 2), the first line of the message the same failure of a run's profile
/// writes.
pub(crate) fn bench_profile(
    leaf: &Path,
    units: &UnitTable,
    err: &mut dyn Write,
) -> (Result<DutProfile, LocalizedText>, bool) {
    let (chain, found) = read_chain(leaf, &[], units);
    let mut lines = Lines::new(&[]);
    for shown in chain.shown() {
        lines.file(&shown, true);
    }
    for line in &lines.lines {
        say(err, line);
    }
    (found.map_err(|stop| reason(&stop)), lines.findings)
}

/// The run suite file the command line's `--suite` names (ADR 0058, `hbs_cli.md` 「실행 묶음」의
/// 「명령줄」): what [`read_suite`] read, for the run, check or plan to be made of it.
#[derive(Debug)]
pub(crate) struct SuiteFile {
    /// The digest of the bytes read: the load that follows reads the file again and holds it
    /// to these bytes.
    pub(crate) digest: Digest,
    /// The entries' test files, each resolved from the suite file's folder
    /// (`hbs_files::resolve_sibling`), in entry order.
    pub(crate) entries: Vec<PathBuf>,
    /// The DUT profile files the suite declares, resolved in the same way, in its order; `None`
    /// when it declares none.
    pub(crate) duts: Option<Vec<PathBuf>>,
}

/// Reads the run suite file at `path` for the command line (ADR 0058) as the engine's start reads
/// it (`Loader::suite_file`): its bytes under the limits of `InputClass::Suite`, its TOML, its
/// name and its decoding; then resolves its entries and its profiles from its folder. Every
/// failure is a load error (exit 2, no folder): a file that cannot be read or is not TOML is its
/// 8.2 line, a file whose name is not `<name>.suite.toml` is the refusal `suite_invalid` of the
/// engine's start (the same words), and a suite that does not decode writes its diagnostics (7.3)
/// and then the `Decode` line of 8.2. Nothing else is read: the test files and the profiles are
/// the load's.
pub(crate) fn read_suite(path: &Path, err: &mut dyn Write) -> Result<SuiteFile, CliError> {
    let mut loader = Loader {
        read: Read::default(),
        err,
    };
    loader.unicode(path)?;
    let suite = InputRef {
        path: path.to_path_buf(),
        expected: None,
    };
    let (decoded, file) = loader.suite_file(&suite)?;
    let Some(value) = decoded else {
        let errors = loader
            .read
            .suite
            .last()
            .map_or(0, |shown| count_errors(&shown.diagnostics));
        return Err(loader.stop(Stop::words(
            LocalizedText::render(|lang| text::decode_in(lang, path, errors)),
            CliError::Decode {
                path: path.to_path_buf(),
            },
        )));
    };
    let mut resolve = |relative: &str| {
        resolve_sibling(path, relative).map_err(|error| loader.stop(Stop::input(error)))
    };
    let mut entries = Vec::with_capacity(value.entries.len());
    for entry in &value.entries {
        entries.push(resolve(&entry.file.value)?);
    }
    let duts = match &value.duts {
        Some(duts) => {
            let mut resolved = Vec::with_capacity(duts.len());
            for dut in duts {
                resolved.push(resolve(&dut.value)?);
            }
            Some(resolved)
        }
        None => None,
    };
    Ok(SuiteFile {
        digest: file.digest,
        entries,
        duts,
    })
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
        return Err(loader.stop(Stop::words(
            LocalizedText::render(|lang| load_text::no_test_files_in(lang).to_owned()),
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
                loader.stop(Stop::words(
                    LocalizedText::render(|lang| text::out_path_in(lang, out, &detail)),
                    CliError::OutPath {
                        path: out.to_path_buf(),
                        detail,
                    },
                ))
            })?;
            Some(absolute)
        }
    };

    // A Python or CSV test (ADR 0076) is loaded by itself: its lines are not the script's.
    if let Some((form, test)) = given
        .iter()
        .find_map(|test| Form::of(&test.path).map(|form| (form, *test)))
    {
        if given.len() > 1 || request.suite.is_some() {
            return Err(loader.live_refused(hbs_schema::human_text!(
                "a Python or CSV test runs as the one test file of its run",
                "파이썬·CSV 테스트는 한 실행에 테스트 파일 하나로만 돌림"
            )));
        }
        return loader.live(form, test, request, install, root, out);
    }

    // A run suite (ADR 0058): its file, then its scope file after the test files.
    let suite = match request.suite {
        Some(suite) => {
            loader.unicode(&suite.path)?;
            Some(loader.suite(suite, request, &given)?)
        }
        None => None,
    };

    // A1: the test files.
    let mut tests = Vec::new();
    for (test, text) in given.iter().zip(texts) {
        tests.push(loader.test(test, text)?);
    }
    let scope = match suite.as_ref().and_then(|(_, _, scope)| scope.as_ref()) {
        Some(path) => {
            let text = loader.unicode(path)?;
            let scope = InputRef {
                path: path.clone(),
                expected: None,
            };
            Some(loader.test(&scope, text)?)
        }
        None => None,
    };

    // A2: the project.
    let paths: Vec<_> = tests
        .iter()
        .chain(&scope)
        .map(|test| test.path.as_path())
        .collect();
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
    let scope_closed: Option<Closed> = scope.as_ref().map(close);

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
    // The place in `listed_files` of each name that was read (FX-START).
    let mut read_at: Vec<(Name, usize)> = Vec::new();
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
                read_at.push((name.clone(), listed_files.len()));
                listed_files.push(files);
                ListedState::Loaded {
                    profile: Box::new(found),
                    procedures,
                }
            }
            Err(stop) => ListedState::Unreadable(reason(&stop)),
        };
        listed.push(ListedProfile { name, state });
    }
    let listed_of_tests: Vec<Vec<usize>> = tests
        .iter()
        .map(|test| {
            listed_profiles(&test.script)
                .into_iter()
                .filter(|name| *name != profile.name)
                .filter_map(|name| {
                    read_at
                        .iter()
                        .find(|(read, _)| *read == name)
                        .map(|(_, at)| *at)
                })
                .collect()
        })
        .collect();

    // A9: the images.
    let images = image_facts(&chain, &profile);

    // A10: the plan input of each test file (`hbs_plan::assemble`, FX-GEN-W request 1): the
    // file and its closure, the procedure files of every layer of the run's profile, those of
    // each listed profile the file names, the command files of the pack groups reached.
    let run_layers: Vec<Vec<SourceFile<'_>>> = procedures.iter().map(Procedures::sources).collect();
    let listed_layers: Vec<Vec<Vec<SourceFile<'_>>>> = listed
        .iter()
        .map(|entry| match &entry.state {
            ListedState::Loaded { procedures, .. } => {
                procedures.iter().map(Procedures::sources).collect()
            }
            ListedState::Unreadable(_) | ListedState::Missing => Vec::new(),
        })
        .collect();
    let offered: Vec<hbs_plan::OfferedGroup<'_>> = groups
        .iter()
        .map(|group| hbs_plan::OfferedGroup {
            script: &group.file.script,
            ids: &group.ids,
        })
        .collect();
    // A suite's scope file is assembled as a test file is, after the test files (ADR 0058).
    let mut assemblies: Vec<Assembly<'_>> = Vec::with_capacity(tests.len() + 1);
    let assembled: Vec<(&Test, &Closed)> = tests
        .iter()
        .zip(&closed)
        .chain(scope.iter().zip(&scope_closed))
        .collect();
    for (test, closed) in assembled.iter().copied() {
        let mut closure = vec![SourceFile {
            document: &test.document,
            script: &test.script,
            digest: &test.file.digest,
            imports: closed.imports.clone(),
        }];
        closure.extend(closed.files.iter().map(PlanFile::source));
        let found = |name: &Name| -> ListedSource<'_, '_> {
            let Some(at) = listed.iter().position(|entry| entry.name == *name) else {
                unreachable!("A8 did not look at the listed profile {}", name.as_str())
            };
            match &listed[at].state {
                ListedState::Loaded { profile, .. } => ListedSource::Profile(ProfileProcedures {
                    profile,
                    layers: &listed_layers[at],
                }),
                ListedState::Unreadable(reason) => ListedSource::Unreadable(reason),
                ListedState::Missing => ListedSource::Missing,
            }
        };
        let assembled = hbs_plan::assemble(
            &closure,
            Some(ProfileProcedures {
                profile: &profile,
                layers: &run_layers,
            }),
            found,
            &registry,
            &offered,
            |offer| groups[offer].file.source(),
        )
        .map_err(|error| {
            let hbs_plan::ReachError::OfferedTwice { id } = &error;
            let detail = hbs_schema::human_text!(
                "two pack files offer the command group {}",
                "팩 파일 두 개가 같은 명령 그룹을 준다: {}",
                id.as_text()
            );
            loader.stop(Stop::words(
                hbs_schema::human_text!(
                    |lang| "hbs: pack command reach: Unavailable ({})",
                    "hbs: 팩 명령 도달: 쓸 수 없음({})",
                    detail.text(lang)
                ),
                CliError::GroupReach { detail },
            ))
        })?;
        assemblies.push(assembled);
    }
    let mut plan = match &suite {
        Some((value, _, _)) => hbs_plan::build_suite_assembled(
            value,
            assemblies.get(tests.len()),
            assemblies.get(..tests.len()).unwrap_or(&[]),
        ),
        None => hbs_plan::build_assembled(&assemblies, request.selection),
    };
    // GEN-R-19: a test whose run writes more lines than a record holds is told so now.
    hbs_plan::warn_record_lines(&mut plan, hbs_record::MAX_RECORD_LINES);

    // Where each file of an input comes from: its path, its text and its digest.
    let placed = |index: usize, origin: FileOrigin| -> (&Path, &TextDocument, &Digest) {
        let (test, closed) = assembled[index];
        let file = match origin {
            FileOrigin::Closure(0) => {
                return (&test.path, &test.document, &test.file.digest);
            }
            FileOrigin::Closure(at) => &closed.files[at - 1],
            FileOrigin::Run { layer, file } => &procedures[layer].files[file],
            FileOrigin::Listed { entry, layer, file } => {
                let name = assemblies[index].listed()[entry].name();
                let Some(ListedState::Loaded { procedures, .. }) = listed
                    .iter()
                    .find(|listed| listed.name == *name)
                    .map(|listed| &listed.state)
                else {
                    unreachable!("an assembled listed profile with files was read")
                };
                &procedures[layer].files[file]
            }
            FileOrigin::Group(offer) => &groups[offer].file,
        };
        (&file.path, &file.document, &file.file.digest)
    };

    // The diagnostics of the plan's files, then of the other files read, then the registry
    // problem lines (20.5 item 2). The files a diagnostic's data may name: the test files and
    // their closures first, then the other files of the inputs, each (digest, path) once.
    let mut data_files: Vec<(Digest, PathBuf)> = Vec::new();
    let mut others: Vec<(Digest, PathBuf)> = Vec::new();
    for (index, assembly) in assemblies.iter().enumerate() {
        for origin in assembly.origins() {
            let (path, _, digest) = placed(index, *origin);
            let list = match origin {
                FileOrigin::Closure(_) => &mut data_files,
                _ => &mut others,
            };
            list.push((digest.clone(), path.to_path_buf()));
        }
    }
    for file in others {
        if !data_files.contains(&file) {
            data_files.push(file);
        }
    }
    let mut lines = Lines::new(&data_files);
    // The suite file's diagnostics first (ADR 0058): its decoder's, then the plan's on it.
    if let (Some(suite_shown), Some(scope)) = (loader.read.suite.first_mut(), plan.suite()) {
        suite_shown
            .diagnostics
            .extend(scope.diagnostics.iter().cloned());
    }
    for shown in &loader.read.suite {
        lines.file(shown, true);
    }
    let shown = plan_shown(&plan, &assemblies, placed);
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
    drop(assemblies);
    drop(assembled);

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
        procedures: procedures
            .iter()
            .flat_map(|procedure| procedure.files.iter())
            .map(|file| file.file.clone())
            .collect(),
        listed: listed_files,
        listed_of_tests,
        pinned_packs: project
            .as_ref()
            .map(|(_, project)| project.packs.iter().map(|pin| pin.id.clone()).collect())
            .unwrap_or_default(),
        project: project.map(|(folder, _)| folder),
        images,
        plan_files,
        live: None,
        suite: suite.map(|(value, file, _)| SuiteRead {
            file,
            value,
            scope: scope.zip(scope_closed).map(|(scope, closed)| {
                (
                    scope.file,
                    closed.files.into_iter().map(|file| file.file).collect(),
                )
            }),
        }),
    };
    Ok(Loaded {
        plan,
        findings,
        out,
        inputs,
    })
}

/// A2: the project folder of the test files at `paths`: `find_project` of each path made
/// absolute (`std::path::absolute`, nothing else changed), and the same answer for all of them
/// (one folder, or none for all): no project wins over another (`hbs_cli.md` 20.4).
fn project_of(paths: &[&Path]) -> Result<Option<PathBuf>, Stop> {
    let mut first: Option<(&Path, Option<PathBuf>)> = None;
    for path in paths {
        let absolute = std::path::absolute(path).map_err(|error| {
            let detail = error.to_string();
            Stop::words(
                LocalizedText::render(|lang| load_text::absolute_path_in(lang, path, &detail)),
                CliError::AbsolutePath {
                    path: path.to_path_buf(),
                    detail,
                },
            )
        })?;
        let found = find_project(&absolute).map_err(|error| {
            Stop::words(
                LocalizedText::render(|lang| load_text::project_in(lang, path, &error)),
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
                    return Err(Stop::words(
                        LocalizedText::render(|lang| {
                            load_text::projects_differ_in(lang, first_path, path)
                        }),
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

/// The diagnostics of the plan's files, by the plan's file number: each file is the first
/// input file with that digest, in the order of the inputs (each input's files in the order of
/// `hbs_plan::assemble`, test file after test file); `placed` names an input file by its input
/// and its origin. The first test file's are `Plan::diagnostics`, every other file's
/// `Plan::foreign_diagnostics`.
fn plan_shown<'p>(
    plan: &Plan,
    assemblies: &[Assembly<'_>],
    placed: impl Fn(usize, FileOrigin) -> (&'p Path, &'p TextDocument, &'p Digest),
) -> Vec<Shown> {
    let sources: Vec<(&Digest, &Path, &TextDocument)> = assemblies
        .iter()
        .enumerate()
        .flat_map(|(index, assembly)| {
            assembly
                .origins()
                .iter()
                .map(move |origin| (index, *origin))
        })
        .map(|(index, origin)| {
            let (path, document, digest) = placed(index, origin);
            (digest, path, document)
        })
        .collect();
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
            let at = place(&layer.document, procedures.range.start);
            let words = LocalizedText::render(|lang| match &error {
                InputError::PathForm { text } => {
                    load_text::procedure_path_in(lang, &layer.file.path, &at, text)
                }
                InputError::Read { .. }
                | InputError::Limit { .. }
                | InputError::DigestMismatch { .. } => text::input_in(lang, &error),
            });
            Stop::words(words, CliError::Input(error))
        })?;
        let file =
            read_input_limited(&path, None, InputClass::Procedure.limits()).map_err(Stop::input)?;
        let document = text_of(&path, &file)?;
        let script = hbs_script::parse(&document);
        let Some(text) = path.to_str() else {
            return Err(Stop::words(
                LocalizedText::render(|lang| text::not_unicode_in(lang, &path)),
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
    let chain_stop = |error: hbs_files::ChainError| {
        Stop::words(
            LocalizedText::render(|lang| load_text::chain_in(lang, &error, leaf)),
            CliError::Chain(error),
        )
    };
    let chain = read_profile_chain(leaf, expected).map_err(chain_stop)?;
    let decoded = decode_profile_chain(&chain, units).map_err(|error| match error {
        ProfileDecodeError::File(error) => chain_stop(error),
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
            let errors = count_errors(&first.diagnostics);
            Err(Stop::words(
                LocalizedText::render(|lang| text::decode_in(lang, &first.file.path, errors)),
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
        // The file is there (its size was read): the limit's words in the console language, as
        // the read's detail said them before the limit was a value (package FU-LIM).
        Err(InputError::Limit { exceeded, .. }) => ImageState::Unreadable {
            detail: load_text::image_unread(&format!(
                "{}: {}",
                path.display(),
                exceeded.message_in(crate::presentation::language())
            )),
        },
        Err(InputError::DigestMismatch { .. } | InputError::PathForm { .. }) => unreachable!(
            "read_input without an expected digest only fails to read (hbs_files.md 4)"
        ),
    }
}

/// The reason of a listed profile that was not loaded (`hbs_cli.md` 20.4 A8): the first line
/// of the message the same failure of the run's profile writes, without its `hbs: `, in both
/// languages (FX-GEN-W request 2). Every stop has its words in both (UXR-L1).
fn reason(stop: &Stop) -> LocalizedText {
    let first = |message: &str| -> String {
        let first = message.lines().next().unwrap_or_default();
        // Every message of 8.2 and 20.9 starts with `hbs: `.
        first.strip_prefix("hbs: ").unwrap_or(first).to_owned()
    };
    LocalizedText::render(|lang| first(stop.message.0.text(lang)))
}

/// A TOML file as a tree, and its text for the positions of its diagnostics (8.2 rows `Toml`).
fn toml(file: &InputFile) -> Result<(Tree, TextDocument), Stop> {
    let toml_stop = |error: TomlError| {
        Stop::words(
            LocalizedText::render(|lang| {
                text::toml_message_in(lang, &file.path, &file.bytes, &error)
            }),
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
        let at = utf8_place(&file.bytes, valid_up_to);
        let shown = text::bytes_shown(&file.bytes, valid_up_to, error_len);
        Stop::words(
            LocalizedText::render(|lang| text::not_utf8_in(lang, path, &at, &shown)),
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
            Err(stop) => (stop.message.text().to_owned(), stop.error),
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
                        "hbs: {}: 프로젝트 파일인지 보지 못했다: 운영체제 원문: {detail}",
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
            format!("hbs: : 절대 경로로 만들지 못했다: 운영체제 원문: {detail}")
        );
    }
}
