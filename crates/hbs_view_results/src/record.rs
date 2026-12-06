use crate::{
    ATTACHMENT_MISMATCH, ChannelRecord, LinkState, RECORD_INCOMPLETE, ResultRowRecord, ShownRecord,
    words,
};
use hbs_record::{IterInfo, LineResult, ScopeResult};
use hbs_runs::{RecordedLet, RecordedVerdict, RunResults};
use hbs_schema::{Digest, ScopeSeg, StepRef, Verdict};
use hbs_text::{LineLink, compare_lines};
use hbs_ui::{
    icons::Icon,
    tree::{TreeDetailStyle, TreeRow, TreeRowStyle, TreeSource},
};
use hbs_workspace::{DocumentId, DocumentSnapshot};
use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    sync::Arc,
};

/// One line of a record's details: a key and its value, or one phrase without a key of its own
/// (`key` `None`, [`HeaderFact::line`]). `label` is the whole line, for its tooltip and copy.
#[derive(Clone)]
pub(super) struct HeaderFact {
    pub key: Option<gpui::SharedString>,
    pub value: gpui::SharedString,
    pub label: gpui::SharedString,
    pub icon: Icon,
}

impl HeaderFact {
    pub(super) fn new(
        key: impl Into<gpui::SharedString>,
        value: impl Into<gpui::SharedString>,
        icon: Icon,
    ) -> Self {
        let key = key.into();
        let value = value.into();
        let label = format!("{key} · {value}").into();
        Self {
            key: Some(key),
            value,
            label,
            icon,
        }
    }
    /// A line whose words are one phrase made elsewhere (who started the run, `hbs_record`'s
    /// words): drawn whole across the row, not cut into a key and a value (BB3-UI F9).
    pub(super) fn line(words: impl Into<gpui::SharedString>, icon: Icon) -> Self {
        let words = words.into();
        Self {
            key: None,
            value: words.clone(),
            label: words,
            icon,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Item {
    pub label: gpui::SharedString,
    pub detail: Option<gpui::SharedString>,
    pub detail_style: TreeDetailStyle,
    pub icon: Icon,
    pub result: Option<usize>,
    /// The cause row ([`crate::ShownRecord::causes`]) this item draws.
    pub cause: Option<usize>,
    /// The unrun test's row ([`crate::ShownRecord::unrun`]) this item draws.
    pub unrun: Option<usize>,
    /// A failure the next and previous failure go to (FX-RES): a result row whose verdict is
    /// one of [`failing`], or a cause row.
    pub failure: bool,
    pub parent: Option<usize>,
    pub depth: u16,
    pub end: usize,
    pub facts: Option<gpui::SharedString>,
    /// The inputs of the computed value the row shows, one line each (`<인자> · <출처 낱말>`,
    /// package CALC-G): under the row's words in its tooltip, and rows of their own in the
    /// details. Empty for any other row. The lines stay apart from `facts`, a one-line text.
    pub inputs: Arc<[gpui::SharedString]>,
    /// The one-line meaning of a verdict row's word and reason (package UXR-RUN2, `ux.md` 7
    /// 「판정 행과 실패 훑기」): `{낱말}: {뜻}`, the glossary's, in the details and under the row's
    /// tooltip. Words that explain, never the verdict's word. `None` without a known meaning.
    pub meaning: Option<gpui::SharedString>,
    /// What a judging line's verdict row compared (package UXR-RUN2): the expected side, which
    /// is the line's source as the run read it (the record carries no compared value), and the
    /// observed value with its unit, or the word of its place (`알 수 없음`). `None` for a row
    /// without its verdict event.
    pub compared: Option<(gpui::SharedString, gpui::SharedString)>,
    /// The names of a history row's label that give their room first when the row is narrow
    /// (package UXR-RUN2, `ux.md` 7: the test file and the DUT), as byte ranges of `label`; the
    /// date, the time, `UTC` and the source word keep theirs. Empty for any other row.
    pub names: Arc<[std::ops::Range<usize>]>,
    evidence_prefix: Option<usize>,
    /// The row stays when only failures are shown (FX-RES): the record's head, a failure, the
    /// evidence of a failing result, and the rows of what went wrong with the run (refusal,
    /// stop, arming refusal, incomplete record, torn line).
    pub kept: bool,
}
impl Item {
    pub fn new(text: impl Into<gpui::SharedString>, icon: Icon) -> Self {
        Self {
            label: text.into(),
            detail: None,
            detail_style: TreeDetailStyle::default(),
            icon,
            result: None,
            cause: None,
            unrun: None,
            failure: false,
            parent: None,
            depth: 0,
            end: 0,
            facts: None,
            inputs: Arc::from([]),
            meaning: None,
            compared: None,
            names: Arc::from([]),
            evidence_prefix: None,
            kept: false,
        }
    }
    /// The item, kept when only failures are shown.
    fn kept(mut self) -> Self {
        self.kept = true;
        self
    }
}
/// The verdicts that are failures for the failures-only rows and the next and previous failure
/// (FX-RES, FR-UXB-33): the ones that keep a run from being clean (design 7's exit codes 1 and
/// 2): 실패, 판정 불가, 오류, 중단.
pub(crate) fn failing(verdict: Verdict) -> bool {
    FAILING.contains(&verdict.kind())
}
/// The verdict words of [`failing`], in the order `ux.md` 7 says them: what [실패만 보기] keeps and its
/// tooltip names (package UXR-RUN2).
pub(crate) const FAILING: [hbs_schema::VerdictKind; 4] = [
    hbs_schema::VerdictKind::Fail,
    hbs_schema::VerdictKind::Inconclusive,
    hbs_schema::VerdictKind::Error,
    hbs_schema::VerdictKind::Aborted,
];
/// The row a line request is for: a result row, a cause row or an unrun test's row, by its
/// index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowRef {
    Result(usize),
    Cause(usize),
    Unrun(usize),
}
#[derive(Clone, Default)]
pub(crate) struct Items {
    pub history: bool,
    pub language: hbs_ui::UiLanguage,
    pub items: Arc<[Item]>,
    pub shown: Option<Arc<ShownRecord>>,
    pub generation: u64,
    /// The items that are failures, in order (FX-RES).
    pub failures: Arc<[usize]>,
    /// The items kept when only failures are shown, in order (FX-RES).
    pub kept: Arc<[usize]>,
    /// The items the tree shows when only some are: `None` shows them all.
    pub only: Option<Arc<[usize]>>,
    pub header: Arc<[HeaderFact]>,
    pub folded: std::collections::BTreeSet<usize>,
    // (first hidden position, end, visible offset, cumulative number hidden).
    pub(super) hidden: Vec<(usize, usize, usize, usize)>,
}
impl Items {
    /// The item with the tree row id `id`, and its number among [`Self::items`].
    pub fn item_of(&self, id: &str) -> Option<(usize, &Item)> {
        let index = self.item_index(id)?;
        Some((index, self.items.get(index)?))
    }
    /// The number among [`Self::items`] of the row id `id`: `<generation>:<item>`.
    fn item_index(&self, id: &str) -> Option<usize> {
        let (g, i) = id.split_once(':')?;
        if g.parse().ok() != Some(self.generation) {
            return None;
        }
        i.parse::<usize>().ok().filter(|i| *i < self.items.len())
    }
    /// The tree row id of the item `index`.
    pub fn id_of(&self, index: usize) -> gpui::SharedString {
        format!("{}:{index}", self.generation).into()
    }
    /// The item the tree's visible row `row` draws.
    fn visible(&self, row: usize) -> Option<usize> {
        if row >= self.len() {
            return None;
        }
        let n = self.hidden.partition_point(|r| r.2 <= row);
        let pos = row + n.checked_sub(1).map_or(0, |i| self.hidden[i].3);
        Some(self.only.as_ref().map_or(pos, |list| list[pos]))
    }
    fn logical(&self, index: usize) -> usize {
        self.only
            .as_ref()
            .map_or(index, |list| list.partition_point(|i| *i < index))
    }
    pub fn filter(&mut self, failures_only: bool) {
        self.only = failures_only.then(|| self.kept.clone());
        self.hidden.clear();
        let mut removed = 0;
        for &index in &self.folded {
            let start = self.logical(index + 1);
            let end = self.logical(self.items[index].end);
            if start >= end || self.hidden.last().is_some_and(|r| start < r.1) {
                continue;
            }
            let offset = start - removed;
            removed += end - start;
            self.hidden.push((start, end, offset, removed));
        }
    }
}
impl TreeSource for Items {
    fn len(&self) -> usize {
        self.only
            .as_ref()
            .map_or(self.items.len(), |only| only.len())
            - self.hidden.last().map_or(0, |r| r.3)
    }
    fn row(&self, row: usize) -> Option<TreeRow> {
        let lang = self.language;
        let i = self.visible(row)?;
        let item = self.items.get(i)?;
        let place = |line: u32| Some(hbs_ui::ui_format!(lang, "line {line}", "{line}줄").into());
        let shown = self.shown.as_ref();
        let detail = match (
            item.result.and_then(|n| shown?.rows.get(n)),
            item.cause.and_then(|n| shown?.causes.get(n)),
            item.unrun.and_then(|n| shown?.unrun.get(n)),
        ) {
            (Some(row), _, _) => place(row.step.line),
            (None, Some(cause), _) => place(cause.step.line),
            (None, None, Some(unrun)) => place(unrun.step.line),
            (None, None, None) => item.detail.clone(),
        };
        Some(TreeRow {
            id: self.id_of(i),
            depth: item.depth,
            label: item.label.clone(),
            detail,
            icon: (!self.history && item.evidence_prefix.is_none()).then_some(item.icon),
            expanded: (item.end > i + 1).then(|| !self.folded.contains(&i)),
        })
    }
    /// The history is a flat list of records: its rows start at the row's padding, as the
    /// mock's history rows do, without the empty chevron slot of a tree (package FU3-UI, G7 2
    /// of UIX: the time began 26 DIP in).
    fn reserve_chevron_space(&self, _: usize) -> bool {
        !self.history
    }
    fn row_label_style(&self, row: usize) -> hbs_ui::tree::TreeLabelStyle {
        let Some(item) = self.visible(row).and_then(|index| self.items.get(index)) else {
            return hbs_ui::tree::TreeLabelStyle::Default;
        };
        if !item.names.is_empty() {
            return hbs_ui::tree::TreeLabelStyle::ShrinkingNames(item.names.clone());
        }
        item.evidence_prefix
            .map_or(hbs_ui::tree::TreeLabelStyle::Default, |bytes| {
                hbs_ui::tree::TreeLabelStyle::MutedPrefix { bytes }
            })
    }
    fn row_style(&self, row: usize) -> TreeRowStyle {
        TreeRowStyle {
            detail: self
                .visible(row)
                .map_or(TreeDetailStyle::Note, |i| self.items[i].detail_style),
            ..TreeRowStyle::default()
        }
    }
    fn row_tooltip(&self, row: usize) -> Option<gpui::SharedString> {
        let item = self.items.get(self.visible(row)?)?;
        let shown = self.shown.as_deref();
        let place = item
            .result
            .and_then(|i| shown?.rows.get(i).map(|r| (&r.file, r.step.line, &r.link)))
            .or_else(|| {
                item.cause.and_then(|i| {
                    shown?
                        .causes
                        .get(i)
                        .map(|r| (&r.file, r.step.line, &r.link))
                })
            })
            .or_else(|| {
                item.unrun
                    .and_then(|i| shown?.unrun.get(i).map(|r| (&r.file, r.step.line, &r.link)))
            });
        let words = place
            .map(|(file, line, link)| {
                format!(
                    "{} · {} · {}",
                    item.facts.as_ref().unwrap_or(&item.label),
                    words::line_place(self.language, file.as_deref(), line),
                    words::link(self.language, link)
                )
                .into()
            })
            .or_else(|| item.facts.clone());
        // The verdict's meaning, a line under the row's words (package UXR-RUN2).
        let words = match (&item.meaning, words) {
            (Some(meaning), words) => {
                Some(format!("{}\n{meaning}", words.as_ref().unwrap_or(&item.label)).into())
            }
            (None, words) => words,
        };
        if item.inputs.is_empty() {
            return words;
        }
        // A computed value's inputs, a line each under the row's words (CALC-G).
        let mut text = words.unwrap_or_else(|| item.label.clone()).to_string();
        for input in item.inputs.iter() {
            text.push('\n');
            text.push_str(input);
        }
        Some(text.into())
    }
    fn row_icon_color(&self, row: usize) -> Option<hbs_ui::theme::Token> {
        use hbs_ui::theme::Token;
        match self.items.get(self.visible(row)?)?.icon {
            Icon::Success => Some(Token::Success),
            Icon::Error => Some(Token::Error),
            Icon::Warning => Some(Token::Warning),
            _ => None,
        }
    }
    fn parent(&self, row: usize) -> Option<usize> {
        let parent = self.items.get(self.visible(row)?)?.parent?;
        self.position(&self.id_of(parent))
    }
    /// The row of an id is a search of the shown items (they are in order): never a scan.
    fn position(&self, id: &str) -> Option<usize> {
        let index = self.item_index(id)?;
        let pos = match &self.only {
            Some(only) => only.binary_search(&index).ok()?,
            None => index,
        };
        let cut = self.hidden.partition_point(|r| r.0 <= pos);
        let prev = cut.checked_sub(1).map(|i| self.hidden[i]);
        if prev.is_some_and(|r| pos < r.1) {
            None
        } else {
            Some(pos - prev.map_or(0, |r| r.3))
        }
    }
}
/// The test a recorded step stands in, by its 1-based number in its file; `None` in a file's
/// setup or teardown.
fn test_of(step: &StepRef) -> Option<u32> {
    step.path.iter().find_map(|seg| match seg {
        ScopeSeg::Test(k) => Some(*k),
        _ => None,
    })
}
/// The file name of the recorded input `digest`, when the record settles its path.
pub(crate) fn file_name(results: &RunResults, digest: &Digest) -> Option<Arc<str>> {
    let path = results.input_path(digest)?;
    Some(
        path.file_name()
            .map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy())
            .into(),
    )
}
/// What a result row says besides its verdict: `reason`, the words that stand for the verdict's
/// when the record gives the verdict a reason of its own (a test a person's stop aborted:
/// `중단(정지)`) with that reason's meaning when the glossary gives one; and `source`, the judging
/// line's text as the run read it (`None` when the record does not hold it).
#[derive(Default)]
struct RowWords<'a> {
    reason: Option<(String, Option<(&'static str, &'static str)>)>,
    source: Option<&'a str>,
}
struct Builder<'a> {
    lang: hbs_ui::UiLanguage,
    stage: gpui::SharedString,
    record: &'a RunResults,
    rows: Vec<ResultRowRecord>,
    items: Vec<Item>,
    events: HashMap<&'a StepRef, VecDeque<&'a RecordedVerdict>>,
}
impl Builder<'_> {
    /// A result row; `said` holds the words of a reason the record gives the verdict and the
    /// judging line's source ([`RowWords`]).
    fn add(
        &mut self,
        step: &StepRef,
        title: String,
        verdict: Verdict,
        iterations: &[IterInfo],
        evidence: Option<RecordedVerdict>,
        said: RowWords<'_>,
    ) {
        let lang = self.lang;
        let (word, icon) = words::verdict(lang, verdict);
        let RowWords { reason, source } = said;
        let (word, reason_meaning) = match reason {
            Some((words, meaning)) => (words, meaning),
            None => (word, None),
        };
        let meaning = words::meaning(lang, verdict, reason_meaning);
        let index = self.rows.len();
        let mut label = format!("{} · {word} · {title}", self.stage);
        for it in iterations {
            label.push_str(&hbs_ui::ui_format!(
                lang,
                " · iteration {}",
                " · {}회",
                it.index
            ));
            if let Some(count) = it.count {
                label.push_str(&hbs_ui::ui_format!(lang, " / {count}", " / {count}회"));
            }
            for (name, val) in &it.vars {
                label.push_str(&format!(" · {}={}", name.as_str(), words::value(lang, val)));
            }
        }
        let failure = failing(verdict);
        let mut item = Item::new(label, icon);
        item.result = Some(index);
        item.failure = failure;
        item.kept = failure;
        item.meaning = meaning.map(Into::into);
        item.compared = evidence.as_ref().map(|e| words::compared(lang, e, source));
        self.items.push(item);
        if let Some(e) = &evidence {
            let parent = self.items.len() - 1;
            let value = e
                .judgement
                .value
                .as_ref()
                .map(|v| words::value(lang, v))
                .or_else(|| {
                    e.answer.map(|v| {
                        hbs_runs::person_answer_text_in(crate::model_language(lang), v).to_owned()
                    })
                })
                .unwrap_or_else(|| lang.label("Unknown", "알 수 없음").to_owned());
            let mut evidence = Item::new(
                hbs_ui::ui_format!(lang, "evidence · {value}", "근거 · {value}"),
                Icon::Info,
            );
            evidence.evidence_prefix = Some(lang.label("evidence", "근거").len());
            evidence.parent = Some(parent);
            evidence.detail_style = TreeDetailStyle::Trailing;
            evidence.facts = Some(words::evidence(lang, e).into());
            // A computed value's inputs, one line each (CALC-G).
            evidence.inputs = words::inputs(
                lang,
                e.judgement.origin,
                e.judgement.computed_from.as_deref(),
            );
            evidence.detail = Some(match (e.judgement.clock, e.judgement.evidence) {
                (Some(c), Some(t)) => format!(
                    "{} · {}",
                    words::clock(lang, c),
                    words::span_text(lang, t.earliest.map(|v| v.0), t.latest.0)
                )
                .into(),
                _ => lang.label("Unknown time", "시각 알 수 없음").into(),
            });
            evidence.kept = failure;
            self.items.push(evidence);
        }
        self.rows.push(ResultRowRecord {
            stage: self.stage.clone(),
            step: step.clone(),
            title: title.into(),
            verdict,
            word: word.into(),
            icon,
            iterations: Arc::from(iterations),
            evidence: evidence.into_iter().collect(),
            link: LinkState::Searching,
            file: file_name(self.record, &step.input),
        });
    }
    /// A warning row for each slot of `owner` (a test's title, a file's name) that did not keep
    /// its time (record version 6, ADR 0067; package SLOT-G): `<owner> · 슬롯 시간 넘김 · 2 ms ·
    /// 줄이 늦음`, with the place of the slot's `slot` line as its detail. A warning beside the
    /// verdict, which stays as it is; the row is no failure.
    fn overruns(&mut self, owner: &str, overruns: &[(StepRef, hbs_record::version6::Overrun)]) {
        let lang = self.lang;
        for (step, overrun) in overruns {
            let warning = hbs_runs::slot_overrun_text_in(crate::model_language(lang), overrun);
            let mut item = Item::new(format!("{owner} · {warning}"), Icon::Warning);
            item.detail = Some(
                words::line_place(
                    lang,
                    file_name(self.record, &step.input).as_deref(),
                    step.line,
                )
                .into(),
            );
            self.items.push(item);
        }
    }
    fn line(&mut self, line: &LineResult, it: &[IterInfo]) {
        let lang = self.lang;
        let evidence = self
            .events
            .get_mut(&line.step)
            .and_then(VecDeque::pop_front)
            .cloned();
        let source = self
            .record
            .input_text(&line.step.input)
            .ok()
            .flatten()
            .and_then(|doc| {
                let row = usize::try_from(line.step.line).ok()?.checked_sub(1)?;
                doc.text(doc.lines().get(row)?.content)
                    .map(str::trim)
                    .map(str::to_owned)
            });
        let title = source
            .clone()
            .unwrap_or_else(|| hbs_ui::ui_format!(lang, "line {}", "{}줄", line.step.line));
        self.add(
            &line.step,
            title,
            line.verdict,
            it,
            evidence,
            RowWords {
                reason: None,
                source: source.as_deref(),
            },
        );
    }
    fn scope(&mut self, s: &ScopeResult, it: &mut Vec<IterInfo>, direct_lines: bool) {
        if let Some(info) = &s.iter {
            it.push(info.clone());
        }
        let title = s
            .title
            .clone()
            .unwrap_or_else(|| s.scope.as_str().to_owned());
        self.add(&s.step, title, s.verdict, it, None, RowWords::default());
        if direct_lines {
            for line in &s.lines {
                self.line(line, it);
            }
        }
        for inner in &s.children {
            self.scope(inner, it, direct_lines);
        }
        if s.iter.is_some() {
            it.pop();
        }
    }
}
fn collect_iterations(
    scope: &ScopeResult,
    path: &mut Vec<IterInfo>,
    out: &mut HashMap<StepRef, Arc<[IterInfo]>>,
) {
    if let Some(item) = &scope.iter {
        path.push(item.clone());
    }
    if !path.is_empty() {
        let stack: Arc<[IterInfo]> = Arc::from(path.as_slice());
        for line in &scope.lines {
            out.insert(line.step.clone(), stack.clone());
        }
    }
    for child in &scope.children {
        collect_iterations(child, path, out);
    }
    if scope.iter.is_some() {
        path.pop();
    }
}
/// The record's verdict events by the step of the line they judged (an unrun line's planned
/// step), each step's in record order: a line's row takes the next one of its step.
fn verdict_events(r: &RunResults) -> HashMap<&StepRef, VecDeque<&RecordedVerdict>> {
    let mut events: HashMap<&StepRef, VecDeque<&RecordedVerdict>> = HashMap::new();
    for e in r.verdicts() {
        events
            .entry(
                e.judgement
                    .unrun
                    .as_ref()
                    .map_or(&e.judgement.step, |u| &u.planned_step),
            )
            .or_default()
            .push_back(e);
    }
    events
}

