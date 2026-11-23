//! Bundle D (contract 39). One enabled command pack owns a connection. Request
//! identifiers belong to JSON-RPC. A callback also names its enclosing command
//! request so a late callback cannot act on the next invocation.

use crate::Known;
use crate::device::{ArgValue, Direction, Outcome, ValueOut};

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
    pub args: Vec<(String, ArgValue)>,
    pub roles: Vec<(String, String)>,
    pub deadline_ms: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub outcome: Known<Outcome>,
    pub outputs: Vec<(String, ValueOut)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoke {
    pub parent: String,
    pub role: String,
    pub member: String,
    pub args: Vec<(String, ArgValue)>,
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
