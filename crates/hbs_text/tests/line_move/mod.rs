//! `TextBuffer::move_lines` (4.8): the table of the description document row by row, the
//! calls that move nothing and the refused ones, the contents that read differently after a
//! move, one move in the history, and property tests that read a move from the rules: the new
//! order of number 3, the bytes of number 4, the one patch of number 5, the lines and ids of
//! number 6 and the one line that goes of number 7. Moves among the other calls of the history
//! follow the model of the `history` module.

use std::ops::Range;
use std::sync::Arc;

use hbs_text::{EditError, EditOutcome, LineEnding, Patch, Revision, TextBuffer, TextDocument};
use proptest::prelude::*;

use crate::support::{Kept, expected_shape, kept, parsed, patch, range, shape, text, valid_call};

const A: Kept = Kept::Old(0);
const B: Kept = Kept::Old(1);
const C: Kept = Kept::Old(2);

/// A buffer at the document of `text` with a step on each side of its history: the text was
/// written into an empty buffer, and a step after that was undone.
fn with_history(text: &str) -> TextBuffer {
    let mut buffer = TextBuffer::new(parsed(b""));
    assert!(
        buffer
            .apply(&[patch(0, 0, text)])
            .is_ok_and(|done| done.changed)
    );
    let end = text.len();
    assert!(
        buffer
            .apply(&[patch(end, end, "x")])
            .is_ok_and(|done| done.changed)
    );
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert_eq!(buffer.snapshot().as_str(), text);
    assert!(buffer.can_undo() && buffer.can_redo());
    buffer
}

/// Moves once in a new buffer of `text` and gives the documents before and after.
fn moved(text: &str, lines: Range<usize>, by: isize) -> (TextDocument, Arc<TextDocument>) {
    let before = parsed(text.as_bytes());
    let mut buffer = TextBuffer::new(before.clone());
    let outcome = buffer.move_lines(lines.clone(), by);
    assert!(
        outcome.as_ref().is_ok_and(|done| done.changed),
        "{lines:?} by {by} on {text:?}: {outcome:?}"
    );
    (before, buffer.snapshot())
}

/// What a row of the table of 4.8 expects.
enum Row {
    /// The text after, and for each of its lines the line before whose id it has.
    Moved(&'static str, &'static [Kept]),
    /// The call moves nothing (number 2).
    Nothing,
    /// The call is refused (number 1).
    Refused,
}

