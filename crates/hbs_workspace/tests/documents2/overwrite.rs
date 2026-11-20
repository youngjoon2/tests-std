//! Saving with a mode (`hbs_workspace.md` 27.3 items 2, 3, 5, 6): a refused save carries the
//! version it found; `Overwrite` writes only over the version that was seen, also "no file";
//! a version is of all the bytes of the file, also of a file larger than any document; every
//! failing step of a `save_with` leaves no temporary file (`leftover: None`); `save_with`
//! counts in `writes_running` and refuses as `save` does.

use std::fs;
use std::io::ErrorKind;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, FILE_NAMES};
use hbs_workspace::{
    DiskVersion, DocumentEvent, EditMerge, IoFailure, SaveError, SaveMode, SaveStep,
};

use super::{lock_file, save_with};
use crate::documents::{edit, folder, open, read, save, snapshot};
use crate::support::{Scratch, documents, file_names, hold_target_open, remove_target_folder};

/// The error of a `SaveFailed` event.
fn failure(event: DocumentEvent) -> SaveError {
    match event {
        DocumentEvent::SaveFailed { error, .. } => error,
        other => panic!("the save did not fail: {other:?}"),
    }
}

/// The disk version a `ChangedOnDisk` carries.
fn disk_of(error: SaveError) -> DiskVersion {
    match error {
        SaveError::ChangedOnDisk { disk } => disk,
        other => panic!("not changed on disk: {other:?}"),
    }
}

/// The step of a failed save whose temporary file was removed or never made.
fn step_without_leftover(error: &SaveError) -> (SaveStep, ErrorKind) {
    match error {
        SaveError::Io {
            step,
            failure: IoFailure { kind, .. },
            leftover: None,
        } => (*step, *kind),
        other => panic!("not an IO failure without a leftover: {other:?}"),
    }
}

/// A refused save carries the version of the file it found; an overwrite of exactly that
/// version writes the document's bytes, after which a plain save compares with them.
#[gpui::test]
fn an_overwrite_of_the_version_seen_writes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    fs::write(&path, DOC_CRLF_BOM).unwrap();

    let seen = disk_of(failure(save(&documents, &events, id, cx)));
    assert_eq!(seen, DiskVersion::of(DOC_CRLF_BOM));
    assert_eq!(read(&path), DOC_CRLF_BOM);

    let ended = save_with(&documents, &events, id, SaveMode::Overwrite { seen }, cx);
    assert_eq!(
        ended,
        DocumentEvent::Saved {
            id,
            revision: edited.revision
        }
    );
    assert_eq!(read(&path), edited.text.as_bytes());
    let after = snapshot(&documents, id, cx);
    assert!(!after.dirty);
    assert_eq!(after.save_error, None);
    // The written bytes are what the next plain save compares with.
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    assert!(matches!(
        save(&documents, &events, id, cx),
        DocumentEvent::Saved { .. }
    ));
    scratch.finish();
}

/// When the file changed again after the user was asked, the overwrite writes nothing and
/// carries the new version, which the question shows next; `IfUnchanged` with `save_with` is
/// `save`.
#[gpui::test]
fn an_overwrite_of_a_version_that_changed_again_writes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite-again");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    fs::write(&path, DOC_CRLF_BOM).unwrap();
    let seen = disk_of(failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::IfUnchanged,
        cx,
    )));
    assert_eq!(seen, DiskVersion::of(DOC_CRLF_BOM));

    fs::write(&path, DOC_MIXED_NO_FINAL_NEWLINE).unwrap();
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite { seen },
        cx,
    ));
    assert_eq!(
        error,
        SaveError::ChangedOnDisk {
            disk: DiskVersion::of(DOC_MIXED_NO_FINAL_NEWLINE)
        }
    );
    assert_eq!(read(&path), DOC_MIXED_NO_FINAL_NEWLINE);
    let after = snapshot(&documents, id, cx);
    assert!(after.dirty);
    assert_eq!(after.save_error, Some(error));
    scratch.finish();
}

