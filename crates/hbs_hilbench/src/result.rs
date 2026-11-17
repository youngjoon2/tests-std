//! Caller-supplied result bytes. This surface never retrieves files or assigns a verdict.
use crate::{ContractStatus, ResultHeader, SourceLine, wire};
use hbs_catalog::{ContractId, InvalidContractId};
use hbs_doc::{CsvIssue, LineEnding, Span};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultContract {
    pub id: ContractId,
    pub status: ContractStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultEncodingPolicy {
    /// T092 decision 2; proposed addition to HC-225, not an established RESULT encoding.
    Utf8OnlyUnverifiedProposal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultEvidence {
    pub contracts: Arc<[ResultContract]>,
    pub encoding: ResultEncodingPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultFile {
    pub(crate) source: Vec<u8>,
    /// Ordered, adjacent, complete partition of source, including malformed input.
    pub parts: Vec<ResultPart>,
    pub shape_errors: Vec<ResultShapeError>,
    pub limitations: Vec<ResultLimitation>,
    pub evidence: ResultEvidence,
}

impl ResultFile {
    /// Input errors are data in shape_errors. Err only signals an invalid internal contract ID.
    pub fn parse(bytes: &[u8], header: ResultHeader) -> Result<Self, InvalidContractId> {
        wire::read_result(bytes, header)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.source
    }

    pub fn bytes(&self, span: Span) -> Option<&[u8]> {
        self.source.get(span.start..span.end)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultPart {
    Bom(Span),
    Line(ResultLine),
    /// No encoding conversion or guessed physical positions.
    Undecoded(Span),
}

impl ResultPart {
    pub fn span(&self) -> Span {
        match self {
            Self::Bom(span) | Self::Undecoded(span) => *span,
            Self::Line(line) => line.span,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultLine {
    pub number: usize,
    pub span: Span,
    pub content: Span,
    pub ending: LineEnding,
    pub kind: ResultLineKind,
    pub cells: Vec<ResultCell>,
    pub problems: Vec<ResultLineProblem>,
    pub source_line: Option<SourceLine>,
}

impl ResultLine {
    /// Available only under an exact header and with all cell boundaries established.
    pub fn values(&self) -> Option<ResultValues<'_>> {
        wire::result_values(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultLineKind {
    Header,
    Row,
    /// Cells have no column roles because the header is invalid.
    Unbound,
    Broken,
    NonRow(ResultNonRow),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultNonRow {
    Blank,
    CommentLike,
    WhitespaceOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultCell {
    pub span: Span,
    /// No trimming, number parsing, dash interpretation or inner grammar.
    /// None means the matching CSV issue prevents decoding.
    pub decoded: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultLineProblem {
    ColumnCount {
        expected: usize,
        actual: usize,
    },
    Csv(CsvIssue),
    InvalidSourceLine {
        span: Span,
        evidence: ResultEvidence,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultValues<'a> {
    pub tc: &'a str,
    pub sequence: &'a str,
    pub command: &'a str,
    pub parameters: &'a str,
    pub window_time: &'a str,
    pub description: &'a str,
    pub details: &'a str,
    pub result: &'a str,
    pub reason_code: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultHeaderDifference {
    /// Zero-based cell position. Missing cells have no actual span or text.
    pub index: usize,
    pub expected: Option<&'static str>,
    pub actual_span: Option<Span>,
    pub actual: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultShapeError {
    pub kind: ResultShapeProblem,
    pub evidence: ResultEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultShapeProblem {
    InvalidUtf8 {
        valid_up_to: usize,
        error_len: Option<usize>,
    },
    MissingHeader,
    Header {
        line: usize,
        span: Span,
        differences: Vec<ResultHeaderDifference>,
        problems: Vec<ResultLineProblem>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultLimitation {
    InputCorrespondenceUnknown,
    ReportingCompletenessUnknown,
    NoRows,
    ShapeErrorsPresent,
    BrokenLinesPresent,
    /// Open quotation or unresolved continuation extends to EOF; not a truncation verdict.
    OpenQuoteAtEnd,
    NonRowLinesPresent,
    CsvConventionsUnverified,
}
