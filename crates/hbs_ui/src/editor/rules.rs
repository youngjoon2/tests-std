//! The editing rules of `hbs_ui.md` 46.7 as byte edits: which replacements an action means
//! and where the selection goes afterwards. Pure functions over the source the widget holds;
//! the widget sends what they return to its host.
use super::text::{
    self, NewText, first_offset, is_caret_place, line_break_at, next_place, previous_place,
    row_end, row_ending, row_of, row_start, row_text,
};
use super::{EditKind, EditorError, EditorOptions, EditorSource, LineMove, Selection, TextEdit};
use gpui::SharedString;
use std::ops::Range;

/// What an action asks the host for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Plan {
    pub edits: Vec<TextEdit>,
    pub kind: EditKind,
    pub selection_after: Selection,
    /// A deletion of one scalar by `DeleteBackward` (`Some(true)`) or `DeleteForward`
    /// (`Some(false)`), the only deletions a typing run joins (46.7 `continues`).
    pub one_scalar: Option<bool>,
    /// The rows a `MoveLines` plan moves and the direction (contract 28, `hbs_ui.md` 28.10);
    /// `None` for every other plan.
    pub line_move: Option<LineMove>,
    /// The owner asked for it with `edit` (contract 28: it closes the menu whatever its kind,
    /// and it asks for no completions).
    pub owner: bool,
}

fn edit(range: Range<usize>, text: impl Into<SharedString>) -> TextEdit {
    TextEdit {
        range,
        text: text.into(),
    }
}

fn plan(
    source: &dyn EditorSource,
    edits: Vec<TextEdit>,
    kind: EditKind,
    selection: Selection,
) -> Option<Plan> {
    if edits.is_empty() {
        return None;
    }
    let after = NewText {
        source,
        edits: &edits,
    };
    let selection_after = Selection {
        anchor: after.caret_place_near(selection.anchor),
        head: after.caret_place_near(selection.head),
    };
    Some(Plan {
        edits,
        kind,
        selection_after,
        one_scalar: None,
        line_move: None,
        owner: false,
    })
}

/// Replaces the selection with `text` (typed text, a commit, a paste, a line break); the caret
/// goes after the inserted text. Nothing when both are empty (A1.6).
pub(super) fn replace(
    source: &dyn EditorSource,
    range: Range<usize>,
    text: &str,
    kind: EditKind,
) -> Option<Plan> {
    if range.is_empty() && text.is_empty() {
        return None;
    }
    let caret = Selection::caret(range.start + text.len());
    plan(source, vec![edit(range, text.to_owned())], kind, caret)
}

/// `InsertLineBreak`: the line break of the document and the leading spaces and tabs of the row
/// of the selection start that lie before that start.
pub(super) fn line_break(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
) -> Option<Plan> {
    let range = selection.range();
    let row = row_of(source, range.start);
    let start = row_start(source, row);
    let content = row_text(source, row);
    let before = &content[..(range.start - start).min(content.len())];
    let indent_len = before.len() - before.trim_start_matches([' ', '\t']).len();
    let text = format!(
        "{}{}",
        line_break_at(source, options, range.start),
        &before[..indent_len]
    );
    replace(source, range, &text, EditKind::LineBreak)
}

/// `Paste`: every CRLF and LF of the clipboard text becomes the line break of the document at
/// the insertion offset; a lone CR and every other character stay.
pub(super) fn paste(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
    clipboard: &str,
) -> Option<Plan> {
    let range = selection.range();
    let line_break = line_break_at(source, options, range.start);
    let mut text = String::with_capacity(clipboard.len());
    let mut rest = clipboard;
    while let Some(at) = rest.find('\n') {
        let line = &rest[..at];
        text.push_str(line.strip_suffix('\r').unwrap_or(line));
        text.push_str(line_break);
        rest = &rest[at + 1..];
    }
    text.push_str(rest);
    replace(source, range, &text, EditKind::Paste)
}

/// `DeleteBackward`, `DeleteForward`: the selection, else one scalar or a whole ending.
pub(super) fn delete(
    source: &dyn EditorSource,
    selection: Selection,
    backward: bool,
) -> Option<Plan> {
    let range = selection.range();
    if !range.is_empty() {
        return replace(source, range, "", EditKind::Delete);
    }
    let caret = range.start;
    let range = if backward {
        previous_place(source, caret)..caret
    } else {
        caret..next_place(source, caret)
    };
    let mut plan = replace(source, range.clone(), "", EditKind::Delete)?;
    if text::text_of(source, range).chars().count() == 1 {
        plan.one_scalar = Some(backward);
    }
    Some(plan)
}

