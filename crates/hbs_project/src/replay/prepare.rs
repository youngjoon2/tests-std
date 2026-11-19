use super::*;
use hbs_debug as backend;
use hbs_plan::{Outcome as PlanOutcome, Reason};

pub(super) fn prepare(
    result: DerivedResult,
    breakpoints: backend::Breakpoints,
) -> Result<Active, StartError> {
    // Both the linear Plan clone and backend indexing belong to this background call.
    let session = backend::Session::start(
        Arc::new(result.analysis.plan.clone()),
        result.stamp.revision(),
        &breakpoints,
    )
    .map_err(invalid_plan)?;
    let gaps: Arc<[Arc<Gap>]> = session
        .gaps()
        .iter()
        .map(|gap| {
            Arc::new(Gap {
                row: gap.row,
                scope: gap.scope,
                issues: issues(&gap.issues),
            })
        })
        .collect();
    let gaps_by_row: HashMap<_, _> = gaps.iter().map(|gap| (gap.row, gap.clone())).collect();
    // Each slot's reasons and observations are prepared once, not once per row.
    let mut slots: BTreeMap<_, _> = session
        .plan()
        .slots
        .iter()
        .map(|slot| {
            (
                slot.key,
                Slot {
                    key: slot.key,
                    observations: Arc::from([]),
                    order_issues: match &slot.action_order.outcome {
                        PlanOutcome::Determined(_) => Arc::from([]),
                        PlanOutcome::Undetermined(value) => issues(value),
                    },
                },
            )
        })
        .collect();
    let mut observations: BTreeMap<_, Vec<RowId>> = BTreeMap::new();
    for row in session.rows() {
        if let backend::RowDisposition::Observation { slot } = row.disposition {
            observations.entry(slot).or_default().push(row.row.id);
        }
    }
    for (key, values) in observations {
        if let Some(slot) = slots.get_mut(&key) {
            slot.observations = values.into();
        }
    }
    let slots: BTreeMap<_, _> = slots
        .into_iter()
        .map(|(key, slot)| (key, Arc::new(slot)))
        .collect();
    let rows: Arc<[Arc<ReplayRow>]> = session
        .rows()
        .map(|row| {
            let (kind, slot, location, reasons) = match row.disposition {
                backend::RowDisposition::Command(at) => (
                    RowKind::Command,
                    slot_key(at),
                    Some(location(at)),
                    Arc::from([]),
                ),
                backend::RowDisposition::Observation { slot } => {
                    (RowKind::Observation, Some(slot), None, Arc::from([]))
                }
                backend::RowDisposition::ClassificationUndetermined {
                    slot,
                    issues: value,
                } => (
                    RowKind::ClassificationUndetermined,
                    Some(slot),
                    None,
                    issues(value),
                ),
                backend::RowDisposition::SlotOrderUndetermined { slot, .. } => (
                    RowKind::SlotOrderUndetermined,
                    Some(slot),
                    None,
                    slots[&slot].order_issues.clone(),
                ),
                backend::RowDisposition::Unplaced { gap } => (
                    RowKind::Unplaced,
                    None,
                    None,
                    gaps_by_row[&gap.row].issues.clone(),
                ),
            };
            Arc::new(ReplayRow {
                row: row.row.id,
                span: row.row.span,
                raw: Arc::from(
                    &session.plan().inputs.document_source[row.row.span.start..row.row.span.end],
                ),
                kind,
                slot,
                location,
                issues: reasons,
            })
        })
        .collect();
    let rows_by_id = rows.iter().map(|row| (row.row, row.clone())).collect();
    let data = Arc::new(ReplayData {
        rows,
        gaps,
        rows_by_id,
        gaps_by_row,
        slots: slots
            .into_iter()
            .map(|(key, slot)| ((key.tc, key.sequence), slot))
            .collect(),
    });
    let mut active = Active {
        snapshot: ReplaySnapshot {
            stamp: result.stamp,
            catalog_generation: result.catalog_generation,
            state: SessionState::Paused,
            stale_reason: None,
            position: position(session.position(), &data),
            operations: Operation::ALL.map(|op| (op, Ok(()))),
            breakpoints: resolutions(&session, &data),
            data,
            last_operation: None,
        },
        session,
    };
    active.refresh();
    Ok(active)
}

fn slot_key(at: backend::Location) -> Option<hbs_plan::SlotKey> {
    match at {
        backend::Location::SlotBoundary(key)
        | backend::Location::Command { slot: key, .. }
        | backend::Location::SlotEnd(key) => Some(key),
        _ => None,
    }
}

pub(super) fn location(at: backend::Location) -> Location {
    match at {
        backend::Location::SlotBoundary(key) => Location::SlotBoundary(key),
        backend::Location::Command { slot, row } => Location::Command { slot, row },
        backend::Location::SlotEnd(key) => Location::SlotEnd(key),
        backend::Location::PlanEnd => Location::PlanEnd,
        _ => unreachable!("Session<Replay> only exposes plan positions"),
    }
}

