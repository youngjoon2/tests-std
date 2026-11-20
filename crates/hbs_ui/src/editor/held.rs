//! The decorations the widget holds and the edits it remembers since the owner set them
//! (`hbs_ui.md` 28.2, 28.3, 28.5).
//!
//! The arrays the owner gave are kept as they are. Every edit since the last
//! `set_decorations` (a request the host applied, a history step, `set_source(Replaced)`) is
//! remembered as one [`Shift`]: the bytes it replaced and how long they are now. A request
//! with several byte edits is remembered as the one range from its first to its last edit, so
//! the bytes between its edits count as touched. A frame maps only the spans and segments of
//! its painted rows through the remembered shifts: the painted range is mapped back to the
//! untouched pieces of the text the decorations were made for, the spans there are found by
//! position, and each is mapped forward again. A span keeps only its untouched bytes; a place
//! at or inside a touched range is not drawn. Nothing is rebuilt on a key.
use super::decorations::{Decorations, Mark};
use super::{DECORATION_PENDING_EDITS_MAX, TokenKind};
use std::ops::Range;

/// One remembered edit: the bytes `start..old_end` of the text before it became
/// `start..new_end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shift {
    pub start: usize,
    pub old_end: usize,
    pub new_end: usize,
}

impl Shift {
    /// The covering shift of byte edits that are ascending and do not overlap, in the text
    /// before them: from the first edit's start to the last edit's end. `None` for no edit.
    pub fn covering(edits: impl IntoIterator<Item = (Range<usize>, usize)>) -> Option<Self> {
        let mut shift: Option<Shift> = None;
        let mut growth: isize = 0;
        for (range, inserted) in edits {
            growth += inserted as isize - range.len() as isize;
            shift = Some(match shift {
                None => Shift {
                    start: range.start,
                    old_end: range.end,
                    new_end: 0,
                },
                Some(first) => Shift {
                    old_end: range.end,
                    ..first
                },
            });
        }
        let mut shift = shift?;
        shift.new_end = shift.old_end.checked_add_signed(growth)?;
        (shift.new_end >= shift.start).then_some(shift)
    }

    fn forward(&self, at: usize) -> usize {
        at - self.old_end + self.new_end
    }

    fn back(&self, at: usize) -> usize {
        at - self.new_end + self.old_end
    }

    /// The untouched pieces of a non-empty range of the text before the edit, in the text
    /// after it: the bytes before `start`, and the bytes after `old_end` moved by the change
    /// of length.
    fn map_range(&self, range: &Range<usize>, out: &mut Vec<Range<usize>>) {
        let before = range.start..range.end.min(self.start);
        if before.start < before.end {
            out.push(before);
        }
        let after = range.start.max(self.old_end)..range.end;
        if after.start < after.end {
            out.push(self.forward(after.start)..self.forward(after.end));
        }
    }

    /// A place of the text before the edit in the text after it; `None` at or inside the
    /// replaced bytes (an insertion at the place touches it).
    fn map_place(&self, at: usize) -> Option<usize> {
        if at < self.start {
            Some(at)
        } else if at > self.old_end {
            Some(self.forward(at))
        } else {
            None
        }
    }

    /// The pieces of a closed range of the text after the edit that were in the text before
    /// it, in that text: the part up to `start` and the part from `new_end` on; a deletion's
    /// bytes lie between the two. A range wholly inside the inserted bytes stands for the
    /// replaced range `start..=old_end`.
    fn back_closed(&self, range: &Range<usize>, out: &mut Vec<Range<usize>>) {
        let before = range.start <= self.start;
        let after = range.end >= self.new_end;
        if before {
            out.push(range.start..range.end.min(self.start));
        }
        if after {
            let from = range.start.max(self.new_end);
            out.push(self.back(from)..self.back(range.end));
        }
        if !before && !after {
            out.push(self.start..self.old_end);
        }
    }
}

/// A token span or a mark segment of the painted rows, mapped to the source the widget holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Painted<T> {
    pub value: T,
    /// The untouched pieces in the held source, ascending; a place is an empty piece.
    pub pieces: Vec<Range<usize>>,
}

/// The decorations of the source the widget holds.
#[derive(Clone, Debug)]
pub(super) struct Held {
    pub decorations: Decorations,
    /// The edits since `set_decorations`, oldest first; at most
    /// [`DECORATION_PENDING_EDITS_MAX`].
    shifts: Vec<Shift>,
}

/// What a frame found over its painted range.
#[derive(Default)]
pub(super) struct Found {
    pub tokens: Vec<Painted<TokenKind>>,
    /// The mark index and its style.
    pub segments: Vec<Painted<usize>>,
    /// Token spans and mark segments looked at.
    pub visited: usize,
}

impl Held {
    pub fn new(decorations: Decorations) -> Self {
        Self {
            decorations,
            shifts: Vec::new(),
        }
    }

