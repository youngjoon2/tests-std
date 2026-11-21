//! `TextBuffer::apply`: patches (4.2) and line ids (4.3). The id rules are also read here
//! independently, for one patch at a time, from the lines of the document before and the
//! bytes after (`expected_kept`); a call with several patches is compared with single-patch
//! calls from the back of the document, or, when its result keeps the bytes, with the
//! document before it (the second exception of 4.3 number 8).

use std::collections::HashSet;
use std::sync::Arc;

use hbs_text::{EditError, EditOutcome, LineId, Patch, TextBuffer, TextDocument};
use proptest::prelude::*;

use crate::support::{
    Kept, expected_shape, ids, kept, parsed, patch, range, range_in, shape, text,
};

const A: Kept = Kept::Old(0);
const B: Kept = Kept::Old(1);
const C: Kept = Kept::Old(2);
const NEW: Kept = Kept::New;

/// Applies one call to a new buffer of `before` and gives the document after it.
fn edited(before: &[u8], patches: &[Patch]) -> (TextDocument, TextDocument) {
    let document = parsed(before);
    let mut buffer = TextBuffer::new(document.clone());
    let outcome = buffer.apply(patches);
    assert!(
        outcome.as_ref().is_ok_and(|outcome| outcome.changed),
        "{patches:?} on {before:?}: {outcome:?}"
    );
    (document, (*buffer.snapshot()).clone())
}

/// The table of 4.3, row by row.
#[test]
fn the_ids_of_the_contract_table() {
    let rows: [(&str, Patch, &str, &[Kept]); 13] = [
        ("a\nb\nc\n", patch(2, 3, "x"), "a\nx\nc\n", &[A, B, C]),
        (
            "a\nb\nc\n",
            patch(2, 3, "x\ny"),
            "a\nx\ny\nc\n",
            &[A, B, NEW, C],
        ),
        ("a\nb\nc\n", patch(1, 2, ""), "ab\nc\n", &[A, C]),
        ("a\nb\nc\n", patch(2, 4, ""), "a\nc\n", &[A, C]),
        ("a\nb\nc\n", patch(1, 3, ""), "a\nc\n", &[A, C]),
        (
            "a\nb\nc\n",
            patch(2, 4, "x\ny\n"),
            "a\nx\ny\nc\n",
            &[A, B, NEW, C],
        ),
        ("a\nb\nc\n", patch(0, 6, "z\n"), "z\n", &[A]),
        (
            "a\nb\nc\n",
            patch(2, 2, "x\n"),
            "a\nx\nb\nc\n",
            &[A, NEW, B, C],
        ),
        ("a\nb\nc\n", patch(2, 2, "x"), "a\nxb\nc\n", &[A, B, C]),
        (
            "a\nb\nc\n",
            patch(2, 2, "x\ny"),
            "a\nx\nyb\nc\n",
            &[A, NEW, B, C],
        ),
        (
            "a\nb\nc\n",
            patch(6, 6, "d\n"),
            "a\nb\nc\nd\n",
            &[A, B, C, NEW],
        ),
        ("a\nb", patch(3, 3, "c"), "a\nbc", &[A, B]),
        ("a\nb", patch(3, 3, "\nc"), "a\nb\nc", &[A, B, NEW]),
    ];
    for (before, edit, after, expected) in rows {
        let (old, new) = edited(before.as_bytes(), std::slice::from_ref(&edit));
        assert_eq!(new.as_str(), after, "{edit:?} on {before:?}");
        assert_eq!(kept(&old, &new), expected, "{edit:?} on {before:?}");
    }
}

#[test]
fn a_line_joined_across_a_crlf_or_a_lone_carriage_return_is_touched() {
    // Removing the LF of a CRLF leaves the CR as content; line 2 joins line 1.
    let (old, new) = edited(b"a\r\nb\nc\n", &[patch(2, 3, "")]);
    assert_eq!(new.as_bytes(), b"a\rb\nc\n");
    assert_eq!(kept(&old, &new), [A, C]);
    // The new text ends with a CR, and the next line is a lone LF: it closes line 1 as CRLF.
    let (old, new) = edited(b"a\n\nb", &[patch(1, 2, "\r")]);
    assert_eq!(new.as_bytes(), b"a\r\nb");
    assert_eq!(kept(&old, &new), [A, C]);
}

