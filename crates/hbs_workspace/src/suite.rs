//! Run suites in the workspace (ADR 0058; `hbs_workspace.md` "SUITE-G").
//!
//! A suite file `<name>.suite.toml` is decoded by `hbs_bench::suite::decode_suite` and nothing
//! else; its paths are resolved as the engine resolves them (`hbs_files::resolve_sibling` from the
//! suite file, made absolute by `std::path::absolute`, so `..` is taken). The project's scan keeps
//! what each suite file of the folder says ([`ProjectSuite`]: the explorer's rows, the run
//! settings' entries). A suite run reads the suite file and its scope file once more when it
//! starts ([`read_suite`]) and puts the run input digest of the whole suite together from that read
//! and the prepared inputs of its entries ([`suite_run_digest`], `hbs_files.md` 41.3). The
//! functions that touch the disk block: run them on the background executor.

use std::path::Path;
use std::sync::Arc;

use hbs_bench::suite::{SUITE_SUFFIX, decode_suite};
use hbs_files::{InputClass, InputFile, RunInputs as DigestLines, parse_toml, resolve_sibling};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Digest, Name, Severity, StopOn};
use hbs_text::TextDocument;

use crate::FileIndex;
use crate::analysis::AnalysisInput;
use crate::index::Indexed;
use crate::run_inputs::RunInputs;

/// One entry of a suite: its test file (absolute, as the engine resolves it) and the selection
/// the suite gives that file (`tags`, `test`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteEntryFacts {
    pub file: Arc<Path>,
    pub tags: Arc<[Name]>,
    pub tests: Arc<[Arc<str>]>,
}

/// What a suite file declares, its paths resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteFacts {
    /// `name`: the file's own name.
    pub name: Arc<str>,
    /// `[[entry]]`, in file order; never empty.
    pub entries: Arc<[SuiteEntryFacts]>,
    /// `scope`: the suite's scope file, when it has one.
    pub scope: Option<Arc<Path>>,
    /// `stop_on`, in file order; empty when not written (the suite runs to the end).
    pub stop_on: Arc<[StopOn]>,
    /// `duts`: the DUT profiles the suite declares; `None` when it declares none (the run's
    /// profile is the person's choice).
    pub duts: Option<Arc<[Arc<Path>]>>,
}

/// What the project's scan knows of one suite file: what it declares, or why it could not be
/// read (the first error the decoder found, the read's or the TOML parser's refusal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectSuite {
    Ready(Arc<SuiteFacts>),
    Unavailable(LocalizedText),
}

/// The scope file of a suite run as read when the run starts: the file and the files its imports
/// reach, in closure order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteScopeRead {
    pub file: AnalysisInput,
    pub imports: Arc<[AnalysisInput]>,
}

/// A suite file read when its run starts ([`read_suite`]): the file with its digest, what it
/// declares, and its scope file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteRead {
    pub file: AnalysisInput,
    pub facts: Arc<SuiteFacts>,
    pub scope: Option<SuiteScopeRead>,
}

impl SuiteRead {
    /// Every file the suite reads besides its entries' inputs: the suite file, the scope file and
    /// the files its imports reach.
    pub fn files(&self) -> impl Iterator<Item = &AnalysisInput> {
        std::iter::once(&self.file).chain(
            self.scope
                .iter()
                .flat_map(|scope| std::iter::once(&scope.file).chain(scope.imports.iter())),
        )
    }
}

/// The name a suite file's name gives (`nightly.suite.toml` is `nightly`); `None` for a file
/// name that is not of a suite.
fn suite_name(path: &Path) -> Option<&str> {
    path.file_name()?
        .to_str()?
        .strip_suffix(SUITE_SUFFIX)
        .filter(|name| !name.is_empty())
}

