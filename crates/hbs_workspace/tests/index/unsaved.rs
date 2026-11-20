//! The entries with unsaved edits (`hbs_workspace.md` 27.16 items 7 to 9): an edited document
//! of an entry is in `unsaved()`, also one opened by another spelling of its path; it leaves
//! when undo brings back the saved text, on save, on reload and on close; the entries are
//! ascending, each once; a document outside the folder is none; a set that stays the same
//! places no snapshot; a scan's snapshot follows the documents open when it ran and when it
//! ended; every such snapshot is of the same scan and does not raise the input generation.

use gpui::{AppContext, Entity, TestAppContext};
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{
    DocumentId, Documents, EditMerge, Project, ProjectEvent, ProjectSnapshot, ScanLimits,
};

use super::entry_of;
use crate::documents::{edit, open, save, undo};
use crate::documents2::reload;
use crate::project::{open_folder, project, ready, scan, split};
use crate::support::{EventLog, Recorder, Scratch, write_project};

/// Edits the start of a document.
fn type_into(documents: &Entity<Documents>, id: DocumentId, cx: &mut TestAppContext) {
    edit(documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
}

/// Parks the executor and returns the unsaved entries of each snapshot placed meanwhile,
/// checking that each is of the scan `first` and that the input generation did not rise.
fn placed(
    events: &Recorder<ProjectEvent>,
    first: &ProjectSnapshot,
    cx: &mut TestAppContext,
) -> Vec<Vec<u32>> {
    cx.run_until_parked();
    let (states, raised) = split(&events.take());
    assert_eq!(raised, Vec::<u64>::new(), "the input generation stays");
    states
        .iter()
        .map(|state| {
            let snapshot = ready(state);
            assert_eq!(snapshot.generation(), first.generation());
            snapshot.unsaved().to_vec()
        })
        .collect()
}

/// One document of an entry, opened by another spelling of its path (upper-case letters): in
/// `unsaved()` while it has unsaved edits, out when undo brings back the saved text, on save,
/// on reload and on close. Another edit of a document that is already unsaved places nothing.
#[gpui::test]
fn the_unsaved_entries_follow_a_document(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-unsaved");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let first = scan(&project, &events, &root, cx);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let id = open(&documents, &log, &root.join("TESTS").join("BOOT.HBT"), cx);
    assert_eq!(placed(&events, &first, cx), Vec::<Vec<u32>>::new());

    type_into(&documents, id, cx);
    assert_eq!(placed(&events, &first, cx), [[boot]]);
    type_into(&documents, id, cx);
    assert_eq!(
        placed(&events, &first, cx),
        Vec::<Vec<u32>>::new(),
        "the same set"
    );
    undo(&documents, id, cx);
    assert_eq!(
        placed(&events, &first, cx),
        Vec::<Vec<u32>>::new(),
        "still unsaved"
    );
    undo(&documents, id, cx);
    assert_eq!(
        placed(&events, &first, cx),
        [Vec::<u32>::new()],
        "the saved text"
    );

    type_into(&documents, id, cx);
    assert_eq!(placed(&events, &first, cx), [[boot]]);
    log.take();
    save(&documents, &log, id, cx);
    let (states, _) = split(&events.take());
    let Some(last) = states.last() else {
        panic!("nothing placed after the save");
    };
    assert!(ready(last).unsaved().is_empty());

    type_into(&documents, id, cx);
    assert_eq!(placed(&events, &first, cx), [[boot]]);
    log.take();
    reload(&documents, &log, id, cx);
    assert_eq!(placed(&events, &first, cx), [Vec::<u32>::new()], "reloaded");

    type_into(&documents, id, cx);
    assert_eq!(placed(&events, &first, cx), [[boot]]);
    let closed = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    assert_eq!(placed(&events, &first, cx), [Vec::<u32>::new()], "closed");
    scratch.finish();
}

/// Two documents of the folder: their entries ascending whatever the order of the edits, each
/// once. A document outside the folder is no entry and places nothing.
#[gpui::test]
fn the_unsaved_entries_are_ascending_and_inside_the_folder(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-unsaved-two");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let outside = Scratch::new("ws2b-unsaved-outside");
    let elsewhere = outside.write(&FILE_NAMES, DOC_LF);
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let first = scan(&project, &events, &root, cx);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let readme = entry_of(&first, &["README.md"]);
    assert!(boot < readme);
    let readme_id = open(&documents, &log, &root.join("README.md"), cx);
    let boot_id = open(&documents, &log, &root.join("tests").join("boot.hbt"), cx);
    let other = open(&documents, &log, &elsewhere, cx);

    type_into(&documents, other, cx);
    assert_eq!(
        placed(&events, &first, cx),
        Vec::<Vec<u32>>::new(),
        "outside"
    );
    type_into(&documents, readme_id, cx);
    type_into(&documents, boot_id, cx);
    let sets = placed(&events, &first, cx);
    assert_eq!(sets.last(), Some(&vec![boot, readme]));
    let state = project.read_with(cx, |project, _| project.state());
    assert_eq!(ready(&state).unsaved(), [boot, readme]);
    outside.finish();
    scratch.finish();
}

/// A scan places a snapshot that follows the documents open with unsaved edits when it ran,
/// also those of a project made after they were edited; a document edited while the scan ran
/// is in a snapshot placed after the scan's.
#[gpui::test]
fn a_scan_follows_the_unsaved_documents(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-unsaved-scan");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let documents = cx.new(Documents::new);
    let log = EventLog::new(&documents, cx);
    let boot_path = root.join("tests").join("boot.hbt");
    let readme_path = root.join("README.md");
    let boot_id = open(&documents, &log, &boot_path, cx);
    let readme_id = open(&documents, &log, &readme_path, cx);
    type_into(&documents, boot_id, cx);

    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let events = Recorder::new(&project, cx);
    let first = scan(&project, &events, &root, cx);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let readme = entry_of(&first, &["README.md"]);
    assert_eq!(first.unsaved(), [boot], "the scan's own snapshot");

    open_folder(&project, &root, cx);
    type_into(&documents, readme_id, cx);
    cx.run_until_parked();
    events.take();
    let state = project.read_with(cx, |project, _| project.state());
    assert_eq!(ready(&state).unsaved(), [boot, readme]);
    scratch.finish();
}
