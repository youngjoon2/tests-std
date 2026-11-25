//! Development-only entry to the address-free rehearsal machine (contract 32a).
//! No transport/executable/bench-file constructor is provided here.

use crate::{RunConfig, RunTarget, SessionShape};

/// Pass this configuration to Engine::new to exercise the safety machine with host facts.
/// S3-ON uses the same machine for bench sessions after the safety gate passes.
pub fn rehearsal_config(call_deadline_ms: u64) -> RunConfig {
    RunConfig {
        target: RunTarget::Simulated,
        session: SessionShape::REHEARSAL,
        call_deadline_ms,
    }
}

#[cfg(test)]
mod command_callbacks;
#[cfg(test)]
mod kick_lane;