/// The evidence rows this view shows of each test of `r`'s fold (`RunResult::tests`, in its
/// order), in `lang`: for each of the test's verdict lines the row the view draws under it, the
/// words of [`words::evidence`] of the line's verdict event, in the test's line order. A line
/// without an event has no row (package AIC-F fix round 2, H1: `get_record`'s `evidence`).
pub fn tests_evidence_in(lang: hbs_ui::UiLanguage, r: &RunResults) -> Vec<Vec<String>> {
    evidence_page(r, 0..r.result().tests.len(), |e| words::evidence(lang, e))
}

/// Bilingual evidence rows for one page, aligned with the fold's test order.
pub fn test_page_evidence(r: &RunResults, range: std::ops::Range<usize>) -> Vec<Vec<[String; 2]>> {
    evidence_page(r, range, |e| {
        [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| words::evidence(lang, e))
    })
}

fn evidence_page<T>(
    r: &RunResults,
    range: std::ops::Range<usize>,
    mut format: impl FnMut(&RecordedVerdict) -> T,
) -> Vec<Vec<T>> {
    let tests = &r.result().tests;
    let start = range.start.min(tests.len());
    let page = &tests[start..range.end.min(tests.len()).max(start)];
    // A repeated step consumes successive verdict events, even across page boundaries.
    #[derive(Default)]
    struct Matches<'a> {
        skip: usize,
        needed: usize,
        found: VecDeque<&'a RecordedVerdict>,
    }
    let mut steps: HashMap<&StepRef, Matches<'_>> = HashMap::new();
    for line in page.iter().flat_map(|test| &test.lines) {
        steps.entry(&line.step).or_default().needed += 1;
    }
    if !steps.is_empty() {
        for line in tests[..start].iter().flat_map(|test| &test.lines) {
            if let Some(matches) = steps.get_mut(&line.step) {
                matches.skip += 1;
            }
        }
        for event in r.verdicts() {
            let step = event
                .judgement
                .unrun
                .as_ref()
                .map_or(&event.judgement.step, |u| &u.planned_step);
            if let Some(matches) = steps.get_mut(step) {
                if matches.skip > 0 {
                    matches.skip -= 1;
                } else if matches.found.len() < matches.needed {
                    matches.found.push_back(event);
                }
            }
        }
    }
    page.iter()
        .map(|test| {
            test.lines
                .iter()
                .filter_map(|line| steps.get_mut(&line.step)?.found.pop_front())
                .map(&mut format)
                .collect()
        })
        .collect()
}

