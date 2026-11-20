//! The test index and the unsaved entries of contract 27 row a2 (`hbs_workspace.md` 27.16),
//! part 1b of the contract: package S2-G3b writes the index of a scan, its rebuild on `Saved`
//! and on `rescan`, the unsaved entries and the cases of 27.24 ("테스트 색인", "저장 안 된
//! 항목") here.
//!
//! Until then this module holds the test that sees the stage of row a2 (S2-CG decisions 9): a
//! scan places the snapshot `ProjectSnapshot::new` built, so every test file is `NotIndexed`,
//! and no entry is unsaved, also while a document of one has unsaved edits.

use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_text::Patch;
use hbs_workspace::{
    DocumentEvent, Documents, EditMerge, FileIndex, FileKind, Project, ProjectState, ScanLimits,
};

use crate::support::{EventLog, Scratch, write_project};

fn ready(state: &ProjectState) -> Arc<hbs_workspace::ProjectSnapshot> {
    match state {
        ProjectState::Ready(snapshot) => Arc::clone(snapshot),
        other => panic!("not ready: {other:?}"),
    }
}

/// The stage of row a2: the scan's test files are not indexed and nothing is unsaved.
#[gpui::test]
fn a_scan_places_test_files_not_indexed_yet(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-index-stub");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let documents = cx.new(Documents::new);
    let log = EventLog::new(&documents, cx);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let opened = project.update(cx, |project, cx| project.open_folder(&root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    let snapshot = ready(&project.read_with(cx, |project, _| project.state()));
    let count = snapshot.entries().len() as u32;
    let tests: Vec<u32> = (0..count)
        .filter(|&entry| snapshot.kind(entry) == Some(FileKind::Test))
        .collect();
    assert_eq!(tests.len(), 2);
    for entry in 0..count {
        let expected = if tests.contains(&entry) {
            FileIndex::NotIndexed
        } else {
            FileIndex::NotATest
        };
        assert_eq!(snapshot.index(entry), Some(&expected), "entry {entry}");
    }
    assert!(snapshot.unsaved().is_empty());

    let boot = root.join(Path::new("tests").join("boot.hbt"));
    let requested = documents.update(cx, |documents, cx| documents.open(&boot, cx));
    assert!(requested.is_ok(), "{requested:?}");
    cx.run_until_parked();
    let id = match log.take().as_slice() {
        [DocumentEvent::Opened { id, .. }] => *id,
        other => panic!("not opened: {other:?}"),
    };
    let Some(base) = documents.read_with(cx, |documents, _| documents.snapshot(id)) else {
        panic!("no snapshot");
    };
    let patch = Patch {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        text: "# ".to_owned(),
    };
    let edited = documents.update(cx, |documents, cx| {
        documents.edit(id, base.revision, &[patch], EditMerge::NewStep, cx)
    });
    match edited {
        Ok(snapshot) => assert!(snapshot.dirty),
        Err(error) => panic!("not edited: {error:?}"),
    }
    cx.run_until_parked();
    let now = ready(&project.read_with(cx, |project, _| project.state()));
    assert!(now.unsaved().is_empty());
    scratch.finish();
}
