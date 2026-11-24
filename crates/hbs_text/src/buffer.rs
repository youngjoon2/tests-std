//! The editing buffer: one source text and one bounded history of snapshots.

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;

use crate::document::{
    ByteRange, Line, LineEnding, LineId, TextDocument, byte_order_mark, shape_line,
};

/// Edit state of one [`TextBuffer`].
///
/// It rises with every change of the buffer, also with undo and redo, so a state that was
/// left never comes back under its old revision. It is not a content hash and means nothing
/// in another buffer or process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);
impl std::fmt::Display for Revision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A reviewed edit either lost its basis or failed ordinary patch validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewedEditError {
    Stale {
        expected: Revision,
        current: Revision,
    },
    Patch(EditError),
}

/// One replacement: the bytes of `range` in the current snapshot become `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    pub range: ByteRange,
    pub text: String,
}

/// What an edit call did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    /// Whether the buffer went to another snapshot.
    pub changed: bool,
    /// The revision of the buffer after the call.
    pub revision: Revision,
}

/// Why an edit call was refused. A refused call changes nothing in the buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The range is reversed, reaches past the end of the current snapshot or does not lie
    /// on character boundaries.
    InvalidRange(ByteRange),
    /// Two patches of one call overlap; `first` does not start after `second`.
    Overlap { first: ByteRange, second: ByteRange },
    /// The lines of a [`TextBuffer::move_lines`] call, or the place they would move to, do
    /// not lie inside the current snapshot: `lines` is reversed or reaches past the last line,
    /// or `lines` shifted by `by` would start before the first line or end after the last
    /// one. The fields are the arguments as they were given. A call that is refused for this
    /// reason gets this error also when the buffer has no revision left.
    InvalidLines { lines: Range<usize>, by: isize },
    /// The buffer has no line id or no revision left to give.
    Exhausted,
}

/// The most history steps a buffer keeps.
pub const HISTORY_LIMIT: usize = 200;

/// The most snapshot bytes a buffer keeps in its history, whichever limit is reached first.
/// It counts the stored undo and redo snapshots, not the current one. When it is checked and
/// which steps go first is guarantee 4.4 of the description document.
pub const HISTORY_BYTES: usize = 64 * 1024 * 1024;

/// One source text with one bounded history. Every edit, whoever makes it, goes through
/// [`TextBuffer::apply`] or [`TextBuffer::apply_merged`], and a line move that keeps the ids
/// of the lines through [`TextBuffer::move_lines`], so raw edits and form edits share the
/// history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBuffer {
    document: Arc<TextDocument>,
    revision: Revision,
    /// One snapshot per undo step: the state before the step. Oldest first.
    undo: VecDeque<Arc<TextDocument>>,
    /// One snapshot per redo step: the state after the step. Farthest from the current state
    /// first, so the last one is where the next redo goes.
    redo: VecDeque<Arc<TextDocument>>,
    /// The smallest raw line id above every id this buffer has held. `None` when the ids are
    /// used up.
    next_id: Option<u64>,
}

impl TextBuffer {
    /// Starts a buffer at this document with an empty history. The ids of the document are
    /// kept as they are.
    pub fn new(document: TextDocument) -> TextBuffer {
        let next_id = document
            .lines()
            .iter()
            .map(|line| line.id.raw())
            .max()
            .map_or(Some(1), |highest| highest.checked_add(1));
        TextBuffer {
            document: Arc::new(document),
            revision: Revision(0),
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            next_id,
        }
    }

