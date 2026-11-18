//! Public model boundary, no filesystem, process, production assembly, or window.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use futures::FutureExt;
use gpui::TestAppContext;
use hbs_doc::{Document, IndexedRowLookup};
use hbs_project::{FileError, FileErrorKind, results::*, rowlink::*, run::*};
use std::sync::Arc;

#[path = "../fixtures/results.rs"]
pub mod fixture;

fn prepare(cx: &TestAppContext, run: RunRecord, input: ResultInput) -> RunResult {
    let task = prepare_result(&cx.background_executor, Arc::new(run), input, None);
    cx.run_until_parked();
    task.now_or_never().unwrap()
}
fn bytes(value: &[u8]) -> ResultInput {
    ResultInput::Bytes {
        path: "C:/FAKE-results/selected.csv".into(),
        bytes: Arc::from(value),
    }
}
fn links(result: &RunResult) -> &ResultLinks {
    let ResultFileState::Read(links) = &result.selected.as_ref().unwrap().state else {
        panic!("expected read")
    };
    links
}

#[gpui::test]
fn ordered_stages_keep_independent_original_facts(cx: &mut TestAppContext) {
    // Document 05 section 5 L68-76: order and distinct aggregation units.
    let mut run = fixture::record(fixture::CANCELLED, Some(fixture::PASSED_ZERO));
    run.cancel_attempted = true;
    run.cancel_outcome = Some(CancelOutcome::decode(
        &ResultMessage::parse(fixture::EMPTY).unwrap(),
    ));
    run.cancel_evidence.detail = Some("fake cancellation attempted".into());
    let result = prepare(cx, run, bytes(fixture::RESULT));
    assert_eq!(result.notice(), "MCP mock 결과(실장비 결과 아님)");
    assert_eq!(result.input().report.as_deref(), Some("fake-report-input"));
    let stages = result.stages();
    assert!(matches!(stages[0].value, StageValue::Job(_)));
    assert!(matches!(stages[1].value, StageValue::Summary(_)));
    assert!(matches!(stages[2].value, StageValue::Result(Some(_))));
    let StageValue::Timing(timing) = stages[3].value else {
        panic!()
    };
    assert_eq!(timing.notice(), "미확인(받는 길 없음)");
    assert_eq!(timing.unavailable.kind, ContentKind::Timing);
    let StageValue::Evidence(evidence) = stages[4].value else {
        panic!()
    };
    let files = evidence.files.unwrap();
    assert_eq!(files["fake_absent"].exists, Some(false));
    assert_eq!(files["fake_unknown"].exists, None);
    assert_eq!(files["fake_present"].exists, Some(true));
    assert!(
        evidence
            .contents
            .iter()
            .all(|v| v.reason == ContentUnavailableReason::NoRetrievalToolAssumed)
    );
    assert_eq!(result.job().status.unwrap().raw, "cancelled");
    assert_eq!(result.job().class, JobClass::Terminal);
    assert_eq!(result.job().observed_exit_code, Some("-0"));
    assert!(result.job().cancel_attempted);
    assert!(
        matches!(result.job().cancel_outcome, Some(CancelOutcome::Accepted { data }) if data.as_str() == "{}")
    );
    let summary = result.summary();
    let facts = summary.facts().unwrap();
    assert_eq!(facts.reported_passed(), Some(true));
    assert_eq!(facts.executed_tc_count(), Some(0));
    assert_eq!(facts.command_results.as_ref().unwrap().as_str(), "[1,2,3]");
    assert_eq!(facts.reporting_complete, Some(false));
    assert_eq!(
        facts.warnings.as_ref().unwrap()[0].as_str(),
        "\"fake warning\""
    );
    assert!(facts.data.as_str().contains("1e-10"));
    assert_eq!(summary.disagreement.unwrap().job_status.raw, "cancelled");
    let file = &links(&result).file;
    let values = file
        .parts
        .iter()
        .find_map(|part| match part {
            ResultPart::Line(line) => line.values(),
            _ => None,
        })
        .unwrap();
    // HC-126, HC-225: these three strings are not verdict categories.
    assert_eq!(
        (values.result, values.reason_code, values.details),
        ("Fail", "FAKE_REASON", "Executed=No")
    );
    assert!(result.reasons.iter().any(|r| matches!(
        r,
        ResultReason::SummaryLimitation(SummaryLimitation::NoExecutedTestCases)
    )));
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r, ResultReason::SummaryDisagreement(_)))
    );
}

