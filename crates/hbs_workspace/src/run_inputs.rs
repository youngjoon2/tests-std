//! Saved execution inputs from one published analysis generation (contract 27 part 5).
use crate::{AnalysisInput, AnalysisKey, LayerReason};
use hbs_schema::{Digest, language::LocalizedText};
use std::{path::Path, sync::Arc};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputs {
    pub key: AnalysisKey,
    pub test: AnalysisInput,
    /// Leaf first, followed by each parent of the selected DUT.
    pub profile_chain: Arc<[AnalysisInput]>,
    pub files: Arc<[AnalysisInput]>,
    /// Canonical paths in the same closure order as the root and imports of Plan::files.
    pub script_paths: Arc<[Option<Arc<Path>>]>,
    pub dut: Arc<Path>,
    pub digest: Digest,
    pub out: Arc<Path>,
    /// The digests [`RunInputs::digest`] is made of, by their lines (`hbs_files.md` 29.3): what a
    /// run suite's digest puts together from its entries (`crate::suite_run_digest`, ADR 0058).
    pub(crate) parts: Arc<RunInputParts>,
}

/// A listed profile read for a run: the path of its leaf, and the digests of its chain and its
/// procedure files.
pub(crate) type ListedDigests = (Arc<Path>, Arc<[Digest]>);

/// The digests of one test file's run inputs by the lines of the run input digest
/// (`hbs_files.md` 29.3), each list in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunInputParts {
    pub(crate) test: Digest,
    /// The files the test file's imports reach, in closure order.
    pub(crate) imports: Arc<[Digest]>,
    /// The DUT profile chain, leaf first.
    pub(crate) dut: Arc<[Digest]>,
    pub(crate) sim: Option<Digest>,
    pub(crate) procedure: Arc<[Digest]>,
    /// Each listed profile read: the path of its leaf and the digests of its chain and its
    /// procedure files, in the order the assembly lists them.
    pub(crate) listed: Arc<[ListedDigests]>,
    pub(crate) registry: Digest,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunInputsReason {
    NotATest,
    Stale,
    Unsaved(Arc<[Arc<Path>]>),
    NoDutProfile,
    Layer(LayerReason),
    NoRunFolder,
    Input(Arc<InputProblem>),
    /// The test file is a CSV draft that holds `lines` `unconverted` lines (ADR 0056 decision 8,
    /// package CSVD-G): it runs on no target until each is converted again or written in
    /// `.hbt`. Its words are `<path> · 초안(변환 안 된 줄 <n>)` (`draft_label`).
    Draft {
        path: Arc<Path>,
        lines: usize,
    },
}

/// Why one input of a run could not be used: the file it is about and the cause. Its words
/// ([`InputProblem::message_with_paths`]) name each location as their shower names it: a screen
/// by its path, an AI operation a place in the open project by its path from the project's root
/// and any other by its role (contract 59, 7; judgment J84).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputProblem {
    pub path: Arc<Path>,
    pub cause: InputCause,
}

/// What made a run's input unusable ([`InputProblem`]).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputCause {
    /// The test's text is over its input limit.
    Limit(hbs_files::InputLimitExceeded),
    /// A file could not be read, or a path written in a profile could not be formed.
    Input(hbs_files::InputError),
    /// The DUT profile's chain could not be read.
    Chain(hbs_files::ChainError),
    /// An import of the file could not be read: the name as written and why, in words that
    /// name no host location.
    Import { name: String, detail: LocalizedText },
}

impl InputProblem {
    /// The problem in `lang`, each location by its path.
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, &|path| path.display().to_string())
    }

    /// The problem in `lang`, each location as `show` names it: `{file} · {cause}`.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        let cause = match &self.cause {
            InputCause::Limit(exceeded) => exceeded.message_in(lang),
            InputCause::Input(error) => error.message_with_paths(lang, show),
            InputCause::Chain(error) => error.message_with_paths(lang, show),
            InputCause::Import { name, detail } => {
                format!("import '{name}' · {}", detail.text(lang))
            }
        };
        format!("{} · {cause}", show(&self.path))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunInputsState {
    Ready(Arc<RunInputs>),
    Unavailable(RunInputsReason),
}

