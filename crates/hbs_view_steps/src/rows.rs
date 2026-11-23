//! Background preparation of fixed-height rows. No binding or time estimation lives here.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui::SharedString;
use hbs_plan::{
    Count, Lane, Length, LengthUnknown, MarkMode, PlanValue, Projected, ProjectedKind,
    ProjectedMark, ProjectedWindow, SourceMap, WindowAnchor,
};
use hbs_schema::{Severity, Value};
use hbs_text::{LineId, TextDocument};
use hbs_ui::tree::{TreeRow, TreeSource};
use hbs_workspace::DocumentAnalysis;

use crate::CardRecord;

#[derive(Clone)]
pub(crate) struct Row {
    pub(crate) line: Option<LineId>,
    pub(crate) parent: Option<usize>,
    pub(crate) label: SharedString,
    pub(crate) detail: Option<SharedString>,
    pub(crate) container: bool,
    pub(crate) initially_folded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FoldKey {
    Line(LineId),
    Imported(usize),
}
impl FoldKey {
    pub(crate) fn at(index: usize, row: &Row) -> Self {
        row.line.map_or(Self::Imported(index), Self::Line)
    }
}

pub(crate) struct Built {
    pub(crate) cards: Arc<[CardRecord]>,
    pub(crate) rows: Arc<[Row]>,
    pub(crate) lines: HashMap<LineId, usize>,
    pub(crate) card_lines: HashSet<LineId>,
}

/// The immutable visible row index. Every TreeSource lookup is independent of document size.
#[derive(Clone)]
pub(crate) struct Source {
    pub(crate) rows: Arc<[TreeRow]>,
    pub(crate) lines: Arc<[Option<LineId>]>,
    parents: Arc<[Option<usize>]>,
    positions: Arc<HashMap<String, usize>>,
    pub(crate) line_positions: Arc<HashMap<LineId, usize>>,
    pub(crate) indices: Arc<[usize]>,
}

impl Source {
    pub(crate) fn new(built: &Built, folded: &HashSet<FoldKey>) -> Self {
        let mut rows = Vec::<TreeRow>::new();
        let mut lines = Vec::new();
        let mut parents = Vec::new();
        let mut positions = HashMap::new();
        let mut line_positions = HashMap::new();
        let mut indices = Vec::new();
        let mut shown = vec![None; built.rows.len()];
        for (index, row) in built.rows.iter().enumerate() {
            let parent = match row.parent {
                Some(parent) => {
                    if folded.contains(&FoldKey::at(parent, &built.rows[parent])) {
                        continue;
                    }
                    let Some(parent) = shown[parent] else {
                        continue;
                    };
                    Some(parent)
                }
                None => None,
            };
            let id = format!("row-{index}");
            let depth = parent.map_or(0, |parent: usize| rows[parent].depth + 1);
            positions.insert(id.clone(), rows.len());
            if let Some(line) = row.line {
                line_positions.entry(line).or_insert(rows.len());
            }
            shown[index] = Some(rows.len());
            rows.push(TreeRow {
                id: id.into(),
                depth,
                label: row.label.clone(),
                detail: row.detail.clone(),
                icon: None,
                expanded: row
                    .container
                    .then(|| !folded.contains(&FoldKey::at(index, row))),
            });
            lines.push(row.line);
            indices.push(index);
            parents.push(parent);
        }
        Self {
            rows: rows.into(),
            lines: lines.into(),
            parents: parents.into(),
            positions: Arc::new(positions),
            line_positions: Arc::new(line_positions),
            indices: indices.into(),
        }
    }
    pub(crate) fn empty() -> Self {
        Self {
            rows: Arc::from([]),
            lines: Arc::from([]),
            parents: Arc::from([]),
            positions: Arc::new(HashMap::new()),
            line_positions: Arc::new(HashMap::new()),
            indices: Arc::from([]),
        }
    }
}
impl TreeSource for Source {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        self.rows.get(index).cloned()
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
    fn parent(&self, index: usize) -> Option<usize> {
        self.parents.get(index).copied().flatten()
    }
}

struct Builder<'a> {
    text: &'a TextDocument,
    file: u32,
    rows: Vec<Row>,
    cards: Vec<CardRecord>,
    lines: HashMap<LineId, usize>,
}
impl Built {
    pub(crate) fn new(analysis: &DocumentAnalysis, text: &TextDocument) -> Self {
        let mut builder = Builder {
            text,
            file: 0,
            rows: Vec::new(),
            cards: Vec::new(),
            lines: HashMap::new(),
        };
        if let Some(projection) = &analysis.projection {
            builder.file = projection.file;
            builder.parts(&projection.setup, None, false);
            for test in &projection.tests {
                let detail = test.skip.as_ref().map(|reason| match reason {
                    hbs_schema::SkipReason::NotApplicable
                    | hbs_schema::SkipReason::FeatureMissing => {
                        format!("건너뜀({})", reason.as_str())
                    }
                    other => format!("건너뜀(이 버전이 모르는 값 {other:?})"),
                });
                let parent =
                    builder.row(&test.source, None, test.title.clone(), detail, true, false);
                for mark in &test.watches {
                    builder.mark(mark, parent);
                }
                builder.parts(&test.setup, Some(parent), false);
                builder.parts(&test.body, Some(parent), false);
                builder.parts(&test.teardown, Some(parent), false);
            }
            builder.parts(&projection.teardown, None, false);
        }
        // Unresolved findings name a raw command even when no plan node represents it.
        // They do not acquire a fabricated ProjectedKind or a duration.
        let mut parents = HashMap::new();
        let mut steps = HashMap::new();
        let mut teardowns = HashSet::new();
        if let Some(script) = &analysis.script {
            let mut pending = vec![(None, script.nodes.as_slice())];
            while let Some((parent, nodes)) = pending.pop() {
                for node in nodes {
                    parents.insert(node.line, parent);
                    if let hbs_script::NodeKind::Step(title) = &node.kind {
                        steps.insert(
                            node.line,
                            title
                                .as_ref()
                                .map(|title| Arc::<str>::from(title.value.as_str())),
                        );
                    }
                    if matches!(node.kind, hbs_script::NodeKind::Teardown) {
                        teardowns.insert(node.line);
                    }
                    pending.push((Some(node.line), node.children.as_slice()));
                }
            }
        }
        let old_rows = builder.rows.len();
        let mut raw_cards = Vec::<CardRecord>::new();
        let mut unresolved = HashSet::new();
        for finding in analysis
            .findings
            .iter()
            .filter(|finding| finding.diagnostic.severity == Severity::Unresolved)
        {
            let Some(position) = text.position(finding.diagnostic.range.start) else {
                continue;
            };
            let Some(line) = text.lines().get(position.line - 1) else {
                continue;
            };
            if !unresolved.insert(line.id) {
                continue;
            }
            if let Some(card) = builder
                .cards
                .iter_mut()
                .find(|card| card.source.line == line.id && card.source.file == builder.file)
            {
                card.unresolved = true;
                if let Some(&index) = builder.lines.get(&line.id) {
                    builder.rows[index].detail = Some("풀리지 않음".into());
                }
                continue;
            }
            let source = SourceMap {
                file: builder.file,
                line: line.id,
                range: line.content,
            };
            let raw = builder.raw(&source);
            let mut ancestor = parents.get(&line.id).copied().flatten();
            let mut parent = None;
            let mut step = None;
            while let Some(line) = ancestor {
                if parent.is_none() {
                    parent = builder.lines.get(&line).copied();
                }
                if steps.contains_key(&line) {
                    step = Some(line);
                }
                ancestor = parents.get(&line).copied().flatten();
            }
            if let Some(step) = step {
                if let Some(card) = builder
                    .cards
                    .iter_mut()
                    .chain(raw_cards.iter_mut())
                    .find(|card| card.source.file == builder.file && card.source.line == step)
                {
                    card.unresolved = true;
                } else if let Some(step_line) = text.line(step) {
                    let step_source = SourceMap {
                        file: builder.file,
                        line: step,
                        range: step_line.content,
                    };
                    let step_raw = builder.raw(&step_source);
                    raw_cards.push(CardRecord {
                        source: step_source,
                        title: steps.get(&step).cloned().flatten(),
                        raw: Arc::from(step_raw.as_str()),
                        unresolved: true,
                        parts: Arc::from([]),
                    });
                    parent = Some(builder.row(
                        &step_source,
                        parent,
                        step_raw,
                        Some("풀리지 않음".to_owned()),
                        true,
                        false,
                    ));
                }
            } else {
                raw_cards.push(CardRecord {
                    source,
                    title: None,
                    raw: Arc::from(raw.as_str()),
                    unresolved: true,
                    parts: Arc::from([]),
                });
            }
            if let Some(&index) = builder.lines.get(&line.id) {
                builder.rows[index].detail = Some("풀리지 않음".into());
                continue;
            }
            builder.lines.insert(line.id, builder.rows.len());
            builder.rows.push(Row {
                line: Some(line.id),
                parent,
                label: raw.into(),
                detail: Some("풀리지 않음".into()),
                container: false,
                initially_folded: false,
            });
        }
        builder.insert_raw_rows(old_rows, &parents, &teardowns);
        raw_cards.sort_by_key(|card| builder.lines.get(&card.source.line).copied());
        for card in raw_cards {
            let at = builder.lines.get(&card.source.line).copied();
            let index = builder
                .cards
                .iter()
                .position(|other| {
                    other.source.file == builder.file
                        && builder.lines.get(&other.source.line).copied() > at
                })
                .unwrap_or(builder.cards.len());
            builder.cards.insert(index, card);
        }
        Self {
            card_lines: builder
                .cards
                .iter()
                .filter(|card| card.source.file == builder.file)
                .map(|card| card.source.line)
                .collect(),
            cards: builder.cards.into(),
            rows: builder.rows.into(),
            lines: builder.lines,
        }
    }

