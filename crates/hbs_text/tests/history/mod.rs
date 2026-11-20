//! The history of `TextBuffer`: steps, revisions and the two limits (4.4), joining with
//! `apply_merged` (4.7), and line moves in it (4.8 number 9). The property tests follow a model
//! of the history written from the rules of 4.4, 4.7 and 4.8; the bytes and ids of each edit
//! and move come from the buffer and are tested in the `edit` and `line_move` modules.

use std::sync::Arc;

use hbs_text::{EditOutcome, HISTORY_BYTES, HISTORY_LIMIT, Patch, TextBuffer, TextDocument};
use proptest::prelude::*;

use crate::support::{one_large_test_at_a_time, parsed, patch, range, range_in, text, valid_call};

const MIB: usize = 1024 * 1024;

fn changed(outcome: Result<EditOutcome, hbs_text::EditError>) -> bool {
    outcome.is_ok_and(|outcome| outcome.changed)
}

/// A patch that replaces the whole current text with `size` bytes of `letter`.
fn replace_all(buffer: &TextBuffer, letter: char, size: usize) -> Patch {
    Patch {
        range: range(0, buffer.snapshot().as_bytes().len()),
        text: letter.to_string().repeat(size),
    }
}

fn filled(letter: char, size: usize) -> TextDocument {
    parsed(letter.to_string().repeat(size).as_bytes())
}

/// 4.4 number 3.
#[test]
fn undo_and_redo_without_a_step_are_no_change() {
    let mut buffer = TextBuffer::new(parsed(b"a\n"));
    let revision = buffer.revision();
    let unchanged = Ok(EditOutcome {
        changed: false,
        revision,
    });
    assert_eq!(buffer.undo(), unchanged);
    assert_eq!(buffer.redo(), unchanged);
    assert_eq!(buffer.revision(), revision);
}

/// 4.4 numbers 2 and 4: an edit clears redo, and the revision rises with every move, also when
/// undo comes back to bytes the buffer had.
#[test]
fn an_edit_clears_redo_and_every_move_raises_the_revision() {
    let mut buffer = TextBuffer::new(parsed(b"a\n"));
    let mut revisions = vec![buffer.revision()];
    assert!(changed(buffer.apply(&[patch(0, 1, "b")])));
    revisions.push(buffer.revision());
    assert!(changed(buffer.apply(&[patch(0, 1, "c")])));
    revisions.push(buffer.revision());
    assert!(changed(buffer.undo()));
    revisions.push(buffer.revision());
    assert!(changed(buffer.undo()));
    revisions.push(buffer.revision());
    assert_eq!(buffer.snapshot().as_bytes(), b"a\n");
    assert!(changed(buffer.redo()));
    revisions.push(buffer.revision());
    assert!(buffer.can_redo());
    assert!(changed(buffer.apply(&[patch(0, 0, "x")])));
    revisions.push(buffer.revision());
    assert!(!buffer.can_redo());
    assert!(revisions.windows(2).all(|pair| pair[0] < pair[1]));
}

/// 4.4 numbers 7 and 10: at `HISTORY_LIMIT` steps nothing is dropped; one step more drops the
/// oldest.
#[test]
fn the_step_limit_drops_the_oldest_step_and_only_past_the_limit() {
    for edits in [HISTORY_LIMIT, HISTORY_LIMIT + 1] {
        let mut buffer = TextBuffer::new(parsed(b""));
        for _ in 0..edits {
            let end = buffer.snapshot().as_bytes().len();
            assert!(changed(buffer.apply(&[patch(end, end, "a")])));
        }
        let mut undone = 0;
        while buffer.can_undo() {
            assert!(changed(buffer.undo()));
            undone += 1;
        }
        assert_eq!(undone, HISTORY_LIMIT);
        let left = edits - HISTORY_LIMIT;
        assert_eq!(buffer.snapshot().as_bytes(), "a".repeat(left).as_bytes());
        assert!(changed(buffer.redo()));
    }
}

/// 4.4 number 8, the example of the description document: 30 MiB and 5 MiB stored, 50 MiB
/// current. One undo makes the count 80 MiB, so the 30 MiB step goes.
#[test]
fn undo_drops_the_oldest_undo_step_when_the_count_passes_the_byte_limit() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(filled('a', 30 * MIB));
    let five = replace_all(&buffer, 'b', 5 * MIB);
    assert!(changed(buffer.apply(&[five])));
    let fifty = replace_all(&buffer, 'c', 50 * MIB);
    assert!(changed(buffer.apply(&[fifty])));
    assert!(buffer.can_undo());
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), 5 * MIB);
    assert!(!buffer.can_undo());
    assert!(buffer.can_redo());
    assert!(changed(buffer.redo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), 50 * MIB);
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), 5 * MIB);
}

