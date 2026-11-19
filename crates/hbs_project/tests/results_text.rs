#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Render-equivalent reads use prepared strings and model/pure-layer branches.
use futures::FutureExt;
use gpui::TestAppContext;
use hbs_project::{FileError, FileErrorKind, results::*, run::*};
use std::sync::Arc;
#[allow(dead_code)]
#[path = "../fixtures/results.rs"]
mod fixture;

fn prepare(cx: &TestAppContext, run: RunRecord, input: ResultInput) -> RunResult {
    let task = prepare_result(&cx.background_executor, Arc::new(run), input, None);
    cx.run_until_parked();
    task.now_or_never().unwrap()
}
fn bytes(bytes: &[u8]) -> ResultInput {
    ResultInput::Bytes {
        path: "C:/FAKE-results/selected.csv".into(),
        bytes: Arc::from(bytes),
    }
}
fn file(result: &RunResult) -> &ResultFileText {
    result.text.result.as_ref().unwrap().file.as_ref().unwrap()
}
fn line(file: &ResultFileText, index: usize) -> &LineText {
    let PartText::Line(line) = &file.parts[index] else {
        panic!("line expected")
    };
    line
}

#[gpui::test]
fn prepared_stages_keep_original_numbers_booleans_json_and_evidence(cx: &mut TestAppContext) {
    // Document 05 sections 4-7, HC-120/126/220/224/225: facts, not a verdict.
    let result = prepare(
        cx,
        fixture::record(fixture::CANCELLED, Some(fixture::PASSED_ZERO)),
        bytes(fixture::RESULT),
    );
    let text = &result.text;
    assert!(matches!(
        text.stages(),
        [
            TextStage::Job(_),
            TextStage::Summary(_),
            TextStage::Result(Some(_)),
            TextStage::Timing(_),
            TextStage::Evidence(_)
        ]
    ));
    assert_eq!(text.job.status, "job 상태: cancelled");
    assert_eq!(text.job.class_text, "terminal");
    assert_eq!(text.job.terminal_observed, "terminal 조회 관측 있음");
    assert_eq!(text.job.exit_code, "-0");
    assert_eq!(text.job.error, "제공 안 됨");
    assert_eq!(text.job.cancel, "취소 요청 안 함");
    assert_eq!(text.job.cancel_evidence.arguments, "제공 안 됨");
    assert_eq!(text.job.cancel_evidence.response, "제공 안 됨");
    assert_eq!(text.job.cancel_evidence.detail, "제공 안 됨");
    assert_eq!(text.summary.status, "요약 받음: 종합 판정 아님");
    assert_eq!(text.summary.passed, "참(true)");
    assert_eq!(text.summary.executed_tc_count, "0");
    assert_eq!(text.summary.command_results, "[1,2,3]");
    assert_eq!(
        text.summary.command_results_notice,
        "command_results 원문(TC 수가 아님)"
    );
    assert_eq!(text.summary.reporting_complete, "거짓(false)");
    assert_eq!(text.summary.warnings_count, "1");
    assert_eq!(text.summary.warnings, ["\"fake warning\""]);
    assert_eq!(text.summary.run_raw, r#"{"passed":true}"#);
    assert!(text.summary.data.contains("1e-10"));
    assert_eq!(
        text.summary.disagreement.as_deref(),
        Some("어긋남: job 상태 cancelled · run.passed 참(true)")
    );
    assert_eq!(
        text.summary.evidence.response.as_bytes(),
        fixture::PASSED_ZERO
    );
    assert_eq!(text.summary.evidence.arguments, "제공 안 됨");
    assert_eq!(text.summary.evidence.detail, "제공 안 됨");
    assert!(Arc::ptr_eq(&text.summary.files, &text.evidence.files));
    assert_eq!(
        text.evidence
            .files
            .iter()
            .map(|f| (f.name.as_str(), f.existence, f.raw.as_str()))
            .collect::<Vec<_>>(),
        [
            ("fake_absent", "없음", r#"{"exists":false}"#),
            ("fake_present", "있음", r#"{"exists":true}"#),
            ("fake_unknown", "모름", "{}")
        ]
    );
    assert_eq!(text.timing.notice, "미확인(받는 길 없음)");
    assert_eq!(
        text.timing.unavailable,
        "TIMING: 받는 길 없음(HC-216, 연동 미검증)"
    );
    assert_eq!(
        text.evidence.unavailable,
        [
            "TRACE: 받는 길 없음(HC-216, 연동 미검증)",
            "snapshots: 받는 길 없음(HC-216, 연동 미검증)",
            "BLF: 받는 길 없음(HC-216, 연동 미검증)"
        ]
    );
    let selection = text.result.as_ref().unwrap();
    assert_eq!(selection.status, "RESULT 읽음");
    assert_eq!(selection.path, "C:/FAKE-results/selected.csv");
    assert_eq!(
        selection.association_notice,
        "사용자가 이 실행의 결과로 고름(연결 미검증)"
    );
    let row = line(file(&result), 1);
    assert_eq!(row.link, "모호: 후보 2개");
    assert_eq!(row.cells[6].raw, "Executed=No");
    assert_eq!(row.cells[8].raw, "FAKE_REASON");
    assert_eq!(
        row.raw.as_bytes(),
        &fixture::RESULT[fixture::HEADER_ONLY.len()..]
    );
    for reason in &text.reasons {
        assert!(!reason.description.is_empty());
        assert!(!reason.source_text.is_empty());
        for invented in ["PASS", "성공", "완료"] {
            assert!(!reason.description.contains(invented));
        }
    }
}

#[gpui::test]
fn missing_values_unknown_status_and_terminal_start_are_distinct(cx: &mut TestAppContext) {
    let failed = prepare(
        cx,
        fixture::record(fixture::ERROR, Some(fixture::FAILED_MISSING)),
        ResultInput::NotChosen,
    );
    assert_eq!(failed.text.job.exit_code, "987654321012345678901234567890");
    assert_eq!(failed.text.job.error, r#"{"fake_error":"unchanged"}"#);
    assert_eq!(failed.text.summary.passed, "거짓(false)");
    assert_eq!(failed.text.summary.executed_tc_count, "제공 안 됨");
    assert_eq!(failed.text.summary.reporting_complete, "제공 안 됨");
    assert_eq!(failed.text.summary.warnings_count, "제공 안 됨");
    assert_eq!(failed.text.summary.files_notice, "제공 안 됨");
    assert_eq!(failed.text.result_status, "RESULT 고르지 않음");
    let empty = prepare(
        cx,
        fixture::record(fixture::ERROR, Some(fixture::EMPTY)),
        ResultInput::NotChosen,
    );
    assert_eq!(empty.text.summary.passed, "제공 안 됨");
    assert_eq!(empty.text.summary.command_results, "제공 안 됨");
    assert_eq!(empty.text.summary.data, "{}");
    let unknown = prepare(
        cx,
        fixture::record(fixture::UNKNOWN, None),
        ResultInput::NotChosen,
    );
    assert_eq!(
        unknown.text.job.status,
        "이 버전이 모르는 job 상태: fake_future_state"
    );
    assert_eq!(unknown.text.job.class_text, "이 버전이 모르는 값");
    let absent = prepare(cx, fixture::without_status(), ResultInput::NotChosen);
    assert_eq!(absent.text.job.status, "job 상태 제공 안 됨");
    assert_eq!(absent.text.job.class_text, "제공 안 됨");
    assert_eq!(absent.text.job.exit_code, "제공 안 됨");
    let terminal = prepare(cx, fixture::terminal_start_only(), ResultInput::NotChosen);
    assert_eq!(terminal.text.job.class_text, "terminal");
    assert_eq!(
        terminal.text.job.terminal_observed,
        "terminal 조회 관측 없음"
    );
    assert_eq!(terminal.text.job.exit_code, "제공 안 됨");
}

#[gpui::test]
fn every_summary_observation_and_cancel_scene_has_human_text(cx: &mut TestAppContext) {
    for (run, expected) in fixture::summary_states().into_iter().zip([
        "요약 요청 전",
        "요약 응답을 기다리는 중",
        "이전 요약 시도: 다시 보내지 않음",
        "실행 도구 제공 안 됨",
        "요약 받음: 종합 판정 아님",
        "요약을 찾지 못함: not_found — fake absent",
        "요약 요청 거절: fake_future_code — fake rejected",
        "요약 결과 불명",
    ]) {
        assert_eq!(
            prepare(cx, run, ResultInput::NotChosen).text.summary.status,
            expected
        );
    }
    for (run, expected) in fixture::observation_records().into_iter().zip([
        "관찰 멈춤",
        "관찰 중",
        "job을 찾지 못함: FAKE_CODE —  FAKE missing ",
        "terminal 관측",
    ]) {
        assert_eq!(
            prepare(cx, run, ResultInput::NotChosen)
                .text
                .job
                .observation,
            expected
        );
    }
    for (reply, expected) in [
        (
            Some(fixture::EMPTY),
            "취소 요청 수락: terminal 조회로 끝을 확인",
        ),
        (
            Some(fixture::REJECTED),
            "취소 요청 거절: fake_future_code — fake rejected",
        ),
        (
            Some(fixture::INVALID_ENVELOPE),
            "취소 요청의 결과 불명: 다시 보내지 않음",
        ),
        (None, "취소를 시도했으나 결과 없음: 다시 보내지 않음"),
    ] {
        let result = prepare(cx, fixture::cancel_record(reply), ResultInput::NotChosen);
        assert_eq!(result.text.job.cancel, expected);
        assert_eq!(
            result.text.job.cancel_evidence.arguments,
            r#"{"FAKE":" exact "}"#
        );
        assert_eq!(result.text.job.cancel_evidence.detail, "FAKE cancel detail");
        assert_eq!(
            result.text.job.cancel_evidence.response,
            reply
                .map(|r| std::str::from_utf8(r).unwrap())
                .unwrap_or("제공 안 됨")
        );
    }
}

#[gpui::test]
fn file_parts_problems_shapes_and_link_counts_are_ready_to_render(cx: &mut TestAppContext) {
    let mixed = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::MIXED_LINES),
    );
    let file = file(&mixed);
    assert_eq!(
        (line(file, 0).kind, line(file, 0).kind_text),
        (ResultLineDisplay::Header, "머리")
    );
    assert_eq!(
        (line(file, 1).kind, line(file, 1).kind_text),
        (ResultLineDisplay::Blank, "데이터 아님: 빈 줄")
    );
    assert_eq!(
        (line(file, 2).kind, line(file, 2).kind_text),
        (ResultLineDisplay::CommentLike, "데이터 아님: 주석 같은 줄")
    );
    assert_eq!(
        (line(file, 3).kind, line(file, 3).kind_text),
        (ResultLineDisplay::WhitespaceOnly, "데이터 아님: 공백뿐")
    );
    assert_eq!(
        (line(file, 4).kind, line(file, 4).kind_text),
        (ResultLineDisplay::Row, "데이터")
    );
    assert_eq!(line(file, 4).link, "모호: 후보 2개");
    assert_eq!(line(file, 5).link, "이은 행");
    assert_eq!(line(file, 5).cells[6].raw, "\"FAKE quoted\"");
    assert_eq!(line(file, 6).link, "슬롯만: 행 1개");
    assert_eq!(line(file, 7).link, "찾지 못함");
    assert_eq!(
        (line(file, 8).kind, line(file, 8).kind_text),
        (ResultLineDisplay::Broken, "깨짐")
    );
    assert_eq!(line(file, 8).problems, ["열 수 다름: 기대 9 · 실제 2"]);
    assert!(
        line(file, 9)
            .problems
            .iter()
            .any(|v| v.contains("CSV 문제: 바이트") && v.contains("CSV 인용 위치 오류"))
    );
    assert!(
        line(file, 9)
            .cells
            .iter()
            .any(|c| c.interpretation == "해석하지 못한 칸")
    );
    assert!(
        mixed
            .text
            .reasons
            .iter()
            .any(|r| r.description == "물리 줄 9: 열 수 다름: 기대 9 · 실제 2")
    );
    assert_eq!(
        file.route,
        "TC#/Sequence/Command로 행 찾기: capabilities 제공 안 됨"
    );
    assert_eq!(
        file.route_limitation,
        "hilbench가 같은 바이트를 읽었는지 확인할 수 없다(P4 없음)"
    );
    assert_eq!(file.hash, "해시 사용 안 함");
    assert_eq!(file.current, "지금 문서 제공 안 됨: 실행 당시 행만");
    assert_eq!(
        file.encoding,
        "UTF-8만 읽음(제안, 연동 미검증); 비 UTF-8은 변환하지 않음"
    );
    assert!(
        file.contracts
            .iter()
            .any(|c| c.id == "HC-225" && c.status.contains("연동 미검증"))
    );
    assert!(!file.link_contracts.is_empty());
    let unbound = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::UNBOUND),
    );
    assert!(
        super_file(&unbound)
            .parts
            .iter()
            .any(|p| matches!(p, PartText::Line(l) if l.kind == ResultLineDisplay::Unbound))
    );
    assert!(
        super_file(&unbound)
            .shape_errors
            .iter()
            .any(|s| s.contains("머리 다름") && s.contains("기대 TC# · 실제 FAKE"))
    );
}
fn super_file(result: &RunResult) -> &ResultFileText {
    file(result)
}

