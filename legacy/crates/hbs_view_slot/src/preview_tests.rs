// Assertions are intentionally fatal in these pure, headless presentation tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use hbs_doc::{Span, Uncertainty};
use hbs_plan::{EditSession, compare_edits};

const SOURCE: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,key=;zero=0;flag=false,100,old\n",
    "1,1,FakeAction,,300,other\n",
    "1,1,FakeExpect,,1000,last\n",
);

fn unchanged_impacts(document: &Document) -> EditImpacts {
    let session = EditSession::new(document.clone());
    let before = session.snapshot(None);
    compare_edits(&before, &session.snapshot(None))
}

#[test]
fn cell_rows_keep_physical_line_raw_and_decoded_text_without_trimming() {
    let document = Document::from_text(SOURCE);
    let row = document.rows()[0].id;
    let changes = vec![CellChange {
        row,
        column: Column::Description,
        before: "old".into(),
        after: "\"  새,\"\"한글\"\"  \"".into(),
        before_value: Ok("old".into()),
        after_value: Ok("  새,\"한글\"  ".into()),
    }];
    let rows = prepare_parts(true, &changes, &unchanged_impacts(&document), &document);
    // T105 decision 7 / interface 2 §14.3: raw and decoded are independent.
    assert!(rows.changed);
    assert_eq!(
        rows.rows[0].kind,
        PreviewRowKind::Cell {
            row,
            line: Some(2),
            column: Column::Description,
        }
    );
    assert_eq!(
        rows.rows[0].text.as_ref(),
        "줄 2 · Description · 원문 「old」 → 「\"  새,\"\"한글\"\"  \"」 · 해제 값 「old」 → 「  새,\"한글\"  」"
    );
}

#[test]
fn empty_zero_false_and_unresolved_decoded_values_remain_distinct() {
    // 문서 02 §2 L43: omission/empty/zero/false are never normalized.
    assert_eq!(decoded(&Ok(String::new())), "「」(빈 값)");
    assert_eq!(decoded(&Ok("key=".into())), "「key=」");
    assert_eq!(decoded(&Ok("key=0".into())), "「key=0」");
    assert_eq!(decoded(&Ok("key=false".into())), "「key=false」");
    assert_eq!(
        decoded(&Err(Uncertainty::UnclosedCsvQuote)),
        "미확정: CSV 인용이 닫히지 않음"
    );
}

#[test]
fn no_change_keeps_all_five_unknown_plan_impacts_and_their_reason() {
    let document = Document::from_text(SOURCE);
    let prepared = prepare_parts(false, &[], &unchanged_impacts(&document), &document);
    // 접점 2 §14.3: unchanged bytes do not turn unknown plan facts into NoChange.
    assert!(!prepared.changed);
    assert_eq!(prepared.rows[0].kind, PreviewRowKind::NoChange);
    assert_eq!(prepared.rows[0].text.as_ref(), "바뀌는 것 없음");
    let impact_rows: Vec<_> = prepared
        .rows
        .iter()
        .filter(|row| matches!(row.kind, PreviewRowKind::Impact(_)))
        .collect();
    assert_eq!(impact_rows.len(), 5);
    assert!(
        impact_rows
            .iter()
            .all(|row| row.text.contains("계획(Studio 계산)"))
    );
    assert!(
        impact_rows
            .iter()
            .all(|row| row.text.contains("Undetermined · 미확정"))
    );
    assert!(
        prepared
            .rows
            .iter()
            .any(|row| row.text.contains("명령 지식 없음"))
    );
    assert_eq!(
        impact_rows.iter().map(|row| row.kind).collect::<Vec<_>>(),
        vec![
            PreviewRowKind::Impact(ImpactKind::ActionOrderOrTime),
            PreviewRowKind::Impact(ImpactKind::ExpectTime),
            PreviewRowKind::Impact(ImpactKind::ExpectPlacement),
            PreviewRowKind::Impact(ImpactKind::WaitPlacement),
            PreviewRowKind::Impact(ImpactKind::PersistentRelations),
        ],
    );
}

#[test]
fn typed_change_and_notice_labels_keep_plan_and_do_not_claim_execution() {
    let document = Document::from_text(SOURCE);
    let mut impacts = unchanged_impacts(&document);
    // Presentation of supplied public facts is independent of calculation. These
    // controlled facts exercise every outcome label, including the model notices.
    impacts.impacts[0].change.outcome = Outcome::Determined(ImpactChange::Changed);
    impacts.impacts[1].change.outcome = Outcome::Determined(ImpactChange::NoChange);
    impacts.impacts[1].notices = vec![ImpactNotice::ExpectTimeDoesNotExtendActionWindow];
    impacts.impacts[2].notices = vec![
        ImpactNotice::EvidenceScopeChanges,
        ImpactNotice::ObservationAndConsumptionChange,
    ];
    let prepared = prepare_parts(true, &[], &impacts, &document);
    let text = prepared
        .rows
        .iter()
        .map(|row| row.text.as_ref())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Action 순서·시간 · Changed · 바뀜"));
    assert!(text.contains("Expect 시간 · NoChange · 변화 없음"));
    // 문서 03 §1 L19, §4 L55–56/L61–62; no measured timing is invented.
    assert!(text.contains("Expect 시간은 공유 관측 창을 늘리지 않음(계획)"));
    assert!(text.contains("증거 범위가 달라짐(계획)"));
    assert!(text.contains("프레임 소비 관계에 영향을 줌(계획)"));
    assert!(text.contains("계획 근거: 문서 03 §6"));
    assert!(!text.contains("실행 성공"));
}