/// 4.4 number 8, second half: with no undo step left, the redo step farthest from the current
/// state goes first.
#[test]
fn with_no_undo_step_left_the_farthest_redo_step_goes_first() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(filled('a', MIB));
    let forty = replace_all(&buffer, 'b', 40 * MIB);
    assert!(changed(buffer.apply(&[forty])));
    let thirty = replace_all(&buffer, 'c', 30 * MIB);
    assert!(changed(buffer.apply(&[thirty])));
    // Undo [1 MiB], current 40 MiB, redo [30 MiB]: 31 MiB stored.
    assert!(changed(buffer.undo()));
    // Undo [], current 1 MiB, redo [30 MiB, 40 MiB]: 70 MiB, so the 30 MiB step goes.
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), MIB);
    assert!(changed(buffer.redo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), 40 * MIB);
    assert!(!buffer.can_redo());
}

/// 4.4 numbers 9 and 10: a snapshot of exactly `HISTORY_BYTES` is stored; one byte more is
/// not, and no step on the side that would hold it stays.
#[test]
fn a_snapshot_over_the_byte_limit_is_not_stored() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(filled('a', HISTORY_BYTES));
    assert!(changed(buffer.apply(&[replace_all(&buffer, 'b', 1)])));
    assert!(buffer.can_undo());

    let mut buffer = TextBuffer::new(filled('a', HISTORY_BYTES + 1));
    assert!(changed(buffer.apply(&[replace_all(&buffer, 'b', 1)])));
    assert!(!buffer.can_undo());
}

/// 4.4 number 9: undo away from a snapshot over the limit leaves no redo step, and as that
/// snapshot is not counted, the undo side keeps its step.
#[test]
fn undo_away_from_a_snapshot_over_the_limit_leaves_no_redo_and_keeps_the_undo_side() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(parsed(b"a"));
    assert!(changed(buffer.apply(&[patch(0, 1, "b")])));
    assert!(changed(buffer.apply(&[replace_all(
        &buffer,
        'c',
        HISTORY_BYTES + 1
    )])));
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes(), b"b");
    assert!(!buffer.can_redo());
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes(), b"a");
}

/// 4.7 number 1: with no step to join, `apply_merged` makes one like `apply`.
#[test]
fn a_merged_edit_without_a_step_makes_one() {
    let original = parsed(b"a\n");
    let mut buffer = TextBuffer::new(original.clone());
    assert!(changed(buffer.apply_merged(&[patch(0, 1, "b")])));
    assert!(buffer.can_undo());
    assert!(changed(buffer.undo()));
    assert_eq!(*buffer.snapshot(), original);
}

/// 4.7 numbers 5 and 7: merged changes go back in one undo to the state before the step, redo
/// goes to the end of the joined step, and after undo or redo the newest undo step is joined.
#[test]
fn merged_edits_join_the_step_the_next_undo_goes_back_over() {
    let original = parsed(b"a\nb\n");
    let mut buffer = TextBuffer::new(original.clone());
    assert!(changed(buffer.apply(&[patch(0, 1, "x")])));
    assert!(changed(buffer.apply_merged(&[patch(1, 1, "y\n")])));
    assert!(changed(buffer.apply_merged(&[patch(4, 5, "z")])));
    let joined = buffer.snapshot();
    assert_eq!(joined.as_bytes(), b"xy\n\nz\n");
    assert!(changed(buffer.undo()));
    assert_eq!(*buffer.snapshot(), original);
    assert!(!buffer.can_undo());
    assert!(changed(buffer.redo()));
    assert_eq!(buffer.snapshot(), joined);

    // After undo: the change joins the step before the one undone, which is dropped.
    let mut buffer = TextBuffer::new(original.clone());
    assert!(changed(buffer.apply(&[patch(0, 1, "1")])));
    let first = buffer.snapshot();
    assert!(changed(buffer.apply(&[patch(2, 3, "2")])));
    assert!(changed(buffer.undo()));
    assert!(changed(buffer.apply_merged(&[patch(1, 1, "m")])));
    assert!(!buffer.can_redo());
    assert!(changed(buffer.undo()));
    assert_eq!(*buffer.snapshot(), original);
    assert!(!buffer.can_undo());

    // After redo: the change joins the step just redone.
    let mut buffer = TextBuffer::new(original);
    assert!(changed(buffer.apply(&[patch(0, 1, "1")])));
    assert!(changed(buffer.apply(&[patch(2, 3, "2")])));
    assert!(changed(buffer.undo()));
    assert!(changed(buffer.redo()));
    assert!(changed(buffer.apply_merged(&[patch(1, 1, "m")])));
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot(), first);
}