#[gpui::test]
fn bom_non_utf8_missing_header_open_quote_and_read_errors_preserve_facts(cx: &mut TestAppContext) {
    let bom = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::BOM_CRLF),
    );
    assert!(matches!(
        file(&bom).parts[0],
        PartText::Bom {
            description: "BOM(원본 보존)",
            ..
        }
    ));
    assert!(line(file(&bom), 2).raw.ends_with("\r\n"));
    let invalid = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::NON_UTF8),
    );
    assert!(file(&invalid).parts.iter().any(|p| matches!(p, PartText::Undecoded { description, .. } if description.contains("변환하지 않음"))));
    assert_eq!(
        file(&invalid).shape_errors,
        ["RESULT UTF-8 아님: 위치 3 · 오류 1바이트"]
    );
    let header = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::HEADER_ONLY),
    );
    assert!(file(&header).limitations.contains(&"RESULT 데이터 행 없음"));
    let absent = prepare(cx, fixture::record(fixture::RUNNING, None), bytes(b""));
    assert!(
        file(&absent)
            .shape_errors
            .contains(&"RESULT 머리 없음".into())
    );
    let open = prepare(
        cx,
        fixture::record(fixture::RUNNING, None),
        bytes(fixture::OPEN_QUOTE),
    );
    assert!(
        file(&open)
            .limitations
            .contains(&"파일 끝까지 닫히지 않은 CSV 인용(잘림 여부 미확정)")
    );
    for (input, expected) in [
        (
            ResultInput::Reading("C:/FAKE-results/selected.csv".into()),
            "RESULT 읽는 중",
        ),
        (
            fixture::read_error(FileErrorKind::Missing),
            "파일 처리 실패: fake read · C:/FAKE-results/selected.csv · 파일 없음",
        ),
        (
            fixture::read_error(FileErrorKind::TooLarge {
                size: 17,
                limit: 16,
            }),
            "파일 처리 실패: fake read · C:/FAKE-results/selected.csv · 파일 크기 한도 초과: 17바이트 · 한도 16바이트",
        ),
    ] {
        assert_eq!(
            prepare(cx, fixture::record(fixture::RUNNING, None), input)
                .text
                .result_status,
            expected
        );
    }
}