pub(super) fn position(value: backend::Position<'_>, data: &ReplayData) -> Position {
    Position {
        source: "계획",
        location: location(value.location),
        command: value.command.and_then(|row| data.row(row.id).cloned()),
        slot: value.slot.and_then(|slot| data.slot(slot.key).cloned()),
        order_incomplete: value.order_incomplete,
    }
}

pub(super) fn resolutions(
    session: &backend::Session,
    data: &ReplayData,
) -> Arc<[BreakpointResolution]> {
    session
        .breakpoint_resolutions()
        .map(|resolved| {
            let (kind, at, issues) = match resolved.resolution {
                backend::Resolution::Command(at) => {
                    (BreakpointKind::Command, Some(location(at)), Arc::from([]))
                }
                backend::Resolution::SlotBoundary {
                    location: at,
                    reason,
                } => {
                    let kind = match reason {
                        backend::CoarseReason::Observation => BreakpointKind::ObservationBoundary,
                        backend::CoarseReason::SlotOrderUndetermined => {
                            BreakpointKind::UndeterminedBoundary
                        }
                    };
                    let reasons = slot_key(at)
                        .and_then(|key| data.slot(key))
                        .map(|slot| slot.order_issues.clone())
                        .unwrap_or_else(|| Arc::from([]));
                    (kind, Some(location(at)), reasons)
                }
                backend::Resolution::Unresolved(backend::UnresolvedBreakpoint::RowAbsent) => {
                    (BreakpointKind::RowAbsent, None, Arc::from([]))
                }
                backend::Resolution::Unresolved(backend::UnresolvedBreakpoint::Unplaced {
                    gap,
                }) => (
                    BreakpointKind::Unplaced,
                    None,
                    data.gaps_by_row[&gap.row].issues.clone(),
                ),
            };
            BreakpointResolution {
                row: resolved.row,
                kind,
                location: at,
                issues,
            }
        })
        .collect()
}

pub(super) fn availability(
    session: &backend::Session,
    data: &ReplayData,
    stale: bool,
    operation: Operation,
) -> Result<(), Unavailable> {
    // Preserve backend precedence: pause, stopped, stop, stale, plan facts.
    if stale
        && !matches!(operation, Operation::Pause | Operation::Stop)
        && session.state() != backend::SessionState::Stopped
    {
        return Err(Unavailable::new(UnavailableKind::Stale));
    }
    session.availability(operation.backend()).map_err(|reason| {
        let kind = match reason {
            backend::Unavailable::PlanEnd => UnavailableKind::PlanEnd,
            backend::Unavailable::Stale => UnavailableKind::Stale,
            backend::Unavailable::Stopped => UnavailableKind::Stopped,
            backend::Unavailable::NoPauseTarget => UnavailableKind::NoPauseTarget,
            backend::Unavailable::NothingToWalk { .. } => UnavailableKind::NothingToWalk,
            backend::Unavailable::SlotOrderUndetermined { .. } => {
                UnavailableKind::SlotOrderUndetermined
            }
            backend::Unavailable::Live(_) => unreachable!("replay has no live availability"),
        };
        let mut owned = Unavailable::new(kind);
        match reason {
            backend::Unavailable::SlotOrderUndetermined { slot, .. } => {
                owned.slot = Some(slot);
                owned.issues = data.slots[&(slot.tc, slot.sequence)].order_issues.clone();
            }
            backend::Unavailable::NothingToWalk { .. } => owned.gaps = data.gaps.clone(),
            _ => {}
        }
        owned
    })
}

pub(super) fn invalid_plan(error: backend::InvalidPlan) -> StartError {
    use backend::InvalidPlan as E;
    let (kind, message, row, slot) = match error {
        E::DuplicateRow(row) => (
            InvalidKind::DuplicateRow,
            "행 ID가 중복되었습니다",
            Some(row),
            None,
        ),
        E::DuplicateSlot(slot) => (
            InvalidKind::DuplicateSlot,
            "슬롯 키가 중복되었습니다",
            None,
            Some(slot),
        ),
        E::SlotOrderMismatch => (
            InvalidKind::SlotOrderMismatch,
            "슬롯 목록과 순서가 일치하지 않습니다",
            None,
            None,
        ),
        E::MissingRow(row) => (
            InvalidKind::MissingRow,
            "참조한 행이 계획에 없습니다",
            Some(row),
            None,
        ),
        E::DuplicatePlacement(row) => (
            InvalidKind::DuplicatePlacement,
            "한 행에 여러 자리가 있습니다",
            Some(row),
            None,
        ),
        E::UnaccountedRow(row) => (
            InvalidKind::UnaccountedRow,
            "슬롯과 미배치 목록에 빠진 행이 있습니다",
            Some(row),
            None,
        ),
        E::InvalidActionOrder(slot) => (
            InvalidKind::InvalidActionOrder,
            "슬롯의 명령 순서 참조가 잘못되었습니다",
            None,
            Some(slot),
        ),
        E::EmptyUncertainty => (
            InvalidKind::EmptyUncertainty,
            "미확정의 원인이 없습니다",
            None,
            None,
        ),
    };
    StartError {
        invalid: Some(InvalidStructure {
            kind,
            message,
            row,
            slot,
        }),
        ..StartError::new(StartErrorKind::InvalidPlan)
    }
}