/// `DeleteToPreviousWordStart`, `DeleteToNextWordEnd` (46.7, A1.11). A selection is deleted
/// as `DeleteBackward` deletes it.
pub(super) fn delete_word(
    source: &dyn EditorSource,
    selection: Selection,
    backward: bool,
) -> Option<Plan> {
    if !selection.is_empty() {
        return replace(source, selection.range(), "", EditKind::Delete);
    }
    let caret = selection.head;
    let row = row_of(source, caret);
    let start = row_start(source, row);
    let end = row_end(source, row);
    let range = if backward {
        if caret == start {
            // At a row start only the ending before it goes (nothing in the first row).
            previous_place(source, caret)..caret
        } else {
            let spaces = text::chars_before(source, caret)
                .take_while(|(at, c)| *at >= start && c.is_whitespace())
                .count();
            let target = if spaces >= 2 {
                text::chars_before(source, caret)
                    .take(spaces)
                    .last()
                    .map_or(caret, |(at, _)| at)
            } else {
                text::previous_word_start(source, caret).max(start)
            };
            target..caret
        }
    } else if caret == end {
        caret..next_place(source, caret)
    } else {
        let spaces: Vec<(usize, char)> = text::chars_after(source, caret)
            .take_while(|(at, c)| *at < end && c.is_whitespace())
            .collect();
        let target = match spaces.as_slice() {
            [.., (at, c)] if spaces.len() >= 2 => at + c.len_utf8(),
            _ => text::next_word_end(source, caret).min(end),
        };
        caret..target
    };
    replace(source, range, "", EditKind::Delete)
}

/// The rows an action works on (46.5, "touched rows"), first and last; `None` when only the
/// end row is touched.
pub(super) fn touched_rows(
    source: &dyn EditorSource,
    selection: Selection,
) -> Option<(usize, usize)> {
    let range = selection.range();
    let first = row_of(source, range.start);
    let mut last = row_of(source, range.end);
    if !range.is_empty() && last > first && range.end == row_start(source, last) {
        last -= 1;
    }
    let lines = source.line_count();
    if first >= lines {
        return None;
    }
    Some((first, last.min(lines - 1)))
}

/// Whether a row is blank (A1.7): empty, or only spaces and tabs.
fn is_blank(content: &str) -> bool {
    content.chars().all(|c| c == ' ' || c == '\t')
}

/// The leading spaces and tabs of a row, in bytes.
fn indent_len(content: &str) -> usize {
    content.len() - content.trim_start_matches([' ', '\t']).len()
}

/// Where an end goes when text is inserted at `points` (ascending offsets, `len` bytes each).
/// An end at an insertion point stays before it unless `after_at_point`.
fn through_inserts(end: usize, points: &[usize], len: usize, after_at_point: bool) -> usize {
    let shifted = points
        .iter()
        .filter(|&&point| point < end || (point == end && after_at_point))
        .count();
    end + shifted * len
}

/// Where an end goes when `deleted` ranges (ascending) are removed: an end inside a deleted
/// range or at either of its ends goes to its start.
fn through_deletes(end: usize, deleted: &[Range<usize>]) -> usize {
    let mut removed = 0;
    for range in deleted {
        if end >= range.end {
            if end == range.end {
                return range.start - removed;
            }
            removed += range.len();
        } else if end >= range.start {
            return range.start - removed;
        } else {
            break;
        }
    }
    end - removed
}

/// `Tab` with an empty selection: spaces from the caret to the next multiple of the indent
/// width, counted in scalars from the row's content start (A1.1: a `Typing` request).
pub(super) fn tab_spaces(
    source: &dyn EditorSource,
    options: &EditorOptions,
    caret: usize,
) -> Option<Plan> {
    let row = row_of(source, caret);
    let start = row_start(source, row);
    let content = row_text(source, row);
    let column = content[..(caret - start).min(content.len())]
        .chars()
        .count();
    let width = usize::from(options.indent_width());
    let spaces = " ".repeat(width - column % width);
    replace(source, caret..caret, &spaces, EditKind::Typing)
}

/// `Indent` (and `Tab` with a selection): one indent width of spaces at the content start of
/// every touched row that is not blank.
pub(super) fn indent(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
) -> Option<Plan> {
    let (first, last) = touched_rows(source, selection)?;
    let spaces = " ".repeat(usize::from(options.indent_width()));
    let points: Vec<usize> = (first..=last)
        .filter(|&row| !is_blank(row_text(source, row)))
        .map(|row| row_start(source, row))
        .collect();
    let edits = points
        .iter()
        .map(|&point| edit(point..point, spaces.clone()))
        .collect();
    let map = |end| through_inserts(end, &points, spaces.len(), false);
    let after = Selection {
        anchor: map(selection.anchor),
        head: map(selection.head),
    };
    plan(source, edits, EditKind::Indent, after)
}

