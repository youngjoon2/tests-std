//! Bench session requests and host observations (contract 37). All evidence belongs to
//! the host that reported it. Missing readbacks and unrecognized states are preserved.

use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, InputFile};
use crate::Known;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchFiles {
    pub bench: InputFile,
    pub profile_chain: Vec<InputFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchConnection {
    pub session: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchApproval {
    pub session: u64,
    pub fingerprint: String,
    pub unreadable_protection: Vec<String>,
    pub unverified_safety: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchPermitRequest {
    pub approval: BenchApproval,
    pub expires_utc: i64,
    /// Only an explicit true authorizes the recorded watchdog exception.
    pub without_watchdog: Option<bool>,
    /// If supplied, the host must verify this against its selected test bundle.
    pub test_bundle: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchEvidence {
    pub label: String,
    pub requested: Option<String>,
    pub observed: Option<String>,
    pub origin: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchDevice {
    pub device: String,
    pub connection: String,
    pub state: Known<DevicePhase>,
    pub identity: Known<DeviceIdentity>,
    /// Independent exception requirements of the engine's current arming preview.
    /// Absent before a plan is prepared or in earlier observations.
    pub unreadable_protection: Option<bool>,
    pub unverified_safety: Option<bool>,
    pub evidence: Vec<BenchEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchChannel {
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub role: Option<String>,
    pub outcome: Option<Known<ChannelOutcome>>,
    pub detail: Option<String>,
}

/// A sample and deadline in the same session-relative monotonic bench clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchIdleTime {
    pub observed_ns: u64,
    pub deadline_ns: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchObservation {
    pub session: u64,
    /// Strictly increasing within an engine-owned connection. Older request replies
    /// without a revision can be read, but cannot replace a newer observation.
    pub revision: Option<u64>,
    pub idle_time: Option<BenchIdleTime>,
    /// Confirmed closure of this engine-owned session, independent of the safety request.
    pub closed: bool,
    pub state: Known<BenchPhase>,
    pub fingerprint: Option<String>,
    pub devices: Vec<BenchDevice>,
    pub channels: Vec<BenchChannel>,
    pub permit: Option<String>,
    pub evidence: Vec<BenchEvidence>,
    pub detail: Option<String>,
}

impl BenchObservation {
    /// Project recorded engine state into the control vocabulary. Only matching devices
    /// and channels are updated. This neither issues a command nor verifies a readback.
    pub fn apply_recorded_state(&mut self, body: &hbs_record::EventBody) -> bool {
        use hbs_record::{ArmState, EndState, EventBody};
        fn outcome_detail(detail: &hbs_schema::Detail) -> String {
            match &detail.text {
                Some(text) => format!("{} · {text}", detail.kind),
                None => detail.kind.clone(),
            }
        }
        match body {
            EventBody::Arm(a) => {
                if self.state != Known::Known(BenchPhase::MakingSafe) {
                    match a.state {
                        ArmState::Armed => self.state = Known::Known(BenchPhase::Armed),
                        ArmState::Refused | ArmState::Disarmed => {
                            self.state = Known::Known(BenchPhase::Disarmed)
                        }
                        ArmState::Kept => {}
                    }
                }
                self.detail = a.reason.as_ref().map(outcome_detail);
            }
            EventBody::EndState(end) => {
                if let Some(c) = self.channels.iter_mut().find(|c| {
                    c.role.as_deref() == Some(end.role.as_str()) && c.channel == end.channel
                }) {
                    c.outcome = Some(Known::Known(match end.state {
                        EndState::Confirmed => ChannelOutcome::Confirmed,
                        EndState::Commanded => ChannelOutcome::Commanded,
                        EndState::Failed => ChannelOutcome::Failed,
                        EndState::Unknown => ChannelOutcome::Unknown,
                    }));
                    c.detail = end.reason.as_ref().map(outcome_detail);
                }
            }
            EventBody::Connection(event) => {
                for dev in &mut self.devices {
                    if dev.connection == event.connection {
                        if event.action == hbs_record::ConnectionAction::Restarted {
                            dev.identity = Known::Known(DeviceIdentity::Unverifiable);
                        }
                        dev.state = Known::Known(match event.action {
                            hbs_record::ConnectionAction::Unresponsive => DevicePhase::NoResponse,
                            hbs_record::ConnectionAction::Lost
                            | hbs_record::ConnectionAction::RestartFailed => DevicePhase::Unknown,
                            hbs_record::ConnectionAction::Restarted => DevicePhase::Unverified,
                        });
                    }
                }
                self.detail = event.detail.as_ref().map(outcome_detail);
            }
            EventBody::Pause(p) => {
                self.state = Known::Known(if p.action == hbs_record::PauseAction::Resumed {
                    BenchPhase::Running
                } else {
                    BenchPhase::Paused
                })
            }
            _ => return false,
        }
        true
    }
}
