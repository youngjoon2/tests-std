//! Lossless TC document core. No filesystem, command catalog or execution semantics.
//!
//! Assumptions HC-146..150 and HC-186..187 are exposed; unresolved input is never defaulted.
//!
//! ```
//! use hbs_doc::{Document, fixtures};
//! # fn main() -> Result<(), hbs_doc::ParseError> {
//! for fixture in fixtures::ALL {
//!     let document = Document::parse(fixture.bytes)?;
//!     assert_eq!(document.serialize(), fixture.bytes);
//!     for case in document.test_cases() {
//!         for slot in &case.slots {
//!             for &id in &slot.rows {
//!                 if let Some(row) = document.row(id) {
//!                     assert!(document.text(row.span).is_some());
//!                 }
//!             }
//!         }
//!     }
//! }
//! # Ok(())
//! # }
//! ```

mod csv;
mod diff;
mod edit;
mod generated;
mod lookup;
mod model;
mod params;

pub mod fixtures;
pub use csv::Cell;
pub use diff::*;
pub use edit::*;
pub use generated::{GeneratedDocument, GeneratedDocumentError};
pub use lookup::*;
pub use model::*;
pub use params::{ParamLookup, ParamPair, ParamValue, Params};

use std::collections::{BTreeMap, HashMap};

const COLUMNS: [Column; 6] = [
    Column::Tc,
    Column::Sequence,
    Column::Command,
    Column::Params,
    Column::WindowTime,
    Column::Description,
];
const IDENTITY_BASIS: &[Assumption] = &[
    Assumption::Hc146Csv,
    Assumption::Hc147Header,
    Assumption::Hc149Identity,
];
const TIME_BASIS: &[Assumption] = &[
    Assumption::Hc146Csv,
    Assumption::Hc147Header,
    Assumption::Hc187WindowTimeDigits,
];

/// Immutable source text with derived views. Use `Editor` to publish edited snapshots.
#[derive(Clone, Debug)]
pub struct Document {
    source: String,
    bom: Option<Span>,
    lines: Vec<Line>,
    header: Option<Header>,
    rows: Vec<Row>,
    row_positions: HashMap<RowId, usize>,
    cases: Vec<TestCase>,
    diagnostics: Vec<Diagnostic>,
}

