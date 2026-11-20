//! New documents (`hbs_workspace.md` 27.3 item 1): refused at once only for a relative path;
//! each `CreateFailure` from the disk; a created document is empty, dirty until its first
//! save, bound to its path without writing a file, and has no baseline, so a file that
//! appears at its path before the first save is `ChangedOnDisk`, an empty one too.

use std::ffi::OsString;
use std::fs;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{
    CreateError, CreateFailure, DiskVersion, DocumentEvent, EditMerge, IoFailure, SaveError,
    SaveMode,
};

use super::{create, create_failure, request_create, save_with};
use crate::documents::{edit, open, read, save, snapshot, undo};
use crate::support::{Scratch, documents, file_names};

/// A file name for documents that do not exist yet: Hangul and a space (WU-4).
const NEW_NAME: &str = "새 문서 1.hbt";

#[gpui::test]
fn a_relative_path_is_refused_at_once_and_makes_no_request(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let refused = documents.update(cx, |documents, cx| {
        documents.create(std::path::Path::new(NEW_NAME), cx)
    });
    assert_eq!(refused, Err(CreateError::NotAbsolute));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert!(
        documents
            .read_with(cx, |documents, _| documents.ids())
            .is_empty()
    );
}

/// Nothing is seen before the executor runs; then one `Created`, a document of empty text at
/// the end of `ids()`, dirty although empty, with the path as given and no file on disk.
/// Undoing back to the empty text keeps it dirty: no bytes were ever read or written.
#[gpui::test]
fn a_created_document_is_empty_dirty_and_writes_no_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create");
    let opened_path = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = scratch.root().join(FILE_NAMES[0]);
    let path = folder.join(NEW_NAME);
    let (documents, events) = documents(cx);
    let opened = open(&documents, &events, &opened_path, cx);

    let request = request_create(&documents, &path, cx);
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [opened]
    );
    cx.run_until_parked();
    let id = match events.take().as_slice() {
        [
            DocumentEvent::Created {
                request: answered,
                id,
            },
        ] if *answered == request => *id,
        other => panic!("unexpected events {other:?}"),
    };
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [opened, id]
    );
    let created = snapshot(&documents, id, cx);
    assert_eq!(created.path.as_ref(), path.as_path());
    assert_eq!(created.text.as_bytes(), b"");
    assert!(created.dirty);
    assert!(!created.can_undo && !created.can_redo);
    assert_eq!(created.last_change, None);
    assert_eq!(created.saving, None);
    assert_eq!(created.save_error, None);
    assert!(!path.exists(), "create wrote the file");
    assert_eq!(file_names(&folder), [OsString::from(FILE_NAMES[1])]);

    edit(
        &documents,
        id,
        &[(0, 0, "test 새 시험\n")],
        EditMerge::NewStep,
        cx,
    );
    let back = undo(&documents, id, cx);
    assert_eq!(back.text.as_bytes(), b"");
    assert!(
        back.dirty,
        "an empty created document is dirty until it is saved"
    );
    events.take();
    assert!(!path.exists());
    scratch.finish();
}

/// With no file at the path, the first save writes it anew; after it the document is a
/// document of that file like any other.
#[gpui::test]
fn the_first_save_of_a_created_document_writes_the_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-save");
    let folder = scratch.root().join(FILE_NAMES[0]);
    fs::create_dir(&folder).unwrap();
    let path = folder.join(NEW_NAME);
    let (documents, events) = documents(cx);
    let id = create(&documents, &events, &path, cx);
    let text = "test 전원 켜기\r\n  main.on";
    let edited = edit(&documents, id, &[(0, 0, text)], EditMerge::NewStep, cx);
    events.take();

    assert_eq!(
        save(&documents, &events, id, cx),
        DocumentEvent::Saved {
            id,
            revision: edited.revision
        }
    );
    assert_eq!(read(&path), text.as_bytes());
    assert!(!snapshot(&documents, id, cx).dirty);
    let later = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    assert!(later.dirty);
    let back = undo(&documents, id, cx);
    assert!(!back.dirty, "back at the written bytes");
    events.take();
    scratch.finish();
}

/// A created document has no baseline: a file that appeared at its path is `ChangedOnDisk`
/// with that file's version, an empty file too, and nothing is written. Once the file is gone
/// again the save writes; a file the user was shown can be overwritten.
#[gpui::test]
fn a_file_that_appears_before_the_first_save_is_changed_on_disk(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-appears");
    let folder = scratch.root().join(FILE_NAMES[0]);
    fs::create_dir(&folder).unwrap();
    let path = folder.join(NEW_NAME);
    let (documents, events) = documents(cx);
    let id = create(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "mine\n")], EditMerge::NewStep, cx);
    events.take();

    for appeared in [&b""[..], DOC_LF] {
        fs::write(&path, appeared).unwrap();
        let ended = save(&documents, &events, id, cx);
        let refused = SaveError::ChangedOnDisk {
            disk: DiskVersion::of(appeared),
        };
        assert!(
            matches!(&ended, DocumentEvent::SaveFailed { error, .. } if *error == refused),
            "{ended:?}"
        );
        assert_eq!(read(&path), appeared, "the file that appeared is kept");
        let after = snapshot(&documents, id, cx);
        assert!(after.dirty);
        assert_eq!(after.save_error, Some(refused));
    }

    let seen = DiskVersion::of(DOC_LF);
    assert!(matches!(
        save_with(&documents, &events, id, SaveMode::Overwrite { seen }, cx),
        DocumentEvent::Saved { .. }
    ));
    assert_eq!(read(&path), b"mine\n");
    assert!(!snapshot(&documents, id, cx).dirty);
    scratch.finish();
}