/// The table of 4.8, row by row, each on a buffer with a step on both sides of its history.
/// A moved row raises the revision, clears redo, adds one undo step after the step that was
/// there, and undo and redo go to the snapshots before and after with their ids. A row that
/// moves nothing or is refused leaves the whole buffer as it was.
#[test]
fn the_moves_of_the_contract_table() {
    let rows: [(&str, Range<usize>, isize, Row); 19] = [
        ("a\nb\nc\n", 1..2, -1, Row::Moved("b\na\nc\n", &[B, A, C])),
        ("a\nb\nc\n", 0..1, 1, Row::Moved("b\na\nc\n", &[B, A, C])),
        ("a\nb\nc\n", 1..3, -1, Row::Moved("b\nc\na\n", &[B, C, A])),
        ("a\nb\nc\n", 0..1, 2, Row::Moved("b\nc\na\n", &[B, C, A])),
        ("a\nb\nc", 1..2, 1, Row::Moved("a\nc\nb", &[A, C, B])),
        ("a\r\nb\nc", 0..2, 1, Row::Moved("c\r\na\nb", &[C, A, B])),
        (
            "a\r\nb\nc\n",
            1..2,
            -1,
            Row::Moved("b\r\na\nc\n", &[B, A, C]),
        ),
        (
            "\u{feff}a\nb\n",
            1..2,
            -1,
            Row::Moved("\u{feff}b\na\n", &[B, A]),
        ),
        ("a\na\n", 0..1, 1, Row::Moved("a\na\n", &[B, A])),
        ("a\n\nc", 2..3, -1, Row::Moved("a\nc\n", &[A, C])),
        ("a\n\nc", 1..2, 1, Row::Moved("a\nc\n", &[A, C])),
        ("a\nb\r", 1..2, -1, Row::Moved("b\r\na", &[B, A])),
        (
            "a\n\u{feff}b\n",
            1..2,
            -1,
            Row::Moved("\u{feff}b\na\n", &[B, A]),
        ),
        ("a\nb\n", 0..2, 0, Row::Nothing),
        ("a\nb\n", 1..1, -1, Row::Nothing),
        ("a\nb\n", 0..1, -1, Row::Refused),
        ("a\nb\n", 1..2, 1, Row::Refused),
        ("a\nb\n", 1..3, -1, Row::Refused),
        // Reversed: written as a struct, as the range syntax for it is refused by clippy.
        ("a\nb\n", Range { start: 1, end: 0 }, 0, Row::Refused),
    ];
    for (text, lines, by, row) in rows {
        let call = format!("{lines:?} by {by} on {text:?}");
        let mut buffer = with_history(text);
        let before = buffer.clone();
        let old = buffer.snapshot();
        let outcome = buffer.move_lines(lines.clone(), by);
        match row {
            Row::Moved(after, from) => {
                assert!(
                    outcome.as_ref().is_ok_and(|done| done.changed),
                    "{call}: {outcome:?}"
                );
                assert!(buffer.revision() > before.revision(), "{call}");
                assert_eq!(
                    outcome.map(|done| done.revision),
                    Ok(buffer.revision()),
                    "{call}"
                );
                let new = buffer.snapshot();
                assert_eq!(new.as_str(), after, "{call}");
                assert_eq!(kept(&old, &new), from, "{call}");
                assert_eq!(shape(&new), expected_shape(new.as_bytes()), "{call}");
                assert_eq!(new.bom(), parsed(new.as_bytes()).bom(), "{call}");
                assert!(!buffer.can_redo(), "{call}");
                assert!(buffer.undo().is_ok_and(|done| done.changed), "{call}");
                assert_eq!(buffer.snapshot(), old, "{call}");
                assert!(buffer.redo().is_ok_and(|done| done.changed), "{call}");
                assert_eq!(buffer.snapshot(), new, "{call}");
                assert!(buffer.undo().is_ok_and(|done| done.changed), "{call}");
                assert!(buffer.undo().is_ok_and(|done| done.changed), "{call}");
                assert_eq!(buffer.snapshot().as_str(), "", "{call}");
            }
            Row::Nothing => {
                assert_eq!(
                    outcome,
                    Ok(EditOutcome {
                        changed: false,
                        revision: before.revision()
                    }),
                    "{call}"
                );
                assert_eq!(buffer, before, "{call}");
                assert!(Arc::ptr_eq(&buffer.snapshot(), &old), "{call}");
            }
            Row::Refused => {
                assert_eq!(
                    outcome,
                    Err(EditError::InvalidLines {
                        lines: lines.clone(),
                        by
                    }),
                    "{call}"
                );
                assert_eq!(buffer, before, "{call}");
                assert!(Arc::ptr_eq(&buffer.snapshot(), &old), "{call}");
            }
        }
    }
}

/// 4.8 number 1: the range itself must lie in the snapshot, and so must the range it moves
/// to, for an empty range and for `by` zero too; the error carries the arguments as given,
/// also where shifting them would overflow. A refused call changes nothing.
#[test]
fn a_call_outside_the_lines_is_refused_with_its_arguments_and_changes_nothing() {
    let mut buffer = with_history("a\nb\r\nc");
    let before = buffer.clone();
    let snapshot = buffer.snapshot();
    let calls: [(Range<usize>, isize); 16] = [
        (0..1, -1),
        (2..3, 1),
        (0..3, 1),
        (0..3, -1),
        (1..4, -1),
        (4..4, -1),
        (4..4, 0),
        (0..0, -1),
        (3..3, 1),
        (Range { start: 2, end: 1 }, 0),
        (Range { start: 2, end: 1 }, -1),
        (0..1, isize::MAX),
        (2..3, isize::MIN),
        (0..usize::MAX, 0),
        (usize::MAX..usize::MAX, isize::MIN),
        (1..2, -2),
    ];
    for (lines, by) in calls {
        assert_eq!(
            buffer.move_lines(lines.clone(), by),
            Err(EditError::InvalidLines {
                lines: lines.clone(),
                by
            }),
            "lines {lines:?} by {by}"
        );
        assert_eq!(buffer, before, "lines {lines:?} by {by}");
        assert!(Arc::ptr_eq(&buffer.snapshot(), &snapshot));
    }
}