impl Document {
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let source = std::str::from_utf8(bytes).map_err(|error| ParseError::InvalidUtf8 {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        })?;
        Ok(Self::from_text(source))
    }

    pub fn from_text(source: &str) -> Self {
        let bom = source
            .starts_with('\u{feff}')
            .then_some(Span { start: 0, end: 3 });
        let mut doc = Self {
            source: source.to_owned(),
            bom,
            lines: Vec::new(),
            header: None,
            rows: Vec::new(),
            row_positions: HashMap::new(),
            cases: Vec::new(),
            diagnostics: Vec::new(),
        };
        let mut position = bom.map_or(0, |span| span.end);
        let bytes = source.as_bytes();
        let mut first_record = true;
        let mut ambiguous_tail = false;
        let mut first_ending = None;
        let mut mixed_reported = false;
        while position < bytes.len() {
            let start = position;
            while position < bytes.len() && !matches!(bytes[position], b'\r' | b'\n') {
                position += 1;
            }
            let end = position;
            let ending = match bytes.get(position) {
                Some(b'\r') if bytes.get(position + 1) == Some(&b'\n') => {
                    position += 2;
                    LineEnding::CrLf
                }
                Some(b'\r') => {
                    position += 1;
                    LineEnding::Cr
                }
                Some(b'\n') => {
                    position += 1;
                    LineEnding::Lf
                }
                _ => LineEnding::None,
            };
            let number = doc.lines.len() + 1;
            let content = Span { start, end };
            let ending_span = Span {
                start: end,
                end: position,
            };
            if ending == LineEnding::Cr {
                doc.diagnostics.push(Diagnostic {
                    severity: Severity::Unresolved,
                    kind: DiagnosticKind::Csv(Uncertainty::LoneCarriageReturn),
                    line: number,
                    span: ending_span,
                });
            }
            if ending != LineEnding::None {
                if first_ending.is_some_and(|first| first != ending) && !mixed_reported {
                    mixed_reported = true;
                    doc.diagnostics.push(Diagnostic {
                        severity: Severity::Unresolved,
                        kind: DiagnosticKind::Csv(Uncertainty::MixedLineEndings),
                        line: number,
                        span: ending_span,
                    });
                }
                first_ending.get_or_insert(ending);
            }
            let text = &source[start..end];
            // HC-146: open-quote context takes precedence over physical comment/blank appearance.
            let physical_uncertainty = if ambiguous_tail {
                Some(Uncertainty::QuotedLineBreak)
            } else if !text.is_empty() && text.trim().is_empty() {
                Some(Uncertainty::WhitespaceOnlyLine)
            } else {
                None
            };
            let kind = if let Some(reason) = physical_uncertainty {
                doc.diagnostics.push(Diagnostic {
                    severity: Severity::Unresolved,
                    kind: DiagnosticKind::Csv(reason),
                    line: number,
                    span: content,
                });
                // Do not tokenize a possible continuation as if it were an independent CSV record.
                let row = doc.append_row(Vec::new(), number, content, Some(reason));
                LineKind::Unresolved { row, reason }
            } else if text.is_empty() {
                LineKind::Blank
            } else if text.trim_start().starts_with('#') {
                LineKind::Comment
            } else {
                let cells = csv::cells(
                    text,
                    start,
                    number,
                    ending != LineEnding::None,
                    &mut doc.diagnostics,
                );
                if cells
                    .iter()
                    .any(|cell| cell.decoded() == Err(Uncertainty::QuotedLineBreak))
                {
                    ambiguous_tail = true;
                    first_record = false;
                    let reason = Uncertainty::QuotedLineBreak;
                    let row = doc.append_row(cells, number, content, Some(reason));
                    LineKind::Unresolved { row, reason }
                } else if first_record && header_candidate(&cells) {
                    first_record = false;
                    doc.header = Some(read_header(cells, number, content, &mut doc.diagnostics));
                    LineKind::Header
                } else {
                    if first_record {
                        first_record = false;
                        doc.diagnostics.push(Diagnostic {
                            severity: Severity::Unresolved,
                            kind: DiagnosticKind::MissingHeader,
                            line: number,
                            span: content,
                        });
                    }
                    LineKind::Data(doc.append_row(cells, number, content, None))
                }
            };
            doc.lines.push(Line {
                number,
                span: Span {
                    start,
                    end: position,
                },
                content,
                ending,
                kind,
            });
        }
        if first_record {
            doc.diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::MissingHeader,
                line: doc.lines.len().max(1),
                span: Span {
                    start: source.len(),
                    end: source.len(),
                },
            });
        }
        doc.cases = structure(&doc.rows);
        doc.index_rows();
        doc
    }

    fn append_row(
        &mut self,
        cells: Vec<Cell>,
        line: usize,
        span: Span,
        context: Option<Uncertainty>,
    ) -> RowId {
        let id = RowId(self.rows.len() + 1);
        self.rows.push(read_row(
            cells,
            id,
            line,
            span,
            self.header.as_ref(),
            context,
            &mut self.diagnostics,
        ));
        id
    }

    pub fn source(&self) -> &str {
        &self.source
    }
    /// Borrow the exact original bytes; this never regenerates CSV from parsed values.
    pub fn as_bytes(&self) -> &[u8] {
        self.source.as_bytes()
    }
    /// Owned serialization for callers that need a saved/copied buffer.
    pub fn serialize(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
    pub fn text(&self, span: Span) -> Option<&str> {
        self.source.get(span.start..span.end)
    }
    pub fn bom(&self) -> Option<Span> {
        self.bom
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
    pub fn header(&self) -> Option<&Header> {
        self.header.as_ref()
    }
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
    pub fn row(&self, id: RowId) -> Option<&Row> {
        self.row_positions
            .get(&id)
            .and_then(|&index| self.rows.get(index))
    }
    pub fn test_cases(&self) -> &[TestCase] {
        &self.cases
    }
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
    pub fn encoding_assumption(&self) -> Assumption {
        Assumption::Hc186Utf8Only
    }

    /// Exact content equality, independent of row identities or editor revision.
    pub fn same_content(&self, other: &Self) -> bool {
        self.source == other.source
    }

    fn index_rows(&mut self) {
        self.row_positions = self
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| (row.id, i))
            .collect();
    }

    fn assign_ids(&mut self, ids: &[RowId]) {
        for line in &mut self.lines {
            match &mut line.kind {
                LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => *id = ids[id.0 - 1],
                _ => {}
            }
        }
        for (row, &id) in self.rows.iter_mut().zip(ids) {
            row.id = id;
        }
        self.index_rows();
        self.cases = structure(&self.rows);
    }
}