#[test]
fn ranges_refer_to_the_snapshot_before_the_call() {
    let (_, new) = edited(b"a\nb\nc\n", &[patch(0, 1, "xx"), patch(4, 5, "y")]);
    assert_eq!(new.as_bytes(), b"xx\nb\ny\n");
    // The given order does not matter.
    let (_, new) = edited(b"a\nb\nc\n", &[patch(4, 5, "y"), patch(0, 1, "xx")]);
    assert_eq!(new.as_bytes(), b"xx\nb\ny\n");
}

#[test]
fn insertions_at_one_position_keep_their_order_and_precede_a_replacement_there() {
    let (_, new) = edited(
        b"abc",
        &[patch(1, 2, "R"), patch(1, 1, "1"), patch(1, 1, "2")],
    );
    assert_eq!(new.as_bytes(), b"a12Rc");
    // Touching ranges do not overlap.
    let (_, new) = edited(
        b"abc",
        &[patch(1, 2, "y"), patch(0, 1, "x"), patch(2, 2, "z")],
    );
    assert_eq!(new.as_bytes(), b"xyzc");
}

#[test]
fn an_invalid_range_is_refused_with_that_range() {
    // `a`, U+C804 at 1..4, LF at 4.
    let document = parsed("a전\n".as_bytes());
    let cases = [
        range(3, 1),
        range(0, 6),
        range(6, 6),
        range(2, 4),
        range(1, 3),
    ];
    for bad in cases {
        let mut buffer = TextBuffer::new(document.clone());
        let call = [Patch {
            range: bad,
            text: String::new(),
        }];
        assert_eq!(buffer.apply(&call), Err(EditError::InvalidRange(bad)));
        assert_eq!(
            buffer.apply_merged(&call),
            Err(EditError::InvalidRange(bad))
        );
    }
    // Next to a valid patch that it does not overlap.
    let mut buffer = TextBuffer::new(document);
    let call = [patch(4, 5, "x"), patch(1, 3, "")];
    assert_eq!(
        buffer.apply(&call),
        Err(EditError::InvalidRange(range(1, 3)))
    );
}

#[test]
fn overlapping_patches_are_refused_with_the_pair_in_document_order() {
    let document = parsed(b"abcdef\n");
    let cases = [
        // Given in reverse order: `first` is still the one that does not start later.
        (
            vec![patch(3, 5, "x"), patch(1, 4, "y")],
            range(1, 4),
            range(3, 5),
        ),
        // An insertion strictly inside a replaced range.
        (
            vec![patch(0, 3, "x"), patch(1, 1, "y")],
            range(0, 3),
            range(1, 1),
        ),
        // The same range twice.
        (
            vec![patch(2, 3, "x"), patch(2, 3, "y")],
            range(2, 3),
            range(2, 3),
        ),
        // One overlapping pair among three patches.
        (
            vec![patch(6, 7, "z"), patch(0, 2, "x"), patch(1, 3, "y")],
            range(0, 2),
            range(1, 3),
        ),
    ];
    for (call, first, second) in cases {
        let mut buffer = TextBuffer::new(document.clone());
        assert_eq!(
            buffer.apply(&call),
            Err(EditError::Overlap { first, second }),
            "{call:?}"
        );
    }
}

/// A refused call leaves snapshot, revision and both sides of the history as they were.
#[test]
fn a_refused_call_changes_nothing() {
    let mut buffer = TextBuffer::new(parsed(b"a\nb\n"));
    assert!(buffer.apply(&[patch(0, 1, "x")]).is_ok());
    assert!(buffer.apply(&[patch(2, 3, "y")]).is_ok());
    assert!(buffer.undo().is_ok());
    let before = buffer.clone();
    let snapshot = buffer.snapshot();
    let calls = [
        vec![patch(0, 1, "z"), patch(5, 9, "")],
        vec![patch(0, 2, "z"), patch(1, 3, "")],
    ];
    for call in calls {
        assert!(buffer.apply(&call).is_err());
        assert!(buffer.apply_merged(&call).is_err());
        assert_eq!(buffer, before);
        assert!(Arc::ptr_eq(&buffer.snapshot(), &snapshot));
        assert!(buffer.can_undo());
        assert!(buffer.can_redo());
    }
}

