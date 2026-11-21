//! The line comparison: links each line of an old text to a line of a new text by its content
//! (contract 13 widened in stage 3, section 10 of the description document).
//!
//! The comparison reads two snapshots and changes nothing. It sees the content of each line
//! (without the line ending and, on line 1, without the byte order mark) and no line id. Its
//! links are a longest common subsequence of the two lists of contents, chosen by the rule of
//! section 10.4; its cost is bounded by [`COMPARE_CELLS`] (section 10.5).
//!
//! How the cost stays bounded (section 10.5, number 5). The lines that are the same at the
//! start and at the end are linked by comparing their bytes, each line at most once from each
//! side. Only then is the middle counted, and a middle over the limit is answered before any
//! work on it. In a middle within the limit every line content gets a number once (a hash map
//! over the content bytes), and the cells compare numbers, never bytes. One table holds a
//! `u32` score per cell, the best score of what follows the cell; one walk through the table
//! picks the pairs and looks at each row once. So the work and the memory are the sizes of the
//! two texts plus a fixed amount per cell of the middle: at most 16 MiB of scores.

use std::collections::HashMap;

use crate::document::{Line, LineId, TextDocument};

/// The most cells one comparison works through: the lines of the old middle times the lines
/// of the new middle, the middle being what is left of each text once the lines that are the
/// same at the start and at the end of both are set aside (section 10.5 of the description
/// document). When there are more, the comparison answers [`CompareError::OverLimit`] and
/// links no line. A code constant, not a setting.
pub const COMPARE_CELLS: usize = 2048 * 2048;

/// What became of one line of the old text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineLink {
    /// Linked to the line of the new text with this id. The two lines have the same content
    /// and the same number (`같음`).
    Same(LineId),
    /// Linked to the line of the new text with this id. The two lines have the same content
    /// and different numbers (`옮겨짐`).
    Moved(LineId),
    /// Linked to no line of the new text (`사라짐`).
    Gone,
}

/// Why a comparison has no answer for each line. Like the other error enums of this crate it
/// has no `Display`: the layer that shows it holds the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareError {
    /// The middle of the two texts has more cells than [`COMPARE_CELLS`]: `old_lines` lines of
    /// the old text times `new_lines` lines of the new one (section 10.5). No line has an
    /// answer, so no line is gone; the screen text is `쓸 수 없음(비교 한도를 넘음)`.
    OverLimit { old_lines: usize, new_lines: usize },
}

/// Compares the lines of `old` with the lines of `new`. On success the answer has one
/// [`LineLink`] per line of `old`, in the order of [`TextDocument::lines`] of `old`; a new line
/// that no old line links to does not appear in it. Neither text, nor any buffer, its revision
/// or its history, changes (section 10.6 of the description document).
///
/// The links are chosen in this order (section 10.4): the lines that are the same from the
/// start of both texts, then those that are the same from the end, then, in the middle that is
/// left, the common subsequence with (a) the most pairs, (b) among those the most pairs whose
/// two lines have the same number, (c) among those the one whose pairs, written as old number,
/// new number, old number, ... in old order, come first ((a) to (c) are (가) to (다) of the
/// description document). When the middle has more cells than
/// [`COMPARE_CELLS`] the answer is [`CompareError::OverLimit`] alone.
pub fn compare_lines(
    old: &TextDocument,
    new: &TextDocument,
) -> Result<Vec<LineLink>, CompareError> {
    let (old_lines, new_lines) = (old.lines(), new.lines());
    let shorter = old_lines.len().min(new_lines.len());
    let same = |at_old: usize, at_new: usize| {
        content(old, &old_lines[at_old]) == content(new, &new_lines[at_new])
    };
    let start = (0..shorter).take_while(|&at| same(at, at)).count();
    let end = (0..shorter - start)
        .take_while(|&back| same(old_lines.len() - 1 - back, new_lines.len() - 1 - back))
        .count();
    let old_middle = &old_lines[start..old_lines.len() - end];
    let new_middle = &new_lines[start..new_lines.len() - end];
    let within = old_middle
        .len()
        .checked_mul(new_middle.len())
        .is_some_and(|cells| cells <= COMPARE_CELLS);
    if !within {
        return Err(CompareError::OverLimit {
            old_lines: old_middle.len(),
            new_lines: new_middle.len(),
        });
    }

    let middle = middle_pairs(old, old_middle, new, new_middle)
        .into_iter()
        .map(|(row, column)| (start + row, start + column));
    let ends = (old_lines.len() - end..old_lines.len()).zip(new_lines.len() - end..new_lines.len());
    let mut links = vec![LineLink::Gone; old_lines.len()];
    for (at_old, at_new) in (0..start).map(|at| (at, at)).chain(middle).chain(ends) {
        let linked = &new_lines[at_new];
        links[at_old] = if old_lines[at_old].number == linked.number {
            LineLink::Same(linked.id)
        } else {
            LineLink::Moved(linked.id)
        };
    }
    Ok(links)
}

