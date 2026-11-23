//! Values crossing the model/client boundary. Engine-authored messages remain untouched.

use crate::{Finished, NotStarted, Progress, Started};
use hbs_wire::{WireError, control::ErrorObject};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolFault {
    Version { expected: u32, received: u32 },
    Body { error: WireError, raw: String },
    UnknownMembers { fields: Vec<String>, raw: String },
    Unexpected { raw: String },
}

/// Why control ended; this is not a claim that the engine process or its devices stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineEnd {
    Unknown,
    Remote(ErrorObject),
    Transport(hbs_rpc::EndReason),
    Protocol(ProtocolFault),
}

impl EngineEnd {
    pub(crate) fn transport_end(reason: Option<hbs_rpc::EndReason>) -> Self {
        reason.map_or(Self::Unknown, Self::Transport)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartOutcome {
    /// A run folder exists. Its result must be read from its record after Finished.
    Started(Started),
    /// Nothing was written; reason data and the engine's text are separate.
    NotStarted(NotStarted),
    /// The start may have taken effect. There is no safe automatic retry.
    OutcomeUnknown { reason: EngineEnd },
}

/// No Display: views choose fixed UX state words and show the retained cause/data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientError {
    Launch(hbs_rpc::Error),
    Transport(hbs_rpc::Error),
    Protocol(ProtocolFault),
    Remote(ErrorObject),
    Ended(EngineEnd),
    NotReady,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientEvent {
    Progress(Progress),
    Finished(Finished),
    Ended(EngineEnd),
    /// Diagnostics are raw bytes, not an invented protocol message or UTF-8 replacement.
    Stderr(Vec<u8>),
    StderrDropped(hbs_rpc::StderrLoss),
}

#[cfg(test)]
mod end_reason {
    use super::*;
    #[test]
    fn an_exhausted_event_stream_preserves_only_an_observed_transport_cause() {
        assert_eq!(EngineEnd::transport_end(None), EngineEnd::Unknown);
        assert_eq!(
            EngineEnd::transport_end(Some(hbs_rpc::EndReason::OwnerDropped)),
            EngineEnd::Transport(hbs_rpc::EndReason::OwnerDropped)
        );
    }
}
