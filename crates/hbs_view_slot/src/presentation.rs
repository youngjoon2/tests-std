//! Prepared text and fixed-height row projection for the slot view.
//! Planning remains exclusively in hbs_plan. Both preparation and projection
//! run on the background executor (T077 decision 4; PF-1/PF-3).

use gpui::SharedString;
use hbs_catalog::WaitBehavior;
use hbs_doc::{Column, Document, Input, ParamValue, RowId, Uncertainty};
use hbs_plan::{
    Analysis, DirectWaitSource, Fact, Issue, OrderScope, Outcome, PlannedRow, Reason, RowKind,
    Rule, SlotKey,
};
use hbs_project::selection::SelectionTarget;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlotRowKind {
    TestCase,
    Slot,
    Row,
    Unplaced,
    Param,
    ParamEnd,
}

/// Values are prepared from the parser, never inferred from command knowledge.
/// An empty value remains different from an absent pair (문서 02 §2 L44).
#[derive(Clone, Debug)]
pub struct PreparedParam {
    pub key: SharedString,
    pub value: SharedString,
    pub state_label: SharedString,
}

#[derive(Clone, Debug)]
pub struct PreparedParams {
    /// Exact CSV cell spelling, including its quotes when present.
    pub raw: SharedString,
    pub pairs: Arc<[PreparedParam]>,
    /// Whole-cell uncertainty disables every pair operation (접점 1 §6.5).
    pub unavailable: Option<SharedString>,
    pub empty_label: Option<SharedString>,
}

#[derive(Clone, Debug)]
pub struct EditableRow {
    /// Original analysis identity, not the ID issued by the display reparse.
    pub row: RowId,
    pub line: usize,
    pub command: Option<SharedString>,
    pub window_time: Option<SharedString>,
    pub description: Option<SharedString>,
    pub params: PreparedParams,
}

#[derive(Clone, Debug)]
pub struct SlotRow {
    pub kind: SlotRowKind,
    pub target: SelectionTarget,
    pub slot: Option<SlotKey>,
    pub title: SharedString,
    pub annotation: SharedString,
    pub collapsed_annotation: SharedString,
    /// At most three shared gap-source groups (global, same TC, same Sequence).
    pub cause_lines: Arc<[SharedString]>,
    pub command: Option<SharedString>,
    pub params: Option<SharedString>,
    pub window_time: Option<SharedString>,
    pub description: Option<SharedString>,
    /// Preserved for unplaced rows and unreadable semantic cells, including the
    /// original TC/Sequence text that cannot appear in a known card heading.
    pub raw: Option<SharedString>,
    pub warning: bool,
    pub editable: Option<Arc<EditableRow>>,
    /// Pair index, or the insertion index at ParamEnd. Shared selection still
    /// identifies the source row; this index belongs only to this projection.
    pub param_index: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TargetKey {
    Row(RowId),
    Slot(u64, u64),
    TestCase(u64),
}

impl From<SelectionTarget> for TargetKey {
    fn from(value: SelectionTarget) -> Self {
        match value {
            SelectionTarget::Row(id) => Self::Row(id),
            SelectionTarget::Slot(key) => Self::Slot(key.tc, key.sequence),
            SelectionTarget::TestCase(tc) => Self::TestCase(tc),
        }
    }
}

#[derive(Debug, Default)]
pub struct PreparedSlots {
    pub rows: Vec<Arc<SlotRow>>,
    pub catalog_status: Option<SharedString>,
    pub unknown_waits: usize,
    pub incomplete_order: bool,
    /// Constant-time panel rendering; no formatting or source traversal there.
    pub status: Vec<SharedString>,
    param_rows: HashMap<RowId, Arc<[Arc<SlotRow>]>>,
}

#[derive(Debug, Default)]
pub struct VisibleSlots {
    pub rows: Vec<Arc<SlotRow>>,
    pub slots: Vec<usize>,
    pub cases: Vec<usize>,
    indices: HashMap<TargetKey, usize>,
    item_indices: HashMap<(TargetKey, SlotRowKind, Option<usize>), usize>,
}

impl VisibleSlots {
    /// Hidden children deliberately resolve to their collapsed slot header.
    pub fn index_of(&self, target: SelectionTarget) -> Option<usize> {
        self.indices.get(&target.into()).copied()
    }