#[gpui::test]
fn ten_thousand_result_lines_share_prepared_text_across_job_publications(cx: &mut TestAppContext) {
    let mut big = fixture::HEADER_ONLY.to_vec();
    for _ in 0..10_000 {
        big.extend_from_slice(b"1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n");
    }
    let first = prepare(cx, fixture::record(fixture::RUNNING, None), bytes(&big));
    let selected = first.selected.clone().unwrap();
    let text = first.text.result.clone().unwrap();
    assert_eq!(text.file.as_ref().unwrap().parts.len(), 10_001);
    for job in [
        fixture::UNKNOWN,
        fixture::RUNNING,
        fixture::ERROR,
        fixture::CANCELLED,
    ] {
        let next = prepare(
            cx,
            fixture::record(job, None),
            ResultInput::Retained(selected.clone()),
        );
        assert!(Arc::ptr_eq(&text, next.text.result.as_ref().unwrap()));
        assert_eq!(next.text.reasons.len(), next.reasons.len());
    }
}

#[test]
fn request_errors_and_model_labels_are_distinct_and_not_debug() {
    let errors = [
        ResultRequestError::MissingRun(RunId(1)),
        ResultRequestError::NotChosen(RunId(1)),
        ResultRequestError::NoReadBytes(RunId(1)),
        ResultRequestError::Superseded,
        ResultRequestError::WrongModel,
        ResultRequestError::ServiceClosed,
    ];
    assert_eq!(
        errors.map(|v| v.to_string()),
        [
            "실행 기록 없음: 1",
            "RESULT 고르지 않음: 실행 1",
            "읽은 RESULT 바이트 없음: 실행 1",
            "나중 RESULT 요청에 밀림",
            "다른 실행 모델의 RESULT 응답",
            "실행 서비스가 닫힘"
        ]
    );
    assert_eq!(
        [
            JobClass::NotProvided,
            JobClass::Active,
            JobClass::Terminal,
            JobClass::Unknown
        ]
        .map(JobClass::text),
        ["제공 안 됨", "active", "terminal", "이 버전이 모르는 값"]
    );
    assert_eq!(
        [
            ReasonSource::Integration,
            ReasonSource::Job,
            ReasonSource::Summary,
            ReasonSource::RetrievalContract,
            ReasonSource::UserSelection,
            ReasonSource::Result,
            ReasonSource::RowLink
        ]
        .map(ReasonSource::text),
        [
            "연동",
            "Job",
            "Summary",
            "받는 길의 계약",
            "사용자 선택",
            "Result",
            "행 잇기"
        ]
    );
    assert_eq!(
        [
            SummaryAbsence::BeforeSummary,
            SummaryAbsence::Requested,
            SummaryAbsence::PreviousAttempt,
            SummaryAbsence::Unavailable,
            SummaryAbsence::NotFound,
            SummaryAbsence::Envelope,
            SummaryAbsence::Failed
        ]
        .map(SummaryAbsence::text),
        [
            "요약 요청 전",
            "요약 응답을 기다리는 중",
            "이전 요약 시도: 다시 보내지 않음",
            "요약 사용 불가",
            "요약을 찾지 못함",
            "요약 요청 거절",
            "요약 결과 불명"
        ]
    );
}
