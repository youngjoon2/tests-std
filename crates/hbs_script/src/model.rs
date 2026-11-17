use std::{fmt, ops::Range, path::Path, path::PathBuf};

pub const SOURCE_EXTENSION: &str = "hbtc";
pub const GENERATED_EXTENSION: &str = "csv";

/// Lexical path operation only: no existence checks, IO or path resolution.
/// ASCII case-insensitive extension matching is the Studio Windows policy.
pub fn generated_csv_path(source: &Path) -> Result<PathBuf, PathError> {
    match source.extension().and_then(|extension| extension.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case(SOURCE_EXTENSION) => {
            Ok(source.with_extension(GENERATED_EXTENSION))
        }
        _ => Err(PathError::NotAuthoringPath),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    NotAuthoringPath,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a .hbtc source path")
    }
}
impl std::error::Error for PathError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidUtf8 {
        valid_up_to: usize,
        error_len: Option<usize>,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUtf8 { valid_up_to, .. } => {
                write!(f, "invalid UTF-8 at byte {valid_up_to}")
            }
        }
    }
}
impl std::error::Error for ParseError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
    None,
}

/// Ranges are absolute UTF-8 byte offsets, excluding the initial BOM.
/// Line numbers and diagnostic columns are one-based; columns count scalars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    pub content: Range<usize>,
    pub full: Range<usize>,
    pub ending: LineEnding,
    pub kind: LineKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    Tc {
        number: String,
    },
    Slot {
        number: String,
        window: Option<String>,
        tc_line: usize,
    },
    Row {
        command: String,
        params: String,
        window: Option<String>,
        description: String,
        tc_line: usize,
        slot_line: usize,
    },
    /// Includes the leading #; indentation is syntax, not comment content.
    Comment {
        text: String,
    },
    Blank,
    /// Decoded physical CSV line, including its exact optional terminator.
    Raw {
        csv: String,
    },
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    InvalidIndentation,
    SlotOutsideTc,
    RowOutsideSlot,
    UnknownHeading,
    MissingTcNumber,
    MissingSlotNumber,
    MissingWindowValue,
    EmptyCommand,
    ExpectedSeparator,
    UnexpectedText,
    UnterminatedQuote,
    InvalidEscape,
    CellLineBreak,
    ExpectedRawQuote,
    EmptyRaw,
    MultipleRawLines,
    RawWithoutTerminator,
    RawSplitCrLf,
}

/// A primary syntax error per invalid physical line, plus raw boundary errors.
/// `original` is the entire content of that source line, without BOM/terminator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub line: usize,
    pub column: usize,
    pub byte_offset: usize,
    pub original: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateError {
    pub diagnostics: Vec<Diagnostic>,
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "authoring syntax errors: {}", self.diagnostics.len())
    }
}
impl std::error::Error for GenerateError {}
