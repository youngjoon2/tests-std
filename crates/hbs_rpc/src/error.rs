use std::{fmt, path::PathBuf};

/// Stable categories; callers never need to inspect error prose.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    RelativeExecutable,
    ScriptShim,
    NotExecutable,
    MissingExecutable,
    InvalidWorkingDirectory,
    InvalidEnvironment,
    UnsupportedTreeTermination,
    Spawn,
    OperatingSystem,
    Worker,
    Read,
    Write,
    CaptureLimit,
    LineLimit,
    UnterminatedLine,
    InvalidUtf8,
    InvalidJson,
    DuplicateKey,
    BatchUnsupported,
    InvalidVersion,
    InvalidMessage,
    InvalidResponse,
    UnknownId,
    DuplicateResponse,
    QueueFull,
    PendingLimit,
    IdExhausted,
    Closed,
    ForceForbidden,
    /// `serve_stdio` already succeeded once in this process (contract 20).
    AlreadyServing,
    /// Contract 31: a `DevicePolicy::reserve` not below `EVENT_CAPACITY`,
    /// refused before anything is launched or served.
    InvalidReserve,
    /// Stage stub of the contract-31 skeleton (unit 33a included): a
    /// `SafeOnEof` launch, `containment`, `own_stamp`, `Connection::stamp`,
    /// `end_recorded`, a device connection whose `reserve` is above zero and
    /// a send on `Lane::Kick`. The wave package S3-N1 fills these bodies and
    /// removes it (`tools/README.md`, stage-stub marker).
    NotInThisStage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    pub kind: ErrorKind,
    pub operation: String,
    pub detail: String,
    pub path: Option<PathBuf>,
    /// First 512 original bytes, including invalid UTF-8. Not automatically logged.
    pub excerpt: Vec<u8>,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, operation: &str, detail: impl ToString) -> Self {
        Self {
            kind,
            operation: operation.into(),
            detail: detail.to_string(),
            path: None,
            excerpt: Vec::new(),
        }
    }
    /// The contract-31 stage stub of `operation`: `what` is not in this stage.
    pub(crate) fn not_in_this_stage(operation: &str, what: &str) -> Self {
        Self::new(
            ErrorKind::NotInThisStage,
            operation,
            format!("contract 31 skeleton: {what} is not in this stage"),
        )
    }
    pub(crate) fn bytes(mut self, bytes: &[u8]) -> Self {
        self.excerpt
            .extend_from_slice(&bytes[..bytes.len().min(512)]);
        self
    }
    pub(crate) fn path(mut self, path: &std::path::Path) -> Self {
        self.path = Some(path.to_owned());
        self
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {:?}: {}", self.operation, self.kind, self.detail)?;
        if let Some(path) = &self.path {
            write!(f, " ({})", path.display())?;
        }
        if !self.excerpt.is_empty() {
            write!(f, " [excerpt: {}]", String::from_utf8_lossy(&self.excerpt))?;
        }
        Ok(())
    }
}
impl std::error::Error for Error {}