/// 4.7 number 3: a merged call that keeps the bytes keeps redo and the revision.
#[test]
fn a_merged_call_that_keeps_the_bytes_keeps_redo() {
    let mut buffer = TextBuffer::new(parsed(b"a\n"));
    assert!(changed(buffer.apply(&[patch(0, 1, "b")])));
    assert!(changed(buffer.apply(&[patch(0, 1, "c")])));
    assert!(changed(buffer.undo()));
    let before = buffer.clone();
    assert_eq!(
        buffer.apply_merged(&[patch(0, 1, "b")]),
        Ok(EditOutcome {
            changed: false,
            revision: before.revision()
        })
    );
    assert_eq!(buffer, before);
    assert!(buffer.can_redo());
}

/// 4.7 number 6: joining makes no step, so at the step limit it drops none.
#[test]
fn a_merged_edit_at_the_step_limit_drops_no_step() {
    let mut buffer = TextBuffer::new(parsed(b""));
    for _ in 0..HISTORY_LIMIT {
        let end = buffer.snapshot().as_bytes().len();
        assert!(changed(buffer.apply(&[patch(end, end, "a")])));
    }
    assert!(changed(buffer.apply_merged(&[patch(0, 0, "m")])));
    let mut undone = 0;
    while buffer.can_undo() {
        assert!(changed(buffer.undo()));
        undone += 1;
    }
    assert_eq!(undone, HISTORY_LIMIT);
    assert_eq!(buffer.snapshot().as_bytes(), b"");
}

/// 4.7 number 6: joining makes no step, so a large current snapshot drops none either.
#[test]
fn a_merged_edit_to_a_large_text_drops_no_step() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(filled('a', 40 * MIB));
    assert!(changed(buffer.apply(&[patch(0, 1, "b")])));
    assert!(changed(buffer.apply_merged(&[replace_all(
        &buffer,
        'c',
        60 * MIB
    )])));
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot().as_bytes().len(), 40 * MIB);
    assert_eq!(buffer.snapshot().as_bytes()[0], b'a');
}

/// Two lines that hold `size` bytes: `size - 2` letters and a line feed, then one letter.
fn two_lines(letter: char, size: usize) -> String {
    let mut text = letter.to_string().repeat(size - 2);
    text.push_str("\nz");
    text
}

/// 4.4 numbers 9 and 10 for a line move (4.8 number 9): a move keeps the byte length, and the
/// snapshot before it is stored at exactly `HISTORY_BYTES` and not at one byte more, so no undo
/// step is left then.
#[test]
fn a_move_away_from_a_snapshot_over_the_byte_limit_leaves_no_undo_step() {
    let _large = one_large_test_at_a_time();
    for (size, stored) in [(HISTORY_BYTES, true), (HISTORY_BYTES + 1, false)] {
        let mut buffer = TextBuffer::new(parsed(two_lines('b', size).as_bytes()));
        assert!(changed(buffer.move_lines(1..2, -1)));
        assert_eq!(buffer.snapshot().as_bytes().len(), size);
        assert_eq!(&buffer.snapshot().as_bytes()[..2], b"z\n");
        assert_eq!(buffer.can_undo(), stored, "size {size}");
    }
}

/// 4.4 numbers 6 and 8 for a line move: the move stores the snapshot before it, and while the
/// stored bytes pass `HISTORY_BYTES` the oldest undo step goes.
#[test]
fn a_move_drops_the_oldest_undo_step_when_the_stored_bytes_pass_the_limit() {
    let _large = one_large_test_at_a_time();
    let mut buffer = TextBuffer::new(filled('a', 30 * MIB));
    let forty = Patch {
        range: range(0, 30 * MIB),
        text: two_lines('b', 40 * MIB),
    };
    assert!(changed(buffer.apply(&[forty])));
    let before_move = buffer.snapshot();
    // Undo [30 MiB], current 40 MiB: 30 MiB stored. The move stores the 40 MiB as well: 70 MiB,
    // so the 30 MiB step goes.
    assert!(changed(buffer.move_lines(1..2, -1)));
    assert!(buffer.can_undo());
    assert!(changed(buffer.undo()));
    assert_eq!(buffer.snapshot(), before_move);
    assert!(!buffer.can_undo());
    assert!(changed(buffer.redo()));
    assert_eq!(&buffer.snapshot().as_bytes()[..2], b"z\n");
}