    /// The current snapshot. It is shared, not copied.
    pub fn snapshot(&self) -> Arc<TextDocument> {
        Arc::clone(&self.document)
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Apply the user's selected changes as one edit on the original revision.
    pub fn apply_at(
        &mut self,
        expected: Revision,
        patches: &[Patch],
    ) -> Result<EditOutcome, ReviewedEditError> {
        if self.revision != expected {
            return Err(ReviewedEditError::Stale {
                expected,
                current: self.revision,
            });
        }
        self.apply(patches).map_err(ReviewedEditError::Patch)
    }

    /// Applies all patches as one history step. The ranges refer to the current snapshot.
    pub fn apply(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError> {
        self.edit(patches, false)
    }

    /// Applies all patches like [`TextBuffer::apply`], but the change joins the newest
    /// history step, the one the next [`TextBuffer::undo`] goes back over, so one undo takes
    /// back the joined change as a whole. With no step to join (`can_undo()` is false) it is
    /// [`TextBuffer::apply`].
    pub fn apply_merged(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError> {
        self.edit(patches, true)
    }

    /// Moves the lines at `lines`, indices (from 0) into [`TextDocument::lines`] of the
    /// current snapshot, by `by` places as one history step: up when `by` is negative, down
    /// when it is positive. The contents of the lines change places; the line endings and the
    /// byte order mark stay where they are, and the lines keep their ids (guarantee 4.8 of the
    /// description document, which also names the one case in which an empty line goes).
    ///
    /// The arguments are checked first: a call outside the snapshot is
    /// [`EditError::InvalidLines`], whatever the revision. A call that moves nothing (`lines`
    /// empty or `by` zero) changes nothing and needs no revision. Only a call that moves lines
    /// can be [`EditError::Exhausted`], for want of a revision: a move gives no line a new id.
    pub fn move_lines(&mut self, lines: Range<usize>, by: isize) -> Result<EditOutcome, EditError> {
        let Some(moved) = moved_document(&self.document, lines, by)? else {
            return Ok(self.outcome(false));
        };
        self.commit(moved, false)
    }

    /// Goes back one history step and restores that snapshot together with its line ids.
    pub fn undo(&mut self) -> Result<EditOutcome, EditError> {
        self.step(Direction::Back)
    }

    /// Goes forward one history step and restores that snapshot together with its line ids.
    pub fn redo(&mut self) -> Result<EditOutcome, EditError> {
        self.step(Direction::Forward)
    }

    fn edit(&mut self, patches: &[Patch], merge: bool) -> Result<EditOutcome, EditError> {
        let Some(edited) = edit_document(&self.document, patches, self.next_id)? else {
            return Ok(self.outcome(false));
        };
        let outcome = self.commit(edited.document, merge)?;
        self.next_id = edited.next_id;
        Ok(outcome)
    }

    /// Makes `document` the current snapshot as a new history step, or as part of the newest
    /// one when `merge` is set and there is one. Refused, with nothing changed, when the
    /// buffer has no revision left.
    fn commit(&mut self, document: TextDocument, merge: bool) -> Result<EditOutcome, EditError> {
        let revision = self.next_revision()?;
        let previous = std::mem::replace(&mut self.document, Arc::new(document));
        self.revision = revision;
        self.redo.clear();
        // Joining keeps the newest undo step and its snapshot, the state before that step;
        // the state this call left is inside the step and is not kept.
        if !(merge && self.can_undo()) {
            keep(&mut self.undo, previous);
            while self.undo.len() + self.redo.len() > HISTORY_LIMIT {
                if self.undo.pop_front().is_none() {
                    break;
                }
            }
        }
        self.bound_bytes();
        Ok(self.outcome(true))
    }

    fn step(&mut self, direction: Direction) -> Result<EditOutcome, EditError> {
        let next_revision = self.next_revision();
        let (from, to) = match direction {
            Direction::Back => (&mut self.undo, &mut self.redo),
            Direction::Forward => (&mut self.redo, &mut self.undo),
        };
        let Some(target) = from.back().map(Arc::clone) else {
            return Ok(EditOutcome {
                changed: false,
                revision: self.revision,
            });
        };
        let revision = next_revision?;
        from.pop_back();
        let left = std::mem::replace(&mut self.document, target);
        keep(to, left);
        self.revision = revision;
        self.bound_bytes();
        Ok(self.outcome(true))
    }

    /// Drops steps while the stored snapshots hold more than `HISTORY_BYTES`: undo steps,
    /// oldest first, then redo steps, farthest first.
    fn bound_bytes(&mut self) {
        let mut stored = self
            .undo
            .iter()
            .chain(&self.redo)
            .map(|document| document.as_bytes().len())
            .fold(0usize, usize::saturating_add);
        while stored > HISTORY_BYTES {
            let Some(dropped) = self.undo.pop_front().or_else(|| self.redo.pop_front()) else {
                break;
            };
            stored = stored.saturating_sub(dropped.as_bytes().len());
        }
    }

    fn next_revision(&self) -> Result<Revision, EditError> {
        self.revision
            .0
            .checked_add(1)
            .map(Revision)
            .ok_or(EditError::Exhausted)
    }

    fn outcome(&self, changed: bool) -> EditOutcome {
        EditOutcome {
            changed,
            revision: self.revision,
        }
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Back,
    Forward,
}

/// Stores the snapshot as the newest step of one side of the history. A snapshot that alone
/// holds more than `HISTORY_BYTES` is not stored, and as undo and redo go one step at a time,
/// no step beyond it on that side stays either.
fn keep(side: &mut VecDeque<Arc<TextDocument>>, snapshot: Arc<TextDocument>) {
    if snapshot.as_bytes().len() > HISTORY_BYTES {
        side.clear();
    } else {
        side.push_back(snapshot);
    }
}

/// The result of an edit that changed bytes.
struct Edited {
    document: TextDocument,
    next_id: Option<u64>,
}

/// Applies the patches to a copy of `document`. `None` when the bytes do not change.
///
/// The bytes of the whole call are compared, not those of each patch: a call whose patches
/// together leave the bytes as they were changes nothing, the line ids included, also where
/// the patches made one at a time would each change bytes and ids (guarantee 4.2 number 5, the
/// second exception of 4.3 number 8).
fn edit_document(
    document: &TextDocument,
    patches: &[Patch],
    next_id: Option<u64>,
) -> Result<Option<Edited>, EditError> {
    for patch in patches {
        if document.text(patch.range).is_none() {
            return Err(EditError::InvalidRange(patch.range));
        }
    }
    // In document order. The sort is stable, so insertions at one position keep the order
    // they were given in, and an insertion sorts before a replacement starting there.
    let mut order: Vec<&Patch> = patches.iter().collect();
    order.sort_by_key(|patch| (patch.range.start, patch.range.end));
    // If a range overlaps an earlier one, it overlaps the earlier one that reaches farthest.
    let mut farthest: Option<ByteRange> = None;
    for patch in &order {
        if let Some(earlier) = farthest {
            if overlap(earlier, patch.range) {
                return Err(EditError::Overlap {
                    first: earlier,
                    second: patch.range,
                });
            }
            if patch.range.end > earlier.end {
                farthest = Some(patch.range);
            }
        } else {
            farthest = Some(patch.range);
        }
    }
    let before = document.as_str();
    let mut text = String::with_capacity(before.len());
    let mut cursor = 0;
    for patch in &order {
        text.push_str(&before[cursor..patch.range.start]);
        text.push_str(&patch.text);
        cursor = patch.range.end;
    }
    text.push_str(&before[cursor..]);
    if text == before {
        return Ok(None);
    }
    let (lines, next_id) = edited_lines(document, &order, &text, next_id)?;
    let bom = byte_order_mark(&text);
    Ok(Some(Edited {
        document: TextDocument::from_parts(text, bom, lines),
        next_id,
    }))
}

/// Guarantee 4.2 number 7 of the description document.
fn overlap(a: ByteRange, b: ByteRange) -> bool {
    a.start < b.end && b.start < a.end
}

/// The document after moving the lines at `lines` of `document` by `by` places (guarantee 4.8
/// of the description document). `None` when the call moves nothing.
///
/// Only the positions from the first to the last line that changes place are rewritten: each
/// gets the content of the line that goes there and keeps its own line ending. As contents
/// hold no line feed, every such position is one line of the result, and that line has the id
/// of the line whose content it holds. The one exception is the last position of a document
/// that does not end with a line ending: an empty content there leaves no byte, so no line.
fn moved_document(
    document: &TextDocument,
    lines: Range<usize>,
    by: isize,
) -> Result<Option<TextDocument>, EditError> {
    let all = document.lines();
    let count = all.len();
    let shifted = (
        lines.start.checked_add_signed(by),
        lines.end.checked_add_signed(by),
    );
    let (Some(to_start), Some(to_end)) = shifted else {
        return Err(EditError::InvalidLines { lines, by });
    };
    if lines.start > lines.end || lines.end > count || to_end > count {
        return Err(EditError::InvalidLines { lines, by });
    }
    if lines.is_empty() || by == 0 {
        return Ok(None);
    }
    // The positions `top..bottom` hold the moved lines and the lines they pass, before the
    // move and after it. `order[k]` is the old position of the line that goes to position `top + k`: the
    // run turns so that the lines at its top go to its bottom. Going up, those are the passed
    // lines; going down, the moved ones.
    let top = lines.start.min(to_start);
    let bottom = lines.end.max(to_end);
    let mut order: Vec<usize> = (top..bottom).collect();
    order.rotate_left(if by < 0 {
        lines.start - to_start
    } else {
        lines.len()
    });

    let before = document.as_str();
    let content = |at: usize| &before[all[at].content.start..all[at].content.end];
    let ending = |at: usize| &before[all[at].content.end..all[at].range.end];
    let first = &all[top];
    let mut text = String::with_capacity(before.len());
    // The byte order mark, if the run starts at the first line, is before its content.
    text.push_str(&before[..first.content.start]);
    for (at, &from) in (top..bottom).zip(&order) {
        text.push_str(content(from));
        text.push_str(ending(at));
    }
    text.push_str(&before[all[bottom - 1].range.end..]);

    let mut result: Vec<Line> = Vec::with_capacity(count);
    result.extend_from_slice(&all[..top]);
    let mut start = first.range.start;
    let mut end = first.content.start;
    for (at, &from) in (top..bottom).zip(&order) {
        end += content(from).len() + ending(at).len();
        if end > start {
            result.push(shape_line(
                &text[start..end],
                start,
                result.len() + 1,
                all[from].id,
            ));
        }
        start = end;
    }
    // A position without bytes is only the last one, so the lines after the run, which keep
    // their bytes at their offsets, keep their numbers too.
    result.extend_from_slice(&all[bottom..]);
    let bom = byte_order_mark(&text);
    Ok(Some(TextDocument::from_parts(text, bom, result)))
}

/// A line of an intermediate text while the patches are applied. Its offsets count from the
/// end of that text, so applying a patch before it does not move them.
struct Pending {
    start: usize,
    end: usize,
    /// Whether the line ends with a line feed.
    ended: bool,
    /// `None` for a line that gets a new id.
    id: Option<LineId>,
}

/// The lines a patch touches (guarantee 4.3) in one intermediate text, as one run.
struct Touched {
    /// The id of the first touched line.
    id: Option<LineId>,
    start: usize,
    end: usize,
    /// Whether the last touched line ends with a line feed.
    ended: bool,
}

/// The lines of `text`, the result of applying `order` (non-overlapping, in document order)
/// to `document`, with their ids.
///
/// Guarantee 4.3 number 8: the ids are those of applying the patches one at a time from the
/// back of the document. So the patches go from the last to the first. It is called only for a
/// call that changes the bytes (`edit_document`). The lines that start before the current
/// patch are still the lines of `document` (`head`); the lines after it are kept on a stack,
/// nearest on top, with offsets from the end of the intermediate text.
/// A patch touches only lines at the top of the stack. New ids are handed out at the end, in
/// line order.
fn edited_lines(
    document: &TextDocument,
    order: &[&Patch],
    text: &str,
    next_id: Option<u64>,
) -> Result<(Vec<Line>, Option<u64>), EditError> {
    let original = document.as_bytes();
    let lines = document.lines();
    let mut head = lines.len();
    let mut stack: Vec<Pending> = Vec::new();
    // The length of the intermediate text: `document` with the patches after this one.
    let mut length = original.len();
    for patch in order.iter().rev() {
        let ByteRange { start, end } = patch.range;
        let inserted = patch.text.as_str();
        // Every line that reaches past the start of the patch leaves the head, and so does a
        // last line without ending that the patch may continue.
        while let Some(line) = head.checked_sub(1).and_then(|last| lines.get(last)) {
            let reaches = line.range.end > start
                || (line.range.end == start && line.ending == LineEnding::None);
            if !reaches {
                break;
            }
            head -= 1;
            stack.push(Pending {
                start: length - line.range.start,
                end: length - line.range.end,
                ended: line.ending != LineEnding::None,
                id: Some(line.id),
            });
        }
        // The lines the patch range overlaps.
        let mut touched: Option<Touched> = None;
        while let Some(top) = stack.last() {
            let range = ByteRange {
                start: length - top.start,
                end: length - top.end,
            };
            if !overlap(patch.range, range) {
                break;
            }
            touched = Some(Touched {
                id: touched.as_ref().map_or(top.id, |run| run.id),
                start: touched.as_ref().map_or(range.start, |run| run.start),
                end: range.end,
                ended: top.ended,
            });
            stack.pop();
        }
        // The line that starts where a removing patch ends joins the text before it, unless a
        // line feed still comes right before it. The bytes before the patch are those of
        // `document`.
        if start < end
            && let Some(run) = touched.as_mut()
            && let Some(top) = stack.last()
            && length - top.start == end
        {
            let starts_line = match inserted.as_bytes().last() {
                Some(&last) => last == b'\n',
                None => start == 0 || original.get(start - 1) == Some(&b'\n'),
            };
            if !starts_line {
                run.end = length - top.end;
                run.ended = top.ended;
                stack.pop();
            }
        }
        match touched {
            Some(run) => {
                // The result of the run: its bytes before the patch (no line feed), the
                // inserted text, and its bytes after the patch (a line feed at the end, if
                // any). The first result line keeps the id of the first touched line.
                let after = run.end - end;
                let pieces = split(start - run.start, inserted, after, run.ended && after > 0);
                push_lines(&mut stack, length - run.end, &pieces, run.id);
            }
            None => {
                // An insertion at a line boundary or at the end of the text: no line is
                // touched, and the lines around it keep their ids on the lines that hold
                // their bytes.
                let continued = stack
                    .last()
                    .filter(|top| !top.ended && length - top.end == start)
                    .map(|top| (top.start - top.end, top.id));
                if let Some((last_len, id)) = continued {
                    // The last line has no ending and the text continues it.
                    stack.pop();
                    let pieces = split(last_len, inserted, 0, false);
                    push_lines(&mut stack, length - start, &pieces, id);
                } else {
                    let complete = inserted.rfind('\n').map_or(0, |at| at + 1);
                    let rest = inserted.len() - complete;
                    let mut boundary = length - start;
                    if rest > 0 {
                        match stack.last_mut().filter(|top| length - top.start == start) {
                            // The line that starts here holds the rest of the text.
                            Some(next) => next.start += rest,
                            None => stack.push(Pending {
                                start: boundary + rest,
                                end: boundary,
                                ended: false,
                                id: None,
                            }),
                        }
                        boundary += rest;
                    }
                    let pieces = split(0, &inserted[..complete], 0, false);
                    push_lines(&mut stack, boundary, &pieces, None);
                }
            }
        }
        length = length - (end - start) + inserted.len();
    }
    let mut next_id = next_id;
    let mut result: Vec<Line> = lines[..head].to_vec();
    result.reserve(stack.len());
    for pending in stack.iter().rev() {
        let id = match pending.id {
            Some(id) => id,
            None => {
                let raw = next_id.ok_or(EditError::Exhausted)?;
                next_id = raw.checked_add(1);
                LineId::from_raw(raw)
            }
        };
        let start = length - pending.start;
        let piece = &text[start..length - pending.end];
        result.push(shape_line(piece, start, result.len() + 1, id));
    }
    Ok((result, next_id))
}

/// The lengths of the lines of `before` bytes without a line feed, then `inserted`, then
/// `after` bytes, and whether each ends with a line feed. `after_ended` tells whether the
/// `after` bytes end with one; they hold no other.
fn split(before: usize, inserted: &str, after: usize, after_ended: bool) -> Vec<(usize, bool)> {
    let mut pieces = Vec::new();
    let mut current = before;
    for piece in inserted.split_inclusive('\n') {
        current += piece.len();
        if piece.ends_with('\n') {
            pieces.push((current, true));
            current = 0;
        }
    }
    current += after;
    if current > 0 {
        pieces.push((current, after_ended));
    }
    pieces
}

/// Pushes the lines `pieces`, which end at `end` (counted from the end of the text), on the
/// stack, so that the first is on top. The first gets `first_id`, the others new ids.
fn push_lines(
    stack: &mut Vec<Pending>,
    end: usize,
    pieces: &[(usize, bool)],
    first_id: Option<LineId>,
) {
    let mut end = end;
    for (index, &(len, ended)) in pieces.iter().enumerate().rev() {
        stack.push(Pending {
            start: end + len,
            end,
            ended,
            id: if index == 0 { first_id } else { None },
        });
        end += len;
    }
}

#[cfg(test)]
mod tests {
    //! `EditError::Exhausted` (4.4 number 11, 4.8 number 10): ids and revisions are `u64`, so
    //! these cases start a buffer at the end of their range, which only this crate can do.

    use std::ops::Range;

    use super::{EditError, EditOutcome, Patch, Revision, TextBuffer};
    use crate::document::{ByteRange, Line, LineId, TextDocument};

    fn patch(start: usize, end: usize, text: &str) -> Patch {
        Patch {
            range: ByteRange { start, end },
            text: text.to_owned(),
        }
    }

    /// The parsed document of `text` with these raw ids, in line order.
    fn with_ids(text: &str, raw: &[u64]) -> TextDocument {
        let parsed = TextDocument::parse(text.as_bytes()).expect("the test text is UTF-8");
        assert_eq!(parsed.lines().len(), raw.len());
        let lines = parsed
            .lines()
            .iter()
            .zip(raw)
            .map(|(line, &raw)| Line {
                id: LineId::from_raw(raw),
                ..line.clone()
            })
            .collect();
        TextDocument::from_parts(text.to_owned(), parsed.bom(), lines)
    }

    #[test]
    fn a_buffer_with_the_last_id_in_use_refuses_an_edit_that_needs_a_new_one() {
        let mut buffer = TextBuffer::new(with_ids("a\nb\n", &[3, u64::MAX]));
        let before = buffer.clone();
        assert_eq!(
            buffer.apply(&[patch(2, 2, "x\n")]),
            Err(EditError::Exhausted)
        );
        assert_eq!(
            buffer.apply_merged(&[patch(0, 0, "x\n")]),
            Err(EditError::Exhausted)
        );
        assert_eq!(buffer, before);
        // An edit that keeps every line needs no id.
        assert!(
            buffer
                .apply(&[patch(0, 1, "y")])
                .is_ok_and(|outcome| outcome.changed)
        );
    }

    #[test]
    fn the_last_id_is_given_once() {
        let mut buffer = TextBuffer::new(with_ids("a\n", &[u64::MAX - 1]));
        let before = buffer.clone();
        // Two new lines need two ids; one is left.
        assert_eq!(
            buffer.apply(&[patch(2, 2, "x\ny\n")]),
            Err(EditError::Exhausted)
        );
        assert_eq!(buffer, before);
        assert!(
            buffer
                .apply(&[patch(2, 2, "x\n")])
                .is_ok_and(|outcome| outcome.changed)
        );
        assert_eq!(buffer.snapshot().lines()[1].id, LineId::from_raw(u64::MAX));
        assert_eq!(
            buffer.apply(&[patch(4, 4, "y\n")]),
            Err(EditError::Exhausted)
        );
    }

    #[test]
    fn a_buffer_at_the_last_revision_refuses_every_move_and_answers_no_change() {
        let mut buffer = TextBuffer::new(with_ids("a\n", &[1]));
        assert!(buffer.apply(&[patch(0, 1, "b")]).is_ok());
        assert!(buffer.apply(&[patch(0, 1, "c")]).is_ok());
        assert!(buffer.undo().is_ok());
        buffer.revision = Revision(u64::MAX);
        let before = buffer.clone();
        assert_eq!(buffer.apply(&[patch(0, 1, "d")]), Err(EditError::Exhausted));
        assert_eq!(
            buffer.apply_merged(&[patch(0, 1, "d")]),
            Err(EditError::Exhausted)
        );
        assert_eq!(buffer.undo(), Err(EditError::Exhausted));
        assert_eq!(buffer.redo(), Err(EditError::Exhausted));
        assert_eq!(buffer, before);
        // A call that changes nothing needs no revision.
        assert!(
            buffer
                .apply(&[patch(0, 1, "b")])
                .is_ok_and(|outcome| !outcome.changed)
        );
    }

    /// 4.8 number 10 and the order of its two refusals. At the last revision a call that moves
    /// lines is `Exhausted` and a call that moves nothing is no change. A call outside the
    /// snapshot is `InvalidLines` there too, where both refusals hold: the arguments are
    /// checked first. Every call leaves the buffer as it was, history included.
    #[test]
    fn at_the_last_revision_a_move_is_exhausted_and_a_call_outside_the_lines_is_invalid_lines() {
        let mut buffer = TextBuffer::new(with_ids("a\nb\nc\n", &[1, 2, 3]));
        assert!(buffer.apply(&[patch(0, 1, "x")]).is_ok());
        assert!(buffer.apply(&[patch(0, 1, "y")]).is_ok());
        assert!(buffer.undo().is_ok());
        assert!(buffer.can_undo() && buffer.can_redo());
        buffer.revision = Revision(u64::MAX);
        let before = buffer.clone();
        let moving: [(Range<usize>, isize); 4] = [(1..2, -1), (0..1, 1), (0..2, 1), (0..1, 2)];
        for (lines, by) in moving {
            assert_eq!(
                buffer.move_lines(lines.clone(), by),
                Err(EditError::Exhausted),
                "lines {lines:?} by {by}"
            );
            assert_eq!(buffer, before, "lines {lines:?} by {by}");
        }
        let nothing: [(Range<usize>, isize); 4] = [(0..3, 0), (1..1, -1), (3..3, -3), (0..0, 0)];
        for (lines, by) in nothing {
            assert_eq!(
                buffer.move_lines(lines.clone(), by),
                Ok(EditOutcome {
                    changed: false,
                    revision: Revision(u64::MAX)
                }),
                "lines {lines:?} by {by}"
            );
            assert_eq!(buffer, before, "lines {lines:?} by {by}");
        }
        let outside: [(Range<usize>, isize); 8] = [
            (0..1, -1),
            (2..3, 1),
            (1..4, -1),
            // Reversed: written as a struct, as the range syntax for it is refused by clippy.
            (Range { start: 2, end: 1 }, 0),
            (4..4, 0),
            (0..1, isize::MAX),
            (2..3, isize::MIN),
            (usize::MAX..usize::MAX, isize::MIN),
        ];
        for (lines, by) in outside {
            assert_eq!(
                buffer.move_lines(lines.clone(), by),
                Err(EditError::InvalidLines {
                    lines: lines.clone(),
                    by
                }),
                "lines {lines:?} by {by}"
            );
            assert_eq!(buffer, before, "lines {lines:?} by {by}");
        }
    }

    /// 4.8 numbers 6, 7 and 10: a move gives no line a new id, so a buffer that has none left
    /// still moves lines, also when an empty line goes, and still refuses an edit that needs
    /// one.
    #[test]
    fn a_move_needs_no_line_id_so_a_buffer_without_one_left_still_moves() {
        let raw = |buffer: &TextBuffer| -> Vec<LineId> {
            buffer
                .snapshot()
                .lines()
                .iter()
                .map(|line| line.id)
                .collect()
        };
        let mut buffer = TextBuffer::new(with_ids("a\n\nc", &[3, u64::MAX, 5]));
        assert_eq!(
            buffer.apply(&[patch(0, 0, "x\n")]),
            Err(EditError::Exhausted)
        );
        assert!(
            buffer
                .move_lines(0..1, 1)
                .is_ok_and(|outcome| outcome.changed)
        );
        assert_eq!(buffer.snapshot().as_bytes(), b"\na\nc");
        assert_eq!(
            raw(&buffer),
            [u64::MAX, 3, 5].map(LineId::from_raw).to_vec()
        );
        // The empty line goes to the last place, which has no line ending: it goes.
        assert!(
            buffer
                .move_lines(0..1, 2)
                .is_ok_and(|outcome| outcome.changed)
        );
        assert_eq!(buffer.snapshot().as_bytes(), b"a\nc\n");
        assert_eq!(raw(&buffer), [3, 5].map(LineId::from_raw).to_vec());
        assert_eq!(
            buffer.apply(&[patch(0, 0, "x\n")]),
            Err(EditError::Exhausted)
        );
    }
}
