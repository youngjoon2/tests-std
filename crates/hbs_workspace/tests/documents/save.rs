//! Saving (`hbs_workspace.md` 3.7 and 3.9): failed saves at each step keep the target's bytes,
//! the dirty flag and the cause and leave no temporary file; a file changed on disk (another
//! file, more bytes after the known ones, another last byte, fewer bytes) is not overwritten;
//! a late save result does not clear a newer edit; only `save` writes.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, FILE_NAMES};
use hbs_workspace::{
    CloseError, DiskVersion, DocumentEvent, EditMerge, IoFailure, SaveError, SaveStep,
};

use super::{edit, folder, open, read, redo, save, snapshot, undo};
use crate::support::{Scratch, documents, file_names, hold_target_open, remove_target_folder};

/// `uses console uart` becomes `uses console psu`: one edit of the mixed document.
const UART_TO_PSU: &[(usize, usize, &str)] = &[(13, 17, "psu")];

/// The step and the error kind of a failed save whose temporary file is not left behind
/// (contract 27: `leftover` is `None` when the temporary file was removed or never made).
fn io_step(error: &SaveError) -> (SaveStep, ErrorKind) {
    match error {
        SaveError::Io {
            step,
            failure: IoFailure { kind, .. },
            leftover: None,
        } => (*step, *kind),
        other => panic!("not an IO failure without a leftover: {other:?}"),
    }
}

/// The error of a `SaveFailed` event.
fn failure(event: DocumentEvent) -> SaveError {
    match event {
        DocumentEvent::SaveFailed { error, .. } => error,
        other => panic!("the save did not fail: {other:?}"),
    }
}

/// The folder of the target is gone: the comparison passes (a missing file is written anew)
/// and the temporary file cannot be created, so the save fails at `WriteTemporary` before any
/// temporary file exists.
#[gpui::test]
fn a_save_that_fails_before_a_temporary_file_exists_keeps_the_document_unsaved(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("ws-no-folder");
    let path = scratch.write(&FILE_NAMES, DOC_MIXED_NO_FINAL_NEWLINE);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, UART_TO_PSU, EditMerge::NewStep, cx);
    events.take();
    remove_target_folder(&path);

    let error = failure(save(&documents, &events, id, cx));
    assert_eq!(
        io_step(&error),
        (SaveStep::WriteTemporary, ErrorKind::NotFound)
    );
    let after = snapshot(&documents, id, cx);
    assert!(after.dirty);
    assert_eq!(after.save_error, Some(error));
    assert_eq!(after.saving, None);
    assert_eq!(after.revision, edited.revision);
    assert!(
        !folder(&path).exists(),
        "the save made the folder or a file"
    );
    scratch.finish();
}

/// The target is held open without sharing deletion: the comparison and the temporary file
/// succeed and the replace fails. The target keeps its bytes and the temporary file is gone.
/// Once the hold ends, the next save writes, and its start clears the old error.
#[gpui::test]
fn a_save_that_fails_at_the_replace_step_removes_its_temporary_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-held-save");
    let path = scratch.write(&FILE_NAMES, DOC_MIXED_NO_FINAL_NEWLINE);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, UART_TO_PSU, EditMerge::NewStep, cx);
    events.take();

    let held = hold_target_open(&path);
    let error = failure(save(&documents, &events, id, cx));
    assert_eq!(io_step(&error).0, SaveStep::Replace);
    assert!(matches!(
        &error,
        SaveError::Io {
            failure: IoFailure {
                os_code: Some(_),
                ..
            },
            ..
        }
    ));
    assert_eq!(read(&path), DOC_MIXED_NO_FINAL_NEWLINE);
    assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
    let after = snapshot(&documents, id, cx);
    assert!(after.dirty);
    assert_eq!(
        (after.saving, after.save_error.clone()),
        (None, Some(error))
    );
    drop(held);

    let answer = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(answer, Ok(edited.revision));
    let saving = snapshot(&documents, id, cx);
    assert_eq!(
        (saving.saving, saving.save_error.clone()),
        (Some(edited.revision), None)
    );
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [DocumentEvent::Saved {
            id,
            revision: edited.revision
        }]
    );
    assert_eq!(read(&path), edited.text.as_bytes());
    assert!(!snapshot(&documents, id, cx).dirty);
    assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
    scratch.finish();
}

/// GD-14: a file whose bytes are not the ones read or written is not overwritten; a file that
/// is gone is written anew.
#[gpui::test]
fn a_file_changed_on_disk_is_not_overwritten_and_a_missing_one_is_written(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-changed");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    if let Err(error) = fs::write(&path, DOC_CRLF_BOM) {
        panic!("{error}");
    }
    let error = failure(save(&documents, &events, id, cx));
    let changed = SaveError::ChangedOnDisk {
        disk: DiskVersion::of(DOC_CRLF_BOM),
    };
    assert_eq!(error, changed);
    assert_eq!(read(&path), DOC_CRLF_BOM);
    assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
    let after = snapshot(&documents, id, cx);
    assert!(after.dirty);
    assert_eq!(after.save_error, Some(changed));

    if let Err(error) = fs::remove_file(&path) {
        panic!("{error}");
    }
    assert!(matches!(
        save(&documents, &events, id, cx),
        DocumentEvent::Saved { .. }
    ));
    assert_eq!(read(&path), after.text.as_bytes());
    assert!(!snapshot(&documents, id, cx).dirty);
    scratch.finish();
}

