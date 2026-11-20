//! The byte test of design 12, wave 3 (plan S1-CG 1.3, `hbs_workspace.md` 9): every edit case
//! goes through open, edit, undo, redo and save on a real file, and every byte and span is
//! compared with the hand-written case.

use std::ffi::OsString;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_text::{LineEnding, TextBuffer, TextDocument};
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, FILE_NAMES, edit_cases,
};
use hbs_workspace::{ChangeCause, DocumentChange, DocumentEvent, EditMerge};

use super::{changed, edit, folder, open, read, redo, save, snapshot, span, undo};
use crate::support::{Scratch, documents, file_names};

#[gpui::test]
fn every_edit_case_keeps_its_bytes_through_open_edit_undo_redo_and_save(cx: &mut TestAppContext) {
    let cases = edit_cases();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let name = case.name;
        let scratch = Scratch::new("ws-case");
        let path = scratch.write(&FILE_NAMES, case.initial);
        let (documents, events) = documents(cx);

        let id = open(&documents, &events, &path, cx);
        let opened = snapshot(&documents, id, cx);
        assert_eq!(opened.text.as_bytes(), case.initial, "{name}: opened bytes");
        assert!(!opened.dirty, "{name}");

        let edited = edit(&documents, id, case.patches, EditMerge::NewStep, cx);
        assert_eq!(edited.text.as_bytes(), case.edited, "{name}: edited bytes");
        assert_eq!(
            edited.last_change,
            Some(DocumentChange {
                before: opened.revision,
                after: edited.revision,
                cause: ChangeCause::Edit,
                span: case.edit_span,
            }),
            "{name}: edit"
        );
        assert!(
            edited.dirty && edited.can_undo && !edited.can_redo,
            "{name}"
        );

        let undone = undo(&documents, id, cx);
        assert_eq!(undone.text.as_bytes(), case.initial, "{name}: undone bytes");
        assert_eq!(
            undone.last_change,
            Some(DocumentChange {
                before: edited.revision,
                after: undone.revision,
                cause: ChangeCause::Undo,
                span: case.undo_span,
            }),
            "{name}: undo"
        );
        // Back at the bytes that were read: clean again, at a new revision.
        assert!(
            !undone.dirty && !undone.can_undo && undone.can_redo,
            "{name}"
        );
        assert!(undone.revision > edited.revision, "{name}");

        let redone = redo(&documents, id, cx);
        assert_eq!(redone.text.as_bytes(), case.edited, "{name}: redone bytes");
        let undo_span = case.undo_span;
        assert_eq!(
            redone.last_change,
            Some(DocumentChange {
                before: undone.revision,
                after: redone.revision,
                cause: ChangeCause::Redo,
                span: span(
                    (undo_span.new.start, undo_span.new.end),
                    (undo_span.old.start, undo_span.old.end)
                ),
            }),
            "{name}: redo"
        );
        assert!(
            redone.dirty && redone.can_undo && !redone.can_redo,
            "{name}"
        );

        // Each change was reported once, with the snapshot the call returned.
        let reported = changed(events.take(), id);
        assert_eq!(reported.len(), 3, "{name}");
        for (reported, returned) in reported.iter().zip([&edited, &undone, &redone]) {
            assert!(Arc::ptr_eq(reported, returned), "{name}");
        }

        assert_eq!(
            save(&documents, &events, id, cx),
            DocumentEvent::Saved {
                id,
                revision: redone.revision
            },
            "{name}"
        );
        let saved = snapshot(&documents, id, cx);
        assert!(!saved.dirty, "{name}");
        assert_eq!(
            (saved.saving, saved.save_error.clone()),
            (None, None),
            "{name}"
        );
        assert_eq!(read(&path), case.edited, "{name}: saved bytes");
        assert_eq!(
            file_names(&folder(&path)),
            [OsString::from(FILE_NAMES[1])],
            "{name}: a temporary file was left"
        );
        scratch.finish();
    }
}

/// The byte order mark, CRLF, mixed endings and a missing final newline are in the snapshot
/// as they are in the file, and a save of the unedited document writes the same bytes. The
/// oddities of TS-3 (a broken line, merge-conflict marks) open: syntax is no open error.
#[gpui::test]
fn every_byte_document_opens_and_saves_unchanged(cx: &mut TestAppContext) {
    let expected_endings: [(&[u8], &[LineEnding]); 4] = [
        (DOC_LF, &[LineEnding::Lf; 6]),
        (DOC_CRLF_BOM, &[LineEnding::CrLf; 5]),
        (
            DOC_MIXED_NO_FINAL_NEWLINE,
            &[
                LineEnding::CrLf,
                LineEnding::Lf,
                LineEnding::Lf,
                LineEnding::CrLf,
                LineEnding::None,
            ],
        ),
        (DOC_ODDITIES, &[LineEnding::Lf; 12]),
    ];
    for (bytes, endings) in expected_endings {
        let scratch = Scratch::new("ws-bytes");
        let path = scratch.write(&FILE_NAMES, bytes);
        let (documents, events) = documents(cx);
        let id = open(&documents, &events, &path, cx);
        let opened = snapshot(&documents, id, cx);
        assert_eq!(opened.text.as_bytes(), bytes);
        let found: Vec<LineEnding> = opened.text.lines().iter().map(|line| line.ending).collect();
        assert_eq!(found, endings);
        assert_eq!(
            opened.text.bom().is_some(),
            bytes.starts_with(b"\xEF\xBB\xBF")
        );
        // The first snapshot: the revision of a new buffer, clean, no history.
        let parsed = match TextDocument::parse(bytes) {
            Ok(parsed) => parsed,
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(opened.revision, TextBuffer::new(parsed).revision());
        assert!(!opened.dirty && !opened.can_undo && !opened.can_redo);
        assert_eq!(opened.last_change, None);

        assert!(matches!(
            save(&documents, &events, id, cx),
            DocumentEvent::Saved { .. }
        ));
        assert_eq!(read(&path), bytes);
        assert_eq!(file_names(&folder(&path)), [OsString::from(FILE_NAMES[1])]);
        scratch.finish();
    }
}