#[gpui::test]
fn later_stages_include_nonterminal_and_every_summary_absence(cx: &mut TestAppContext) {
    let mut runs = vec![
        fixture::record(fixture::RUNNING, None),
        fixture::summary_unavailable(),
    ];
    for state in [ResultState::Requested, ResultState::PreviousAttempt] {
        let mut run = fixture::record(fixture::UNKNOWN, None);
        run.result = state;
        runs.push(run);
    }
    for raw in [fixture::NOT_FOUND, fixture::REJECTED, fixture::INVALID] {
        runs.push(fixture::record(fixture::ERROR, Some(raw)));
    }
    let expected = [
        SummaryAbsence::BeforeSummary,
        SummaryAbsence::Unavailable,
        SummaryAbsence::Requested,
        SummaryAbsence::PreviousAttempt,
        SummaryAbsence::NotFound,
        SummaryAbsence::Envelope,
        SummaryAbsence::Failed,
    ];
    for (run, absence) in runs.into_iter().zip(expected) {
        let result = prepare(cx, run, bytes(fixture::RESULT));
        assert!(
            result
                .reasons
                .iter()
                .any(|r| matches!(r, ResultReason::SummaryAbsent(value) if *value == absence))
        );
        assert!(matches!(
            result.stages()[2].value,
            StageValue::Result(Some(_))
        ));
        for stage in &result.stages()[2..] {
            assert!(stage.preceding.summary.unwrap().facts().is_none());
            assert_eq!(stage.preceding.job.unwrap().class, result.job().class);
        }
        assert!(!result.reasons.is_empty());
    }
    let result = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        ResultInput::NotChosen,
    );
    assert_eq!(result.job().class, JobClass::Active);
    assert!(!result.job().terminal_observed);
    assert_eq!(result.job().observed_exit_code, Some("0"));
    assert!(matches!(result.stages()[2].value, StageValue::Result(None)));
    let unknown = prepare(
        cx,
        fixture::record(fixture::UNKNOWN, None),
        ResultInput::NotChosen,
    );
    assert_eq!(unknown.job().class, JobClass::Unknown);
}

#[gpui::test]
fn missing_values_and_error_tokens_are_never_defaults(cx: &mut TestAppContext) {
    let result = prepare(
        cx,
        fixture::record(fixture::ERROR, Some(fixture::FAILED_MISSING)),
        ResultInput::NotChosen,
    );
    assert_eq!(
        result.job().observed_exit_code,
        Some("987654321012345678901234567890")
    );
    assert_eq!(
        result.job().error.unwrap().as_str(),
        r#"{"fake_error":"unchanged"}"#
    );
    let summary = result.summary();
    let facts = summary.facts().unwrap();
    assert_eq!(facts.reported_passed(), Some(false));
    assert_eq!(facts.executed_tc_count(), None);
    assert_eq!(facts.reporting_complete, None);
    assert_eq!(facts.files, None);
    assert_eq!(facts.warnings, None);
    assert!(facts.command_results.is_some());
    let empty = prepare(
        cx,
        fixture::record(fixture::CANCELLED, Some(fixture::EMPTY)),
        ResultInput::NotChosen,
    );
    assert_eq!(empty.summary().facts().unwrap().reported_passed(), None);
}

#[gpui::test]
fn limitations_keep_sources_original_errors_and_all_unavailable_content(cx: &mut TestAppContext) {
    let result = prepare(
        cx,
        fixture::record(fixture::CANCELLED, Some(fixture::PASSED_ZERO)),
        bytes(fixture::BROKEN),
    );
    let ResultState::Received(outcome) = &result.run.result else {
        panic!()
    };
    let SummaryOutcome::Summary(summary) = outcome.as_ref() else {
        panic!()
    };
    for limitation in &summary.limitations {
        assert!(
            result
                .reasons
                .iter()
                .any(|r| matches!(r, ResultReason::SummaryLimitation(v) if v == limitation))
        );
    }
    for item in summary.unavailable {
        assert!(
            result
                .reasons
                .iter()
                .any(|r| matches!(r, ResultReason::SummaryUnavailable(v) if *v == item))
        );
    }
    for limitation in &links(&result).file.limitations {
        assert!(
            result
                .reasons
                .iter()
                .any(|r| matches!(r, ResultReason::ResultLimitation(v) if v == limitation))
        );
    }
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r, ResultReason::LineProblem { line: 3, .. }))
    );
    assert!(
        result
            .reasons
            .iter()
            .any(|r| r.source() == ReasonSource::UserSelection)
    );
    assert!(result.reasons.iter().any(
        |r| matches!(r, ResultReason::RetrievalUnavailable(v) if v.kind == ContentKind::ResultRows)
    ));
    assert_eq!(
        result.selected.as_ref().unwrap().association_notice(),
        ASSOCIATION_NOTICE
    );
    let read = links(&result);
    assert!(matches!(
        read.route,
        LinkRoute::Lookup(LocatorUnavailable::CapabilitiesNotProvided)
    ));
    assert_eq!(read.route.limitation(), LOOKUP_LIMITATION);
    assert!(read.availability.is_none());
    assert!(
        result
            .reasons
            .iter()
            .any(|r| matches!(r, ResultReason::LocatorExecutableNotRecorded))
    );
}

