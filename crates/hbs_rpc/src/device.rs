//! Device-side additions of contract 20: send lanes, receive classes and the
//! launching entry for adapters and simulators. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)"; the `Flow`
//! lane of contract 29a is in its section "묶음 B의 추가 (계약 29a)"; the
//! `Kick` lane (unit 33a) and the receive `reserve` of contract 31 are in its
//! section "SafeOnEof와 장비 연결의 넓힘 (계약 31과 단위 33a)".
use crate::{
    Connection, EVENT_CAPACITY, Error, ErrorKind, Events, Exit, LaunchSpec, Message, rpc, task,
};

/// Send lane of an outgoing frame. The order of the variants is the send
/// order: the writer takes `Urgent`, then `Kick`, then `Flow`, then
/// `Normal`; a frame being written is never cut. Contract-10 sends are
/// `Normal`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lane {
    Urgent,
    /// Unit 33a of contract 33: instrument watchdog kicks with their own
    /// `KICK_SEND_SLOTS` outside the send queue, written after the urgent
    /// frames and before every flow and normal frame. A request on this lane
    /// counts against `MAX_PENDING_REQUESTS`.
    Kick,
    /// Contract 29a: flow-control frames (stream credit) with their own
    /// `FLOW_SEND_SLOTS` outside the send queue, so that they do not wait
    /// behind queued normal frames. A request on this lane counts against
    /// `MAX_PENDING_REQUESTS`.
    Flow,
    Normal,
}

/// Receive class of one incoming message on a device connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intake {
    /// May use the one reserved event slot beyond `EVENT_CAPACITY`.
    Urgent,
    /// Contract-10 rule: overflow ends the connection.
    Normal,
    /// Dropped and counted when the receive queue has no headroom left.
    Lossy,
    /// Contract P3-C2A: up to `places` (at most `BUDGET_MAX`) such messages are queued outside
    /// the receive slots, however full those are; one more is received as `Normal`. The caller
    /// bounds how many its peer may have on their way.
    Budgeted { places: usize },
}

/// The most places of [`Intake::Budgeted`].
pub const BUDGET_MAX: usize = 64;

/// The caller's classification table. This crate knows no method name: it
/// asks `classify` for every received message that becomes `Event::Message`.
#[derive(Clone, Copy)]
pub struct DevicePolicy {
    pub classify: fn(&Message) -> Intake,
    /// Contract 31 (B8): the last receive slots that lossy items and stderr
    /// chunks never take, kept for the normal and urgent events. Zero is the
    /// rule of contract 20. It must be below `EVENT_CAPACITY`.
    pub reserve: usize,
}
impl DevicePolicy {
    /// Refuse this policy before anything is launched or served (`operation`
    /// names the entry): a `reserve` not below `EVENT_CAPACITY` for good
    /// (`InvalidReserve`).
    pub(crate) fn admit(&self, operation: &str) -> Result<(), Error> {
        if self.reserve >= EVENT_CAPACITY {
            return Err(Error::new(
                ErrorKind::InvalidReserve,
                operation,
                format!(
                    "reserve {} is not below the {EVENT_CAPACITY} receive slots",
                    self.reserve
                ),
            ));
        }
        Ok(())
    }
}

/// Items a device connection dropped instead of delivering. With
/// `overflowed`, a count reached `u64::MAX` and is a lower bound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DropCount {
    /// `Lossy` messages.
    pub messages: u64,
    /// Faults for lines that are not protocol messages.
    pub faults: u64,
    pub overflowed: bool,
}
impl DropCount {
    /// Count one dropped item. A count that would pass `u64::MAX` stays there
    /// and marks the value as a lower bound; the mark is never cleared.
    pub(crate) fn count(&mut self, fault: bool) {
        let count = if fault {
            &mut self.faults
        } else {
            &mut self.messages
        };
        match count.checked_add(1) {
            Some(next) => *count = next,
            None => self.overflowed = true,
        }
    }
    /// Nothing to report.
    pub(crate) fn is_empty(&self) -> bool {
        self.messages == 0 && self.faults == 0 && !self.overflowed
    }
}

/// Result of `Connection::reap_within`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reaped {
    /// The child exited, its job's other members ended and the IO workers
    /// ended; the value `wait` gives.
    Exited(Exit),
    /// The child itself exited, and the rest `wait` waits for is not
    /// confirmed: other members of its job may run and hold what they opened,
    /// and its pipes may not be read to their end. `failure` is the error
    /// `wait` gives; None when the limit passed first.
    Unsettled { exit: Exit, failure: Option<Error> },
    /// The limit passed and the child was not seen to exit. Nothing was
    /// changed: no kill, no close.
    StillRunning,
    /// The error `wait` gives, when the child was not seen to exit.
    Failed(Error),
}

/// Launch a device adapter or simulator: the rules of `connect` plus the
/// lanes and the receive classes of `policy`. The policy is refused before
/// the launch (`DevicePolicy::admit`).
pub async fn connect_device(
    spec: LaunchSpec,
    policy: DevicePolicy,
) -> Result<(Connection, Events), Error> {
    policy.admit("connect_device")?;
    task::background("rpc-connect", move || rpc::start(spec, Some(policy), None)).await
}

/// Captures the child's separate stderr pipe to EOF for a finite conformance run.
/// Drains the pipe on overflow and returns CaptureLimit with a bounded raw excerpt.
/// Normal device connections retain their streamed stderr and explicit drop counts.
pub type StderrCapture = futures::future::BoxFuture<'static, Result<Vec<u8>, Error>>;
pub async fn connect_device_capturing_stderr(
    spec: LaunchSpec,
    policy: DevicePolicy,
) -> Result<(Connection, Events, StderrCapture), Error> {
    policy.admit("connect_device_capturing_stderr")?;
    let (tx, rx) = futures::channel::oneshot::channel();
    let (connection, events) = task::background("rpc-connect", move || {
        rpc::start(spec, Some(policy), Some(tx))
    })
    .await?;
    let captured = Box::pin(async move {
        rx.await.map_err(|_| {
            Error::new(
                ErrorKind::Worker,
                "stderr capture",
                "worker ended before reporting",
            )
        })?
    });
    Ok((connection, events, captured))
}