fn issues(values: &[hbs_plan::Issue]) -> Arc<[IssueDetail]> {
    values
        .iter()
        .map(|issue| IssueDetail {
            original: issue.clone(),
            message: reason_text(&issue.reason),
        })
        .collect()
}

fn reason_text(reason: &Reason) -> String {
    match reason {
        Reason::CatalogUnavailable => "명령 지식이 제공 안 됨".into(),
        Reason::CommandMissing => "명령 지식에 해당 명령이 없습니다".into(),
        Reason::AmbiguousCommand { candidates } => {
            format!("명령 후보가 {}개여서 분류 미확정", candidates.len())
        }
        Reason::ClassificationNotProvided => "명령 분류가 제공 안 됨".into(),
        Reason::OtherClassification(value) => format!("이 버전이 모르는 값: 명령 분류 {value}"),
        Reason::CommandCellUnavailable => "명령 셀을 읽을 수 없습니다".into(),
        Reason::CommandCellEmpty => "명령 셀이 비어 있습니다".into(),
        Reason::DocumentInput(value) => uncertainty(*value).into(),
        Reason::IdentityUnavailable { column, input } => {
            let cause = match input {
                hbs_doc::Input::Value(_) => "번호의 자리를 정할 수 없습니다",
                hbs_doc::Input::Empty => "번호가 비어 있습니다",
                hbs_doc::Input::DashAsEmpty => "번호가 대시입니다",
                hbs_doc::Input::Unresolved(value) => uncertainty(*value),
            };
            format!("{} 미확정: {cause}", column.name())
        }
        Reason::UnplacedRows(scope) => match scope {
            hbs_plan::OrderScope::AllTestCases => {
                "전체 TC 순서에 자리를 정하지 못한 행이 있습니다".into()
            }
            hbs_plan::OrderScope::TestCase(tc) => {
                format!("TC# {tc} 순서에 자리를 정하지 못한 행이 있습니다")
            }
        },
        Reason::OtherRole(value) => format!("이 버전이 모르는 값: 역할 {value}"),
        Reason::OtherEvidenceKind(value) => format!("이 버전이 모르는 값: 증거 종류 {value}"),
        Reason::OtherWaitBehavior(value) => format!("이 버전이 모르는 값: 대기 의미 {value}"),
        Reason::MissingResourceKey(value) => format!("자원 키가 없습니다: {value}"),
        Reason::AmbiguousResourceKey(value) => format!("자원 키가 모호합니다: {value}"),
        Reason::MissingConditionalWaitParam(value) => format!("조건 대기 인자가 없습니다: {value}"),
        Reason::AmbiguousConditionalWaitParam(value) => {
            format!("조건 대기 인자가 모호합니다: {value}")
        }
        Reason::RelationSlotOrderUnspecified(key)
        | Reason::SlotActionOrderIncomplete(key)
        | Reason::SlotObservationIncomplete(key) => format!(
            "TC# {}, Sequence {}의 계획이 미확정입니다",
            key.tc, key.sequence
        ),
        other => match other {
            Reason::LegacyTimeoutMeaning => "legacy Timeout 의미 미확정",
            Reason::AmbiguousWaitTime => "직접 대기값이 모호합니다",
            Reason::EmptyWaitTime => "직접 대기값이 비어 있습니다",
            Reason::WaitTimeNotation => "직접 대기값 표기 미확정",
            Reason::WaitTimeOverflow => "직접 대기값이 표현 범위를 넘었습니다",
            Reason::NonPositiveWaitTime => "직접 대기값이 양수가 아닙니다",
            Reason::WaitCompositionUnspecified => "대기 조합의 의미 미확정",
            Reason::RolesNotProvided => "역할이 제공 안 됨",
            Reason::EmptyRolesNotExhaustive => "빈 역할 목록의 의미 미확정",
            Reason::ContextParamNotProvided => "context 인자가 제공 안 됨",
            Reason::EmptyContextParam => "context 인자가 비어 있습니다",
            Reason::EmptyResourceKey => "자원 키가 비어 있습니다",
            Reason::RelationOrderIncomplete => "관계 순서가 불완전함",
            Reason::RelationParticipationIncomplete => "관계 참여가 미확정입니다",
            Reason::SameRowRoleOrder => "같은 행 역할의 순서 미확정",
            Reason::DifferentEditSessions => "편집 계보가 다릅니다",
            Reason::DifferentCatalogs => "공급받은 명령 지식이 다릅니다",
            Reason::EvidenceRangeNotModeled => "증거 범위가 제공 안 됨",
            Reason::ChannelIdentityNotProvided => "채널 정체성이 제공 안 됨",
            Reason::EvidenceKindNotProvided => "증거 종류가 제공 안 됨",
            Reason::ClassificationEvidenceMismatch => "분류와 증거 종류가 맞지 않습니다",
            Reason::EvidenceRowUnplaced => "증거 행의 자리가 미확정입니다",
            Reason::JudgmentTimeUnspecified => "판정의 위치가 미확정입니다",
            Reason::WaitBehaviorNotProvided => "대기 의미가 제공 안 됨",
            Reason::ClassificationWaitMismatch => "분류와 대기 의미가 맞지 않습니다",
            Reason::DirectWaitHasNoConditionalMaximum => "직접 대기에 조건 대기 최댓값은 없습니다",
            Reason::EmptyConditionalWaitMaximum => "조건 대기 최댓값이 비어 있습니다",
            Reason::ConditionalWaitMaximumNotation => "조건 대기 최댓값 표기 미확정",
            Reason::ConditionalWaitMaximumOverflow => "조건 대기 최댓값이 표현 범위를 넘었습니다",
            Reason::NonPositiveConditionalWaitMaximum => "조건 대기 최댓값이 양수가 아닙니다",
            Reason::ConditionalWaitCycleUnspecified => "조건 대기의 공유 관측 창 의미 미확정",
            // Variants with data were handled above, keeping their original tokens.
            Reason::CatalogUnavailable
            | Reason::CommandMissing
            | Reason::AmbiguousCommand { .. }
            | Reason::ClassificationNotProvided
            | Reason::OtherClassification(_)
            | Reason::CommandCellUnavailable
            | Reason::CommandCellEmpty
            | Reason::DocumentInput(_)
            | Reason::IdentityUnavailable { .. }
            | Reason::UnplacedRows(_)
            | Reason::OtherRole(_)
            | Reason::OtherEvidenceKind(_)
            | Reason::OtherWaitBehavior(_)
            | Reason::MissingResourceKey(_)
            | Reason::AmbiguousResourceKey(_)
            | Reason::MissingConditionalWaitParam(_)
            | Reason::AmbiguousConditionalWaitParam(_)
            | Reason::RelationSlotOrderUnspecified(_)
            | Reason::SlotActionOrderIncomplete(_)
            | Reason::SlotObservationIncomplete(_) => unreachable!("handled above"),
        }
        .into(),
    }
}

