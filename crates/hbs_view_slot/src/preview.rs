//! Prepared, fixed-height preview rows. Call preparation on the background executor.
//! These labels describe Studio's plan, never a measured execution (문서 03 §6).

use crate::presentation::{reason_label, uncertainty_label};
use gpui::SharedString;
use hbs_doc::{Column, Document, EditError, HeaderStatus, LineEnding, RowId, Uncertainty};
use hbs_plan::{EditImpacts, ImpactChange, ImpactKind, ImpactNotice, Outcome};
use hbs_project::{
    service::ServiceError,
    slots::{CellChange, SlotCommand, SlotError, SlotPreview},
};

#[path = "preview_structure.rs"]
mod structure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreviewRowKind {
    Cell {
        row: RowId,
        line: Option<usize>,
        column: Column,
    },
    Inserted,
    Removed {
        row: RowId,
        line: Option<usize>,
        broken: bool,
    },
    Moved {
        row: RowId,
        before_line: usize,
        after_line: usize,
    },
    Impact(ImpactKind),
    Reason,
    Notice,
    NoChange,
}

#[derive(Clone, Debug)]
pub(crate) struct PreviewRow {
    pub kind: PreviewRowKind,
    /// Complete text; only the drawing widget may elide it with a full tooltip.
    pub text: SharedString,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PreviewRows {
    pub changed: bool,
    /// Prepared together with the rows; shown outside the scrolling list.
    pub summary: Option<SharedString>,
    pub rows: Vec<PreviewRow>,
}

pub(crate) fn prepare(preview: &SlotPreview, document: &Document) -> PreviewRows {
    let mut result = PreviewRows {
        changed: preview.changed(),
        ..PreviewRows::default()
    };
    structure::append(
        &mut result,
        preview.inserted(),
        preview.removed(),
        preview.moved(),
        document,
    );
    result.rows.extend(
        prepare_parts(
            preview.changed(),
            preview.cells(),
            preview.impacts(),
            document,
        )
        .rows,
    );
    result
}

fn prepare_parts(
    changed: bool,
    cells: &[CellChange],
    impacts: &EditImpacts,
    document: &Document,
) -> PreviewRows {
    let mut result = PreviewRows {
        changed,
        summary: None,
        rows: Vec::new(),
    };
    if !changed {
        result.push(PreviewRowKind::NoChange, "바뀌는 것 없음".into());
    }
    for cell in cells {
        let line = document.row(cell.row).map(|row| row.line);
        result.push(
            PreviewRowKind::Cell {
                row: cell.row,
                line,
                column: cell.column,
            },
            format!(
                "{} · {} · 원문 「{}」 → 「{}」 · 해제 값 {} → {}",
                line_text(line),
                cell.column.name(),
                cell.before,
                cell.after,
                decoded(&cell.before_value),
                decoded(&cell.after_value),
            ),
        );
    }
    if let Outcome::Undetermined(issues) = &impacts.correspondence.outcome {
        for issue in issues {
            result.push(
                PreviewRowKind::Reason,
                format!(
                    "계획 대응 미확정 · {}{}",
                    issue.row.map_or_else(String::new, |id| {
                        format!("{} · ", line_text(document.row(id).map(|row| row.line)))
                    }),
                    reason_label(&issue.reason),
                ),
            );
        }
    }
    for impact in &impacts.impacts {
        let (state, reason) = match &impact.change.outcome {
            Outcome::Determined(ImpactChange::Changed) => {
                ("Changed · 바뀜", "변경 전후의 계획 사실이 달라짐")
            }
            Outcome::Determined(ImpactChange::NoChange) => {
                ("NoChange · 변화 없음", "변경 전후의 계획 사실이 같음")
            }
            Outcome::Undetermined(_) => ("Undetermined · 미확정", "아래 원인으로 판단할 수 없음"),
        };
        result.push(
            PreviewRowKind::Impact(impact.kind),
            format!(
                "계획(Studio 계산) · {} · {state} · {reason}",
                impact_label(impact.kind),
            ),
        );
        if let Outcome::Undetermined(issues) = &impact.change.outcome {
            for issue in issues {
                result.push(
                    PreviewRowKind::Reason,
                    format!(
                        "{}{}",
                        issue.row.map_or_else(String::new, |id| {
                            format!("{} · ", line_text(document.row(id).map(|row| row.line)))
                        }),
                        reason_label(&issue.reason),
                    ),
                );
            }
        }
        // The model provides the rule set. Do not infer causes from a command name.
        for rule in &impact.change.basis.rules {
            result.push(
                PreviewRowKind::Reason,
                format!("계획 근거: {}", rule.reference()),
            );
        }
        for assumption in &impact.change.basis.assumptions {
            result.push(
                PreviewRowKind::Reason,
                format!("계산 가정: {assumption} · 연동 미검증"),
            );
        }
        for notice in &impact.notices {
            result.push(PreviewRowKind::Notice, notice_label(*notice).into());
        }
    }
    result
}

impl PreviewRows {
    fn push(&mut self, kind: PreviewRowKind, text: String) {
        self.rows.push(PreviewRow {
            kind,
            text: text.into(),
        });
    }
}

fn line_text(line: Option<usize>) -> String {
    line.map_or_else(|| "줄 위치 없음".into(), |line| format!("줄 {line}"))
}

fn decoded(value: &Result<String, Uncertainty>) -> String {
    match value {
        Ok(value) if value.is_empty() => "「」(빈 값)".into(),
        Ok(value) => format!("「{value}」"),
        Err(reason) => format!("미확정: {}", uncertainty_label(*reason)),
    }
}

// Exact five impact cases: Rule::{EditAction, EditExpectTime, EditExpectPlacement,
// EditWait, EditRelations}.reference(), 문서 03 §6 L79–83.
pub(crate) fn impact_label(kind: ImpactKind) -> &'static str {
    match kind {
        ImpactKind::ActionOrderOrTime => "Action 순서·시간",
        ImpactKind::ExpectTime => "Expect 시간",
        ImpactKind::ExpectPlacement => "Expect 위치·증거 범위",
        ImpactKind::WaitPlacement => "Wait 직접 대기 위치",
        ImpactKind::PersistentRelations => "지속 자원·context 관계",
    }
}

