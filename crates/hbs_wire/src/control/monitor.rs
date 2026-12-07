//! Explicit manual requests and event-driven monitor samples.
use super::EvidenceValue;
use crate::{Known, device::ArgValue};
pub use hbs_schema::{ClockName, Nanos};
use hbs_schema::{Origin, Source, TimeInterval};
spelling_table!(ManualKind,2,{Read=>"read",Invoke=>"invoke"});
impl ManualKind {
    /// Convert a control-side operation into its member in the engine and record model.
    pub fn member(self, name: hbs_schema::Name) -> hbs_record::ManualMember {
        match self {
            Self::Read => hbs_record::ManualMember::Read(name),
            Self::Invoke => hbs_record::ManualMember::Verb(name),
        }
    }
}
spelling_table!(ManualCompletion,7,{
    Done=>"done",GuardRefused=>"refused",DeviceRejected=>"device_rejected",AdapterRejected=>"adapter_rejected",Failed=>"failed",Unknown=>"unknown",NotSent=>"not_sent"
});
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualLimit {
    pub kind: String,
    pub max: ArgValue,
    pub min: Option<ArgValue>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualTarget {
    Role(String),
    /// This endpoint must have been opened for the session with the
    /// specified limits and admitted to the protection and safe-plan checks.
    Endpoint {
        device: String,
        endpoint: String,
        channel: String,
        limits: Vec<ManualLimit>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualBinding {
    pub role: String,
    pub type_id: String,
    pub safe_position: Option<String>,
    pub target: ManualTarget,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualAt {
    Idle { output_parent: String },
    Halted { run: String, token: u64 },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualRequest {
    pub session: u64,
    pub revision: u64,
    pub at: ManualAt,
    pub target: ManualTarget,
    pub kind: Known<ManualKind>,
    pub member: String,
    pub args: Vec<(String, ArgValue)>,
    /// UXR-C4: `Some(true)` asks a read's answer for the values it read
    /// ([`ManualResult::readings`]). A verb's request carries none.
    pub values: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualResult {
    pub session: u64,
    pub directory: String,
    pub number: u64,
    pub outcome: Known<ManualCompletion>,
    pub detail: Option<hbs_schema::Detail>,
    /// UXR-C4: what the read the request asked the values of read, each field as the record's
    /// `read` event of this request holds it. Only on a `done` answer; `None` when the request
    /// did not ask.
    pub readings: Option<Vec<MonitorReading>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorReading {
    pub role: String,
    pub reading: String,
    pub field: String,
    pub value: Option<EvidenceValue>,
    pub origin: Known<Origin>,
    pub source: Known<Source>,
    pub clock: Known<ClockName>,
    pub interval: Option<TimeInterval>,
}
impl MonitorReading {
    /// Time since the latest possible observation on the same clock.
    pub fn age(&self, clock: ClockName, now: Nanos) -> Option<Nanos> {
        (self.clock == Known::Known(clock)).then_some(())?;
        now.0.checked_sub(self.interval?.latest.0).map(Nanos)
    }
}
spelling_table!(MonitorIssueKind,4,{ReadUnavailable=>"read_unavailable",UnknownStream=>"unknown_stream",StreamOrder=>"stream_order",RawItem=>"raw_item"});
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorIssue {
    pub kind: Known<MonitorIssueKind>,
    pub role: Option<String>,
    pub reading: Option<String>,
    pub stream: Option<String>,
    pub sequence: Option<u64>,
    pub previous: Option<u64>,
    pub detail: Option<hbs_schema::Detail>,
}
/// Whose evidence a monitor batch projects (FX-SIMMON): a bench connection by its generation
/// (`bench.monitor`, member `session`) or a simulation run by its id (`run.monitor`, member
/// `run`). The two are different sessions: their batches never join one strip.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MonitorSession {
    Bench(u64),
    Run(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorUpdate {
    pub session: MonitorSession,
    pub sequence: u64,
    pub at: Nanos,
    pub clock: Known<ClockName>,
    pub readings: Vec<MonitorReading>,
    pub device: Option<String>,
    pub console: Vec<String>,
    pub issues: Vec<MonitorIssue>,
    pub lost: u64,
}
pub const MONITOR_BATCH_MAX: usize = 128;

/// The consumer's credit of one batch: `bench.monitor_credit` for a bench connection's,
/// `run.monitor_credit` for a simulation run's (FX-SIMMON), with the batch's own session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorCredit {
    pub session: MonitorSession,
    pub sequence: u64,
}
