//! The test index and the unsaved entries of contract 27 row a2 (`hbs_workspace.md` 27.16),
//! part 1b of the contract (package S2-G3b), on real folders in scratch folders: what the
//! saved bytes of each test file name and what cannot be read (`files`); the index built again
//! after a `Saved` and on `rescan`, and never from a late read (`rebuild`); the entries of the
//! documents with unsaved edits (`unsaved`). The case lists are 27.24, "테스트 색인" and "저장
//! 안 된 항목".
//!
//! The expected tests, titles and tags are written by hand from the rules of the parser
//! (`hbs_script.md` 4.2, 5.2, 17.2, 18, 19.1) and of the index (27.16 item 5).

mod files;
mod rebuild;
mod unsaved;

use std::path::PathBuf;
use std::sync::Arc;

use hbs_workspace::{FileIndex, ProjectSnapshot, Tags, TestEntry, TestKey};

/// The number of the entry at the relative `segments` of a snapshot.
pub fn entry_of(snapshot: &ProjectSnapshot, segments: &[&str]) -> u32 {
    let path: PathBuf = segments.iter().collect();
    match snapshot
        .entries()
        .iter()
        .position(|entry| *entry.path == *path)
    {
        Some(entry) => entry as u32,
        None => panic!("no entry {}", path.display()),
    }
}

/// The tests the index names for an entry, which must be `FileIndex::Tests`.
pub fn tests_of(snapshot: &ProjectSnapshot, entry: u32) -> Vec<TestEntry> {
    match snapshot.index(entry) {
        Some(FileIndex::Tests(tests)) => tests.to_vec(),
        other => panic!("entry {entry} is not indexed with tests: {other:?}"),
    }
}

/// A test named by its `id` line.
pub fn by_id(id: &str, title: &str, tags: Tags) -> TestEntry {
    TestEntry {
        key: TestKey::Id(Arc::from(id)),
        title: Arc::from(title),
        tags,
    }
}

/// A test named by its title.
pub fn by_title(title: &str, tags: Tags) -> TestEntry {
    TestEntry {
        key: TestKey::Title(Arc::from(title)),
        title: Arc::from(title),
        tags,
    }
}

/// Known tags, as written and in order.
pub fn known(names: &[&str]) -> Tags {
    Tags::Known(names.iter().map(|name| Arc::from(*name)).collect())
}

/// No entry of a snapshot a scan placed is still `NotIndexed` (27.16 item 6).
pub fn all_indexed(snapshot: &ProjectSnapshot) {
    for entry in 0..snapshot.entries().len() as u32 {
        assert_ne!(
            snapshot.index(entry),
            Some(&FileIndex::NotIndexed),
            "entry {entry}"
        );
    }
}
