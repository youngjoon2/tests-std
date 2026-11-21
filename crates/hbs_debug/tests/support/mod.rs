//! Shared helpers: the tables of the description document, line ids and revisions built by
//! hand, and the stage-2 plans the tests run on.

use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{runnable_s1_boot, runnable_s3_cycle, runnable_suite};
use hbs_text::fixtures::document_lf;
use hbs_text::{LineId, Revision, TextBuffer};

/// The description document of contract 54.
pub const DOCUMENT: &str = include_str!("../../../../docs/interfaces/hbs_debug.md");

/// The body rows of the first table after the line `marker` (a heading or a paragraph line of
/// the document, matched whole), each as its cells without the outer bars, trimmed. The header
/// row and the separator row are left out. Panics when the marker or its table is missing, so
/// that a renamed section fails here and not in a silent empty comparison.
pub fn table_after(marker: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = DOCUMENT
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    let Some(start) = lines.iter().position(|line| *line == marker) else {
        panic!("hbs_debug.md has no line {marker:?}");
    };
    let rows: Vec<&str> = lines[start + 1..]
        .iter()
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .copied()
        .collect();
    if rows.len() < 3 {
        panic!("hbs_debug.md has no table with a body after {marker:?}");
    }
    rows[2..]
        .iter()
        .map(|row| {
            row.trim()
                .trim_start_matches('|')
                .trim_end_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_owned())
                .collect()
        })
        .collect()
}

/// The text between the first two backticks of `cell`. Panics when there are none.
pub fn ticked(cell: &str) -> &str {
    let mut pieces = cell.split('`');
    match (pieces.next(), pieces.next(), pieces.next()) {
        (Some(_), Some(inside), Some(_)) => inside,
        _ => panic!("the cell {cell:?} has no backticked text"),
    }
}

/// The value of `all` whose spelling is `spelling`. Panics when none has it.
pub fn spelled<T: Copy>(all: &[T], as_str: fn(T) -> &'static str, spelling: &str) -> T {
    match all.iter().copied().find(|value| as_str(*value) == spelling) {
        Some(value) => value,
        None => panic!("no value is spelled {spelling:?}"),
    }
}

/// `count` line ids of one hand-built LF document, in line order.
pub fn line_ids(count: usize) -> Vec<LineId> {
    let text = "x\n".repeat(count);
    document_lf(&text)
        .lines()
        .iter()
        .map(|line| line.id)
        .collect()
}

/// The revision of a fresh buffer.
pub fn revision() -> Revision {
    TextBuffer::new(document_lf("a\n")).revision()
}

/// The three stage-2 plans the replay table is tested on (appendix 3, S3-N7 draft 1).
pub fn plans() -> Vec<(&'static str, RunnablePlan)> {
    vec![
        ("s1_boot", runnable_s1_boot()),
        ("s3_cycle", runnable_s3_cycle()),
        ("suite", runnable_suite()),
    ]
}
