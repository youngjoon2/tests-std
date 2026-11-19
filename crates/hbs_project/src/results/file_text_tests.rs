#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use futures::FutureExt;
use gpui::TestAppContext;
use hbs_catalog::ContractId;
use hbs_hilbench::{
    Query, Reply, ResultHeader, SourceLocatorAvailability, SourceLocatorCapability,
};
use hbs_rpc::{Exit, Message, Output};
use serde_json::json;

fn message(data: &str) -> Message {
    Message::parse(json!({"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":format!(r#"{{"schema_version":1,"ok":true,"data":{data}}}"#)}]}}).to_string().as_bytes()).unwrap()
}
fn raw_data(data: &str) -> RawJson {
    let StartOutcome::Started(job) = StartOutcome::decode(&message(&format!(
        r#"{{"job_id":"FAKE","status":"running","raw":{data}}}"#
    ))) else {
        panic!()
    };
    job.data
}
fn distinct(values: impl IntoIterator<Item = String>) {
    let values: Vec<_> = values.into_iter().collect();
    assert!(values.iter().all(|s| !s.is_empty()));
    let unique: std::collections::BTreeSet<_> = values.iter().collect();
    assert_eq!(unique.len(), values.len());
}

#[test]
fn every_file_limitation_line_kind_and_contract_status_has_distinct_words() {
    let limits = [
        ResultLimitation::InputCorrespondenceUnknown,
        ResultLimitation::ReportingCompletenessUnknown,
        ResultLimitation::NoRows,
        ResultLimitation::ShapeErrorsPresent,
        ResultLimitation::BrokenLinesPresent,
        ResultLimitation::OpenQuoteAtEnd,
        ResultLimitation::NonRowLinesPresent,
        ResultLimitation::CsvConventionsUnverified,
    ];
    distinct(limits.map(|v| limitation_text(v).to_string()));
    let kinds = [
        ResultLineKind::Header,
        ResultLineKind::Row,
        ResultLineKind::Unbound,
        ResultLineKind::Broken,
        ResultLineKind::NonRow(ResultNonRow::Blank),
        ResultLineKind::NonRow(ResultNonRow::CommentLike),
        ResultLineKind::NonRow(ResultNonRow::WhitespaceOnly),
    ];
    distinct(kinds.map(|v| line_kind_text(v).to_string()));
    distinct(
        [
            ContractStatus::DocumentedUnverified,
            ContractStatus::AssumedUnverified,
            ContractStatus::ProposedUnverified,
        ]
        .map(|s| contract("HC-225", s).status.to_string()),
    );
    assert_eq!(
        contract("HC-225", ContractStatus::ProposedUnverified).status,
        "제안 · 연동 미검증"
    );
}

#[test]
fn locator_routes_cover_all_reported_reasons_without_debug() {
    let reasons = [
        SourceLocatorUnavailable::CapabilityAbsent,
        SourceLocatorUnavailable::NotObject,
        SourceLocatorUnavailable::Missing("FAKE-path".into()),
        SourceLocatorUnavailable::DuplicateKey("FAKE-key".into()),
        SourceLocatorUnavailable::WrongType {
            path: "FAKE-field".into(),
            problem: ShapeProblem::ExpectedArray,
        },
        SourceLocatorUnavailable::UnknownSchema(raw_data("1e-10")),
        SourceLocatorUnavailable::NotAttached(SourceLocatorPlace::Results),
        SourceLocatorUnavailable::InvalidRaw(ErrorKind::InvalidJson {
            detail: "FAKE parse detail".into(),
        }),
    ];
    let texts = reasons.map(|r| route_text(&LinkRoute::Lookup(LocatorUnavailable::Reported(r))));
    assert!(texts[2].ends_with("필수 값 제공 안 됨: FAKE-path"));
    assert!(texts[3].ends_with("겹친 키: FAKE-key"));
    assert!(texts[4].ends_with("FAKE-field · 배열이 필요함"));
    assert!(texts[5].contains("이 버전이 모르는 값") && texts[5].contains("1e-10"));
    assert!(texts[6].ends_with("결과 위치를 알리지 않음"));
    assert!(texts[7].ends_with("JSON 오류: FAKE parse detail"));
    distinct(texts);
    assert_eq!(
        route_text(&LinkRoute::SourceLocator),
        "SourceLine과 해시로 행 잇기(P4, 연동 미검증)"
    );
    assert_eq!(
        route_text(&LinkRoute::Lookup(
            LocatorUnavailable::CapabilitiesNotProvided
        )),
        "TC#/Sequence/Command로 행 찾기: capabilities 제공 안 됨"
    );
}

#[test]
fn hash_absence_and_all_twelve_unlinked_reasons_keep_the_cause() {
    let missing = [
        HashMissing::NotProvided,
        HashMissing::SummaryAbsent,
        HashMissing::SummaryUnavailable,
        HashMissing::SummaryResponseMissing,
        HashMissing::SummaryJobMissing,
        HashMissing::SummaryInvalidMessage,
        HashMissing::SummaryFailed,
    ];
    assert_eq!(
        missing.map(hash_missing_text),
        [
            "해시 제공 안 됨",
            "요약 아직 없음",
            "요약 사용 불가",
            "요약 응답 원문 제공 안 됨",
            "요약의 조회 job 제공 안 됨",
            "요약 메시지 해석 오류",
            "요약 응답 실패"
        ]
    );
    distinct(missing.map(|r| hash_text(&HashStatus::Missing(r))));
    let parse_error = hbs_doc::Document::parse(b"\xff").unwrap_err();
    let reasons = [
        Unlinked::InvalidSource(parse_error),
        Unlinked::HashMissing(HashMissing::SummaryFailed),
        Unlinked::HashMismatch,
        Unlinked::HashNotAssessed,
        Unlinked::SourceLineMissing,
        Unlinked::InvalidSourceLine,
        Unlinked::SourceLineOutOfRange,
        Unlinked::SourceLineNotData(LineKind::Header),
        Unlinked::LocationMissing,
        Unlinked::TextDiagnostic,
        Unlinked::ResultShapeErrors,
        Unlinked::ResultNonRow(ResultLineKind::Unbound),
    ];
    let texts = reasons.each_ref().map(unlinked_text);
    assert_eq!(
        &texts[2..],
        [
            "잇지 못함: 실행 당시 바이트의 해시 다름",
            "잇지 못함: 해시 확인 안 함",
            "잇지 못함: SourceLine 제공 안 됨",
            "잇지 못함: SourceLine 형식 오류",
            "잇지 못함: SourceLine 범위 밖",
            "잇지 못함: SourceLine이 데이터 행 아님 · 머리",
            "잇지 못함: TC#/Sequence 위치 제공 안 됨",
            "잇지 못함: 위치 없는 문자열 진단",
            "잇지 못함: RESULT 형태 오류",
            "잇지 못함: RESULT 줄 종류 · 역할 없음"
        ]
    );
    distinct(texts);
}

#[test]
fn invalid_source_line_and_internal_link_failure_are_separate_from_shape_errors() {
    let file = ResultFile::parse(b"", ResultHeader::Original).unwrap();
    let problem = ResultLineProblem::InvalidSourceLine {
        span: Span { start: 12, end: 17 },
        evidence: file.evidence.clone(),
    };
    assert_eq!(
        problem_text(&problem),
        "SourceLine 형식 오류: 바이트 12..17"
    );
    let reason = ResultReason::LineProblem { line: 9, problem };
    assert_eq!(
        text::reason_text(&reason),
        "물리 줄 9: SourceLine 형식 오류: 바이트 12..17"
    );
    let error = ContractId::new("FAKE_BAD").unwrap_err();
    let selection = SelectedResultText::prepare(
        std::path::Path::new("C:/FAKE/result.csv"),
        &ResultFileState::LinkFailed(error.clone()),
    );
    assert_eq!(selection.kind, ResultFileDisplay::LinkFailed);
    assert_eq!(selection.status, format!("RESULT 내부 연결 오류: {error}"));
    assert_eq!(
        text::reason_text(&ResultReason::LinkFailed(error)),
        selection.status
    );
    assert!(selection.file.is_none());
    let truncated = ResultShapeError {
        kind: ResultShapeProblem::InvalidUtf8 {
            valid_up_to: 3,
            error_len: None,
        },
        evidence: file.evidence,
    };
    assert_eq!(
        shape_text(&truncated),
        "RESULT UTF-8 아님: 위치 3 · 끝에서 끊긴 바이트"
    );
}

#[gpui::test]
fn source_line_links_hash_raw_and_incomplete_lookups_are_prepared(cx: &mut TestAppContext) {
    let Reply::Capabilities(caps) = Query::Capabilities
        .decode(&Output {
            stdout:
                br#"{"schema":1,"features":{"source_locator":{"schema":1,"attached":["results"]}}}"#
                    .to_vec(),
            stderr: vec![],
            exit: Exit { code: Some(0) },
        })
        .unwrap()
    else {
        panic!()
    };
    let availability = SourceLocatorAvailability::assess(&caps);
    let mut run = crate::results::test_support::record("error", None);
    run.summary_evidence.response = Some(message(r#"{"script_sha256":"d2f2c63e6533dddd2edf30cfd3642507938f033973e849ef7f1def46585f2e58"}"#).raw().into());
    let task = rowlink::link_results(&cx.background_executor, rowlink::ResultLinkRequest {
        run: Arc::new(run), availability: Some(availability), current: None,
        result_bytes: Arc::from(b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine\n1,1,DIFFERENT,,,fake,Executed=No,Fail,FAKE_REASON,5\n".as_slice()),
    });
    cx.run_until_parked();
    let mut links = task.now_or_never().unwrap().unwrap();
    let text = ResultFileText::prepare(&links);
    assert_eq!(
        text.hash,
        "해시 같음(연동 미검증): \"d2f2c63e6533dddd2edf30cfd3642507938f033973e849ef7f1def46585f2e58\""
    );
    let PartText::Line(line) = &text.parts[1] else {
        panic!()
    };
    assert_eq!(line.source_line, "5");
    assert_eq!(
        line.link,
        "SourceLine으로 이은 행 · 다른 열: Command · 없는 열: 없음"
    );
    let RowLink::SourceLine { row, .. } = links.links[1].as_ref().unwrap() else {
        panic!()
    };
    assert_eq!(
        row_link_text(&RowLink::SourceLine {
            row: *row,
            different: vec![],
            unavailable: vec![Column::Tc]
        }),
        "SourceLine으로 이은 행 · 다른 열: 없음 · 없는 열: TC#"
    );
    let HashStatus::Same(hash) = &links.hash else {
        panic!()
    };
    links.hash = HashStatus::Different(hash.clone());
    assert!(
        ResultFileText::prepare(&links)
            .hash
            .starts_with("해시 다름: \"d2f2c")
    );
    let document = hbs_doc::Document::parse(
        b"TC#,Sequence,Command,Params,WindowTime,Description\n?,1,Fake,,,FAKE\n1,1,Fake,,,FAKE\n",
    )
    .unwrap();
    let index = document.lookup_index();
    let incomplete = RowLink::Lookup(index.lookup(hbs_doc::ExternalReference {
        tc: "1",
        sequence: "1",
        command: Some("Fake"),
    }));
    assert_eq!(
        row_link_text(&incomplete),
        "불완전: 미확정 행 1개 · 부분 관찰 이은 행"
    );
    let unresolved = RowLink::Lookup(index.lookup(hbs_doc::ExternalReference {
        tc: "?",
        sequence: "1",
        command: Some("Fake"),
    }));
    assert_eq!(row_link_text(&unresolved), "불완전: 참조의 값 미확정");
    // Explicit construction covers the future reported route without requiring
    // the result service to infer capabilities from a different executable.
    links.availability = Some(SourceLocatorAvailability {
        raw: None,
        result: Ok(SourceLocatorCapability { attached: vec![] }),
    });
    links.route = LinkRoute::Lookup(LocatorUnavailable::Reported(
        SourceLocatorUnavailable::CapabilityAbsent,
    ));
    assert!(
        ResultFileText::prepare(&links)
            .route
            .ends_with("source_locator capability 제공 안 됨")
    );
}
