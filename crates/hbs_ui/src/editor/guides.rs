//! The indent guides of the document editor (contract change UXR-C2, ADR 0071 decision 3;
//! `ux.md` 4.6 「들여쓰기 안내선」; package UXR-NAV; `hbs_ui.md` 46.31).
//!
//! A row's indent is the width of its leading spaces and tabs in columns (a tab goes on to the
//! next stop of [`EDITOR_TAB_COLUMNS`], as it is drawn). A guide stands at each multiple of the
//! indent width the owner gave that is less than the row's indent. A blank row (empty or only
//! spaces and tabs) takes the smaller indent of the nearest rows above and below that have text,
//! looked for within [`GUIDE_SCAN_ROWS`] rows. The guide of the block the caret is in (the
//! deepest guide less than the caret row's indent, along the rows around the caret whose indent
//! is greater than it) is the active one. Only the rows asked for are read, so the work does not
//! grow with the document (PF-2). The guides read the text alone: no syntax, no analysis.

use std::ops::Range;

use super::EDITOR_TAB_COLUMNS;

/// How far a blank row looks up and down for a row with text, and how far the caret's block is
/// followed from the caret's row ([출발점], package UXR-NAV). Past it a blank row takes no
/// guide and the active block ends: a bound so that drawing does not walk the document.
pub const GUIDE_SCAN_ROWS: usize = 200;

/// The width in columns of the leading spaces and tabs of `content`; `None` when the row has
/// nothing else (blank).
pub(crate) fn indent_columns(content: &str) -> Option<usize> {
    let mut columns = 0usize;
    for c in content.chars() {
        match c {
            ' ' => columns += 1,
            '\t' => columns = (columns / EDITOR_TAB_COLUMNS + 1) * EDITOR_TAB_COLUMNS,
            _ => return Some(columns),
        }
    }
    None
}

/// The indent of each row of `rows`, a blank row taking the smaller indent of the nearest rows
/// with text above and below it (within [`GUIDE_SCAN_ROWS`]; `0` when none is found on a side).
/// `text` gives the content of a row; `total` is the number of rows.
pub(crate) fn row_indents<'t>(
    rows: Range<usize>,
    total: usize,
    text: impl Fn(usize) -> &'t str,
) -> Vec<usize> {
    let indent = |row: usize| indent_columns(text(row));
    let above = |row: usize| {
        (row.saturating_sub(GUIDE_SCAN_ROWS)..row)
            .rev()
            .find_map(indent)
            .unwrap_or(0)
    };
    let below = |row: usize| {
        (row + 1..total.min(row + 1 + GUIDE_SCAN_ROWS))
            .find_map(indent)
            .unwrap_or(0)
    };
    rows.map(|row| indent(row).unwrap_or_else(|| above(row).min(below(row))))
        .collect()
}

/// The columns of the guides of a row whose indent is `indent`, with indent width `width`:
/// every multiple of `width` below `indent`.
pub(crate) fn guide_columns(indent: usize, width: usize) -> impl Iterator<Item = usize> {
    (0..indent).step_by(width.max(1))
}

/// The active guide: its column and the rows of its block, from the caret's row `caret`. `None`
/// when the caret's row is not indented. The block is the rows around `caret` whose indent is
/// greater than the column, followed at most [`GUIDE_SCAN_ROWS`] rows each way.
pub(crate) fn active_block<'t>(
    caret: usize,
    total: usize,
    width: usize,
    text: impl Fn(usize) -> &'t str + Copy,
) -> Option<(usize, Range<usize>)> {
    let width = width.max(1);
    let indent_of = |row: usize| row_indents(row..row + 1, total, text).first().copied();
    let indent = indent_of(caret)?;
    if indent == 0 {
        return None;
    }
    let column = (indent - 1) / width * width;
    let inside = |row: usize| indent_of(row).is_some_and(|found| found > column);
    let mut start = caret;
    while start > 0 && caret - start < GUIDE_SCAN_ROWS && inside(start - 1) {
        start -= 1;
    }
    let mut end = caret + 1;
    while end < total && end - caret < GUIDE_SCAN_ROWS && inside(end) {
        end += 1;
    }
    Some((column, start..end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<&str> {
        text.split('\n').collect()
    }

    /// Spaces count one column, a tab goes on to the next stop of four, a blank row has none.
    /// Catches a tab counted as one column, a blank row taken as indent 0.
    #[test]
    fn the_indent_is_the_leading_width_in_columns() {
        assert_eq!(indent_columns("  x"), Some(2));
        assert_eq!(indent_columns("\tx"), Some(4));
        assert_eq!(indent_columns("  \tx"), Some(4));
        assert_eq!(indent_columns("x"), Some(0));
        assert_eq!(indent_columns("   "), None);
        assert_eq!(indent_columns(""), None);
    }

    /// A blank row takes the smaller of its neighbours with text; the guides are the multiples
    /// of the width below the indent. Catches a blank row breaking the guide, the larger
    /// neighbour taken, a guide at the indent itself.
    #[test]
    fn a_blank_row_joins_the_guides_of_the_rows_around_it() {
        let text = rows("test A\n  x\n\n    y\n  z\nb");
        let at = |row: usize| text[row];
        assert_eq!(row_indents(0..6, 6, at), [0, 2, 2, 4, 2, 0]);
        assert_eq!(guide_columns(4, 2).collect::<Vec<_>>(), [0, 2]);
        assert_eq!(guide_columns(2, 2).collect::<Vec<_>>(), [0]);
        assert_eq!(guide_columns(0, 2).count(), 0);
        assert_eq!(guide_columns(3, 2).collect::<Vec<_>>(), [0, 2]);
    }

    /// The active guide is the deepest one below the caret row's indent, over the rows around
    /// the caret that are deeper than it; at indent 0 there is none. Catches the guide of the
    /// outer block made active, a block that stops at a blank row, an active guide at the top.
    #[test]
    fn the_caret_block_is_the_rows_deeper_than_its_guide() {
        let text = rows("test A\n  x\n    y\n\n    z\n  w\nb");
        let at = |row: usize| text[row];
        assert_eq!(active_block(2, 7, 2, at), Some((2, 2..5)));
        assert_eq!(active_block(1, 7, 2, at), Some((0, 1..6)));
        assert_eq!(active_block(0, 7, 2, at), None);
        assert_eq!(active_block(6, 7, 2, at), None);
    }
}
