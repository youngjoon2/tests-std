//! Served side of contract 20: an adapter or simulator answers its parent's
//! requests on its own stdin and stdout. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)".
use crate::{
    DevicePolicy, EndReason, Error, ErrorKind, Events, Id, Outcome, Receipt, TerminationSignal,
    rpc::{Core, Writer},
};
use std::sync::Arc;

/// This process's stdio as the served end of one connection. Not `Clone`.
/// Two host threads: the stdin reader, which sees EOF independently of the
/// caller's work, and the stdout writer.
pub struct Server {
    core: Arc<Core>,
    writer: Arc<Writer>,
}

/// Serve this process's stdin and stdout. Succeeds once per process; every
/// later call is `AlreadyServing`.
pub fn serve_stdio(policy: DevicePolicy) -> Result<(Server, Events), Error> {
    let _ = policy;
    Err(Error::new(
        ErrorKind::NotInThisStage,
        "serve_stdio",
        "contract 20 skeleton: the served side is not in this stage",
    ))
}

impl Server {
    /// Answer the parent's request `id`, in call order. Works after
    /// `EndReason::InputClosed` until the output is closed.
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        let _ = (id, outcome);
        Err(Error::new(
            ErrorKind::NotInThisStage,
            "respond",
            "contract 20 skeleton: the served side is not in this stage",
        ))
    }
    /// Write the responses already accepted, then close the output. Later
    /// `respond` calls are refused with `Closed`.
    pub fn close_output(&self) {
        self.writer.close(false);
    }
    /// The first end reason, as `Connection::end_reason`.
    pub fn end_reason(&self) -> Option<EndReason> {
        self.core.end_reason()
    }
    /// The first end reason as an independent signal, as
    /// `Connection::termination`. EOF of stdin is published by the reader.
    pub fn termination(&self) -> TerminationSignal {
        self.core.termination()
    }
}