/// The path `written` in the suite file at `suite`, as the engine resolves it.
fn resolved(suite: &Path, written: &str) -> Result<Arc<Path>, LocalizedText> {
    let path = resolve_sibling(suite, written)
        .map_err(|error| LocalizedText::render(|lang| error.message_in(lang)))?;
    let absolute = std::path::absolute(&path).map_err(|error| {
        let shown = path.display().to_string();
        let failure = crate::disk::io_failure(&error);
        LocalizedText::render(|lang| {
            let cause = crate::document_words::system_text_in(lang, &failure);
            hbs_schema::human_format!(
                lang,
                "{shown} · Path cannot be made absolute · {cause}",
                "{shown} · 절대 경로로 만들 수 없음 · {cause}"
            )
        })
    })?;
    Ok(Arc::from(absolute))
}

/// What the suite file at `path` with the bytes `bytes` declares, or why it does not: the TOML
/// parser's refusal, or the first error diagnostic of the decoder as `<line>:<column> · <message>`.
pub fn suite_facts(path: &Path, bytes: &[u8]) -> Result<SuiteFacts, LocalizedText> {
    let tree = parse_toml(bytes).map_err(|error| {
        LocalizedText::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Invalid TOML: {}",
                "TOML이 아니다: {}",
                error.message_in(lang)
            )
        })
    })?;
    let decoded = decode_suite(&tree, suite_name(path));
    let Some(suite) = decoded.value else {
        let first = decoded
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.severity == Severity::Error);
        let place = first.and_then(|diagnostic| {
            TextDocument::parse(bytes)
                .ok()?
                .position(diagnostic.range.start)
        });
        return Err(LocalizedText::render(|lang| match (first, &place) {
            (Some(diagnostic), Some(at)) => format!(
                "{}:{} · {}",
                at.line,
                at.column,
                diagnostic.message_in(lang)
            ),
            (Some(diagnostic), None) => diagnostic.message_in(lang).to_owned(),
            // The decoder gives no value only with an error; say what was seen all the same.
            (None, _) => lang
                .text(hbs_schema::language::Phrase::new(
                    "Not a run suite",
                    "실행 묶음이 아님",
                ))
                .to_owned(),
        }));
    };
    let mut entries = Vec::with_capacity(suite.entries.len());
    for entry in &suite.entries {
        entries.push(SuiteEntryFacts {
            file: resolved(path, &entry.file.value)?,
            tags: entry.tags.iter().cloned().collect(),
            tests: entry
                .tests
                .iter()
                .map(|test| Arc::from(test.as_str()))
                .collect(),
        });
    }
    let scope = match &suite.scope {
        Some(scope) => Some(resolved(path, &scope.value)?),
        None => None,
    };
    let duts = match &suite.duts {
        Some(duts) => Some(
            duts.iter()
                .map(|dut| resolved(path, &dut.value))
                .collect::<Result<Arc<[_]>, _>>()?,
        ),
        None => None,
    };
    Ok(SuiteFacts {
        name: Arc::from(suite.name.as_str()),
        entries: entries.into(),
        scope,
        stop_on: suite.stop_on.into(),
        duts,
    })
}

/// The bytes of the suite file at `path` under its limits (`InputClass::Suite`).
fn read_file(path: &Path) -> Result<InputFile, LocalizedText> {
    hbs_files::read_input_limited(path, None, InputClass::Suite.limits())
        .map_err(|error| LocalizedText::render(|lang| error.message_in(lang)))
}

/// What the project's scan keeps of the suite file at `path` (its saved bytes).
pub(crate) fn index_suite(path: &Path) -> Indexed {
    let suite = match read_file(path).and_then(|file| suite_facts(path, &file.bytes)) {
        Ok(facts) => ProjectSuite::Ready(Arc::new(facts)),
        Err(words) => ProjectSuite::Unavailable(words),
    };
    Indexed {
        suite: Some(Arc::new(suite)),
        ..Indexed::of(FileIndex::NotATest)
    }
}