/// 4.8 number 2: an empty range or `by` zero moves nothing: no revision, no step, redo stays.
/// In an empty document the only call allowed is the empty range at 0 with `by` zero.
#[test]
fn a_call_that_moves_nothing_changes_nothing_and_keeps_redo() {
    let mut buffer = with_history("a\nb\r\nc");
    let before = buffer.clone();
    let snapshot = buffer.snapshot();
    let unchanged = Ok(EditOutcome {
        changed: false,
        revision: before.revision(),
    });
    let calls: [(Range<usize>, isize); 8] = [
        (0..3, 0),
        (1..2, 0),
        (0..0, 0),
        (3..3, 0),
        (0..0, 3),
        (3..3, -3),
        (2..2, -1),
        (1..1, 1),
    ];
    for (lines, by) in calls {
        assert_eq!(
            buffer.move_lines(lines.clone(), by),
            unchanged,
            "lines {lines:?} by {by}"
        );
        assert_eq!(buffer, before, "lines {lines:?} by {by}");
        assert!(Arc::ptr_eq(&buffer.snapshot(), &snapshot));
    }
    assert!(buffer.can_redo());

    let mut empty = TextBuffer::new(parsed(b""));
    let start = empty.revision();
    assert_eq!(
        empty.move_lines(0..0, 0),
        Ok(EditOutcome {
            changed: false,
            revision: start
        })
    );
    assert_eq!(
        empty.move_lines(0..0, 1),
        Err(EditError::InvalidLines { lines: 0..0, by: 1 })
    );
    assert_eq!(empty.revision(), start);
}

/// 4.8 number 8, the two rows of the table: (a) the lone carriage return that ended the last
/// line meets the line feed of its new place and the two are one CRLF; (b) U+FEFF at the start
/// of a content that goes to the first place of a document without byte order mark is the
/// byte order mark. The lines are those of the new bytes and keep the ids of number 6.
#[test]
fn a_moved_content_reads_differently_where_it_meets_a_line_feed_or_the_start() {
    let (old, new) = moved("a\nb\r", 1..2, -1);
    assert_eq!(kept(&old, &new), [B, A]);
    let line = &new.lines()[0];
    assert_eq!(new.text(line.content), Some("b"));
    assert_eq!(line.ending, LineEnding::CrLf);
    assert_eq!(new.lines()[1].ending, LineEnding::None);

    let (old, new) = moved("a\n\u{feff}b\n", 1..2, -1);
    assert_eq!(old.bom(), None);
    assert_eq!(new.bom(), Some(range(0, 3)));
    assert_eq!(kept(&old, &new), [B, A]);
    let line = &new.lines()[0];
    assert_eq!((line.range, line.content), (range(0, 5), range(3, 4)));
    assert_eq!(new.text(line.content), Some("b"));
}

/// The bytes of 4.8 number 4 and the lines of number 6 in the second place number 8 (a) names,
/// with its example: the content of a line ended by CRLF can end with a lone carriage return
/// (`a\r\r\n`), and where it goes to a place whose ending is a line feed, the two are one CRLF.
#[test]
fn a_content_from_a_crlf_line_that_ends_with_a_lone_carriage_return_also_meets_a_line_feed() {
    let (old, new) = moved("a\r\r\nb\n", 0..1, 1);
    assert_eq!(old.text(old.lines()[0].content), Some("a\r"));
    assert_eq!(new.as_bytes(), b"b\r\na\r\n");
    assert_eq!(kept(&old, &new), [B, A]);
    let line = &new.lines()[1];
    assert_eq!(new.text(line.content), Some("a"));
    assert_eq!(line.ending, LineEnding::CrLf);
    assert_eq!(shape(&new), expected_shape(new.as_bytes()));
}

