#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::FileErrorKind;
use hbs_catalog::ContractId;
use hbs_hilbench::ResultHeader;

#[test]
fn all_ten_summary_limitations_and_seventeen_reasons_remain_distinct() {
    let status = crate::results::test_support::record("error", None)
        .status
        .unwrap();
    let content = unavailable(ContentKind::Timing);
    let limitations = [
        SummaryLimitation::NoExecutedTestCases,
        SummaryLimitation::ExecutedTcCountNotProvided,
        SummaryLimitation::VerdictNotProvided,
        SummaryLimitation::ReportingIncomplete,
        SummaryLimitation::ReportingCompletenessNotProvided,
        SummaryLimitation::FileAbsent("FAKE_FILE".into()),
        SummaryLimitation::FileExistenceUnknown("FAKE_FILE".into()),
        SummaryLimitation::WarningsPresent,
        SummaryLimitation::JobNotPassed(status.clone()),
        SummaryLimitation::ContentUnavailable(content),
    ];
    assert_eq!(
        limitations.each_ref().map(summary_limitation_text),
        [
            "실행 TC 수 0",
            "실행 TC 수 제공 안 됨",
            "run.passed 제공 안 됨",
            "reporting_complete 거짓(false)",
            "reporting_complete 제공 안 됨",
            "SUMMARY 파일 없음: FAKE_FILE",
            "SUMMARY 파일 존재 모름: FAKE_FILE",
            "SUMMARY warnings 있음",
            "SUMMARY 관측 job 상태: error",
            "TIMING: 받는 길 없음(HC-216, 연동 미검증)"
        ]
    );
    let shape = ResultFile::parse(b"", ResultHeader::Original)
        .unwrap()
        .shape_errors
        .remove(0);
    let error = FileError {
        path: "C:/FAKE/selected.csv".into(),
        operation: "FAKE read",
        kind: FileErrorKind::Missing,
    };
    let reasons = [
        ResultReason::IntegrationUnverified,
        ResultReason::TerminalNotObserved,
        ResultReason::SummaryAbsent(SummaryAbsence::BeforeSummary),
        ResultReason::SummaryLimitation(SummaryLimitation::NoExecutedTestCases),
        ResultReason::SummaryUnavailable(content),
        ResultReason::SummaryDisagreement(SummaryDisagreement {
            job_status: status,
            reported_passed: true,
        }),
        ResultReason::RetrievalUnavailable(content),
        ResultReason::AssociationUnverified,
        ResultReason::NotChosen,
        ResultReason::Reading,
        ResultReason::ReadFailed(error.clone()),
        ResultReason::LinkFailed(ContractId::new("FAKE_BAD").unwrap_err()),
        ResultReason::ResultLimitation(ResultLimitation::NoRows),
        ResultReason::ShapeError(shape),
        ResultReason::LineProblem {
            line: 42,
            problem: ResultLineProblem::ColumnCount {
                expected: 9,
                actual: 2,
            },
        },
        ResultReason::LocatorExecutableNotRecorded,
        ResultReason::LinkRoute(rowlink::LinkRoute::SourceLocator),
    ];
    let texts = reasons.each_ref().map(reason_text);
    assert_eq!(texts.len(), 17);
    assert!(texts.iter().all(|s| !s.is_empty()));
    assert_eq!(
        texts
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        17
    );
    assert_eq!(texts[10], crate::connection::file_error_text(&error));
    assert_eq!(texts[14], "물리 줄 42: 열 수 다름: 기대 9 · 실제 2");
    assert_eq!(
        reasons.each_ref().map(ResultReason::source),
        [
            ReasonSource::Integration,
            ReasonSource::Job,
            ReasonSource::Summary,
            ReasonSource::Summary,
            ReasonSource::Summary,
            ReasonSource::Summary,
            ReasonSource::RetrievalContract,
            ReasonSource::UserSelection,
            ReasonSource::Result,
            ReasonSource::Result,
            ReasonSource::Result,
            ReasonSource::RowLink,
            ReasonSource::Result,
            ReasonSource::Result,
            ReasonSource::Result,
            ReasonSource::RowLink,
            ReasonSource::RowLink
        ]
    );
}

#[test]
fn true_positive_counts_empty_arrays_and_absence_do_not_collapse() {
    let mut run = crate::results::test_support::record(
        "error",
        Some(
            r#"{"run":{"passed":true},"test_cases":[],"warnings":["fake warning"],"files":{},"reporting_complete":false}"#,
        ),
    );
    let ResultState::Received(outcome) = &mut run.result else {
        panic!()
    };
    let SummaryOutcome::Summary(summary) = outcome.as_mut() else {
        panic!()
    };
    summary.facts.reporting_complete = Some(true);
    summary.facts.test_cases = summary.facts.warnings.clone();
    summary.facts.warnings = Some(vec![]);
    summary.facts.files = Some(Default::default());
    let text = RunResultText::prepare(&run, None, &[]);
    assert_eq!(text.summary.executed_tc_count, "1");
    assert_eq!(text.summary.reporting_complete, "참(true)");
    assert_eq!(text.summary.warnings_count, "0");
    assert_eq!(text.summary.test_cases, ["\"fake warning\""]);
    assert_eq!(
        text.summary.files_notice,
        "이름별 존재 관찰(종류 추정 안 함)"
    );
    assert!(text.summary.files.is_empty());
    assert_ne!(text.summary.files_notice, NOT_PROVIDED);
    assert_eq!(optional(Some("")), "");
    assert_eq!(optional(None), "제공 안 됨");
}
