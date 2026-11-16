use crate::{Assumption, Column, Diagnostic, DiagnosticKind, Input, Severity, Span, Uncertainty};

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
