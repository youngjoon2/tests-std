use crate::{ChainRecord, MarkKind, MarkRecord, PlanAnchor, PlanInterval};
use gpui::SharedString;
use hbs_plan::{
    Count, Lane, Length, MarkMode, Projected, ProjectedKind, ProjectedMark, ProjectedWindow,
    Projection, SlotId, SourceMap, WindowAnchor,
};
use hbs_schema::StepRef;
use hbs_text::{LineId, TextDocument};
use hbs_ui::lane::{Axis, LaneStart};
use hbs_ui::tree::{TreeRow, TreeSource};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone)]
pub(crate) struct Node {
    pub chain: ChainRecord,
    block: bool,
    pub parent: Option<usize>,
    end_of_test: Option<usize>,
    stop: Option<SlotId>,
    pub marks: Vec<MarkRecord>,
}
type Syntax = Arc<[(std::ops::Range<usize>, hbs_ui::theme::Token)]>;
/// Words in the chunks a line breaks between (`hbs_plan::words::Words`), ready to draw.
pub(crate) type Chunks = Arc<[SharedString]>;

pub(crate) fn chunks(words: &hbs_plan::words::Words) -> Chunks {
    words
        .chunks()
        .iter()
        .map(|chunk| SharedString::from(chunk.clone()))
        .collect()
}