    pub(crate) fn initial_folds(&self) -> HashSet<FoldKey> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.initially_folded)
            .map(|(index, row)| FoldKey::at(index, row))
            .collect()
    }
}

impl Builder<'_> {
    fn insert_raw_rows(
        &mut self,
        old_rows: usize,
        parents: &HashMap<LineId, Option<LineId>>,
        teardowns: &HashSet<LineId>,
    ) {
        if old_rows == self.rows.len() {
            return;
        }
        let root = self.rows.len();
        let mut children = vec![Vec::new(); root + 1];
        for (index, row) in self.rows.iter().enumerate().take(old_rows) {
            children[row.parent.unwrap_or(root)].push(index);
        }
        let key = |line: LineId| {
            let mut ancestor = Some(line);
            let mut teardown = false;
            while let Some(line) = ancestor {
                teardown |= teardowns.contains(&line);
                ancestor = parents.get(&line).copied().flatten();
            }
            (teardown, self.text.line(line).map(|line| line.number))
        };
        for index in old_rows..root {
            let row = &self.rows[index];
            let siblings = &mut children[row.parent.unwrap_or(root)];
            let at = siblings
                .iter()
                .position(|&other| {
                    self.rows[other]
                        .line
                        .is_some_and(|line| Some(key(line)) > row.line.map(&key))
                })
                .unwrap_or(siblings.len());
            siblings.insert(at, index);
        }
        let mut pending = children[root].iter().rev().copied().collect::<Vec<_>>();
        let mut rows = Vec::with_capacity(root);
        let mut positions = vec![0; root];
        self.lines.clear();
        while let Some(index) = pending.pop() {
            positions[index] = rows.len();
            let mut row = self.rows[index].clone();
            row.parent = row.parent.map(|parent| positions[parent]);
            if let Some(line) = row.line {
                self.lines.entry(line).or_insert(rows.len());
            }
            rows.push(row);
            pending.extend(children[index].iter().rev().copied());
        }
        self.rows = rows;
    }
    fn raw(&self, source: &SourceMap) -> String {
        if source.file != self.file {
            return "제공 안 됨".to_owned();
        }
        self.text
            .text(source.range)
            .map_or_else(|| "제공 안 됨".to_owned(), str::to_owned)
    }
    fn row(
        &mut self,
        source: &SourceMap,
        parent: Option<usize>,
        label: String,
        detail: Option<String>,
        container: bool,
        folded: bool,
    ) -> usize {
        let index = self.rows.len();
        let line = (source.file == self.file).then_some(source.line);
        if let Some(line) = line {
            self.lines.entry(line).or_insert(index);
        }
        self.rows.push(Row {
            line,
            parent,
            label: label.into(),
            detail: detail.map(SharedString::from),
            container,
            initially_folded: folded,
        });
        index
    }
    fn parts(&mut self, parts: &[Projected], parent: Option<usize>, inside_step: bool) {
        for part in parts {
            self.part(part, parent, inside_step);
        }
    }
    fn part(&mut self, part: &Projected, parent: Option<usize>, inside_step: bool) {
        let raw = self.raw(&part.source);
        if !inside_step || matches!(part.kind, ProjectedKind::Step { .. }) {
            let (title, parts) = match &part.kind {
                ProjectedKind::Step { title, parts } => {
                    (title.as_deref().map(Arc::from), Arc::from(parts.clone()))
                }
                _ => (None, Arc::from([part.clone()])),
            };
            self.cards.push(CardRecord {
                source: part.source,
                title,
                raw: Arc::from(raw.as_str()),
                unresolved: false,
                parts,
            });
        }
        let (detail, container, folded) = match &part.kind {
            ProjectedKind::Action(action) => (
                interval("동작 시작", action.length),
                !action.windows.is_empty(),
                false,
            ),
            ProjectedKind::Wait { length: wait } => (interval("대기 시작", *wait), false, false),
            ProjectedKind::WaitUntil {
                length: wait,
                timeout,
            } => (
                format!(
                    "{} · timeout {}",
                    interval("대기 시작", *wait),
                    length(*timeout)
                ),
                false,
                false,
            ),
            ProjectedKind::Repeat { count, .. } => (
                match count {
                    Count::Known(count) => format!("반복 {count} · 현재 회차: 제공 안 됨"),
                    Count::Slot(slot) => {
                        format!("반복 모름(슬롯 {}) · 현재 회차: 제공 안 됨", slot.0)
                    }
                },
                true,
                true,
            ),
            ProjectedKind::ForEach { values, .. } => (
                format!(
                    "반복 값 {} · 현재 회차: 제공 안 됨",
                    values.iter().map(plan_value).collect::<Vec<_>>().join(", ")
                ),
                true,
                true,
            ),
            ProjectedKind::Call(_) => ("계획".to_owned(), true, true),
            ProjectedKind::Step { .. } => ("계획".to_owned(), true, false),
            ProjectedKind::Window(window) => (window_detail(window), true, false),
            ProjectedKind::Start(start) => (
                match start.lane {
                    Lane::Stopped(end) => match (end.file == self.file)
                        .then(|| self.text.line(end.line))
                        .flatten()
                    {
                        Some(line) => format!("계획 · 자원 레인 → stop · 줄 {}", line.number),
                        None => format!(
                            "계획 · 자원 레인 → stop · 파일 {} · 원문 위치: 제공 안 됨",
                            end.file
                        ),
                    },
                    Lane::Held => "계획 · 자원 레인 → 엔진이 해제".to_owned(),
                },
                !start.windows.is_empty(),
                false,
            ),
            ProjectedKind::Check
            | ProjectedKind::Let { .. }
            | ProjectedKind::Stop { .. }
            | ProjectedKind::Attach { .. } => ("계획".to_owned(), false, false),
            other => (format!("이 버전이 모르는 값 {other:?}"), false, false),
        };
        let label = if part.source.file == self.file {
            raw
        } else {
            match &part.kind {
                ProjectedKind::Action(action) => format!(
                    "{}.{} · 원문: 제공 안 됨",
                    action.role.as_str(),
                    action.verb.as_str()
                ),
                ProjectedKind::Call(call) => {
                    format!("call {} · 원문: 제공 안 됨", call.name.as_str())
                }
                ProjectedKind::Wait { .. } => "wait · 원문: 제공 안 됨".to_owned(),
                _ => "원문: 제공 안 됨".to_owned(),
            }
        };
        let index = self.row(&part.source, parent, label, Some(detail), container, folded);
        match &part.kind {
            ProjectedKind::Action(action) => {
                for window in &action.windows {
                    self.window(window, index);
                }
            }
            ProjectedKind::Start(start) => {
                for window in &start.windows {
                    self.window(window, index);
                }
            }
            ProjectedKind::Window(window) => {
                for mark in &window.marks {
                    self.mark(mark, index);
                }
            }
            ProjectedKind::Step { parts, .. } => self.parts(parts, Some(index), true),
            ProjectedKind::Repeat { parts, .. } | ProjectedKind::ForEach { parts, .. } => {
                self.parts(parts, Some(index), inside_step)
            }
            ProjectedKind::Call(call) => {
                self.parts(&call.parts, Some(index), inside_step);
                for window in &call.windows {
                    self.window(window, index);
                }
            }
            _ => {}
        }
    }
    fn window(&mut self, window: &ProjectedWindow, parent: usize) {
        let index = self.row(
            &window.source,
            Some(parent),
            self.raw(&window.source),
            Some(window_detail(window)),
            true,
            false,
        );
        for mark in &window.marks {
            self.mark(mark, index);
        }
    }
    fn mark(&mut self, mark: &ProjectedMark, parent: usize) {
        let detail = match mark.mode {
            MarkMode::Expect { hold: Some(hold) } => interval("조건 성립", hold),
            MarkMode::Expect { hold: None } => "expect".to_owned(),
            MarkMode::Always => "always ━━━".to_owned(),
            MarkMode::Never => "never ////".to_owned(),
            MarkMode::Let { slot } => format!("let · 슬롯 {}", slot.0),
        };
        self.row(
            &mark.source,
            Some(parent),
            self.raw(&mark.source),
            Some(detail),
            false,
            false,
        );
    }
}