/// "No file" is a version: an overwrite of it writes while no file is there, and is refused
/// with the file's version once one is there; an overwrite of a file that is gone is refused
/// with "no file".
#[gpui::test]
fn no_file_is_a_version_an_overwrite_can_see(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite-missing");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    fs::remove_file(&path).unwrap();
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite {
            seen: DiskVersion::of(DOC_LF),
        },
        cx,
    ));
    assert_eq!(
        error,
        SaveError::ChangedOnDisk {
            disk: DiskVersion::missing()
        }
    );
    assert!(!path.exists());

    fs::write(&path, DOC_CRLF_BOM).unwrap();
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite {
            seen: DiskVersion::missing(),
        },
        cx,
    ));
    assert_eq!(disk_of(error), DiskVersion::of(DOC_CRLF_BOM));
    assert_eq!(read(&path), DOC_CRLF_BOM);

    fs::remove_file(&path).unwrap();
    assert!(matches!(
        save_with(
            &documents,
            &events,
            id,
            SaveMode::Overwrite {
                seen: DiskVersion::missing()
            },
            cx
        ),
        DocumentEvent::Saved { .. }
    ));
    assert_eq!(read(&path), snapshot(&documents, id, cx).text.as_bytes());
    scratch.finish();
}

/// The version is of all the bytes, read in parts: a file that another program made larger
/// than any document (`DOCUMENT_MAX_BYTES` and more) is reported with the version of exactly
/// its bytes, and one byte changed far into it is another version.
#[gpui::test]
fn the_version_of_a_large_file_is_the_version_of_all_its_bytes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite-large");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    // Starts with the known bytes, so the comparison reads past them; 3 MiB in all.
    let mut large = DOC_LF.to_vec();
    large.resize(3 * 1024 * 1024, b'x');
    fs::write(&path, &large).unwrap();

    let seen = disk_of(failure(save(&documents, &events, id, cx)));
    assert_eq!(seen, DiskVersion::of(&large));
    let mut changed = large.clone();
    changed[2 * 1024 * 1024 + 7] = b'y';
    fs::write(&path, &changed).unwrap();
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite { seen },
        cx,
    ));
    assert_eq!(disk_of(error), DiskVersion::of(&changed));
    assert_eq!(read(&path), changed);
    scratch.finish();
}

/// Each step of an overwrite can fail and none leaves a temporary file: the comparison (a file
/// another handle holds locked), the temporary file (the folder is gone) and the replace (the
/// target is held without sharing deletion).
#[gpui::test]
fn every_failing_step_of_an_overwrite_leaves_no_temporary_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite-steps");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    let seen = DiskVersion::of(DOC_LF);

    let locked = lock_file(&path);
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite { seen: seen.clone() },
        cx,
    ));
    assert_eq!(step_without_leftover(&error).0, SaveStep::Compare);
    drop(locked);

    let held = hold_target_open(&path);
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite { seen: seen.clone() },
        cx,
    ));
    assert_eq!(step_without_leftover(&error).0, SaveStep::Replace);
    drop(held);
    assert_eq!(read(&path), DOC_LF);
    assert_eq!(
        file_names(&folder(&path)),
        [std::ffi::OsString::from(FILE_NAMES[1])]
    );

    remove_target_folder(&path);
    let error = failure(save_with(
        &documents,
        &events,
        id,
        SaveMode::Overwrite {
            seen: DiskVersion::missing(),
        },
        cx,
    ));
    assert_eq!(
        step_without_leftover(&error),
        (SaveStep::WriteTemporary, ErrorKind::NotFound)
    );
    assert!(!folder(&path).exists());
    let after = snapshot(&documents, id, cx);
    assert!(after.dirty);
    assert_eq!(after.save_error, Some(error));
    scratch.finish();
}

/// A `save_with` counts in `writes_running` until its result comes; while it runs a second
/// save of the document is `InProgress`; an unknown document is `UnknownDocument`.
#[gpui::test]
fn save_with_counts_and_refuses_as_save_does(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-overwrite-count");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let other = scratch.write(&[FILE_NAMES[0], "다른 문서.hbt"], DOC_CRLF_BOM);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let closed = open(&documents, &events, &other, cx);
    documents
        .update(cx, |documents, cx| documents.close(closed, cx))
        .unwrap();
    events.take();

    let started = documents.update(cx, |documents, cx| {
        documents.save_with(
            id,
            SaveMode::Overwrite {
                seen: DiskVersion::of(DOC_LF),
            },
            cx,
        )
    });
    assert!(started.is_ok());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        1
    );
    let second = documents.update(cx, |documents, cx| {
        documents.save_with(id, SaveMode::IfUnchanged, cx)
    });
    assert_eq!(second, Err(SaveError::InProgress));
    let unknown = documents.update(cx, |documents, cx| {
        documents.save_with(closed, SaveMode::IfUnchanged, cx)
    });
    assert_eq!(unknown, Err(SaveError::UnknownDocument));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        1
    );
    cx.run_until_parked();
    assert!(matches!(
        events.take().as_slice(),
        [DocumentEvent::Saved { .. }]
    ));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.writes_running()),
        0
    );
    scratch.finish();
}