/// `Outdent` and `Backtab`: up to one indent width of leading spaces, or one leading tab, off
/// every touched row, blank rows included.
pub(super) fn outdent(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
) -> Option<Plan> {
    let (first, last) = touched_rows(source, selection)?;
    let width = usize::from(options.indent_width());
    let deleted: Vec<Range<usize>> = (first..=last)
        .filter_map(|row| {
            let content = row_text(source, row);
            let len = if content.starts_with('\t') {
                1
            } else {
                (content.len() - content.trim_start_matches(' ').len()).min(width)
            };
            let start = row_start(source, row);
            (len > 0).then(|| start..start + len)
        })
        .collect();
    let edits = deleted
        .iter()
        .map(|range| edit(range.clone(), ""))
        .collect();
    let after = Selection {
        anchor: through_deletes(selection.anchor, &deleted),
        head: through_deletes(selection.head, &deleted),
    };
    plan(source, edits, EditKind::Outdent, after)
}

/// `ToggleComment` (46.7, A1.10, answer a to row 3).
pub(super) fn toggle_comment(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
) -> Result<Option<Plan>, EditorError> {
    let Some(prefix) = options.comment_prefix() else {
        return Err(EditorError::NoCommentPrefix);
    };
    let Some((first, last)) = touched_rows(source, selection) else {
        return Ok(None);
    };
    let rows: Vec<usize> = (first..=last)
        .filter(|&row| !is_blank(row_text(source, row)))
        .collect();
    if rows.is_empty() {
        return Ok(None);
    }
    let commented = rows.iter().all(|&row| {
        let content = row_text(source, row);
        content[indent_len(content)..].starts_with(prefix)
    });
    if commented {
        let deleted: Vec<Range<usize>> = rows
            .iter()
            .map(|&row| {
                let content = row_text(source, row);
                let at = indent_len(content);
                let mut len = prefix.len();
                if content[at + len..].starts_with(' ') {
                    len += 1;
                }
                let start = row_start(source, row) + at;
                start..start + len
            })
            .collect();
        let edits = deleted
            .iter()
            .map(|range| edit(range.clone(), ""))
            .collect();
        let after = Selection {
            anchor: through_deletes(selection.anchor, &deleted),
            head: through_deletes(selection.head, &deleted),
        };
        return Ok(plan(source, edits, EditKind::ToggleComment, after));
    }
    let column = rows
        .iter()
        .map(|&row| indent_len(row_text(source, row)))
        .min()
        .unwrap_or(0);
    let inserted = format!("{prefix} ");
    let points: Vec<usize> = rows
        .iter()
        .map(|&row| row_start(source, row) + column)
        .collect();
    let edits = points
        .iter()
        .map(|&point| edit(point..point, inserted.clone()))
        .collect();
    let range = selection.range();
    // A1.10: at an insertion point the range's start stays before the inserted text and its
    // end goes after it; a caret goes after it with the row's content (answer a to row 3).
    let map = |end: usize| {
        let after_at_point = selection.is_empty() || end == range.end;
        through_inserts(end, &points, inserted.len(), after_at_point)
    };
    let after = Selection {
        anchor: map(selection.anchor),
        head: map(selection.head),
    };
    Ok(plan(source, edits, EditKind::ToggleComment, after))
}