fn header_candidate(cells: &[Cell]) -> bool {
    // Case folding only identifies a malformed header for diagnosis; it never binds a column.
    // Other cells may contain command/description text equal to a header name in headerless data.
    cells
        .first()
        .and_then(|cell| cell.decoded().ok())
        .is_some_and(|value| {
            COLUMNS
                .iter()
                .chain([Column::Timeout].iter())
                .any(|column| value.eq_ignore_ascii_case(column.name()))
        })
}

fn read_header(
    cells: Vec<Cell>,
    line: usize,
    span: Span,
    diagnostics: &mut Vec<Diagnostic>,
) -> Header {
    let columns: Vec<_> = cells
        .iter()
        .map(|cell| cell.decoded().ok().and_then(Column::from_name))
        .collect();
    let canonical: Vec<_> = COLUMNS.iter().copied().map(Some).collect();
    let mut legacy = canonical.clone();
    legacy[4] = Some(Column::Timeout);
    let status = if columns == canonical {
        HeaderStatus::Canonical
    } else if columns == legacy {
        HeaderStatus::LegacyTimeout
    } else {
        HeaderStatus::Unresolved
    };
    if status == HeaderStatus::Unresolved {
        diagnostics.push(Diagnostic {
            severity: Severity::Unresolved,
            kind: DiagnosticKind::NonCanonicalHeader,
            line,
            span,
        });
        if columns.contains(&Some(Column::WindowTime)) && columns.contains(&Some(Column::Timeout)) {
            diagnostics.push(Diagnostic {
                severity: Severity::Error,
                kind: DiagnosticKind::ConflictingTimeColumns,
                line,
                span,
            });
        }
        for (index, column) in columns.iter().enumerate() {
            let kind = match column {
                None => Some(DiagnosticKind::UnknownHeaderName),
                Some(column) if columns[..index].contains(&Some(*column)) => {
                    Some(DiagnosticKind::DuplicateHeader(*column))
                }
                _ => None,
            };
            if let Some(kind) = kind {
                diagnostics.push(Diagnostic {
                    severity: Severity::Unresolved,
                    kind,
                    line,
                    span: cells[index].span(),
                });
            }
        }
        for column in COLUMNS {
            if !columns.contains(&Some(column))
                && !(column == Column::WindowTime && columns.contains(&Some(Column::Timeout)))
            {
                diagnostics.push(Diagnostic {
                    severity: Severity::Unresolved,
                    kind: DiagnosticKind::MissingColumn(column),
                    line,
                    span,
                });
            }
        }
        if cells.len() != COLUMNS.len() {
            diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::ColumnCount {
                    expected: COLUMNS.len(),
                    actual: cells.len(),
                },
                line,
                span,
            });
        } else if columns.iter().all(Option::is_some) {
            diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::HeaderOrder,
                line,
                span,
            });
        }
    }
    Header {
        line,
        span,
        cells,
        columns,
        status,
        assumptions: &[Assumption::Hc146Csv, Assumption::Hc147Header],
    }
}

fn read_row(
    mut cells: Vec<Cell>,
    id: RowId,
    line: usize,
    span: Span,
    header: Option<&Header>,
    context: Option<Uncertainty>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Row {
    let shape_ok = context.is_none()
        && cells.len() == COLUMNS.len()
        && cells.iter().all(|cell| cell.decoded().is_ok());
    let usable_header = header.filter(|header| header.status != HeaderStatus::Unresolved);
    if let Some(header) = header
        && context.is_none()
        && cells.len() != header.cells.len()
    {
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            kind: DiagnosticKind::ColumnCount {
                expected: header.cells.len(),
                actual: cells.len(),
            },
            line,
            span,
        });
    }
    let unavailable = context.unwrap_or(if usable_header.is_none() {
        Uncertainty::HeaderUnavailable
    } else {
        Uncertainty::MalformedRow
    });
    if shape_ok && let Some(header) = usable_header {
        for (cell, column) in cells.iter_mut().zip(&header.columns) {
            cell.column = *column;
        }
    }
    let mut row = Row {
        id,
        line,
        span,
        cells,
        tc: Reading {
            input: Input::Unresolved(unavailable),
            assumptions: IDENTITY_BASIS,
        },
        sequence: Reading {
            input: Input::Unresolved(unavailable),
            assumptions: IDENTITY_BASIS,
        },
        window_time: Reading {
            input: Input::Unresolved(unavailable),
            assumptions: TIME_BASIS,
        },
        params: Params::unavailable(unavailable),
    };
    if let Some(cell) = row.cell(Column::Tc) {
        row.tc = integer(cell, Column::Tc, line, diagnostics);
    }
    if let Some(cell) = row.cell(Column::Sequence) {
        row.sequence = integer(cell, Column::Sequence, line, diagnostics);
    }
    if let Some(cell) = row.cell(Column::WindowTime) {
        row.window_time = integer(cell, Column::WindowTime, line, diagnostics);
    }
    if row.cell(Column::Timeout).is_some() {
        row.window_time = Reading {
            input: Input::Unresolved(Uncertainty::LegacyTimeoutMeaning),
            assumptions: &[Assumption::Hc146Csv, Assumption::Hc147Header],
        };
    }
    if let Some(cell) = row.cell(Column::Params) {
        row.params = params::parse(cell, line, diagnostics);
    }
    if let Some(cell) = row.cell(Column::Command)
        && matches!(cell.input(), Input::Unresolved(Uncertainty::DashIdentity))
    {
        diagnostics.push(Diagnostic {
            severity: Severity::Unresolved,
            kind: DiagnosticKind::DashColumn(Column::Command),
            line,
            span: cell.span(),
        });
    }
    row
}

