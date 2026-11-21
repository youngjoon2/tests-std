//! The test index of a project and the entries with unsaved edits (contract 27 row a2,
//! `hbs_workspace.md` 27.16): what the saved bytes of one test file name, the table of index
//! values of a snapshot, and the match of a document's file to an entry. The functions that
//! touch the disk block and run on the gpui background executor.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_script::{Node, NodeKind};
use hbs_text::TextDocument;

use crate::disk;
use crate::{EntryKind, FileIndex, ProjectSnapshot, Tags, TestEntry, TestKey};

/// The entries of one chunk of an [`IndexTable`]. A code constant (RS-5).
const INDEX_CHUNK: usize = 256;

/// The index values of a snapshot, one per entry in entry order, kept in chunks: a snapshot
/// that changes one entry's value copies one chunk and the list of chunks, not every entry, so
/// the foreground only places what changed (27.16 item 10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IndexTable {
    chunks: Arc<[Arc<[FileIndex]>]>,
}

impl IndexTable {
    pub(crate) fn new(values: &[FileIndex]) -> IndexTable {
        IndexTable {
            chunks: values.chunks(INDEX_CHUNK).map(Arc::from).collect(),
        }
    }

    pub(crate) fn get(&self, entry: usize) -> Option<&FileIndex> {
        self.chunks
            .get(entry / INDEX_CHUNK)?
            .get(entry % INDEX_CHUNK)
    }

    /// The table with `value` at `entry`; the same table when there is no such entry.
    pub(crate) fn with(&self, entry: usize, value: FileIndex) -> IndexTable {
        let mut chunks = self.chunks.to_vec();
        if let Some(chunk) = chunks.get_mut(entry / INDEX_CHUNK) {
            let mut values = chunk.to_vec();
            if let Some(slot) = values.get_mut(entry % INDEX_CHUNK) {
                *slot = value;
            }
            *chunk = values.into();
        }
        IndexTable {
            chunks: chunks.into(),
        }
    }
}

/// What the test index knows of the test file at `path`: its saved bytes read under the rules
/// of opening a document (size, UTF-8, line length; 27.16 item 4), or why they could not be.
pub(crate) fn index_file(path: &Path) -> FileIndex {
    match disk::read_document(path) {
        Ok(document) => FileIndex::Tests(tests_of(&document)),
        Err(error) => FileIndex::Unreadable(error),
    }
}

/// The tests a test file names (27.16 item 5): one per typed `test` line of the tree's top
/// level, in line order. A `test` line the parser could not type is not one.
pub(crate) fn tests_of(document: &TextDocument) -> Arc<[TestEntry]> {
    let script = hbs_script::parse(document);
    script
        .nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Test(title) => Some(test_entry(&title.value, &node.children)),
            _ => None,
        })
        .collect()
}

/// One test: its title as the parser gives it, the name of its first typed `id` line or else
/// its title, and the names of its typed `tags` lines as written and in line order, unless a
/// line below it could not be typed (B-1 a: that line may be a `tags` line).
fn test_entry(title: &str, children: &[Node]) -> TestEntry {
    let title: Arc<str> = Arc::from(title);
    let key = test_key(&title, children);
    let tags = if untyped_below(children) {
        Tags::Unknown
    } else {
        Tags::Known(
            children
                .iter()
                .filter_map(|child| match &child.kind {
                    NodeKind::Tags(names) => Some(names),
                    _ => None,
                })
                .flatten()
                .map(|name| Arc::from(name.value.as_str()))
                .collect(),
        )
    };
    TestEntry { key, title, tags }
}

/// The name design 6.7 gives the test whose `test` line has the title `title` and the lines
/// `children` below it (27.16 item 5): the name of its first typed `id` line, else its title as
/// written. The test index and the outline of an analysis (27.32 item 1) both name a test by it.
pub(crate) fn test_key(title: &Arc<str>, children: &[Node]) -> TestKey {
    children
        .iter()
        .find_map(|child| match &child.kind {
            NodeKind::Id(name) => Some(TestKey::Id(Arc::from(name.value.as_str()))),
            _ => None,
        })
        .unwrap_or_else(|| TestKey::Title(Arc::clone(title)))
}