/// `MoveLinesUp`, `MoveLinesDown` (46.7, A1.2, answer d to row 3): one edit over the moved rows
/// and the neighbour row; the endings keep their places.
pub(super) fn move_lines(
    source: &dyn EditorSource,
    selection: Selection,
    up: bool,
) -> Option<Plan> {
    let (first, last) = touched_rows(source, selection)?;
    let lines = source.line_count();
    if (up && first == 0) || (!up && last + 1 >= lines) {
        return None;
    }
    let (top, bottom) = if up {
        (first - 1, last)
    } else {
        (first, last + 1)
    };
    // The contents in their new order, and the endings between them in their old order.
    let mut order: Vec<usize> = (first..=last).collect();
    if up {
        order.push(top);
    } else {
        order.insert(0, bottom);
    }
    let mut text = String::new();
    let mut new_starts = Vec::with_capacity(order.len());
    let start = row_start(source, top);
    for (index, &row) in order.iter().enumerate() {
        new_starts.push(start + text.len());
        text.push_str(row_text(source, row));
        if index + 1 < order.len() {
            text.push_str(row_ending(source, top + index));
        }
    }
    let range = start..row_end(source, bottom);
    // Where each moved row lands, as a row index of the new text.
    let landing = |row: usize| if up { row - 1 } else { row + 1 };
    let new_row_start = |row: usize| new_starts[row - top];
    // The row that follows the block after the move, as a row of the new text.
    let after_block = if up { last } else { last + 2 };
    let selection_range = selection.range();
    let map = |end: usize| {
        let row = row_of(source, end);
        if (first..=last).contains(&row) {
            new_row_start(landing(row)) + (end - row_start(source, row))
        } else if !selection.is_empty() && end == selection_range.end && row == last + 1 {
            // Answer d: an end at the content start of the row after the block follows the
            // block to the start of the row that comes after it now.
            if after_block <= bottom {
                new_row_start(after_block)
            } else {
                row_start(source, after_block)
            }
        } else {
            end
        }
    };
    let after = Selection {
        anchor: map(selection.anchor),
        head: map(selection.head),
    };
    // The moved block names its rows before the edit, so that a host can move the lines with
    // their identities instead of reading rows out of the replacement (contract 28).
    let line_move = LineMove {
        rows: u32::try_from(first).ok()?..u32::try_from(last + 1).ok()?,
        by: if up { -1 } else { 1 },
    };
    let mut moved = plan(source, vec![edit(range, text)], EditKind::MoveLines, after)?;
    moved.line_move = Some(line_move);
    Some(moved)
}

/// `DuplicateLinesUp`, `DuplicateLinesDown`: a copy of the touched rows above or below them;
/// the selection ends on the copy in the direction of the action.
pub(super) fn duplicate_lines(
    source: &dyn EditorSource,
    options: &EditorOptions,
    selection: Selection,
    up: bool,
) -> Option<Plan> {
    let (first, last) = touched_rows(source, selection)?;
    let block_start = row_start(source, first);
    let block_end = row_end(source, last) + row_ending(source, last).len();
    let block = text::text_of(source, block_start..block_end);
    let (point, inserted, copy_start) = if !row_ending(source, last).is_empty() {
        if up {
            (block_start, block, block_start)
        } else {
            (block_end, block, block_end)
        }
    } else {
        let line_break = line_break_at(source, options, block_end);
        if up {
            (block_start, format!("{block}{line_break}"), block_start)
        } else {
            (
                block_end,
                format!("{line_break}{block}"),
                block_end + line_break.len(),
            )
        }
    };
    let map = |end: usize| copy_start + (end - block_start);
    let after = Selection {
        anchor: map(selection.anchor),
        head: map(selection.head),
    };
    plan(
        source,
        vec![edit(point..point, inserted)],
        EditKind::DuplicateLines,
        after,
    )
}

/// `SelectAll`: the whole text after a byte order mark, forward (A1.3).
pub(super) fn select_all(source: &dyn EditorSource) -> Selection {
    Selection {
        anchor: first_offset(source),
        head: source.len(),
    }
}

/// The owner's edits checked as 46.9 orders it: positions, then order, then the selection
/// after, which must be a caret place of the text after the edits.
pub(super) fn check_owner_edits(
    source: &dyn EditorSource,
    edits: &[TextEdit],
    selection_after: Option<Selection>,
) -> Result<Selection, EditorError> {
    if edits.iter().any(|edit| {
        !is_caret_place(source, edit.range.start) || !is_caret_place(source, edit.range.end)
    }) {
        return Err(EditorError::PositionOutOfRange);
    }
    let mut end = 0;
    for edit in edits {
        if edit.range.start > edit.range.end || edit.range.start < end {
            return Err(EditorError::Overlap);
        }
        end = edit.range.end;
    }
    let after = NewText { source, edits };
    match selection_after {
        Some(selection) => {
            if after.is_caret_place(selection.anchor) && after.is_caret_place(selection.head) {
                Ok(selection)
            } else {
                Err(EditorError::PositionOutOfRange)
            }
        }
        None => {
            let shift: isize = edits
                .iter()
                .map(|edit| edit.text.len() as isize - edit.range.len() as isize)
                .sum();
            let last = edits.last().map_or(0, |edit| edit.range.end);
            let end = last.saturating_add_signed(shift);
            Ok(Selection::caret(after.caret_place_near(end)))
        }
    }
}
