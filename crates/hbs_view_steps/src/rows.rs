//! Background preparation of fixed-height rows. No binding or time estimation lives here.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui::SharedString;
use hbs_plan::words::{self, Words};
use hbs_plan::{
    Count, Lane, MarkMode, PlanValue, Projected, ProjectedKind, ProjectedMark, ProjectedWindow,
    SourceMap,
};
use hbs_schema::language::StatusWord;
use hbs_text::{LineId, TextDocument};
use hbs_ui::tree::{TreeRow, TreeSource};

use hbs_workspace::DocumentAnalysis;

use crate::CardRecord;
use crate::slots::DetailPhrase;

#[derive(Clone)]
pub(crate) struct Row {
    pub(crate) line: Option<LineId>,
    pub(crate) parent: Option<usize>,
    pub(crate) label: SharedString,
    /// The row's plan words and their chunks (package FU3-PLAN): the tree shows the text, the
    /// Details the chunks.
    pub(crate) detail: Option<DetailPhrase>,
    details_only: bool,
    pub(crate) icon: Option<hbs_ui::icons::Icon>,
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
    pub(crate) plans: HashMap<LineId, crate::slots::DetailPhrase>,
    pub(crate) short: HashMap<LineId, crate::slots::SlotRowSummary>,
    pub(crate) originals: HashMap<LineId, (usize, SharedString)>,
    pub(crate) skipped: Vec<usize>,
    pub(crate) slots: Vec<crate::slots::Slot>,
    pub(crate) cards: Arc<[CardRecord]>,
    pub(crate) rows: Arc<[Row]>,
    pub(crate) lines: HashMap<LineId, usize>,
    /// The cards of this file by their line: the index in `cards` of the first card of that
    /// line. The chosen card's words are looked up here, never by a walk of `cards` (BB-X-7).
    pub(crate) local_cards: Vec<usize>,
    pub(crate) card_lines: HashMap<LineId, usize>,
    /// The window lanes of each card of this file that has a window (FX-LANE).
    pub(crate) lanes: crate::lanes::LanesByCard,
}

/// The immutable visible row index. Every TreeSource lookup is independent of document size.
#[derive(Clone)]
pub(crate) struct Source {
    pub(crate) rows: Arc<[TreeRow]>,
    summaries: Arc<[Option<crate::slots::SlotRowSummary>]>,
    pub(crate) lines: Arc<[Option<LineId>]>,
    parents: Arc<[Option<usize>]>,
    ends: Arc<[usize]>,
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
                detail: if row.details_only
                    && row.line.is_some()
                    && row.icon != Some(hbs_ui::icons::Icon::Error)
                {
                    None
                } else {
                    row.detail.as_ref().map(|detail| detail.text.clone())
                },
                icon: row.icon,
                expanded: row
                    .container
                    .then(|| !folded.contains(&FoldKey::at(index, row))),
            });
            lines.push(row.line);
            indices.push(index);
            parents.push(parent);
        }
        let mut ends: Vec<_> = (1..=rows.len()).collect();
        for i in (0..rows.len()).rev() {
            if let Some(p) = parents[i] {
                ends[p] = ends[p].max(ends[i]);
            }
        }
        Self {
            summaries: lines
                .iter()
                .map(|line| line.and_then(|id| built.short.get(&id).cloned()))
                .collect(),
            ends: ends.into(),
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
            summaries: Arc::from([]),
            ends: Arc::from([]),
            parents: Arc::from([]),
            positions: Arc::new(HashMap::new()),
            line_positions: Arc::new(HashMap::new()),
            indices: Arc::from([]),
        }
    }
}
/// A window over a card's subtree. IDs still address the original source.
pub(crate) struct SlotRows {
    pub source: std::rc::Rc<Source>,
    scoped: bool,
    pub start: usize,
    pub end: usize,
}
impl SlotRows {
    pub(crate) fn new(source: std::rc::Rc<Source>, line: Option<LineId>) -> Self {
        let span = line
            .and_then(|l| source.line_positions.get(&l).copied())
            .map(|i| {
                (
                    i + usize::from(source.ends[i] > i + 1 && source.summaries[i].is_none()),
                    source.ends[i],
                )
            });
        let (start, end) = span.unwrap_or((0, source.rows.len()));
        Self {
            source,
            start,
            end,
            scoped: span.is_some(),
        }
    }
}
impl TreeSource for SlotRows {
    fn len(&self) -> usize {
        self.end - self.start
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        if i >= self.len() {
            return None;
        }
        let mut row = self.source.row(self.start + i)?;
        row.depth = if self.scoped { 0 } else { row.depth };
        if self.scoped {
            row.expanded = None;
        }
        if self.scoped
            && let Some(label) = &self.source.summaries[self.start + i]
        {
            row.label = label.label.clone();
            row.detail = Some(label.location.clone());
            if row.icon != Some(hbs_ui::icons::Icon::Error) {
                row.icon = Some(label.icon);
            }
        }
        Some(row)
    }
    fn has_variable_row_heights(&self) -> bool {
        self.scoped
    }
    /// The Rows of the steps view are the confirmed mock's `.srow2` (package FU3-KIT K4).
    fn row_height(&self) -> hbs_ui::tree::TreeRowHeight {
        hbs_ui::tree::TreeRowHeight::Slot
    }