#[gpui::test]
fn injected_header_utf8_reading_and_file_errors_keep_distinct_reasons(cx: &mut TestAppContext) {
    for (input, expected) in [
        (bytes(fixture::HEADER_ONLY), "header"),
        (bytes(fixture::NON_UTF8), "utf8"),
        (
            ResultInput::Reading("C:/FAKE-results/selected.csv".into()),
            "reading",
        ),
        (fixture::read_error(FileErrorKind::Missing), "missing"),
        (
            fixture::read_error(FileErrorKind::TooLarge {
                size: 17,
                limit: 16,
            }),
            "large",
        ),
    ] {
        let result = prepare(cx, fixture::record(fixture::RUNNING, None), input);
        assert!(!result.reasons.is_empty());
        match expected {
            "header" => assert!(
                links(&result)
                    .file
                    .limitations
                    .contains(&ResultLimitation::NoRows)
            ),
            "utf8" => {
                assert_eq!(links(&result).file.as_bytes(), fixture::NON_UTF8);
                assert!(matches!(
                    links(&result).file.shape_errors[0].kind,
                    ResultShapeProblem::InvalidUtf8 { valid_up_to: 3, .. }
                ));
                assert!(
                    result
                        .reasons
                        .iter()
                        .any(|r| matches!(r, ResultReason::ShapeError(_)))
                );
                assert!(
                    !links(&result)
                        .file
                        .limitations
                        .contains(&ResultLimitation::NoRows)
                );
            }
            "reading" => assert!(matches!(
                result.selected.as_ref().unwrap().state,
                ResultFileState::Reading
            )),
            "missing" => assert!(matches!(
                &result.selected.as_ref().unwrap().state,
                ResultFileState::ReadFailed(FileError {
                    kind: FileErrorKind::Missing,
                    ..
                })
            )),
            "large" => assert!(matches!(
                &result.selected.as_ref().unwrap().state,
                ResultFileState::ReadFailed(FileError {
                    kind: FileErrorKind::TooLarge { .. },
                    ..
                })
            )),
            _ => panic!(),
        }
    }
}

#[gpui::test]
fn links_keep_ambiguity_current_ids_and_explicit_relink_boundary(cx: &mut TestAppContext) {
    let current = Arc::new(Document::parse(fixture::SOURCE).unwrap());
    let task = prepare_result(
        &cx.background_executor,
        Arc::new(fixture::record(fixture::RUNNING, None)),
        bytes(fixture::RESULT),
        Some(current.clone()),
    );
    cx.run_until_parked();
    let first = task.now_or_never().unwrap();
    let read = links(&first);
    assert_eq!(read.source.current_state, CurrentDocument::SameBytes);
    let Some(RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous {
        candidates: rows, ..
    }))) = &read.links[1]
    else {
        panic!("expected two candidates")
    };
    assert_eq!(rows.len(), 2);
    for row in rows.iter() {
        let found = read.source.row(*row).unwrap();
        assert!(current.row(found.current_row.unwrap()).is_some());
        assert!([4, 5].contains(&found.physical_line));
    }
    let selected = first.selected.clone().unwrap();
    let refreshed = prepare(
        cx,
        fixture::record(fixture::ERROR, Some(fixture::FAILED_MISSING)),
        ResultInput::Retained(selected.clone()),
    );
    assert!(Arc::ptr_eq(&selected, refreshed.selected.as_ref().unwrap()));
    assert_eq!(refreshed.job().class, JobClass::Terminal);
    assert_eq!(
        refreshed.summary().facts().unwrap().reported_passed(),
        Some(false)
    );
    assert!(std::ptr::eq(links(&first), links(&refreshed)));
    let edited = Arc::new(
        Document::parse(b"TC#,Sequence,Command,Params,WindowTime,Description\n9,1,Fake,,,edited\n")
            .unwrap(),
    );
    let task = prepare_result(
        &cx.background_executor,
        first.run.clone(),
        bytes(fixture::RESULT),
        Some(edited),
    );
    cx.run_until_parked();
    assert_eq!(
        links(&task.now_or_never().unwrap()).source.current_state,
        CurrentDocument::DifferentBytes
    );
}