/// 4.8 number 9 with 4.4 and 4.7: a move is a new step, never joined to the one before; it
/// raises the revision and clears redo; the next `apply_merged` joins the step the move made,
/// so one undo takes back both, with the ids of the snapshot before the move.
#[test]
fn a_move_is_one_new_step_that_a_merged_edit_can_join() {
    let original = parsed(b"a\nb\nc\n");
    let mut buffer = TextBuffer::new(original.clone());
    assert!(
        buffer
            .apply(&[patch(0, 1, "x")])
            .is_ok_and(|done| done.changed)
    );
    let edited = buffer.snapshot();
    assert!(
        buffer
            .apply(&[patch(2, 3, "y")])
            .is_ok_and(|done| done.changed)
    );
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    let revision = buffer.revision();
    assert!(buffer.move_lines(1..3, -1).is_ok_and(|done| done.changed));
    assert!(buffer.revision() > revision);
    assert!(!buffer.can_redo());
    assert_eq!(buffer.snapshot().as_bytes(), b"b\nc\nx\n");
    assert!(
        buffer
            .apply_merged(&[patch(0, 1, "z")])
            .is_ok_and(|done| done.changed)
    );
    let joined = buffer.snapshot();
    assert_eq!(joined.as_bytes(), b"z\nc\nx\n");
    assert_eq!(kept(&edited, &joined), [B, C, A]);
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert_eq!(buffer.snapshot(), edited);
    assert!(buffer.redo().is_ok_and(|done| done.changed));
    assert_eq!(buffer.snapshot(), joined);
    // The step before the move is still there, and a move after a move is a step of its own.
    assert!(buffer.move_lines(0..1, 2).is_ok_and(|done| done.changed));
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert_eq!(buffer.snapshot(), joined);
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert_eq!(*buffer.snapshot(), original);
    assert!(!buffer.can_undo());
}

/// The new order of 4.8 number 3, read as written: the moved lines are taken out as one piece
/// and put back `by` places from where they were; the other lines keep their order. Item `i`
/// is the line before that goes to place `i`.
fn expected_order(count: usize, lines: Range<usize>, by: isize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    let piece: Vec<usize> = order.drain(lines.clone()).collect();
    let to = (lines.start as isize + by) as usize;
    order.splice(to..to, piece);
    order
}

fn content(document: &TextDocument, at: usize) -> &str {
    let line = &document.lines()[at];
    &document.as_str()[line.content.start..line.content.end]
}

fn ending(document: &TextDocument, at: usize) -> &str {
    let line = &document.lines()[at];
    &document.as_str()[line.content.end..line.range.end]
}

/// The bytes of 4.8 number 4: the byte order mark, if any, then for each place the content of
/// the line that goes there and the line ending of the place.
fn expected_text(before: &TextDocument, order: &[usize]) -> String {
    let mut text = String::from(if before.bom().is_some() {
        "\u{feff}"
    } else {
        ""
    });
    for (at, &from) in order.iter().enumerate() {
        text.push_str(content(before, from));
        text.push_str(ending(before, at));
    }
    text
}

