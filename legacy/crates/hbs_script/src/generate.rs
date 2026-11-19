use crate::{Document, GenerateError, LineKind};
use hbs_doc::Column;
use std::ops::Range;

/// The exact spelling and column order belong to hbs_doc (R3).
pub const COLUMNS: [Column; 6] = [
    Column::Tc,
    Column::Sequence,
    Column::Command,
    Column::Params,
    Column::WindowTime,
    Column::Description,
];

/// CSV quoting and physical-line handling have not been tested with hilbench.
pub const INTEGRATION_ASSUMPTIONS: &[&str] = &["HC-146"];
pub const INTEGRATION_STATUS: &str = "연동 미검증";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvLineKind {
    Header,
    Row,
    Comment,
    Blank,
    Raw,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvLine {
    pub number: usize,
    pub source_line: Option<usize>,
    pub kind: CsvLineKind,
    /// Absolute generated UTF-8 bytes, including the exact line terminator.
    pub bytes: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceMap {
    /// Entry i represents generated physical line i+1. Header has no source.
    pub csv_to_source: Vec<CsvLine>,
    /// Entry i represents source physical line i+1. tc/slot have no output.
    pub source_to_csv: Vec<Option<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowOrigin {
    Row { line: usize },
    Slot { line: usize },
    Empty,
}

/// Only structured rows have a WindowTime origin. Raw remains opaque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedRow {
    pub csv_line: usize,
    pub source_line: usize,
    pub tc_line: usize,
    pub slot_line: usize,
    pub window: WindowOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCsv {
    pub bytes: Vec<u8>,
    pub map: SourceMap,
    pub rows: Vec<GeneratedRow>,
    pub integration_assumptions: &'static [&'static str],
}

impl Document {
    /// Emits no partial CSV on syntax errors. CSV validity of raw is not checked.
    pub fn generate(&self) -> Result<GeneratedCsv, GenerateError> {
        if !self.diagnostics.is_empty() {
            return Err(GenerateError {
                diagnostics: self.diagnostics.clone(),
            });
        }
        let mut generated = GeneratedCsv {
            bytes: Vec::new(),
            map: SourceMap {
                csv_to_source: Vec::new(),
                source_to_csv: vec![None; self.lines.len()],
            },
            rows: Vec::new(),
            integration_assumptions: INTEGRATION_ASSUMPTIONS,
        };
        let header = COLUMNS.map(Column::name).join(",") + "\n";
        generated.push(header.as_bytes(), None, CsvLineKind::Header);
        for line in &self.lines {
            let (text, kind) = match &line.kind {
                LineKind::Row {
                    command,
                    params,
                    window,
                    description,
                    tc_line,
                    slot_line,
                } => {
                    // These links are private parser output, never caller-provided IDs.
                    let LineKind::Tc { number: tc } = &self.lines[tc_line - 1].kind else {
                        unreachable!("parser linked a row to a non-tc line");
                    };
                    let LineKind::Slot {
                        number: sequence,
                        window: slot_window,
                        ..
                    } = &self.lines[slot_line - 1].kind
                    else {
                        unreachable!("parser linked a row to a non-slot line");
                    };
                    let (time, origin) = match (window, slot_window) {
                        (Some(value), _) => {
                            (value.as_str(), WindowOrigin::Row { line: line.number })
                        }
                        (None, Some(value)) => {
                            (value.as_str(), WindowOrigin::Slot { line: *slot_line })
                        }
                        (None, None) => ("", WindowOrigin::Empty),
                    };
                    generated.rows.push(GeneratedRow {
                        csv_line: generated.map.csv_to_source.len() + 1,
                        source_line: line.number,
                        tc_line: *tc_line,
                        slot_line: *slot_line,
                        window: origin,
                    });
                    (
                        csv_row([tc, sequence, command, params, time, description]),
                        CsvLineKind::Row,
                    )
                }
                LineKind::Comment { text } => (text.clone() + "\n", CsvLineKind::Comment),
                LineKind::Blank => ("\n".to_owned(), CsvLineKind::Blank),
                LineKind::Raw { csv } => (csv.clone(), CsvLineKind::Raw),
                LineKind::Tc { .. } | LineKind::Slot { .. } => continue,
                LineKind::Invalid => unreachable!("invalid lines always have diagnostics"),
            };
            generated.push(text.as_bytes(), Some(line.number), kind);
        }
        Ok(generated)
    }
}

impl GeneratedCsv {
    fn push(&mut self, bytes: &[u8], source_line: Option<usize>, kind: CsvLineKind) {
        let start = self.bytes.len();
        self.bytes.extend_from_slice(bytes);
        let number = self.map.csv_to_source.len() + 1;
        if let Some(source_line) = source_line {
            self.map.source_to_csv[source_line - 1] = Some(number);
        }
        self.map.csv_to_source.push(CsvLine {
            number,
            source_line,
            kind,
            bytes: start..self.bytes.len(),
        });
    }
}

fn csv_row(values: [&str; 6]) -> String {
    let mut output = String::new();
    for (index, value) in values.into_iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        // Prevent a literal first cell beginning with # from becoming a comment
        // in hbs_doc. No content is trimmed; trim_start is only a quote decision.
        if value.contains([',', '"']) || (index == 0 && value.trim_start().starts_with('#')) {
            output.push('"');
            for ch in value.chars() {
                if ch == '"' {
                    output.push('"');
                }
                output.push(ch);
            }
            output.push('"');
        } else {
            output.push_str(value);
        }
    }
    output.push('\n');
    output
}