    /// Keeps a local pair cursor distinct from the parent row's shared target.
    pub fn index_of_item(
        &self,
        target: SelectionTarget,
        kind: SlotRowKind,
        param_index: Option<usize>,
    ) -> Option<usize> {
        self.item_indices
            .get(&(target.into(), kind, param_index))
            .copied()
    }
}

impl PreparedSlots {
    /// O(rows log(collapsed slots)), without parsing, planning or sorting.
    /// Strings and prepared rows are shared; call on the background executor.
    pub fn project(&self, collapsed: &BTreeSet<SlotKey>) -> VisibleSlots {
        self.project_with_params(collapsed, &HashSet::new())
    }

    /// Expansion is transient row-ID state, never a document edit. Both the
    /// projection and all pair strings are prepared off the UI thread.
    pub fn project_with_params(
        &self,
        collapsed: &BTreeSet<SlotKey>,
        expanded: &HashSet<RowId>,
    ) -> VisibleSlots {
        let mut output = VisibleSlots::default();
        let mut slot_header = None;
        for row in &self.rows {
            let hidden = row.kind == SlotRowKind::Row
                && row.slot.is_some_and(|key| collapsed.contains(&key));
            if hidden {
                if let Some(index) = slot_header {
                    output.indices.insert(row.target.into(), index);
                }
                continue;
            }
            let index = output.rows.len();
            match row.kind {
                SlotRowKind::TestCase => {
                    output.cases.push(index);
                    slot_header = None;
                }
                SlotRowKind::Slot => {
                    output.slots.push(index);
                    slot_header = Some(index);
                }
                SlotRowKind::Row
                | SlotRowKind::Unplaced
                | SlotRowKind::Param
                | SlotRowKind::ParamEnd => {}
            }
            output.indices.insert(row.target.into(), index);
            output
                .item_indices
                .insert((row.target.into(), row.kind, row.param_index), index);
            output.rows.push(row.clone());
            if row.kind == SlotRowKind::Row
                && let SelectionTarget::Row(id) = row.target
                && expanded.contains(&id)
                && let Some(children) = self.param_rows.get(&id)
            {
                for child in children.iter() {
                    output.item_indices.insert(
                        (child.target.into(), child.kind, child.param_index),
                        output.rows.len(),
                    );
                    // Do not replace indices[Row(id)]: shared row selection
                    // must keep resolving to the source row, never a pair.
                    output.rows.push(child.clone());
                }
            }
        }
        output
    }
}

fn slot_target(key: SlotKey) -> SelectionTarget {
    SelectionTarget::Slot(hbs_doc::SlotKey {
        tc: key.tc,
        sequence: key.sequence,
    })
}

fn header(
    kind: SlotRowKind,
    target: SelectionTarget,
    slot: Option<SlotKey>,
    title: String,
    annotation: String,
    collapsed_annotation: String,
    warning: bool,
) -> Arc<SlotRow> {
    Arc::new(SlotRow {
        kind,
        target,
        slot,
        title: title.into(),
        annotation: annotation.into(),
        collapsed_annotation: collapsed_annotation.into(),
        cause_lines: Arc::from([]),
        command: None,
        params: None,
        window_time: None,
        description: None,
        raw: None,
        warning,
        editable: None,
        param_index: None,
    })
}

/// Reads the exact source tied to this analysis, including when that result is
/// old. Reparsed IDs are never used: physical spans join the display cells to
/// the original analysis RowIds. No classification or time is recalculated.
pub(crate) fn prepare_analysis(analysis: &Analysis) -> PreparedSlots {
    let plan = &analysis.plan;
    let document = Document::from_text(&plan.inputs.document_source);
    let source_rows: HashMap<_, _> = document
        .rows()
        .iter()
        .map(|row| (row.span.start, row))
        .collect();
    let rows: HashMap<_, _> = plan.rows.iter().map(|row| (row.id, row)).collect();
    let lines: HashMap<_, _> = plan.rows.iter().map(|row| (row.id, row.line)).collect();
    let slots: BTreeMap<_, _> = plan.slots.iter().map(|slot| (slot.key, slot)).collect();
    let mut groups: BTreeMap<u64, Vec<SlotKey>> = BTreeMap::new();
    for key in &plan.order.known_slots {
        groups.entry(key.tc).or_default().push(*key);
    }
    let mut incomplete_cases = BTreeSet::new();
    let mut global_gaps = Vec::new();
    let mut tc_gaps: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    let mut sequence_gaps: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    for gap in &plan.order.gaps {
        if let OrderScope::TestCase(tc) = gap.scope {
            incomplete_cases.insert(tc);
            groups.entry(tc).or_default();
        }
        if let Some(row) = rows.get(&gap.row) {
            match gap.scope {
                OrderScope::TestCase(tc) => tc_gaps.entry(tc).or_default().push(row.line),
                OrderScope::AllTestCases => match row.sequence.input {
                    Input::Value(sequence) => {
                        sequence_gaps.entry(sequence).or_default().push(row.line)
                    }
                    _ => global_gaps.push(row.line),
                },
            }
        }
    }
    // hbs_plan.md §4: each group is prepared once. A slot can be affected by
    // global unknown identity, unknown Sequence in its TC, or unknown TC with
    // its Sequence. No per-slot scan or copying of all gap strings is needed.
    let global_lines = (!global_gaps.is_empty()).then(|| gap_line_label(&global_gaps));
    let tc_lines: BTreeMap<_, _> = tc_gaps
        .into_iter()
        .map(|(key, lines)| (key, gap_line_label(&lines)))
        .collect();
    let sequence_lines: BTreeMap<_, _> = sequence_gaps
        .into_iter()
        .map(|(key, lines)| (key, gap_line_label(&lines)))
        .collect();
    let catalog_status = match &plan.inputs.catalog {
        None => Some("명령 지식 없음: 분류·창을 정할 수 없음".into()),
        Some(catalog) if catalog.commands.is_empty() => {
            Some("명령 지식에 조회할 명령이 없음".into())
        }
        Some(_) => None,
    };
    let unknown_waits = plan
        .rows
        .iter()
        .filter(|row| row.wait_behavior.value().is_none())
        .count();
    let incomplete_order = plan
        .order
        .gaps
        .iter()
        .any(|gap| gap.scope == OrderScope::AllTestCases);
    let mut notices = Vec::new();
    if let Some(status) = &catalog_status {
        notices.push(format!("{status}"));
    }
    if unknown_waits > 0 {
        notices.push(format!(
            "대기 성격 미제공/미확정 {unknown_waits}행: 조건 대기인지 모름"
        ));
    }
    if incomplete_order {
        notices.push("순서가 불완전함: 전체 TC 범위".into());
    }
    if !plan.rows.is_empty() {
        // hbs_plan.md §3: determined calculations are not integration proof.
        notices.push("계산 가정·공급 지식: 연동 미검증".into());
    }
    let mut result = PreparedSlots {
        rows: Vec::new(),
        catalog_status,
        unknown_waits,
        incomplete_order,
        status: notices.into_iter().map(SharedString::from).collect(),
        param_rows: HashMap::new(),
    };
    let reader = RowReader {
        source: &plan.inputs.document_source,
        source_rows,
        lines: &lines,
    };
    for (tc, keys) in groups {
        let annotation = if incomplete_cases.contains(&tc) {
            "순서가 불완전함: 이 TC의 자리 못 정한 행 참조"
        } else {
            "TC# → Sequence 순서"
        };
        result.rows.push(header(
            SlotRowKind::TestCase,
            SelectionTarget::TestCase(tc),
            None,
            format!("TC {tc}"),
            annotation.into(),
            annotation.into(),
            incomplete_cases.contains(&tc),
        ));
        for key in keys {
            let Some(slot) = slots.get(&key) else {
                continue;
            };
            let observation = match &slot.observation.outcome {
                Outcome::Determined(value) => {
                    let winners = value
                        .determined_by
                        .iter()
                        .filter_map(|id| lines.get(id))
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let window = if value.rule == Rule::ActionOnlyZero {
                        "계획: 추가 공유 대기 없음(inline 동작은 수행)".to_owned()
                    } else {
                        format!("계획 공유 관측 {} ms", value.duration.0)
                    };
                    format!("{window} · {} · 결정 줄 {winners}", rule_label(value.rule))
                }
                Outcome::Undetermined(issues) => {
                    format!("계획 공유 관측 미확정 — {}", issue_text(issues, &lines))
                }
            };
            let mut counts = [0; 4];
            for id in &slot.rows {
                if let Some(row) = rows.get(id) {
                    let index = match row.classification.value() {
                        Some(RowKind::Action) => 0,
                        Some(RowKind::Expect) => 1,
                        Some(RowKind::Wait) => 2,
                        None => 3,
                    };
                    counts[index] += 1;
                }
            }
            // T077 decision 7; ux.md §10: purpose source is unspecified.
            let collapsed = format!(
                "목적: 정해지지 않음 · {observation} · Action {} · Expect {} · Wait {} · 분류 미확정 {}",
                counts[0], counts[1], counts[2], counts[3]
            );
            let mut card = header(
                SlotRowKind::Slot,
                slot_target(key),
                Some(key),
                format!("Sequence {}", key.sequence),
                observation,
                collapsed,
                slot.observation.value().is_none(),
            );
            let causes = [
                global_lines.as_ref(),
                tc_lines.get(&key.tc),
                sequence_lines.get(&key.sequence),
            ]
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
            Arc::make_mut(&mut card).cause_lines = causes.into();
            result.rows.push(card);
            // 문서 03 §1 L9; HC-149. Keep every row in the plan's file order.
            for id in &slot.rows {
                if let Some(row) = rows.get(id) {
                    let prepared = reader.read(row, Some(key), None);
                    if let Some(editable) = &prepared.editable {
                        result
                            .param_rows
                            .insert(row.id, prepare_param_rows(&prepared, editable));
                    }
                    result.rows.push(prepared);
                }
            }
        }
    }
    for gap in &plan.order.gaps {
        if let Some(row) = rows.get(&gap.row) {
            result
                .rows
                .push(reader.read(row, None, Some(issue_text(&gap.issues, &lines))));
        }
    }
    result
}

fn gap_line_label(lines: &[usize]) -> SharedString {
    format!(
        "소속 미확정 원인 줄: {}",
        lines
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    )
    .into()
}

fn prepare_param_rows(parent: &SlotRow, editable: &Arc<EditableRow>) -> Arc<[Arc<SlotRow>]> {
    let params = &editable.params;
    if params.unavailable.is_some() {
        // The parent row already contains the exact raw cell and its reason.
        // Never offer even a seemingly valid pair from an unresolved cell.
        return Arc::from([]);
    }
    let mut result = Vec::with_capacity(params.pairs.len() + 1);
    for (index, pair) in params.pairs.iter().enumerate() {
        let annotation = pair.state_label.clone();
        result.push(Arc::new(SlotRow {
            kind: SlotRowKind::Param,
            target: parent.target,
            slot: parent.slot,
            title: format!("줄 {} · 쌍 {}", editable.line, index + 1).into(),
            annotation: annotation.clone(),
            collapsed_annotation: annotation,
            cause_lines: Arc::from([]),
            command: Some(pair.key.clone()),
            params: Some(pair.value.clone()),
            window_time: None,
            description: None,
            raw: None,
            warning: false,
            editable: Some(editable.clone()),
            param_index: Some(index),
        }));
    }
    let annotation = params
        .empty_label
        .clone()
        .unwrap_or_else(|| "Params 끝에 쌍 넣기".into());
    result.push(Arc::new(SlotRow {
        kind: SlotRowKind::ParamEnd,
        target: parent.target,
        slot: parent.slot,
        title: format!("줄 {} · 쌍 넣기", editable.line).into(),
        annotation: annotation.clone(),
        collapsed_annotation: annotation,
        cause_lines: Arc::from([]),
        command: None,
        params: None,
        window_time: None,
        description: None,
        raw: None,
        warning: false,
        editable: Some(editable.clone()),
        param_index: Some(params.pairs.len()),
    }));
    result.into()
}

struct RowReader<'a> {
    source: &'a str,
    source_rows: HashMap<usize, &'a hbs_doc::Row>,
    lines: &'a HashMap<RowId, usize>,
}