fn integer(
    cell: &Cell,
    column: Column,
    line: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Reading<u64> {
    let time = column == Column::WindowTime;
    let input = integer_input(cell.input(), time);
    if let Input::Unresolved(reason) = input {
        diagnostics.push(Diagnostic {
            severity: if reason == Uncertainty::NonDecimalInteger {
                Severity::Error
            } else {
                Severity::Unresolved
            },
            kind: DiagnosticKind::Integer { column, reason },
            line,
            span: cell.span(),
        });
    }
    let assumptions = if matches!(input, Input::DashAsEmpty) {
        &[
            Assumption::Hc146Csv,
            Assumption::Hc147Header,
            Assumption::Hc148Dash,
        ][..]
    } else if time {
        TIME_BASIS
    } else {
        IDENTITY_BASIS
    };
    Reading { input, assumptions }
}

// HC-149/191 share Rust's Unicode whitespace definition. Detection never changes the value.
fn has_surrounding_whitespace(value: &str) -> bool {
    value.trim() != value
}

// One numeric reader for decoded document cells and decoded external reference values (HC-149).
fn integer_input(input: Input<&str>, time: bool) -> Input<u64> {
    match input {
        Input::Empty if time => Input::Empty,
        Input::Empty => Input::Unresolved(Uncertainty::EmptyIdentity),
        Input::DashAsEmpty => Input::DashAsEmpty,
        Input::Unresolved(reason) => Input::Unresolved(reason),
        Input::Value(value) => {
            let reason = if !time && has_surrounding_whitespace(value) {
                Some(Uncertainty::SurroundingWhitespace)
            } else if !time && value == "0" {
                Some(Uncertainty::ZeroIdentity)
            } else if !time && value.starts_with('0') {
                Some(Uncertainty::LeadingZeroIdentity)
            } else if !time && (value.starts_with('-') || value.starts_with('+')) {
                Some(Uncertainty::SignedIdentity)
            } else if !value.bytes().all(|byte| byte.is_ascii_digit()) {
                Some(if time {
                    Uncertainty::WindowTimeNotation
                } else {
                    Uncertainty::NonDecimalInteger
                })
            } else {
                None
            };
            if let Some(reason) = reason {
                Input::Unresolved(reason)
            } else {
                match value.parse::<u64>() {
                    Ok(value) => Input::Value(value),
                    Err(_) => Input::Unresolved(Uncertainty::IntegerOverflow),
                }
            }
        }
    }
}

fn structure(rows: &[Row]) -> Vec<TestCase> {
    let mut cases: Vec<TestCase> = Vec::new();
    let mut tc_positions = BTreeMap::new();
    let mut slot_positions = BTreeMap::new();
    for row in rows {
        if let (Input::Value(tc), Input::Value(sequence)) = (&row.tc.input, &row.sequence.input) {
            let tc_index = *tc_positions.entry(*tc).or_insert_with(|| {
                let index = cases.len();
                cases.push(TestCase {
                    number: *tc,
                    slots: Vec::new(),
                    assumptions: IDENTITY_BASIS,
                });
                index
            });
            let slot_index = *slot_positions.entry((*tc, *sequence)).or_insert_with(|| {
                let index = cases[tc_index].slots.len();
                cases[tc_index].slots.push(Slot {
                    sequence: *sequence,
                    rows: Vec::new(),
                    assumptions: IDENTITY_BASIS,
                });
                index
            });
            cases[tc_index].slots[slot_index].rows.push(row.id);
        }
    }
    cases
}