/// The content bytes of a line of `document`: without its ending and the byte order mark.
/// The content range of every line of a document lies inside its bytes (an invariant of the
/// type).
fn content<'a>(document: &'a TextDocument, line: &Line) -> &'a [u8] {
    &document.as_bytes()[line.content.start..line.content.end]
}

/// One pair in a score. A score counts the pairs times `PAIR` plus the pairs whose two lines
/// have the same number, so that comparing two scores as numbers compares the pairs first
/// (rule (a)) and the same-number pairs second (rule (b)). Both counts are at most the shorter
/// middle, which the limit keeps at 2048 lines or fewer (its square is at most the cells), so
/// the second count stays below `PAIR` and every score below 2049 times `PAIR`.
const PAIR: u32 = 1 << 16;

/// The score of pairing row `row` of the old middle with column `column` of the new middle.
/// The two lines have the same number exactly when they are at the same place in their
/// middles, since both middles start after the same number of lines.
fn pair(row: usize, column: usize) -> u32 {
    PAIR + u32::from(row == column)
}

/// The pairs of the middle that section 10.4 chooses, as indices into the two middles, in old
/// order. The caller has checked that the middle is within [`COMPARE_CELLS`].
fn middle_pairs(
    old: &TextDocument,
    old_middle: &[Line],
    new: &TextDocument,
    new_middle: &[Line],
) -> Vec<(usize, usize)> {
    if old_middle.is_empty() || new_middle.is_empty() {
        return Vec::new();
    }
    let mut numbers = HashMap::new();
    let rows: Vec<usize> = old_middle
        .iter()
        .map(|line| numbered(&mut numbers, content(old, line)))
        .collect();
    let columns: Vec<usize> = new_middle
        .iter()
        .map(|line| numbered(&mut numbers, content(new, line)))
        .collect();
    let table = Scores::of(&rows, &columns);

    // The pairs that come first (rule (c)): the first row that starts a best rest, and in it
    // the first column that does. A row that starts no best rest is left out, and then the
    // best from the next row on has the same score, so the walk goes on there.
    let mut pairs = Vec::new();
    let mut column = 0;
    for (row, &line) in rows.iter().enumerate() {
        let goal = table.at(row, column);
        if goal == 0 {
            break;
        }
        let first = (column..columns.len())
            .find(|&at| columns[at] == line && pair(row, at) + table.at(row + 1, at + 1) == goal);
        if let Some(at) = first {
            pairs.push((row, at));
            column = at + 1;
        }
    }
    pairs
}

/// The number of a line content: the one it was given when it was first met, or the next one.
/// Equal contents get equal numbers, so the cells compare numbers instead of bytes.
fn numbered<'a>(numbers: &mut HashMap<&'a [u8], usize>, content: &'a [u8]) -> usize {
    let next = numbers.len();
    *numbers.entry(content).or_insert(next)
}

/// For each cell (row `r` of the old middle, column `c` of the new middle) the best score of a
/// common subsequence of the rows from `r` on and the columns from `c` on.
struct Scores {
    rows: usize,
    columns: usize,
    scores: Vec<u32>,
}

impl Scores {
    /// Fills the table from the last cell back. The best of a cell leaves its row out, leaves
    /// its column out, or pairs the two when their contents are the same.
    fn of(rows: &[usize], columns: &[usize]) -> Scores {
        let mut table = Scores {
            rows: rows.len(),
            columns: columns.len(),
            scores: vec![0; rows.len() * columns.len()],
        };
        for (row, &line) in rows.iter().enumerate().rev() {
            for (column, &other) in columns.iter().enumerate().rev() {
                let mut best = table.at(row + 1, column).max(table.at(row, column + 1));
                if line == other {
                    best = best.max(pair(row, column) + table.at(row + 1, column + 1));
                }
                table.scores[row * table.columns + column] = best;
            }
        }
        table
    }

    /// The score of a cell. Past the last row or the last column nothing follows, so the
    /// score there is that of the empty subsequence.
    fn at(&self, row: usize, column: usize) -> u32 {
        if row < self.rows && column < self.columns {
            self.scores[row * self.columns + column]
        } else {
            0
        }
    }
}
