use crate::labels;
use gpui::SharedString;
use hbs_catalog::{EvidenceKind, WaitBehavior};
use hbs_doc::{Column, Document, RowId};
use hbs_plan::{
    Analysis, DirectWaitSource, EvidenceShape, EvidenceStatus, OrderScope, Outcome, PlannedRow,
    RowEvidence, RowKind, Rule, SlotKey,
};
use hbs_project::selection::SelectionTarget;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

/// Geometry has semantic, slot-relative positions only. NearEnd deliberately
/// has no numeric capture timestamp (문서 03 §2, §4 L57; HC-206).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Graphic {
    Reception {
        start: u64,
        end: u64,
    },
    NearEnd {
        window_end: u64,
    },
    StoredConnection,
    DirectWait {
        millis: u64,
        source: DirectWaitSource,
    },
    ConditionalWait {
        maximum: u64,
    },
}

impl Graphic {
    pub fn label(&self) -> String {
        match self {
            // 문서 03 §4 L55–59, hbs_plan.md §13.
            Self::Reception { start, end } => {
                format!("수신 구간 {start}~{end} ms(계획) · 판정 시점 미정")
            }
            Self::NearEnd { window_end } => {
                format!("창 끝 부근(계획 {window_end} ms 창) · 판정 시점 미정")
            }
            Self::StoredConnection => {
                "저장 결과 데이터 연결 · 시각 없음 · 다른 끝 미정 · 판정 시점 미정".into()
            }
            // 문서 03 §3 L43–49; hbs_plan.md §6.1.
            Self::DirectWait { millis, source } => format!(
                "직접 대기 {millis} ms(계획) · {}",
                match source {
                    DirectWaitSource::ExplicitParam => "waitTime",
                    DirectWaitSource::WindowTime => "WindowTime",
                }
            ),
            Self::ConditionalWait { maximum } => {
                format!("최대 {maximum} ms(계획 상한. 조건이 먼저 충족되면 더 짧을 수 있음)")
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagramRowKind {
    TestCase,
    Slot,
    Action,
    Wait,
    Expect,
    Undetermined,
    Unplaced,
}

/// Strings and references are prepared once off the foreground. Details share
/// slot provenance rather than copying a slot's causes into every Expect row.
#[derive(Clone, Debug)]
pub struct DiagramRow {
    pub kind: DiagramRowKind,
    pub warning: bool,
    pub target: SelectionTarget,
    pub title: SharedString,
    pub command: Option<SharedString>,
    pub description: Option<SharedString>,
    pub annotation: SharedString,
    pub ordinal: Option<usize>,
    /// A separate slot-relative axis for Expect rows, including stored data.
    /// None means the observation window is undetermined, never zero.
    pub axis: Option<(SharedString, SharedString)>,
    pub graphics: Vec<Graphic>,
    pub details: Arc<[SharedString]>,
    pub slot_details: Arc<[SharedString]>,
}

impl DiagramRow {
    pub(crate) fn detail_count(&self) -> usize {
        self.details.len() + self.slot_details.len()
    }
    pub(crate) fn detail(&self, index: usize) -> Option<&SharedString> {
        if index < self.details.len() {
            self.details.get(index)
        } else {
            self.slot_details.get(index - self.details.len())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TargetKey {
    Row(RowId),
    Slot(u64, u64),
    TestCase(u64),
}
impl From<SelectionTarget> for TargetKey {
    fn from(target: SelectionTarget) -> Self {
        match target {
            SelectionTarget::Row(id) => Self::Row(id),
            SelectionTarget::Slot(key) => Self::Slot(key.tc, key.sequence),
            SelectionTarget::TestCase(tc) => Self::TestCase(tc),
        }
    }
}

#[derive(Debug, Default)]
pub struct PreparedDiagram {
    pub rows: Vec<Arc<DiagramRow>>,
    pub catalog_status: Option<SharedString>,
    pub unknown_waits: usize,
    pub incomplete_order: bool,
    pub unverified: bool,
    pub(crate) slots: Vec<usize>,
    pub(crate) cases: Vec<usize>,
    indices: HashMap<TargetKey, usize>,
}

impl PreparedDiagram {
    pub fn index_of(&self, target: SelectionTarget) -> Option<usize> {
        self.indices.get(&target.into()).copied()
    }
    fn push(&mut self, row: DiagramRow) {
        let index = self.rows.len();
        self.indices.insert(row.target.into(), index);
        match row.kind {
            DiagramRowKind::Slot => self.slots.push(index),
            DiagramRowKind::TestCase => self.cases.push(index),
            _ => {}
        }
        self.rows.push(Arc::new(row));
    }
}

fn target(key: SlotKey) -> SelectionTarget {
    SelectionTarget::Slot(hbs_doc::SlotKey {
        tc: key.tc,
        sequence: key.sequence,
    })
}

fn cell(row: Option<&hbs_doc::Row>, column: Column) -> SharedString {
    match row.and_then(|row| row.cell(column)) {
        Some(cell) => match cell.decoded() {
            Ok("") if column == Column::Command => "명령 이름 비어 있음".into(),
            Ok(value) => value.to_owned().into(),
            Err(reason) => format!(
                "{} 읽기 미확정: {}",
                column.name(),
                labels::uncertainty(reason)
            )
            .into(),
        },
        None => format!("{} 셀을 읽을 수 없음", column.name()).into(),
    }
}

fn detail<T>(
    name: &str,
    fact: &hbs_plan::Fact<T>,
    lines: &HashMap<RowId, usize>,
    value: impl FnOnce(&T) -> String,
    output: &mut Vec<SharedString>,
) -> String {
    let text = format!("{name}: {}", labels::fact(fact, lines, value));
    output.push(text.clone().into());
    labels::basis(&fact.basis, output);
    text
}

fn header(
    kind: DiagramRowKind,
    target: SelectionTarget,
    title: String,
    annotation: String,
    details: Arc<[SharedString]>,
    warning: bool,
) -> DiagramRow {
    DiagramRow {
        kind,
        warning,
        target,
        title: title.into(),
        command: None,
        description: None,
        annotation: annotation.into(),
        ordinal: None,
        axis: None,
        graphics: Vec::new(),
        details,
        slot_details: Arc::from([]),
    }
}

/// Must run on a background executor. Only the existing analysis is interpreted;
/// no plan is calculated. CSV is read solely for exact display cells, joined by
/// source span (never by the IDs of a newly parsed document). This also permits
/// an Analysis-only specimen and opening a panel while its first result is old.
pub fn prepare_analysis(analysis: &Analysis) -> PreparedDiagram {
    let plan = &analysis.plan;
    let document = Document::from_text(&plan.inputs.document_source);
    let source_rows: HashMap<_, _> = document
        .rows()
        .iter()
        .map(|row| (row.span.start, row))
        .collect();
    let rows: HashMap<_, _> = plan.rows.iter().map(|row| (row.id, row)).collect();
    let lines: HashMap<_, _> = plan.rows.iter().map(|row| (row.id, row.line)).collect();
    let evidence: HashMap<_, _> = analysis
        .evidence
        .iter()
        .map(|value| (value.row, value))
        .collect();
    let slots: BTreeMap<_, _> = plan.slots.iter().map(|slot| (slot.key, slot)).collect();
    let mut groups: BTreeMap<u64, Vec<SlotKey>> = BTreeMap::new();
    for key in &plan.order.known_slots {
        groups.entry(key.tc).or_default().push(*key);
    }
    let mut incomplete = HashSet::new();
    for gap in &plan.order.gaps {
        if let OrderScope::TestCase(tc) = gap.scope {
            incomplete.insert(tc);
            groups.entry(tc).or_default();
        }
    }
    let mut result = PreparedDiagram {
        catalog_status: match &plan.inputs.catalog {
            None => Some("명령 지식 없음: 분류·창·증거를 정할 수 없음".into()),
            Some(catalog) if catalog.commands.is_empty() => {
                Some("명령 지식에 조회할 명령이 없음".into())
            }
            Some(_) => None,
        },
        unknown_waits: plan
            .rows
            .iter()
            .filter(|row| row.wait_behavior.value().is_none())
            .count(),
        incomplete_order: plan
            .order
            .gaps
            .iter()
            .any(|gap| gap.scope == OrderScope::AllTestCases),
        // hbs_plan.md §3: calculation assumptions and supplied evidence remain
        // unverified even when a time is determined. Detailed provenance below.
        unverified: !plan.rows.is_empty(),
        ..PreparedDiagram::default()
    };
    let reader = RowReader {
        analysis,
        source_rows,
        lines: &lines,
        evidence,
        observations: plan
            .slots
            .iter()
            .flat_map(|slot| {
                slot.rows
                    .iter()
                    .map(move |id| (*id, slot.observation.value().map(|value| value.duration.0)))
            })
            .collect(),
    };
    for (tc, keys) in groups {
        let annotation = if incomplete.contains(&tc) {
            "순서가 불완전함: 이 TC의 자리 못 정한 행 참조"
        } else {
            "TC# → Sequence 실행 순서"
        };
        let mut provenance = vec![annotation.into()];
        labels::basis(&plan.order.basis, &mut provenance);
        result.push(header(
            DiagramRowKind::TestCase,
            SelectionTarget::TestCase(tc),
            format!("TC {tc}"),
            annotation.into(),
            provenance.into(),
            incomplete.contains(&tc),
        ));
        for key in keys {
            let Some(slot) = slots.get(&key) else {
                continue;
            };
            let mut details = Vec::new();
            let observation = detail(
                "공유 관측",
                &slot.observation,
                &lines,
                |value| {
                    let winners = value
                        .determined_by
                        .iter()
                        .filter_map(|id| lines.get(id))
                        .map(|line| line.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let window = if value.rule == Rule::ActionOnlyZero {
                        "추가 공유 대기 없음(inline 동작은 수행)".to_owned()
                    } else {
                        format!("계획 공유 관측 {} ms", value.duration.0)
                    };
                    format!(
                        "{window} · {} · 결정 줄 {winners}",
                        labels::rule(value.rule)
                    )
                },
                &mut details,
            );
            let order = match &slot.action_order.outcome {
                Outcome::Determined(_) => "Action·Wait 파일 순서".to_owned(),
                Outcome::Undetermined(causes) => {
                    format!("Action 순서 미확정 — {}", labels::issues(causes, &lines))
                }
            };
            details.push(order.clone().into());
            labels::basis(&slot.action_order.basis, &mut details);
            let shared: Arc<[SharedString]> = details.into();
            result.push(header(
                DiagramRowKind::Slot,
                target(key),
                format!("슬롯 {} / TC {}", key.sequence, key.tc),
                format!("{observation} · {order}"),
                shared.clone(),
                slot.observation.value().is_none() || slot.action_order.value().is_none(),
            ));
            match &slot.action_order.outcome {
                Outcome::Determined(order) => {
                    for (ordinal, id) in order.iter().enumerate() {
                        if let Some(row) = rows.get(id) {
                            result.push(reader.row(
                                row,
                                Some(ordinal + 1),
                                false,
                                None,
                                shared.clone(),
                            ));
                        }
                    }
                    for id in &slot.rows {
                        if let Some(row) = rows.get(id)
                            && !matches!(
                                row.classification.value(),
                                Some(RowKind::Action | RowKind::Wait)
                            )
                        {
                            result.push(reader.row(row, None, false, None, shared.clone()));
                        }
                    }
                }
                Outcome::Undetermined(_) => {
                    for id in &slot.rows {
                        if let Some(row) = rows.get(id) {
                            result.push(reader.row(row, None, true, None, shared.clone()));
                        }
                    }
                }
            }
        }
    }
    // Unplaced rows stay in source order, grouped after the known cards. Their
    // TC-specific warning is retained even when that TC has no known slot.
    for gap in &plan.order.gaps {
        if let Some(row) = rows.get(&gap.row) {
            result.push(reader.row(
                row,
                None,
                true,
                Some(labels::issues(&gap.issues, &lines)),
                Arc::from([]),
            ));
        }
    }
    result
}

struct RowReader<'a> {
    analysis: &'a Analysis,
    source_rows: HashMap<usize, &'a hbs_doc::Row>,
    lines: &'a HashMap<RowId, usize>,
    evidence: HashMap<RowId, &'a RowEvidence>,
    observations: HashMap<RowId, Option<u64>>,
}

impl RowReader<'_> {
    fn row(
        &self,
        row: &PlannedRow,
        ordinal: Option<usize>,
        unordered: bool,
        gap: Option<String>,
        slot_details: Arc<[SharedString]>,
    ) -> DiagramRow {
        let source_row = self.source_rows.get(&row.span.start).copied();
        let command = cell(source_row, Column::Command);
        let description = cell(source_row, Column::Description);
        let mut details = vec![
            format!("줄 {} · Command: {}", row.line, command).into(),
            format!("Description: {description}").into(),
        ];
        if let Some(raw) = self
            .analysis
            .plan
            .inputs
            .document_source
            .get(row.span.start..row.span.end)
        {
            details.push(format!("원문: {raw}").into());
        }
        let classification = detail(
            "분류",
            &row.classification,
            self.lines,
            |kind| labels::classification(*kind).into(),
            &mut details,
        );
        detail(
            "행 WindowTime",
            &row.window,
            self.lines,
            |value| format!("{} ms(계획 셀 값, 전체 소요 아님)", value.0),
            &mut details,
        );
        detail(
            "대기 성격",
            &row.wait_behavior,
            self.lines,
            |value| match value {
                WaitBehavior::Direct => "직접 대기".into(),
                WaitBehavior::Conditional { timeout_param } => {
                    format!("조건 대기 · 공급 키: {timeout_param}")
                }
                WaitBehavior::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
            },
            &mut details,
        );
        let mut annotations = Vec::new();
        let mut graphics = Vec::new();
        if let Some(wait) = &row.direct_wait {
            let text = detail(
                "직접 대기",
                wait,
                self.lines,
                |value| {
                    Graphic::DirectWait {
                        millis: value.duration.0,
                        source: value.source,
                    }
                    .label()
                },
                &mut details,
            );
            annotations.push(text);
            if let Some(value) = wait.value() {
                graphics.push(Graphic::DirectWait {
                    millis: value.duration.0,
                    source: value.source,
                });
            }
        }
        if matches!(
            row.wait_behavior.value(),
            Some(WaitBehavior::Conditional { .. })
        ) {
            let text = detail(
                "조건 대기",
                &row.conditional_wait_maximum,
                self.lines,
                |value| {
                    Graphic::ConditionalWait {
                        maximum: value.upper_bound.0,
                    }
                    .label()
                },
                &mut details,
            );
            annotations.push(text);
            if let Some(value) = row.conditional_wait_maximum.value() {
                graphics.push(Graphic::ConditionalWait {
                    maximum: value.upper_bound.0,
                });
            }
        }
        if let Some(evidence) = self.evidence.get(&row.id) {
            detail(
                "증거 종류",
                &evidence.kind,
                self.lines,
                |value| match value {
                    EvidenceKind::ReceptionWindow => "수신 구간".into(),
                    EvidenceKind::StateCapture => "상태 확보".into(),
                    EvidenceKind::StoredResult => "저장 결과 검사".into(),
                    EvidenceKind::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
                },
                &mut details,
            );
            match &evidence.status {
                EvidenceStatus::Expect {
                    representation,
                    judgment,
                } => {
                    let text = detail(
                        "증거 표현",
                        representation,
                        self.lines,
                        |value| shape(value).label(),
                        &mut details,
                    );
                    annotations.push(text);
                    if let Some(value) = representation.value() {
                        graphics.push(shape(value));
                    }
                    detail(
                        "판정",
                        judgment,
                        self.lines,
                        |_| "판정 시점 미정".into(),
                        &mut details,
                    );
                    if representation.value().is_none() {
                        annotations.push("판정 시점 미정".into());
                    }
                }
                EvidenceStatus::CannotCheck(fact) => {
                    annotations.push(detail(
                        "증거 표현 불가",
                        fact,
                        self.lines,
                        |_| "미확정".into(),
                        &mut details,
                    ));
                }
            }
        } else {
            details.push("증거 종류: 제공 안 됨 · 이 행은 증거 표현 대상이 아님".into());
        }
        let kind = if gap.is_some() {
            DiagramRowKind::Unplaced
        } else {
            match row.classification.value() {
                Some(RowKind::Action) => DiagramRowKind::Action,
                Some(RowKind::Wait) => DiagramRowKind::Wait,
                Some(RowKind::Expect) => DiagramRowKind::Expect,
                None => {
                    annotations.push(classification);
                    DiagramRowKind::Undetermined
                }
            }
        };
        if let Some(gap) = gap {
            annotations.insert(0, format!("자리 못 정한 행 — {gap}"));
        }
        if unordered {
            annotations.insert(0, "파일 위치로 표시 · 순서 아님".into());
        }
        let title = match ordinal {
            Some(number) => format!("{number} → 줄 {}", row.line),
            None => format!("줄 {}", row.line),
        };
        DiagramRow {
            kind,
            warning: unordered
                || matches!(
                    kind,
                    DiagramRowKind::Unplaced | DiagramRowKind::Undetermined
                )
                || row
                    .direct_wait
                    .as_ref()
                    .is_some_and(|wait| wait.value().is_none())
                || (matches!(
                    row.wait_behavior.value(),
                    Some(WaitBehavior::Conditional { .. })
                ) && row.conditional_wait_maximum.value().is_none())
                || self
                    .evidence
                    .get(&row.id)
                    .is_some_and(|evidence| match &evidence.status {
                        EvidenceStatus::CannotCheck(_) => true,
                        EvidenceStatus::Expect { representation, .. } => {
                            representation.value().is_none()
                        }
                    }),
            target: SelectionTarget::Row(row.id),
            title: title.into(),
            command: Some(command),
            description: Some(description),
            annotation: annotations.join(" · ").into(),
            ordinal,
            axis: if row.classification.value() == Some(&RowKind::Expect) {
                self.observations
                    .get(&row.id)
                    .copied()
                    .flatten()
                    .map(|end| ("계획 0 ms".into(), format!("계획 {end} ms").into()))
            } else {
                None
            },
            graphics,
            details: details.into(),
            slot_details,
        }
    }
}

fn shape(value: &EvidenceShape) -> Graphic {
    match value {
        EvidenceShape::ReceptionWindow { start, end, .. } => Graphic::Reception {
            start: start.0,
            end: end.0,
        },
        EvidenceShape::NearObservationEnd {
            observation_end, ..
        } => Graphic::NearEnd {
            window_end: observation_end.0,
        },
        EvidenceShape::StoredResult { .. } => Graphic::StoredConnection,
    }
}
