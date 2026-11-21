//! The case table of 10.8 row by row, its rows at and over the limit, I1 and I2, lines moved
//! in a buffer (10.7), and a comparison of the snapshots of a buffer with history on both
//! sides (10.6 number 11). The answers are copied from the table by hand.

use std::ops::Range;
use std::sync::Arc;

use hbs_text::fixtures::document_lf;
use hbs_text::{CompareError, LineLink, TextBuffer, compare_lines};

use super::Want::{Gone, Moved, Same};
use super::{Want, links, wanted, with_fresh_ids};
use crate::support::{ids, one_large_test_at_a_time, parsed, patch};

/// Rows T1 to T24 of 10.8, and T19 with its two texts the other way round (the reason column
/// of T19). Each row is the old text, the new text and the answer of the table.
#[test]
fn the_comparisons_of_the_contract_table() {
    let rows: [(&str, &str, &str, &[Want]); 25] = [
        ("T1", "a\nb\nc\n", "a\nb\nc\n", &[Same(1), Same(2), Same(3)]),
        (
            "T2",
            "a\nb\nc\n",
            "a\nx\nb\nc\n",
            &[Same(1), Moved(3), Moved(4)],
        ),
        ("T3", "a\nb\n", "a\nb\nc\n", &[Same(1), Same(2)]),
        ("T4", "a\nb\nc\n", "a\nc\n", &[Same(1), Gone, Moved(2)]),
        ("T5", "a\nb\nc\n", "a\nB\nc\n", &[Same(1), Gone, Same(3)]),
        ("T6", "a\nb\n", "a\nb \n", &[Same(1), Gone]),
        ("T7", "a\nb\nc\n", "c\na\nb\n", &[Moved(2), Moved(3), Gone]),
        ("T8", "a\nb\nc\n", "b\na\nc\n", &[Moved(2), Gone, Same(3)]),
        ("T9", "a\na\n", "a\n", &[Same(1), Gone]),
        ("T10", "a\n", "a\na\n", &[Same(1)]),
        ("T11", "x\na\n", "a\na\n", &[Gone, Same(2)]),
        ("T12", "p\na\n", "q\na\na\n", &[Gone, Moved(3)]),
        (
            "T13",
            "b\nc\na\n",
            "y\nz\na\nb\nc\n",
            &[Moved(4), Moved(5), Gone],
        ),
        (
            "T14",
            "h\nx\na\ny\nt\n",
            "h\na\na\nz\nt\n",
            &[Same(1), Gone, Same(3), Gone, Same(5)],
        ),
        (
            "T15",
            "h\nx\na\ny\nt\n",
            "h\na\nz\na\nw\nt\n",
            &[Same(1), Gone, Moved(2), Gone, Moved(6)],
        ),
        ("T16", "a\nb\n", "", &[Gone, Gone]),
        ("T17", "a\r\nb\r\n", "a\nb\n", &[Same(1), Same(2)]),
        ("T18", "a\nb", "a\nb\n", &[Same(1), Same(2)]),
        ("T19", "\u{feff}a\nb\n", "a\nb\n", &[Same(1), Same(2)]),
        (
            "T19, the other way",
            "a\nb\n",
            "\u{feff}a\nb\n",
            &[Same(1), Same(2)],
        ),
        ("T20", "\n", "\u{feff}", &[Same(1)]),
        ("T21", "a\r\r\n", "a\r\n", &[Gone]),
        ("T22", "\u{feff}a\n", "x\n\u{feff}a\n", &[Gone]),
        ("T23", "", "a\n", &[]),
        ("T24", "", "", &[]),
    ];
    for (name, old, new, answers) in rows {
        let (old, new) = (parsed(old.as_bytes()), parsed(new.as_bytes()));
        assert_eq!(
            compare_lines(&old, &new),
            Ok(wanted(&new, answers)),
            "{name}: {:?} against {:?}",
            old.as_str(),
            new.as_str()
        );
    }
}

