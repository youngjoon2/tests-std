//! Development-only entry to the address-free rehearsal machine (contract 32a).
//! No transport/executable/bench-file constructor is provided here.

use crate::{RunConfig, RunTarget, SessionShape};

/// Pass this configuration to Engine::new. S3-C1b's skeleton returns NotInThisStage there;
/// S3-N2 supplies the same safety machine that S3-ON later uses for bench sessions.
pub fn rehearsal_config(call_deadline_ms: u64) -> RunConfig {
    RunConfig {
        target: RunTarget::Simulated,
        session: SessionShape::REHEARSAL,
        call_deadline_ms,
    }
}