/// One call of a generated sequence. The numbers choose a range of the current text, or a line
/// move (`support::valid_call`); for the large texts they choose a size and a letter instead.
#[derive(Clone, Debug)]
enum Op {
    Apply(usize, usize, String),
    Merge(usize, usize, String),
    Move(usize, usize, usize),
    Undo,
    Redo,
}

/// The history of 4.4 and 4.7, written from the rules: one snapshot per step on each side.
struct Model {
    undo: Vec<Arc<TextDocument>>,
    current: Arc<TextDocument>,
    redo: Vec<Arc<TextDocument>>,
}

impl Model {
    /// A call that makes a new step and arrives at `now`: `apply`, `apply_merged` with no step
    /// to join, and a `move_lines` that moves lines.
    fn step(&mut self, now: Arc<TextDocument>) {
        self.redo.clear();
        Model::keep(&mut self.undo, Arc::clone(&self.current));
        while self.undo.len() + self.redo.len() > HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.current = now;
        self.bound();
    }

    /// An `apply_merged` that joins the newest step and arrives at `now`.
    fn join(&mut self, now: Arc<TextDocument>) {
        self.redo.clear();
        self.current = now;
        self.bound();
    }

    fn keep(side: &mut Vec<Arc<TextDocument>>, snapshot: Arc<TextDocument>) {
        if snapshot.as_bytes().len() > HISTORY_BYTES {
            side.clear();
        } else {
            side.push(snapshot);
        }
    }

    fn bound(&mut self) {
        let stored = |model: &Model| -> usize {
            model
                .undo
                .iter()
                .chain(&model.redo)
                .map(|d| d.as_bytes().len())
                .sum()
        };
        while stored(self) > HISTORY_BYTES {
            if !self.undo.is_empty() {
                self.undo.remove(0);
            } else {
                self.redo.remove(0);
            }
        }
    }
}

/// Runs the calls on the buffer and the model and compares them after every call.
fn follow(
    buffer: &mut TextBuffer,
    ops: Vec<Op>,
    edit: impl Fn(&TextDocument, usize, usize, &str) -> Patch,
) -> Result<(), TestCaseError> {
    let mut model = Model {
        undo: Vec::new(),
        current: buffer.snapshot(),
        redo: Vec::new(),
    };
    let walk_back = std::iter::repeat_n(Op::Undo, HISTORY_LIMIT + 1);
    let walk_forward = std::iter::repeat_n(Op::Redo, HISTORY_LIMIT + 1);
    for op in ops.into_iter().chain(walk_back).chain(walk_forward) {
        let revision = buffer.revision();
        let outcome = match &op {
            Op::Apply(a, b, text) | Op::Merge(a, b, text) => {
                let merge = matches!(op, Op::Merge(..));
                let call = [edit(&model.current, *a, *b, text)];
                let outcome = if merge {
                    buffer.apply_merged(&call)
                } else {
                    buffer.apply(&call)
                };
                prop_assert!(outcome.is_ok());
                if changed(outcome.clone()) {
                    if merge && !model.undo.is_empty() {
                        model.join(buffer.snapshot());
                    } else {
                        model.step(buffer.snapshot());
                    }
                } else {
                    let now = buffer.snapshot();
                    prop_assert_eq!(now.as_bytes(), model.current.as_bytes());
                }
                outcome
            }
            Op::Move(a, b, c) => {
                let (lines, by) = valid_call(model.current.lines().len(), *a, *b, *c);
                let outcome = buffer.move_lines(lines.clone(), by);
                prop_assert!(outcome.is_ok());
                // 4.8 numbers 2 and 9: a call that moves lines always makes a step, also when
                // the bytes stay; one that moves nothing makes none.
                prop_assert_eq!(changed(outcome.clone()), !lines.is_empty() && by != 0);
                if changed(outcome.clone()) {
                    model.step(buffer.snapshot());
                }
                outcome
            }
            Op::Undo | Op::Redo => {
                let back = matches!(op, Op::Undo);
                let outcome = if back { buffer.undo() } else { buffer.redo() };
                let (from, to) = if back {
                    (&mut model.undo, &mut model.redo)
                } else {
                    (&mut model.redo, &mut model.undo)
                };
                if let Some(target) = from.pop() {
                    let left = std::mem::replace(&mut model.current, target);
                    Model::keep(to, left);
                    model.bound();
                    prop_assert!(changed(outcome.clone()));
                } else {
                    prop_assert!(outcome.as_ref().is_ok_and(|outcome| !outcome.changed));
                }
                outcome
            }
        };
        let rose = buffer.revision() > revision;
        prop_assert_eq!(rose, changed(outcome.clone()));
        prop_assert_eq!(
            outcome.map(|outcome| outcome.revision),
            Ok(buffer.revision())
        );
        prop_assert_eq!(&buffer.snapshot(), &model.current);
        prop_assert_eq!(buffer.can_undo(), !model.undo.is_empty());
        prop_assert_eq!(buffer.can_redo(), !model.redo.is_empty());
    }
    Ok(())
}