fn syntax_for(
    row: &ChainRecord,
    text: &TextDocument,
    analysis: &hbs_workspace::DocumentAnalysis,
) -> Syntax {
    use hbs_ui::theme::Token;
    use hbs_workspace::{ScriptTokenClass as Class, TokenClass};
    let Some(line) = text.line(row.source.line) else {
        return Arc::from([]);
    };
    let Some(raw) = text.text(line.content) else {
        return Arc::from([]);
    };
    let Some(start) = raw.find(row.label.as_ref()) else {
        return Arc::from([]);
    };
    let start = line.content.start + start;
    let end = start + row.label.len();
    let first = analysis.tokens.partition_point(|t| t.range.end <= start);
    analysis.tokens[first..]
        .iter()
        .take_while(|t| t.range.start < end)
        .filter_map(|token| {
            let TokenClass::Script(class) = token.class else {
                return None;
            };
            let color = match class {
                Class::Keyword => Token::SyntaxKeyword,
                Class::Role | Class::Argument | Class::Name => Token::SyntaxVariable,
                Class::Member => Token::SyntaxFunction,
                Class::Number | Class::Unit | Class::Word => Token::SyntaxNumber,
                Class::Text | Class::Title => Token::SyntaxString,
                Class::Comment => Token::SyntaxComment,
                _ => return None,
            };
            Some((
                token.range.start.max(start) - start..token.range.end.min(end) - start,
                color,
            ))
        })
        .collect()
}
pub(crate) struct Layout {
    lang: hbs_ui::UiLanguage,
    pub file: u32,
    pub nodes: Vec<Node>,
    syntax: Arc<[Syntax]>,
    pub lines: HashMap<LineId, usize>,
    /// The one axis of the timeline's known lengths and its words (FX-LANE); `None` without
    /// a known length.
    pub axis: Option<Axis>,
    pub caption: Option<SharedString>,
    /// The head's words beside its `계획` badge, in their chunks (package FU3-PLAN): the axis's,
    /// and the hatching's when the axis has a lead.
    pub caption_words: Option<(Chunks, Option<Chunks>)>,
    /// The marks with a known length, before the axis is known.
    timed: Vec<Timed>,
}
/// A mark with a known length: its node and place in the node's marks, where it starts and
/// where it ends from its anchor, in nanoseconds.
struct Timed {
    limit: bool,
    node: usize,
    mark: usize,
    start: LaneStart,
    end: u64,
}
/// Where a window starts and ends from its anchor, when the plan knows both (design 6.5): under
/// an action or a `start` a window without a delay starts at the sending, before the reply by a
/// time the plan does not know.
fn window_ends(w: &ProjectedWindow) -> Option<(LaneStart, u64)> {
    let start = match w.delay {
        None if w.anchor == WindowAnchor::Action => LaneStart::Lead,
        None => LaneStart::At(0),
        Some(Length::Known(delay)) => LaneStart::At(delay.0),
        Some(Length::Unknown(_)) => return None,
    };
    match w.length {
        Length::Known(end) => Some((start, end.0)),
        Length::Unknown(_) => None,
    }
}
impl Layout {
    pub fn build(
        lang: hbs_ui::UiLanguage,
        projection: &Projection,
        text: &TextDocument,
        analysis: &hbs_workspace::DocumentAnalysis,
    ) -> Self {
        let mut layout = Self {
            lang,
            file: projection.file,
            nodes: Vec::new(),
            syntax: Arc::from([]),
            lines: HashMap::new(),
            axis: None,
            caption: None,
            caption_words: None,
            timed: Vec::new(),
        };
        layout.block(&projection.setup, "setup", None, text, analysis);
        for test in &projection.tests {
            let title = match test.skip {
                Some(reason) => format!(
                    "{} · {}",
                    test.title,
                    hbs_workspace::plan_skip_text_in(&reason, crate::model_language(lang))
                ),
                None => test.title.clone(),
            };
            let first = layout.nodes.len();
            let root = layout.push(
                test.source,
                &test.step,
                format!("test {title}"),
                false,
                None,
            );
            layout.nodes[root].block = true;
            if test.skip.is_some() {
                layout.nodes[root].chain.icon = Some(hbs_ui::icons::Icon::Info);
            }
            for mark in &test.watches {
                layout.observation(mark, root, text, None);
            }
            layout.block(&test.setup, "setup", Some(root), text, analysis);
            layout.parts(&test.body, Some(root), text);
            layout.block(&test.teardown, "teardown", Some(root), text, analysis);
            let end = layout.nodes.len();
            for node in &mut layout.nodes[first..end] {
                node.end_of_test = Some(end);
            }
        }
        layout.block(&projection.teardown, "teardown", None, text, analysis);
        // The axis is placed before raw rows join: they move nodes, not their marks.
        layout.place_on_axis();
        layout.add_unresolved(analysis, text);
        for node in &mut layout.nodes {
            if node.chain.source.file == layout.file
                && let Some(line) = text.line(node.chain.source.line)
            {
                node.chain.line_label =
                    Some(hbs_ui::ui_format!(lang, "line {}", "{}줄", line.number).into());
                if node.chain.detail.is_none() {
                    node.chain.detail.clone_from(&node.chain.line_label);
                }
            }
        }
        layout.syntax = layout
            .nodes
            .iter()
            .map(|node| {
                if node.chain.source.file == layout.file {
                    syntax_for(&node.chain, text, analysis)
                } else {
                    Arc::from([])
                }
            })
            .collect();
        layout
    }
    fn block(
        &mut self,
        parts: &[Projected],
        kind: &'static str,
        parent: Option<usize>,
        text: &TextDocument,
        analysis: &hbs_workspace::DocumentAnalysis,
    ) {
        let Some(first) = parts.first() else { return };
        let end = analysis
            .outline
            .partition_point(|e| e.range.start <= first.source.range.start);
        let header = analysis
            .outline
            .get(..end)
            .and_then(|entries| entries.last())
            .filter(|e| e.kind.lifecycle_keyword() == Some(kind) && first.source.file == self.file);
        let root = header.map(|entry| {
            let line = entry.line;
            let source = SourceMap {
                file: self.file,
                line,
                range: entry.range,
            };
            let index = self.nodes.len();
            self.lines.insert(line, index);
            self.nodes.push(Node {
                block: true,
                parent,
                end_of_test: None,
                stop: None,
                marks: Vec::new(),
                chain: ChainRecord {
                    source,
                    line_label: None,
                    step: None,
                    detail: None,
                    icon: Some(hbs_ui::icons::Icon::Group),
                    label: kind.into(),
                    depth: parent.map_or(0, |p| self.nodes[p].chain.depth + 1),
                    foldable: true,
                },
            });
            index
        });
        self.parts(parts, root.or(parent), text);
    }
    /// One axis for every known length of the timeline (FX-LANE): the rule of
    /// `hbs_ui::lane::Axis`, with a lead when a window starts at the sending of its action.
    fn place_on_axis(&mut self) {
        let timed = std::mem::take(&mut self.timed);
        if timed.is_empty() {
            return;
        }
        let lead = timed.iter().any(|t| t.start == LaneStart::Lead);
        let axis = Axis::new(
            timed.iter().flat_map(|t| {
                let start = match t.start {
                    LaneStart::At(start) => start,
                    LaneStart::Lead => 0,
                };
                [start, t.end]
            }),
            lead,
        );
        for t in timed {
            let mark = &mut self.nodes[t.node].marks[t.mark];
            let shape = axis.shape(t.start, t.end);
            if t.limit {
                mark.timeout_end = Some(shape.end);
                mark.timeout_length = Some(hbs_schema::Nanos(t.end));
            } else {
                mark.shape = Some(shape);
            }
        }
        let (main, lead) = crate::drawing::axis_words(self.lang, &axis);
        self.caption_words = Some((chunks(&main), lead.as_ref().map(chunks)));
        self.caption = Some(crate::drawing::axis_caption(self.lang, &axis).into());
        self.axis = Some(axis);
    }
    fn add_unresolved(&mut self, analysis: &hbs_workspace::DocumentAnalysis, text: &TextDocument) {
        let lang = self.lang;
        let unresolved = hbs_workspace::unresolved_plan_lines(analysis, text);
        if unresolved.is_empty() {
            return;
        }
        let mut ancestors = HashMap::new();
        if let Some(script) = &analysis.script {
            let mut pending = vec![(None, script.nodes.as_slice())];
            while let Some((parent, nodes)) = pending.pop() {
                for node in nodes {
                    ancestors.insert(node.line, parent);
                    pending.push((Some(node.line), node.children.as_slice()));
                }
            }
        }
        let source_lines: HashMap<_, _> = text.lines().iter().map(|line| (line.id, line)).collect();
        let count = self.nodes.len();
        let mut siblings = HashMap::<Option<usize>, Vec<(usize, usize)>>::new();
        let mut subtree_end = (1..=count).collect::<Vec<_>>();
        for (i, node) in self.nodes.iter().enumerate().rev() {
            if let Some(parent) = node.parent {
                subtree_end[parent] = subtree_end[parent].max(subtree_end[i]);
            }
            if node.chain.source.file == self.file
                && let Some(line) = source_lines.get(&node.chain.source.line)
            {
                siblings
                    .entry(node.parent)
                    .or_default()
                    .push((line.number, i));
            }
        }
        for children in siblings.values_mut() {
            children.sort_unstable();
        }
        let mut before: Vec<Vec<Node>> = (0..=count).map(|_| Vec::new()).collect();
        let mut added = 0;
        for line in unresolved {
            if let Some(&index) = self.lines.get(&line) {
                self.nodes[index].chain.detail = Some(
                    hbs_schema::language::StatusWord::Unresolved
                        .label_with(lang.labels())
                        .into(),
                );
                self.nodes[index].chain.icon = Some(hbs_ui::icons::Icon::Error);
                continue;
            }
            let Some(local) = source_lines.get(&line) else {
                continue;
            };
            let mut owner = line;
            let mut parent = None;
            while let Some(Some(next)) = ancestors.get(&owner) {
                owner = *next;
                if let Some(&index) = self.lines.get(&owner) {
                    parent = Some(index);
                    break;
                }
            }
            let at = siblings
                .get(&parent)
                .and_then(|s| s.get(s.partition_point(|(number, _)| *number <= local.number)))
                .map(|(_, index)| *index)
                .unwrap_or_else(|| parent.map_or(count, |i| subtree_end[i]));
            let source = SourceMap {
                file: self.file,
                line,
                range: local.content,
            };
            before[at].push(Node {
                block: false,
                chain: ChainRecord {
                    source,
                    line_label: None,
                    step: None,
                    label: self.raw(&source, text).into(),
                    detail: Some(
                        hbs_schema::language::StatusWord::Unresolved
                            .label_with(lang.labels())
                            .into(),
                    ),
                    icon: Some(hbs_ui::icons::Icon::Error),
                    depth: parent.map_or(0, |i| self.nodes[i].chain.depth + 1),
                    foldable: false,
                },
                parent,
                stop: None,
                end_of_test: None,
                marks: Vec::new(),
            });
            added += 1;
        }
        if added == 0 {
            return;
        }
        // Re-index once after merging raw rows with the projected tree. A raw row has
        // no StepRef, duration or slot. The original projected test ends are boundaries.
        let mut positions = Vec::with_capacity(count + 1);
        let mut offset = 0;
        for (index, group) in before.iter().enumerate() {
            offset += group.len();
            positions.push(index + offset);
        }
        let mut original = std::mem::take(&mut self.nodes).into_iter();
        self.nodes = Vec::with_capacity(count + added);
        self.lines.clear();
        for mut group in before {
            group.extend(original.next());
            for mut node in group {
                node.parent = node.parent.map(|p| positions[p]);
                node.end_of_test = node.end_of_test.map(|end| positions[end]);
                if node.chain.source.file == self.file {
                    self.lines
                        .entry(node.chain.source.line)
                        .or_insert(self.nodes.len());
                }
                self.nodes.push(node);
            }
        }
    }
    fn push(
        &mut self,
        source: SourceMap,
        step: &StepRef,
        label: String,
        foldable: bool,
        parent: Option<usize>,
    ) -> usize {
        let index = self.nodes.len();
        let depth = parent.map_or(0, |p| self.nodes[p].chain.depth + 1);
        if source.file == self.file {
            self.lines.entry(source.line).or_insert(index);
        }
        self.nodes.push(Node {
            block: foldable,
            chain: ChainRecord {
                source,
                line_label: None,
                step: Some(step.clone()),
                detail: None,
                icon: None,
                label: label.into(),
                depth,
                foldable,
            },
            parent,
            end_of_test: None,
            stop: None,
            marks: Vec::new(),
        });
        index
    }
    fn raw(&self, source: &SourceMap, text: &TextDocument) -> String {
        let lang = self.lang;
        if source.file == self.file
            && let Some(s) = text.text(source.range)
            && !s.trim().is_empty()
        {
            return s.trim().to_owned();
        }
        hbs_ui::ui_format!(
            lang,
            "Source text · File {} · Bytes {}..{}",
            "원문 · 파일 {} · 바이트 {}..{}",
            source.file,
            source.range.start,
            source.range.end
        )
    }
    fn parts(&mut self, parts: &[Projected], parent: Option<usize>, text: &TextDocument) {
        let lang = self.lang;
        for p in parts {
            let mut label = self.raw(&p.source, text);
            let foldable = matches!(
                &p.kind,
                ProjectedKind::Call(_)
                    | ProjectedKind::Repeat { .. }
                    | ProjectedKind::ForEach { .. }
            );
            match &p.kind {
                ProjectedKind::Repeat { count, .. } => match count {
                    Count::Known(n) => {
                        label.push_str(&hbs_ui::ui_format!(lang, " · Repeat {n}", " · 반복 {n}"))
                    }
                    // A slot's unknown in the plan's words (BB3-UI F6): `Unknown (slot n)`.
                    Count::Slot(slot) => label.push_str(&hbs_ui::ui_format!(
                        lang,
                        " · Repeat count {}",
                        " · 반복 횟수 {}",
                        hbs_plan::words::slot_unknown(*slot, crate::model_language(lang))
                    )),
                },
                ProjectedKind::ForEach { values, .. } => {
                    let count = values.len();
                    let noun = hbs_ui::english_noun(count, "value", "values");
                    label.push_str(&hbs_ui::ui_format!(
                        lang,
                        " · {count} {noun}",
                        " · 값 {count}개"
                    ));
                }
                _ => {}
            }
            let i = self.push(p.source, &p.step, label, foldable, parent);
            self.nodes[i].block |= matches!(p.kind, ProjectedKind::Step { .. });
            match &p.kind {
                ProjectedKind::Action(action) => {
                    self.mark(
                        i,
                        p.source,
                        MarkKind::ActionTick,
                        Some((PlanAnchor::ActionStart, action.length)),
                        None,
                    );
                    for w in &action.windows {
                        self.window(w, Some(i), text);
                    }
                }
                ProjectedKind::Wait { length } => {
                    let mark = self.mark(
                        i,
                        p.source,
                        MarkKind::WaitGap,
                        Some((PlanAnchor::PreviousLine, *length)),
                        None,
                    );
                    if let Length::Known(length) = length {
                        self.timed(i, mark, LaneStart::At(0), length.0);
                    }
                }
                // FX-ASK2: a person line is a wait for the person's answer from the end of the
                // line before it, of a length the plan does not know (never on the axis).
                ProjectedKind::Ask { length } | ProjectedKind::Operator { length } => {
                    self.mark(
                        i,
                        p.source,
                        MarkKind::WaitGap,
                        Some((PlanAnchor::PreviousLine, *length)),
                        None,
                    );
                }
                ProjectedKind::WaitUntil { length, timeout } => {
                    let mark = self.mark(
                        i,
                        p.source,
                        MarkKind::WaitGap,
                        Some((PlanAnchor::PreviousLine, *length)),
                        None,
                    );
                    if let Length::Known(end) = timeout {
                        self.timed.push(Timed {
                            limit: true,
                            node: i,
                            mark,
                            start: LaneStart::At(0),
                            end: end.0,
                        });
                    }
                }
                ProjectedKind::Window(w) => self.window_marks(w, i, text),
                ProjectedKind::Start(start) => {
                    self.mark(
                        i,
                        p.source,
                        MarkKind::ResourceLane,
                        None,
                        Some((start.slot, start.lane.clone())),
                    );
                    for w in &start.windows {
                        self.window(w, Some(i), text);
                    }
                }
                ProjectedKind::Step { parts, slot, .. } => {
                    // The `slot` line is the step's first line (ADR 0067, package SLOT-G).
                    if let Some(slot) = slot {
                        self.slot(slot, i, &p.step, text);
                    }
                    self.parts(parts, Some(i), text)
                }
                ProjectedKind::Repeat { parts, .. } | ProjectedKind::ForEach { parts, .. } => {
                    self.parts(parts, Some(i), text)
                }
                ProjectedKind::Call(call) => {
                    self.parts(&call.parts, Some(i), text);
                    for w in &call.windows {
                        self.window(w, Some(i), text);
                    }
                }
                ProjectedKind::Stop { slot } => self.nodes[i].stop = Some(*slot),
                ProjectedKind::Check | ProjectedKind::Let { .. } | ProjectedKind::Attach { .. } => {
                }
                other => {
                    self.nodes[i].chain.label = hbs_ui::ui_format!(
                        lang,
                        "Value unknown to this version {other:?}",
                        "이 버전이 모르는 값 {other:?}"
                    )
                    .into()
                }
            }
        }
    }
    /// The `slot` line of the step `parent` (ADR 0067, design 6.10 「다이어그램」, package SLOT-G):
    /// its node with the nominal bar [S, S + W] on the axis, the plan's (`명목`), the grid's link
    /// mark when it follows the slot before it, and the lines under it judged over that span:
    /// an ordered expectation's lines with their places, an end read at the bar's end.
    fn slot(
        &mut self,
        slot: &hbs_plan::ProjectedSlot,
        parent: usize,
        step: &StepRef,
        text: &TextDocument,
    ) {
        let mut at = step.clone();
        if slot.source.file == self.file
            && let Some(line) = text.line(slot.source.line)
            && let Ok(number) = u32::try_from(line.number)
        {
            at.line = number;
        }
        let i = self.push(
            slot.source,
            &at,
            self.raw(&slot.source, text),
            false,
            Some(parent),
        );
        let bar = self.mark(
            i,
            slot.source,
            MarkKind::SlotBar,
            Some((PlanAnchor::SlotStart, slot.length)),
            None,
        );
        self.nodes[i].marks[bar].slot = Some(crate::SlotMark::Nominal {
            grid: slot.anchor == hbs_plan::step_slot::PlannedAnchor::Grid,
        });
        let span = match slot.length {
            Length::Known(end) => {
                self.timed(i, bar, LaneStart::At(0), end.0);
                Some((LaneStart::At(0), end.0))
            }
            Length::Unknown(_) => None,
        };
        for m in &slot.marks {
            self.observation(m, i, text, span);
        }
    }
    fn window(&mut self, w: &ProjectedWindow, parent: Option<usize>, text: &TextDocument) {
        let i = self.push(w.source, &w.step, self.raw(&w.source, text), false, parent);
        self.window_marks(w, i, text);
    }
    fn window_marks(&mut self, w: &ProjectedWindow, i: usize, text: &TextDocument) {
        let anchor = PlanAnchor::Window(w.anchor);
        if let Some(delay) = w.delay {
            let mark = self.mark(i, w.source, MarkKind::Delay, Some((anchor, delay)), None);
            if let Length::Known(delay) = delay {
                self.timed(i, mark, LaneStart::At(delay.0), delay.0);
            }
        }
        let mark = self.mark(
            i,
            w.source,
            MarkKind::WindowBar,
            Some((anchor, w.length)),
            None,
        );
        // The bar's words are the window's from its line (package FU3-PLAN): its delay and
        // `full` with its end.
        if let Some(interval) = self.nodes[i].marks[mark].interval.as_mut() {
            interval.delay = w.delay;
            interval.full = w.full;
        }
        // The bar is the window's actual interval: from its start mark (the sending, or the
        // delay) to its end, with the start delay drawn before it.
        let ends = window_ends(w);
        if let Some((start, end)) = ends {
            self.timed(i, mark, start, end);
        }
        for m in &w.marks {
            self.observation(m, i, text, ends);
        }
    }
    /// A judging line under the node `parent`; `window` is the interval of the window it is in
    /// (`None` for a `watch` of a test's head, or a window the plan does not know the ends of).
    fn observation(
        &mut self,
        m: &ProjectedMark,
        parent: usize,
        text: &TextDocument,
        window: Option<(LaneStart, u64)>,
    ) {
        let i = self.push(
            m.source,
            &m.step,
            self.raw(&m.source, text),
            false,
            Some(parent),
        );
        match m.mode {
            MarkMode::Expect { hold: Some(length) } => {
                let mark = self.mark(
                    i,
                    m.source,
                    MarkKind::HoldMark,
                    Some((PlanAnchor::ConditionStart, length)),
                    None,
                );
                if let Length::Known(length) = length {
                    self.timed(i, mark, LaneStart::At(0), length.0);
                }
            }
            MarkMode::Always | MarkMode::Never => {
                let kind = match m.mode {
                    MarkMode::Always => MarkKind::AlwaysBand,
                    _ => MarkKind::NeverHatch,
                };
                let mark = self.mark(i, m.source, kind, None, None);
                // The band and the hatching stand over the interval of their window.
                if let Some((start, end)) = window {
                    self.timed(i, mark, start, end);
                }
            }
            // ADR 0067 (package SLOT-G): an ordered expectation's line stands inside its window
            // or slot as an `expect` does, with its place; an end read is a mark at the slot's
            // end (its one read at E).
            MarkMode::Let { .. } | MarkMode::Expect { hold: None } | MarkMode::Ordered { .. } => {
                if let Some((start, end)) = window {
                    let mark = self.mark(i, m.source, MarkKind::InsideWindow, None, None);
                    if let MarkMode::Ordered { ordinal } = m.mode {
                        self.nodes[i].marks[mark].slot = Some(crate::SlotMark::Ordered(ordinal));
                    }
                    self.timed(i, mark, start, end);
                }
            }
            MarkMode::EndRead => {
                let mark = self.mark(i, m.source, MarkKind::InsideWindow, None, None);
                self.nodes[i].marks[mark].slot = Some(crate::SlotMark::EndRead);
                if let Some((_, end)) = window {
                    self.timed(i, mark, LaneStart::At(end), end);
                }
            }
        }
    }
    /// Pushes a mark onto the node `i` and gives its place among the node's marks.
    fn mark(
        &mut self,
        i: usize,
        source: SourceMap,
        kind: MarkKind,
        span: Option<(PlanAnchor, Length)>,
        lane: Option<(SlotId, Lane)>,
    ) -> usize {
        let marks = &mut self.nodes[i].marks;
        marks.push(MarkRecord {
            source,
            kind,
            label: Arc::from(""),
            lane_span: None,
            interval: span.map(|(anchor, length)| PlanInterval {
                anchor,
                length,
                delay: None,
                full: false,
            }),
            lane,
            shape: None,
            timeout_end: None,
            timeout_length: None,
            slot: None,
        });
        marks.len() - 1
    }
    /// The mark `mark` of the node `node` has a known length: it gets a place on the axis.
    fn timed(&mut self, node: usize, mark: usize, start: LaneStart, end: u64) {
        self.timed.push(Timed {
            limit: false,
            node,
            mark,
            start,
            end,
        });
    }
}
#[derive(Clone, Default)]
pub(crate) struct Visible {
    pub chain: Arc<[ChainRecord]>,
    pub syntax: Arc<[Syntax]>,
    pub blocks: Arc<[bool]>,
    pub marks: Arc<[MarkRecord]>,
    /// Each mark's words in the chunks a line breaks between (package FU3-PLAN), in both
    /// languages: the plan's and the mark's words as they are composed, never the label cut.
    pub wrap_words: Arc<[Chunks]>,
    pub ranges: Arc<[std::ops::Range<usize>]>,
    pub captions: Arc<[gpui::SharedString]>,
    pub tooltips: Arc<[gpui::SharedString]>,
    pub folded: Arc<[LineId]>,
    pub nodes: Arc<[usize]>,
    pub local: Arc<HashMap<LineId, usize>>,
    parents: Arc<[Option<usize>]>,
    indices: Arc<HashMap<usize, usize>>,
    closed: Arc<HashSet<usize>>,
    pub total_nodes: usize,
    pub ticks: Arc<[u16]>,
    pub origin: u16,
}
impl Visible {
    pub fn build(layout: &Layout, closed: Arc<HashSet<usize>>) -> Self {
        let mut chain = Vec::new();
        let mut blocks = Vec::new();
        let mut marks = Vec::new();
        let mut wrap_words = Vec::new();
        let mut ranges = Vec::new();
        let mut captions = Vec::new();
        let mut tooltips = Vec::new();
        let mut parents = Vec::new();
        let mut indices = HashMap::new();
        let mut local = HashMap::new();
        let mut nodes = Vec::new();
        let mut folded = Vec::new();
        let mut skipped_depth = None;
        let mut ends: HashMap<_, Vec<usize>> = HashMap::new();
        for (index, node) in layout.nodes.iter().enumerate() {
            if let Some(slot) = node.stop {
                ends.entry((node.chain.source.file, node.chain.source.line, slot))
                    .or_default()
                    .push(index);
            }
        }
        for (i, node) in layout.nodes.iter().enumerate() {
            if skipped_depth.is_some_and(|d| node.chain.depth > d) {
                continue;
            }
            skipped_depth = None;
            let index = chain.len();
            if closed.contains(&i) && node.chain.foldable {
                skipped_depth = Some(node.chain.depth);
                if node.chain.source.file == layout.file {
                    folded.push(node.chain.source.line);
                }
            }
            parents.push(node.parent.and_then(|p| indices.get(&p).copied()));
            indices.insert(i, index);
            nodes.push(i);
            chain.push(node.chain.clone());
            blocks.push(node.block);
            if node.chain.source.file == layout.file {
                local.entry(node.chain.source.line).or_insert(index);
            }
            let first = marks.len();
            for mark in &node.marks {
                let end = match &mark.lane {
                    Some((slot, Lane::Stopped(at))) => ends
                        .get(&(at.file, at.line, *slot))
                        .and_then(|v| v.get(v.partition_point(|stop| *stop <= i)))
                        .copied(),
                    Some((_, Lane::Held)) => Some(node.end_of_test.unwrap_or(layout.nodes.len())),
                    None => None,
                };
                let mut mark = mark.clone();
                mark.lane_span = end.map(|end| (i, end));
                let stop_line = end
                    .and_then(|index| layout.nodes.get(index))
                    .and_then(|n| n.chain.step.as_ref())
                    .map(|s| s.line);
                let words = crate::drawing::mark_label(layout.lang, &mark, stop_line);
                mark.label = words.text().into();
                wrap_words.push(chunks(&words));
                marks.push(mark);
            }
            let caption = marks[first..]
                .iter()
                .map(|mark| {
                    if mark.kind == MarkKind::InsideWindow {
                        // A line of a slot by its place or as its end read (package SLOT-G).
                        return match mark.slot {
                            Some(crate::SlotMark::Ordered(k)) => {
                                crate::drawing::ordinal(layout.lang, k)
                            }
                            Some(crate::SlotMark::EndRead) => {
                                hbs_schema::language::StatusWord::EndRead
                                    .label_with(layout.lang.labels())
                                    .to_owned()
                            }
                            _ => layout.lang.label("inside the window", "창 안").to_owned(),
                        };
                    }
                    let word = crate::TIMELINE
                        .iter()
                        .find(|(kind, _, _)| *kind == mark.kind)
                        .map(|(_, en, ko)| layout.lang.label(en, ko))
                        .unwrap_or("");
                    if let Some(t) = mark.timeout_length {
                        let limit = hbs_plan::words::length(
                            Length::Known(t),
                            crate::model_language(layout.lang),
                        );
                        return hbs_ui::ui_format!(
                            layout.lang,
                            "Wait up to {limit}",
                            "최대 {limit} 대기"
                        );
                    }
                    mark.interval
                        .filter(|p| matches!(p.length, Length::Known(_)))
                        .map_or_else(
                            || word.to_owned(),
                            |span| {
                                let length = hbs_plan::words::length(
                                    span.length,
                                    crate::model_language(layout.lang),
                                );
                                format!("{word} · {length}")
                            },
                        )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            captions.push(gpui::SharedString::from(caption));
            tooltips.push(
                marks[first..]
                    .iter()
                    .map(|m| m.label.as_ref())
                    .collect::<Vec<_>>()
                    .join(" · ")
                    .into(),
            );
            ranges.push(first..marks.len());
        }
        Self {
            total_nodes: layout.nodes.len(),
            ticks: layout
                .axis
                .as_ref()
                .map(crate::drawing::grid_ticks)
                .unwrap_or_default(),
            origin: layout.axis.as_ref().map_or(0, Axis::origin),
            syntax: layout.syntax.clone(),
            blocks: blocks.into(),
            chain: chain.into(),
            marks: marks.into(),
            wrap_words: wrap_words.into(),
            captions: captions.into(),
            tooltips: tooltips.into(),
            ranges: ranges.into(),
            folded: folded.into(),
            nodes: nodes.into(),
            local: Arc::new(local),
            parents: parents.into(),
            indices: Arc::new(indices),
            closed,
        }
    }
}
impl TreeSource for Visible {
    fn len(&self) -> usize {
        self.chain.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        let row = self.chain.get(i)?;
        let node = self.nodes[i];
        Some(TreeRow {
            id: node.to_string().into(),
            depth: u16::try_from(row.depth).ok()?,
            label: SharedString::from(row.label.to_string()),
            detail: row.detail.clone(),
            icon: row.icon,
            expanded: row.foldable.then_some(!self.closed.contains(&node)),
        })
    }
    fn parent(&self, i: usize) -> Option<usize> {
        self.parents.get(i).copied().flatten()
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.indices.get(&id.parse::<usize>().ok()?).copied()
    }
}
