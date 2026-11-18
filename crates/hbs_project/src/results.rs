//! Per-run, ordered evidence for MCP mock results (document 05 sections 4-7).
//! No aggregate verdict, inferred artifact path, file watcher, or measured time.

use crate::{DiskSnapshot, FileError, rowlink, run::*};
use gpui::{BackgroundExecutor, Task};
pub use hbs_catalog::InvalidContractId;
use hbs_doc::Document;
pub use hbs_hilbench::{
    ContentKind, ContentUnavailableReason, RawJson, ResultCell, ResultContract,
    ResultEncodingPolicy, ResultEvidence, ResultFile, ResultHeaderDifference, ResultLimitation,
    ResultLine, ResultLineKind, ResultLineProblem, ResultNonRow, ResultPart, ResultShapeError,
    ResultShapeProblem, ResultValues, SummaryFacts, SummaryFile, SummaryLimitation, SummaryRun,
    UnavailableContent, UnavailableReason,
};
pub use hbs_rpc::Message as ResultMessage;
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

pub const MOCK_NOTICE: &str = "MCP mock 결과(실장비 결과 아님)";
pub const ASSOCIATION_NOTICE: &str = "사용자가 이 실행의 결과로 고름(연결 미검증)";
pub const LOCATOR_NOTICE: &str =
    "실행 기록에 실행 파일이 없어 capabilities의 동일 실행 파일 여부를 확인할 수 없음";

const fn unavailable(kind: ContentKind) -> UnavailableContent {
    UnavailableContent {
        kind,
        reason: ContentUnavailableReason::NoRetrievalToolAssumed,
    }
}
const UNAVAILABLE: [UnavailableContent; 6] = [
    unavailable(ContentKind::ResultRows),
    unavailable(ContentKind::Timing),
    unavailable(ContentKind::Trace),
    unavailable(ContentKind::Snapshots),
    unavailable(ContentKind::Blf),
    unavailable(ContentKind::BatchSummary),
];
const EVIDENCE_UNAVAILABLE: [UnavailableContent; 3] = [
    unavailable(ContentKind::Trace),
    unavailable(ContentKind::Snapshots),
    unavailable(ContentKind::Blf),
];

#[derive(Clone, Debug)]
pub enum ResultFileState {
    Reading,
    Read(Arc<rowlink::ResultLinks>),
    ReadFailed(FileError),
    /// Internal contract definition error, distinct from malformed RESULT data.
    LinkFailed(InvalidContractId),
}

#[derive(Clone, Debug)]
pub struct SelectedResult {
    pub path: PathBuf,
    /// Exact production observation, including Missing/Other. Injection has None.
    pub observation: Option<Arc<DiskSnapshot>>,
    /// Present even if linking fails. Never decoded or normalized to retain it.
    pub bytes: Option<Arc<[u8]>>,
    pub state: ResultFileState,
}
impl SelectedResult {
    pub fn association_notice(&self) -> &'static str {
        ASSOCIATION_NOTICE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobClass {
    NotProvided,
    Active,
    Terminal,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct JobFacts<'a> {
    pub status: Option<&'a JobStatus>,
    pub class: JobClass,
    /// A terminal start status is not a terminal get observation.
    pub terminal_observed: bool,
    pub observed_exit_code: Option<&'a str>,
    pub error: Option<&'a RawJson>,
    pub observation: &'a Observation,
    pub cancel_attempted: bool,
    pub cancel_outcome: Option<&'a CancelOutcome>,
    pub cancel_evidence: &'a Evidence,
}

#[derive(Clone, Copy, Debug)]
pub struct SummaryStage<'a> {
    pub state: &'a ResultState,
    pub evidence: &'a Evidence,
    pub disagreement: Option<&'a SummaryDisagreement>,
}
impl SummaryStage<'_> {
    pub fn facts(&self) -> Option<&SummaryFacts> {
        summary(self.state).map(|value| &value.facts)
    }
}