/// 4.2 number 5: an empty list or the same text is no change: no revision, no history step,
/// and redo stays.
#[test]
fn a_call_that_keeps_the_bytes_changes_nothing() {
    let mut buffer = TextBuffer::new(parsed(b"a\nb\n"));
    assert!(buffer.apply(&[patch(0, 1, "x")]).is_ok());
    assert!(buffer.apply(&[patch(0, 1, "y")]).is_ok());
    assert!(buffer.undo().is_ok());
    let before = buffer.clone();
    let revision = buffer.revision();
    let calls = [vec![], vec![patch(0, 4, "x\nb\n")], vec![patch(2, 2, "")]];
    for call in calls {
        let outcome = buffer.apply(&call);
        assert_eq!(
            outcome.map(|outcome| (outcome.changed, outcome.revision)),
            Ok((false, revision))
        );
        let outcome = buffer.apply_merged(&call);
        assert_eq!(
            outcome.map(|outcome| (outcome.changed, outcome.revision)),
            Ok((false, revision))
        );
        assert_eq!(buffer, before);
    }
    assert!(buffer.can_redo());
}

/// 4.2 number 4: after an edit the lines are those of parsing the new bytes, ids aside, also
/// when the edit adds a byte order mark or completes a CRLF.
#[test]
fn edited_lines_are_the_parsed_lines_of_the_new_bytes() {
    let cases: [(&[u8], Vec<Patch>); 3] = [
        (b"a\nb", vec![patch(0, 0, "\u{feff}")]),
        (
            b"\xEF\xBB\xBFa\r\nb",
            vec![patch(0, 3, ""), patch(4, 4, "\r")],
        ),
        (b"a\rb\n", vec![patch(2, 2, "\n"), patch(4, 4, "c")]),
    ];
    for (before, call) in cases {
        let (_, new) = edited(before, &call);
        let fresh = parsed(new.as_bytes());
        assert_eq!(shape(&new), shape(&fresh), "{call:?} on {before:?}");
        assert_eq!(new.bom(), fresh.bom());
    }
}

/// 4.3 number 5: an id a line lost comes back only by undo, not by writing the same text.
#[test]
fn a_lost_id_comes_back_only_by_undo() {
    let original = parsed(b"a\nb\nc\n");
    let mut buffer = TextBuffer::new(original.clone());
    assert!(buffer.apply(&[patch(2, 4, "")]).is_ok());
    assert!(buffer.apply(&[patch(2, 2, "b\n")]).is_ok());
    let again = buffer.snapshot();
    assert_eq!(again.as_bytes(), original.as_bytes());
    assert_eq!(kept(&original, &again), [A, NEW, C]);
    assert!(buffer.undo().is_ok());
    assert!(buffer.undo().is_ok());
    assert_eq!(*buffer.snapshot(), original);
}

/// 4.3 numbers 3 and 8 read as written: every patch of a call follows the rules, also one
/// whose text equals the bytes it replaces, while another patch of the call changes bytes. The
/// first patch touches lines 1 and 2; its result lines are lines 1 and 2 again, and the second
/// is a new line.
#[test]
fn a_patch_that_rewrites_the_same_lines_follows_the_rules_inside_a_changing_call() {
    let (old, new) = edited(b"a\nb\nc\n", &[patch(0, 4, "a\nb\n"), patch(4, 5, "x")]);
    assert_eq!(new.as_bytes(), b"a\nb\nx\n");
    assert_eq!(kept(&old, &new), [A, NEW, C]);
}

/// A buffer at the bytes of `source` with a step on each side of its history: a letter was put
/// in front of the text and taken out again, and an edit after that was undone.
fn with_a_step_on_each_side(source: &str) -> TextBuffer {
    let mut buffer = TextBuffer::new(parsed(source.as_bytes()));
    for edit in [patch(0, 0, "y"), patch(0, 1, ""), patch(0, 0, "z")] {
        assert!(buffer.apply(&[edit]).is_ok_and(|outcome| outcome.changed));
    }
    assert!(buffer.undo().is_ok_and(|outcome| outcome.changed));
    assert_eq!(buffer.snapshot().as_bytes(), source.as_bytes());
    assert!(buffer.can_undo() && buffer.can_redo());
    buffer
}

