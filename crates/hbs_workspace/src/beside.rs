//! The files read beside a document (`hbs_workspace.md` 27.31 item 7; S2-CG plan OD-34 (a)):
//! the files its imports reach, the chain of the context's DUT profile, the procedure files its
//! layers name with the files their imports reach, the same of each profile its `duts` lines
//! name, and whether such a profile's file is there (package FX-GEN-W). They are the saved bytes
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
    ChainError, InputClass, InputError, InputFile, ProfileChain, read_import, read_input_limited,
    read_profile_chain,
};
use hbs_plan::ImportSource;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct FileReadKey {
    path: PathBuf,
    bytes: u64,
    line: Option<usize>,
}

/// The answers of the reads beside documents, one map per kind of read. Every answer is
/// shared, so a copy of an entry is a reference count.
#[derive(Clone, Debug, Default)]
pub(crate) struct Read {
    /// By the path of the importing file and the import as written (`hbs_files::read_import`).
    imports: HashMap<(String, String), Arc<ImportSource>>,
    /// By the leaf of the chain (`hbs_files::read_profile_chain`, no expected digests).
    chains: HashMap<PathBuf, Arc<Result<ProfileChain, ChainError>>>,
    /// By the path of a file read whole under its limits (`hbs_files::read_input_limited`, no
    /// expected digest; a file over them is `InputError::Limit`): a procedure file.
    files: HashMap<FileReadKey, Arc<Result<InputFile, InputError>>>,
    /// The canonical path of a file read (`std::fs::canonicalize`), by which it is found among
    /// the open documents; `None` when it cannot be made.
    canonical: HashMap<PathBuf, Option<Arc<Path>>>,
    /// Whether a file is at a path (`std::path::Path::try_exists`): `None` when that could not
    /// be told. The profile a `duts` line names is missing when it is `Some(false)`
    /// (`hbs_cli.md` 20.4 A8, judgment D-21).
    there: HashMap<PathBuf, Option<bool>>,
}

impl Read {
    fn is_empty(&self) -> bool {
        self.imports.is_empty()
            && self.chains.is_empty()
            && self.files.is_empty()
            && self.canonical.is_empty()
            && self.there.is_empty()
    }

    fn extend(&mut self, other: Read) {
        self.imports.extend(other.imports);
        self.chains.extend(other.chains);
        self.files.extend(other.files);
        self.canonical.extend(other.canonical);
        self.there.extend(other.there);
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
            overlays: Vec::new(),
            beside: self,
            learned: Read::default(),
        }
    }
}

/// Reads beside a document. An answer the table holds, or that this reader read already, is not
/// read again. Blocking: run it on the background executor.
pub(crate) struct Reader<'b> {
    overlays: Vec<(&'b InputFile, Option<PathBuf>)>,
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

impl<'b> Reader<'b> {
    pub(crate) fn substitute(&mut self, input: &'b InputFile) {
        self.overlays
            .push((input, std::fs::canonicalize(&input.path).ok()));
    }
    fn overlay_for(&self, path: &Path) -> Option<&InputFile> {
        if self.overlays.is_empty() {
            return None;
        }
        let canonical = std::fs::canonicalize(path).ok();
        self.overlays.iter().rev().find_map(|(input, key)| {
            (input.path == path || key.as_ref().is_some_and(|p| Some(p) == canonical.as_ref()))
                .then_some(*input)
        })
    }

    /// What `hbs_files::read_import` answers for the import `written` of the file `importing`,
    /// as the reader of `hbs_plan::close_imports` answers it.
    pub(crate) fn import(&mut self, importing: &str, written: &str) -> ImportSource {
        let source = answer(
            &self.beside.read.imports,
            &mut self.learned.imports,
            (importing.to_owned(), written.to_owned()),
            || {
                Arc::new(hbs_files::import_source(&read_import(
                    Path::new(importing),
                    written,
                )))
            },
        );
        if let ImportSource::File { path, .. } = source.as_ref()
            && let Some(input) = self.overlay_for(Path::new(path))
        {
            return ImportSource::File {
                path: path.clone(),
                bytes: input.bytes.clone(),
                digest: input.digest.clone(),
            };
        }
        (*source).clone()
    }

    /// The chain of the DUT profile at `leaf` (`hbs_files::read_profile_chain`, no expected
    /// digests).
    pub(crate) fn chain(&mut self, leaf: &Path) -> Arc<Result<ProfileChain, ChainError>> {
        let chain = answer(
            &self.beside.read.chains,
            &mut self.learned.chains,
            leaf.to_path_buf(),
            || Arc::new(read_profile_chain(leaf, &[])),
        );
        if !self.overlays.is_empty()
            && let Ok(chain) = chain.as_ref()
            && chain
                .files
                .iter()
                .any(|f| self.overlay_for(&f.path).is_some())
        {
            let mut updated = chain.clone();
            for f in &mut updated.files {
                if let Some(input) = self.overlay_for(&f.path) {
                    f.bytes.clone_from(&input.bytes);
                    f.digest = input.digest.clone();
                }
            }
            return Arc::new(Ok(updated));
        }
        chain
    }

    /// The bytes of the file at `path` under the limits of `class`
    /// (`hbs_files::read_input_limited`, no expected digest).
    pub(crate) fn file(
        &mut self,
        path: &Path,
        class: InputClass,
    ) -> Arc<Result<InputFile, InputError>> {
        if let Some(input) = self.overlay_for(path) {
            return Arc::new(Ok(input.clone()));
        }
        let limits = class.limits();
        answer(
            &self.beside.read.files,
            &mut self.learned.files,
            FileReadKey {
                path: path.to_path_buf(),
                bytes: limits.bytes,
                line: limits.line,
            },
            || Arc::new(read_input_limited(path, None, limits)),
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

    /// Whether a file is at `path` (`std::path::Path::try_exists`); `None` when that could not
    /// be told. A file substituted for this reader is there.
    pub(crate) fn there(&mut self, path: &Path) -> Option<bool> {
        if self.overlay_for(path).is_some() {
            return Some(true);
        }
        answer(
            &self.beside.read.there,
            &mut self.learned.there,
            path.to_path_buf(),
            || path.try_exists().ok(),
        )
    }

    /// What this reader read that its table did not hold.
    pub(crate) fn learned(self) -> Read {
        self.learned
    }
}