use crate::RegistryReady;
use crate::beside::Reader;
use crate::derived::{
    BenchRead, Inputs, ListedRead, ProcedureFile, assembled, closure, files_of, read_bench,
};
use hbs_files::{
    InputClass, InputFile, RunInputFiles, RunTestFiles, collect_run_inputs, run_inputs_digest,
};
use hbs_script::Script;
use hbs_text::TextDocument;
use std::path::PathBuf;

pub fn run_folder(opened_folder: &Path, ready: &crate::RegistryReady) -> Option<Arc<Path>> {
    let project = match ready.project_file() {
        crate::ProjectFileState::Read(found) => Some(found.path.parent()?),
        crate::ProjectFileState::NotFound => None,
        _ => return None,
    };
    Some(Arc::from(hbs_files::run_folder_place(
        opened_folder,
        project,
    )))
}

pub(crate) struct Source<'a> {
    pub key: AnalysisKey,
    pub path: &'a Path,
    pub text: &'a TextDocument,
    pub script: &'a Script,
    pub leaf: &'a Path,
    pub ready: &'a RegistryReady,
    pub out: Arc<Path>,
}

/// The files the imports of `closed` reach, the root left out, in closure order; the first import
/// that could not be read is the problem (its file is the importing one).
pub(crate) fn imported_files(
    closed: &hbs_plan::Closure<'_>,
) -> Result<Vec<InputFile>, Arc<InputProblem>> {
    use hbs_plan::ImportTarget;
    use hbs_script::NodeKind;

    let mut inputs = Vec::new();
    for (index, (path, file)) in closed.paths().into_iter().zip(closed.files()).enumerate() {
        // close_imports resolves every top-level import in source order, including
        // unread files and the first import cut by MAX_CLOSURE_FILES.
        let written = file
            .script
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Import(path) => Some(&path.value),
                _ => None,
            });
        for (name, (_, target)) in written.zip(&file.imports) {
            let detail = match target {
                ImportTarget::File(_) => continue,
                ImportTarget::Missing => {
                    hbs_schema::human_text!("File not found", "파일을 찾을 수 없음")
                }
                ImportTarget::CaseMismatch { on_disk } => {
                    hbs_schema::human_text!(
                        "Path case differs · {on_disk}",
                        "경로의 대소문자가 다름 · {on_disk}"
                    )
                }
                ImportTarget::NotText => hbs_schema::human_text!(
                    "Cannot read as UTF-8 text",
                    "UTF-8 텍스트로 읽을 수 없음"
                ),
                ImportTarget::PathForm { text } => hbs_schema::human_text!(
                    "Invalid import path · {text}",
                    "가져올 경로 형식이 아님 · {text}"
                ),
                // The reader's detail is the system's text, or the words of a bound the reader
                // or the closure wrote in one language: the type does not say which, so it
                // stands as given after the marker of a sender not named (`ux.md` 13.1).
                ImportTarget::Unreadable { detail } => {
                    hbs_schema::language::LocalizedText::raw_marked(
                        hbs_schema::language::RawSource::Unnamed,
                        detail,
                    )
                }
            };
            return Err(Arc::new(InputProblem {
                path: Arc::from(Path::new(path)),
                cause: InputCause::Import {
                    name: name.to_string(),
                    detail,
                },
            }));
        }
        if index > 0 {
            inputs.push(InputFile {
                path: PathBuf::from(path),
                bytes: file.document.as_bytes().to_vec(),
                digest: file.digest.clone(),
            });
        }
    }
    Ok(inputs)
}