fn small_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        6 => (any::<usize>(), any::<usize>(), text(3)).prop_map(|(a, b, t)| Op::Apply(a, b, t)),
        3 => (any::<usize>(), any::<usize>(), text(3)).prop_map(|(a, b, t)| Op::Merge(a, b, t)),
        3 => (any::<usize>(), any::<usize>(), any::<usize>()).prop_map(|(a, b, c)| Op::Move(a, b, c)),
        1 => Just(Op::Undo),
        1 => Just(Op::Redo),
    ]
}

/// Sizes around the byte limit, in MiB: 64 MiB is the limit itself, 65 MiB is over it.
const SIZES: [usize; 8] = [0, 1, 5, 30, 35, 50, 64, 65];

fn large_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        3 => (0..SIZES.len(), 0usize..2).prop_map(|(size, letter)| Op::Apply(size, letter, String::new())),
        2 => (0..SIZES.len(), 0usize..2).prop_map(|(size, letter)| Op::Merge(size, letter, String::new())),
        2 => Just(Op::Undo),
        2 => Just(Op::Redo),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 32, ..ProptestConfig::default() })]

    /// 4.4, 4.7 and 4.8 number 9 on small texts and long sequences, past the step limit.
    #[test]
    fn long_sequences_of_edits_merges_moves_undos_and_redos_follow_the_history_rules(
        source in text(8),
        ops in proptest::collection::vec(small_op(), 150..450),
    ) {
        let mut buffer = TextBuffer::new(parsed(source.as_bytes()));
        follow(&mut buffer, ops, |current, a, b, text| Patch {
            range: range_in(current.as_str(), a, b),
            text: text.to_owned(),
        })?;
    }

    /// 4.7 numbers 1 and 5 with 4.8 number 9: in any mix of edits, merged edits and line
    /// moves, one undo goes back over the whole step, to the state before its first edit or
    /// move. A move never joins a step, and a merged edit joins the step of a move as any other.
    #[test]
    fn one_undo_takes_back_every_change_merged_into_a_step(
        source in text(8),
        edits in proptest::collection::vec(
            (0u8..3, any::<usize>(), any::<usize>(), any::<usize>(), text(3)),
            1..40,
        ),
    ) {
        let mut buffer = TextBuffer::new(parsed(source.as_bytes()));
        let mut starts = Vec::new();
        for (kind, a, b, c, replacement) in edits {
            let before = buffer.snapshot();
            let had_step = buffer.can_undo();
            let (outcome, joins) = if kind < 2 {
                let merge = kind == 1;
                let call = [Patch { range: range_in(before.as_str(), a, b), text: replacement }];
                let outcome = if merge { buffer.apply_merged(&call) } else { buffer.apply(&call) };
                (outcome, merge && had_step)
            } else {
                let (lines, by) = valid_call(before.lines().len(), a, b, c);
                (buffer.move_lines(lines, by), false)
            };
            prop_assert!(outcome.is_ok());
            if changed(outcome) && !joins {
                starts.push(before);
            }
        }
        for start in starts.iter().rev() {
            prop_assert!(changed(buffer.undo()));
            prop_assert_eq!(&buffer.snapshot(), start);
        }
        prop_assert!(!buffer.can_undo());
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 12, ..ProptestConfig::default() })]

    /// 4.4 numbers 5 to 10 and 4.7 number 6 on texts of many MiB around the byte limit.
    #[test]
    fn sequences_of_large_texts_follow_the_byte_limit(
        first in 0..SIZES.len(),
        ops in proptest::collection::vec(large_op(), 1..9),
    ) {
        let _large = one_large_test_at_a_time();
        let mut buffer = TextBuffer::new(filled('a', SIZES[first] * MIB));
        follow(&mut buffer, ops, |current, size, letter, _| Patch {
            range: range(0, current.as_bytes().len()),
            text: ["b", "c"][letter].repeat(SIZES[size] * MIB),
        })?;
    }
}