    fn row_label_style(&self, i: usize) -> hbs_ui::tree::TreeLabelStyle {
        if self.scoped
            && let Some(Some(summary)) = self.source.summaries.get(self.start + i)
        {
            hbs_ui::tree::TreeLabelStyle::Code(summary.spans.clone())
        } else {
            hbs_ui::tree::TreeLabelStyle::Default
        }
    }
    /// A summary row's kind icon in its kind's color, as on the cards (견본 6판 `.srow2 .kc`).
    fn row_icon_color(&self, i: usize) -> Option<hbs_ui::theme::Token> {
        let summary = self.source.summaries.get(self.start + i)?.as_ref()?;
        let error = self.source.rows.get(self.start + i)?.icon == Some(hbs_ui::icons::Icon::Error);
        (self.scoped && !error).then(|| crate::slots::kind_color(summary.icon))
    }
    fn row_style(&self, i: usize) -> hbs_ui::tree::TreeRowStyle {
        if self.scoped
            && self
                .source
                .summaries
                .get(self.start + i)
                .is_some_and(Option::is_some)
        {
            hbs_ui::tree::TreeRowStyle {
                detail: hbs_ui::tree::TreeDetailStyle::Trailing,
                ..Default::default()
            }
        } else {
            self.source.row_style(self.start + i)
        }
    }
    fn parent(&self, i: usize) -> Option<usize> {
        if self.scoped {
            return None;
        }
        self.source.parent(self.start + i)?.checked_sub(self.start)
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i = self.source.position(id)?;
        (self.start..self.end).contains(&i).then(|| i - self.start)
    }
}

