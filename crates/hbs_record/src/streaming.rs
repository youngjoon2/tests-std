//! One bounded fold shared by streaming and slice callers.

use hbs_schema::{Source, Verdict};

use crate::fold::{Folder, Refusal};
use crate::version7::VERSION as VERSION_7;
use crate::{
    Event, EventBody, FoldError, MAX_RECORD_LINES, RECORD_VERSION, RECORD_VERSIONS_READ, RunResult,
    ScopeKind,
};

/// The first record version whose header may say who started the run
/// ([`Header::started_by`](crate::Header::started_by), contract 59).
const STARTED_BY_SINCE: u32 = 4;

/// The first record version whose header may name a bench run's two bench layers as inputs and
/// the layer of each device value (ADR 0057, `hbs_record.md` record version 5).
const BENCH_LAYERS_SINCE: u32 = 5;

/// The first record version whose header may name a run suite and its files (ADR 0058,
/// `hbs_record.md` record version 5).
const SUITE_SINCE: u32 = 5;

/// Keeps only open scopes and accumulated results, never the event log or its header.
pub struct RecordFold {
    folder: Folder,
    /// The header's record version.
    version: u32,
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
        // Only a header of version 5 names a run suite and the inputs `suite` and `suite_scope`
        // (ADR 0058): in a header of version 1 to 4 they have no place.
        if header.record < SUITE_SINCE
            && (header.suite.is_some()
                || header.inputs.iter().any(|input| {
                    matches!(
                        input.kind,
                        crate::InputKind::Suite | crate::InputKind::SuiteScope
                    )
                }))
        {
            return Err(FoldError::Misplaced { n: 0 });
        }
        // Only a header of version 7 names the plan's secrets and the tables a session reads (ADR
        // 0061, ADR 0062), and only a line of version 7 counts masked places.
        if header.record < VERSION_7
            && (header.secrets.is_some()
                || event.redacted.is_some()
                || header
                    .inputs
                    .iter()
                    .any(|input| input.kind == crate::InputKind::Table))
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
                header.suite.as_ref().map(|suite| suite.stop_on.clone()),
                header.secrets.clone(),
            ),
            version: header.record,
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
        if self.version < VERSION_7 && event.redacted.is_some() {
            return Err(FoldError::Misplaced { n });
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

/// The fold of each test a run writes, one test at a time, by the rules of
/// [`fold`](crate::fold) (ADR 0058: the stop policy of a run suite reads the verdict of the test
/// that ended, as the record's fold reads it; `hbs_engine.md` 「실행 묶음」).
///
/// The writer gives it every line it writes, in order, without the header. The `enter` of a test
/// begins a fold of that test alone; its lines up to its `leave` fold into it; after that `leave`
/// [`TestFold::left`] is the test's verdict until the next line. Lines outside a test are not
/// folded. It holds the open scopes of one test at most, never its lines.
#[derive(Clone, Debug)]
pub struct TestFold {
    source: Source,
    folder: Option<Folder>,
    /// The number of the next line of the test's fold.
    next: u64,
    left: Option<Verdict>,
}

impl TestFold {
    /// A fold of the tests of a record of [`RECORD_VERSION`] whose lines carry `source`.
    pub fn new(source: Source) -> TestFold {
        TestFold {
            source,
            folder: None,
            next: 1,
            left: None,
        }
    }

    /// Takes the next line the run wrote. `Err` when the line has no place in the test it stands
    /// in (the record would not fold there): the place's error, numbered from the test's `enter`
    /// as line 1.
    pub fn take(&mut self, body: &EventBody) -> Result<(), FoldError> {
        self.left = None;
        let opens = matches!(body, EventBody::Enter(enter) if enter.scope == ScopeKind::Test);
        if opens && self.folder.is_none() {
            // A suite run's test may leave `suite_setup_failed`: the fold allows that flow.
            self.folder = Some(Folder::new(
                self.source,
                false,
                RECORD_VERSION,
                Some(Vec::new()),
                None,
            ));
            self.next = 1;
        }
        let Some(folder) = &mut self.folder else {
            return Ok(());
        };
        let n = self.next;
        folder.take(n, body).map_err(|error| match error {
            Refusal::Misplaced => FoldError::Misplaced { n },
            Refusal::TooDeep => FoldError::TooDeep { n },
        })?;
        self.next += 1;
        if let Some(verdict) = folder.left_test() {
            self.left = Some(verdict);
            self.folder = None;
        }
        Ok(())
    }

    /// The verdict of the test the last line taken left: `Some` right after its `leave`.
    pub fn left(&self) -> Option<Verdict> {
        self.left
    }
}
