//! `Documents::move_lines` (`hbs_workspace.md` 27.17): rows of the case table of
//! `hbs_text.md` 4.8 through the documents service (bytes, ids, the `Changed` event with its
//! cause and span, `dirty`, undo and redo with their ids); the same bytes as the one patch of
//! 4.8 item 5 made with `edit`, which does not keep the ids; a move is a history step of its
//! own; the refusals; a call that moves nothing.

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_text::EditError;
use hbs_workspace::fixtures::FILE_NAMES;
use hbs_workspace::{
    ChangeCause, DocumentEvent, DocumentId, DocumentSnapshot, Documents, EditFailure, EditMerge,
};

use super::ids;
use crate::documents::{changed, edit, open, read, redo, snapshot, span, undo};
use crate::support::{EventLog, Scratch, documents};

/// One row: the text before, the call, the text after, for each line after the line before it
/// came from, and the span of the change (its old and new range are the same).
struct Row {
    name: &'static str,
    before: &'static str,
    lines: Range<u32>,
    by: i32,
    after: &'static str,
    from: &'static [usize],
    span: (usize, usize),
}

/// Rows of the table of `hbs_text.md` 4.8 and one of Hangul lines. The span is the range of
/// the one patch of 4.8 item 5, counted by hand: from the content start of the topmost line of
/// the block and the lines it passes to the content end of the lowest one.
fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "one line up",
            before: "a\nb\nc\n",
            lines: 1..2,
            by: -1,
            after: "b\na\nc\n",
            from: &[1, 0, 2],
            span: (0, 3),
        },
        Row {
            name: "one line down",
            before: "a\nb\nc\n",
            lines: 0..1,
            by: 1,
            after: "b\na\nc\n",
            from: &[1, 0, 2],
            span: (0, 3),
        },
        Row {
            name: "two lines as one block",
            before: "a\nb\nc\n",
            lines: 1..3,
            by: -1,
            after: "b\nc\na\n",
            from: &[1, 2, 0],
            span: (0, 5),
        },
        Row {
            name: "two places",
            before: "a\nb\nc\n",
            lines: 0..1,
            by: 2,
            after: "b\nc\na\n",
            from: &[1, 2, 0],
            span: (0, 5),
        },
        Row {
            name: "no final line break",
            before: "a\nb\nc",
            lines: 1..2,
            by: 1,
            after: "a\nc\nb",
            from: &[0, 2, 1],
            span: (2, 5),
        },
        Row {
            name: "the line breaks stay in place",
            before: "a\r\nb\nc",
            lines: 0..2,
            by: 1,
            after: "c\r\na\nb",
            from: &[2, 0, 1],
            span: (0, 6),
        },
        Row {
            name: "the order of CR LF and LF stays",
            before: "a\r\nb\nc\n",
            lines: 1..2,
            by: -1,
            after: "b\r\na\nc\n",
            from: &[1, 0, 2],
            span: (0, 4),
        },
        Row {
            name: "the byte order mark stays first",
            before: "\u{feff}a\nb\n",
            lines: 1..2,
            by: -1,
            after: "\u{feff}b\na\n",
            from: &[1, 0],
            span: (3, 6),
        },
        Row {
            name: "the same bytes, the ids change places",
            before: "a\na\n",
            lines: 0..1,
            by: 1,
            after: "a\na\n",
            from: &[1, 0],
            span: (0, 3),
        },
        Row {
            name: "an empty content at the last place is no line",
            before: "a\n\nc",
            lines: 2..3,
            by: -1,
            after: "a\nc\n",
            from: &[0, 2],
            span: (2, 4),
        },
        Row {
            name: "Hangul lines",
            before: "전원\n켜기\n",
            lines: 1..2,
            by: -1,
            after: "켜기\n전원\n",
            from: &[1, 0],
            span: (0, 13),
        },
    ]
}

fn move_lines(
    documents: &Entity<Documents>,
    id: DocumentId,
    base: hbs_text::Revision,
    lines: Range<u32>,
    by: i32,
    cx: &mut TestAppContext,
) -> Result<Arc<DocumentSnapshot>, EditFailure> {
    documents.update(cx, |documents, cx| {
        documents.move_lines(id, base, lines, by, cx)
    })
}

/// Opens `bytes` at the `FILE_NAMES` path of a new scratch folder.
fn opened(
    prefix: &str,
    bytes: &[u8],
    cx: &mut TestAppContext,
) -> (Scratch, Entity<Documents>, EventLog, DocumentId, PathBuf) {
    let scratch = Scratch::new(prefix);
    let path = scratch.write(&FILE_NAMES, bytes);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    (scratch, documents, events, id, path)
}