/// The second exception of 4.3 number 8, with 4.2 number 5 and 4.7 number 3: each patch of the
/// call changes bytes, but together they leave the bytes as they were, so the call changes
/// nothing: no revision, no step, redo stays, and every line keeps its id. The same patches
/// made one at a time from the back each change the bytes, and a line gets a new id. The rows
/// are the example of the description document and the input a property test found (package
/// S2-C decision 54.3): a byte order mark (0..3), a line feed (3), U+C804 U+C6D0 (4..10) and a
/// lone carriage return (10).
#[test]
fn a_call_whose_patches_together_keep_the_bytes_keeps_every_id() {
    let rows: [(&str, [Patch; 2], &[Kept]); 2] = [
        (
            "a\nb\nc\n",
            [patch(0, 1, "a\nb"), patch(1, 3, "")],
            &[A, NEW, C],
        ),
        (
            "\u{feff}\n\u{c804}\u{c6d0}\r",
            [patch(0, 3, "\u{feff}\n\u{c804}\u{c6d0}"), patch(3, 10, "")],
            &[A, NEW],
        ),
    ];
    for (source, call, apart) in rows {
        for merge in [false, true] {
            let mut buffer = with_a_step_on_each_side(source);
            let before = buffer.clone();
            let snapshot = buffer.snapshot();
            let outcome = if merge {
                buffer.apply_merged(&call)
            } else {
                buffer.apply(&call)
            };
            assert_eq!(
                outcome,
                Ok(EditOutcome {
                    changed: false,
                    revision: before.revision()
                }),
                "{call:?} on {source:?}, merged: {merge}"
            );
            assert_eq!(buffer, before, "{call:?} on {source:?}, merged: {merge}");
            let all: Vec<Kept> = (0..snapshot.lines().len()).map(Kept::Old).collect();
            assert_eq!(kept(&snapshot, &buffer.snapshot()), all);
        }
        let original = parsed(source.as_bytes());
        let mut single = TextBuffer::new(original.clone());
        for edit in call.iter().rev() {
            assert!(
                single
                    .apply(std::slice::from_ref(edit))
                    .is_ok_and(|outcome| outcome.changed),
                "{edit:?} on {source:?}"
            );
        }
        let after = single.snapshot();
        assert_eq!(after.as_bytes(), source.as_bytes());
        assert_eq!(kept(&original, &after), apart, "{call:?} on {source:?}");
    }
}

/// The ids of 4.3 for one patch, read from the rules: the touched lines (overlap, or a line
/// joined to the text before it), the untouched lines on the result line that holds their
/// first byte, and the result lines of the touched run.
fn expected_kept(before: &TextDocument, edit: &Patch, after: &TextDocument) -> Vec<Kept> {
    let (start, end) = (edit.range.start, edit.range.end);
    let grown = |offset: usize| offset + edit.text.len() - (end - start);
    let lines = before.lines();
    let mut touched: Vec<usize> = (0..lines.len())
        .filter(|&at| start < lines[at].range.end && lines[at].range.start < end)
        .collect();
    if start < end
        && let Some(next) = lines.iter().position(|line| line.range.start == end)
    {
        let at = start + edit.text.len();
        if at > 0 && after.as_bytes()[at - 1] != b'\n' {
            touched.push(next);
        }
    }
    let result = after.lines();
    let mut expected: Vec<Option<Kept>> = vec![None; result.len()];
    for (at, line) in lines.iter().enumerate() {
        if touched.contains(&at) {
            continue;
        }
        let first_byte = if line.range.end <= start {
            line.range.start
        } else {
            grown(line.range.start)
        };
        let holder = result
            .iter()
            .position(|line| line.range.start <= first_byte && first_byte < line.range.end)
            .unwrap_or_else(|| panic!("no result line holds byte {first_byte}"));
        assert_eq!(
            expected[holder], None,
            "two lines claim result line {holder}"
        );
        expected[holder] = Some(Kept::Old(at));
    }
    if let (Some(&first), Some(&last)) = (touched.first(), touched.last()) {
        let run = range(lines[first].range.start, grown(lines[last].range.end));
        let mut keeper = Some(Kept::Old(first));
        for (at, line) in result.iter().enumerate() {
            if run.start <= line.range.start && line.range.end <= run.end {
                assert_eq!(expected[at], None, "two lines claim result line {at}");
                expected[at] = Some(keeper.take().unwrap_or(Kept::New));
            }
        }
    }
    expected
        .into_iter()
        .map(|kept| kept.unwrap_or(Kept::New))
        .collect()
}

