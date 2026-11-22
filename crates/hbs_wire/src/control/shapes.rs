//! Typed control bodies. New codecs are the explicit S3-N4w boundary.

use super::{ErrorKind, FrameKind, RefusalKind, Target};
use crate::device::{Body, PeerInfo};
use crate::{Known, RawJson, Received, WireError};
use hbs_schema::StepRef;
use serde_json::value::RawValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialize {
    pub protocol: u32,
    pub client: PeerInfo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Initialized {
    pub protocol: u32,
    pub engine: PeerInfo,
    pub targets: Vec<Known<Target>>,
}

/// One saved input; content is read and checked by the engine, never sent by the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputFile {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub tests: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub tests: Vec<InputFile>,
    /// Selected leaf profile first, followed by its parents in extends order.
    pub profile_chain: Vec<InputFile>,
    pub input_sha256: String,
    pub target: Known<Target>,
    pub selection: Selection,
    pub output_parent: String,
}

/// A folder exists. This says nothing about preflight, execution or the result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub target: Known<Target>,
    pub run: String,
    pub directory: String,
    pub started_utc: String,
}

/// Data for logic, separate from the engine's human-readable text. `None` in a digest
/// mismatch names the combined input digest, not a missing file name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalData {
    DigestMismatch {
        path: Option<String>,
        expected: String,
        actual: String,
    },
    Usage {
        detail: String,
    },
    Load {
        path: Option<String>,
        detail: String,
    },
    Busy {
        run: String,
    },
    Unrecognized {
        kind: String,
        data: RawJson,
    },
}

impl RefusalData {
    pub fn kind(&self) -> Known<RefusalKind> {
        match self {
            Self::DigestMismatch { .. } => Known::Known(RefusalKind::DigestMismatch),
            Self::Usage { .. } => Known::Known(RefusalKind::Usage),
            Self::Load { .. } => Known::Known(RefusalKind::Load),
            Self::Busy { .. } => Known::Known(RefusalKind::Busy),
            Self::Unrecognized { kind, .. } => Known::Unrecognized(kind.clone()),
        }
    }
}

/// No run folder or input copy has been written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotStarted {
    pub target: Known<Target>,
    pub reason: RefusalData,
    /// Engine-authored Korean text; consumers do not branch on this string.
    pub message: String,
}

/// A lost reply after transmission is a client-side outcome, never an invented reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartReply {
    Started(Started),
    NotStarted(NotStarted),
    Unrecognized { status: String, body: RawJson },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub run: String,
}

/// The fixed result `{status: "requested"}` acknowledges receipt, not completion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopRequested {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heartbeat {}

/// Current stack, outermost first. Iteration is the enclosing repeat/foreach path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: Known<FrameKind>,
    pub title: String,
    pub step: StepRef,
    pub iteration: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub target: Known<Target>,
    pub run: String,
    pub frames: Vec<Frame>,
}

/// Returns exactly one credit when the client takes one progress notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credit {
    pub run: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub target: Known<Target>,
    pub run: String,
    pub exit_code: u8,
    pub complete: bool,
    pub directory: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shutdown {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownAccepted {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorData {
    pub kind: Known<ErrorKind>,
    pub detail: Option<String>,
}

/// The device error envelope shape, with the independent control kind/code table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorObject {
    pub code: i64,
    pub message: String,
    pub data: ErrorData,
}

macro_rules! pending_bodies {
    ($($body:ty),+ $(,)?) => {$ (
        impl Body for $body {
            fn encode(&self) -> Result<Box<RawValue>, WireError> {
                Err(WireError::NotInThisStage)
            }

            fn decode(_raw: &RawValue) -> Result<Received<Self>, WireError> {
                Err(WireError::NotInThisStage)
            }
        }
    )+};
}

pending_bodies!(
    Initialize,
    Initialized,
    Start,
    StartReply,
    Stop,
    StopRequested,
    Heartbeat,
    Progress,
    Credit,
    Finished,
    Shutdown,
    ShutdownAccepted,
    ErrorObject,
);