/// Each row through the service: the bytes after, each line keeping the id of the line it came
/// from, one `Changed` of cause `Edit` with a new revision and the span of the one patch, `dirty`
/// by the bytes; undo gives the bytes and the ids before, redo the ones after. Nothing is
/// written to the file.
#[gpui::test]
fn the_moves_of_the_table_keep_the_line_ids(cx: &mut TestAppContext) {
    for row in rows() {
        let (scratch, documents, events, id, path) = opened("ws2b-move", row.before.as_bytes(), cx);
        let before = snapshot(&documents, id, cx);
        let old = ids(&before);
        let moved = match move_lines(
            &documents,
            id,
            before.revision,
            row.lines.clone(),
            row.by,
            cx,
        ) {
            Ok(moved) => moved,
            Err(error) => panic!("{}: refused {error:?}", row.name),
        };
        let expected: Vec<_> = row.from.iter().map(|&line| old[line]).collect();
        assert_eq!(moved.text.as_bytes(), row.after.as_bytes(), "{}", row.name);
        assert_eq!(ids(&moved), expected, "{}", row.name);
        let Some(change) = moved.last_change else {
            panic!("{}: no change", row.name);
        };
        assert_eq!(change.cause, ChangeCause::Edit, "{}", row.name);
        assert_eq!(
            (change.before, change.after),
            (before.revision, moved.revision),
            "{}",
            row.name
        );
        assert_ne!(moved.revision, before.revision, "{}", row.name);
        assert_eq!(change.span, span(row.span, row.span), "{}", row.name);
        assert_eq!(moved.dirty, row.before != row.after, "{}", row.name);
        let changes = changed(events.take(), id);
        assert_eq!(changes.len(), 1, "{}", row.name);
        assert!(Arc::ptr_eq(&changes[0], &moved), "{}", row.name);

        let undone = undo(&documents, id, cx);
        assert_eq!(
            undone.text.as_bytes(),
            row.before.as_bytes(),
            "{}",
            row.name
        );
        assert_eq!(ids(&undone), old, "{}", row.name);
        assert_eq!(
            undone.last_change.map(|change| change.cause),
            Some(ChangeCause::Undo),
            "{}",
            row.name
        );
        assert!(!undone.dirty, "{}", row.name);
        let redone = redo(&documents, id, cx);
        assert_eq!(redone.text.as_bytes(), row.after.as_bytes(), "{}", row.name);
        assert_eq!(ids(&redone), expected, "{}", row.name);
        assert_eq!(
            redone.last_change.map(|change| change.cause),
            Some(ChangeCause::Redo),
            "{}",
            row.name
        );
        assert_eq!(changed(events.take(), id).len(), 2, "{}", row.name);
        assert_eq!(read(&path), row.before.as_bytes(), "{}", row.name);
        scratch.finish();
    }
}

/// The same bytes made with `edit` and the one patch of `hbs_text.md` 4.8 item 5 (`0..3` to
/// `b\na`) give the same bytes and span, but the moved line loses its id there (4.3): only
/// `move_lines` keeps it.
#[gpui::test]
fn the_move_has_the_bytes_of_its_one_patch_and_keeps_the_ids(cx: &mut TestAppContext) {
    let (scratch, documents, events, moving, _) = opened("ws2b-move-patch", b"a\nb\nc\n", cx);
    let other = scratch.write(&[FILE_NAMES[0], "같은 글.hbt"], b"a\nb\nc\n");
    let patching = open(&documents, &events, &other, cx);
    let before_move = snapshot(&documents, moving, cx);
    let before_patch = snapshot(&documents, patching, cx);
    let (old_move, old_patch) = (ids(&before_move), ids(&before_patch));

    let moved = match move_lines(&documents, moving, before_move.revision, 1..2, -1, cx) {
        Ok(moved) => moved,
        Err(error) => panic!("refused {error:?}"),
    };
    let patched = edit(
        &documents,
        patching,
        &[(0, 3, "b\na")],
        EditMerge::NewStep,
        cx,
    );
    assert_eq!(moved.text.as_bytes(), patched.text.as_bytes());
    assert_eq!(
        moved.last_change.map(|change| change.span),
        patched.last_change.map(|change| change.span)
    );
    assert_eq!(ids(&moved), [old_move[1], old_move[0], old_move[2]]);
    let after_patch = ids(&patched);
    assert_eq!(after_patch[0], old_patch[0]);
    assert_eq!(after_patch[2], old_patch[2]);
    assert!(
        !old_patch.contains(&after_patch[1]),
        "the patched line has a new id"
    );
    scratch.finish();
}

