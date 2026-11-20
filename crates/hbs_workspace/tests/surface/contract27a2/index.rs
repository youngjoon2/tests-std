//! The project surface of row a2 (`hbs_workspace.md` 27.16): the value types of the test
//! index, the file kind of each entry (`hbs_files::kind_of` of a file's path, `Other` for a
//! folder and a link), and what a snapshot `ProjectSnapshot::new` builds holds for the index
//! and the unsaved entries. How the project service fills them is package S2-G3b's
//! (`tests/index`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_workspace::fixtures::snapshot_small;
use hbs_workspace::{
    EntryKind, FileIndex, FileKind, OpenError, ProjectEntry, ProjectSnapshot, ScanState, Tags,
    TestEntry, TestKey,
};

use super::{copied, shared_between_threads, value};

fn entry(path: &str, kind: EntryKind) -> ProjectEntry {
    let segments: Vec<&str> = path.split('/').collect();
    let path: PathBuf = segments.iter().collect();
    ProjectEntry {
        path: Arc::from(path),
        depth: (segments.len() - 1) as u16,
        kind,
        issue: None,
    }
}

#[test]
fn the_index_types_are_comparable_values_for_any_thread() {
    value::<FileIndex>();
    value::<TestEntry>();
    value::<Tags>();
    value::<FileKind>();
    copied::<FileKind>();
    shared_between_threads::<FileIndex>();
    shared_between_threads::<ProjectSnapshot>();
}

/// `FileKind` is the one of `hbs_files`, passed on (S2-CG plan 4.2): a view names it through
/// this crate.
#[test]
fn the_file_kind_is_the_one_of_hbs_files() {
    let kind: hbs_files::FileKind = FileKind::Test;
    assert_eq!(kind, hbs_files::kind_of(Path::new("a.hbt")));
}

/// The values the index holds, built with the fields the contract lists.
#[test]
fn a_test_entry_holds_its_key_title_and_tags() {
    let known = TestEntry {
        key: TestKey::Id(Arc::from("power_cycle")),
        title: Arc::from("전원 껐다 켜기"),
        tags: Tags::Known(Arc::from([Arc::from("smoke"), Arc::from("power")])),
    };
    let unknown = TestEntry {
        tags: Tags::Unknown,
        ..known.clone()
    };
    assert_ne!(known, unknown);
    assert_ne!(Tags::Known(Arc::from([])), Tags::Unknown);
    let index = FileIndex::Tests(Arc::from([known, unknown]));
    assert_ne!(index, FileIndex::NotIndexed);
    assert_ne!(
        FileIndex::Unreadable(OpenError::NotAbsolute),
        FileIndex::NotATest
    );
}

/// Every name of the table of `hbs_files.md` 24, a folder and a link named like a test file,
/// a test file inside such a folder: a file's kind is its name's, a folder's and a link's is
/// `Other`. A number past the entries has no kind.
#[test]
fn the_kind_of_an_entry_is_its_file_names_or_other() {
    let entries = vec![
        entry("a.hbt", EntryKind::Folder),
        entry("a.hbt/inner.hbt", EntryKind::File),
        entry("l.hbt", EntryKind::Link),
        entry(".hbt", EntryKind::File),
        entry("b.bench.toml", EntryKind::File),
        entry("boot.hbt", EntryKind::File),
        entry("c.dut.toml", EntryKind::File),
        entry("d.sim.toml", EntryKind::File),
        entry("e.type.toml", EntryKind::File),
        entry("hbstudio.toml", EntryKind::File),
        entry("pack.toml", EntryKind::File),
        entry("UPPER.HBT", EntryKind::File),
        entry("x.toml", EntryKind::File),
    ];
    let expected = [
        FileKind::Other,
        FileKind::Test,
        FileKind::Other,
        FileKind::Other,
        FileKind::Bench,
        FileKind::Test,
        FileKind::DutProfile,
        FileKind::SimModel,
        FileKind::TypeFile,
        FileKind::Project,
        FileKind::PackManifest,
        FileKind::Other,
        FileKind::Other,
    ];
    let count = entries.len() as u32;
    let snapshot = match ProjectSnapshot::new(
        Arc::from(Path::new(r"C:\hbs-fixture\종류")),
        3,
        entries,
        ScanState::Complete,
    ) {
        Ok(snapshot) => snapshot,
        Err(error) => panic!("refused: {error:?}"),
    };
    let kinds: Vec<Option<FileKind>> = (0..count).map(|entry| snapshot.kind(entry)).collect();
    let expected: Vec<Option<FileKind>> = expected.into_iter().map(Some).collect();
    assert_eq!(kinds, expected);
    assert_eq!(snapshot.kind(count), None);
    assert_eq!(snapshot.kind(u32::MAX), None);

    // `new` indexes nothing: the test files are not indexed yet, the rest are no tests.
    let index: Vec<Option<&FileIndex>> = (0..count).map(|entry| snapshot.index(entry)).collect();
    let not_indexed = Some(&FileIndex::NotIndexed);
    let not_a_test = Some(&FileIndex::NotATest);
    assert_eq!(
        index,
        [
            not_a_test,
            not_indexed,
            not_a_test,
            not_a_test,
            not_a_test,
            not_indexed,
            not_a_test,
            not_a_test,
            not_a_test,
            not_a_test,
            not_a_test,
            not_a_test,
            not_a_test,
        ]
    );
    assert_eq!(snapshot.index(count), None);
    assert!(snapshot.unsaved().is_empty());
}

/// The fixture snapshot: its two `.hbt` files are tests not indexed yet, every other entry is
/// no test, and no entry is unsaved.
#[test]
fn snapshot_small_has_two_test_files_not_indexed_yet() {
    let snapshot = snapshot_small();
    let kinds: Vec<Option<FileKind>> = (0..6).map(|entry| snapshot.kind(entry)).collect();
    assert_eq!(
        kinds,
        [
            Some(FileKind::Other),
            Some(FileKind::Other),
            Some(FileKind::Other),
            Some(FileKind::Test),
            Some(FileKind::Test),
            Some(FileKind::Other),
        ]
    );
    let tests: Vec<u32> = (0..6)
        .filter(|&entry| snapshot.index(entry) == Some(&FileIndex::NotIndexed))
        .collect();
    assert_eq!(tests, [3, 4]);
    assert_eq!(snapshot.index(5), Some(&FileIndex::NotATest));
    assert_eq!(snapshot.unsaved(), &[] as &[u32]);
}