/// The one patch of 4.8 number 5 for the places `top..=bottom`: from the start of the content
/// of the top line to the end of the content of the bottom line, the contents in their new
/// order with the endings of the places between them.
fn one_patch(before: &TextDocument, order: &[usize], top: usize, bottom: usize) -> Patch {
    let lines = before.lines();
    let mut text = String::new();
    for (at, &from) in (top..).zip(&order[top..=bottom]) {
        // Between places `at - 1` and `at`: the ending of the line before at place `at - 1`.
        if at > top {
            text.push_str(ending(before, at - 1));
        }
        text.push_str(content(before, from));
    }
    Patch {
        range: range(lines[top].content.start, lines[bottom].content.end),
        text,
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// 4.8 numbers 2 to 7 and 9 for any valid call on any text: bytes, lines, byte order mark
    /// and ids read from the rules, the single patch of number 5, and undo and redo.
    #[test]
    fn a_move_gives_the_bytes_lines_and_ids_of_the_rules(
        source in text(24), a in any::<usize>(), b in any::<usize>(), c in any::<usize>()
    ) {
        let before = parsed(source.as_bytes());
        let count = before.lines().len();
        let (lines, by) = valid_call(count, a, b, c);
        let mut buffer = TextBuffer::new(before.clone());
        let start: Revision = buffer.revision();
        let outcome = buffer.move_lines(lines.clone(), by);
        let after = buffer.snapshot();
        if lines.is_empty() || by == 0 {
            prop_assert_eq!(outcome, Ok(EditOutcome { changed: false, revision: start }));
            prop_assert_eq!(&*after, &before);
            prop_assert!(!buffer.can_undo());
            return Ok(());
        }
        prop_assert!(outcome.is_ok_and(|done| done.changed));
        prop_assert!(buffer.revision() > start);

        let order = expected_order(count, lines.clone(), by);
        let expected = expected_text(&before, &order);
        prop_assert_eq!(after.as_str(), expected.as_str());
        prop_assert_eq!(after.as_bytes().len(), before.as_bytes().len());

        let to = (lines.start as isize + by) as usize;
        let top = lines.start.min(to);
        let bottom = lines.end.max(to + lines.len()) - 1;
        let edit = one_patch(&before, &order, top, bottom);
        let (from, until) = (edit.range.start, edit.range.end);
        prop_assert_eq!(&after.as_bytes()[..from], &before.as_bytes()[..from]);
        prop_assert_eq!(&after.as_bytes()[until..], &before.as_bytes()[until..]);
        let mut patched = TextBuffer::new(before.clone());
        prop_assert!(patched.apply(&[edit]).is_ok());
        let one = patched.snapshot();
        prop_assert_eq!(one.as_bytes(), after.as_bytes());

        prop_assert_eq!(shape(&after), expected_shape(after.as_bytes()));
        prop_assert_eq!(after.bom(), parsed(after.as_bytes()).bom());
        let mut ids: Vec<Kept> = order.iter().map(|&at| Kept::Old(at)).collect();
        let last = count - 1;
        let goes = before.lines()[last].ending == LineEnding::None
            && content(&before, order[last]).is_empty();
        if goes {
            ids.pop();
        }
        prop_assert_eq!(after.lines().len(), ids.len());
        prop_assert_eq!(kept(&before, &after), ids);

        prop_assert!(buffer.undo().is_ok_and(|done| done.changed));
        prop_assert_eq!(&*buffer.snapshot(), &before);
        prop_assert!(buffer.redo().is_ok_and(|done| done.changed));
        prop_assert_eq!(&buffer.snapshot(), &after);
    }

    /// 4.8 number 1 against an independent reading of the bounds: a call is refused exactly
    /// when its range or the range it moves to leaves `0..=n`, with the arguments as given,
    /// and a refused call changes nothing.
    #[test]
    fn a_call_is_refused_exactly_when_it_leaves_the_lines(
        source in text(12), start in 0usize..14, end in 0usize..14, by in -14isize..14
    ) {
        let before = parsed(source.as_bytes());
        let n = before.lines().len() as i128;
        let (s, e, shift) = (start as i128, end as i128, by as i128);
        let fits = s <= e && e <= n && 0 <= s + shift && e + shift <= n;
        let mut buffer = TextBuffer::new(before.clone());
        let lines = Range { start, end };
        let outcome = buffer.move_lines(lines.clone(), by);
        if fits {
            let moves = start < end && by != 0;
            prop_assert!(outcome.is_ok_and(|done| done.changed == moves));
        } else {
            prop_assert_eq!(outcome, Err(EditError::InvalidLines { lines, by }));
            prop_assert_eq!(&*buffer.snapshot(), &before);
            prop_assert!(!buffer.can_undo());
        }
    }
}
