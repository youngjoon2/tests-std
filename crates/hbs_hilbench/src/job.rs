//! One-shot job requests and observations; no execution verdict or scheduler.
use crate::{Contract, ErrorKind, RawJson, wire};
use hbs_rpc::{Message, mcp::McpError};
use std::{future::Future, path::PathBuf, pin::Pin};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Feature {
    Inspect,
    Start,
    Get,
    Cancel,
    Summary,
}

impl Feature {
    pub fn contracts(&self) -> &'static [Contract] {
        match self {
            Self::Inspect => wire::inspect_contracts(),
            Self::Start | Self::Get | Self::Cancel => wire::job_contracts(),
            Self::Summary => wire::summary_contracts(),
        }
    }
}

/// Opaque decoded string. No trimming, validation, or inferred identifier syntax.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobId(String);

impl JobId {
    pub fn from_saved(value: String) -> Self {
        Self(value)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Every supplied input was explicitly confirmed by the caller. No defaults.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MockRun {
    pub script: PathBuf,
    pub bench_config: Option<PathBuf>,
    pub elf_path: Option<PathBuf>,
    pub report: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobState {
    Queued,
    Running,
    Cancelling,
    Passed,
    Failed,
    Error,
    Cancelled,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobStatus {
    pub raw: String,
    pub state: JobState,
}

impl JobStatus {
    pub fn is_active(&self) -> bool {
        matches!(
            self.state,
            JobState::Queued | JobState::Running | JobState::Cancelling
        )
    }
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.state,
            JobState::Passed | JobState::Failed | JobState::Error | JobState::Cancelled
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StartedJob {
    pub id: JobId,
    pub status: JobStatus,
    pub data: RawJson,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobProgress {
    /// Exact JSON number token, never rounded or treated as completion.
    pub progress: Option<String>,
    pub phase: Option<String>,
    /// Record ordering only; its type is unspecified and it is never a position.
    pub sequence: Option<RawJson>,
    pub current_tc: Option<String>,
    pub current_sequence: Option<String>,
}

impl JobProgress {
    /// Same row-lookup spelling as InspectLocation, only when both keys exist.
    pub fn row_reference(&self) -> Option<(&str, &str)> {
        Some((
            self.current_tc.as_deref()?,
            self.current_sequence.as_deref()?,
        ))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobSnapshot {
    pub id: JobId,
    pub status: JobStatus,
    /// Observed integer token, even for nonterminal states; not a bench code.
    pub observed_exit_code: Option<String>,
    pub error: Option<RawJson>,
    pub progress: JobProgress,
    pub debug: Option<Box<crate::DebugSnapshot>>,
    pub data: RawJson,
}

impl JobSnapshot {
    pub fn terminal_exit_code(&self) -> Option<&str> {
        self.status
            .is_terminal()
            .then_some(self.observed_exit_code.as_deref())
            .flatten()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobRejection {
    pub code: String,
    pub message: String,
}

impl JobRejection {
    pub fn is_busy(&self) -> bool {
        wire::is_busy(&self.code)
    }
}

#[derive(Clone, Debug)]
pub enum JobFailure {
    Invalid(ErrorKind),
    /// Tool failure keeps a valid envelope or its parsing error as evidence.
    ToolFailure {
        envelope: Box<Result<RawJson, ErrorKind>>,
    },
    /// Includes JSON-RPC rejection, invalid result, and no response distinctly.
    Mcp(McpError),
}

#[derive(Clone, Debug)]
pub enum StartOutcome {
    Started(StartedJob),
    NotStarted(JobRejection),
    Unknown(JobFailure),
}

#[derive(Clone, Debug)]
pub enum GetJobOutcome {
    Snapshot(JobSnapshot),
    NotFound(JobRejection),
    Envelope(JobRejection),
    Failed(JobFailure),
}

#[derive(Clone, Debug)]
pub enum CancelOutcome {
    /// Acceptance only, never a terminal job state.
    Accepted {
        data: RawJson,
    },
    Rejected(JobRejection),
    Unknown(JobFailure),
}

macro_rules! outcome_contracts {
    ($($name:ty),+ $(,)?) => {$(
        impl $name {
            pub fn contracts(&self) -> &'static [Contract] { wire::job_contracts() }
        }
    )+};
}
outcome_contracts!(CancelOutcome, JobFailure);

impl StartOutcome {
    pub fn contracts(&self) -> &'static [Contract] {
        let debug = match self {
            Self::Started(job) => wire::data_has_debug(&job.data),
            Self::Unknown(failure) => wire::failure_has_debug(failure),
            Self::NotStarted(_) => false,
        };
        if debug {
            wire::debug_contracts()
        } else {
            wire::job_contracts()
        }
    }
}
impl GetJobOutcome {
    pub fn contracts(&self) -> &'static [Contract] {
        let debug = match self {
            Self::Snapshot(job) => job.debug.is_some(),
            Self::Failed(failure) => wire::failure_has_debug(failure),
            Self::NotFound(_) | Self::Envelope(_) => false,
        };
        if debug {
            wire::debug_contracts()
        } else {
            wire::job_contracts()
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobRecord {
    pub feature: Feature,
    pub workspace: PathBuf,
    pub protocol_version: String,
    pub tool: RawJson,
    pub arguments: RawJson,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StartRecord {
    pub call: JobRecord,
    pub input: MockRun,
    pub sent_script: String,
}

#[derive(Clone, Debug)]
pub struct JobResponse<R, O> {
    pub request: R,
    pub outcome: O,
    /// MCP errors preserve any original response inside the McpError itself.
    pub response: Option<Message>,
    pub contracts: &'static [Contract],
}

pub type JobPending<R, O> = Pin<Box<dyn Future<Output = JobResponse<R, O>> + Send>>;

impl StartOutcome {
    /// Process-free surface, using the same decoder as the live request.
    pub fn decode(message: &Message) -> Self {
        wire::start_decode(message)
    }
}
impl GetJobOutcome {
    pub fn decode(message: &Message, id: &JobId) -> Self {
        wire::get_job_decode(message, id)
    }
}
impl CancelOutcome {
    pub fn decode(message: &Message) -> Self {
        wire::cancel_decode(message)
    }
}

pub(crate) fn finish<R, O>(
    record: R,
    result: Result<Message, McpError>,
    decode: impl FnOnce(&Message) -> O,
    failure: impl FnOnce(JobFailure) -> O,
) -> JobResponse<R, O> {
    let (outcome, response) = match result {
        Ok(message) => (decode(&message), Some(message)),
        Err(error) => (failure(JobFailure::Mcp(error)), None),
    };
    JobResponse {
        request: record,
        outcome,
        response,
        contracts: wire::job_contracts(),
    }
}
