//! Incremental fold surface (contract 53). Implementation belongs to S3-N4r.

use crate::{Event, FoldError, RunResult};

/// A fold that keeps its open scopes and result, never a second copy of the event log.
pub struct RecordFold {
    _private: (),
}

impl RecordFold {
    /// Starts with the header event. The header counts toward MAX_RECORD_LINES.
    pub fn new(_header: &Event) -> Result<Self, FoldError> {
        Err(FoldError::NotInThisStage)
    }

    /// Consumes the next numbered event. An error terminates this fold; the caller stops.
    pub fn push(&mut self, _event: &Event) -> Result<(), FoldError> {
        Err(FoldError::NotInThisStage)
    }

    /// Finishes at EOF; a missing tail stays incomplete rather than becoming a clean run.
    pub fn finish(self) -> Result<RunResult, FoldError> {
        Err(FoldError::NotInThisStage)
    }
}