pub(crate) fn read(
    lang: hbs_ui::UiLanguage,
    folder: Arc<Path>,
    r: &RunResults,
    generation: u64,
) -> Items {
    let refusal = r.refusal().map(|r| r.stage);
    let stage = words::stage(lang, r.header().target, refusal);
    let events = verdict_events(r);
    let mut builder = Builder {
        lang,
        stage: stage.clone(),
        record: r,
        events,
        rows: Vec::new(),
        items: Vec::new(),
    };
    let h = r.header();
    let source = words::source(lang, r.result().source);
    let mut header = Vec::new();
    for (key, value) in [
        (
            lang.label("Record", "기록"),
            format!("{} · {} UTC", h.run, h.started_utc),
        ),
        (lang.label("Kind", "종류"), stage.to_string()),
        (lang.label("Source", "원천"), source.to_owned()),
        (lang.label("Folder", "폴더"), folder.display().to_string()),
    ] {
        header.push(HeaderFact::new(key, value, Icon::Info));
    }
    header.extend(words::run_context(lang, h));
    if r.manual_intervention() {
        builder.items.push(Item::new(
            hbs_schema::language::StatusWord::ManualIntervention.label_with(lang.labels()),
            Icon::Warning,
        ));
    }
    for (number, source, action) in r.manual_events() {
        builder.items.push(Item::new(
            words::manual(lang, *number, *source, action),
            Icon::Info,
        ));
    }
    for role in &h.roles {
        header.push(HeaderFact::new(
            role.role.as_str().to_owned(),
            format!(
                "{} · {}",
                words::source(lang, role.source),
                role.driver
                    .as_deref()
                    .unwrap_or(lang.label("Unknown driver", "드라이버 알 수 없음"))
            ),
            Icon::Info,
        ));
        if role.source == hbs_schema::Source::Bench && role.verification.is_empty() {
            header.push(HeaderFact::new(
                role.role.as_str().to_owned(),
                lang.label("Unknown verification level", "검증 수준 알 수 없음"),
                Icon::Warning,
            ));
        }
        for c in &role.verification {
            header.push(HeaderFact::new(
                role.role.as_str().to_owned(),
                format!(
                    "{} · {}",
                    words::capability(&c.capability),
                    words::verification(lang, c.level)
                ),
                Icon::Info,
            ));
        }
    }
    if let Some(r) = r.refusal() {
        builder.items.push(
            Item::new(
                hbs_ui::ui_format!(lang, "{stage} · Refused", "{stage} · 거부"),
                Icon::Warning,
            )
            .kept(),
        );
        if let Some(reason) = &r.session {
            builder.items.push(
                Item::new(
                    hbs_ui::ui_format!(lang, "Bench run · {}", "벤치 실행 · {}", reason.detail),
                    Icon::Warning,
                )
                .kept(),
            );
        }
        for d in &r.diagnostics {
            builder.items.push(
                Item::new(
                    format!(
                        "{stage} · {} · {}:{}",
                        d.kind, d.position.line, d.position.column
                    ),
                    Icon::Error,
                )
                .kept(),
            );
        }
        // A refusal of preflight in ux 3's fixed words with its spelling (FX-DOC1 6e).
        for p in &r.preflight {
            let word = hbs_runs::preflight_refusal_text_in(crate::model_language(lang), &p.kind);
            builder
                .items
                .push(Item::new(format!("{stage} · {word} · {}", p.subject), Icon::Warning).kept());
        }
    }
    // A cause row goes to its line as a result row does (FR-GAP-7).
    let mut causes = Vec::new();
    for problem in r.problems() {
        let text = words::problem(lang, problem);
        let step = match problem {
            hbs_runs::RecordedProblem::NodeError { event, .. } => &event.step,
            hbs_runs::RecordedProblem::Refused { action, .. } => &action.step,
        };
        let mut item = Item::new(text.clone(), Icon::Error).kept();
        item.cause = Some(causes.len());
        item.failure = true;
        builder.items.push(item);
        causes.push(crate::CauseRowRecord {
            step: step.clone(),
            text: text.into(),
            file: file_name(r, &step.input),
            link: LinkState::Searching,
        });
    }
    // Each stop a person asked for and the engine accepted (judgment D-1): where it found the
    // run and when, on the record's clock.
    for stop in &r.result().stops {
        builder
            .items
            .push(Item::new(words::stop(lang, r, stop), Icon::Warning).kept());
    }
    // Each end of the run without a line of its own (record version 3, the `run_end` lines;
    // FX-END, FX-UI3), the first and any that came after it, as a stop's row: its word, where it
    // found the run and when. `hbs run`'s line 2e says the same (`hbs_cli.md` 7.7).
    for end in &r.result().ends {
        builder
            .items
            .push(Item::new(words::run_end(lang, r, end), Icon::Warning).kept());
    }
    let mut notices = Vec::new();
    if !r.result().complete {
        notices.push(Arc::from(
            lang.label("Incomplete record", RECORD_INCOMPLETE),
        ));
        builder.items.push(
            Item::new(
                lang.label("Incomplete record", RECORD_INCOMPLETE),
                Icon::Warning,
            )
            .kept(),
        );
    }
    // The line the writer was writing when it stopped (judgment D-11): the results above are
    // of the whole lines before it, and this line itself is shown as received.
    if let Some(torn) = r.torn_line() {
        let text = words::torn_line(lang, torn);
        notices.push(Arc::from(text.as_str()));
        builder.items.push(Item::new(text, Icon::Warning).kept());
    }
    if let Some(arm) = &r.result().arm_refusal {
        let reason = arm
            .reason
            .as_ref()
            .map(|d| words::detail(lang, d))
            .unwrap_or_else(|| {
                hbs_schema::language::StatusWord::Unknown
                    .label_with(lang.labels())
                    .into()
            });
        builder.items.push(
            Item::new(
                hbs_ui::ui_format!(
                    lang,
                    "Arming refused · {reason} · Record · {} · {}",
                    "무장 거부 · {reason} · 기록 · {} · {}",
                    words::nanos_text(arm.at.0),
                    words::clock(lang, arm.clock)
                ),
                Icon::Warning,
            )
            .kept(),
        );
    }
    // The `let` lines (FX-UI2e) go under the test they stand in, or after their file's teardown
    // when they stand in its setup or teardown; any left (none in a record the fold takes) come
    // last. None is dropped.
    let mut lets = HashMap::<(&Digest, Option<u32>), Vec<&RecordedLet>>::new();
    for line in r.lets() {
        lets.entry((&line.event.step.input, test_of(&line.event.step)))
            .or_default()
            .push(line);
    }
    let add_lets = |builder: &mut Builder<'_>, lines: Option<Vec<&RecordedLet>>| {
        for line in lines.into_iter().flatten() {
            let mut item = Item::new(words::binding(lang, line), Icon::Info);
            // A computed value's inputs, one line each (CALC-G).
            item.inputs =
                words::inputs(lang, line.event.origin, line.event.computed_from.as_deref());
            let step = &line.event.step;
            item.detail = Some(
                words::line_place(lang, file_name(r, &step.input).as_deref(), step.line).into(),
            );
            builder.items.push(item);
        }
    };
    // Use the recorded test-file order so the next file's setup cannot precede the
    // previous file's tests and teardown. Older records may omit header inputs.
    let folded = r.result();
    let mut files = HashMap::new();
    let mut tests = HashMap::<_, Vec<_>>::new();
    let mut unrun_tests = HashMap::<_, Vec<_>>::new();
    let mut unrun = Vec::new();
    for file in &folded.files {
        files.insert(&file.input, file);
    }
    for test in &folded.tests {
        tests.entry(&test.step.input).or_default().push(test);
    }
    for test in &folded.not_run {
        unrun_tests.entry(&test.step.input).or_default().push(test);
    }
    // A run suite (record version 5, ADR 0058; `hbs_view_results.md` "P2-C"): its scope's setup
    // first, each entry a group of its file's rows, its scope's teardown last.
    let entries = r.suite_entries();
    let suite_name = r.suite().map(|suite| suite.name.as_str().to_owned());
    let suite_scope = folded.suite_scope.as_ref();
    let mut grouped: Vec<&Digest> = Vec::new();
    if let Some(setup) = suite_scope.and_then(|scope| scope.setup.as_deref()) {
        builder.scope(setup, &mut Vec::new(), true);
    }
    for input in h
        .inputs
        .iter()
        .filter(|i| i.kind == hbs_record::InputKind::Test)
        .map(|i| &i.input)
        .chain(folded.tests.iter().map(|test| &test.step.input))
        .chain(folded.not_run.iter().map(|test| &test.step.input))
        .chain(folded.files.iter().map(|file| &file.input))
    {
        let file = files.remove(input);
        // An entry of a suite: the row of its file, the rows of the entry below it.
        let first = entries.contains(&input) && !grouped.contains(&input);
        if first {
            grouped.push(input);
        }
        let group = first.then(|| {
            let at = builder.items.len();
            let shown = h
                .inputs
                .iter()
                .find(|i| i.kind == hbs_record::InputKind::Test && &i.input == input)
                .map_or_else(|| input.as_str().to_owned(), |i| i.path.clone());
            let mut item = Item::new(shown, Icon::File);
            item.detail = Some(lang.label("Entry", "항목").into());
            builder.items.push(item);
            at
        });
        if let Some(setup) = file.and_then(|file| file.setup.as_deref()) {
            builder.scope(setup, &mut Vec::new(), true);
        }
        for test in tests.remove(input).into_iter().flatten() {
            // A test an end cut is 중단 with that end as its reason: a person's stop by its kind
            // (judgment D-1), an end without a line of its own by its word (FX-END, FX-UI3).
            let parent = builder.items.len();
            // An end that aborted it, or its suite's failed setup (오류(묶음 준비 실패)).
            let reason =
                hbs_runs::test_verdict_reason_in(crate::model_language(lang), test).map(|words| {
                    let model = crate::model_language(lang);
                    let meaning =
                        (test.suite_setup_failed && test.verdict == Verdict::Error).then(|| {
                            (
                                hbs_schema::language::StatusWord::SuiteSetupFailed.text(model),
                                hbs_runs::suite_setup_failed_meaning_in(model),
                            )
                        });
                    (words, meaning)
                });
            builder.add(
                &test.step,
                test.title.clone(),
                test.verdict,
                &[],
                None,
                RowWords {
                    reason,
                    source: None,
                },
            );
            // The test's row says that a slot of it overran, beside its verdict, which stays as
            // it is (ADR 0067 decision 4, package SLOT-G); the rows below say each overrun.
            if !test.slot_overruns.is_empty() {
                let warning =
                    hbs_schema::language::StatusWord::SlotTimeOverrun.label_with(lang.labels());
                let row = &mut builder.items[parent];
                row.label = format!("{} · {warning}", row.label).into();
            }
            let mut rounds = HashMap::new();
            for scope in &test.scopes {
                builder.scope(scope, &mut Vec::new(), false);
                collect_iterations(scope, &mut Vec::new(), &mut rounds);
            }
            for l in &test.lines {
                builder.line(l, rounds.get(&l.step).map(AsRef::as_ref).unwrap_or(&[]));
            }
            add_lets(
                &mut builder,
                lets.remove(&(&test.step.input, test_of(&test.step))),
            );
            for (flag, word) in [
                (
                    test.setup_failed,
                    hbs_schema::language::StatusWord::SetupFailed.label_with(lang.labels()),
                ),
                (
                    test.cleanup_failed,
                    hbs_schema::language::StatusWord::TeardownFailed.label_with(lang.labels()),
                ),
                (
                    test.engine_released,
                    hbs_schema::language::StatusWord::ReleasedByEngine.label_with(lang.labels()),
                ),
                (
                    test.file_setup_failed,
                    hbs_schema::language::StatusWord::FileSetupFailed.label_with(lang.labels()),
                ),
            ] {
                if flag {
                    builder
                        .items
                        .push(Item::new(format!("{} · {word}", test.title), Icon::Warning));
                }
            }
            // Each slot of the test that did not keep its time (record version 6, ADR 0067): a
            // warning row under the test, its verdict as it is (package SLOT-G).
            builder.overruns(&test.title, &test.slot_overruns);
            for item in &mut builder.items[parent + 1..] {
                item.parent.get_or_insert(parent);
            }
            // The suite stopped after this test (ADR 0058): the stop's row follows it.
            if let Some(stop) = folded.suite_stop.as_ref().filter(|s| s.step == test.step) {
                builder
                    .items
                    .push(Item::new(words::suite_stop(lang, r, stop), Icon::Warning).kept());
            }
        }
        // The file's selected tests a stop left unrun, after the ones that ran (judgment D-1):
        // 미평가 with the reason, never dropped.
        for test in unrun_tests.remove(input).into_iter().flatten() {
            let word = hbs_runs::not_run_verdict_in(crate::model_language(lang), test.reason);
            let mut item = Item::new(
                format!("{} · {word} · {}", builder.stage, test.title),
                Icon::Info,
            );
            // A test a suite's stop left unrun says what `묶음 중단` means (package UXR-RUN2);
            // another end of the run has no meaning in the glossary.
            if hbs_runs::left_by_suite_stop(test) {
                let model = crate::model_language(lang);
                item.meaning = Some(
                    format!(
                        "{}: {}",
                        hbs_schema::language::StatusWord::SuiteStopped.text(model),
                        hbs_runs::suite_stopped_meaning_in(model)
                    )
                    .into(),
                );
            }
            item.unrun = Some(unrun.len());
            builder.items.push(item);
            unrun.push(crate::UnrunRowRecord {
                step: test.step.clone(),
                title: test.title.as_str().into(),
                reason: test.reason,
                word: word.into(),
                file: file_name(r, &test.step.input),
                link: LinkState::Searching,
            });
        }
        if let Some(f) = file {
            if let Some(end) = &f.teardown {
                builder.scope(end, &mut Vec::new(), true);
            }
            add_lets(&mut builder, lets.remove(&(input, None)));
            for (flag, word) in [
                (
                    f.setup_failed,
                    hbs_schema::language::StatusWord::FileSetupFailed.label_with(lang.labels()),
                ),
                (
                    f.cleanup_failed,
                    hbs_schema::language::StatusWord::TeardownFailed.label_with(lang.labels()),
                ),
                (
                    f.engine_released,
                    hbs_schema::language::StatusWord::ReleasedByEngine.label_with(lang.labels()),
                ),
            ] {
                if flag {
                    builder.items.push(Item::new(
                        format!("{} · {word}", f.input.as_str()),
                        Icon::Warning,
                    ));
                }
            }
            // A slot of a step of the file's setup or teardown that overran (record version 6,
            // round 3 of SLOT-N2): the file's warning, as its other flags.
            let name = file_name(r, &f.input)
                .map_or_else(|| f.input.as_str().to_owned(), |n| n.to_string());
            builder.overruns(&name, &f.slot_overruns);
        }
        if let Some(group) = group {
            for item in &mut builder.items[group + 1..] {
                item.parent.get_or_insert(group);
            }
        }
    }
    if let Some(scope) = suite_scope {
        if let Some(end) = &scope.teardown {
            builder.scope(end, &mut Vec::new(), true);
        }
        let name = suite_name.unwrap_or_default();
        for (flag, word) in [
            (
                scope.setup_failed,
                hbs_schema::language::StatusWord::SuiteSetupFailed.label_with(lang.labels()),
            ),
            (
                scope.cleanup_failed,
                hbs_schema::language::StatusWord::TeardownFailed.label_with(lang.labels()),
            ),
            (
                scope.engine_released,
                hbs_schema::language::StatusWord::ReleasedByEngine.label_with(lang.labels()),
            ),
        ] {
            if flag {
                builder
                    .items
                    .push(Item::new(format!("{name} · {word}"), Icon::Warning).kept());
            }
        }
    }
    let mut left: Vec<&RecordedLet> = lets.into_values().flatten().collect();
    left.sort_by_key(|line| line.number);
    add_lets(&mut builder, Some(left));
    let mut channels = Vec::new();
    for state in r.end_states() {
        let c = &state.channel;
        let mut text = hbs_ui::ui_format!(
            lang,
            "{} · {} · {} · {} · event {}",
            "{} · {} · {} · {} · 사건 {}",
            c.role.as_str(),
            c.channel,
            words::end(lang, c.state),
            words::source(lang, state.source),
            state.number
        );
        if let Some(d) = &c.reason {
            text.push_str(&format!(" · {}", words::detail(lang, d)));
        }
        builder.items.push(Item::new(text, Icon::Info));
        channels.push(ChannelRecord {
            number: state.number,
            source: state.source,
            role: c.role.as_str().into(),
            channel: c.channel.as_str().into(),
            state: c.state,
            reason: c.reason.clone(),
        });
    }
    for a in r.attachments() {
        let d = &a.declaration;
        let mut label = hbs_ui::ui_format!(
            lang,
            "{} · {} · {} · {} · event {} · {} · item {}",
            "{} · {} · {} · {} · 사건 {} · {} · 항목 {}",
            d.op.as_str(),
            d.handle.as_str(),
            d.outcome.as_str(),
            words::source(lang, a.source),
            a.record_line,
            a.path
                .as_deref()
                .unwrap_or(lang.label("Path unknown", "경로 알 수 없음")),
            d.items
                .map(|n| n.to_string())
                .as_deref()
                .unwrap_or(hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()))
        );
        if let Some(detail) = &d.detail {
            label.push_str(&format!(" · {}", words::detail(lang, detail)));
        }
        builder.items.push(Item::new(label, Icon::File));
        if !a.issues.is_empty() {
            if !notices.iter().any(|s: &Arc<str>| {
                &**s == lang.label("Attachment does not match the record", ATTACHMENT_MISMATCH)
            }) {
                notices.push(Arc::from(
                    lang.label("Attachment does not match the record", ATTACHMENT_MISMATCH),
                ));
            }
            for issue in a.issues.iter() {
                let mismatch =
                    lang.label("Attachment does not match the record", ATTACHMENT_MISMATCH);
                let text = format!(
                    "{mismatch} · {}",
                    issue.text(lang.select(
                        hbs_schema::language::Language::English,
                        hbs_schema::language::Language::Korean
                    ))
                );
                notices.push(Arc::from(text.as_str()));
                builder.items.push(Item::new(text, Icon::Warning));
            }
        }
        for line in a.lines.iter() {
            let (label, icon) = match &line.event {
                Ok(event) => (
                    hbs_ui::ui_format!(
                        lang,
                        "Event {} · {} · {}",
                        "사건 {} · {} · {}",
                        event.n,
                        words::source(lang, event.source),
                        raw_text(&line.raw)
                    ),
                    Icon::Info,
                ),
                Err(error) if !line.raw.ends_with(b"\n") => (
                    error
                        .text(lang.select(
                            hbs_schema::language::Language::English,
                            hbs_schema::language::Language::Korean,
                        ))
                        .to_owned(),
                    Icon::Warning,
                ),
                Err(error) => (
                    format!(
                        "{} · {}",
                        error.text(lang.select(
                            hbs_schema::language::Language::English,
                            hbs_schema::language::Language::Korean
                        )),
                        raw_text(&line.raw)
                    ),
                    Icon::Warning,
                ),
            };
            if line.event.is_err() || !a.issues.is_empty() {
                notices.push(Arc::from(label.as_str()));
            }
            builder.items.push(Item::new(label, icon));
        }
    }
    let shown = ShownRecord {
        source: Some(source),
        stage,
        folder,
        rows: builder.rows.into(),
        causes: causes.into(),
        unrun: unrun.into(),
        channels: channels.into(),
        refusal,
        notices: notices.into(),
    };
    for index in 0..builder.items.len() {
        if let Some(parent) = builder.items[index].parent {
            builder.items[index].depth = builder.items[parent].depth + 1;
        }
    }
    for index in (0..builder.items.len()).rev() {
        if let Some(parent) = builder.items[index].parent {
            let end = builder.items[index].end.max(index + 1);
            builder.items[parent].end = builder.items[parent].end.max(end);
            builder.items[parent].kept |= builder.items[index].kept;
        }
    }
    let marked = |wanted: fn(&Item) -> bool| -> Arc<[usize]> {
        builder
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| wanted(item))
            .map(|(index, _)| index)
            .collect()
    };
    let failures = marked(|item| item.failure);
    let kept = marked(|item| item.kept);
    Items {
        language: lang,
        items: builder.items.into(),
        shown: Some(Arc::new(shown)),
        generation,
        failures,
        kept,
        header: header.into(),
        ..Items::default()
    }
}

