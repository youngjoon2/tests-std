//! Served side of contract 20: an adapter or simulator answers its parent's
//! requests on its own stdin and stdout. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)"; sending
//! notifications (contract 29a) is in its section "묶음 B의 추가 (계약 29a)".
use crate::{
    DevicePolicy, EndReason, Error, ErrorKind, Events, Id, Lane, Outcome, RawValue, Receipt,
    TerminationSignal, platform, queue,
    rpc::{Core, Writer, response_message, worker},
};
use std::sync::{
    Arc, Weak,
    atomic::{AtomicBool, Ordering},
};

/// Set once a call takes this process's stdio for a server: the process has
/// one stdin and one stdout. Cleared only by a call that failed before its
/// stdin reader started, so that a later call may try again.
static SERVING: AtomicBool = AtomicBool::new(false);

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
    if SERVING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err(Error::new(
            ErrorKind::AlreadyServing,
            "serve_stdio",
            "this process already serves its stdin and stdout",
        ));
    }
    start(policy).map_err(|Refused { error, consumed }| {
        // Only a call that took nothing leaves stdio to a later call. Once
        // the reader runs, stdin is consumed even though this call failed.
        if !consumed {
            SERVING.store(false, Ordering::SeqCst);
        }
        error
    })
}

/// A failed start, and whether it already took this process's stdin.
struct Refused {
    error: Error,
    consumed: bool,
}

fn start(policy: DevicePolicy) -> Result<(Server, Events), Refused> {
    let refused = |error| Refused {
        error,
        consumed: false,
    };
    platform::check_served_stdio().map_err(refused)?;
    let (events, receive) = queue::channel();
    let writer = Arc::new(Writer::new("stdout"));
    // No writer in the core: the end of the input (EOF, a read fault, a full
    // receive queue) leaves the output open for the answers still to come.
    let core = Arc::new(Core::new(events, Weak::new(), Some(policy)));
    {
        let core = core.clone();
        worker("rpc-serve-stdin", move || {
            // Ends the event stream after the last read, also when the
            // reader unwinds (a panicking classify function, for example).
            struct Finish(Arc<Core>);
            impl Drop for Finish {
                fn drop(&mut self) {
                    self.0.end(EndReason::Fault(Error::new(
                        ErrorKind::Worker,
                        "serve stdin",
                        "the stdin reader stopped before the input ended",
                    )));
                    self.0.finish();
                }
            }
            let finish = Finish(core.clone());
            core.read(std::io::stdin().lock(), "stdin", EndReason::InputClosed);
            drop(finish);
        })
        .map_err(refused)?;
    }
    {
        let core = core.clone();
        let writer = writer.clone();
        worker("rpc-serve-stdout", move || {
            writer.run(platform::ServedOutput, &core)
        })
        .map_err(|error| Refused {
            error,
            consumed: true,
        })?;
    }
    Ok((Server { core, writer }, Events(receive)))
}

impl Server {
    /// Answer the parent's request `id`, in call order. Works after
    /// `EndReason::InputClosed` until the output is closed.
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        self.writer
            .push(response_message(id, outcome)?, Lane::Normal)
    }
    /// Send one notification to the parent (contract 29a), through the same
    /// send queue as `respond` and in call order with it. Refused with
    /// `Closed` after the output is closed.
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error> {
        let _ = (method, params);
        Err(Error::new(
            ErrorKind::NotInThisStage,
            "notify",
            "contract 29a skeleton: notifications from the served side are not in this stage",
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
impl Drop for Server {
    /// Nobody can answer any more: as `close_output`, the accepted answers
    /// are written and the output is closed. The input keeps being read to
    /// its end for the events still held by the caller.
    fn drop(&mut self) {
        self.writer.close(false);
    }
}
