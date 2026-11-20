//! The closure of a test file's imports and the profiles its `duts` lines name (plan section 2
//! item 15; description document, section 7).
//!
//! `close_imports` is pure: the caller passes the reader, so an editor can answer the open
//! document from its buffer and the command line from the disk (`hbs_files::read_import`).

use hbs_schema::{Digest, Name};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::{LineId, TextDocument};

use crate::input::{ImportTarget, SourceFile};

/// The most files one closure holds, the test file included. A test file reaches its command
/// files through its own `import` lines only (imports are not transitive for names, design 6.8),
/// but the closure follows the imports of imported files to report cycles; a file set larger
/// than this is cut and the cut is in the result ([`ClosureLimit`]), never silent. Sixty-four
/// leaves room for a project with a command file per device and per procedure.
pub const MAX_CLOSURE_FILES: usize = 64;

/// What the reader gives for one written import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportSource {
    /// The file: the path the reader formed (it names the file in later calls of the reader),
    /// its bytes and their digest.
    File {
        path: String,
        bytes: Vec<u8>,
        digest: Digest,
    },
    Missing,
    CaseMismatch {
        on_disk: String,
    },
    NotText,
    /// The written path is not a relative path with `/`, as written.
    PathForm {
        text: String,
    },
    /// The file could not be read; `detail` is the system's message.
    Unreadable {
        detail: String,
    },
}

/// The test file the closure starts from, already parsed: an editor passes its buffer, the
/// command line the bytes it read, so equal saved files give equal closures (CHK-5).
#[derive(Clone, Copy, Debug)]
pub struct RootFile<'a> {
    /// The path the reader is given as the importing file of the root's imports.
    pub path: &'a str,
    pub document: &'a TextDocument,
    pub script: &'a Script,
    pub digest: &'a Digest,
}

/// One file the closure read.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ReadFile {
    path: String,
    document: TextDocument,
    script: Script,
    digest: Digest,
}

/// The closure was cut at [`MAX_CLOSURE_FILES`]: the import line whose file was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClosureLimit {
    pub limit: usize,
    /// The file that holds the import line, as an index into [`Closure::files`], and the line.
    pub file: usize,
    pub line: LineId,
}

/// The root file and the files its imports reach, with every import line resolved.
#[derive(Clone, Debug)]
pub struct Closure<'a> {
    root: RootFile<'a>,
    read: Vec<ReadFile>,
    /// The resolved import lines of each file: the root first, then the read files in order.
    imports: Vec<Vec<(LineId, ImportTarget)>>,
    limit: Option<ClosureLimit>,
}

impl<'a> Closure<'a> {
    /// The files of the closure as plan input: index 0 is the root, the others the files read,
    /// in the order they were read. Every import line of every file is resolved; an
    /// [`ImportTarget::File`] indexes this list.
    pub fn files(&self) -> Vec<SourceFile<'_>> {
        let root = SourceFile {
            document: self.root.document,
            script: self.root.script,
            digest: self.root.digest,
            imports: self.imports_of(0),
        };
        let read = self.read.iter().enumerate().map(|(at, file)| SourceFile {
            document: &file.document,
            script: &file.script,
            digest: &file.digest,
            imports: self.imports_of(at + 1),
        });
        std::iter::once(root).chain(read).collect()
    }

    /// The paths of the files, as [`Closure::files`] orders them: the root's as given, the
    /// others as the reader formed them.
    pub fn paths(&self) -> Vec<&str> {
        std::iter::once(self.root.path)
            .chain(self.read.iter().map(|file| file.path.as_str()))
            .collect()
    }

    /// Where the closure was cut, when it was.
    pub fn limit(&self) -> Option<ClosureLimit> {
        self.limit
    }

    fn imports_of(&self, file: usize) -> Vec<(LineId, ImportTarget)> {
        self.imports.get(file).cloned().unwrap_or_default()
    }
}

/// The closure of `root`'s imports: every file its `import` lines reach, read with `read`
/// (given the importing file's path and the path as written), parsed, and the imports of
/// every read file followed in turn, each file once, up to [`MAX_CLOSURE_FILES`]. Pure: it
/// reads nothing itself.
///
/// Stage stub: the root alone, every import line of the root resolved to
/// [`ImportTarget::NotInThisStage`] and `read` not called. The wave package of this crate
/// (S2-N9a) gives the body.
pub fn close_imports<'a>(
    root: RootFile<'a>,
    read: &mut dyn FnMut(&str, &str) -> ImportSource,
) -> Closure<'a> {
    let _ = read;
    let imports = root
        .script
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Import(_)))
        .map(|node| (node.line, ImportTarget::NotInThisStage))
        .collect();
    Closure {
        root,
        read: Vec::new(),
        imports: vec![imports],
        limit: None,
    }
}

/// The profile names of every `duts` line of `script`, in file order, each once. Both loaders
/// load exactly this set (plan OD-69 (a)).
pub fn listed_profiles(script: &Script) -> Vec<Name> {
    let mut names = Vec::new();
    for node in &script.nodes {
        listed_under(node, &mut names);
    }
    names
}

/// The names of the `duts` lines at and under `node`. The depth of a script is bounded by
/// `hbs_script::MAX_DEPTH`, so the recursion is too.
fn listed_under(node: &Node, names: &mut Vec<Name>) {
    if let NodeKind::Duts(listed) = &node.kind {
        for name in listed {
            if !names.contains(&name.value) {
                names.push(name.value.clone());
            }
        }
    }
    for child in &node.children {
        listed_under(child, names);
    }
}
