//! The three documents the example measures (package S2-GM brief, "재는 것"): 10 000 lines,
//! and two documents of exactly `DOCUMENT_MAX_BYTES`, the second with one line of exactly
//! `LINE_MAX_BYTES`. The example builds them here; it names no fixture (`tools/README.md`,
//! "Fixture paths").
//!
//! The third document is the worst case the editor opens (S2-CG decisions 22): the largest
//! document with the longest line the documents service accepts (`hbs_workspace.md` 27.18,
//! ADR 0029). Its first runs (S2-GM, decisions 19 and 20) had a 1 MiB line there; that line is
//! why the limit exists, and a document with it is no longer opened.

use hbs_workspace::{DOCUMENT_MAX_BYTES, LINE_MAX_BYTES};

/// The line count of the first document: the file size of the responsiveness targets R1 to R6
/// (`quality-rules.md` 1).
const TEN_THOUSAND: usize = 10_000;

/// What the line at the limit repeats: ASCII, so that any cut is a character boundary.
const LONG_LINE_PIECE: &str = "check adc.ch3 < 1.5 V; ";

/// One document to measure.
pub struct MeasureDocument {
    /// The name the report gives it.
    pub name: &'static str,
    pub bytes: Vec<u8>,
    /// The line (0-based) the example keeps in view while it scrolls and types at the head of.
    pub line: usize,
}

impl MeasureDocument {
    /// The number of physical lines: the line breaks, and one more when the last line has
    /// none.
    pub fn line_count(&self) -> usize {
        let breaks = self.bytes.iter().filter(|byte| **byte == b'\n').count();
        if self.bytes.last().is_some_and(|byte| *byte != b'\n') {
            breaks + 1
        } else {
            breaks
        }
    }

    /// The bytes of the longest line, without its line break.
    pub fn longest_line(&self) -> usize {
        self.bytes
            .split(|byte| *byte == b'\n')
            .map(<[u8]>::len)
            .max()
            .unwrap_or(0)
    }
}

/// The three documents, in the order of the report.
pub fn documents() -> Vec<MeasureDocument> {
    let limit = length("DOCUMENT_MAX_BYTES", DOCUMENT_MAX_BYTES);
    let line_limit = length("LINE_MAX_BYTES", LINE_MAX_BYTES);
    vec![
        ten_thousand_lines(),
        at_limit(limit),
        line_at_line_limit(limit, line_limit),
    ]
}

/// A limit of `hbs_workspace` as a length.
fn length(name: &str, limit: u64) -> usize {
    match usize::try_from(limit) {
        Ok(length) => length,
        Err(error) => panic!("{name} ({limit}) is no length here: {error}"),
    }
}

fn ten_thousand_lines() -> MeasureDocument {
    let text: String = (0..TEN_THOUSAND).map(ordinary_line).collect();
    MeasureDocument {
        name: "1만 줄",
        bytes: text.into_bytes(),
        line: TEN_THOUSAND / 2,
    }
}

fn at_limit(limit: usize) -> MeasureDocument {
    let (text, lines) = fill(limit, 0);
    exactly(&text, limit);
    MeasureDocument {
        name: "한도 크기",
        bytes: text.into_bytes(),
        line: lines / 2,
    }
}

/// Ordinary lines, the line at the limit, ordinary lines: `limit` bytes in all, the line of
/// exactly `line_limit` bytes (without its line break) in the middle. Every other line is
/// shorter, so it is the longest. The typing of the measurement goes at its head, so while it
/// is measured the line grows past `line_limit`; an edit is not refused for that
/// (`hbs_workspace.md` 27.18 item 5).
fn line_at_line_limit(limit: usize, line_limit: usize) -> MeasureDocument {
    let around = limit - line_limit - 1;
    let (mut text, before) = fill(around / 2, 0);
    let mut long = String::with_capacity(line_limit + LONG_LINE_PIECE.len());
    while long.len() < line_limit {
        long.push_str(LONG_LINE_PIECE);
    }
    long.truncate(line_limit);
    text.push_str(&long);
    text.push('\n');
    let (after, _) = fill(limit - text.len(), before + 1);
    text.push_str(&after);
    exactly(&text, limit);
    MeasureDocument {
        name: "한도 크기, 한도 길이의 줄 하나",
        bytes: text.into_bytes(),
        line: before,
    }
}

/// Ordinary lines from number `first` on, `budget` bytes exactly: whole lines while they fit,
/// then one comment line of `#` that takes the rest. Returns the text and its line count.
fn fill(budget: usize, first: usize) -> (String, usize) {
    let mut text = String::with_capacity(budget);
    let mut next = first;
    loop {
        let line = ordinary_line(next);
        if text.len() + line.len() > budget {
            break;
        }
        text.push_str(&line);
        next += 1;
    }
    let rest = budget - text.len();
    if rest > 0 {
        text.push_str(&"#".repeat(rest - 1));
        text.push('\n');
        next += 1;
    }
    (text, next - first)
}

fn exactly(text: &str, limit: usize) {
    if text.len() != limit {
        panic!(
            "the document has {} bytes, not the limit {limit}",
            text.len()
        );
    }
}

/// Line `n` of a test file of the kind the editor shows: two-space indents, a Hangul
/// comment, calls with arguments, 20 to 60 bytes.
fn ordinary_line(n: usize) -> String {
    match n % 8 {
        0 => format!("test \"rail check {n}\" {{\n"),
        1 => format!("  # 전원을 켜고 안정될 때까지 기다린다 ({n})\n"),
        2 => "  psu.set_voltage(rail = \"vbat\", volts = 12.0)\n".to_owned(),
        3 => "  psu.output(rail = \"vbat\", on = true)\n".to_owned(),
        4 => format!("  wait {} ms\n", 10 + n % 90),
        5 => "  measure adc.ch3 as v3\n".to_owned(),
        6 => "  expect v3 within 3.3 V +/- 2 %\n".to_owned(),
        _ => "}\n".to_owned(),
    }
}