pub(crate) fn saved(
    source: Source<'_>,
    reader: &mut Reader<'_>,
) -> Result<Arc<RunInputs>, RunInputsReason> {
    let Source {
        key,
        path,
        text,
        script,
        leaf,
        ready,
        out,
    } = source;
    let from_file = |f: &InputFile| AnalysisInput {
        path: Arc::from(f.path.as_path()),
        digest: f.digest.clone(),
    };
    let message = |p: &Path, cause: InputCause| {
        RunInputsReason::Input(Arc::new(InputProblem {
            path: Arc::from(p),
            cause,
        }))
    };
    hbs_files::check_input_limits(text.as_bytes(), InputClass::Test.limits())
        .map_err(|error| message(path, InputCause::Limit(error)))?;
    let test = InputFile {
        path: path.to_path_buf(),
        bytes: text.as_bytes().to_vec(),
        digest: hbs_files::digest(text.as_bytes()),
    };
    let closed = closure(path, text, script, &test.digest, reader);
    let imports = match &closed {
        Some(closed) => imported_files(closed).map_err(RunInputsReason::Input)?,
        None => Vec::new(), // A non-Unicode root can reach this layer only without imports.
    };
    // The bench layer's read and input (`hbs_cli.md` 20.4 A6, A8, A10; package FX-GEN-W2): the
    // procedure files and the listed profiles' files are those `assemble` places, in its order,
    // which is the command line's A12 order.
    let read = read_bench(
        script,
        leaf,
        ready.snapshot().registry.units(),
        reader,
        &mut Inputs::default(),
    )
    .map_err(|e| RunInputsReason::Layer(LayerReason::DutProfileNotLoaded(e)))?;
    let profile = &read.run.loaded;
    let profile_chain = reader.chain(leaf);
    let chain = profile_chain
        .as_ref()
        .as_ref()
        .map_err(|e| message(leaf, InputCause::Chain(e.clone())))?;
    let mut side_file =
        |name: &str, written: Option<&str>, class| -> Result<Option<InputFile>, RunInputsReason> {
            let Some(written) = written else {
                return Ok(None);
            };
            let base = profile.layer_of(profile.profile.source_of(name));
            let path = hbs_files::resolve_sibling(base, written)
                .map_err(|e| message(base, InputCause::Input(e)))?;
            let read = reader.file(&path, class);
            read.as_ref()
                .as_ref()
                .map(|file| Some(file.clone()))
                .map_err(|e| message(&path, InputCause::Input(e.clone())))
        };
    let sim = side_file(
        "sim",
        profile.profile.sim.as_ref().map(|v| v.value.as_str()),
        InputClass::SimModel,
    )?;
    let closure_files = files_of(closed.as_ref(), text, script, &test.digest);
    let assembly = assembled(&closure_files, Some(&read), ready)
        .map_err(|e| RunInputsReason::Layer(LayerReason::PackGroups(e)))?;
    let (procedure, listed) = placed_files(&assembly, &read, leaf, reader);
    let listed: Vec<&[InputFile]> = listed.iter().map(Vec::as_slice).collect();
    let digests = collect_run_inputs(RunInputFiles {
        tests: &[RunTestFiles {
            test: &test,
            imports: &imports,
        }],
        dut: &chain.files,
        sim: sim.as_ref(),
        procedure: procedure.as_slice(),
        listed: &listed,
        registry: &ready.snapshot().content,
    });
    let files = std::iter::once(&test)
        .chain(&chain.files)
        .chain(&sim)
        .chain(&imports)
        .chain(&procedure)
        .chain(listed.iter().flat_map(|chain| chain.iter()))
        .map(from_file)
        .collect();
    Ok(Arc::new(RunInputs {
        key,
        script_paths: std::iter::once(&test)
            .chain(&imports)
            .map(|f| reader.canonical(&f.path))
            .collect(),
        test: from_file(&test),
        profile_chain: chain.files.iter().map(from_file).collect(),
        files,
        dut: Arc::from(leaf),
        digest: run_inputs_digest(&digests.as_inputs()),
        out,
        parts: Arc::new(RunInputParts {
            test: test.digest.clone(),
            imports: imports.iter().map(|f| f.digest.clone()).collect(),
            dut: chain.files.iter().map(|f| f.digest.clone()).collect(),
            sim: sim.as_ref().map(|f| f.digest.clone()),
            procedure: procedure.iter().map(|f| f.digest.clone()).collect(),
            listed: listed
                .iter()
                .filter_map(|chain| {
                    let leaf = chain.first()?;
                    Some((
                        Arc::from(leaf.path.as_path()),
                        chain.iter().map(|f| f.digest.clone()).collect(),
                    ))
                })
                .collect(),
            registry: ready.snapshot().content.clone(),
        }),
    }))
}

