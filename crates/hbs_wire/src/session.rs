//! Protocol bundle E (contract change P3-C2, ADR 0061; `hbs_wire.md`, "P3-C2"): the bodies of a
//! session's start, update, read and stop, the adapter's session event, the members bundle E adds
//! to bodies of earlier bundles (a safe plan's session entry and its answer, an aggregate's basis,
//! the place and the report of a call's artifacts), and a simulation's form of a secret argument.
//!
//! The codec (`Body`) of these bodies and members is `bodies::session`, the methods are
//! [`Method`](crate::device::Method)'s. The protocol major stays 1 ([`PROTOCOL`](crate::PROTOCOL)):
//! a body that uses no member of bundle E is written byte for byte as before. No adapter,
//! simulator host or engine runs a session yet: each refuses what it receives of the bundle.

use hbs_catalog::session::SessionState;
pub use hbs_record::version7::SecretMarker;
use hbs_schema::{ClockName, TimeInterval};

use crate::Known;
use crate::device::{ArgValue, Outcome, SafeReason, ValueOut};

/// The method names of bundle E, in the order of its table. Each is a request from the host to
/// the adapter but [`SESSION_EVENT`], a notification from the adapter.
pub const SESSION_START: &str = "device.session_start";
pub const SESSION_UPDATE: &str = "device.session_update";
pub const SESSION_READ: &str = "device.session_read";
pub const SESSION_STOP: &str = "device.session_stop";
pub const SESSION_EVENT: &str = "device.session_event";

/// Every method of bundle E, in the order of its table.
pub const METHODS: [&str; 5] = [
    SESSION_START,
    SESSION_UPDATE,
    SESSION_READ,
    SESSION_STOP,
    SESSION_EVENT,
];

/// The longest `session_id`, in bytes. The host names a session before its start, `r<n>` (the
/// engine's session serial, counted over the engine's whole session with the bench, so one name
/// names one session for the life of an adapter connection); the adapter holds it as opaque text
/// and never makes one up.
pub const SESSION_ID_MAX: usize = 64;

/// One argument of a call: its value, or, in a simulation run only, the marker that stands in the
/// place of a `secret` argument's value (`{"secret":"<name>"}` for a stored secret,
/// `{"sensitive":"<role>.<reading>"}` for a name bound to a sensitive reading; ADR 0062 decision
/// 8: a simulation never reads the store). A bench adapter and a bench run's code command always
/// get the value; no value of a `secret` argument goes to the simulator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgSlot {
    Value(ArgValue),
    Marker(SecretMarker),
}

impl ArgSlot {
    /// The value; `None` for a marker, which holds none.
    pub fn value(&self) -> Option<&ArgValue> {
        match self {
            ArgSlot::Value(value) => Some(value),
            ArgSlot::Marker(_) => None,
        }
    }
}

impl From<ArgValue> for ArgSlot {
    fn from(value: ArgValue) -> ArgSlot {
        ArgSlot::Value(value)
    }
}

/// `device.session_start` params: start the declared session `session` of the endpoint as
/// `session_id`, a name the host gave it before it stored the safe plan that stops it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionStart {
    pub device: String,
    pub endpoint: String,
    /// The call serial (`c<n>`): `device.cancel` names it.
    pub call: String,
    /// The session's declared name.
    pub session: String,
    pub session_id: String,
    pub channel: Option<String>,
    /// In the order the line wrote them, then the declared defaults the plan added.
    pub args: Vec<(String, ArgSlot)>,
    pub deadline_ms: u64,
    /// The absolute folder the adapter may write the session's declared artifacts into. Present
    /// exactly when the session declares artifacts and the connection is a bench adapter's (never
    /// the simulator's: a twin makes no artifact). Last, as on `device.invoke` and `command.run`.
    pub artifact_dir: Option<String>,
}

/// `device.session_update` params: the declared update arguments that change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionUpdate {
    pub device: String,
    pub call: String,
    pub session_id: String,
    pub args: Vec<(String, ArgSlot)>,
    pub deadline_ms: u64,
}

/// `device.session_read` params: the state and the declared fields of a session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRead {
    pub device: String,
    pub call: String,
    pub session_id: String,
    pub deadline_ms: u64,
}

/// `device.session_stop` params.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionStop {
    pub device: String,
    pub call: String,
    pub session_id: String,
    pub deadline_ms: u64,
}

/// The result of a start, an update, a read or a stop: how the device took the call (the outcome
/// of `device.invoke`: `done`, or the device's own `rejected` or `failed`), the session's state as
/// the adapter knows it after the call, the fields it gave (a read gives the declared fields it
/// knows), and on a stop the artifacts the session wrote. The host's table of what each answer
/// becomes is `hbs_cli.md`, "P3-C2".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionReply {
    pub outcome: Known<Outcome>,
    pub state: Known<SessionState>,
    /// Absent when the reply gives no field.
    pub values: Option<Vec<(String, ValueOut)>>,
    /// Only on a stop's reply, and only for names the session declares.
    pub artifacts: Option<Vec<ArtifactReport>>,
}

/// `device.session_event` params (adapter to host, a lossless notification): a session's state
/// changed by itself (it finished, failed, or the adapter no longer knows it). The answer to a
/// request says a change the request made; no event repeats it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEvent {
    pub device: String,
    pub session_id: String,
    /// 1 for a session's first event, then one more for each event of that session.
    pub seq: u64,
    pub state: Known<SessionState>,
    /// When the adapter saw the change, on its clock.
    pub t: TimeInterval,
    pub clock: Known<ClockName>,
    pub detail: Option<String>,
}

/// One file a call reports it wrote into its `artifact_dir`: the declared name, the size in bytes
/// and the 64 lowercase hex digits of its SHA-256 (no `sha256:`). The host measures the file
/// again and records both when they differ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactReport {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The member `basis` of a `device.invoke` result that answers an aggregate reading, after
/// `values`: the items counted, the items lost and the span covered (`span` `[from, to]` in ns)
/// on the adapter's `clock`. A result for an aggregate reading without it is not understood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Basis {
    pub samples: u64,
    pub lost: u64,
    pub from_ns: u64,
    pub to_ns: u64,
    pub clock: Known<ClockName>,
}

/// One entry of the member `sessions` of a `device.safe` result: the answer to a safe plan entry
/// that names a session, in the plan's order. `commanded` says the adapter carried out the stop;
/// `state` is what it knows after (an id this adapter process never started is `unknown`, not
/// stopped); `reason` is there exactly when a stop it tried did not end done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeSession {
    pub session_id: String,
    pub commanded: bool,
    pub state: Known<SessionState>,
    pub reason: Option<SafeReason>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The method names are the contract's, distinct, the last five of the device methods in
    /// their order, and no command method. Catches a name typed otherwise than `hbs_wire.md`
    /// ("P3-C2") and a method left out of the device table or out of its place.
    #[test]
    fn the_method_names_of_bundle_e_are_the_contracts() {
        assert_eq!(
            METHODS,
            [
                "device.session_start",
                "device.session_update",
                "device.session_read",
                "device.session_stop",
                "device.session_event"
            ]
        );
        for (at, name) in METHODS.iter().enumerate() {
            assert!(!METHODS[..at].contains(name), "{name}");
            assert_eq!(crate::command::Method::parse(name), None, "{name}");
        }
        let device = &crate::device::Method::ALL[19..];
        assert_eq!(
            device.iter().map(|m| m.as_str()).collect::<Vec<_>>(),
            METHODS
        );
    }
}