// Model notices, not a prediction of actual bus frames or HW results.
fn notice_label(notice: ImpactNotice) -> &'static str {
    match notice {
        // 문서 02 §1 L25; 문서 03 §4 L55–56.
        ImpactNotice::EvidenceScopeChanges => {
            "안내: Expect의 슬롯이 바뀌어 증거 범위가 달라짐(계획)"
        }
        // 문서 03 §4 L61–62.
        ImpactNotice::ObservationAndConsumptionChange => {
            "안내: Expect 순서 변경은 관측 범위·프레임 소비 관계에 영향을 줌(계획)"
        }
        // 문서 03 §1 L19; HC-047.
        ImpactNotice::ExpectTimeDoesNotExtendActionWindow => {
            "안내: Action이 있어 Expect 시간은 공유 관측 창을 늘리지 않음(계획)"
        }
    }
}

/// Literal UI vocabulary for the source-neutral rejection contract (접점 2 §14.4).
pub(crate) fn slot_error(error: &SlotError, document: Option<&Document>) -> String {
    match error {
        SlotError::Edit(error) => edit_error(error, document),
        SlotError::MissingSlot(slot) => {
            format!("슬롯이 없음: TC {} / Sequence {}", slot.tc, slot.sequence)
        }
        SlotError::MissingTestCase(tc) => format!("TC가 없음: {tc}"),
        SlotError::RowOutsideSlot { row, slot } => format!(
            "{} · 대상 슬롯 밖에 있는 행: TC {} / Sequence {}",
            line_text(
                document
                    .and_then(|document| document.row(*row))
                    .map(|row| row.line)
            ),
            slot.tc,
            slot.sequence,
        ),
        SlotError::NewlineRequired => "삽입에 쓸 줄바꿈을 정할 수 없음".into(),
        SlotError::Stale => "문서가 바뀌어 다시 계산해야 함".into(),
        SlotError::Superseded => "더 최근 미리보기 요청으로 바뀜".into(),
        SlotError::NotReady => "미리보기 계산이 끝나지 않아 반영할 수 없음".into(),
        SlotError::AlreadySubmitted => "이미 반영 요청을 보낸 미리보기임".into(),
        // T105 fix-r2 decisions 1–2: each authoring branch has one Korean label.
        // Their current Display implementations embed Debug output, so do not
        // append it or interpret opaque hbs_script variants. F4 owns finer text.
        SlotError::AuthoringEdit(_) => "형식 원천의 편집이 거절됨".into(),
        SlotError::AuthoringPlan(_) => "형식 원천에서 계획을 만들 수 없음".into(),
        SlotError::SourceCorrespondence => "형식 원천과 생성 CSV의 행 대응이 맞지 않음".into(),
        SlotError::DifferentSlotBlock => {
            "서로 다른 형식 슬롯 블록 사이에서는 이동할 수 없음".into()
        }
    }
}

