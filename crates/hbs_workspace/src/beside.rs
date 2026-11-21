//! The files read beside a document (`hbs_workspace.md` 27.31 item 7; S2-CG plan OD-34 (a)):
//! the files its imports reach, the chain of the context's DUT profile, the procedure file that
//! profile names and the chains of the profiles its `duts` lines name. They are the saved bytes
//! on disk, read when the workspace input generation changes and not on every keystroke: what
//! was read is held for one input generation ([`Beside`]) and shared by the analyses and the
//! completions of every open document. A keystroke parses and binds again from bytes held.
//!
//! The reads block; the analysis service makes them on the background executor through a
//! [`Reader`] and adds what it read to its table on the foreground.

use std::collections::HashMap;
use std::fs;
use std::hash::Hash;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_files::{
    ChainError, ImportRead, InputError, InputFile, ProfileChain, read_import, read_input,
    read_profile_chain,
};
use hbs_plan::ImportSource;

/// The answers of the reads beside documents, one map per kind of read. Every answer is
/// shared, so a copy of an entry is a reference count.
#[derive(Clone, Debug, Default)]
pub(crate) struct Read {
    /// By the path of the importing file and the import as written (`hbs_files::read_import`).
    imports: HashMap<(String, String), Arc<ImportSource>>,
    /// By the leaf of the chain (`hbs_files::read_profile_chain`, no expected digests).
    chains: HashMap<PathBuf, Arc<Result<ProfileChain, ChainError>>>,
    /// By the path of a file read whole (`hbs_files::read_input`, no expected digest): a
    /// procedure file.
    files: HashMap<PathBuf, Arc<Result<InputFile, InputError>>>,
    /// The canonical path of a file read (`std::fs::canonicalize`), by which it is found among
    /// the open documents; `None` when it cannot be made.
    canonical: HashMap<PathBuf, Option<Arc<Path>>>,
}

impl Read {
    fn is_empty(&self) -> bool {
        self.imports.is_empty()
            && self.chains.is_empty()
            && self.files.is_empty()
            && self.canonical.is_empty()
    }

    fn extend(&mut self, other: Read) {
        self.imports.extend(other.imports);
        self.chains.extend(other.chains);
        self.files.extend(other.files);
        self.canonical.extend(other.canonical);
    }
}

/// What was read beside the documents for one workspace input generation. A new generation
/// starts empty; nothing else empties it. The completions and the analyses share one table
/// (S2-CG decisions 28 item 2). Copies share the table.
#[derive(Clone, Debug)]
pub(crate) struct Beside {
    generation: u64,
    read: Arc<Read>,
}

impl Beside {
    /// An empty table for input generation `generation`.
    pub(crate) fn new(generation: u64) -> Beside {
        Beside {
            generation,
            read: Arc::new(Read::default()),
        }
    }

    /// The input generation of the table.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Adds what a reader of the table of `generation` read. A table of another generation
    /// takes nothing: those reads may be of bytes saved over since.
    pub(crate) fn learn(&mut self, generation: u64, read: Read) {
        if generation != self.generation || read.is_empty() {
            return;
        }
        let mut table = (*self.read).clone();
        table.extend(read);
        self.read = Arc::new(table);
    }

    /// A reader over this table.
    pub(crate) fn reader(&self) -> Reader<'_> {
        Reader {
            beside: self,
            learned: Read::default(),
        }
    }
}

/// Reads beside a document. An answer the table holds, or that this reader read already, is not
/// read again. Blocking: run it on the background executor.
pub(crate) struct Reader<'b> {
    beside: &'b Beside,
    learned: Read,
}

/// The answer to `ask` from `held` (the table) or `learned` (this reader's), else `read`'s,
/// which `learned` keeps.
fn answer<K: Clone + Eq + Hash, V: Clone>(
    held: &HashMap<K, V>,
    learned: &mut HashMap<K, V>,
    ask: K,
    read: impl FnOnce() -> V,
) -> V {
    if let Some(known) = held.get(&ask).or_else(|| learned.get(&ask)) {
        return known.clone();
    }
    let value = read();
    learned.insert(ask, value.clone());
    value
}

impl Reader<'_> {
    /// What `hbs_files::read_import` answers for the import `written` of the file `importing`,
    /// as the reader of `hbs_plan::close_imports` answers it.
    pub(crate) fn import(&mut self, importing: &str, written: &str) -> ImportSource {
        let source = answer(
            &self.beside.read.imports,
            &mut self.learned.imports,
            (importing.to_owned(), written.to_owned()),
            || Arc::new(import_source(read_import(Path::new(importing), written))),
        );
        (*source).clone()
    }

    /// The chain of the DUT profile at `leaf` (`hbs_files::read_profile_chain`, no expected
    /// digests).
    pub(crate) fn chain(&mut self, leaf: &Path) -> Arc<Result<ProfileChain, ChainError>> {
        answer(
            &self.beside.read.chains,
            &mut self.learned.chains,
            leaf.to_path_buf(),
            || Arc::new(read_profile_chain(leaf, &[])),
        )
    }

    /// The bytes of the file at `path` (`hbs_files::read_input`, no expected digest).
    pub(crate) fn file(&mut self, path: &Path) -> Arc<Result<InputFile, InputError>> {
        answer(
            &self.beside.read.files,
            &mut self.learned.files,
            path.to_path_buf(),
            || Arc::new(read_input(path, None)),
        )
    }

    /// The canonical path of the file at `path` (`std::fs::canonicalize`, the rule by which
    /// `Documents` names the file of a document); `None` when it cannot be made.
    pub(crate) fn canonical(&mut self, path: &Path) -> Option<Arc<Path>> {
        answer(
            &self.beside.read.canonical,
            &mut self.learned.canonical,
            path.to_path_buf(),
            || fs::canonicalize(path).ok().map(Arc::from),
        )
    }

    /// What this reader read that its table did not hold.
    pub(crate) fn learned(self) -> Read {
        self.learned
    }
}

/// What `read_import` read, as the reader of `close_imports` answers it (`hbs_cli.md` 20.4
/// A7: the mapping of the command line).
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