fn uncertainty(value: hbs_doc::Uncertainty) -> &'static str {
    use hbs_doc::Uncertainty as U;
    match value {
        U::HeaderUnavailable => "헤더를 읽을 수 없습니다",
        U::MalformedRow => "행의 형식이 깨졌습니다",
        U::CsvQuotePlacement => "CSV 인용 위치 미확정",
        U::UnclosedCsvQuote => "CSV 인용이 닫히지 않았습니다",
        U::QuotedLineBreak => "인용 안 줄바꿈 미확정",
        U::MixedLineEndings => "줄바꿈 형식이 섞여 있습니다",
        U::LoneCarriageReturn => "단독 CR 줄바꿈 미확정",
        U::WhitespaceOnlyLine => "공백뿐인 줄의 의미 미확정",
        U::DashIdentity => "대시 번호의 의미 미확정",
        U::EmptyIdentity => "번호가 비어 있습니다",
        U::ZeroIdentity => "0 번호의 의미 미확정",
        U::LeadingZeroIdentity => "앞자리 0 번호의 의미 미확정",
        U::SignedIdentity => "부호 있는 번호의 의미 미확정",
        U::NonDecimalInteger => "십진 정수 표기가 아닙니다",
        U::IntegerOverflow => "정수 표현 범위를 넘었습니다",
        U::WindowTimeNotation => "WindowTime 표기 미확정",
        U::LegacyTimeoutMeaning => "legacy Timeout 의미 미확정",
        U::SingleQuotedParams => "작은따옴표 Params 표기 미확정",
        U::ParamsQuoteSyntax => "Params 인용 문법 미확정",
        U::SurroundingWhitespace => "주변 공백 의미 미확정",
        U::EmptyParamPair => "빈 Params 쌍",
        U::DuplicateParamKey => "Params 키가 중복되었습니다",
        U::ParamKeyCase => "Params 키 대소문자 의미 미확정",
        U::InvalidParamPair => "Params 쌍 표기 미확정",
    }
}