/// Facts accompany later stages; they never prevent opening those stages.
#[derive(Clone, Copy, Debug)]
pub struct PriorFacts<'a> {
    pub job: Option<JobFacts<'a>>,
    pub summary: Option<SummaryStage<'a>>,
}
#[derive(Clone, Copy, Debug)]
pub struct EvidenceStage<'a> {
    /// Opaque SUMMARY names. Never guessed to mean TRACE, snapshots, or BLF.
    pub files: Option<&'a BTreeMap<String, SummaryFile>>,
    pub contents: &'static [UnavailableContent; 3],
}
#[derive(Clone, Copy, Debug)]
pub struct TimingStage {
    pub unavailable: UnavailableContent,
}
impl TimingStage {
    pub fn notice(self) -> &'static str {
        "미확인(받는 길 없음)"
    }
}
#[derive(Clone, Copy, Debug)]
pub enum StageValue<'a> {
    Job(JobFacts<'a>),
    Summary(SummaryStage<'a>),
    /// None is explicitly not chosen, not an empty RESULT.
    Result(Option<&'a SelectedResult>),
    Timing(TimingStage),
    Evidence(EvidenceStage<'a>),
}
#[derive(Clone, Copy, Debug)]
pub struct ResultStage<'a> {
    pub value: StageValue<'a>,
    pub preceding: PriorFacts<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReasonSource {
    Integration,
    Job,
    Summary,
    RetrievalContract,
    UserSelection,
    Result,
    RowLink,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryAbsence {
    BeforeSummary,
    Requested,
    PreviousAttempt,
    Unavailable,
    NotFound,
    Envelope,
    Failed,
}
#[derive(Clone, Debug)]
pub enum ResultReason {
    IntegrationUnverified,
    TerminalNotObserved,
    SummaryAbsent(SummaryAbsence),
    SummaryLimitation(SummaryLimitation),
    SummaryUnavailable(UnavailableContent),
    SummaryDisagreement(SummaryDisagreement),
    RetrievalUnavailable(UnavailableContent),
    AssociationUnverified,
    NotChosen,
    Reading,
    ReadFailed(FileError),
    LinkFailed(InvalidContractId),
    ResultLimitation(ResultLimitation),
    ShapeError(ResultShapeError),
    LineProblem {
        line: usize,
        problem: ResultLineProblem,
    },
    LocatorExecutableNotRecorded,
    LinkRoute(rowlink::LinkRoute),
}
impl ResultReason {
    pub fn source(&self) -> ReasonSource {
        match self {
            Self::IntegrationUnverified => ReasonSource::Integration,
            Self::TerminalNotObserved => ReasonSource::Job,
            Self::SummaryAbsent(_)
            | Self::SummaryLimitation(_)
            | Self::SummaryUnavailable(_)
            | Self::SummaryDisagreement(_) => ReasonSource::Summary,
            Self::RetrievalUnavailable(_) => ReasonSource::RetrievalContract,
            Self::AssociationUnverified => ReasonSource::UserSelection,
            Self::LocatorExecutableNotRecorded | Self::LinkRoute(_) | Self::LinkFailed(_) => {
                ReasonSource::RowLink
            }
            _ => ReasonSource::Result,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RunResult {
    /// Latest run facts at publication; no fields are interpreted as a verdict.
    pub run: Arc<RunRecord>,
    pub selected: Option<Arc<SelectedResult>>,
    pub reasons: Arc<[ResultReason]>,
}
impl RunResult {
    pub fn notice(&self) -> &'static str {
        MOCK_NOTICE
    }
    pub fn input(&self) -> &MockRun {
        &self.run.input
    }
    pub fn job(&self) -> JobFacts<'_> {
        let status = self.run.status.as_ref();
        JobFacts {
            status,
            class: match status {
                None => JobClass::NotProvided,
                Some(value) if value.is_active() => JobClass::Active,
                Some(value) if value.is_terminal() => JobClass::Terminal,
                Some(_) => JobClass::Unknown,
            },
            terminal_observed: self.run.terminal_observed(),
            observed_exit_code: self
                .run
                .snapshot
                .as_ref()
                .and_then(|s| s.observed_exit_code.as_deref()),
            error: self.run.snapshot.as_ref().and_then(|s| s.error.as_ref()),
            observation: &self.run.observation,
            cancel_attempted: self.run.cancel_attempted,
            cancel_outcome: self.run.cancel_outcome.as_ref(),
            cancel_evidence: &self.run.cancel_evidence,
        }
    }
    pub fn summary(&self) -> SummaryStage<'_> {
        SummaryStage {
            state: &self.run.result,
            evidence: &self.run.summary_evidence,
            disagreement: self.run.disagreement.as_ref(),
        }
    }
    /// Fixed document 05 section 5 order; borrowing only, safe in render.
    pub fn stages(&self) -> [ResultStage<'_>; 5] {
        let job = self.job();
        let summary = self.summary();
        let later = PriorFacts {
            job: Some(job),
            summary: Some(summary),
        };
        [
            ResultStage {
                value: StageValue::Job(job),
                preceding: PriorFacts {
                    job: None,
                    summary: None,
                },
            },
            ResultStage {
                value: StageValue::Summary(summary),
                preceding: PriorFacts {
                    job: Some(job),
                    summary: None,
                },
            },
            ResultStage {
                value: StageValue::Result(self.selected.as_deref()),
                preceding: later,
            },
            ResultStage {
                value: StageValue::Timing(TimingStage {
                    unavailable: unavailable(ContentKind::Timing),
                }),
                preceding: later,
            },
            ResultStage {
                value: StageValue::Evidence(EvidenceStage {
                    files: summary_facts(&self.run).and_then(|facts| facts.files.as_ref()),
                    contents: &EVIDENCE_UNAVAILABLE,
                }),
                preceding: later,
            },
        ]
    }

    pub(crate) fn assemble(run: Arc<RunRecord>, selected: Option<Arc<SelectedResult>>) -> Self {
        let mut reasons = vec![ResultReason::IntegrationUnverified];
        reasons.extend(UNAVAILABLE.map(ResultReason::RetrievalUnavailable));
        if !run.terminal_observed() {
            reasons.push(ResultReason::TerminalNotObserved);
        }
        let absence = match &run.result {
            ResultState::BeforeSummary => Some(SummaryAbsence::BeforeSummary),
            ResultState::Requested => Some(SummaryAbsence::Requested),
            ResultState::PreviousAttempt => Some(SummaryAbsence::PreviousAttempt),
            ResultState::Unavailable(_) => Some(SummaryAbsence::Unavailable),
            ResultState::Received(value) => match value.as_ref() {
                SummaryOutcome::NotFound(_) => Some(SummaryAbsence::NotFound),
                SummaryOutcome::Envelope(_) => Some(SummaryAbsence::Envelope),
                SummaryOutcome::Failed(_) => Some(SummaryAbsence::Failed),
                SummaryOutcome::Summary(value) => {
                    reasons.extend(
                        value
                            .limitations
                            .iter()
                            .cloned()
                            .map(ResultReason::SummaryLimitation),
                    );
                    reasons.extend(value.unavailable.map(ResultReason::SummaryUnavailable));
                    None
                }
            },
        };
        if let Some(absence) = absence {
            reasons.push(ResultReason::SummaryAbsent(absence));
        }
        if let Some(value) = &run.disagreement {
            reasons.push(ResultReason::SummaryDisagreement(value.clone()));
        }
        match selected.as_deref() {
            None => reasons.push(ResultReason::NotChosen),
            Some(selection) => {
                reasons.push(ResultReason::AssociationUnverified);
                reasons.push(ResultReason::LocatorExecutableNotRecorded);
                match &selection.state {
                    ResultFileState::Reading => reasons.push(ResultReason::Reading),
                    ResultFileState::ReadFailed(error) => {
                        reasons.push(ResultReason::ReadFailed(error.clone()))
                    }
                    ResultFileState::LinkFailed(error) => {
                        reasons.push(ResultReason::LinkFailed(error.clone()))
                    }
                    ResultFileState::Read(links) => {
                        reasons.push(ResultReason::LinkRoute(links.route.clone()));
                        reasons.extend(
                            links
                                .file
                                .limitations
                                .iter()
                                .copied()
                                .map(ResultReason::ResultLimitation),
                        );
                        reasons.extend(
                            links
                                .file
                                .shape_errors
                                .iter()
                                .cloned()
                                .map(ResultReason::ShapeError),
                        );
                        for part in &links.file.parts {
                            if let ResultPart::Line(line) = part {
                                reasons.extend(line.problems.iter().cloned().map(|problem| {
                                    ResultReason::LineProblem {
                                        line: line.number,
                                        problem,
                                    }
                                }));
                            }
                        }
                    }
                }
            }
        }
        Self {
            run,
            selected,
            reasons: reasons.into(),
        }
    }
}

fn summary(state: &ResultState) -> Option<&ResultSummary> {
    match state {
        ResultState::Received(outcome) => match outcome.as_ref() {
            SummaryOutcome::Summary(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}
fn summary_facts(run: &RunRecord) -> Option<&SummaryFacts> {
    summary(&run.result).map(|value| &value.facts)
}

/// Consumer injection: no filesystem or production session. Retained updates run
/// facts without re-reading/relinking; Bytes explicitly requests new linking.
pub enum ResultInput {
    NotChosen,
    Reading(PathBuf),
    Bytes { path: PathBuf, bytes: Arc<[u8]> },
    ReadFailed(FileError),
    Retained(Arc<SelectedResult>),
}
pub fn prepare_result(
    executor: &BackgroundExecutor,
    run: Arc<RunRecord>,
    input: ResultInput,
    current: Option<Arc<Document>>,
) -> Task<RunResult> {
    let linking = executor.clone();
    executor.spawn(async move {
        let selected = match input {
            ResultInput::NotChosen => None,
            ResultInput::Retained(value) => Some(value),
            ResultInput::Reading(path) => Some(Arc::new(SelectedResult {
                path,
                observation: None,
                bytes: None,
                state: ResultFileState::Reading,
            })),
            ResultInput::ReadFailed(error) => Some(Arc::new(SelectedResult {
                path: error.path.clone(),
                observation: None,
                bytes: None,
                state: ResultFileState::ReadFailed(error),
            })),
            ResultInput::Bytes { path, bytes } => {
                let mut value = SelectedResult {
                    path,
                    observation: None,
                    bytes: Some(bytes),
                    state: ResultFileState::Reading,
                };
                link_selected(&linking, run.clone(), &mut value, current).await;
                Some(Arc::new(value))
            }
        };
        RunResult::assemble(run, selected)
    })
}

pub(crate) async fn link_selected(
    executor: &BackgroundExecutor,
    run: Arc<RunRecord>,
    selected: &mut SelectedResult,
    current: Option<Arc<Document>>,
) {
    if let Some(bytes) = &selected.bytes {
        selected.state = match rowlink::link_results(
            executor,
            rowlink::ResultLinkRequest {
                result_bytes: bytes.clone(),
                run,
                availability: None,
                current,
            },
        )
        .await
        {
            Ok(value) => ResultFileState::Read(Arc::new(value)),
            Err(error) => ResultFileState::LinkFailed(error),
        };
    }
}
