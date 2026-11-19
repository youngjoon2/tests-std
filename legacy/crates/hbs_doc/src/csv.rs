use crate::{
    Assumption, Column, Diagnostic, DiagnosticKind, Input, LineEnding, ParseError, Severity, Span,
    Uncertainty,
};

/// Format-independent physical CSV view. No header, identity, Params or dash semantics.
#[derive(Clone, Debug)]
pub struct CsvText {
    source: String,
    lines: Vec<CsvLine>,
}

impl CsvText {
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let source = std::str::from_utf8(bytes).map_err(|error| ParseError::InvalidUtf8 {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        })?;
        Ok(Self::from_text(source))
    }

    pub fn from_text(source: &str) -> Self {
        Self {
            source: source.to_owned(),
            lines: physical_lines(source).collect(),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.source.as_bytes()
    }

    pub fn bom(&self) -> Option<Span> {
        leading_bom(&self.source)
    }

    pub fn lines(&self) -> &[CsvLine] {
        &self.lines
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvLineKind {
    Cells,
    Blank,
    /// Appearance only; acceptance as a comment belongs to the consuming format.
    CommentLike,
    Unresolved(Uncertainty),
}

#[derive(Clone, Debug)]
pub struct CsvLine {
    pub number: usize,
    /// Includes the original ending, excludes the leading BOM.
    pub span: Span,
    pub content: Span,
    pub ending: LineEnding,
    pub kind: CsvLineKind,
    pub(crate) cells: Vec<Cell>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvCell<'a> {
    pub span: Span,
    pub decoded: Result<&'a str, Uncertainty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvIssue {
    pub span: Span,
    pub reason: Uncertainty,
}

impl CsvLine {
    pub fn cells(&self) -> impl ExactSizeIterator<Item = CsvCell<'_>> {
        self.cells.iter().map(|cell| CsvCell {
            span: cell.span(),
            decoded: cell.decoded(),
        })
    }

    pub fn issues(&self) -> impl Iterator<Item = CsvIssue> + '_ {
        self.diagnostics.iter().filter_map(|diagnostic| {
            if let DiagnosticKind::Csv(reason) = diagnostic.kind {
                Some(CsvIssue {
                    span: diagnostic.span,
                    reason,
                })
            } else {
                None
            }
        })
    }
}

fn leading_bom(source: &str) -> Option<Span> {
    source
        .starts_with('\u{feff}')
        .then_some(Span { start: 0, end: 3 })
}

/// Shared scanner used directly by Document and CsvText. Recovery never rescans a tail.
pub(crate) fn physical_lines(source: &str) -> impl Iterator<Item = CsvLine> + '_ {
    let mut position = leading_bom(source).map_or(0, |span| span.end);
    let bytes = source.as_bytes();
    let mut number = 0;
    let mut ambiguous_tail = false;
    let mut first_ending = None;
    let mut mixed_reported = false;
    std::iter::from_fn(move || {
        if position == bytes.len() {
            return None;
        }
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
        number += 1;
        let content = Span { start, end };
        let ending_span = Span {
            start: end,
            end: position,
        };
        let mut diagnostics = Vec::new();
        if ending == LineEnding::Cr {
            diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::Csv(Uncertainty::LoneCarriageReturn),
                line: number,
                span: ending_span,
            });
        }
        if ending != LineEnding::None {
            if first_ending.is_some_and(|first| first != ending) && !mixed_reported {
                mixed_reported = true;
                diagnostics.push(Diagnostic {
                    severity: Severity::Unresolved,
                    kind: DiagnosticKind::Csv(Uncertainty::MixedLineEndings),
                    line: number,
                    span: ending_span,
                });
            }
            first_ending.get_or_insert(ending);
        }
        let text = &source[start..end];
        let physical_uncertainty = if ambiguous_tail {
            Some(Uncertainty::QuotedLineBreak)
        } else if !text.is_empty() && text.trim().is_empty() {
            Some(Uncertainty::WhitespaceOnlyLine)
        } else {
            None
        };
        let mut parsed_cells = Vec::new();
        let kind = if let Some(reason) = physical_uncertainty {
            diagnostics.push(Diagnostic {
                severity: Severity::Unresolved,
                kind: DiagnosticKind::Csv(reason),
                line: number,
                span: content,
            });
            CsvLineKind::Unresolved(reason)
        } else if text.is_empty() {
            CsvLineKind::Blank
        } else if text.trim_start().starts_with('#') {
            CsvLineKind::CommentLike
        } else {
            parsed_cells = cells(
                text,
                start,
                number,
                ending != LineEnding::None,
                &mut diagnostics,
            );
            if parsed_cells
                .iter()
                .any(|cell| cell.decoded() == Err(Uncertainty::QuotedLineBreak))
            {
                ambiguous_tail = true;
                CsvLineKind::Unresolved(Uncertainty::QuotedLineBreak)
            } else {
                CsvLineKind::Cells
            }
        };
        Some(CsvLine {
            number,
            span: Span {
                start,
                end: position,
            },
            content,
            ending,
            kind,
            cells: parsed_cells,
            diagnostics,
        })
    })
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub(crate) span: Span,
    pub(crate) column: Option<Column>,
    decoded: Result<String, Uncertainty>,
    // Boundaries in decoded bytes -> absolute source bytes; only quoted cells need a map.
    map: Option<Vec<usize>>,
}