/// `count` lines, each holding `content`.
fn repeated(content: &str, count: usize) -> String {
    format!("{content}\n").repeat(count)
}

/// Rows T25, T28 and T30 of 10.8: a middle of exactly `COMPARE_CELLS` cells, the same with
/// a line before and after it that are not counted, and a large text with no middle. Each is
/// answered line by line.
#[test]
fn the_limit_rows_that_are_answered_line_by_line() {
    let _large = one_large_test_at_a_time();

    let old = parsed(repeated("a", 2048).as_bytes());
    let new = parsed(repeated("b", 2048).as_bytes());
    assert_eq!(
        compare_lines(&old, &new),
        Ok(vec![LineLink::Gone; 2048]),
        "T25"
    );

    let old = parsed(format!("h\n{}t\n", repeated("a", 2048)).as_bytes());
    let new = parsed(format!("h\n{}t\n", repeated("b", 2048)).as_bytes());
    let mut answers = vec![Same(1)];
    answers.extend([Gone].repeat(2048));
    answers.push(Same(2050));
    assert_eq!(compare_lines(&old, &new), Ok(wanted(&new, &answers)), "T28");

    let old = parsed(repeated("a", 5000).as_bytes());
    let new = parsed(repeated("a", 5000).as_bytes());
    let answers: Vec<Want> = (1..=5000).map(Same).collect();
    assert_eq!(compare_lines(&old, &new), Ok(wanted(&new, &answers)), "T30");
}

/// Rows T26, T27, T29 and T31 of 10.8: the answer is the over-limit value alone, with the two
/// counts of the middle, also when lines at the start and the end are the same.
#[test]
fn the_limit_rows_that_are_over_the_limit() {
    let over = |old_lines, new_lines| {
        Err(CompareError::OverLimit {
            old_lines,
            new_lines,
        })
    };
    let rows = [
        (
            "T26",
            repeated("a", 2049),
            repeated("b", 2048),
            over(2049, 2048),
        ),
        (
            "T27",
            repeated("a", 2048),
            repeated("b", 2049),
            over(2048, 2049),
        ),
        (
            "T29",
            format!("h\n{}t\n", repeated("a", 2049)),
            format!("h\n{}t\n", repeated("b", 2048)),
            over(2049, 2048),
        ),
        (
            "T31",
            format!("x\n{}y\n", repeated("a", 4998)),
            format!("z\n{}w\n", repeated("a", 4998)),
            over(5000, 5000),
        ),
    ];
    for (name, old, new, answer) in rows {
        let (old, new) = (parsed(old.as_bytes()), parsed(new.as_bytes()));
        assert_eq!(compare_lines(&old, &new), answer, "{name}");
    }
}

/// I1 of 10.8: the same bytes from another buffer have other ids. The answer is that of T1,
/// with the ids of the new text, whichever of the two is the old one.
#[test]
fn the_same_bytes_with_other_ids_link_to_the_ids_of_the_new_text() {
    let text = "a\nb\nc\n";
    let (built, fresh) = (document_lf(text), with_fresh_ids(text));
    assert!(ids(&fresh).iter().all(|id| !ids(&built).contains(id)));
    for (old, new) in [(&built, &fresh), (&fresh, &built)] {
        assert_eq!(
            compare_lines(old, new),
            Ok(wanted(new, &[Same(1), Same(2), Same(3)]))
        );
    }
}

/// I2 of 10.8: the line edited inside keeps the id of `b` (4.3 number 2), but its content
/// differs, so the comparison does not link it.
#[test]
fn a_line_edited_inside_keeps_its_id_and_is_gone() {
    let mut buffer = TextBuffer::new(document_lf("a\nb\nc\n"));
    let old = buffer.snapshot();
    assert!(
        buffer
            .apply(&[patch(2, 3, "x")])
            .is_ok_and(|done| done.changed)
    );
    let new = buffer.snapshot();
    assert_eq!(new.as_str(), "a\nx\nc\n");
    assert_eq!(new.lines()[1].id, old.lines()[1].id);
    assert_eq!(
        compare_lines(&old, &new),
        Ok(wanted(&new, &[Same(1), Gone, Same(3)]))
    );
}