fn interval(anchor: &str, duration: Length) -> String {
    format!("계획 · 상대 · 기준 {anchor} · 길이 {}", length(duration))
}

fn window_detail(window: &ProjectedWindow) -> String {
    let anchor = match window.anchor {
        WindowAnchor::Action => "동작 지령부터 응답까지",
        WindowAnchor::Call => "call 끝",
        WindowAnchor::Block => "창 줄에 도달",
    };
    let start = window.delay.map_or_else(|| "기준".to_owned(), length);
    format!(
        "계획 · 상대 · 기준 {anchor} | {start} ━ {}{}",
        length(window.length),
        if window.full { " · full" } else { "" }
    )
}
pub(crate) fn length(value: Length) -> String {
    match value {
        Length::Known(value) => {
            for (unit, divisor) in [("s", 1_000_000_000), ("ms", 1_000_000), ("us", 1_000)] {
                if value.0 != 0 && value.0 % divisor == 0 {
                    return format!("{} {unit}", value.0 / divisor);
                }
            }
            format!("{} ns", value.0)
        }
        Length::Unknown(LengthUnknown::Action) => "모름(장비 동작)".to_owned(),
        Length::Unknown(LengthUnknown::Until) => "모름(조건 대기)".to_owned(),
        Length::Unknown(LengthUnknown::Slot(slot)) => format!("모름(슬롯 {})", slot.0),
    }
}
fn plan_value(value: &PlanValue) -> String {
    match value {
        PlanValue::Literal(value) => literal(value),
        PlanValue::Dut { path, value } => format!("$dut.{path} = {}", literal(value)),
        PlanValue::Default(value) => format!("기본값 {}", literal(value)),
        PlanValue::Slot(slot) => format!("모름(슬롯 {})", slot.0),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
fn literal(value: &Value) -> String {
    match value {
        Value::Quantity(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Text(value) => format!("{value:?}"),
        Value::Word(value) | Value::Role(value) => value.as_str().to_owned(),
        Value::Address(value) => format!("0x{value:X}"),
        Value::Path(value) => format!("'{value}'"),
        Value::Unit(value) => value.symbol.clone(),
        Value::Bytes(bytes) => format!(
            "hex\"{}\"",
            bytes
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C1/C2: catches converting the end T into T-D, a missing anchor, and unknown-to-zero.
    #[test]
    fn prepared_window_labels_keep_endpoint_anchor_and_unknown_reason() {
        let document = TextDocument::parse(b"within 200 ms .. 1 s full\n").unwrap();
        let source = SourceMap {
            file: 0,
            line: document.lines()[0].id,
            range: document.lines()[0].content,
        };
        let mut window = ProjectedWindow {
            source,
            step: hbs_schema::StepRef {
                input: hbs_schema::Digest::new(
                    "sha256:0000000000000000000000000000000000000000000000000000000000000000",
                )
                .unwrap(),
                line: 1,
                path: vec![],
            },
            anchor: WindowAnchor::Action,
            delay: Some(Length::Known(hbs_schema::Nanos(200_000_000))),
            length: Length::Known(hbs_schema::Nanos(1_000_000_000)),
            full: true,
            marks: vec![],
        };
        assert_eq!(
            window_detail(&window),
            "계획 · 상대 · 기준 동작 지령부터 응답까지 | 200 ms ━ 1 s · full"
        );
        window.anchor = WindowAnchor::Call;
        window.delay = None;
        window.length = Length::Unknown(LengthUnknown::Slot(hbs_plan::SlotId(3)));
        window.full = false;
        assert_eq!(
            window_detail(&window),
            "계획 · 상대 · 기준 call 끝 | 기준 ━ 모름(슬롯 3)"
        );
        assert_eq!(
            length(Length::Unknown(LengthUnknown::Action)),
            "모름(장비 동작)"
        );
        assert_eq!(
            length(Length::Unknown(LengthUnknown::Until)),
            "모름(조건 대기)"
        );
        assert_eq!(length(Length::Known(hbs_schema::Nanos(0))), "0 ns");
        for (anchor, expected) in [
            ("동작 시작", "계획 · 상대 · 기준 동작 시작 · 길이 2 ms"),
            ("대기 시작", "계획 · 상대 · 기준 대기 시작 · 길이 2 ms"),
            ("조건 성립", "계획 · 상대 · 기준 조건 성립 · 길이 2 ms"),
        ] {
            assert_eq!(
                interval(anchor, Length::Known(hbs_schema::Nanos(2_000_000))),
                expected
            );
        }
        window.anchor = WindowAnchor::Block;
        assert_eq!(
            window_detail(&window),
            "계획 · 상대 · 기준 창 줄에 도달 | 기준 ━ 모름(슬롯 3)"
        );
        assert_eq!(
            plan_value(&PlanValue::Slot(hbs_plan::SlotId(4))),
            "모름(슬롯 4)"
        );
    }
}
