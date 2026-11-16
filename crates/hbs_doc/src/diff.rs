//! Byte-exact physical-line diff. Linear-space LCS; no row identity correspondence is inferred.
use std::fmt;
use std::ops::Range;

use crate::{Document, EditError, Input, LineKind, RowId, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotKey {
    pub tc: u64,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Insert,
    Delete,
    Modify,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangePart {
    Bom,
    Lines,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub number: usize,
    /// Local to this side's input Document; never a cross-document correspondence.
    pub row: Option<RowId>,
    pub slot: Option<SlotKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffRange {
    /// One-based, half-open physical lines. Empty at an insertion boundary; BOM uses 1..1.
    pub physical_lines: Range<usize>,
    pub span: Span,
    /// Includes non-data lines explicitly with slot=None.
    pub lines: Vec<DiffLine>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineChange {
    pub kind: ChangeKind,
    pub part: ChangePart,
    pub base: DiffRange,
    pub target: DiffRange,
}

/// Immutable proposal retaining exact base/target bytes. Indices are local to this diff.
#[derive(Clone, Debug)]
pub struct DocumentDiff {
    base: String,
    target: String,
    changes: Vec<LineChange>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffApplyError {
    BaseMismatch,
    UnknownChange(usize),
    DuplicateChange(usize),
    Edit(EditError),
}

impl fmt::Display for DiffApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "document diff rejected: {self:?}")
    }
}
impl std::error::Error for DiffApplyError {}

impl DocumentDiff {
    pub fn base_source(&self) -> &str {
        &self.base
    }
    pub fn target_source(&self) -> &str {
        &self.target
    }
    pub fn changes(&self) -> &[LineChange] {
        &self.changes
    }
    pub fn base_text(&self, index: usize) -> Option<&str> {
        let span = self.changes.get(index)?.base.span;
        self.base.get(span.start..span.end)
    }
    pub fn target_text(&self, index: usize) -> Option<&str> {
        let span = self.changes.get(index)?.target.span;
        self.target.get(span.start..span.end)
    }

    pub(crate) fn selected_patches(
        &self,
        document: &Document,
        selected: &[usize],
    ) -> Result<Vec<(Span, String)>, DiffApplyError> {
        // Content, not revision or IDs: independently parsed byte-identical bases are permitted.
        if document.source() != self.base {
            return Err(DiffApplyError::BaseMismatch);
        }
        let mut selected = selected.to_vec();
        selected.sort_unstable();
        let mut patches = Vec::with_capacity(selected.len());
        for (position, &index) in selected.iter().enumerate() {
            let change = self
                .changes
                .get(index)
                .ok_or(DiffApplyError::UnknownChange(index))?;
            if position > 0 && selected[position - 1] == index {
                return Err(DiffApplyError::DuplicateChange(index));
            }
            patches.push((
                change.base.span,
                self.target[change.target.span.start..change.target.span.end].to_owned(),
            ));
        }
        Ok(patches)
    }
}

impl Document {
    /// Exact line LCS, separate BOM change, maximal unmatched gaps. See the interface document
    /// for deterministic duplicate-line tie breaking and independent selection semantics.
    pub fn diff(&self, target: &Document) -> DocumentDiff {
        let mut changes = Vec::new();
        if self.bom().is_some() != target.bom().is_some() {
            changes.push(change(ChangePart::Bom, bom_range(self), bom_range(target)));
        }
        let base_lines: Vec<_> = self
            .lines()
            .iter()
            .map(|line| &self.source()[line.span.start..line.span.end])
            .collect();
        let target_lines: Vec<_> = target
            .lines()
            .iter()
            .map(|line| &target.source()[line.span.start..line.span.end])
            .collect();
        let mut matches = Vec::new();
        matching_lines(&base_lines, &target_lines, 0, 0, &mut matches);
        let (mut a, mut b) = (0, 0);
        for (next_a, next_b) in matches
            .into_iter()
            .chain([(base_lines.len(), target_lines.len())])
        {
            if a != next_a || b != next_b {
                changes.push(change(
                    ChangePart::Lines,
                    line_range(self, a..next_a),
                    line_range(target, b..next_b),
                ));
            }
            a = next_a + 1;
            b = next_b + 1;
        }
        DocumentDiff {
            base: self.source().to_owned(),
            target: target.source().to_owned(),
            changes,
        }
    }
}

fn change(part: ChangePart, base: DiffRange, target: DiffRange) -> LineChange {
    let kind = if base.span.start == base.span.end {
        ChangeKind::Insert
    } else if target.span.start == target.span.end {
        ChangeKind::Delete
    } else {
        ChangeKind::Modify
    };
    LineChange {
        kind,
        part,
        base,
        target,
    }
}
fn bom_range(doc: &Document) -> DiffRange {
    DiffRange {
        physical_lines: 1..1,
        span: Span {
            start: 0,
            end: doc.bom().map_or(0, |s| s.end),
        },
        lines: Vec::new(),
    }
}
fn line_range(doc: &Document, range: Range<usize>) -> DiffRange {
    let boundary = |index: usize| {
        doc.lines()
            .get(index)
            .map_or(doc.source().len(), |line| line.span.start)
    };
    DiffRange {
        physical_lines: range.start + 1..range.end + 1,
        span: Span {
            start: boundary(range.start),
            end: boundary(range.end),
        },
        lines: doc.lines()[range]
            .iter()
            .map(|line| {
                let row = match line.kind {
                    LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => Some(id),
                    _ => None,
                };
                let slot = row.and_then(|id| doc.row(id)).and_then(|row| {
                    match (&row.tc.input, &row.sequence.input) {
                        (Input::Value(tc), Input::Value(sequence)) => Some(SlotKey {
                            tc: *tc,
                            sequence: *sequence,
                        }),
                        _ => None,
                    }
                });
                DiffLine {
                    number: line.number,
                    row,
                    slot,
                }
            })
            .collect(),
    }
}

// Hirschberg LCS, authored here. Prefix first, then suffix; ties choose the smallest target split.
// Score vectors are dropped BEFORE recursion: O(n+m) live storage, not an n*m matrix or trace.
fn matching_lines(
    mut a: &[&str],
    mut b: &[&str],
    mut a_offset: usize,
    mut b_offset: usize,
    out: &mut Vec<(usize, usize)>,
) {
    while !a.is_empty() && !b.is_empty() && a[0] == b[0] {
        out.push((a_offset, b_offset));
        a = &a[1..];
        b = &b[1..];
        a_offset += 1;
        b_offset += 1;
    }
    let mut suffix = 0;
    while suffix < a.len().min(b.len()) && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix] {
        suffix += 1;
    }
    let (middle_a, middle_b) = (&a[..a.len() - suffix], &b[..b.len() - suffix]);
    if middle_a.len() == 1 {
        if let Some(index) = middle_b.iter().position(|line| *line == middle_a[0]) {
            out.push((a_offset, b_offset + index));
        }
    } else if !middle_a.is_empty() && !middle_b.is_empty() {
        let half = middle_a.len() / 2;
        let split = {
            let left = scores(&middle_a[..half], middle_b, false);
            let right = scores(&middle_a[half..], middle_b, true);
            let (mut split, mut best) = (0, 0);
            for j in 0..=middle_b.len() {
                let score = left[j] + right[middle_b.len() - j];
                if score > best {
                    split = j;
                    best = score;
                }
            }
            split
        };
        matching_lines(
            &middle_a[..half],
            &middle_b[..split],
            a_offset,
            b_offset,
            out,
        );
        matching_lines(
            &middle_a[half..],
            &middle_b[split..],
            a_offset + half,
            b_offset + split,
            out,
        );
    }
    for i in 0..suffix {
        out.push((a_offset + middle_a.len() + i, b_offset + middle_b.len() + i));
    }
}

fn scores(a: &[&str], b: &[&str], reverse: bool) -> Vec<usize> {
    let mut row = vec![0; b.len() + 1];
    for i in 0..a.len() {
        let a_line = a[if reverse { a.len() - 1 - i } else { i }];
        let mut diagonal = 0;
        for j in 0..b.len() {
            let old = row[j + 1];
            row[j + 1] = if a_line == b[if reverse { b.len() - 1 - j } else { j }] {
                diagonal + 1
            } else {
                row[j].max(old)
            };
            diagonal = old;
        }
    }
    row
}