/// A line among `nodes` or at any depth below them is one the parser could not type
/// (`Broken` or `Uninterpreted`). The walk is a loop, not a recursion.
fn untyped_below(nodes: &[Node]) -> bool {
    let mut stack: Vec<&Node> = nodes.iter().collect();
    while let Some(node) = stack.pop() {
        if matches!(node.kind, NodeKind::Broken | NodeKind::Uninterpreted) {
            return true;
        }
        stack.extend(node.children.iter());
    }
    false
}

/// How the files of one scan are found from a document's file (27.16 item 7): the canonical
/// root, and the number of each `File` entry by its path relative to the root. Built off the
/// foreground with the scan.
#[derive(Debug)]
pub(crate) struct ScanFiles {
    root: PathBuf,
    by_path: HashMap<PathBuf, u32>,
}

impl ScanFiles {
    /// The files of `snapshot`, whose root resolves to `canonical`.
    pub(crate) fn new(canonical: PathBuf, snapshot: &ProjectSnapshot) -> ScanFiles {
        let by_path = (0u32..)
            .zip(snapshot.entries())
            .filter(|(_, entry)| entry.kind == EntryKind::File)
            .map(|(number, entry)| (entry.path.to_path_buf(), number))
            .collect();
        ScanFiles {
            root: canonical,
            by_path,
        }
    }

    /// The entry whose file is the document file `file` (a canonical path): the canonical root
    /// joined with the entry's relative path is `file`.
    pub(crate) fn entry_of(&self, file: &Path) -> Option<u32> {
        let relative = file.strip_prefix(&self.root).ok()?;
        self.by_path.get(relative).copied()
    }

    /// The path of the file of an entry: the canonical root joined with its relative path.
    pub(crate) fn path_of(&self, entry: &Path) -> PathBuf {
        self.root.join(entry)
    }

    /// The entries of the documents with unsaved edits whose files are `files`, ascending,
    /// each once (27.16 item 8). A file outside the folder is no entry.
    pub(crate) fn unsaved(&self, files: &[PathBuf]) -> Arc<[u32]> {
        let mut entries: Vec<u32> = files
            .iter()
            .filter_map(|file| self.entry_of(file))
            .collect();
        entries.sort_unstable();
        entries.dedup();
        entries.into()
    }
}

#[cfg(test)]
mod tests {
    use super::IndexTable;
    use crate::FileIndex;

    /// A value set at an entry is read back there, every other entry keeps its value, across
    /// the edge of a chunk too; an entry past the end changes nothing and reads `None`.
    #[test]
    fn the_index_table_changes_one_entry() {
        let count = 600;
        let values: Vec<FileIndex> = (0..count)
            .map(|entry| {
                if entry % 3 == 0 {
                    FileIndex::NotIndexed
                } else {
                    FileIndex::NotATest
                }
            })
            .collect();
        let table = IndexTable::new(&values);
        for entry in [0, 255, 256, 511, 599] {
            let changed = table.with(entry, FileIndex::Tests(std::sync::Arc::from([])));
            for (other, value) in values.iter().enumerate() {
                let expected = if other == entry {
                    FileIndex::Tests(std::sync::Arc::from([]))
                } else {
                    value.clone()
                };
                assert_eq!(changed.get(other), Some(&expected), "{entry} {other}");
            }
            assert_eq!(table.get(entry), Some(&values[entry]), "the old table");
        }
        assert_eq!(table.get(count), None);
        assert_eq!(table.with(count, FileIndex::NotIndexed), table);
        assert_eq!(IndexTable::new(&[]).get(0), None);
    }
}