impl RowReader<'_> {
    fn decoded_cell(&self, row: Option<&hbs_doc::Row>, column: Column) -> Option<SharedString> {
        row.and_then(|row| row.cell(column))
            .and_then(|cell| cell.decoded().ok())
            .map(|value| value.to_owned().into())
    }

    fn params(&self, row: Option<&hbs_doc::Row>) -> PreparedParams {
        let cell = row.and_then(|row| row.cell(Column::Params));
        let raw = cell
            .and_then(|cell| self.source.get(cell.span().start..cell.span().end))
            .map(|value| SharedString::from(value.to_owned()));
        let mut prepared = PreparedParams {
            raw: raw.unwrap_or_else(|| "Params 원문 셀을 읽을 수 없음".into()),
            pairs: Arc::from([]),
            unavailable: None,
            empty_label: None,
        };
        let Some(row) = row else {
            prepared.unavailable = Some("행 원문을 읽을 수 없음".into());
            return prepared;
        };
        if cell.is_none() {
            prepared.unavailable = Some("Params 셀을 읽을 수 없음".into());
            return prepared;
        }
        match row.params.input {
            Input::Unresolved(reason) => {
                prepared.unavailable = Some(uncertainty_label(reason).into());
                return prepared;
            }
            Input::Empty => {
                prepared.empty_label = Some("Params 생략(쌍 없음) · 쌍 넣기".into());
            }
            Input::DashAsEmpty => {
                prepared.empty_label =
                    Some("Params `-`(빈 셀로 읽음, HC-148 연동 미검증) · 쌍 넣기".into());
            }
            Input::Value(()) => {}
        }
        let mut pairs = Vec::with_capacity(row.params.pairs.len());
        for pair in &row.params.pairs {
            let Some(key) = &pair.key else {
                prepared.unavailable = Some("Params 키를 읽을 수 없음".into());
                return prepared;
            };
            // 문서 02 §2 L44: literal states do not imply catalog types.
            let (value, state_label): (SharedString, &str) = match &pair.value {
                Input::Empty => ("".into(), "빈 값(키는 있음)"),
                Input::Value(ParamValue::ZeroLiteral) => ("0".into(), "0 글자"),
                Input::Value(ParamValue::FalseLiteral) => ("false".into(), "false 글자"),
                Input::Value(ParamValue::Text(value)) => (value.clone().into(), "글자 값"),
                Input::DashAsEmpty => ("-".into(), "dash 입력(빈 값 의미는 연동 미검증)"),
                Input::Unresolved(reason) => {
                    prepared.unavailable = Some(uncertainty_label(*reason).into());
                    return prepared;
                }
            };
            pairs.push(PreparedParam {
                key: key.clone().into(),
                value,
                state_label: state_label.into(),
            });
        }
        prepared.pairs = pairs.into();
        prepared
    }

    fn cell(
        &self,
        row: Option<&hbs_doc::Row>,
        column: Column,
        notes: &mut Vec<String>,
    ) -> SharedString {
        let Some(cell) = row.and_then(|row| row.cell(column)) else {
            return format!("{} 셀을 읽을 수 없음", column.name()).into();
        };
        let raw = self.source.get(cell.span().start..cell.span().end);
        if column == Column::WindowTime {
            return match raw {
                Some(value) => value.to_owned().into(),
                None => "원문 범위를 읽을 수 없음".into(),
            };
        }
        match cell.decoded() {
            Ok(value) => value.to_owned().into(),
            Err(reason) => {
                notes.push(format!(
                    "{} 읽지 못함: {}",
                    column.name(),
                    uncertainty_label(reason)
                ));
                match raw {
                    Some(value) => value.to_owned().into(),
                    None => "원문 범위를 읽을 수 없음".into(),
                }
            }
        }
    }

    fn read(&self, row: &PlannedRow, slot: Option<SlotKey>, gap: Option<String>) -> Arc<SlotRow> {
        let source_row = self.source_rows.get(&row.span.start).copied();
        let mut notes = Vec::new();
        if let Some(gap) = &gap {
            notes.push(format!("자리 못 정한 행 — {gap}"));
        }
        notes.push(format!(
            "분류 {}",
            fact_text(&row.classification, self.lines, |value| match value {
                RowKind::Action => "Action".into(),
                RowKind::Expect => "Expect".into(),
                RowKind::Wait => "Wait".into(),
            })
        ));
        let command = self.cell(source_row, Column::Command, &mut notes);
        match &row.command {
            Some(Input::Empty) => notes.push("명령 이름 비어 있음".into()),
            Some(Input::Unresolved(reason)) => {
                notes.push(format!("명령 읽지 못함: {}", uncertainty_label(*reason)))
            }
            None => notes.push("명령 셀을 읽을 수 없음".into()),
            Some(Input::Value(_) | Input::DashAsEmpty) => {}
        }
        let params = self.cell(source_row, Column::Params, &mut notes);
        let prepared_params = self.params(source_row);
        if let Some(reason) = &prepared_params.unavailable {
            notes.push(format!(
                "Params 쌍 편집 불가: {reason} · 원문 {}",
                prepared_params.raw
            ));
        }
        let window_time = self.cell(source_row, Column::WindowTime, &mut notes);
        let description = self.cell(source_row, Column::Description, &mut notes);
        // 문서 02 §1 L20, Rule::EmptyWindowTimeIsZero; HC-148. Do not
        // replace the raw WindowTime cell with these interpreted values.
        match row.window_time.input {
            Input::Empty => notes.push("빈 값: 0으로 읽음(문서 02 §1)".into()),
            Input::DashAsEmpty => {
                notes.push("`-`: 빈 값으로 보고 0으로 읽음(가정 HC-148, 연동 미검증)".into())
            }
            Input::Unresolved(reason) => notes.push(format!(
                "WindowTime 읽지 못함: {}",
                uncertainty_label(reason)
            )),
            Input::Value(_) => {}
        }
        if row.classification.value() == Some(&RowKind::Wait)
            && let Some(wait) = &row.direct_wait
        {
            notes.push(format!(
                "직접 대기 {}",
                fact_text(wait, self.lines, |value| format!(
                    "{} ms(계획) · 근거 {}",
                    value.duration.0,
                    match value.source {
                        DirectWaitSource::ExplicitParam => "waitTime",
                        DirectWaitSource::WindowTime => "WindowTime",
                    }
                ))
            ));
        }
        // hbs_plan.md §6.1: conditional behavior is independent of row kind.
        // In particular, Wait + Conditional is a reported mismatch, not a
        // usable maximum; Action + Conditional may have a known upper bound.
        if matches!(
            row.wait_behavior.value(),
            Some(WaitBehavior::Conditional { .. })
        ) {
            notes.push(format!(
                "조건 대기 {}",
                fact_text(&row.conditional_wait_maximum, self.lines, |value| format!(
                    "최대 {} ms(계획 상한. 조건이 먼저 충족되면 더 짧을 수 있음)",
                    value.upper_bound.0
                ))
            ));
        }
        let broken = source_row.is_none_or(|row| {
            [
                Column::Command,
                Column::Params,
                Column::WindowTime,
                Column::Description,
            ]
            .iter()
            .any(|column| row.cell(*column).is_none())
        });
        let raw = if broken || gap.is_some() {
            self.source
                .get(row.span.start..row.span.end)
                .map(|value| value.to_owned().into())
        } else {
            None
        };
        let annotation: SharedString = notes.join(" · ").into();
        let editable = Arc::new(EditableRow {
            row: row.id,
            line: row.line,
            command: self.decoded_cell(source_row, Column::Command),
            window_time: self.decoded_cell(source_row, Column::WindowTime),
            description: self.decoded_cell(source_row, Column::Description),
            params: prepared_params,
        });
        Arc::new(SlotRow {
            kind: if gap.is_some() {
                SlotRowKind::Unplaced
            } else {
                SlotRowKind::Row
            },
            target: SelectionTarget::Row(row.id),
            slot,
            title: format!("줄 {}", row.line).into(),
            annotation: annotation.clone(),
            collapsed_annotation: annotation,
            cause_lines: Arc::from([]),
            command: Some(command),
            params: Some(params),
            window_time: Some(window_time),
            description: Some(description),
            raw,
            warning: gap.is_some()
                || row.classification.value().is_none()
                || matches!(row.window_time.input, Input::Unresolved(_))
                || editable.params.unavailable.is_some(),
            editable: Some(editable),
            param_index: None,
        })
    }
}