/// Whether a patch writes the bytes it replaces again over a line feed. Such a patch has an
/// effect on ids inside a call that changes the bytes (the first exception of 4.3 number 8, see
/// above) and none as a call of its own, so the comparison with single-patch calls leaves it
/// out.
fn rewrites_a_line_feed(document: &TextDocument, edit: &Patch) -> bool {
    document
        .text(edit.range)
        .is_some_and(|old| old == edit.text && old.contains('\n'))
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// 4.2 numbers 2 and 4, 4.3 numbers 1 to 6, and one undo and redo, for one patch.
    #[test]
    fn one_patch_is_local_and_gives_the_ids_of_the_rules(
        source in text(24), replacement in text(6), a in any::<usize>(), b in any::<usize>()
    ) {
        let before = parsed(source.as_bytes());
        let edit = Patch { range: range_in(&source, a, b), text: replacement };
        let mut buffer = TextBuffer::new(before.clone());
        let outcome = buffer.apply(std::slice::from_ref(&edit));
        prop_assert!(outcome.is_ok());
        let after = buffer.snapshot();
        let (start, end) = (edit.range.start, edit.range.end);
        let expected = format!("{}{}{}", &source[..start], edit.text, &source[end..]);
        prop_assert_eq!(after.as_str(), expected.as_str());
        prop_assert_eq!(shape(&after), expected_shape(after.as_bytes()));
        prop_assert_eq!(after.bom(), parsed(after.as_bytes()).bom());
        if after.as_bytes() == before.as_bytes() {
            prop_assert_eq!(&*after, &before);
        } else {
            prop_assert_eq!(kept(&before, &after), expected_kept(&before, &edit, &after));
            prop_assert!(buffer.undo().is_ok_and(|outcome| outcome.changed));
            prop_assert_eq!(&*buffer.snapshot(), &before);
            prop_assert!(buffer.redo().is_ok_and(|outcome| outcome.changed));
            prop_assert_eq!(&buffer.snapshot(), &after);
        }
    }

    /// 4.3 number 8: a call with several patches gives the bytes of single-patch calls made
    /// from the back of the document. When its result changes the bytes, it gives their ids
    /// too and is one history step. When its result keeps the bytes (the second exception, 4.2
    /// number 5) it changes nothing: its snapshot is the one before, ids included, whatever
    /// the single calls did to the ids.
    #[test]
    fn several_patches_are_single_patches_from_the_back(
        source in text(24),
        points in proptest::collection::vec(any::<usize>(), 2..10),
        texts in proptest::collection::vec(text(4), 5),
        shuffle in proptest::collection::vec(any::<u32>(), 5),
    ) {
        let before = parsed(source.as_bytes());
        let mut offsets: Vec<usize> = points.iter().map(|&point| range_in(&source, point, point).start).collect();
        offsets.sort_unstable();
        let mut call: Vec<(u32, Patch)> = offsets
            .as_chunks::<2>()
            .0
            .iter()
            .zip(&texts)
            .zip(&shuffle)
            .map(|((&[start, end], text), &key)| (key, patch(start, end, text)))
            .collect();
        call.sort_by_key(|(key, _)| *key);
        let call: Vec<Patch> = call.into_iter().map(|(_, edit)| edit).collect();

        let mut whole = TextBuffer::new(before.clone());
        let start = whole.revision();
        let outcome = whole.apply(&call);
        let mut single = TextBuffer::new(before.clone());
        let mut from_the_back = call.clone();
        from_the_back.sort_by_key(|edit| (edit.range.start, edit.range.end));
        for edit in from_the_back.iter().rev() {
            prop_assert!(single.apply(std::slice::from_ref(edit)).is_ok());
        }
        let (together, apart) = (whole.snapshot(), single.snapshot());
        prop_assert_eq!(together.as_bytes(), apart.as_bytes());
        if together.as_bytes() == before.as_bytes() {
            prop_assert_eq!(outcome, Ok(EditOutcome { changed: false, revision: start }));
            prop_assert_eq!(&*together, &before);
            prop_assert!(!whole.can_undo());
        } else {
            prop_assume!(!call.iter().any(|edit| rewrites_a_line_feed(&before, edit)));
            prop_assert!(outcome.is_ok_and(|outcome| outcome.changed));
            prop_assert_eq!(kept(&before, &together), kept(&before, &apart));
            prop_assert!(whole.undo().is_ok());
            prop_assert_eq!(&*whole.snapshot(), &before);
            prop_assert!(!whole.can_undo());
        }
    }

    /// 4.2 number 5, 4.7 number 3 and the second exception of 4.3 number 8 for calls made to
    /// keep the bytes: the ranges cut one stretch of the text into touching pieces, and their
    /// texts are the same stretch cut at other places, so most patches change their own bytes
    /// while the call keeps them. With `apply` or `apply_merged`, on a buffer with a step on
    /// each side of its history, such a call changes nothing: no change at the same revision,
    /// and the snapshot (ids included) and both sides of the history are as they were.
    #[test]
    fn a_call_whose_patches_put_the_same_bytes_back_changes_nothing(
        source in text(24),
        points in proptest::collection::vec(any::<usize>(), 3..9),
        cuts in proptest::collection::vec(any::<usize>(), 7),
        shuffle in proptest::collection::vec(any::<u32>(), 8),
        merge in any::<bool>(),
    ) {
        let mut buffer = with_a_step_on_each_side(&source);
        let before = buffer.clone();
        let mut offsets: Vec<usize> = points.iter().map(|&point| range_in(&source, point, point).start).collect();
        offsets.sort_unstable();
        let stretch = &source[offsets[0]..offsets[offsets.len() - 1]];
        // Where the text of each patch ends in the stretch, after a 0 for the start.
        let mut ends: Vec<usize> = cuts[..offsets.len() - 2].iter().map(|&cut| range_in(stretch, cut, cut).start).collect();
        ends.sort_unstable();
        ends.insert(0, 0);
        ends.push(stretch.len());
        let mut call: Vec<(u32, Patch)> = Vec::new();
        for (at, &key) in (1..offsets.len()).zip(&shuffle) {
            let edit = patch(offsets[at - 1], offsets[at], &stretch[ends[at - 1]..ends[at]]);
            // Insertions at one place are put in the order given (4.2 number 8), so one patch
            // holds their texts and any order of the call keeps the bytes.
            match call.last_mut() {
                Some((_, last)) if last.range == edit.range && edit.range.start == edit.range.end => {
                    last.text.push_str(&edit.text);
                }
                _ => call.push((key, edit)),
            }
        }
        call.sort_by_key(|(key, _)| *key);
        let call: Vec<Patch> = call.into_iter().map(|(_, edit)| edit).collect();
        let outcome = if merge { buffer.apply_merged(&call) } else { buffer.apply(&call) };
        prop_assert_eq!(outcome, Ok(EditOutcome { changed: false, revision: before.revision() }));
        prop_assert_eq!(&buffer, &before);
    }

    /// 4.3 numbers 6 and 7: undo and redo restore every snapshot with its ids, and a new id
    /// was never used in the buffer before.
    #[test]
    fn undo_and_redo_restore_every_snapshot_and_new_ids_are_never_reused(
        source in text(16),
        edits in proptest::collection::vec((any::<usize>(), any::<usize>(), text(4)), 1..24),
    ) {
        let mut buffer = TextBuffer::new(parsed(source.as_bytes()));
        let mut states = vec![buffer.snapshot()];
        let mut seen: HashSet<LineId> = ids(&buffer.snapshot()).into_iter().collect();
        for (a, b, replacement) in edits {
            let current = buffer.snapshot();
            let edit = Patch { range: range_in(current.as_str(), a, b), text: replacement };
            let outcome = buffer.apply(&[edit]);
            prop_assert!(outcome.is_ok());
            if outcome.is_ok_and(|outcome| outcome.changed) {
                let after = buffer.snapshot();
                for id in ids(&after) {
                    if !ids(&current).contains(&id) {
                        prop_assert!(seen.insert(id), "a new id was used before");
                    }
                }
                states.push(after);
            }
        }
        for expected in states.iter().rev().skip(1) {
            prop_assert!(buffer.undo().is_ok_and(|outcome| outcome.changed));
            prop_assert_eq!(&buffer.snapshot(), expected);
        }
        prop_assert!(!buffer.can_undo());
        for expected in states.iter().skip(1) {
            prop_assert!(buffer.redo().is_ok_and(|outcome| outcome.changed));
            prop_assert_eq!(&buffer.snapshot(), expected);
        }
        prop_assert!(!buffer.can_redo());
    }
}
