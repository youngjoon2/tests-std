use crate::{Contract, Query};
use hbs_catalog::InvalidContractId;
use hbs_rpc::{Exit, Output};
use std::fmt;

// FB-1 / ST-3: same small diagnostic budget as RPC, independent of input size.
const EXCERPT_BYTES: usize = 512;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Excerpt {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

impl Excerpt {
    pub(crate) fn new(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes[..bytes.len().min(EXCERPT_BYTES)].to_vec(),
            truncated: bytes.len() > EXCERPT_BYTES,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostics {
    /// None means RPC did not supply a captured output, not empty output.
    pub stdout: Option<Excerpt>,
    pub stderr: Option<Excerpt>,
    /// Some(Exit { code: None }) differs from no observed exit at all.
    pub exit: Option<Exit>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ShapeProblem {
    Missing,
    Null,
    ExpectedObject,
    ExpectedArray,
    ExpectedString,
    ExpectedBoolean,
    ExpectedInteger,
    ExpectedNonnegativeInteger,
    ExpectedPositiveInteger,
    ExpectedSha256,
    EventSequenceGap,
    ExpectedNumber,
    JobIdMismatch,
    ExpectedStringOrInteger,
    ExpectedStringOrObject,
    ExpectedSingleText,
    ForbiddenField,
    /// HC-196: decoded key repeated in an object whose fields we read.
    DuplicateKey {
        key: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    MissingExecutable,
    Execution(Box<hbs_rpc::Error>),
    CaptureLimit,
    EmptyStdout,
    InvalidUtf8 {
        valid_up_to: usize,
    },
    InvalidJson {
        detail: String,
    },
    Shape {
        path: String,
        problem: ShapeProblem,
        excerpt: Excerpt,
    },
    UnknownSchema {
        excerpt: Excerpt,
    },
    Envelope {
        code: String,
        message: String,
    },
    ExitMismatch,
    /// A code-maintenance defect in the fixed evidence table, never a remote ID.
    ContractDefinition(InvalidContractId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    pub kind: ErrorKind,
    pub diagnostics: Box<Diagnostics>,
    pub contracts: &'static [Contract],
}

impl Error {
    pub(crate) fn execution(query: &Query, failure: hbs_rpc::RunError) -> Self {
        Self {
            kind: ErrorKind::Execution(failure.error),
            diagnostics: Box::new(Diagnostics {
                stdout: failure.observed.stdout.as_deref().map(Excerpt::new),
                stderr: failure.observed.stderr.as_deref().map(Excerpt::new),
                exit: failure.observed.exit,
            }),
            contracts: query.contracts(),
        }
    }
    pub(crate) fn without_output(query: &Query, kind: ErrorKind) -> Self {
        Self {
            kind,
            diagnostics: Box::new(Diagnostics {
                stdout: None,
                stderr: None,
                exit: None,
            }),
            contracts: query.contracts(),
        }
    }

    pub(crate) fn captured(query: &Query, kind: ErrorKind, output: &Output) -> Self {
        Self {
            kind,
            diagnostics: Box::new(Diagnostics {
                stdout: Some(Excerpt::new(&output.stdout)),
                stderr: Some(Excerpt::new(&output.stderr)),
                exit: Some(output.exit),
            }),
            contracts: query.contracts(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "query failed: {:?}; exit={:?}",
            self.kind, self.diagnostics.exit
        )
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Execution(error) => Some(error),
            ErrorKind::ContractDefinition(error) => Some(error),
            _ => None,
        }
    }
}
