//! Conservative CSV import, preserving physical order and opaque raw payloads.
use std::{collections::HashMap, fmt};

use hbs_doc::{Column, HeaderStatus, Input, LineKind, Uncertainty};

use crate::{
    COLUMNS, quote_value,
    value::{Notation, encode},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    Csv(hbs_doc::ParseError),
    MissingHeader,
    Header(HeaderStatus),
    /// Positions refer to the original CSV, including its header and preamble.
    Boundary {
        previous_csv_line: usize,
        next_csv_line: usize,
        reason: BoundaryJoin,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryJoin {
    MissingTerminator,
    CarriageReturnLineFeed,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CSV import rejected: {self:?}")
    }
}
impl std::error::Error for ImportError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawReason {
    UnresolvedLine(Uncertainty),
    ColumnCount {
        expected: usize,
        actual: usize,
    },
    /// Zero-based physical cell index, even when semantic columns are unavailable.
    Cell {
        index: usize,
        reason: Uncertainty,
    },
    UnavailableColumn(Column),
    Identity {
        column: Column,
        input: Input<u64>,
    },
    CellLineBreak(Column),
    EmptyCommand,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedRaw {
    pub csv_line: usize,
    pub source_line: usize,
    pub reasons: Vec<RawReason>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedCsv {
    /// Exact input bytes for the caller's first-generation comparison. No IO.
    pub original: Vec<u8>,
    /// UTF-8 without BOM; all physical source terminators are LF.
    pub source: String,
    /// Entry i is original CSV line i+1. Only the consumed header has no source.
    pub csv_to_source: Vec<Option<usize>>,
    pub raw: Vec<ImportedRaw>,
}

enum Item<'a> {
    Header,
    Comment(&'a str),
    Blank,
    Row([&'a str; 6]),
    Raw {
        csv: &'a str,
        reasons: Vec<RawReason>,
    },
}

struct Block<'a> {
    tc: &'a str,
    sequence: &'a str,
    window: &'a str,
    common: bool,
}

/// Requires a canonical header. Does not normalize numbers or interpret commands.
/// A boundary rejection returns neither a partial source nor a modified CSV.
pub fn import_csv(bytes: &[u8]) -> Result<ImportedCsv, ImportError> {
    let doc = hbs_doc::Document::parse(bytes).map_err(ImportError::Csv)?;
    let header = doc.header().ok_or(ImportError::MissingHeader)?;
    if header.status != HeaderStatus::Canonical {
        return Err(ImportError::Header(header.status));
    }
    let counts: HashMap<_, _> = doc
        .diagnostics()
        .iter()
        .filter_map(|diagnostic| {
            if let hbs_doc::DiagnosticKind::ColumnCount { expected, actual } = diagnostic.kind {
                Some((diagnostic.line, (expected, actual)))
            } else {
                None
            }
        })
        .collect();
    let items: Vec<_> = doc
        .lines()
        .iter()
        .map(|line| classify(&doc, line, &counts))
        .collect();
    check_boundaries(&items)?;

    // Parents/windows are borrowed once per contiguous block, not cloned per row.
    let mut blocks: Vec<Block<'_>> = Vec::new();
    let mut memberships = vec![0; items.len()];
    for (index, item) in items.iter().enumerate() {
        match item {
            Item::Row(values) => {
                if !blocks
                    .last()
                    .is_some_and(|b| b.tc == values[0] && b.sequence == values[1])
                {
                    blocks.push(Block {
                        tc: values[0],
                        sequence: values[1],
                        window: values[4],
                        common: true,
                    });
                }
                if let Some(block) = blocks.last_mut() {
                    block.common &= block.window == values[4];
                }
                memberships[index] = blocks.len() - 1;
            }
            Item::Raw { .. } => {
                if let Some(block) = blocks.last_mut() {
                    block.common = false;
                }
            }
            _ => {}
        }
    }
    let mut result = ImportedCsv {
        original: bytes.to_vec(),
        source: String::new(),
        csv_to_source: vec![None; items.len()],
        raw: Vec::new(),
    };
    let mut source_line = 0;
    let mut last_block = None;
    let mut last_tc = None;
    for (index, item) in items.into_iter().enumerate() {
        let text = match item {
            Item::Header => continue,
            Item::Comment(text) => text.to_owned(),
            Item::Blank => String::new(),
            Item::Raw { csv, reasons } => {
                result.raw.push(ImportedRaw {
                    csv_line: index + 1,
                    source_line: source_line + 1,
                    reasons,
                });
                format!("raw {}", quote_value(csv))
            }
            Item::Row(values) => {
                // The membership is constructed in the row-only branch above.
                let block_index = memberships[index];
                let block = &blocks[block_index];
                if last_block != Some(block_index) {
                    if last_tc != Some(values[0]) {
                        push_line(
                            &mut result.source,
                            &mut source_line,
                            &format!("tc {}", encode(values[0], Notation::Token)),
                        );
                    }
                    let window = if block.common {
                        format!(" window {}", encode(block.window, Notation::Token))
                    } else {
                        String::new()
                    };
                    push_line(
                        &mut result.source,
                        &mut source_line,
                        &format!("  slot {}{window}", encode(values[1], Notation::Token)),
                    );
                    last_block = Some(block_index);
                    last_tc = Some(values[0]);
                }
                let mut row = format!("    {}", encode(values[2], Notation::Command));
                if !block.common {
                    row.push_str(&format!(" @{}", encode(values[4], Notation::Token)));
                }
                if !values[3].is_empty() {
                    row.push_str(&format!(" {}", encode(values[3], Notation::Params)));
                }
                if !values[5].is_empty() {
                    row.push_str(&format!(" | {}", encode(values[5], Notation::Description)));
                }
                row
            }
        };
        push_line(&mut result.source, &mut source_line, &text);
        result.csv_to_source[index] = Some(source_line);
    }
    Ok(result)
}

fn push_line(source: &mut String, number: &mut usize, text: &str) {
    source.push_str(text);
    source.push('\n');
    *number += 1;
}

fn classify<'a>(
    doc: &'a hbs_doc::Document,
    line: &hbs_doc::Line,
    counts: &HashMap<usize, (usize, usize)>,
) -> Item<'a> {
    let raw = |reasons| Item::Raw {
        csv: &doc.source()[line.span.start..line.span.end],
        reasons,
    };
    let row_id = match line.kind {
        LineKind::Header => return Item::Header,
        LineKind::Comment => {
            return Item::Comment(doc.source()[line.content.start..line.content.end].trim_start());
        }
        LineKind::Blank => return Item::Blank,
        LineKind::Unresolved { reason, .. } => return raw(vec![RawReason::UnresolvedLine(reason)]),
        LineKind::Data(id) => id,
    };
    let mut reasons = Vec::new();
    if let Some(&(expected, actual)) = counts.get(&line.number) {
        reasons.push(RawReason::ColumnCount { expected, actual });
    }
    // Data IDs are parser-owned. Keep an explicit unavailable reason even if
    // the reader ever stops supplying a semantic column for a well-shaped row.
    let Some(row) = doc.row(row_id) else {
        return raw(vec![RawReason::UnavailableColumn(Column::Tc)]);
    };
    for (index, cell) in row.cells.iter().enumerate() {
        if let Err(reason) = cell.decoded() {
            reasons.push(RawReason::Cell { index, reason });
        }
    }
    if !reasons.is_empty() {
        return raw(reasons);
    }
    let mut values = [""; 6];
    for (index, column) in COLUMNS.iter().enumerate() {
        match row.cell(*column) {
            Some(cell) => match cell.decoded() {
                Ok(value) => {
                    values[index] = value;
                    if value.contains(['\r', '\n']) {
                        reasons.push(RawReason::CellLineBreak(*column));
                    }
                }
                Err(reason) => reasons.push(RawReason::Cell { index, reason }),
            },
            None => reasons.push(RawReason::UnavailableColumn(*column)),
        }
    }
    // Do not report a missing/unreadable cell as an empty decoded value.
    if !reasons.is_empty() {
        return raw(reasons);
    }
    if values[2].is_empty() {
        reasons.push(RawReason::EmptyCommand);
    }
    for (column, reading) in [(Column::Tc, &row.tc), (Column::Sequence, &row.sequence)] {
        if !matches!(reading.input, Input::Value(_)) {
            reasons.push(RawReason::Identity {
                column,
                input: reading.input.clone(),
            });
        }
    }
    if reasons.is_empty() {
        Item::Row(values)
    } else {
        raw(reasons)
    }
}

fn check_boundaries(items: &[Item<'_>]) -> Result<(), ImportError> {
    let mut previous: Option<(usize, Option<char>)> = None;
    for (index, item) in items.iter().enumerate() {
        let (starts_lf, ending) = match item {
            Item::Header => continue,
            Item::Raw { csv, .. } => (
                csv.starts_with('\n'),
                csv.chars()
                    .next_back()
                    .filter(|ch| matches!(ch, '\r' | '\n')),
            ),
            Item::Blank => (true, Some('\n')),
            Item::Comment(_) | Item::Row(_) => (false, Some('\n')),
        };
        if let Some((previous_csv_line, last)) = previous {
            let reason = match last {
                None => Some(BoundaryJoin::MissingTerminator),
                Some('\r') if starts_lf => Some(BoundaryJoin::CarriageReturnLineFeed),
                _ => None,
            };
            if let Some(reason) = reason {
                return Err(ImportError::Boundary {
                    previous_csv_line,
                    next_csv_line: index + 1,
                    reason,
                });
            }
        }
        previous = Some((index + 1, ending));
    }
    Ok(())
}