    /// Drawn stale: given stale, or edited since.
    pub fn stale(&self) -> bool {
        self.decorations.stale() || !self.shifts.is_empty()
    }

    /// Remembers one more edit; `false` when that is one more than the bound, and the caller
    /// drops the decorations.
    pub fn remember(&mut self, shift: Shift) -> bool {
        if self.shifts.len() >= DECORATION_PENDING_EDITS_MAX {
            return false;
        }
        self.shifts.push(shift);
        true
    }

    /// The untouched pieces of the closed range `range` of the held source, in the text the
    /// decorations were made for, ascending; touching pieces are joined.
    fn back(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let mut pieces = vec![range];
        for shift in self.shifts.iter().rev() {
            let mut next: Vec<Range<usize>> = Vec::with_capacity(pieces.len() + 1);
            let mut mapped = Vec::with_capacity(2);
            for piece in &pieces {
                mapped.clear();
                shift.back_closed(piece, &mut mapped);
                for piece in mapped.drain(..) {
                    match next.last_mut() {
                        Some(last) if last.end >= piece.start => last.end = last.end.max(piece.end),
                        _ => next.push(piece),
                    }
                }
            }
            pieces = next;
        }
        pieces
    }

    /// A non-empty range of the decorations' text in the held source: its untouched pieces.
    fn forward_range(&self, range: &Range<usize>) -> Vec<Range<usize>> {
        let mut pieces = vec![range.clone()];
        let mut next = Vec::new();
        for shift in &self.shifts {
            next.clear();
            for piece in &pieces {
                shift.map_range(piece, &mut next);
            }
            std::mem::swap(&mut pieces, &mut next);
            if pieces.is_empty() {
                break;
            }
        }
        pieces
    }

    /// A range of the decorations' text in the held source: the untouched pieces of a
    /// non-empty range, or the place of an empty one when no edit touched it.
    fn forward(&self, range: &Range<usize>) -> Vec<Range<usize>> {
        if !range.is_empty() {
            return self.forward_range(range);
        }
        let mut at = Some(range.start);
        for shift in &self.shifts {
            at = at.and_then(|at| shift.map_place(at));
        }
        at.map(|at| at..at).into_iter().collect()
    }

    /// The token spans and mark segments that may lie in the closed range `range` of the
    /// held source (the painted rows with the ending of the last), mapped to it. Looks only at
    /// the spans and segments over the untouched pieces of that range (28.3).
    pub fn find(&self, range: Range<usize>) -> Found {
        let tokens = self.decorations.tokens();
        let segments = self.decorations.segments();
        let mut found = Found::default();
        let mut next_token = 0;
        let mut next_segment = 0;
        for piece in self.back(range) {
            let first = tokens.partition_point(|span| span.range.end <= piece.start);
            let mut index = first.max(next_token);
            while let Some(span) = tokens.get(index) {
                if span.range.start >= piece.end.max(piece.start + 1) {
                    break;
                }
                found.visited += 1;
                let pieces = self.forward(&span.range);
                if !pieces.is_empty() {
                    found.tokens.push(Painted {
                        value: span.kind,
                        pieces,
                    });
                }
                index += 1;
            }
            next_token = index;
            let first = self.decorations.segments_from(piece.start);
            let mut index = first.max(next_segment);
            while let Some(segment) = segments.get(index) {
                if segment.range.start > piece.end {
                    break;
                }
                found.visited += 1;
                if segment.range.end >= piece.start {
                    let pieces = self.forward(&segment.range);
                    if !pieces.is_empty() {
                        found.segments.push(Painted {
                            value: segment.mark,
                            pieces,
                        });
                    }
                }
                index += 1;
            }
            next_segment = index;
        }
        found
    }

    /// The mark `index` in the held source: the first and last byte of its untouched pieces,
    /// or its place; `None` when every byte of it was touched.
    fn hull(&self, mark: &Mark) -> Option<Range<usize>> {
        let pieces = self.forward(&mark.range);
        Some(pieces.first()?.start..pieces.last()?.end)
    }

    /// The marks under `caret` (`hbs_ui.md` 28.7: `start <= caret <= end`, closed), ascending
    /// by index. Looks at the segments of the rows around the caret only.
    pub fn under(&self, caret: usize) -> Vec<usize> {
        let segments = self.decorations.segments();
        let marks = self.decorations.marks();
        let mut under: Vec<usize> = Vec::new();
        for piece in self.back(caret..caret) {
            let mut index = self.decorations.segments_from(piece.start);
            while let Some(segment) = segments.get(index) {
                if segment.range.start > piece.end {
                    break;
                }
                index += 1;
                if segment.range.end < piece.start || under.contains(&segment.mark) {
                    continue;
                }
                let Some(mark) = marks.get(segment.mark) else {
                    continue;
                };
                if self
                    .hull(mark)
                    .is_some_and(|hull| hull.start <= caret && caret <= hull.end)
                {
                    under.push(segment.mark);
                }
            }
        }
        // Mapping back from a place inserted after the decorations can give two pieces, and
        // equal marks were skipped above; the order is the marks' order.
        under.sort_unstable();
        under
    }

