use hbs_rpc::{EndReason, Exit, Id, Message, RawValue};
use std::{ffi::OsString, path::PathBuf};

/// Caller-resolved invocation. No discovery or vendor defaults.
#[derive(Clone, Debug)]
pub struct Launch {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub workspace: PathBuf,
    pub environment: Vec<(OsString, OsString)>,
    pub confirmation: Option<LaunchConfirmation>,
}

/// The caller obtained this confirmation for this launch.
/// This is neither an isolation claim nor a remembered preference.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LaunchConfirmation {
    UserConfirmedMcpInheritance,
}

#[derive(Clone, Debug)]
pub struct StdioMcpServer {
    pub name: String,
    pub command: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct SessionOptions {
    pub mcp_servers: Vec<StdioMcpServer>,
    /// Opaque caller-supplied JSON. Its spelling and nested duplicate keys survive.
    pub meta: Option<Box<RawValue>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Initialize,
    NewSession,
    SetConfig,
    Prompt,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InvalidKind {
    MissingField,
    WrongType,
    InvalidValue,
    DuplicateKey { key: String },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Invalid {
    pub field: String,
    pub kind: InvalidKind,
}

#[derive(Clone, Debug)]
pub enum ErrorKind {
    Transport(Box<hbs_rpc::Error>),
    NoResponse(Box<EndReason>),
    Rejected {
        operation: Operation,
        authentication_required: bool,
    },
    VersionMismatch {
        received: Box<RawValue>,
    },
    Invalid(Invalid),
    InvalidPrompt {
        index: usize,
        problem: Invalid,
    },
    WorkspaceNotUnicode,
    LaunchNotConfirmed,
    InvalidSessionOptions(Invalid),
    WrongPhase,
    TurnInProgress,
    AlreadyCancelled,
    PermissionNotPending,
    OptionNotSelectable,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub kind: ErrorKind,
    /// Whole incoming message, including error code/message/data and extensions.
    pub message: Option<Box<Message>>,
    /// Startup failures and response loss terminate the owned tree. None means
    /// cleanup was not attempted (for example a local validation error).
    pub cleanup: Option<Result<Exit, Box<hbs_rpc::Error>>>,
}
impl Error {
    pub(crate) fn new(kind: ErrorKind) -> Self {
        Self {
            kind,
            message: None,
            cleanup: None,
        }
    }
    pub(super) fn at(mut self, message: &Message) -> Self {
        self.message = Some(Box::new(message.clone()));
        self
    }
}
impl From<hbs_rpc::Error> for Error {
    fn from(value: hbs_rpc::Error) -> Self {
        Self::new(ErrorKind::Transport(Box::new(value)))
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ACP: {:?}", self.kind)
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Debug)]
pub struct Initialization {
    pub response: Message,
    pub capabilities: Box<RawValue>,
    pub agent_info: Option<Box<RawValue>>,
    pub auth_methods: Option<Box<RawValue>>,
}
#[derive(Clone, Debug)]
pub struct SessionInfo {
    pub id: String,
    pub config: Option<Vec<hbs_wire::acp::config::ConfigOption>>,
    pub response: Message,
}

pub use hbs_wire::acp::StopReason;
#[derive(Clone, Debug)]
pub struct TurnResult {
    pub stop_reason: StopReason,
    pub response: Message,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UpdateKind {
    Known(String),
    Unknown(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OptionKind {
    AllowOnce,
    RejectOnce,
    AllowAlways,
    RejectAlways,
    Unknown(String),
}
#[derive(Clone, Debug)]
pub struct PermissionOption {
    pub id: String,
    pub name: String,
    pub kind: OptionKind,
}
/// Opaque local identity; wire IDs cannot accidentally decide another request.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct PermissionToken(pub(super) u64);
#[derive(Clone, Debug)]
pub struct Permission {
    pub token: PermissionToken,
    pub request: Message,
    pub tool_call_id: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub locations: Option<Vec<String>>,
    pub options: Vec<PermissionOption>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Denial {
    UnknownKind,
    ScopeUnavailable,
    Execute,
    OutsideWorkspace,
    /// An `edit`, `delete` or `move` request without a location: nothing shows that it stays
    /// in the copy folder (FR-FNB-29).
    NoLocation,
    PendingLimit,
}
#[derive(Clone, Debug)]
pub enum Decision {
    Select(String),
    Reject,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PermissionOutcome {
    Selected(String),
    Cancelled,
}
#[derive(Clone, Debug)]
pub struct PermissionReply {
    pub token: PermissionToken,
    pub outcome: PermissionOutcome,
    pub written: Result<(), hbs_rpc::Error>,
}
#[derive(Clone, Debug)]
pub struct Cancellation {
    pub notification: Result<(), hbs_rpc::Error>,
    pub permissions: Vec<PermissionReply>,
}
#[derive(Clone, Debug)]
pub enum Resolution {
    AwaitingDecision,
    Rejected {
        reason: Denial,
        reply: PermissionReply,
    },
    /// No reject_once exists: cancelling means cancelling the whole v1 turn.
    NoRejectOption {
        reason: Option<Denial>,
        cancellation: Cancellation,
    },
    TurnCancelled(PermissionReply),
}
#[derive(Clone, Debug)]
pub enum DecisionResult {
    Replied(PermissionReply),
    NoRejectOption(Cancellation),
}
#[derive(Clone, Debug)]
pub enum Event {
    Transport(hbs_rpc::Event),
    Update {
        kind: UpdateKind,
        message: Message,
    },
    ForeignSession {
        expected: Option<String>,
        received: String,
        message: Message,
    },
    InvalidMessage {
        problem: Invalid,
        message: Message,
        reply: Option<Result<(), hbs_rpc::Error>>,
    },
    Permission {
        permission: Permission,
        resolution: Resolution,
    },
    UnsupportedRequest {
        request: Message,
        written: Result<(), hbs_rpc::Error>,
    },
    UnknownNotification(Message),
    InactiveMessage(Message),
    InactivePermission {
        request: Message,
        written: Result<(), hbs_rpc::Error>,
    },
    DuplicateRequest(Message),
    RequestLimit(Message),
    PolicyError {
        error: Error,
        message: Message,
    },
}

pub(super) struct PendingPermission {
    pub id: Id,
    pub permission: Permission,
}