#[test]
fn each_document_edit_error_has_a_korean_cause_and_preserves_details() {
    let document = Document::from_text(SOURCE);
    let row = document.rows()[0].id;
    let cases = [
        (
            EditError::InvalidSpan(Span { start: 9, end: 2 }),
            "편집 범위가 유효하지 않음: 바이트 9..2",
        ),
        (EditError::MissingRow(row), "편집할 행이 없음: 줄 2"),
        (
            EditError::UnavailableColumn {
                row,
                column: Column::Command,
            },
            "줄 2 · Command 칸을 읽거나 쓸 수 없음",
        ),
        (
            EditError::UnsupportedColumn(Column::Params),
            "Params 칸은 이 편집으로 쓸 수 없음",
        ),
        (
            EditError::UnavailableHeader,
            "헤더를 읽을 수 없어 행을 넣을 수 없음",
        ),
        (
            EditError::UnresolvedParams {
                row,
                reason: Uncertainty::DuplicateParamKey,
            },
            "줄 2 · Params 쌍 편집 불가: 중복 Params 키",
        ),
        (
            EditError::ParamIndex { row, index: 99 },
            "줄 2 · Params 쌍 번호가 범위 밖임(0부터): 99",
        ),
        (
            EditError::Notation(Uncertainty::SingleQuotedParams),
            "입력한 값을 쓸 표기가 미확정: Params 작은따옴표 의미 미확정",
        ),
        (
            EditError::InvalidSeparator(LineEnding::Cr),
            "사용할 수 없는 줄바꿈: 단독 CR",
        ),
        (
            EditError::UnresolvedRowBoundary {
                row,
                reason: Uncertainty::UnclosedCsvQuote,
            },
            "줄 2 · 행 경계 미확정: CSV 인용이 닫히지 않음",
        ),
        (
            EditError::RowUnavailableAtDestination(row),
            "줄 2 · 옮긴 자리에서 행을 읽을 수 없음",
        ),
        (
            EditError::IdentityExhausted,
            "행 식별자의 발급 한도에 도달함",
        ),
        (
            EditError::RevisionExhausted,
            "문서 수정판의 발급 한도에 도달함",
        ),
    ];
    // 접점 1 §6.5 / T105 decision 7: no English Debug error is a UI reason.
    for (error, expected) in cases {
        assert_eq!(
            slot_error(&SlotError::Edit(error.clone()), Some(&document)),
            expected
        );
        assert_eq!(
            service_error(&ServiceError::Edit(error), Some(&document)),
            expected
        );
    }
}

#[test]
fn legacy_timeout_column_error_explains_header_without_mislabeling_other_files() {
    let legacy = Document::from_text(&SOURCE.replacen("WindowTime", "Timeout", 1));
    let row = legacy.rows()[0].id;
    let error = SlotError::Edit(EditError::UnavailableColumn {
        row,
        column: Column::WindowTime,
    });
    // 문서 02 §1 L28; a broken canonical file has a different cause.
    assert_eq!(
        slot_error(&error, Some(&legacy)),
        "줄 2 · legacy Timeout 헤더라 시간 칸을 쓸 수 없음(문서 02 §1 L28)"
    );
    let canonical = Document::from_text(SOURCE);
    assert!(!slot_error(&error, Some(&canonical)).contains("legacy"));
}

#[test]
fn source_neutral_errors_and_accessible_authoring_branches_have_stable_text() {
    use hbs_project::authoring::PlanError;
    use std::sync::Arc;
    let document = Document::from_text(SOURCE);
    let row = document.rows()[0].id;
    let slot = hbs_plan::SlotKey { tc: 8, sequence: 9 };
    let cases = [
        (
            SlotError::MissingSlot(slot),
            "슬롯이 없음: TC 8 / Sequence 9",
        ),
        (SlotError::MissingTestCase(8), "TC가 없음: 8"),
        (
            SlotError::RowOutsideSlot { row, slot },
            "줄 2 · 대상 슬롯 밖에 있는 행: TC 8 / Sequence 9",
        ),
        (
            SlotError::NewlineRequired,
            "삽입에 쓸 줄바꿈을 정할 수 없음",
        ),
        (SlotError::Stale, "문서가 바뀌어 다시 계산해야 함"),
        (SlotError::Superseded, "더 최근 미리보기 요청으로 바뀜"),
        (
            SlotError::NotReady,
            "미리보기 계산이 끝나지 않아 반영할 수 없음",
        ),
        (
            SlotError::AlreadySubmitted,
            "이미 반영 요청을 보낸 미리보기임",
        ),
        (
            SlotError::AuthoringPlan(Arc::new(PlanError::MissingSourceLine(2))),
            "형식 원천에서 계획을 만들 수 없음",
        ),
        (
            SlotError::SourceCorrespondence,
            "형식 원천과 생성 CSV의 행 대응이 맞지 않음",
        ),
        (
            SlotError::DifferentSlotBlock,
            "서로 다른 형식 슬롯 블록 사이에서는 이동할 수 없음",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(slot_error(&error, Some(&document)), expected);
    }
    // AuthoringEdit's payload cannot be constructed through this crate's allowed
    // dependencies. T105 fix-r2 permits reporting that untested branch (F4).
}
