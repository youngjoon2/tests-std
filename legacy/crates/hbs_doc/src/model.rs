use std::fmt;

/// Half-open UTF-8 byte offsets in the original document, never UTF-16 offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assumption {
    Hc186Utf8Only,
    Hc146Csv,
    Hc147Header,
    Hc148Dash,
    Hc149Identity,
    Hc150Params,
    Hc187WindowTimeDigits,
}

impl Assumption {
    pub fn contract_id(self) -> &'static str {
        match self {
            Self::Hc146Csv => "HC-146",
            Self::Hc147Header => "HC-147",
            Self::Hc148Dash => "HC-148",
            Self::Hc149Identity => "HC-149",
            Self::Hc150Params => "HC-150",
            Self::Hc186Utf8Only => "HC-186",
            Self::Hc187WindowTimeDigits => "HC-187",
        }
    }
}

/// Unresolved means the reader does not assert hilbench's interpretation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uncertainty {
    HeaderUnavailable,
    MalformedRow,
    CsvQuotePlacement,
    UnclosedCsvQuote,
    QuotedLineBreak,
    MixedLineEndings,
    LoneCarriageReturn,
    WhitespaceOnlyLine,
    DashIdentity,
    EmptyIdentity,
    ZeroIdentity,
    LeadingZeroIdentity,
    SignedIdentity,
    NonDecimalInteger,
    IntegerOverflow,
    WindowTimeNotation,
    LegacyTimeoutMeaning,
    SingleQuotedParams,
    ParamsQuoteSyntax,
    SurroundingWhitespace,
    EmptyParamPair,
    DuplicateParamKey,
    ParamKeyCase,
    InvalidParamPair,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input<T> {
    Value(T),
    Empty,
    /// The raw/decoded cell remains "-"; HC-148 supplies the empty meaning.
    DashAsEmpty,
    Unresolved(Uncertainty),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading<T> {
    pub input: Input<T>,
    pub assumptions: &'static [Assumption],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Column {
    Tc,
    Sequence,
    Command,
    Params,
    WindowTime,
    Timeout,
    Description,
}

impl Column {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tc => "TC#",
            Self::Sequence => "Sequence",
            Self::Command => "Command",
            Self::Params => "Params",
            Self::WindowTime => "WindowTime",
            Self::Timeout => "Timeout",
            Self::Description => "Description",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "TC#" => Some(Self::Tc),
            "Sequence" => Some(Self::Sequence),
            "Command" => Some(Self::Command),
            "Params" => Some(Self::Params),
            "WindowTime" => Some(Self::WindowTime),
            "Timeout" => Some(Self::Timeout),
            "Description" => Some(Self::Description),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    MissingHeader,
    NonCanonicalHeader,
    UnknownHeaderName,
    DuplicateHeader(Column),
    MissingColumn(Column),
    HeaderOrder,
    ConflictingTimeColumns,
    ColumnCount { expected: usize, actual: usize },
    Csv(Uncertainty),
    Integer { column: Column, reason: Uncertainty },
    DashColumn(Column),
    ParamsMissingKey,
    ParamsMissingEquals,
    Params(Uncertainty),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub kind: DiagnosticKind,
    /// Physical line number, one-based (1 at the empty document's insertion point).
    pub line: usize,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

/// Opaque document-local identity. Equality/hash only; no file or execution order.
/// Use `Document::rows()` or the slot's row list for file order.
///
/// ```compile_fail
/// use hbs_doc::RowId;
/// fn ordered(a: RowId, b: RowId) -> bool { a < b }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowId(pub(crate) usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    None,
    Lf,
    CrLf,
    Cr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Blank,
    Comment,
    Header,
    Data(RowId),
    /// Physical row whose classification is not established (including possible cell continuations).
    Unresolved {
        row: RowId,
        reason: Uncertainty,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: usize,
    /// Includes the ending, excludes the leading file BOM.
    pub span: Span,
    pub content: Span,
    pub ending: LineEnding,
    pub kind: LineKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderStatus {
    Canonical,
    LegacyTimeout,
    Unresolved,
}

#[derive(Clone, Debug)]
pub struct Header {
    pub line: usize,
    pub span: Span,
    pub cells: Vec<crate::Cell>,
    /// Exact name recognition, including in noncanonical headers. Unknown names are None.
    pub columns: Vec<Option<Column>>,
    pub status: HeaderStatus,
    pub assumptions: &'static [Assumption],
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: RowId,
    pub line: usize,
    pub span: Span,
    pub cells: Vec<crate::Cell>,
    pub tc: Reading<u64>,
    pub sequence: Reading<u64>,
    pub window_time: Reading<u64>,
    pub params: crate::Params,
}

impl Row {
    /// Semantic columns are available only for canonical/legacy headers and well-shaped rows.
    pub fn cell(&self, column: Column) -> Option<&crate::Cell> {
        self.cells.iter().find(|cell| cell.column() == Some(column))
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub sequence: u64,
    /// File order, including nonadjacent occurrences.
    pub rows: Vec<RowId>,
    pub assumptions: &'static [Assumption],
}

#[derive(Clone, Debug)]
pub struct TestCase {
    pub number: u64,
    /// First occurrence order, not execution order.
    pub slots: Vec<Slot>,
    pub assumptions: &'static [Assumption],
}