impl TreeSource for Source {
    fn len(&self) -> usize {
        self.rows.len()
    }
    /// The same Rows as [`SlotRows`]: the mock's `.srow2` (package FU3-KIT K4).
    fn row_height(&self) -> hbs_ui::tree::TreeRowHeight {
        hbs_ui::tree::TreeRowHeight::Slot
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
    lang: hbs_ui::UiLanguage,
    text: &'a TextDocument,
    file: u32,
    rows: Vec<Row>,
    cards: Vec<CardRecord>,
    lines: HashMap<LineId, usize>,
    /// The card whose parts the walk is in.
    card: Option<SourceMap>,
    /// The words of the loops around the walk, outermost first.
    loops: Vec<String>,
    /// The lanes of the windows met, with their card, in line order.
    lanes: Vec<(SourceMap, crate::lanes::Pending)>,
    /// The slots of the steps met (ADR 0067, package SLOT-G), with their card.
    slots: Vec<(SourceMap, crate::lanes::PendingSlot)>,
}
impl Built {
    pub(crate) fn new(
        lang: hbs_ui::UiLanguage,
        analysis: &DocumentAnalysis,
        text: &TextDocument,
    ) -> Self {
        let mut builder = Builder {
            lang,
            text,
            file: 0,
            rows: Vec::new(),
            cards: Vec::new(),
            lines: HashMap::new(),
            card: None,
            loops: Vec::new(),
            lanes: Vec::new(),
            slots: Vec::new(),
        };
        let mut skipped = Vec::new();
        if let Some(projection) = &analysis.projection {
            builder.file = projection.file;
            builder.parts(&projection.setup, None, false);
            for test in &projection.tests {
                // The skip is one state with its reason: one chunk (`ux.md` 6).
                let detail = test.skip.as_ref().map(|reason| {
                    Words::new().word(hbs_workspace::plan_skip_text_in(
                        reason,
                        crate::model_language(lang),
                    ))
                });
                let parent =
                    builder.row(&test.source, None, test.title.clone(), detail, true, false);
                if test.skip.is_some() {
                    if test.source.file == builder.file {
                        skipped.push(test.source.line);
                    }
                    builder.rows[parent].icon = Some(hbs_ui::icons::Icon::Info);
                }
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
        for unresolved in hbs_workspace::unresolved_plan_lines(analysis, text) {
            let Some(line) = text.line(unresolved) else {
                continue;
            };
            if let Some(card) = builder
                .cards
                .iter_mut()
                .find(|card| card.source.line == line.id && card.source.file == builder.file)
            {
                card.unresolved = true;
                if let Some(&index) = builder.lines.get(&line.id) {
                    builder.rows[index].detail = Some(unresolved_words(lang).into());
                    builder.rows[index].icon = Some(hbs_ui::icons::Icon::Error);
                }
                continue;
            }
            let source = SourceMap {
                file: builder.file,
                line: line.id,
                range: line.content,
            };
            // An `unconverted` line of a CSV draft (ADR 0056, package CSVD-G) shows its
            // original row and its reason, not the `.hbt` spelling of the line.
            let unconverted = analysis.unconverted.iter().find(|u| u.line == line.id);
            let (raw, words) = match unconverted {
                Some(u) => (u.original.to_string(), unconverted_words(lang, u.reason)),
                None => (builder.raw(&source), unresolved_words(lang)),
            };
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
                    let index = builder.row(
                        &step_source,
                        parent,
                        step_raw,
                        Some(unresolved_words(lang)),
                        true,
                        false,
                    );
                    builder.rows[index].icon = Some(hbs_ui::icons::Icon::Error);
                    parent = Some(index);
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
                builder.rows[index].detail = Some(words.into());
                builder.rows[index].icon = Some(hbs_ui::icons::Icon::Error);
                continue;
            }
            builder.lines.insert(line.id, builder.rows.len());
            builder.rows.push(Row {
                line: Some(line.id),
                parent,
                label: raw.into(),
                detail: Some(words.into()),
                details_only: false,
                icon: Some(hbs_ui::icons::Icon::Error),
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
        // One axis per card: the lanes of the card's windows, in line order, and its step's slot.
        type Grouped = (
            SourceMap,
            Vec<crate::lanes::Pending>,
            Option<crate::lanes::PendingSlot>,
        );
        let mut grouped = Vec::<Grouped>::new();
        let mut at = HashMap::<LineId, usize>::new();
        let mut group = |card: SourceMap| {
            *at.entry(card.line).or_insert_with(|| {
                grouped.push((card, Vec::new(), None));
                grouped.len() - 1
            })
        };
        let mut indices = Vec::new();
        for (card, lane) in std::mem::take(&mut builder.lanes) {
            if card.file == builder.file {
                indices.push((group(card), Some(lane), None));
            }
        }
        for (card, slot) in std::mem::take(&mut builder.slots) {
            if card.file == builder.file {
                indices.push((group(card), None, Some(slot)));
            }
        }
        for (index, lane, slot) in indices {
            grouped[index].1.extend(lane);
            if slot.is_some() {
                grouped[index].2 = slot;
            }
        }
        let lanes = grouped
            .into_iter()
            .map(|(card, lanes, slot)| {
                (
                    card.line,
                    Arc::new(crate::lanes::card_lanes(lang, card, lanes, slot)),
                )
            })
            .collect();
        let mut card_lines = HashMap::new();
        for (index, card) in builder.cards.iter().enumerate() {
            if card.source.file == builder.file {
                card_lines.entry(card.source.line).or_insert(index);
            }
        }
        let (slots, short) = crate::slots::build(
            &builder.cards,
            &builder.rows,
            &card_lines,
            analysis,
            text,
            &lanes,
            lang,
        );
        let plans = builder
            .lines
            .iter()
            .filter_map(|(&line, &index)| Some((line, builder.rows[index].detail.clone()?)))
            .collect();
        let originals = builder
            .lines
            .keys()
            .filter_map(|&id| {
                let line = text.line(id)?;
                Some((
                    id,
                    (line.number, text.text(line.content)?.to_owned().into()),
                ))
            })
            .collect();
        let local_cards = builder
            .cards
            .iter()
            .enumerate()
            .filter_map(|(i, c)| (card_lines.get(&c.source.line) == Some(&i)).then_some(i))
            .collect();
        Self {
            skipped: skipped
                .iter()
                .filter_map(|id| builder.lines.get(id).copied())
                .collect(),
            local_cards,
            plans,
            short,
            originals,
            slots,
            card_lines,
            cards: builder.cards.into(),
            rows: builder.rows.into(),
            lines: builder.lines,
            lanes,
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
        let lang = self.lang;
        if source.file != self.file {
            return hbs_ui::ui_format!(
                lang,
                "File {} · Source text unknown",
                "파일 {} · 원문 알 수 없음",
                source.file
            );
        }
        self.text.text(source.range).map_or_else(
            || {
                lang.label("Source text unknown", "원문 알 수 없음")
                    .to_owned()
            },
            str::to_owned,
        )
    }
    fn row(
        &mut self,
        source: &SourceMap,
        parent: Option<usize>,
        label: String,
        detail: Option<Words>,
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
            icon: Some(hbs_ui::icons::Icon::Info),
            details_only: false,
            detail: detail.map(DetailPhrase::from),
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
        let lang = self.lang;
        let language = crate::model_language(lang);
        let length = move |value| words::length(value, language);
        let interval = move |anchor, value| words::interval(anchor, value, language);
        let plan = move || Words::new().word(words::POSITION.label_with(lang.labels()));
        let raw = self.raw(&part.source);
        // The card the walk was in before this part, when this part is a card of its own.
        let mut outer = None;
        if !inside_step || matches!(part.kind, ProjectedKind::Step { .. }) {
            let (title, parts) = match &part.kind {
                ProjectedKind::Step { title, parts, .. } => {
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
            outer = Some(self.card.replace(part.source));
        }
        // Each detail is composed in the chunks a line breaks between (package FU3-PLAN): the
        // plan's words from `hbs_plan::words`, this view's words around them.
        let (detail, container, folded) = match &part.kind {
            ProjectedKind::Action(action) => (
                interval(StatusWord::ActionCommand, action.length),
                !action.windows.is_empty(),
                false,
            ),
            ProjectedKind::Wait { length: wait } => {
                (interval(StatusWord::EndOfPreviousLine, *wait), false, false)
            }
            // FX-ASK2: a person line waits for the person's answer from the end of the line
            // before it; its length is the plan's unknown, never zero.
            ProjectedKind::Ask { length: wait } | ProjectedKind::Operator { length: wait } => {
                (interval(StatusWord::EndOfPreviousLine, *wait), false, false)
            }
            ProjectedKind::WaitUntil {
                length: wait,
                timeout,
            } => (
                interval(StatusWord::EndOfPreviousLine, *wait)
                    .then()
                    .word("timeout")
                    .word(length(*timeout)),
                false,
                false,
            ),
            ProjectedKind::Repeat { count, .. } => (repeat_words(lang, *count), true, true),
            ProjectedKind::ForEach { values, .. } => {
                let mut words = Words::new().phrase(lang.label("Repeat value", "반복 값"));
                for (n, value) in values.iter().enumerate() {
                    if n > 0 {
                        words = words.mark(",");
                    }
                    words = words.word(plan_value(lang, value));
                }
                (words, true, true)
            }
            ProjectedKind::Call(_) => (plan(), true, true),
            ProjectedKind::Step { .. } => (plan(), true, false),
            ProjectedKind::Window(window) => (window_detail(lang, window), true, false),
            ProjectedKind::Start(start) => {
                let lane = plan()
                    .then()
                    .word(lang.label("Resource", "자원"))
                    .word(lang.label("lane →", "레인 →"));
                (
                    match start.lane {
                        Lane::Stopped(end) => match (end.file == self.file)
                            .then(|| self.text.line(end.line))
                            .flatten()
                        {
                            Some(line) => lane.word("stop").then().word(hbs_ui::ui_format!(
                                lang,
                                "line {}",
                                "{}줄",
                                line.number
                            )),
                            None => lane
                                .word("stop")
                                .then()
                                .word(hbs_ui::ui_format!(lang, "File {}", "파일 {}", end.file))
                                .then()
                                .phrase(
                                    lang.label("Source text line unknown", "원문 줄 알 수 없음"),
                                ),
                        },
                        Lane::Held => lane.word(lang.label("Released by engine", "엔진이 해제")),
                    },
                    !start.windows.is_empty(),
                    false,
                )
            }
            ProjectedKind::Check
            | ProjectedKind::Let { .. }
            | ProjectedKind::Stop { .. }
            | ProjectedKind::Attach { .. } => (plan(), false, false),
            other => (
                Words::new().word(hbs_ui::ui_format!(
                    lang,
                    "Value unknown to this version {other:?}",
                    "이 버전이 모르는 값 {other:?}"
                )),
                false,
                false,
            ),
        };
        let label = if part.source.file == self.file {
            raw
        } else {
            match &part.kind {
                ProjectedKind::Action(action) => hbs_ui::ui_format!(
                    lang,
                    "{}.{} · Source text unknown",
                    "{}.{} · 원문 알 수 없음",
                    action.role.as_str(),
                    action.verb.as_str()
                ),
                ProjectedKind::Call(call) => {
                    hbs_ui::ui_format!(
                        lang,
                        "call {} · Source text unknown",
                        "call {} · 원문 알 수 없음",
                        call.name.as_str()
                    )
                }
                ProjectedKind::Wait { .. } => lang
                    .label("wait · Source text unknown", "wait · 원문 알 수 없음")
                    .to_owned(),
                _ => lang
                    .label("Source text unknown", "원문 알 수 없음")
                    .to_owned(),
            }
        };
        let index = self.row(&part.source, parent, label, Some(detail), container, folded);
        self.rows[index].details_only = matches!(
            &part.kind,
            ProjectedKind::Action(_)
                | ProjectedKind::Wait { .. }
                | ProjectedKind::Ask { .. }
                | ProjectedKind::Operator { .. }
                | ProjectedKind::WaitUntil { .. }
                | ProjectedKind::Window(_)
                | ProjectedKind::Step { .. }
                | ProjectedKind::Call(_)
                | ProjectedKind::Start(_)
                | ProjectedKind::Attach { .. }
                | ProjectedKind::Let { .. }
                | ProjectedKind::Stop { .. }
        );
        let owner = Some(part.source);
        match &part.kind {
            ProjectedKind::Action(action) => {
                for window in &action.windows {
                    self.window(window, index, owner);
                }
            }
            ProjectedKind::Start(start) => {
                for window in &start.windows {
                    self.window(window, index, owner);
                }
            }
            ProjectedKind::Window(window) => {
                self.lane(window, None);
                for mark in &window.marks {
                    self.mark(mark, index);
                }
            }
            ProjectedKind::Step { parts, slot, .. } => {
                // The slot line is the step's first line: its row, with the lines under it,
                // comes before the step's other lines (ADR 0067, package SLOT-G).
                if let Some(slot) = slot {
                    self.slot(slot, index);
                }
                self.parts(parts, Some(index), true)
            }
            ProjectedKind::Repeat { count, parts } => {
                self.loops.push(repeat_words(lang, *count).text());
                self.parts(parts, Some(index), inside_step);
                self.loops.pop();
            }
            ProjectedKind::ForEach { values, parts, .. } => {
                let count = values.len();
                let noun = hbs_ui::english_noun(count, "value", "values");
                self.loops.push(hbs_ui::ui_format!(
                    lang,
                    "Repeat {count} {noun}",
                    "반복 값 {count}개"
                ));
                self.parts(parts, Some(index), inside_step);
                self.loops.pop();
            }
            ProjectedKind::Call(call) => {
                self.parts(&call.parts, Some(index), inside_step);
                for window in &call.windows {
                    self.window(window, index, owner);
                }
            }
            _ => {}
        }
        if let Some(outer) = outer {
            self.card = outer;
        }
    }
    fn window(&mut self, window: &ProjectedWindow, parent: usize, owner: Option<SourceMap>) {
        let lang = self.lang;
        self.lane(window, owner);
        let index = self.row(
            &window.source,
            Some(parent),
            self.raw(&window.source),
            Some(window_detail(lang, window)),
            true,
            false,
        );
        self.rows[index].details_only = true;
        for mark in &window.marks {
            self.mark(mark, index);
        }
    }
    /// The `slot` line of a step under the step's row `parent` (ADR 0067, package SLOT-G): its
    /// row with the nominal span's words (`명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms`) and its
    /// anchor (`첫 슬롯`, `격자 · …`), the lines under it, and its lane in the card.
    fn slot(&mut self, slot: &hbs_plan::ProjectedSlot, parent: usize) {
        let lang = self.lang;
        let raw = self.raw(&slot.source);
        let detail = crate::lanes::slot_words(lang, slot.length)
            .then()
            .word(crate::lanes::slot_anchor(lang, slot));
        let index = self.row(
            &slot.source,
            Some(parent),
            raw.clone(),
            Some(detail),
            !slot.marks.is_empty(),
            false,
        );
        self.rows[index].details_only = true;
        for mark in &slot.marks {
            self.mark(mark, index);
        }
        if let Some(card) = self.card {
            let slot = crate::lanes::pending_slot(lang, slot, raw.trim().to_owned());
            self.slots.push((card, slot));
        }
    }
    /// The lane of `window` under `owner` in the card the walk is in (FX-LANE).
    fn lane(&mut self, window: &ProjectedWindow, owner: Option<SourceMap>) {
        let Some(card) = self.card else {
            return;
        };
        let words = |source: &SourceMap| self.raw(source).trim().to_owned();
        let label = match &owner {
            Some(owner) => format!("{} · {}", words(owner), words(&window.source)),
            None => words(&window.source),
        };
        let lane = crate::lanes::pending(self.lang, window, owner, label, &self.loops);
        self.lanes.push((card, lane));
    }
    fn mark(&mut self, mark: &ProjectedMark, parent: usize) {
        let lang = self.lang;
        let detail = match mark.mode {
            MarkMode::Expect { hold: Some(hold) } => {
                words::interval(StatusWord::ConditionMet, hold, crate::model_language(lang))
            }
            MarkMode::Expect { hold: None } => Words::new().word("expect"),
            MarkMode::Always => Words::new().word("always").word("━━━"),
            MarkMode::Never => Words::new().word("never").word("////"),
            MarkMode::Let { slot } => Words::new().word("let").then().word(hbs_ui::ui_format!(
                lang,
                "Slot {}",
                "슬롯 {}",
                slot.0
            )),
            // ADR 0067 (package SLOT-G): the line of an ordered expectation is numbered by the
            // event of its key it is judged on, `2번째 사건`; an end read is `끝 읽기` (ux 3).
            MarkMode::Ordered { ordinal } => Words::new()
                .word(if ordinal == 1 { "expect" } else { "then" })
                .then()
                .word(
                    StatusWord::EventOrdinal
                        .label_with(lang.labels())
                        .replace("{k}", &ordinal.to_string()),
                ),
            MarkMode::EndRead => Words::new()
                .word("expect")
                .word("at end")
                .then()
                .word(StatusWord::EndRead.label_with(lang.labels())),
        };
        let index = self.row(
            &mark.source,
            Some(parent),
            self.raw(&mark.source),
            Some(detail),
            false,
            false,
        );
        self.rows[index].details_only = true;
    }
}

/// The words of an `unconverted` line (ADR 0056, package CSVD-G): `변환 안 된 줄(<이유>)` /
/// `Unconverted line (<reason>)`, one chunk.
fn unconverted_words(lang: hbs_ui::UiLanguage, reason: hbs_workspace::UnconvertedReason) -> Words {
    let model = lang.select(
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    );
    Words::new().word(hbs_workspace::unconverted_reason_label(reason, model))
}

/// The `Unresolved` word of a line the plan has no node of, one chunk.
fn unresolved_words(lang: hbs_ui::UiLanguage) -> Words {
    Words::new().word(StatusWord::Unresolved.label_with(lang.labels()))
}
/// The words of a `repeat`'s count: the row's detail and the loop of a lane inside it.
fn repeat_words(lang: hbs_ui::UiLanguage, count: Count) -> Words {
    let repeat = Words::new().word(lang.label("Repeat", "반복"));
    match count {
        Count::Known(count) => repeat.word(count.to_string()),
        // The words of a slot's unknown are the plan's (BB3-UI F6): `Repeat Unknown (slot 3)`.
        Count::Slot(slot) => repeat.word(words::slot_unknown(slot, crate::model_language(lang))),
    }
}
/// The words of a window from the line it stands under (`hbs_plan::words::window`, design
/// 6.5): the diagram's window mark has the same words.
fn window_detail(lang: hbs_ui::UiLanguage, window: &ProjectedWindow) -> Words {
    words::window(
        window.anchor,
        window.delay,
        window.length,
        window.full,
        crate::model_language(lang),
    )
}
fn plan_value(lang: hbs_ui::UiLanguage, value: &PlanValue) -> String {
    let literal = |value| hbs_workspace::value_text_in(value, crate::model_language(lang));
    match value {
        PlanValue::Literal(value) => literal(value),
        PlanValue::Dut { path, value } => format!("$dut.{path} = {}", literal(value)),
        PlanValue::Default(value) => {
            hbs_ui::ui_format!(lang, "Default {}", "기본값 {}", literal(value))
        }
        PlanValue::Slot(slot) => words::slot_unknown(*slot, crate::model_language(lang)),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use hbs_plan::{Length, LengthUnknown, WindowAnchor};
    use hbs_schema::language::Language;
    fn interval(anchor: StatusWord, value: Length) -> String {
        words::interval(anchor, value, Language::Korean).text()
    }
    fn length(value: Length) -> String {
        words::length(value, Language::Korean)
    }

    /// BB3-UI F6: a `repeat` whose count a slot gives, and a slot's value, say the slot's
    /// unknown in the plan's words in both languages: `Repeat Unknown (slot 3)`, with the fixed
    /// word's capital. Catches the view's own `Repeat unknown (slot 3)` back.
    #[test]
    fn a_slot_count_and_a_slot_value_say_the_plan_s_unknown() {
        let slot = hbs_plan::SlotId(3);
        for (lang, count) in [
            (hbs_ui::UiLanguage::English, "Repeat Unknown (slot 3)"),
            (hbs_ui::UiLanguage::Korean, "반복 모름(슬롯 3)"),
        ] {
            assert_eq!(repeat_words(lang, Count::Slot(slot)).text(), count);
            assert_eq!(
                plan_value(lang, &PlanValue::Slot(slot)),
                words::slot_unknown(slot, crate::model_language(lang))
            );
        }
    }

    /// C1/C2 and P3 of package FU3-PLAN: catches converting the end T into T-D, a missing
    /// anchor, unknown-to-zero, and an action window whose length reads as the time from the
    /// command to the response.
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
            window_detail(hbs_ui::UiLanguage::Korean, &window).text(),
            "계획 · 상대 · 기준 동작 지령 · 응답 뒤 200 ms부터 1 s까지 · 지령부터 응답까지, 모름(장비 동작) · full"
        );
        assert_eq!(
            window_detail(hbs_ui::UiLanguage::English, &window).text(),
            "Plan · Relative · Anchor Action command · From 200 ms to 1 s after the response · Command to response, Unknown (device action) · full"
        );
        window.anchor = WindowAnchor::Call;
        window.delay = None;
        window.length = Length::Unknown(LengthUnknown::Slot(hbs_plan::SlotId(3)));
        window.full = false;
        assert_eq!(
            window_detail(hbs_ui::UiLanguage::Korean, &window).text(),
            "계획 · 상대 · 기준 call 끝 · 길이 모름(슬롯 3)"
        );
        assert_eq!(
            length(Length::Unknown(LengthUnknown::Action)),
            "모름(장비 동작)"
        );
        assert_eq!(
            length(Length::Unknown(LengthUnknown::Until)),
            "모름(조건 대기)"
        );
        assert_eq!(
            length(Length::Unknown(LengthUnknown::Person)),
            "모름(사람의 답)"
        );
        assert_eq!(length(Length::Known(hbs_schema::Nanos(0))), "0 ms");
        for (anchor, expected) in [
            (
                StatusWord::ActionCommand,
                "계획 · 상대 · 기준 동작 지령 · 길이 2 ms",
            ),
            (
                StatusWord::EndOfPreviousLine,
                "계획 · 상대 · 기준 앞 줄 끝 · 길이 2 ms",
            ),
            (
                StatusWord::ConditionMet,
                "계획 · 상대 · 기준 조건 성립 · 길이 2 ms",
            ),
        ] {
            assert_eq!(
                interval(anchor, Length::Known(hbs_schema::Nanos(2_000_000))),
                expected
            );
        }
        assert_eq!(
            words::interval(
                StatusWord::ActionCommand,
                Length::Known(hbs_schema::Nanos(2_000_000)),
                Language::English
            )
            .text(),
            "Plan · Relative · Anchor Action command · Length 2 ms"
        );
        window.anchor = WindowAnchor::Block;
        assert_eq!(
            window_detail(hbs_ui::UiLanguage::Korean, &window).text(),
            "계획 · 상대 · 기준 창 시작 · 길이 모름(슬롯 3)"
        );
        assert_eq!(
            plan_value(
                hbs_ui::UiLanguage::Korean,
                &PlanValue::Slot(hbs_plan::SlotId(4))
            ),
            "모름(슬롯 4)"
        );
    }
}