/// Group copies decode six columns, unlike raw row duplication (접점 2 §14.1).
/// Preserve the original error while explaining why a legacy file cannot copy.
pub(crate) fn slot_command_error(
    error: &SlotError,
    document: Option<&Document>,
    command: &SlotCommand,
) -> String {
    if matches!(
        command,
        SlotCommand::DuplicateSlot { .. } | SlotCommand::DuplicateTestCase { .. }
    ) && let SlotError::Edit(EditError::UnavailableColumn {
        row,
        column: Column::WindowTime,
    }) = error
        && document
            .and_then(Document::header)
            .is_some_and(|header| header.status == HeaderStatus::LegacyTimeout)
    {
        // 문서 02 §1 L28. No substitute column or edit is attempted.
        return format!(
            "{} · legacy Timeout 헤더라 이 행을 칸으로 복제할 수 없음(문서 02 §1 L28)",
            line_text(
                document
                    .and_then(|document| document.row(*row))
                    .map(|row| row.line)
            ),
        );
    }
    slot_error(error, document)
}

/// Receipt rejection text. There is no retry or reinterpretation in this layer.
pub(crate) fn service_error(error: &ServiceError, document: Option<&Document>) -> String {
    match error {
        ServiceError::Closed => "문서 서비스가 닫혀 요청 결과를 받을 수 없음".into(),
        ServiceError::File(error) => format!("문서 파일 처리 실패: {error}"),
        ServiceError::SaveInProgress => "저장 중이라 요청할 수 없음".into(),
        ServiceError::RunOpening => "실행 서비스를 여는 중이라 요청할 수 없음".into(),
        ServiceError::Stale { .. } => "문서가 바뀌어 반영하지 못함. 다시 계산해야 함".into(),
        ServiceError::Edit(error) => edit_error(error, document),
        ServiceError::Proposal(_) => "변경 제안 반영이 거절됨".into(),
    }
}

// Each hbs_doc edit rejection is translated here. 접점 1 §6.5; all original
// uncertainty categories use the shared reader vocabulary (HC-146/150).
fn edit_error(error: &EditError, document: Option<&Document>) -> String {
    let location = |id| {
        line_text(
            document
                .and_then(|document| document.row(id))
                .map(|row| row.line),
        )
    };
    match error {
        EditError::InvalidSpan(span) => {
            format!(
                "편집 범위가 유효하지 않음: 바이트 {}..{}",
                span.start, span.end
            )
        }
        EditError::MissingRow(row) => format!("편집할 행이 없음: {}", location(*row)),
        EditError::UnavailableColumn { row, column }
            if *column == Column::WindowTime
                && document
                    .and_then(Document::header)
                    .is_some_and(|header| header.status == HeaderStatus::LegacyTimeout) =>
        {
            // 문서 02 §1 L28; T105 decision 7: never substitute a different column.
            format!(
                "{} · legacy Timeout 헤더라 시간 칸을 쓸 수 없음(문서 02 §1 L28)",
                location(*row)
            )
        }
        EditError::UnavailableColumn { row, column } => {
            format!(
                "{} · {} 칸을 읽거나 쓸 수 없음",
                location(*row),
                column.name()
            )
        }
        EditError::UnsupportedColumn(column) => {
            format!("{} 칸은 이 편집으로 쓸 수 없음", column.name())
        }
        EditError::UnavailableHeader => "헤더를 읽을 수 없어 행을 넣을 수 없음".into(),
        EditError::UnresolvedParams { row, reason } => {
            format!(
                "{} · Params 쌍 편집 불가: {}",
                location(*row),
                uncertainty_label(*reason)
            )
        }
        EditError::ParamIndex { row, index } => {
            format!(
                "{} · Params 쌍 번호가 범위 밖임(0부터): {index}",
                location(*row)
            )
        }
        EditError::Notation(reason) => {
            format!(
                "입력한 값을 쓸 표기가 미확정: {}",
                uncertainty_label(*reason)
            )
        }
        EditError::InvalidSeparator(ending) => format!(
            "사용할 수 없는 줄바꿈: {}",
            match ending {
                LineEnding::None => "없음",
                LineEnding::Lf => "LF",
                LineEnding::CrLf => "CRLF",
                LineEnding::Cr => "단독 CR",
            }
        ),
        EditError::UnresolvedRowBoundary { row, reason } => {
            format!(
                "{} · 행 경계 미확정: {}",
                location(*row),
                uncertainty_label(*reason)
            )
        }
        EditError::RowUnavailableAtDestination(row) => {
            format!("{} · 옮긴 자리에서 행을 읽을 수 없음", location(*row))
        }
        EditError::IdentityExhausted => "행 식별자의 발급 한도에 도달함".into(),
        EditError::RevisionExhausted => "문서 수정판의 발급 한도에 도달함".into(),
    }
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
