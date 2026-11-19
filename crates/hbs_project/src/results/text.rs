//! Prepared on the publishing worker. Strings are facts, never a verdict.
use super::*;
use crate::connection::file_error_text;
use crate::run_control::{ObservationDisplay, SummaryDisplay};

pub const NOT_PROVIDED: &str = "제공 안 됨";

#[derive(Clone, Debug)]
pub struct EvidenceText {
    pub arguments: String,
    pub response: String,
    pub detail: String,
}
impl EvidenceText {
    fn prepare(value: &Evidence) -> Self {
        Self {
            arguments: optional(value.arguments.as_deref()),
            response: optional(value.response.as_deref()),
            detail: optional(value.detail.as_deref()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct JobText {
    pub class: JobClass,
    pub class_text: &'static str,
    pub status: String,
    pub terminal_observed: &'static str,
    pub exit_code: String,
    pub error: String,
    pub observation: String,
    pub cancel: String,
    pub cancel_evidence: EvidenceText,
}
#[derive(Clone, Debug)]
pub struct SummaryFileText {
    pub name: String,
    pub existence: &'static str,
    pub raw: String,
}
#[derive(Clone, Debug)]
pub struct SummaryText {
    pub status: String,
    pub passed: &'static str,
    pub executed_tc_count: String,
    pub command_results: String,
    pub command_results_notice: &'static str,
    pub reporting_complete: &'static str,
    pub warnings_count: String,
    pub warnings: Vec<String>,
    pub files_notice: &'static str,
    pub files: Arc<[SummaryFileText]>,
    pub run_raw: String,
    pub test_cases: Vec<String>,
    pub data: String,
    pub disagreement: Option<String>,
    pub evidence: EvidenceText,
}
#[derive(Clone, Debug)]
pub struct TimingText {
    pub notice: &'static str,
    pub unavailable: String,
}
#[derive(Clone, Debug)]
pub struct ArtifactsText {
    pub files_notice: &'static str,
    pub files: Arc<[SummaryFileText]>,
    pub unavailable: [String; 3],
}
#[derive(Clone, Debug)]
pub struct ReasonText {
    pub source: ReasonSource,
    pub source_text: &'static str,
    pub description: String,
}
#[derive(Clone, Debug)]
pub struct RunResultText {
    pub job: JobText,
    pub summary: SummaryText,
    pub result: Option<Arc<SelectedResultText>>,
    pub result_status: String,
    pub timing: TimingText,
    pub evidence: ArtifactsText,
    /// Exactly the order of RunResult.reasons, including repeated facts.
    pub reasons: Vec<ReasonText>,
}
#[derive(Clone, Copy, Debug)]
pub enum TextStage<'a> {
    Job(&'a JobText),
    Summary(&'a SummaryText),
    Result(Option<&'a SelectedResultText>),
    Timing(&'a TimingText),
    Evidence(&'a ArtifactsText),
}
impl RunResultText {
    pub fn stages(&self) -> [TextStage<'_>; 5] {
        [
            TextStage::Job(&self.job),
            TextStage::Summary(&self.summary),
            TextStage::Result(self.result.as_deref()),
            TextStage::Timing(&self.timing),
            TextStage::Evidence(&self.evidence),
        ]
    }
    pub(super) fn prepare(
        run: &RunRecord,
        selected: Option<&SelectedResult>,
        reasons: &[ResultReason],
    ) -> Self {
        let class = job_class(run.status.as_ref());
        let facts = summary_facts(run);
        let files: Arc<[_]> = facts
            .and_then(|s| s.files.as_ref())
            .into_iter()
            .flatten()
            .map(|(name, file)| SummaryFileText {
                name: name.clone(),
                existence: match file.exists {
                    Some(true) => "있음",
                    Some(false) => "없음",
                    None => "모름",
                },
                raw: file.raw.as_str().into(),
            })
            .collect();
        let files_notice = if facts.is_some_and(|s| s.files.is_some()) {
            "이름별 존재 관찰(종류 추정 안 함)"
        } else {
            NOT_PROVIDED
        };
        let summary = SummaryText {
            status: summary_text(&run.result).1,
            passed: boolean(facts.and_then(SummaryFacts::reported_passed)),
            executed_tc_count: count(facts.and_then(SummaryFacts::executed_tc_count)),
            command_results: raw(facts.and_then(|s| s.command_results.as_ref())),
            command_results_notice: "command_results 원문(TC 수가 아님)",
            reporting_complete: boolean(facts.and_then(|s| s.reporting_complete)),
            warnings_count: count(facts.and_then(|s| s.warnings.as_ref()).map(Vec::len)),
            warnings: facts
                .and_then(|s| s.warnings.as_ref())
                .into_iter()
                .flatten()
                .map(|v| v.as_str().into())
                .collect(),
            files_notice,
            files: files.clone(),
            run_raw: raw(facts.and_then(|s| s.run.as_ref()).map(|r| &r.raw)),
            test_cases: facts
                .and_then(|s| s.test_cases.as_ref())
                .into_iter()
                .flatten()
                .map(|v| v.as_str().into())
                .collect(),
            data: raw(facts.map(|s| &s.data)),
            disagreement: run.disagreement.as_ref().map(disagreement_text),
            evidence: EvidenceText::prepare(&run.summary_evidence),
        };
        Self {
            job: JobText {
                class,
                class_text: class.text(),
                status: job_text(class, run.status.as_ref()),
                terminal_observed: if run.terminal_observed() {
                    "terminal 조회 관측 있음"
                } else {
                    "terminal 조회 관측 없음"
                },
                exit_code: optional(
                    run.snapshot
                        .as_ref()
                        .and_then(|s| s.observed_exit_code.as_deref()),
                ),
                error: raw(run.snapshot.as_ref().and_then(|s| s.error.as_ref())),
                observation: observation_text(&run.observation).1,
                cancel: match &run.cancel_outcome {
                    Some(outcome) => cancel_text(outcome),
                    None if run.cancel_attempted => {
                        "취소를 시도했으나 결과 없음: 다시 보내지 않음".into()
                    }
                    None => "취소 요청 안 함".into(),
                },
                cancel_evidence: EvidenceText::prepare(&run.cancel_evidence),
            },
            summary,
            result_status: selected
                .map(|s| s.text.status.clone())
                .unwrap_or_else(|| "RESULT 고르지 않음".into()),
            result: selected.map(|s| s.text.clone()),
            timing: TimingText {
                notice: "미확인(받는 길 없음)",
                unavailable: content_text(unavailable(ContentKind::Timing)),
            },
            evidence: ArtifactsText {
                files_notice,
                files,
                unavailable: EVIDENCE_UNAVAILABLE.map(content_text),
            },
            reasons: reasons
                .iter()
                .map(|reason| ReasonText {
                    source: reason.source(),
                    source_text: reason.source().text(),
                    description: reason_text(reason),
                })
                .collect(),
        }
    }
}

pub(super) fn optional(value: Option<&str>) -> String {
    value.unwrap_or(NOT_PROVIDED).into()
}
fn raw(value: Option<&RawJson>) -> String {
    optional(value.map(RawJson::as_str))
}
fn count(value: Option<usize>) -> String {
    value
        .map(|v| v.to_string())
        .unwrap_or_else(|| NOT_PROVIDED.into())
}
fn boolean(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "참(true)",
        Some(false) => "거짓(false)",
        None => NOT_PROVIDED,
    }
}
pub(crate) fn job_class(status: Option<&JobStatus>) -> JobClass {
    match status {
        None => JobClass::NotProvided,
        Some(s) if s.is_active() => JobClass::Active,
        Some(s) if s.is_terminal() => JobClass::Terminal,
        Some(_) => JobClass::Unknown,
    }
}
impl JobClass {
    pub const fn text(self) -> &'static str {
        match self {
            Self::NotProvided => "제공 안 됨",
            Self::Active => "active",
            Self::Terminal => "terminal",
            Self::Unknown => "이 버전이 모르는 값",
        }
    }
}
impl ReasonSource {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Integration => "연동",
            Self::Job => "Job",
            Self::Summary => "Summary",
            Self::RetrievalContract => "받는 길의 계약",
            Self::UserSelection => "사용자 선택",
            Self::Result => "Result",
            Self::RowLink => "행 잇기",
        }
    }
}
impl SummaryAbsence {
    pub const fn text(self) -> &'static str {
        match self {
            Self::BeforeSummary => "요약 요청 전",
            Self::Requested => "요약 응답을 기다리는 중",
            Self::PreviousAttempt => "이전 요약 시도: 다시 보내지 않음",
            Self::Unavailable => "요약 사용 불가",
            Self::NotFound => "요약을 찾지 못함",
            Self::Envelope => "요약 요청 거절",
            Self::Failed => "요약 결과 불명",
        }
    }
}
pub(crate) fn job_text(class: JobClass, status: Option<&JobStatus>) -> String {
    match (class, status) {
        (_, None) => "job 상태 제공 안 됨".into(),
        (JobClass::Unknown, Some(s)) => format!("이 버전이 모르는 job 상태: {}", s.raw),
        (_, Some(s)) => format!("job 상태: {}", s.raw),
    }
}
pub(crate) fn observation_text(value: &Observation) -> (ObservationDisplay, String) {
    match value {
        Observation::Stopped => (ObservationDisplay::Stopped, "관찰 멈춤".into()),
        Observation::Watching => (ObservationDisplay::Watching, "관찰 중".into()),
        Observation::NotFound(r) => (
            ObservationDisplay::NotFound,
            format!("job을 찾지 못함: {} — {}", r.code, r.message),
        ),
        Observation::Terminal => (ObservationDisplay::Terminal, "terminal 관측".into()),
    }
}
pub(crate) fn cancel_text(value: &CancelOutcome) -> String {
    match value {
        CancelOutcome::Accepted { .. } => "취소 요청 수락: terminal 조회로 끝을 확인".into(),
        CancelOutcome::Rejected(r) => format!("취소 요청 거절: {} — {}", r.code, r.message),
        CancelOutcome::Unknown(_) => "취소 요청의 결과 불명: 다시 보내지 않음".into(),
    }
}
pub(crate) fn summary_text(value: &ResultState) -> (SummaryDisplay, String) {
    match value {
        ResultState::BeforeSummary => (
            SummaryDisplay::BeforeSummary,
            SummaryAbsence::BeforeSummary.text().into(),
        ),
        ResultState::Requested => (
            SummaryDisplay::Requested,
            SummaryAbsence::Requested.text().into(),
        ),
        ResultState::PreviousAttempt => (
            SummaryDisplay::PreviousAttempt,
            SummaryAbsence::PreviousAttempt.text().into(),
        ),
        ResultState::Unavailable(r) => (SummaryDisplay::Unavailable, unavailable_text(r)),
        ResultState::Received(value) => match value.as_ref() {
            SummaryOutcome::Summary(_) => {
                (SummaryDisplay::Received, "요약 받음: 종합 판정 아님".into())
            }
            SummaryOutcome::NotFound(r) => (
                SummaryDisplay::NotFound,
                format!("요약을 찾지 못함: {} — {}", r.code, r.message),
            ),
            SummaryOutcome::Envelope(r) => (
                SummaryDisplay::Rejected,
                format!("요약 요청 거절: {} — {}", r.code, r.message),
            ),
            SummaryOutcome::Failed(_) => (
                SummaryDisplay::Unknown,
                SummaryAbsence::Failed.text().into(),
            ),
        },
    }
}
pub(crate) fn unavailable_text(value: &Unavailable) -> String {
    use UnavailableReason as U;
    match value.reason.as_ref() {
        U::ToolAbsent => "실행 도구 제공 안 됨".into(),
        U::AmbiguousTool => "실행 도구 목록이 모호함".into(),
        U::NotPrepared => "세션 준비 안 됨".into(),
        U::ArgumentAbsent(name) => format!("지원하지 않는 입력: {name}"),
        U::MissingRequired(names) => format!("필수 입력 제공 안 됨: {}", names.join(", ")),
        U::UnsupportedRequired(names) => format!("지원하지 않는 필수 입력: {}", names.join(", ")),
        U::MissingExecutable => "실행 파일 제공 안 됨".into(),
        U::Workspace(_) => "작업 폴더 경로를 사용할 수 없음".into(),
        U::File(_) => "입력 파일 경로를 사용할 수 없음".into(),
        U::InputPath { argument, .. } => format!("입력 경로를 사용할 수 없음: {argument}"),
        U::Execution(error) => format!("실행 전송 사용 불가: {}", error.detail),
        U::Mcp(_) => "MCP 요청 사용 불가: 원래 오류 증거를 확인".into(),
        U::Shape(_) => "도구 응답 형태를 해석할 수 없음".into(),
        U::PreparationAlreadyStarted => "세션 준비를 이미 요청함".into(),
        U::JobNotTerminal(status) => format!("terminal job이 아님: {}", status.raw),
    }
}
fn disagreement_text(value: &SummaryDisagreement) -> String {
    format!(
        "어긋남: job 상태 {} · run.passed {}",
        value.job_status.raw,
        boolean(Some(value.reported_passed))
    )
}
pub(super) fn content_text(value: UnavailableContent) -> String {
    let kind = match value.kind {
        ContentKind::ResultRows => "RESULT",
        ContentKind::Timing => "TIMING",
        ContentKind::Trace => "TRACE",
        ContentKind::Snapshots => "snapshots",
        ContentKind::Blf => "BLF",
        ContentKind::BatchSummary => "BATCH_SUMMARY",
    };
    match value.reason {
        ContentUnavailableReason::NoRetrievalToolAssumed => {
            format!("{kind}: 받는 길 없음(HC-216, 연동 미검증)")
        }
    }
}
fn summary_limitation_text(value: &SummaryLimitation) -> String {
    match value {
        SummaryLimitation::NoExecutedTestCases => "실행 TC 수 0".into(),
        SummaryLimitation::ExecutedTcCountNotProvided => "실행 TC 수 제공 안 됨".into(),
        SummaryLimitation::VerdictNotProvided => "run.passed 제공 안 됨".into(),
        SummaryLimitation::ReportingIncomplete => "reporting_complete 거짓(false)".into(),
        SummaryLimitation::ReportingCompletenessNotProvided => {
            "reporting_complete 제공 안 됨".into()
        }
        SummaryLimitation::FileAbsent(name) => format!("SUMMARY 파일 없음: {name}"),
        SummaryLimitation::FileExistenceUnknown(name) => format!("SUMMARY 파일 존재 모름: {name}"),
        SummaryLimitation::WarningsPresent => "SUMMARY warnings 있음".into(),
        SummaryLimitation::JobNotPassed(status) => format!("SUMMARY 관측 job 상태: {}", status.raw),
        SummaryLimitation::ContentUnavailable(value) => content_text(*value),
    }
}
pub(super) fn reason_text(value: &ResultReason) -> String {
    match value {
        ResultReason::IntegrationUnverified => "연동 미검증".into(),
        ResultReason::TerminalNotObserved => "terminal 조회 관측 없음".into(),
        ResultReason::SummaryAbsent(reason) => reason.text().into(),
        ResultReason::SummaryLimitation(reason) => summary_limitation_text(reason),
        ResultReason::SummaryUnavailable(value) => {
            format!("SUMMARY 내용 한계: {}", content_text(*value))
        }
        ResultReason::SummaryDisagreement(value) => disagreement_text(value),
        ResultReason::RetrievalUnavailable(value) => content_text(*value),
        ResultReason::AssociationUnverified => ASSOCIATION_NOTICE.into(),
        ResultReason::NotChosen => "RESULT 고르지 않음".into(),
        ResultReason::Reading => "RESULT 읽는 중".into(),
        ResultReason::ReadFailed(error) => file_error_text(error),
        ResultReason::LinkFailed(error) => format!("RESULT 내부 연결 오류: {error}"),
        ResultReason::ResultLimitation(value) => super::file_text::limitation_text(*value).into(),
        ResultReason::ShapeError(value) => super::file_text::shape_text(value),
        ResultReason::LineProblem { line, problem } => format!(
            "물리 줄 {line}: {}",
            super::file_text::problem_text(problem)
        ),
        ResultReason::LocatorExecutableNotRecorded => LOCATOR_NOTICE.into(),
        ResultReason::LinkRoute(value) => super::file_text::route_text(value),
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