/// A file or a folder at the path is `Exists`; no document is made and nothing is written.
#[gpui::test]
fn a_file_or_a_folder_at_the_path_is_exists(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-exists");
    let file = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = scratch.root().join(FILE_NAMES[0]);
    let (documents, events) = documents(cx);

    assert_eq!(
        create_failure(&documents, &events, &file, cx),
        CreateFailure::Exists
    );
    assert_eq!(
        create_failure(&documents, &events, &folder, cx),
        CreateFailure::Exists
    );
    assert!(
        documents
            .read_with(cx, |documents, _| documents.ids())
            .is_empty()
    );
    assert_eq!(read(&file), DOC_LF);
    scratch.finish();
}

/// No parent folder, or a file where the parent folder would be, is `ParentMissing`.
#[gpui::test]
fn a_path_without_its_folder_is_parent_missing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-parent");
    let file = scratch.write(&FILE_NAMES, DOC_LF);
    let missing = scratch.root().join("없는 폴더").join(NEW_NAME);
    let below_a_file = file.join(NEW_NAME);
    let (documents, events) = documents(cx);

    assert_eq!(
        create_failure(&documents, &events, &missing, cx),
        CreateFailure::ParentMissing
    );
    assert_eq!(
        create_failure(&documents, &events, &below_a_file, cx),
        CreateFailure::ParentMissing
    );
    assert!(!scratch.root().join("없는 폴더").exists());
    scratch.finish();
}

/// Another spelling of a path whose document is open (with `.` and with `..` segments) is
/// `AlreadyOpen` with that document: a created document that has no file yet, and an opened
/// document whose file was removed from the disk.
#[gpui::test]
fn another_spelling_of_an_open_document_is_already_open(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-open");
    let opened_path = scratch.write(&FILE_NAMES, DOC_LF);
    let folder = scratch.root().join(FILE_NAMES[0]);
    fs::create_dir(folder.join("하위")).unwrap();
    let path = folder.join(NEW_NAME);
    let (documents, events) = documents(cx);
    let created = create(&documents, &events, &path, cx);
    let opened = open(&documents, &events, &opened_path, cx);
    fs::remove_file(&opened_path).unwrap();

    let dotted = folder.join(".").join(NEW_NAME);
    let up_and_back = folder.join("하위").join("..").join(NEW_NAME);
    for spelling in [&path, &dotted, &up_and_back] {
        assert_eq!(
            create_failure(&documents, &events, spelling, cx),
            CreateFailure::AlreadyOpen(created),
            "{}",
            spelling.display()
        );
    }
    let opened_again = folder.join("하위").join("..").join(FILE_NAMES[1]);
    assert_eq!(
        create_failure(&documents, &events, &opened_again, cx),
        CreateFailure::AlreadyOpen(opened)
    );
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [created, opened]
    );
    scratch.finish();
}

/// Two creates of one path asked together: the one answered first makes the document, the
/// other is `AlreadyOpen` with it.
#[gpui::test]
fn two_creates_of_one_path_make_one_document(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-twice");
    let path = scratch.root().join(NEW_NAME);
    let (documents, events) = documents(cx);
    let first = request_create(&documents, &path, cx);
    let second = request_create(&documents, &path, cx);
    assert_ne!(first, second);
    cx.run_until_parked();

    let ended = events.take();
    assert_eq!(ended.len(), 2, "{ended:?}");
    let id = match ended.iter().find_map(|event| match event {
        DocumentEvent::Created { id, .. } => Some(*id),
        _ => None,
    }) {
        Some(id) => id,
        None => panic!("no document was created: {ended:?}"),
    };
    assert!(ended.iter().any(|event| matches!(
        event,
        DocumentEvent::CreateFailed { failure: CreateFailure::AlreadyOpen(open), .. } if *open == id
    )));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [id]
    );
    scratch.finish();
}

/// A name the system refuses (Win32 forbids `|` in names) is a failure it reports: `Io` with
/// its cause, not one of the other failures.
#[gpui::test]
fn a_name_the_system_refuses_is_io(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-io");
    let path = scratch.root().join("이름|틀림.hbt");
    let (documents, events) = documents(cx);
    match create_failure(&documents, &events, &path, cx) {
        CreateFailure::Io(IoFailure { os_code, .. }) => {
            assert!(os_code.is_some(), "the system's code is kept")
        }
        other => panic!("not an IO failure: {other:?}"),
    }
    assert!(
        documents
            .read_with(cx, |documents, _| documents.ids())
            .is_empty()
    );
    scratch.finish();
}

/// The created document's events start with `Created`, and a created document's snapshot is
/// the same `Arc` until it changes.
#[gpui::test]
fn a_created_document_keeps_its_snapshot_until_it_changes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-create-arc");
    let path = scratch.root().join(NEW_NAME);
    let (documents, events) = documents(cx);
    let id = create(&documents, &events, &path, cx);
    let first = snapshot(&documents, id, cx);
    cx.run_until_parked();
    assert!(Arc::ptr_eq(&first, &snapshot(&documents, id, cx)));
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    scratch.finish();
}
