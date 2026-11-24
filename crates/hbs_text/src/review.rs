//! Changes to exact byte ranges, derived from contract 13's bounded line comparison.
use crate::{ByteRange, CompareError, LineLink, Patch, TextDocument, compare_lines};
use std::collections::HashMap;

/// Both ranges start and end at physical line boundaries. A changed line ending
/// remains visible even when the two lines have the same body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangedLines {
    pub before: ByteRange,
    pub after: ByteRange,
}

/// The callers assign fragments to script blocks or parsed keys. Common lines
/// are anchors. Consecutive changed lines between them form one fragment.
/// The byte-order mark belongs to the open document, independently of the copy.
pub fn changed_lines(
    before: &TextDocument,
    after: &TextDocument,
) -> Result<Vec<ChangedLines>, CompareError> {
    let links = compare_lines(before, after)?;
    let new_lines: HashMap<_, _> = after.lines().iter().map(|line| (line.id, line)).collect();
    let mut left = before.bom().map_or(0, |range| range.end);
    let mut right = after.bom().map_or(0, |range| range.end);
    let mut result = Vec::new();
    for (line, link) in before.lines().iter().zip(links) {
        let id = match link {
            LineLink::Same(id) | LineLink::Moved(id) => id,
            LineLink::Gone => continue,
        };
        let new_line = new_lines[&id];
        if line.ending != new_line.ending {
            continue;
        }
        push_gap(
            &mut result,
            left,
            line.content.start,
            right,
            new_line.content.start,
        );
        left = line.range.end;
        right = new_line.range.end;
    }
    push_gap(
        &mut result,
        left,
        before.as_bytes().len(),
        right,
        after.as_bytes().len(),
    );
    Ok(result)
}
fn push_gap(
    changes: &mut Vec<ChangedLines>,
    left: usize,
    left_end: usize,
    right: usize,
    right_end: usize,
) {
    if left != left_end || right != right_end {
        changes.push(ChangedLines {
            before: ByteRange {
                start: left,
                end: left_end,
            },
            after: ByteRange {
                start: right,
                end: right_end,
            },
        });
    }
}

impl ChangedLines {
    pub fn patch(self, proposed: &TextDocument) -> Option<Patch> {
        Some(Patch {
            range: self.before,
            text: proposed.text(self.after)?.to_owned(),
        })
    }
}