    /// Where `NextDiagnostic` (`forward`) or `PreviousDiagnostic` takes the caret
    /// (`hbs_ui.md` 28.7): the mapped start of the first mark that starts after `caret`, else of
    /// the first mark; or the last that starts before it, else of the last mark. `None`
    /// without a mark that is drawn.
    pub fn step(&self, caret: usize, forward: bool) -> Option<usize> {
        let marks = self.decorations.marks();
        let start_of = |mark: &Mark| self.hull(mark).map(|hull| hull.start);
        let back = self.back(caret..caret);
        if forward {
            let lower = back.first().map_or(caret, |piece| piece.start);
            let from = marks.partition_point(|mark| mark.range.start < lower);
            marks[from..]
                .iter()
                .filter_map(start_of)
                .find(|start| *start > caret)
                .or_else(|| marks.iter().find_map(start_of))
        } else {
            let upper = back.last().map_or(caret, |piece| piece.end);
            let to = marks.partition_point(|mark| mark.range.start <= upper);
            marks[..to]
                .iter()
                .rev()
                .filter_map(start_of)
                .find(|start| *start < caret)
                .or_else(|| marks.iter().rev().find_map(start_of))
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use crate::editor::{MarkStyle, TokenSpan};

    fn mark(range: Range<usize>) -> Mark {
        Mark {
            range,
            style: MarkStyle::Error,
            label: "문제".into(),
            message: "견본".into(),
            has_fix: false,
        }
    }

    /// A list of one range (clippy reads a literal `[a..b]` as a mistaken range array).
    fn one(range: Range<usize>) -> Vec<Range<usize>> {
        vec![range]
    }

    fn shift(start: usize, old_end: usize, new_end: usize) -> Shift {
        Shift {
            start,
            old_end,
            new_end,
        }
    }

    #[test]
    fn a_covering_shift_spans_the_first_to_the_last_edit() {
        assert_eq!(
            Shift::covering([(2..4, 1), (6..6, 3)]),
            Some(shift(2, 6, 8))
        );
        assert_eq!(Shift::covering([(5..5, 0)]), Some(shift(5, 5, 5)));
        assert_eq!(Shift::covering(std::iter::empty()), None);
    }

    #[test]
    fn ranges_keep_their_untouched_pieces_and_places_at_an_edit_go() {
        // "abcdef" with a token 1..5; insert two bytes at 3: the token splits.
        let text = "abcdef";
        let decorations = Decorations::new(
            text,
            vec![TokenSpan {
                range: 1..5,
                kind: TokenKind::Name,
            }],
            vec![mark(0..1), mark(3..3)],
            false,
        )
        .unwrap();
        let mut held = Held::new(decorations);
        assert!(!held.stale());
        assert!(held.remember(shift(3, 3, 5)));
        assert!(held.stale());
        assert_eq!(held.forward(&(1..5)), [1..3, 5..7]);
        assert_eq!(held.forward(&(3..3)), Vec::<Range<usize>>::new());
        assert_eq!(held.forward(&(0..1)), one(0..1));
        // Bytes 4..6 of the new text: 4 is inserted, 5 is the old 3.
        assert_eq!(held.back(4..6), one(3..4));
        let found = held.find(0..7);
        assert_eq!(found.tokens.len(), 1);
        assert_eq!(found.tokens[0].pieces, [1..3, 5..7]);
        // The place mark was touched; the other is kept.
        assert_eq!(
            found
                .segments
                .iter()
                .map(|s| (s.value, s.pieces.clone()))
                .collect::<Vec<_>>(),
            [(0, one(0..1))]
        );
        // A place inside the inserted bytes looks at the replaced place.
        assert_eq!(held.back(4..4), one(3..3));
    }

    #[test]
    fn a_deletion_hides_what_it_removed_and_the_bound_is_kept() {
        let text = "0123456789";
        let decorations =
            Decorations::new(text, Vec::new(), vec![mark(2..4), mark(6..8)], false).unwrap();
        let mut held = Held::new(decorations);
        // Delete 1..5.
        assert!(held.remember(shift(1, 5, 1)));
        assert_eq!(held.back(0..3), [0..1, 5..7]);
        assert_eq!(held.under(2), [1]);
        assert_eq!(held.step(0, true), Some(2));
        assert_eq!(
            held.step(2, true),
            Some(2),
            "one mark is left: the step wraps"
        );
        for _ in 1..DECORATION_PENDING_EDITS_MAX {
            assert!(held.remember(shift(0, 0, 0)));
        }
        assert!(!held.remember(shift(0, 0, 0)));
    }
}
