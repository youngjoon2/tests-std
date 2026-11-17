//! SUMMARY facts and limits, without an aggregate execution verdict.
use crate::*;
use hbs_rpc::{Message, mcp::McpError};
use std::collections::BTreeMap;

/// None means not provided, including for arrays. Opaque values keep spelling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SummaryFacts {
    pub run: Option<SummaryRun>,
    pub test_cases: Option<Vec<RawJson>>,
    pub command_results: Option<RawJson>,
    pub reporting_complete: Option<bool>,
    pub warnings: Option<Vec<RawJson>>,
    /// Names are opaque; they are never matched to ContentKind.
    pub files: Option<BTreeMap<String, SummaryFile>>,
    /// Includes all unknown keys and original number/string tokens.
    pub data: RawJson,
}

impl SummaryFacts {
    pub fn executed_tc_count(&self) -> Option<usize> {
        self.test_cases.as_ref().map(Vec::len)
    }

    pub fn reported_passed(&self) -> Option<bool> {
        self.run.as_ref().and_then(|run| run.passed)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SummaryRun {
    /// Only the supplied boolean; not this module's verdict.
    pub passed: Option<bool>,
    pub raw: RawJson,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SummaryFile {
    pub exists: Option<bool>,
    pub raw: RawJson,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContentKind {
    ResultRows,
    Timing,
    Trace,
    Snapshots,
    Blf,
    BatchSummary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContentUnavailableReason {
    /// HC-216: no artifact/log tool contract has been assumed.
    NoRetrievalToolAssumed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnavailableContent {
    pub kind: ContentKind,
    pub reason: ContentUnavailableReason,
}

impl UnavailableContent {
    pub fn contracts(&self) -> &'static [Contract] {
        wire::summary_contracts()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SummaryLimitation {
    NoExecutedTestCases,
    ExecutedTcCountNotProvided,
    VerdictNotProvided,
    ReportingIncomplete,
    ReportingCompletenessNotProvided,
    FileAbsent(String),
    FileExistenceUnknown(String),
    WarningsPresent,
    JobNotPassed(JobStatus),
    /// ResultRows includes failed rows; Timing includes measured time.
    ContentUnavailable(UnavailableContent),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultSummary {
    /// Unchanged prior observation, including uninterpreted exit code/error.
    pub observed_job: JobSnapshot,
    pub facts: SummaryFacts,
    /// Never use an empty list as a PASS verdict.
    pub limitations: Vec<SummaryLimitation>,
    pub unavailable: [UnavailableContent; 6],
}

impl ResultSummary {
    pub(crate) fn new(facts: SummaryFacts, observed_job: JobSnapshot) -> Self {
        let unavailable = [
            ContentKind::ResultRows,
            ContentKind::Timing,
            ContentKind::Trace,
            ContentKind::Snapshots,
            ContentKind::Blf,
            ContentKind::BatchSummary,
        ]
        .map(|kind| UnavailableContent {
            kind,
            reason: ContentUnavailableReason::NoRetrievalToolAssumed,
        });
        let mut limitations = Vec::new();
        match facts.executed_tc_count() {
            None => limitations.push(SummaryLimitation::ExecutedTcCountNotProvided),
            Some(0) => limitations.push(SummaryLimitation::NoExecutedTestCases),
            Some(_) => {}
        }
        if facts.reported_passed().is_none() {
            limitations.push(SummaryLimitation::VerdictNotProvided);
        }
        match facts.reporting_complete {
            None => limitations.push(SummaryLimitation::ReportingCompletenessNotProvided),
            Some(false) => limitations.push(SummaryLimitation::ReportingIncomplete),
            Some(true) => {}
        }
        if let Some(files) = &facts.files {
            for (name, file) in files {
                match file.exists {
                    None => limitations.push(SummaryLimitation::FileExistenceUnknown(name.clone())),
                    Some(false) => limitations.push(SummaryLimitation::FileAbsent(name.clone())),
                    Some(true) => {}
                }
            }
        }
        if facts
            .warnings
            .as_ref()
            .is_some_and(|items| !items.is_empty())
        {
            limitations.push(SummaryLimitation::WarningsPresent);
        }
        if observed_job.status.state != JobState::Passed {
            limitations.push(SummaryLimitation::JobNotPassed(observed_job.status.clone()));
        }
        limitations.extend(unavailable.map(SummaryLimitation::ContentUnavailable));
        Self {
            observed_job,
            facts,
            limitations,
            unavailable,
        }
    }
}

#[derive(Clone, Debug)]
pub enum SummaryOutcome {
    Summary(Box<ResultSummary>),
    NotFound(JobRejection),
    Envelope(JobRejection),
    Failed(JobFailure),
}

impl SummaryOutcome {
    /// Process-free domain decoder. The live call checks terminal before sending.
    pub fn decode(message: &Message, observed_job: &JobSnapshot) -> Self {
        wire::summary_decode(message, observed_job)
    }

    /// Applies to every branch, including the enclosed JobFailure evidence.
    pub fn contracts(&self) -> &'static [Contract] {
        wire::summary_contracts()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SummaryRecord {
    pub call: JobRecord,
    pub observed_job: JobSnapshot,
}

impl SummaryRecord {
    pub fn finish(self, result: Result<Message, McpError>) -> JobResponse<Self, SummaryOutcome> {
        let job = self.observed_job.clone();
        let mut response = job::finish(
            self,
            result,
            |m| SummaryOutcome::decode(m, &job),
            SummaryOutcome::Failed,
        );
        response.contracts = wire::summary_contracts();
        response
    }
}