fn fact_text<T>(
    fact: &Fact<T>,
    lines: &HashMap<RowId, usize>,
    value: impl FnOnce(&T) -> String,
) -> String {
    match &fact.outcome {
        Outcome::Determined(item) => value(item),
        Outcome::Undetermined(issues) => format!("미확정 — {}", issue_text(issues, lines)),
    }
}

fn issue_text(issues: &[Issue], lines: &HashMap<RowId, usize>) -> String {
    issues
        .iter()
        .map(|issue| {
            let prefix = match issue.row.and_then(|id| lines.get(&id)) {
                Some(line) => format!("줄 {line}: "),
                None => String::new(),
            };
            format!("{prefix}{}", reason_label(&issue.reason))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

// Four observation labels follow Rule::reference(): 문서 03 §1 L14–17.
// Other Rule variants expose their own source rather than inventing a rule.
fn rule_label(rule: Rule) -> &'static str {
    match rule {
        Rule::ActionMaximum => "Action 최댓값",
        Rule::ExpectMaximum => "Expect-only 최장",
        Rule::ActionExpectZeroMinimum => "최소 관측(계획 5 ms)",
        Rule::ActionOnlyZero => "zero-cycle",
        _ => rule.reference(),
    }
}

// Reader vocabulary: hbs_doc public Uncertainty, HC-146–150, HC-187/189/191.
// These are displayed reasons; no input is reinterpreted or normalized.
pub(crate) fn uncertainty_label(value: Uncertainty) -> &'static str {
    match value {
        Uncertainty::HeaderUnavailable => "헤더를 읽을 수 없음",
        Uncertainty::MalformedRow => "행 형식이 깨짐",
        Uncertainty::CsvQuotePlacement => "CSV 인용 위치 미확정",
        Uncertainty::UnclosedCsvQuote => "CSV 인용이 닫히지 않음",
        Uncertainty::QuotedLineBreak => "인용 안 줄바꿈 미확정",
        Uncertainty::MixedLineEndings => "줄바꿈 종류가 섞임",
        Uncertainty::LoneCarriageReturn => "단독 CR 줄바꿈",
        Uncertainty::WhitespaceOnlyLine => "공백만 있는 행",
        Uncertainty::DashIdentity => "번호·명령의 dash 의미 미확정",
        Uncertainty::EmptyIdentity => "번호가 비어 있음",
        Uncertainty::ZeroIdentity => "0 번호 의미 미확정",
        Uncertainty::LeadingZeroIdentity => "앞자리 0 번호 의미 미확정",
        Uncertainty::SignedIdentity => "부호 있는 번호 의미 미확정",
        Uncertainty::NonDecimalInteger => "십진 정수 표기 아님",
        Uncertainty::IntegerOverflow => "Studio 정수 표현 범위 초과",
        Uncertainty::WindowTimeNotation => "WindowTime 숫자 표기 미확정",
        Uncertainty::LegacyTimeoutMeaning => "legacy Timeout 의미 미확정",
        Uncertainty::SingleQuotedParams => "Params 작은따옴표 의미 미확정",
        Uncertainty::ParamsQuoteSyntax => "Params 인용 문법 미확정",
        Uncertainty::SurroundingWhitespace => "둘레 공백 의미 미확정",
        Uncertainty::EmptyParamPair => "빈 Params 쌍",
        Uncertainty::DuplicateParamKey => "중복 Params 키",
        Uncertainty::ParamKeyCase => "Params 키 대소문자 후보",
        Uncertainty::InvalidParamPair => "Params 쌍 형식 미확정",
    }
}

// Every arm translates hbs_plan.md §7/§13 typed reasons. Wait strings follow
// 문서 03 §3 L42–51; raw supplied payloads and ambiguity candidates survive.
pub(crate) fn reason_label(value: &Reason) -> String {
    match value {
        Reason::CatalogUnavailable => "명령 지식 없음".into(),
        Reason::CommandMissing => "공급된 명령 지식에 일치하는 명령 없음".into(),
        Reason::AmbiguousCommand { candidates } => {
            format!("명령 후보가 여럿: 지식 항목 번호(0부터) {candidates:?}")
        }
        Reason::ClassificationNotProvided => "분류 제공 안 됨".into(),
        Reason::OtherClassification(raw) => format!("이 버전이 모르는 분류: {raw}"),
        Reason::CommandCellUnavailable => "Command 셀을 읽을 수 없음".into(),
        Reason::CommandCellEmpty => "Command 셀이 비어 있음".into(),
        Reason::DocumentInput(value) => uncertainty_label(*value).into(),
        Reason::IdentityUnavailable { column, input } => format!(
            "{} 소속 미확정: {}",
            column.name(),
            match input {
                Input::Value(value) => value.to_string(),
                Input::Empty => "빈 값".into(),
                Input::DashAsEmpty => "dash".into(),
                Input::Unresolved(reason) => uncertainty_label(*reason).into(),
            }
        ),
        Reason::UnplacedRows(scope) => format!(
            "자리 못 정한 행의 영향({}); 아래 미배치 행의 원인 줄 참조",
            match scope {
                OrderScope::AllTestCases => "전체 TC".into(),
                OrderScope::TestCase(tc) => format!("TC {tc}"),
            }
        ),
        Reason::LegacyTimeoutMeaning => "legacy Timeout 시간 의미 미정".into(),
        Reason::AmbiguousWaitTime => "waitTime 키가 여럿".into(),
        Reason::EmptyWaitTime => "명시 waitTime 값이 비어 있음".into(),
        Reason::WaitTimeNotation => "waitTime 숫자 표기 미확정".into(),
        Reason::WaitTimeOverflow => "waitTime이 Studio 표현 범위를 넘음".into(),
        Reason::NonPositiveWaitTime => "명시 waitTime이 양수가 아님".into(),
        Reason::WaitCompositionUnspecified => "Wait와 공유 cycle의 합성 미정".into(),
        Reason::RolesNotProvided => "역할 제공 안 됨".into(),
        Reason::EmptyRolesNotExhaustive => "빈 역할 목록의 완전성 미확정".into(),
        Reason::OtherRole(raw) => format!("이 버전이 모르는 역할: {raw}"),
        Reason::ContextParamNotProvided => "context 키 제공 안 됨".into(),
        Reason::EmptyContextParam => "context 키가 비어 있음".into(),
        Reason::MissingResourceKey(raw) => format!("자원 키 없음: {raw}"),
        Reason::AmbiguousResourceKey(raw) => format!("자원 키 후보가 여럿: {raw}"),
        Reason::EmptyResourceKey => "자원 키 값이 비어 있음".into(),
        Reason::RelationOrderIncomplete => "관계 순서 미확정".into(),
        Reason::RelationParticipationIncomplete => "관계 참여 미확정".into(),
        Reason::RelationSlotOrderUnspecified(key) => format!(
            "슬롯 내부 관계 순서 미확정: TC {} / Sequence {}",
            key.tc, key.sequence
        ),
        Reason::SameRowRoleOrder => "같은 행의 역할 순서 미확정".into(),
        Reason::DifferentEditSessions => "편집 세션이 다름".into(),
        Reason::DifferentCatalogs => "명령 지식이 다름".into(),
        Reason::EvidenceRangeNotModeled => "증거 소비 관계 미확정".into(),
        Reason::ChannelIdentityNotProvided => "채널 정체성 제공 안 됨".into(),
        Reason::SlotActionOrderIncomplete(key) => format!(
            "Action 순서 미확정: TC {} / Sequence {} 참조",
            key.tc, key.sequence
        ),
        Reason::EvidenceKindNotProvided => "증거 종류 제공 안 됨".into(),
        Reason::OtherEvidenceKind(raw) => format!("이 버전이 모르는 증거 종류: {raw}"),
        Reason::ClassificationEvidenceMismatch => "분류와 증거 종류가 맞지 않음".into(),
        Reason::SlotObservationIncomplete(key) => format!(
            "관측 창 미확정: TC {} / Sequence {} 참조",
            key.tc, key.sequence
        ),
        Reason::EvidenceRowUnplaced => "증거 행의 슬롯 미확정; 미배치 행 참조".into(),
        Reason::JudgmentTimeUnspecified => "판정 시점 미정".into(),
        Reason::WaitBehaviorNotProvided => "대기 성격 제공 안 됨: 조건 대기인지 모름".into(),
        Reason::OtherWaitBehavior(raw) => format!("이 버전이 모르는 대기 성격: {raw}"),
        Reason::ClassificationWaitMismatch => "분류와 대기 성격이 맞지 않음".into(),
        Reason::DirectWaitHasNoConditionalMaximum => {
            "직접 대기는 별도 사실; 조건 대기 상한 없음".into()
        }
        Reason::MissingConditionalWaitParam(raw) => format!("조건 대기 키 없음: {raw}"),
        Reason::AmbiguousConditionalWaitParam(raw) => format!("조건 대기 키 후보가 여럿: {raw}"),
        Reason::EmptyConditionalWaitMaximum => "조건 대기 최대값이 비어 있음".into(),
        Reason::ConditionalWaitMaximumNotation => "조건 대기 최대값의 숫자 표기 미확정".into(),
        Reason::ConditionalWaitMaximumOverflow => {
            "조건 대기 최대값이 Studio 표현 범위를 넘음".into()
        }
        Reason::NonPositiveConditionalWaitMaximum => "조건 대기 최대값이 양수가 아님".into(),
        Reason::ConditionalWaitCycleUnspecified => "조건 대기의 cycle 기여 미정".into(),
    }
}

#[cfg(test)]
#[path = "presentation_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "params_presentation_tests.rs"]
mod params_tests;
