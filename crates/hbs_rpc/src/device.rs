//! Device-side additions of contract 20: send lanes, receive classes and the
//! launching entry for adapters and simulators. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)"; the `Flow`
//! lane of contract 29a is in its section "묶음 B의 추가 (계약 29a)".
use crate::{Connection, Error, Events, Exit, LaunchSpec, Message, rpc, task};

/// Send lane of an outgoing frame. The order of the variants is the send
/// order: the writer takes `Urgent`, then `Flow`, then `Normal`; a frame
/// being written is never cut. Contract-10 sends are `Normal`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lane {
    Urgent,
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
}

/// The caller's classification table. This crate knows no method name: it
/// asks `classify` for every received message that becomes `Event::Message`.
#[derive(Clone, Copy)]
pub struct DevicePolicy {
    pub classify: fn(&Message) -> Intake,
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
    /// The child exited and the IO workers ended; the value `wait` gives.
    Exited(Exit),
    /// The limit passed first. Nothing was changed: no kill, no close.
    StillRunning,
    /// The error `wait` gives.
    Failed(Error),
}

/// Launch a device adapter or simulator: the rules of `connect` plus the
/// lanes and the receive classes of `policy`.
pub async fn connect_device(
    spec: LaunchSpec,
    policy: DevicePolicy,
) -> Result<(Connection, Events), Error> {
    task::background("rpc-connect", move || rpc::start(spec, Some(policy))).await
}
