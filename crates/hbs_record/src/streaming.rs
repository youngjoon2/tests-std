//! One bounded fold shared by streaming and slice callers.

use crate::fold::{Folder, Refusal};
use crate::{Event, EventBody, FoldError, MAX_RECORD_LINES, RECORD_VERSIONS_READ, RunResult};

/// The first record version whose header may say who started the run
/// ([`Header::started_by`](crate::Header::started_by), contract 59).
const STARTED_BY_SINCE: u32 = 4;

/// The first record version whose header may name a bench run's two bench layers as inputs and
/// the layer of each device value (ADR 0057, `hbs_record.md` record version 5).
const BENCH_LAYERS_SINCE: u32 = 5;

/// Keeps only open scopes and accumulated results, never the event log or its header.
pub struct RecordFold {
    folder: Folder,
    next: u64,
    failed: Option<FoldError>,
}

impl RecordFold {
    pub fn new(event: &Event) -> Result<Self, FoldError> {
        let EventBody::Header(header) = &event.body else {
            return Err(FoldError::NoHeader);
        };
        if !RECORD_VERSIONS_READ.contains(&header.record) {
            return Err(FoldError::UnknownRecordVersion {
                record: header.record,
            });
        }
        if event.n != 0 {
            return Err(FoldError::OutOfOrder { n: event.n });
        }
        // A header of version 1 or 2 names at most one procedure file, the nearest layer's
        // (record version 3, judgment D-22): two have no place in it.
        let procedures = header
            .inputs
            .iter()
            .filter(|input| input.kind == crate::InputKind::Procedure)
            .count();
        if header.record < 3 && procedures > 1 {
            return Err(FoldError::Misplaced { n: 0 });
        }
        // Only a header of version 3 says what an input's path is (FX-CLI5): in a header of
        // version 1 or 2 every path is the text as received, and the member has no place.
        if header.record < 3 && header.path_kinds.iter().any(Option::is_some) {
            return Err(FoldError::Misplaced { n: 0 });
        }
        // Only a header of version 4 says who started the run (contract 59, 8): the member has
        // no place in a header of version 1 to 3, whatever it holds.
        if header.record < STARTED_BY_SINCE && header.started_by.is_some() {
            return Err(FoldError::Misplaced { n: 0 });
        }
        // Only a header of version 5 names the bench's layers among its inputs and the layer of
        // each device value (ADR 0057): in a header of version 1 to 4 they have no place.
        if header.record < BENCH_LAYERS_SINCE
            && (header.inputs.iter().any(|input| {
                matches!(
                    input.kind,
                    crate::InputKind::Bench | crate::InputKind::BenchLocal
                )
            }) || header
                .bench
                .as_ref()
                .is_some_and(|bench| bench.devices.iter().any(|device| device.layer.is_some())))
        {
            return Err(FoldError::Misplaced { n: 0 });
        }
        if event.source != header.target {
            return Err(FoldError::MixedSource { n: event.n });
        }
        Ok(Self {
            folder: Folder::new(
                header.target,
                header
                    .arming
                    .as_ref()
                    .is_some_and(|arming| arming.rehearsal),
                header.record,
            ),
            next: 1,
            failed: None,
        })
    }

    /// Any error is terminal: later push/finish calls return that same error.
    pub fn push(&mut self, event: &Event) -> Result<(), FoldError> {
        if let Some(error) = &self.failed {
            return Err(error.clone());
        }
        match self.take(event) {
            Ok(()) => {
                self.next += 1;
                Ok(())
            }
            Err(error) => {
                self.failed = Some(error.clone());
                Err(error)
            }
        }
    }

    fn take(&mut self, event: &Event) -> Result<(), FoldError> {
        let n = event.n;
        if self.next >= MAX_RECORD_LINES {
            return Err(FoldError::TooManyLines {
                n,
                limit: MAX_RECORD_LINES,
            });
        }
        if n != self.next {
            return Err(FoldError::OutOfOrder { n });
        }
        if event.source != self.folder.source {
            return Err(FoldError::MixedSource { n });
        }
        if self.folder.complete {
            return Err(FoldError::AfterTail { n });
        }
        self.folder
            .take(n, &event.body)
            .map_err(|error| match error {
                Refusal::Misplaced => FoldError::Misplaced { n },
                Refusal::TooDeep => FoldError::TooDeep { n },
            })
    }

    /// EOF without a tail stays incomplete. A failed fold never becomes a partial result.
    pub fn finish(self) -> Result<RunResult, FoldError> {
        match self.failed {
            Some(error) => Err(error),
            None => Ok(self.folder.finish()),
        }
    }
}