/// GD-14 for each way another program can leave the file other than the known bytes: the
/// known bytes with more after them, the same length with another last byte, and a start of
/// the known bytes. Each save ends in `ChangedOnDisk`, and the file keeps what the other
/// program wrote. The first case fails a comparison that reads no more than the known
/// length or looks only at the first known-length bytes; the second, one that compares
/// lengths or stops before the last byte; the third, one that accepts a file the known bytes
/// start with.
#[gpui::test]
fn a_file_appended_to_changed_in_place_or_cut_short_is_not_overwritten(cx: &mut TestAppContext) {
    let mut appended = DOC_LF.to_vec();
    appended.extend_from_slice(b"  main.off\n");
    let mut replaced = DOC_LF.to_vec();
    match replaced.last_mut() {
        Some(last) if *last == b'\n' => *last = b'\r',
        _ => panic!("DOC_LF ends with LF"),
    }
    let last_line = b"  expect main.voltage in 4.9V .. 5.1V\n";
    let Some(shortened) = DOC_LF.strip_suffix(last_line.as_slice()) else {
        panic!("DOC_LF ends with {last_line:?}");
    };
    let cases: [(&str, &[u8]); 3] = [
        ("ws-appended", &appended),
        ("ws-replaced", &replaced),
        ("ws-shortened", shortened),
    ];
    for (prefix, on_disk) in cases {
        let scratch = Scratch::new(prefix);
        let path = scratch.write(&FILE_NAMES, DOC_LF);
        let (documents, events) = documents(cx);
        let id = open(&documents, &events, &path, cx);
        let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
        events.take();

        if let Err(error) = fs::write(&path, on_disk) {
            panic!("{error}");
        }
        let error = match save(&documents, &events, id, cx) {
            DocumentEvent::SaveFailed { error, .. } => error,
            other => panic!("{prefix}: the save did not fail: {other:?}"),
        };
        let changed = SaveError::ChangedOnDisk {
            disk: DiskVersion::of(on_disk),
        };
        assert_eq!(error, changed, "{prefix}");
        assert_eq!(read(&path), on_disk, "{prefix}: the file was written");
        assert_eq!(
            file_names(&folder(&path)),
            [OsString::from(FILE_NAMES[1])],
            "{prefix}"
        );
        let after = snapshot(&documents, id, cx);
        assert!(after.dirty, "{prefix}");
        assert_eq!(
            (after.saving, after.save_error.clone()),
            (None, Some(changed)),
            "{prefix}"
        );
        assert_eq!(after.revision, edited.revision, "{prefix}");
        scratch.finish();
    }
}

/// 3.7, 7: a save records what it wrote. An edit made while the file was written keeps the
/// document unsaved, and undoing it reaches the written bytes, which are clean.
#[gpui::test]
fn a_late_save_result_does_not_clear_a_newer_edit(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-late");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let written = edit(&documents, id, &[(0, 0, "a")], EditMerge::NewStep, cx);
    events.take();

    let answer = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(answer, Ok(written.revision));
    // Typed while the file is written; it continues the typing run, but the save start ended
    // that run, so it is a step of its own.
    let newer = edit(&documents, id, &[(1, 1, "b")], EditMerge::WithPrevious, cx);
    assert_eq!(newer.saving, Some(written.revision));
    events.take();
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [DocumentEvent::Saved {
            id,
            revision: written.revision
        }]
    );
    let after = snapshot(&documents, id, cx);
    assert_eq!(after.revision, newer.revision);
    assert_eq!(after.text.as_bytes(), newer.text.as_bytes());
    assert!(after.dirty, "the newer edit is not saved");
    assert_eq!(after.saving, None);
    assert_eq!(read(&path), written.text.as_bytes());

    let undone = undo(&documents, id, cx);
    assert_eq!(undone.text.as_bytes(), written.text.as_bytes());
    assert!(!undone.dirty, "back at the written bytes");
    assert!(redo(&documents, id, cx).dirty);
    scratch.finish();
}

/// A second save while one runs is `InProgress` and changes nothing; one event ends the one
/// save.
#[gpui::test]
fn a_second_save_while_one_runs_is_in_progress(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-twice");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    let first = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(first, Ok(edited.revision));
    let saving = snapshot(&documents, id, cx);
    let second = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(second, Err(SaveError::InProgress));
    assert!(std::sync::Arc::ptr_eq(
        &saving,
        &snapshot(&documents, id, cx)
    ));
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [DocumentEvent::Saved {
            id,
            revision: edited.revision
        }]
    );
    assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
    scratch.finish();
}

/// 3.9: only `save` writes. Opening, editing, undoing, redoing and closing with unsaved edits
/// leave the file's bytes and the folder as they were.
#[gpui::test]
fn nothing_but_save_writes_the_file(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-no-hidden");
    let path = scratch.write(&FILE_NAMES, DOC_CRLF_BOM);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(3, 3, "# ")], EditMerge::NewStep, cx);
    edit(&documents, id, &[(5, 5, "x")], EditMerge::WithPrevious, cx);
    undo(&documents, id, cx);
    redo(&documents, id, cx);
    cx.run_until_parked();
    assert_eq!(read(&path), DOC_CRLF_BOM);

    let answer = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(answer, Ok(()));
    cx.run_until_parked();
    assert_eq!(read(&path), DOC_CRLF_BOM);
    assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
    let closed = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Err(CloseError::UnknownDocument));
    scratch.finish();
}