fn raw_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" "),
    }
}
pub(crate) fn compare(
    mut items: Items,
    record: &RunResults,
    documents: &[Arc<DocumentSnapshot>],
    aliases: &HashMap<Arc<Path>, DocumentId>,
    pending: Option<RowRef>,
) -> Items {
    let lang = items.language;
    let Some(shown) = &mut items.shown else {
        return items;
    };
    let mut files = HashMap::new();
    let mut link = |step: &StepRef, waiting: bool| {
        let (absent, links) = files.entry(step.input.clone()).or_insert_with(|| {
            // A header path from the project root is that file of the record's project
            // (FX-MRG2); one that names no file here links to no open document.
            let Some(path) = record.input_path(&step.input) else {
                return (
                    LinkState::Unavailable(
                        lang.label(
                            "Recorded input path is undetermined",
                            "기록의 입력 경로를 정할 수 없음",
                        )
                        .into(),
                    ),
                    None,
                );
            };
            let Some(doc) = documents.iter().find(|d| {
                d.path.as_ref() == path.as_ref() || aliases.get(path.as_ref()) == Some(&d.id)
            }) else {
                return (LinkState::NotOpen, None);
            };
            match record.input_text(&step.input) {
                Err(e) => (
                    LinkState::Unavailable(e.message_in(crate::model_language(lang)).into()),
                    None,
                ),
                Ok(None) => (
                    LinkState::Unavailable(
                        lang.label("Executed bytes unavailable", "실행한 바이트 없음")
                            .into(),
                    ),
                    None,
                ),
                Ok(Some(old)) => match compare_lines(&old, &doc.text) {
                    Ok(links) => (LinkState::Searching, Some(links)),
                    Err(e) => (LinkState::Limit(e), None),
                },
            }
        });
        match links {
            Some(v) => match usize::try_from(step.line)
                .ok()
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| v.get(i))
            {
                Some(LineLink::Same(id)) => LinkState::Same(*id),
                Some(LineLink::Moved(id)) => LinkState::Moved(*id),
                Some(LineLink::Gone) => LinkState::Gone,
                None => LinkState::Unavailable(
                    lang.label(
                        "The recorded line is absent from the executed bytes",
                        "기록의 줄이 실행한 바이트에 없음",
                    )
                    .into(),
                ),
            },
            None if waiting && *absent == LinkState::NotOpen => LinkState::Searching,
            None => absent.clone(),
        }
    };
    let shown = Arc::make_mut(shown);
    for (index, row) in Arc::make_mut(&mut shown.rows).iter_mut().enumerate() {
        row.link = link(&row.step, pending == Some(RowRef::Result(index)));
    }
    for (index, cause) in Arc::make_mut(&mut shown.causes).iter_mut().enumerate() {
        cause.link = link(&cause.step, pending == Some(RowRef::Cause(index)));
    }
    for (index, row) in Arc::make_mut(&mut shown.unrun).iter_mut().enumerate() {
        row.link = link(&row.step, pending == Some(RowRef::Unrun(index)));
    }
    items
}

#[cfg(test)]
#[path = "../tests/results/presentation.rs"]
mod presentation;