impl Cell {
    pub fn span(&self) -> Span {
        self.span
    }

    pub fn column(&self) -> Option<Column> {
        self.column
    }

    pub fn decoded(&self) -> Result<&str, Uncertainty> {
        self.decoded.as_deref().map_err(|reason| *reason)
    }

    pub fn input(&self) -> Input<&str> {
        match self.decoded() {
            Err(reason) => Input::Unresolved(reason),
            Ok("") => Input::Empty,
            Ok("-") => match self.column {
                Some(Column::Params | Column::WindowTime | Column::Description) => {
                    Input::DashAsEmpty
                }
                Some(Column::Tc | Column::Sequence | Column::Command) => {
                    Input::Unresolved(Uncertainty::DashIdentity)
                }
                _ => Input::Value("-"),
            },
            Ok(value) => Input::Value(value),
        }
    }

    pub fn assumptions(&self) -> &'static [Assumption] {
        if matches!(self.input(), Input::DashAsEmpty) {
            &[
                Assumption::Hc146Csv,
                Assumption::Hc147Header,
                Assumption::Hc148Dash,
            ]
        } else if self.column.is_some() {
            &[Assumption::Hc146Csv, Assumption::Hc147Header]
        } else {
            &[Assumption::Hc146Csv]
        }
    }

    pub(crate) fn source_span(&self, start: usize, end: usize) -> Span {
        match &self.map {
            Some(map) => match (map.get(start), map.get(end)) {
                (Some(&start), Some(&end)) => Span { start, end },
                _ => self.span,
            },
            None => Span {
                start: self.span.start + start,
                end: self.span.start + end,
            },
        }
    }

    pub(crate) fn decoded_span(&self, span: Span) -> Option<Span> {
        match &self.map {
            Some(map) => Some(Span {
                start: map.binary_search(&span.start).ok()?,
                end: map.binary_search(&span.end).ok()?,
            }),
            None => Some(Span {
                start: span.start.checked_sub(self.span.start)?,
                end: span.end.checked_sub(self.span.start)?,
            }),
        }
    }
}

/// Physical-line recovery is a Studio policy, not a claim that hilbench forbids multiline CSV.
pub(crate) fn cells(
    text: &str,
    offset: usize,
    line: usize,
    has_ending: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Cell> {
    let bytes = text.as_bytes();
    let mut result = Vec::new();
    let mut start = 0;
    loop {
        let mut end = start;
        let mut problem = None;
        let mut map = None;
        let value;
        if bytes.get(start) == Some(&b'"') {
            let mut decoded = Vec::new();
            let mut boundaries = vec![offset + start + 1];
            end += 1;
            let mut closed = false;
            while end < bytes.len() {
                if bytes[end] == b'"' {
                    if bytes.get(end + 1) == Some(&b'"') {
                        decoded.push(b'"');
                        end += 2;
                        boundaries.push(offset + end);
                    } else {
                        end += 1;
                        closed = true;
                        break;
                    }
                } else {
                    // HC-146 (r2): # within this physical cell is ordinary content.
                    // A # at the start of a continuation line is handled by Document's unresolved context.
                    decoded.push(bytes[end]);
                    end += 1;
                    boundaries.push(offset + end);
                }
            }
            if !closed {
                problem = Some(if has_ending {
                    Uncertainty::QuotedLineBreak
                } else {
                    Uncertainty::UnclosedCsvQuote
                });
            } else if end < bytes.len() && bytes[end] != b',' {
                problem = Some(Uncertainty::CsvQuotePlacement);
                while end < bytes.len() && bytes[end] != b',' {
                    end += 1;
                }
            }
            // We only remove ASCII quote bytes from valid UTF-8, so this conversion cannot fail.
            value = String::from_utf8(decoded).map_err(|_| Uncertainty::CsvQuotePlacement);
            map = Some(boundaries);
        } else {
            while end < bytes.len() && bytes[end] != b',' {
                if bytes[end] == b'"' {
                    problem = Some(Uncertainty::CsvQuotePlacement);
                }
                end += 1;
            }
            value = Ok(text[start..end].to_owned());
        }
        let span = Span {
            start: offset + start,
            end: offset + end,
        };
        let decoded = if let Some(reason) = problem {
            diagnostics.push(Diagnostic {
                severity: if reason == Uncertainty::UnclosedCsvQuote {
                    Severity::Error
                } else {
                    Severity::Unresolved
                },
                kind: DiagnosticKind::Csv(reason),
                line,
                span,
            });
            Err(reason)
        } else {
            value
        };
        result.push(Cell {
            span,
            column: None,
            decoded,
            map,
        });
        if end == bytes.len() {
            break;
        }
        start = end + 1;
    }
    result
}