/// The last sentence of I2 and the `move_lines` of T7 and T8: in a buffer every moved line
/// keeps its id (4.8 number 6), and the answer is still that of the two texts. In T7 the
/// moved `c` is gone although its id is on new line 1; in T8 the `b` that was passed over is
/// gone although its id is on new line 1.
#[test]
fn lines_moved_in_a_buffer_are_linked_by_content_and_not_by_id() {
    // The move, the text after it, the old line whose id each new line has, the answer.
    type Row = (Range<usize>, isize, &'static str, [usize; 3], [Want; 3]);
    let rows: [Row; 2] = [
        (2..3, -2, "c\na\nb\n", [2, 0, 1], [Moved(2), Moved(3), Gone]),
        (0..1, 1, "b\na\nc\n", [1, 0, 2], [Moved(2), Gone, Same(3)]),
    ];
    for (lines, by, after, from, answers) in rows {
        let mut buffer = TextBuffer::new(document_lf("a\nb\nc\n"));
        let old = buffer.snapshot();
        assert!(
            buffer
                .move_lines(lines.clone(), by)
                .is_ok_and(|done| done.changed)
        );
        let new = buffer.snapshot();
        assert_eq!(new.as_str(), after);
        let kept: Vec<_> = from.iter().map(|&at| old.lines()[at].id).collect();
        assert_eq!(ids(&new), kept, "{lines:?} by {by}");
        assert_eq!(
            compare_lines(&old, &new),
            Ok(wanted(&new, &answers)),
            "{lines:?} by {by}"
        );
    }
}

/// 10.6 number 11: comparing two snapshots of a buffer with a step on each side of its
/// history leaves both texts, the buffer's snapshot, revision, undo steps and redo steps as
/// they were, and adds no step. The buffer still shares the snapshot it gave out.
#[test]
fn a_comparison_changes_neither_text_nor_the_buffer() {
    let mut buffer = TextBuffer::new(document_lf("a\nb\nc\n"));
    assert!(
        buffer
            .apply(&[patch(0, 0, "x\n")])
            .is_ok_and(|done| done.changed)
    );
    let old = buffer.snapshot();
    assert!(
        buffer
            .apply(&[patch(2, 4, "")])
            .is_ok_and(|done| done.changed)
    );
    assert!(
        buffer
            .apply(&[patch(0, 0, "y\n")])
            .is_ok_and(|done| done.changed)
    );
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert!(buffer.can_undo() && buffer.can_redo());
    let new = buffer.snapshot();
    assert_eq!(new.as_str(), "x\nb\nc\n");
    let (old_before, new_before, buffer_before) = ((*old).clone(), (*new).clone(), buffer.clone());

    assert_eq!(
        compare_lines(&old, &new),
        Ok(wanted(&new, &[Same(1), Gone, Moved(2), Moved(3)]))
    );
    assert_eq!(links(&old, &new), links(&old, &new));

    assert_eq!(*old, old_before);
    assert_eq!(*new, new_before);
    assert_eq!(buffer, buffer_before);
    assert_eq!(buffer.revision(), buffer_before.revision());
    assert!(buffer.can_undo() && buffer.can_redo());
    assert!(Arc::ptr_eq(&buffer.snapshot(), &new));
    let (mut walked, mut walked_before) = (buffer.clone(), buffer_before);
    for _ in 0..2 {
        assert!(walked.undo().is_ok_and(|done| done.changed));
        assert!(walked_before.undo().is_ok_and(|done| done.changed));
        assert_eq!(walked.snapshot(), walked_before.snapshot());
    }
    assert!(!walked.can_undo());
}
