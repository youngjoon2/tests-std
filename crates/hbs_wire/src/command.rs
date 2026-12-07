//! Bundle D (contract 39). One enabled command pack owns a connection. Request
//! identifiers belong to JSON-RPC. A callback also names its enclosing command
//! request so a late callback cannot act on the next invocation.

use crate::device::{ArgValue, Direction, Outcome, ValueKind, ValueOut};
use crate::session::{ArgSlot, ArtifactReport};
use crate::{Known, RawJson};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Run,
    Invoke,
    Wait,
    Record,
}
impl Method {
    pub const ALL: [Self; 4] = [Self::Run, Self::Invoke, Self::Wait, Self::Record];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Run => "command.run",
            Self::Invoke => "host.invoke",
            Self::Wait => "host.wait",
            Self::Record => "host.record",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.as_str() == text)
    }
    pub fn direction(self) -> Direction {
        match self {
            Self::Run => Direction::HostToAdapter,
            Self::Invoke | Self::Wait | Self::Record => Direction::AdapterToHost,
        }
    }
}

/// The roles map the command's formal names to selected test roles. Neither
/// side of the map is a device handle or an equipment address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub command: String,
    /// Each a value or, in a simulation run only, the marker of a secret (bundle E).
    pub args: Vec<(String, ArgSlot)>,
    pub roles: Vec<(String, String)>,
    pub deadline_ms: u64,
    /// Bundle E: the absolute folder of the command's declared artifacts.
    pub artifact_dir: Option<String>,
}
/// The result of `command.run`: `outcome, outputs, detail?, artifacts?` (contract change P2-C,
/// package CALC-N1; bundle E). An output with a device origin carries its time; a computed one does not.
/// `detail` is the pack's word for why an outcome that is not `done` came (a `calc` failure's
/// reason); a `done` result has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub outcome: Known<Outcome>,
    pub outputs: Vec<(String, CommandOutput)>,
    pub detail: Option<String>,
    /// Bundle E: the artifacts the command says it wrote into its `artifact_dir`.
    pub artifacts: Option<Vec<ArtifactReport>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoke {
    pub parent: String,
    pub role: String,
    pub member: String,
    pub args: Vec<(String, ArgSlot)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wait {
    pub parent: String,
    pub duration_ns: u64,
}
/// A pack's annotation. It does not constitute a measured device reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub parent: String,
    pub label: String,
    pub value: ArgValue,
}

/// The `detail` of the error answer to a callback of a computed command (contract change P2-C,
/// ADR 0059; `hbs_wire.md`, "P2-C"): such a command reaches no device, so the host refuses its
/// `host.invoke`, `host.wait` and `host.record` with the kind `rejected` and this detail.
pub const CALLBACK_REFUSED_COMPUTED: &str = "computed_command";

/// An output of a computed command (`origin` `computed`, P2-C): the value's spelling of section
/// 4.1 (`unit` for a quantity, `as` for an integer, a text or a truth value, neither for a word)
/// and no time and clock. A computed value has no device time; its time is the moment the
/// engine took the result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedValue {
    pub value: RawJson,
    pub unit: Option<String>,
    pub kind: Option<Known<ValueKind>>,
}

/// One output of a `command.run` result as P2-C widens it: an output with a device origin and
/// its time ([`ValueOut`], as before), or a computed one ([`ComputedValue`]). The codec takes
/// an output whose `origin` is `computed` for a computed one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandOutput {
    Observed(ValueOut),
    Computed(ComputedValue),
}
