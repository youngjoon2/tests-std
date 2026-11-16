use crate::{Contract, ErrorKind, RawJson, wire};
use hbs_rpc::{Message, mcp::McpError};
use std::{future::Future, path::PathBuf, pin::Pin};

pub type InspectPending = Pin<Box<dyn Future<Output = InspectResponse> + Send>>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InspectRecord {
    pub path: PathBuf,
    pub sent_path: String,
    pub workspace: PathBuf,
    pub protocol_version: String,
    pub tool: RawJson,
}

impl InspectRecord {
    /// Same adapter used by the live call; preserves original MCP errors.
    pub fn finish(self, result: Result<Message, McpError>) -> InspectResponse {
        let (outcome, response) = match result {
            Ok(message) => (wire::inspect_decode(&message), Some(message)),
            Err(error) => (InspectOutcome::Mcp(error), None),
        };
        InspectResponse {
            request: self,
            outcome,
            response,
            contracts: wire::inspect_contracts(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct InspectResponse {
    pub request: InspectRecord,
    pub outcome: InspectOutcome,
    /// Complete response, preserving unknown fields and the envelope spelling.
    /// MCP failures instead retain their original response inside McpError.
    pub response: Option<Message>,
    pub contracts: &'static [Contract],
}

#[derive(Clone, Debug)]
pub enum InspectOutcome {
    Inspection(Inspection),
    Envelope {
        code: String,
        message: String,
    },
    /// isError takes precedence; an envelope error or parsing problem is kept.
    ToolFailure {
        envelope: Box<Result<Inspection, ErrorKind>>,
    },
    Invalid(ErrorKind),
    /// Rejected / NoResponse / Transport / InvalidResult remain distinct.
    Mcp(McpError),
}

impl InspectOutcome {
    /// Also available on the process-free decoding surface and on failures.
    pub fn contracts(&self) -> &'static [Contract] {
        wire::inspect_contracts()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectTruncation {
    Truncated,
    NotTruncated,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectionScope {
    LimitedStatic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildInspection {
    NotProvided,
}

/// No PASS or executable/readiness flag. Empty errors means none reported.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inspection {
    pub errors: Vec<InspectDiagnostic>,
    pub truncation: InspectTruncation,
    pub command_samples: Option<RawJson>,
    pub scope: InspectionScope,
    pub build: BuildInspection,
}

impl Inspection {
    /// Process-free domain decoder for an MCP result message. Live calls first
    /// pass through McpClient validation; InspectRecord::finish keeps all raw data.
    pub fn decode(message: &Message) -> InspectOutcome {
        wire::inspect_decode(message)
    }

    /// Document 04 §3 L44–45 (HC-086). Applies even to an empty error list.
    pub fn limitation(&self) -> &'static str {
        "제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다. Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다."
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InspectDiagnostic {
    Text(String),
    Location(InspectLocation),
}

impl InspectDiagnostic {
    pub fn source(&self) -> &'static str {
        "hilbench 검사(inspect)"
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InspectLocation {
    pub raw: RawJson,
    pub message: Option<String>,
    /// Exact integer token; the line numbering convention is unknown (Q-15).
    pub line: Option<String>,
    pub tc: Option<String>,
    pub sequence: Option<String>,
    pub command: Option<String>,
}

impl InspectLocation {
    /// Pass these strings unchanged to the model's external row lookup. This
    /// layer never resolves a row, coerces integers, or uses the line number.
    pub fn row_reference(&self) -> (Option<&str>, Option<&str>, Option<&str>) {
        (
            self.tc.as_deref(),
            self.sequence.as_deref(),
            self.command.as_deref(),
        )
    }
}
