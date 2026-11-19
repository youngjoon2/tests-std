//! Device-side additions of contract 20: send lanes, receive classes and the
//! launching entry for adapters and simulators. The rules are in
//! `docs/interfaces/hbs_rpc.md`, section "장비용 추가 (계약 20)".
use crate::{Connection, Error, ErrorKind, Events, Exit, LaunchSpec, Message};

/// Send lane of an outgoing request. The order of the variants is the send
/// order: the writer takes `Urgent` first. Contract-10 sends are `Normal`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lane {
    Urgent,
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
    let _ = (spec, policy);
    Err(Error::new(
        ErrorKind::NotInThisStage,
        "connect_device",
        "contract 20 skeleton: device connections are not in this stage",
    ))
}