/// The files of the run inputs `assembly` placed (`hbs_cli.md` 20.4 A12; package FX-GEN-W2):
/// the procedure files of the run's profile in the order of the input's files (layer by
/// layer, nearest first, each followed by the files its imports reach), and for each profile of
/// [`Assembly::listed`](hbs_plan::Assembly::listed) that was read, in that order, its chain
/// (leaf first, beside the run's profile at `leaf`) then its procedure files placed the same
/// way. A listed profile that is not there or cannot be used gives no file. `assembly` was put
/// together from `read`: every place it names is a file of `read`.
fn placed_files(
    assembly: &hbs_plan::Assembly<'_>,
    read: &BenchRead,
    leaf: &Path,
    reader: &mut Reader<'_>,
) -> (Vec<InputFile>, Vec<Vec<InputFile>>) {
    let run = layers(&read.run);
    let listed: Vec<Vec<Vec<&ProcedureFile>>> = assembly
        .listed()
        .iter()
        .map(|entry| {
            read.listed
                .iter()
                .find(|(name, _)| name == entry.name())
                .map_or_else(Vec::new, |(_, listed)| match listed {
                    ListedRead::Loaded(profile) => layers(profile),
                    ListedRead::Unreadable(_) | ListedRead::Missing => Vec::new(),
                })
        })
        .collect();
    let mut procedure = Vec::new();
    let mut listed_procedures: Vec<Vec<InputFile>> = vec![Vec::new(); listed.len()];
    for origin in assembly.origins() {
        match *origin {
            hbs_plan::FileOrigin::Run { layer, file } => {
                procedure.push(run[layer][file].input_file());
            }
            hbs_plan::FileOrigin::Listed { entry, layer, file } => {
                listed_procedures[entry].push(listed[entry][layer][file].input_file());
            }
            hbs_plan::FileOrigin::Closure(_) | hbs_plan::FileOrigin::Group(_) => {}
        }
    }
    let mut files = Vec::new();
    for (entry, procedures) in assembly.listed().iter().zip(listed_procedures) {
        if !matches!(entry, hbs_plan::Listed::Profile(_)) {
            continue;
        }
        let chain = reader.chain(&hbs_files::profile_beside(leaf, entry.name()));
        let Ok(chain) = chain.as_ref() else {
            continue;
        };
        let mut chain = chain.files.clone();
        chain.extend(procedures);
        files.push(chain);
    }
    (procedure, files)
}

/// The files of each layer of `profile`'s procedures, nearest first: the procedure file, then
/// the files its imports reach.
fn layers(profile: &crate::derived::ProfileInput) -> Vec<Vec<&ProcedureFile>> {
    profile
        .procedures
        .iter()
        .map(|read| read.files().collect())
        .collect()
}

#[cfg(test)]
mod input_problem_words {
    use super::*;

    /// Review FU3 A-F1 (a run's start): a run input's problem names its file and every location
    /// its cause names as the caller's `show` names them, in both languages, and keeps the
    /// system's text and the import's name. Catches a location written by its path inside the
    /// words (as the rendered text of before did): an AI operation's reason would carry it.
    #[test]
    fn a_run_input_problem_names_its_files_by_the_callers_words() {
        let outside: Arc<Path> = Path::new(r"C:\EXAMPLE\outside\board.sim.toml").into();
        let problems = [
            InputCause::Input(hbs_files::InputError::Read {
                path: outside.to_path_buf(),
                detail: "EXAMPLE system".into(),
            }),
            InputCause::Import {
                name: "EXAMPLE system".into(),
                detail: hbs_schema::human_text!("File not found", "파일을 찾을 수 없음"),
            },
        ];
        for cause in problems {
            let problem = InputProblem {
                path: outside.clone(),
                cause,
            };
            for lang in hbs_schema::language::Language::ALL {
                let shown = problem.message_with_paths(lang, &|_| "SHOWN".into());
                assert!(shown.starts_with("SHOWN · "), "{shown}");
                assert!(shown.contains("EXAMPLE system"), "{shown}");
                assert!(!shown.contains("outside"), "{shown}");
            }
        }
    }
}