/// The suite file at `path` read for its run (its saved bytes, as the engine reads them): the
/// file with its digest, what it declares, and its scope file with the files its imports reach
/// (read as a test file is, `InputClass::Test`). Blocking.
pub fn read_suite(path: &Path) -> Result<SuiteRead, LocalizedText> {
    let file = read_file(path)?;
    let facts = suite_facts(path, &file.bytes)?;
    let scope = match &facts.scope {
        Some(scope) => Some(read_scope(scope)?),
        None => None,
    };
    Ok(SuiteRead {
        file: AnalysisInput {
            path: Arc::from(path),
            digest: file.digest,
        },
        facts: Arc::new(facts),
        scope,
    })
}

/// The scope file at `path` and the closure of its imports, from the saved bytes.
fn read_scope(path: &Path) -> Result<SuiteScopeRead, LocalizedText> {
    let file = hbs_files::read_input_limited(path, None, InputClass::Test.limits())
        .map_err(|error| LocalizedText::render(|lang| error.message_in(lang)))?;
    let document = TextDocument::parse(&file.bytes).map_err(|_| {
        let shown = path.display().to_string();
        hbs_schema::human_text!(
            "{shown} · Cannot read as UTF-8 text",
            "{shown} · UTF-8 텍스트로 읽을 수 없음"
        )
    })?;
    let script = hbs_script::parse(&document);
    let beside = crate::beside::Beside::new(0);
    let mut reader = beside.reader();
    let closed = crate::derived::closure(path, &document, &script, &file.digest, &mut reader);
    let imports = match &closed {
        Some(closed) => crate::run_inputs::imported_files(closed)
            .map_err(|problem| LocalizedText::render(|lang| problem.message_in(lang)))?,
        None => Vec::new(),
    };
    Ok(SuiteScopeRead {
        file: AnalysisInput {
            path: Arc::from(path),
            digest: file.digest,
        },
        imports: imports
            .iter()
            .map(|import| AnalysisInput {
                path: Arc::from(import.path.as_path()),
                digest: import.digest.clone(),
            })
            .collect(),
    })
}

/// The run input digest of a suite run (`hbs_files.md` 41.3, the engine's `input_sha256`): the
/// suite file and its scope file, then the lines of the entries' inputs as one run of them reads
/// them (`hbs_cli.md` 20.4 A12): each entry's test file in entry order, the DUT profile chain, the
/// model, the scope file's imports then each entry's, the procedure files, the listed profiles
/// each once in the order the entries name them, and the registry. `entries` are the prepared
/// inputs of the entries, in entry order, with one DUT profile and one registry; `None` when
/// there is none.
pub fn suite_run_digest(read: &SuiteRead, entries: &[Arc<RunInputs>]) -> Option<Digest> {
    let first = entries.first()?;
    let tests: Vec<Digest> = entries
        .iter()
        .map(|entry| entry.parts.test.clone())
        .collect();
    let imports: Vec<Digest> = read
        .scope
        .iter()
        .flat_map(|scope| scope.imports.iter().map(|import| import.digest.clone()))
        .chain(
            entries
                .iter()
                .flat_map(|entry| entry.parts.imports.iter().cloned()),
        )
        .collect();
    let mut seen: Vec<&Path> = Vec::new();
    let mut listed: Vec<Digest> = Vec::new();
    for (leaf, chain) in entries.iter().flat_map(|entry| entry.parts.listed.iter()) {
        if seen.contains(&leaf.as_ref()) {
            continue;
        }
        seen.push(leaf);
        listed.extend(chain.iter().cloned());
    }
    let parts = &first.parts;
    let lines = DigestLines {
        tests: &tests,
        dut: &parts.dut,
        sim: parts.sim.as_ref(),
        imports: &imports,
        procedure: (!parts.procedure.is_empty()).then_some(&parts.procedure[..]),
        listed: &listed,
        registry: &parts.registry,
    };
    Some(hbs_files::suite_run_inputs_digest(
        &read.file.digest,
        read.scope.as_ref().map(|scope| &scope.file.digest),
        &lines,
    ))
}