/// A move is a history step of its own: it does not join the edit before it, and a
/// `WithPrevious` edit after it does not join it. Undo takes back one of them at a time.
#[gpui::test]
fn a_move_is_a_step_of_its_own(cx: &mut TestAppContext) {
    let (scratch, documents, events, id, _) = opened("ws2b-move-steps", b"a\nb\nc\n", cx);
    let typed = edit(&documents, id, &[(0, 0, "x")], EditMerge::NewStep, cx);
    let moved = match move_lines(&documents, id, typed.revision, 0..1, 1, cx) {
        Ok(moved) => moved,
        Err(error) => panic!("refused {error:?}"),
    };
    assert_eq!(moved.text.as_bytes(), b"b\nxa\nc\n");
    let joined = edit(&documents, id, &[(0, 0, "y")], EditMerge::WithPrevious, cx);
    assert_eq!(joined.text.as_bytes(), b"yb\nxa\nc\n");
    events.take();

    assert_eq!(undo(&documents, id, cx).text.as_bytes(), b"b\nxa\nc\n");
    let back = undo(&documents, id, cx);
    assert_eq!(back.text.as_bytes(), b"xa\nb\nc\n");
    assert_eq!(ids(&back), ids(&typed));
    assert_eq!(undo(&documents, id, cx).text.as_bytes(), b"a\nb\nc\n");
    scratch.finish();
}

/// The refusals, in order of the checks: a document that is not open, a base that is not the
/// current revision, lines the buffer refuses with the numbers as given. A refused call
/// changes nothing and emits nothing.
#[gpui::test]
fn refused_moves_change_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id, _) = opened("ws2b-move-refused", b"a\nb\n", cx);
    let other = scratch.write(&[FILE_NAMES[0], "닫을 문서.hbt"], b"a\nb\n");
    let closed = open(&documents, &events, &other, cx);
    let closed_base = snapshot(&documents, closed, cx).revision;
    let closing = documents.update(cx, |documents, cx| documents.close(closed, cx));
    assert_eq!(closing, Ok(()));
    let stale = snapshot(&documents, id, cx).revision;
    edit(&documents, id, &[(0, 0, "#")], EditMerge::NewStep, cx);
    events.take();
    let current = snapshot(&documents, id, cx);

    let refused = [
        (closed, closed_base, 0..1, 1, EditFailure::UnknownDocument),
        (
            id,
            stale,
            0..1,
            1,
            EditFailure::StaleBase {
                base: stale,
                current: current.revision,
            },
        ),
        (
            id,
            current.revision,
            0..1,
            -1,
            EditFailure::Text(EditError::InvalidLines {
                lines: 0..1,
                by: -1,
            }),
        ),
        (
            id,
            current.revision,
            1..2,
            1,
            EditFailure::Text(EditError::InvalidLines { lines: 1..2, by: 1 }),
        ),
        (
            id,
            current.revision,
            1..3,
            -1,
            EditFailure::Text(EditError::InvalidLines {
                lines: 1..3,
                by: -1,
            }),
        ),
        (
            id,
            current.revision,
            Range { start: 1, end: 0 },
            0,
            EditFailure::Text(EditError::InvalidLines {
                lines: Range { start: 1, end: 0 },
                by: 0,
            }),
        ),
    ];
    for (document, base, lines, by, expected) in refused {
        let answer = move_lines(&documents, document, base, lines.clone(), by, cx);
        assert_eq!(answer, Err(expected), "{lines:?} by {by}");
    }
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert!(Arc::ptr_eq(&current, &snapshot(&documents, id, cx)));
    scratch.finish();
}

/// A call that moves nothing (an empty range, a step of zero) answers the current snapshot,
/// the same `Arc`, and emits nothing.
#[gpui::test]
fn a_move_of_nothing_changes_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id, _) = opened("ws2b-move-nothing", b"a\nb\n", cx);
    let current = snapshot(&documents, id, cx);
    for (lines, by) in [(1..1, -1), (0..2, 0)] {
        match move_lines(&documents, id, current.revision, lines.clone(), by, cx) {
            Ok(answer) => assert!(Arc::ptr_eq(&answer, &current), "{lines:?} by {by}"),
            Err(error) => panic!("{lines:?} by {by}: {error:?}"),
        }
    }
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert!(Arc::ptr_eq(&current, &snapshot(&documents, id, cx)));
    scratch.finish();
}
