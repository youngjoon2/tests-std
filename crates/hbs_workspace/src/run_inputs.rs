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
    Input(Arc<LocalizedText>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunInputsState {
    Ready(Arc<RunInputs>),
    Unavailable(RunInputsReason),
}

use crate::RegistryReady;
use crate::beside::Reader;
use crate::derived::{closure, load_profile, profile_input};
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

fn imported_files(closed: hbs_plan::Closure<'_>) -> Result<Vec<InputFile>, RunInputsReason> {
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
                ImportTarget::Unreadable { detail } => {
                    hbs_schema::human_text!("Reader message: {detail}", "읽기 원문: {detail}")
                }
            };
            return Err(RunInputsReason::Input(
                LocalizedText::render(|lang| {
                    format!("{path} · import '{name}' · {}", detail.text(lang))
                })
                .into(),
            ));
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
    let message = |p: &Path, e: LocalizedText| {
        RunInputsReason::Input(Arc::new(LocalizedText::render(|l| {
            format!("{} · {}", p.display(), e.text(l))
        })))
    };
    hbs_files::check_input_limits(text.as_bytes(), InputClass::Test.limits())
        .map_err(|error| message(path, LocalizedText::render(|l| error.message_in(l))))?;
    let test = InputFile {
        path: path.to_path_buf(),
        bytes: text.as_bytes().to_vec(),
        digest: hbs_files::digest(text.as_bytes()),
    };
    let imports = match closure(path, text, script, &test.digest, reader) {
        Some(closed) => imported_files(closed)?,
        None => Vec::new(), // A non-Unicode root can reach this layer only without imports.
    };
    let profile = load_profile(leaf, ready.snapshot().registry.units(), reader)
        .map_err(|e| RunInputsReason::Layer(LayerReason::DutProfileNotLoaded(e)))?;
    let profile_chain = reader.chain(leaf);
    let chain = profile_chain
        .as_ref()
        .as_ref()
        .map_err(|e| message(leaf, LocalizedText::render(|l| e.message_in(l))))?;
    let mut side_file =
        |name: &str, written: Option<&str>, class| -> Result<Option<InputFile>, RunInputsReason> {
            let Some(written) = written else {
                return Ok(None);
            };
            let base = profile.layer_of(profile.profile.source_of(name));
            let path = hbs_files::resolve_sibling(base, written)
                .map_err(|e| message(base, LocalizedText::render(|l| e.message_in(l))))?;
            let read = reader.file(&path, class);
            read.as_ref()
                .as_ref()
                .map(|file| Some(file.clone()))
                .map_err(|e| message(&path, LocalizedText::render(|l| e.message_in(l))))
        };
    let sim = side_file(
        "sim",
        profile.profile.sim.as_ref().map(|v| v.value.as_str()),
        InputClass::SimModel,
    )?;
    let procedure = side_file(
        "procedures",
        profile
            .profile
            .procedures
            .as_ref()
            .map(|v| v.value.as_str()),
        InputClass::Procedure,
    )?;
    // The listed profiles as the command line's loader collects them (`hbs_cli.md` 20.4 A8,
    // A12; judgments D-19, D-21): each one read, its chain then its procedure files with the
    // files their imports reach; one that is not there or cannot be used gives no file (the
    // plan says it on the name, a warning).
    let mut listed: Vec<Vec<InputFile>> = Vec::new();
    for name in hbs_plan::listed_profiles(script) {
        if name == profile.profile.name {
            continue;
        }
        let path = hbs_files::profile_beside(leaf, &name);
        if reader.there(&path) == Some(false) {
            continue;
        }
        let Ok(read) = profile_input(&path, ready.snapshot().registry.units(), reader) else {
            continue;
        };
        let chain = reader.chain(&path);
        let Ok(chain) = chain.as_ref() else {
            continue;
        };
        let mut files = chain.files.clone();
        files.extend(
            read.procedures
                .iter()
                .flat_map(|procedures| procedures.files())
                .map(|file| file.input_file()),
        );
        listed.push(files);
    }
    let listed: Vec<&[InputFile]> = listed.iter().map(Vec::as_slice).collect();
    let digests = collect_run_inputs(RunInputFiles {
        tests: &[RunTestFiles {
            test: &test,
            imports: &imports,
        }],
        dut: &chain.files,
        sim: sim.as_ref(),
        procedure: procedure.as_ref(),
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
    }))
}
