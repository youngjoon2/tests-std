//! The one replacement a change is reported as (`hbs_workspace.md` 3.5).

use hbs_text::{ByteRange, Patch};

use crate::ChangeSpan;

/// The span of an edit that changed bytes: from the start of the first patch to the end of
/// the last one, by position, whatever the order the patches were given in. The bytes after
/// `old.end` are unchanged, so `new` ends as far before the end of the new text as `old` ends
/// before the end of the old text.
///
/// `first` and `rest` are the patches of the call, which the buffer accepted against a text
/// of `old_len` bytes; the result has `new_len` bytes.
pub(crate) fn edit_span(
    first: &Patch,
    rest: &[Patch],
    old_len: usize,
    new_len: usize,
) -> ChangeSpan {
    let (start, end) = rest.iter().fold(
        (first.range.start, first.range.end),
        |(start, end), patch| (start.min(patch.range.start), end.max(patch.range.end)),
    );
    let unchanged_after = old_len - end;
    ChangeSpan {
        old: ByteRange { start, end },
        new: ByteRange {
            start,
            end: new_len - unchanged_after,
        },
    }
}

/// The span of an undo or a redo: the smallest replacement that turns `old` into `new`.
///
/// The equal bytes are counted from the front first, and the cut moved back to a scalar
/// boundary. Then the equal bytes are counted from the back within what is left (at most the
/// shorter length minus the front count), and that cut is moved back to a scalar boundary too.
/// Both texts are UTF-8 and the bytes before a front cut and after a back cut are the same in
/// both, so a cut on a boundary of `old` is on a boundary of `new` as well. Counting the same
/// way in the other direction gives the same span with `old` and `new` swapped.
pub(crate) fn smallest_span(old: &str, new: &str) -> ChangeSpan {
    let (old_bytes, new_bytes) = (old.as_bytes(), new.as_bytes());
    let mut front = old_bytes
        .iter()
        .zip(new_bytes)
        .take_while(|(a, b)| a == b)
        .count();
    // Offset 0 is a boundary, so the loop ends.
    while !old.is_char_boundary(front) {
        front -= 1;
    }
    let room = old_bytes.len().min(new_bytes.len()) - front;
    let mut back = old_bytes
        .iter()
        .rev()
        .zip(new_bytes.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    // The end of the text is a boundary, so the loop ends.
    while !old.is_char_boundary(old_bytes.len() - back) {
        back -= 1;
    }
    ChangeSpan {
        old: ByteRange {
            start: front,
            end: old_bytes.len() - back,
        },
        new: ByteRange {
            start: front,
            end: new_bytes.len() - back,
        },
    }
}

#[cfg(test)]
mod tests {
    use hbs_text::{ByteRange, Patch};

    use super::{edit_span, smallest_span};
    use crate::ChangeSpan;

    fn span(old: (usize, usize), new: (usize, usize)) -> ChangeSpan {
        ChangeSpan {
            old: ByteRange {
                start: old.0,
                end: old.1,
            },
            new: ByteRange {
                start: new.0,
                end: new.1,
            },
        }
    }

    fn patch(start: usize, end: usize, text: &str) -> Patch {
        Patch {
            range: ByteRange { start, end },
            text: text.to_owned(),
        }
    }

    /// The back count stays within what the front count left: `ab` to `abb` is an insertion
    /// at 2, not a reversed range.
    #[test]
    fn the_back_count_stays_within_the_rest() {
        assert_eq!(smallest_span("ab", "abb"), span((2, 2), (2, 3)));
        assert_eq!(smallest_span("abb", "ab"), span((2, 3), (2, 2)));
        assert_eq!(smallest_span("", "가"), span((0, 0), (0, 3)));
        assert_eq!(smallest_span("same", "same"), span((4, 4), (4, 4)));
    }

    /// A front cut inside a scalar moves back to its start, and the back count then runs over
    /// the room that opened: `각` to `가각` is the insertion of `가` at 0.
    #[test]
    fn cuts_move_back_to_scalar_boundaries() {
        // 가 is EA B0 80 and 각 is EA B0 81: they differ in their last byte only.
        assert_eq!(smallest_span("가", "각"), span((0, 3), (0, 3)));
        assert_eq!(smallest_span("각", "가각"), span((0, 0), (0, 3)));
        assert_eq!(smallest_span("x가y", "x각y"), span((1, 4), (1, 4)));
    }

    /// Swapping the texts swaps the span.
    #[test]
    fn the_other_direction_swaps_old_and_new() {
        for (a, b) in [("ab", "abb"), ("각", "가각"), ("a\r\nb", "a\nb"), ("x", "")] {
            let forth = smallest_span(a, b);
            assert_eq!(
                smallest_span(b, a),
                span(
                    (forth.new.start, forth.new.end),
                    (forth.old.start, forth.old.end)
                ),
                "{a:?} {b:?}"
            );
        }
    }

    /// The edit span covers the patches by position, whatever their order.
    #[test]
    fn the_edit_span_runs_from_the_first_patch_to_the_last_by_position() {
        let first = patch(8, 9, "xyz");
        let rest = [patch(2, 4, ""), patch(5, 5, "q")];
        // 10 bytes become 10 - 1 + 3 - 2 + 1 = 11.
        assert_eq!(edit_span(&first, &rest, 10, 11), span((2, 9), (2, 10)));
        assert_eq!(
            edit_span(&patch(3, 3, "ab"), &[], 3, 5),
            span((3, 3), (3, 5))
        );
    }
}
