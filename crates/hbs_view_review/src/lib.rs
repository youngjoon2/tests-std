//! Each row is one selectable semantic fragment of the worker's review.
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, Render, Window,
    actions, div, prelude::*,
};
use hbs_assist::{
    Assist, AssistEvent, AttachmentId, DiffSide, NewFileRow, ReviewSnapshot, RowChanges,
};
use hbs_ui::list::{ListSelection, VirtualList};
use hbs_ui::scrollbar::{ScrollAxis, Scrollbar};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// The line comparisons of a review's rows, made off the render for the review `basis`
/// (FR-UXB-17, FR-ALL-24).
#[derive(Default)]
struct Changes {
    basis: Option<Arc<ReviewSnapshot>>,
    rows: Arc<[Option<RowChanges>]>,
    /// For each row, the index of its widest changed line ([`widest_line`]): the line the
    /// detail's list measures for the width it scrolls across (BB3-UI F1).
    widest: Arc<[usize]>,
}
impl Changes {
    /// The comparison of `row` when it was made for `current`.
    fn row(&self, current: &Arc<ReviewSnapshot>, row: usize) -> Option<RowChanges> {
        self.basis
            .as_ref()
            .filter(|b| Arc::ptr_eq(b, current))
            .and_then(|_| self.rows.get(row).cloned().flatten())
    }
    fn widest(&self, row: usize) -> usize {
        self.widest.get(row).copied().unwrap_or(0)
    }
}

/// The columns `text` takes in the code font: two for a wide character (Hangul, CJK, full-width
/// forms), one for any other. The code font gives a wide character twice the advance of a narrow
/// one, so the line of the most columns is the widest.
fn columns(text: &str) -> usize {
    text.chars()
        .map(|c| {
            let c = u32::from(c);
            let wide = matches!(c,
                0x1100..=0x115F
                    | 0x2E80..=0x303E
                    | 0x3041..=0x33FF
                    | 0x3400..=0x4DBF
                    | 0x4E00..=0x9FFF
                    | 0xA000..=0xA4CF
                    | 0xAC00..=0xD7A3
                    | 0xF900..=0xFAFF
                    | 0xFE30..=0xFE4F
                    | 0xFF00..=0xFF60
                    | 0xFFE0..=0xFFE6
                    | 0x1F300..=0x1F64F
                    | 0x1F900..=0x1F9FF
                    | 0x20000..=0x3FFFD);
            if wide { 2 } else { 1 }
        })
        .sum()
}

/// The index of the line of `lines` that takes the most columns as drawn ([`diff_text`]); 0 for
/// no line. Made with the comparison, off the render.
fn widest_line(lines: &[hbs_assist::DiffLine]) -> usize {
    lines
        .iter()
        .enumerate()
        .max_by_key(|(index, line)| (columns(&diff_text(line)), std::cmp::Reverse(*index)))
        .map_or(0, |(index, _)| index)
}

/// The scroll place of the changed lines of the fragment `row` and its two bars (BB3-UI F1): a
/// list taller than the detail scrolls down, and a line wider than it across, each with the
/// kit's bar. Made again when another fragment is shown, so that it shows its first line.
struct LineScroll {
    row: usize,
    handle: gpui::UniformListScrollHandle,
    bars: [Scrollbar; 2],
}
impl LineScroll {
    fn new(row: usize) -> Self {
        let handle = gpui::UniformListScrollHandle::new();
        Self {
            row,
            bars: [
                Scrollbar::new(ScrollAxis::Vertical, handle.clone()),
                Scrollbar::new(ScrollAxis::Horizontal, handle.clone()),
            ],
            handle,
        }
    }
}
/// The fragment heading carries one warning. Hovering it discloses each distinct raw finding.
fn note_badge(
    notes: Arc<[(hbs_assist::Caption, [gpui::SharedString; 2])]>,
    appearance: Entity<UiAppearance>,
    label: impl FnOnce(&'static str) -> gpui::AnyElement,
    style: hbs_ui::UiStyle,
) -> Option<gpui::AnyElement> {
    let (caption, _) = notes.first()?;
    let lang = style.language;
    Some(
        div()
            .id("fragment-note")
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .text_size(gpui::px(style.metrics.secondary_size()))
            .child(hbs_ui::icons::Icon::Warning.draw(
                style.theme,
                hbs_ui::theme::Token::Warning,
                style.metrics,
            ))
            .child(label(lang.label(caption.english, caption.korean)))
            .tooltip(move |_, cx| {
                let mut details = Vec::new();
                for (caption, raw) in notes.iter() {
                    let line = format!(
                        "{} · {}",
                        lang.label(caption.english, caption.korean),
                        lang.select(&raw[0], &raw[1])
                    );
                    if !details.contains(&line) {
                        details.push(line);
                    }
                }
                cx.new(|cx| hbs_ui::Tooltip::new(details.join("\n"), appearance.clone(), cx))
                    .into()
            })
            .into_any_element(),
    )
}
/// `a–b`, or `a` for one line.
fn span((first, last): (u32, u32)) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first}–{last}")
    }
}
/// Where a fragment is in its file (FR-ALL-24): the lines it replaces and those it proposes,
/// so two fragments of one file are told apart in the list.
pub fn place_text(lang: hbs_ui::UiLanguage, changes: &RowChanges) -> String {
    match (changes.before, changes.after) {
        (Some(b), Some(a)) if a == b => {
            let lines = span(a);
            if a.0 == a.1 {
                hbs_ui::ui_format!(lang, "line {lines}", "{lines}줄")
            } else {
                hbs_ui::ui_format!(lang, "lines {lines}", "{lines}줄")
            }
        }
        (Some(b), Some(a)) => {
            hbs_ui::ui_format!(lang, "lines {} → {}", "{}줄 → {}줄", span(b), span(a))
        }
        (None, Some(a)) => {
            hbs_ui::ui_format!(lang, "lines {} added", "{}줄 추가", span(a))
        }
        (Some(b), None) => {
            hbs_ui::ui_format!(lang, "lines {} removed", "{}줄 삭제", span(b))
        }
        (None, None) => lang.label("No changed line", "바뀐 줄 없음").into(),
    }
}
/// The row of a new file an AI operation proposes (contract 59, 4.4 (b)): `새 파일 {경로}` /
/// `New file {path}`.
pub fn new_file_text(lang: hbs_ui::UiLanguage, file: &NewFileRow) -> String {
    hbs_ui::ui_format!(lang, "New file {}", "새 파일 {}", file.target)
}
/// Where a new file comes from: `AI 조작 카드 {n} · 가져오기 {원본 경로}` /
/// `AI operation card {n} · import {source path}`.
pub fn new_file_source_text(lang: hbs_ui::UiLanguage, file: &NewFileRow) -> String {
    hbs_ui::ui_format!(
        lang,
        "AI operation card {} · import {}",
        "AI 조작 카드 {} · 가져오기 {}",
        file.card,
        file.source
    )
}
/// The freshness word `낡음` / `Stale` (`ux.md` 3) in `lang`.
fn stale_word(lang: hbs_ui::UiLanguage) -> &'static str {
    let phrase = hbs_assist::StatusWord::Stale.phrase();
    lang.label(phrase.english, phrase.korean)
}
/// `낡음` with its icon, in the kit's style of a stale derived view (`DERIVED_STYLES`: `Refresh`):
/// a new file's row whose analysis read other inputs than the current ones (package AIC-STALE).
/// `words` is the painted word; the line carries the kit's status selector,
/// `status:<icon file>:<words>`, for windowless tests.
fn stale_line(style: hbs_ui::UiStyle, words: impl IntoElement) -> gpui::Div {
    let ((icon, _), word) = (hbs_ui::DERIVED_STYLES.2, stale_word(style.language));
    div()
        .debug_selector(move || format!("status:{}:{word}", icon.file_name()))
        .flex()
        .items_center()
        .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
        .child(icon.draw(style.theme, hbs_ui::theme::Token::Warning, style.metrics))
        .child(words)
}
/// Why [수락] is off for the entry `selected` of `review`: a stale row's document changed, a
/// stale new file's analysis is stale (package AIC-STALE), any other entry cannot be accepted,
/// and without a chosen entry there is nothing to accept.
fn accept_refusal(
    lang: hbs_ui::UiLanguage,
    review: &ReviewSnapshot,
    selected: Option<usize>,
) -> &'static str {
    let row = selected.and_then(|i| review.rows.get(i));
    let file = selected
        .and_then(|i| i.checked_sub(review.rows.len()))
        .and_then(|j| review.new_files.get(j));
    if row.is_some_and(|r| r.stale) {
        lang.label("the document changed", "원문이 바뀜")
    } else if file.is_some_and(|f| f.stale) {
        lang.label("stale analysis", "분석이 낡음")
    } else if row.is_some() || file.is_some() {
        lang.label("this fragment cannot be accepted", "수락할 수 없는 조각")
    } else {
        lang.label("choose a review fragment", "검토 조각을 고르세요")
    }
}
/// Whether the entry `index` of the review (its rows, then its new files) may be accepted, and
/// whether it needs the person's own confirmation first.
fn acceptance(review: &ReviewSnapshot, index: usize) -> Option<(bool, bool)> {
    match review.rows.get(index) {
        Some(row) => Some((row.selectable, row.individual)),
        None => review
            .new_files
            .get(index - review.rows.len())
            .map(|f| (f.selectable, f.individual)),
    }
}

/// One line of the comparison as drawn: `-` for a line the fragment removes, `+` for one it
/// adds, its line number, then its text. The sign, not the colour, tells them apart.
pub fn diff_text(line: &hbs_assist::DiffLine) -> String {
    let mark = match line.side {
        DiffSide::Removed => '-',
        DiffSide::Added => '+',
    };
    format!("{mark} {}  {}", line.line, line.text)
}

/// The changed lines of the selected fragment (`row`): a list of one-line rows of a bounded
/// height that makes only the rows in view (BB-X-6, `AGENTS.md` 11), so a render of a fragment
/// of many lines makes the text and the element of those few. Its scroll place is the row's: a
/// fragment chosen next shows its first line. The texts are those the whole list showed.
///
/// Each line is the mock's `.diffl` (package FU3-UI): the text in the body colour on the
/// line's background (`deleted.background`, `created.background`), the band across the whole
/// width of the detail and the text 12 DIP in.
///
/// The lines do not wrap. A list taller than the detail scrolls down and a line wider than it
/// across, each with the kit's bar in the place the list fills (BB3-UI F1, `ux.md` 4): the list
/// is as wide as its widest line (`widest`, by [`widest_line`]).
fn diff_lines(
    scroll: &LineScroll,
    lines: Arc<[hbs_assist::DiffLine]>,
    widest: usize,
    painted: hbs_ui::TextFrame,
    style: hbs_ui::UiStyle,
) -> gpui::Div {
    let list = gpui::uniform_list(
        ("review-detail-lines", scroll.row),
        lines.len(),
        move |range, _, _| {
            range
                .filter_map(|index| lines.get(index))
                .map(|line| {
                    let token = match line.side {
                        DiffSide::Removed => hbs_ui::theme::Token::DeletedBackground,
                        DiffSide::Added => hbs_ui::theme::Token::CreatedBackground,
                    };
                    div()
                        .w_full()
                        .px(style.metrics.start_line())
                        .bg(style.theme.color(token))
                        .font_family(hbs_ui::metrics::CODE_FONT_FAMILY)
                        .text_size(gpui::px(style.metrics.content_font_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::Text))
                        .whitespace_nowrap()
                        .child(painted.label(diff_text(line)))
                })
                .collect::<Vec<_>>()
        },
    )
    .with_horizontal_sizing_behavior(gpui::ListHorizontalSizingBehavior::Unconstrained)
    .with_width_from_item(Some(widest))
    .track_scroll(&scroll.handle)
    .size_full()
    .debug_selector(|| "review-detail-lines".into());
    div()
        .relative()
        .flex_1()
        .min_h(gpui::px(style.metrics.row_height()))
        .w_full()
        .child(list)
        .children(scroll.bars.iter().map(|bar| bar.element(style)))
}

/// The first mark of a fragment's row in the list (`hbs_view_review.md` 「목록 줄」): the
/// first note's words, its icon (`Refresh` for the freshness word `낡음`, `Warning` for any
/// other mark) and how many other marks it has (`외 {n}` / `and {n} more`): marks of one kind
/// count once. `None` for a row without a mark.
pub fn first_mark(
    lang: hbs_ui::UiLanguage,
    notes: &[(hbs_assist::Caption, [gpui::SharedString; 2])],
) -> Option<(String, hbs_ui::icons::Icon)> {
    let (first, _) = notes.first()?;
    let mut kinds: Vec<hbs_assist::Caption> = Vec::new();
    for (caption, _) in notes {
        if !kinds.contains(caption) {
            kinds.push(*caption);
        }
    }
    let mut words = lang.label(first.english, first.korean).to_owned();
    let more = kinds.len() - 1;
    if more > 0 {
        words.push(' ');
        words.push_str(&hbs_ui::ui_format!(lang, "and {more} more", "외 {more}"));
    }
    let icon = if *first == hbs_assist::StatusWord::Stale.phrase() {
        hbs_ui::DERIVED_STYLES.2.0
    } else {
        hbs_ui::icons::Icon::Warning
    };
    Some((words, icon))
}
/// Why [원문 줄로 가기] of the entry `selected` cannot go (`hbs_view_review.md` 「원문 줄로
/// 가기」): no entry chosen, a new file's proposal (it has no source), a row of a file that was
/// not compared (no fragment to go to). `None` when it goes.
pub fn source_refusal(
    review: &ReviewSnapshot,
    selected: Option<usize>,
) -> Option<hbs_ui::UiPhrase> {
    let Some(index) = selected.filter(|&i| i < review.entries()) else {
        return Some(CHOOSE_FRAGMENT);
    };
    if index >= review.rows.len() {
        return Some(hbs_ui::UiPhrase::new(
            "a new file's proposal has no source",
            "새 파일의 제안에는 원문이 없음",
        ));
    }
    review
        .source_line(index)
        .is_none()
        .then_some(hbs_ui::UiPhrase::new(
            "the file was not compared",
            "비교하지 못한 파일",
        ))
}
/// `검토 조각을 고르세요` / `choose a review fragment`.
const CHOOSE_FRAGMENT: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("choose a review fragment", "검토 조각을 고르세요");
/// The words of [원문 줄로 가기] and of its palette command (`검토: 원문 줄로 가기`).
pub const GO_TO_SOURCE: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Go to source line", "원문 줄로 가기");
/// The question of [모두 거절] (`hbs_view_review.md` 「모두 거절의 물음」) for `fragments` rows and
/// `new_files` new files, `[English, Korean]`: a count of 0 is left out, and English is singular
/// at 1.
pub fn reject_all_question(fragments: usize, new_files: usize) -> [gpui::SharedString; 2] {
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
        let rows = hbs_ui::english_noun(fragments, "fragment", "fragments");
        let files = hbs_ui::english_noun(new_files, "new file", "new files");
        let verb = if fragments + new_files == 1 {
            "is"
        } else {
            "are"
        };
        let (n, m) = (fragments, new_files);
        match (n > 0, m > 0) {
            (true, true) => hbs_ui::ui_format!(
                lang,
                "{n} {rows} and {m} {files} {verb} discarded. This cannot be undone.",
                "조각 {n}개와 새 파일 {m}개를 버린다. 되돌릴 수 없다."
            ),
            (false, true) => hbs_ui::ui_format!(
                lang,
                "{m} {files} {verb} discarded. This cannot be undone.",
                "새 파일 {m}개를 버린다. 되돌릴 수 없다."
            ),
            _ => hbs_ui::ui_format!(
                lang,
                "{n} {rows} {verb} discarded. This cannot be undone.",
                "조각 {n}개를 버린다. 되돌릴 수 없다."
            ),
        }
        .into()
    })
}

pub const CONTEXT: &str = "HbsReview";
actions!(
    hbs_review,
    [
        AcceptCurrent,
        RejectCurrent,
        AcceptAll,
        RejectAll,
        CancelConfirmation
    ]
);
/// The review's actions and their default keys in [`CONTEXT`] (contract change KEY-C,
/// `hbs_view_review.md` KEY-C; `hbs_keymap.md` 12.1, 12.3) as `(id, keys, key policy, fixed,
/// title in both languages)`. The policy is the spelling of `hbs_keymap`: the four answers are
/// `free` (an acceptance changes only project files, and the lines that power a channel go
/// through the run's own confirmation), the confirmation's cancel is `no-key` and its `escape`
/// is a fixed binding (a confirmation's Escape, J126 1 and 2). The assembly declares them to the
/// catalog and registers the effective table.
pub const REVIEW_KEYS: [(&str, &str, &str, bool, hbs_ui::UiPhrase); 5] = [
    (
        "review.accept_current",
        "alt-y",
        "free",
        false,
        hbs_ui::UiPhrase::new("Review: Accept this change", "검토: 이 변경 수락"),
    ),
    (
        "review.reject_current",
        "ctrl-alt-z",
        "free",
        false,
        hbs_ui::UiPhrase::new("Review: Reject this change", "검토: 이 변경 거절"),
    ),
    (
        "review.accept_all",
        "shift-alt-y",
        "free",
        false,
        hbs_ui::UiPhrase::new("Review: Accept all", "검토: 모두 수락"),
    ),
    // The question of the discard comes first (contract change UXR-C4): its policy is
    // `confirmation-follows`.
    (
        "review.reject_all",
        "shift-alt-z",
        "confirmation-follows",
        false,
        hbs_ui::UiPhrase::new("Review: Reject all", "검토: 모두 거절"),
    ),
    (
        "review.cancel_confirmation",
        "escape",
        "no-key",
        true,
        hbs_ui::UiPhrase::new("Review: Cancel the confirmation", "검토: 확인 취소"),
    ),
];
/// The gpui binding of the review's action `id` for `keys` where the gpui context `predicate`
/// is active; `None` for an id that is not the review's, or keys or a predicate gpui does not
/// read.
pub fn key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let action: Box<dyn gpui::Action> = match id {
        "review.accept_current" => Box::new(AcceptCurrent),
        "review.reject_current" => Box::new(RejectCurrent),
        "review.accept_all" => Box::new(AcceptAll),
        "review.reject_all" => Box::new(RejectAll),
        "review.cancel_confirmation" => Box::new(CancelConfirmation),
        _ => return None,
    };
    let context = gpui::KeyBindingContextPredicate::parse(predicate).ok()?;
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}
#[derive(Clone, Debug)]
pub enum ReviewAction {
    Accept {
        basis: Arc<ReviewSnapshot>,
        row: usize,
        confirmed: bool,
    },
    AcceptAll {
        basis: Arc<ReviewSnapshot>,
    },
    /// The person confirmed the question of [모두 거절] and the counts it named are still the
    /// review's: the assembly discards every proposal of `basis` (`Assist::reject_review`).
    RejectAll {
        basis: Arc<ReviewSnapshot>,
    },
    /// [원문 줄로 가기]: the document of the attachment `file` at its 1-based line `line`, as a
    /// jump (`ux.md` 4.9). The review stays open.
    GoToSource {
        file: AttachmentId,
        line: u32,
    },
    /// A notice of the panel, in both languages: the question of [모두 거절] was answered after
    /// the review changed, and nothing was discarded.
    Notice(hbs_ui::UiPhrase),
}
/// The panel asks its host to show the question of [모두 거절] (`hbs_view_review.md` 「모두
/// 거절의 물음」); the host gives the answer back with [`ReviewPanel::answer_reject_all`]
/// (`choice` is the index in the spec's choices: 0 cancel, 1 reject all).
#[derive(Clone, Debug)]
pub struct ReviewPrompt {
    pub id: gpui::SharedString,
    pub spec: hbs_ui::modal::ModalSpec,
}
/// The entry to choose in `next` when the review changed from `old` with `chosen` chosen
/// (`hbs_view_review.md` 「선택」): the same entry when it is still there, else the one that came
/// into its place, else the one before; the first when nothing was chosen; none for an empty
/// list.
fn chosen_after(
    old: &ReviewSnapshot,
    chosen: Option<usize>,
    next: &ReviewSnapshot,
) -> Option<usize> {
    let count = next.entries();
    let last = count.checked_sub(1)?;
    let Some(index) = chosen else {
        return Some(0);
    };
    let same = old
        .entry_key(index)
        .and_then(|key| (0..count).find(|&i| next.entry_key(i) == Some(key)));
    Some(same.unwrap_or(index.min(last)))
}
fn review_headings(review: &ReviewSnapshot) -> [gpui::SharedString; 2] {
    let sources: std::collections::BTreeSet<_> = (!review.rows.is_empty())
        .then_some(review.origin)
        .into_iter()
        .chain(review.new_files.iter().map(|file| file.origin))
        .collect();
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean].map(|lang| {
        let count = review.entries();
        let mut title = hbs_ui::ui_format!(lang, "Changes {count}", "변경 {count}");
        for source in &sources {
            title.push_str(" · ");
            if let Some(source) = source {
                let agent = source.agent_name;
                let turn = source.turn;
                title.push_str(&hbs_ui::ui_format!(
                    lang,
                    "{agent} · turn {turn}",
                    "{agent} · 턴 {turn}"
                ));
            } else {
                title.push_str(lang.label(
                    "Unknown (proposal origin unavailable)",
                    "모름(제안 출처 없음)",
                ));
            }
        }
        title.into()
    })
}

pub struct ReviewPanel {
    headings: [gpui::SharedString; 2],
    painted: hbs_ui::TextFrame,
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    buttons: [FocusHandle; 7],
    focus: FocusHandle,
    confirmation: Option<(Arc<ReviewSnapshot>, usize)>,
    /// The review the list shows: the selection follows from it to the next one.
    shown: Arc<ReviewSnapshot>,
    /// The open question of [모두 거절]: its id and the counts it named.
    asking: Option<(gpui::SharedString, (usize, usize))>,
    next_prompt: u64,
    changes: Rc<RefCell<Changes>>,
    comparing: Option<gpui::Task<()>>,
    /// The detail's scroll place and its vertical bar: a note, a source line and the lines'
    /// least height taller than the detail scroll it down (BB3-UI F1).
    detail_scroll: gpui::ScrollHandle,
    detail_bar: Scrollbar,
    /// The shown fragment's lines' scroll place and bars; `None` while no lines are shown.
    lines: Option<LineScroll>,
}
impl EventEmitter<ReviewAction> for ReviewPanel {}
impl EventEmitter<ReviewPrompt> for ReviewPanel {}
impl Focusable for ReviewPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.read(cx).focus_handle(cx)
    }
}
impl ReviewPanel {
    pub fn new(
        model: Entity<Assist>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let source = model.clone();
        let list_appearance = appearance.clone();
        let changes = Rc::new(RefCell::new(Changes::default()));
        let compared = changes.clone();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                model.read(cx).review().entries(),
                "",
                appearance.clone(),
                0,
                move |i, style, _, cx| {
                    let current = source.read(cx).review();
                    // A new file's row (contract 59, 4.4 (b)) after the review's rows.
                    if let Some(file) = i
                        .checked_sub(current.rows.len())
                        .and_then(|j| current.new_files.get(j))
                    {
                        let mut label = div()
                            .size_full()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(gpui::px(style.metrics.space()))
                            .child(hbs_ui::TruncatedLabel::new(
                                ("review-new-file-name", i),
                                new_file_text(style.language, file),
                                list_appearance.clone(),
                            ));
                        // A stale analysis says so first (package AIC-STALE).
                        if file.stale {
                            label = label.child(
                                stale_line(style, hbs_ui::painted_text(stale_word(style.language)))
                                    .flex_shrink_0(),
                            );
                        } else {
                            label = label.children(note_badge(
                                file.notes.clone(),
                                list_appearance.clone(),
                                |word| hbs_ui::painted_text(word).into_any_element(),
                                style,
                            ));
                        }
                        return label.into_any_element();
                    }
                    let Some(row) = current.rows.get(i) else {
                        return div().into_any_element();
                    };
                    // `{파일} · {줄 범위}` and the first mark (contract change UXR-C4): a
                    // narrow row shortens the file's name, never the lines or the mark; the
                    // whole line is the tooltip.
                    let lang = style.language;
                    let place = compared
                        .borrow()
                        .row(&current, i)
                        .map(|changes| format!("· {}", place_text(lang, &changes)));
                    let mark = first_mark(lang, &row.notes);
                    let mut whole = row.name.to_string();
                    if let Some(place) = &place {
                        whole = format!("{whole} {place}");
                    }
                    if let Some((words, _)) = &mark {
                        whole = format!("{whole} · {words}");
                    }
                    div()
                        .size_full()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(gpui::px(style.metrics.padding()))
                        .child(hbs_ui::icons::Icon::File.draw(
                            style.theme,
                            hbs_ui::theme::Token::Icon,
                            style.metrics,
                        ))
                        .child(
                            div().min_w_0().flex_shrink(1.).child(
                                hbs_ui::TruncatedLabel::new(
                                    ("review-row-name", i),
                                    row.name.clone(),
                                    list_appearance.clone(),
                                )
                                .with_tooltip(whole),
                            ),
                        )
                        .children(place.map(|place| {
                            hbs_ui::painted_text(place)
                                .flex_shrink_0()
                                .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        }))
                        .child(div().flex_1())
                        .children(mark.map(|(words, icon)| {
                            let selector = format!("review-row-mark:{}:{words}", icon.file_name());
                            div()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                                .debug_selector(move || selector.clone())
                                .child(icon.draw(
                                    style.theme,
                                    hbs_ui::theme::Token::Warning,
                                    style.metrics,
                                ))
                                .child(hbs_ui::painted_text(words))
                        }))
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list
        });
        cx.subscribe(&model, |this: &mut Self, _, event, cx| {
            if matches!(event, AssistEvent::ReviewChanged) {
                this.confirmation = None;
                this.follow_review(cx);
                this.compare(cx);
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&list, |this: &mut Self, _, _: &ListSelection, cx| {
            this.confirmation = None;
            cx.notify();
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let detail_scroll = gpui::ScrollHandle::new();
        let mut panel = Self {
            headings: Default::default(),
            painted: Default::default(),
            model,
            appearance,
            list,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(2 + i as isize, cx)),
            confirmation: None,
            shown: Arc::new(ReviewSnapshot::default()),
            asking: None,
            next_prompt: 0,
            changes,
            comparing: None,
            detail_bar: Scrollbar::new(ScrollAxis::Vertical, detail_scroll.clone()),
            detail_scroll,
            lines: None,
        };
        panel.follow_review(cx);
        panel.compare(cx);
        panel
    }
    /// The list takes the model's review and its selection follows (`hbs_view_review.md`
    /// 「선택」): the entry chosen stays chosen while it is there, an answered one gives its place
    /// to the next entry (the one before at the end), and a review that gets its first entries
    /// chooses the first. The focus does not move.
    fn follow_review(&mut self, cx: &mut Context<Self>) {
        let next = self.frame(cx);
        let old = std::mem::replace(&mut self.shown, next.clone());
        let chosen = chosen_after(&old, self.current(cx), &next);
        self.list.update(cx, |l, cx| {
            l.set_count(next.entries(), cx);
            match chosen {
                // The index is below the count just set.
                Some(index) => {
                    let _ = l.select(index, cx);
                }
                None => l.clear_selection(cx),
            }
        });
    }
    /// The focus where the review's keys are heard, for the assembly after it showed the panel
    /// (package UXR-T2): the list, [Cancel] while the individual confirmation is open, the panel
    /// itself while nothing is proposed. Answers nothing.
    pub fn take_focus(&self, window: &mut Window, cx: &mut App) {
        if self.confirmation.is_some() {
            self.buttons[5].focus(window, cx);
        } else if self.frame(cx).entries() == 0 {
            self.focus.focus(window, cx);
        } else {
            self.focus_handle(cx).focus(window, cx);
        }
    }
    /// Why [원문 줄로 가기] cannot go now; `None` when it goes (the palette's availability).
    pub fn source_refusal(&self, cx: &App) -> Option<hbs_ui::UiPhrase> {
        source_refusal(&self.frame(cx), self.current(cx))
    }
    /// [원문 줄로 가기] of the chosen fragment: its file at the line it first changes, for the
    /// assembly to go to. Nothing when it cannot go ([`Self::source_refusal`]).
    pub fn go_to_source(&mut self, cx: &mut Context<Self>) {
        let frame = self.frame(cx);
        let Some(index) = self.current(cx) else {
            return;
        };
        if let Some((file, line)) = frame.source_line(index) {
            cx.emit(ReviewAction::GoToSource { file, line });
        }
    }
    /// [모두 거절] and its key: the question that names what is discarded, before anything is
    /// (`hbs_view_review.md` 「모두 거절의 물음」). Nothing while the review's own confirmation is
    /// open or nothing is proposed.
    pub fn ask_reject_all(&mut self, cx: &mut Context<Self>) {
        if self.confirmation.is_some() {
            return;
        }
        let counts = self.frame(cx).counts();
        if counts == (0, 0) {
            return;
        }
        let pair = |p: hbs_ui::UiPhrase| {
            [
                gpui::SharedString::from(p.english),
                gpui::SharedString::from(p.korean),
            ]
        };
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            pair(hbs_ui::UiPhrase::new(
                "Discard every proposal",
                "제안을 모두 버림",
            )),
            reject_all_question(counts.0, counts.1),
            None,
            vec![
                pair(hbs_ui::UiPhrase::new("Cancel", "취소")),
                pair(hbs_ui::UiPhrase::new("Reject all", "모두 거절")),
            ],
            0,
            0,
        );
        // A spec of fixed words and two choices is always made.
        let Ok(spec) = spec else {
            return;
        };
        let id: gpui::SharedString =
            format!("hbstudio.review.reject_all.{}", self.next_prompt).into();
        self.next_prompt += 1;
        self.asking = Some((id.clone(), counts));
        cx.emit(ReviewPrompt { id, spec });
    }
    /// The answer to the question `id` of [모두 거절]; `false` when `id` is not the panel's open
    /// question. `1` discards when the review still proposes the counts the question named
    /// (else nothing is discarded and a notice says why); any other answer discards nothing.
    pub fn answer_reject_all(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        let Some((_, asked)) = self.asking.take_if(|(open, _)| open.as_ref() == id) else {
            return false;
        };
        if choice != 1 {
            return true;
        }
        let basis = self.frame(cx);
        if basis.counts() == asked {
            cx.emit(ReviewAction::RejectAll { basis });
        } else {
            cx.emit(ReviewAction::Notice(hbs_ui::UiPhrase::new(
                "The review changed after the question; nothing was discarded",
                "물은 뒤에 검토가 바뀌어 아무것도 버리지 않음",
            )));
        }
        true
    }
    /// Makes the line comparison of every row of the current review in the background; the
    /// list and the detail draw it once it is there (FR-UXB-17).
    fn compare(&mut self, cx: &mut Context<Self>) {
        let basis = self.model.read(cx).review();
        self.headings = review_headings(&basis);
        if self
            .changes
            .borrow()
            .basis
            .as_ref()
            .is_some_and(|b| Arc::ptr_eq(b, &basis))
        {
            return;
        }
        let work = basis.clone();
        let task = cx.background_spawn(async move {
            let rows = (0..work.rows.len())
                .map(|row| work.changes(row))
                .chain((0..work.new_files.len()).map(|file| work.new_file_changes(file)))
                .collect::<Arc<[_]>>();
            let widest = rows
                .iter()
                .map(|row| {
                    row.as_ref()
                        .map_or(0, |changes| widest_line(&changes.lines))
                })
                .collect::<Arc<[_]>>();
            (rows, widest)
        });
        self.comparing = Some(cx.spawn(async move |this, cx| {
            let (rows, widest) = task.await;
            let _ = this.update(cx, |this, cx| {
                if Arc::ptr_eq(&this.model.read(cx).review(), &basis) {
                    *this.changes.borrow_mut() = Changes {
                        basis: Some(basis),
                        rows,
                        widest,
                    };
                    this.list.update(cx, |_, cx| cx.notify());
                    cx.notify();
                }
            });
        }));
    }
    /// The line comparison of a row of the current review, once it is made.
    pub fn row_changes(&self, row: usize, cx: &App) -> Option<RowChanges> {
        self.changes.borrow().row(&self.frame(cx), row)
    }
    pub fn painted_text(&self) -> Vec<gpui::SharedString> {
        self.painted.texts()
    }
    pub fn frame(&self, cx: &App) -> Arc<ReviewSnapshot> {
        self.model.read(cx).review()
    }
    pub fn list(&self) -> &Entity<VirtualList> {
        &self.list
    }
    fn current(&self, cx: &App) -> Option<usize> {
        self.list.read(cx).selected()
    }
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirmation.is_some() {
            return;
        }
        let basis = self.frame(cx);
        let Some(row) = self.current(cx) else { return };
        let Some((true, individual)) = acceptance(&basis, row) else {
            return;
        };
        if individual {
            self.confirmation = Some((basis, row));
            self.buttons[5].focus(window, cx);
            cx.notify();
        } else {
            cx.emit(ReviewAction::Accept {
                basis,
                row,
                confirmed: false,
            });
        }
    }
    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((basis, row)) = self.confirmation.take()
            && Arc::ptr_eq(&basis, &self.frame(cx))
            && self.current(cx) == Some(row)
        {
            cx.emit(ReviewAction::Accept {
                basis,
                row,
                confirmed: true,
            });
        }
        self.focus_handle(cx).focus(window, cx);
        cx.notify();
    }
    fn bulk(&mut self, cx: &mut Context<Self>) {
        let basis = self.frame(cx);
        if self.confirmation.is_none() && basis.bulk_available {
            cx.emit(ReviewAction::AcceptAll { basis });
        }
    }
    /// [거절] of the chosen fragment: it asks nothing, the person sees what is rejected.
    fn reject(&mut self, cx: &mut Context<Self>) {
        if self.confirmation.is_some() {
            return;
        }
        let basis = self.frame(cx);
        if let Some(row) = self.current(cx) {
            self.model
                .update(cx, |m, cx| m.reject_review(&basis, Some(row), cx));
        }
    }
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirmation.take().is_some() {
            self.focus_handle(cx).focus(window, cx);
            cx.notify();
        }
    }
}
impl Render for ReviewPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame(cx);
        self.painted = Default::default();
        let style = self.appearance.read(cx).snapshot();
        let lang = style.language;
        let mut area = focus_scope("review", &self.focus, style)
            .key_context(CONTEXT)
            .flex()
            .flex_col()
            .size_full()
            .on_action(cx.listener(|v, _: &AcceptCurrent, w, cx| v.accept(w, cx)))
            .on_action(cx.listener(|v, _: &RejectCurrent, _, cx| v.reject(cx)))
            .on_action(cx.listener(|v, _: &AcceptAll, _, cx| v.bulk(cx)))
            .on_action(cx.listener(|v, _: &RejectAll, _, cx| v.ask_reject_all(cx)))
            .on_action(cx.listener(|v, _: &CancelConfirmation, w, cx| v.cancel(w, cx)));
        if frame.entries() == 0 {
            self.detail_bar.clear();
            self.lines = None;
            return area.child(
                self.painted
                    .label(lang.label("No proposed changes", "변경 제안 없음")),
            );
        }
        let list = div()
            .h(gpui::px(
                style.metrics.row_height() * frame.entries().clamp(1, 4) as f32
                    + 2. * style.metrics.line(),
            ))
            .flex_shrink_0()
            .child(self.list.clone());
        let mut content = div().flex_1().min_h_0().flex().flex_col();
        let selected = self.current(cx);
        // The detail is the chosen entry's, never another's (contract change UXR-C4).
        let preview = selected;
        let active = preview.and_then(|i| frame.rows.get(i));
        let new_file = preview
            .and_then(|i| i.checked_sub(frame.rows.len()))
            .and_then(|j| frame.new_files.get(j));
        let accepted = selected.and_then(|i| acceptance(&frame, i));
        let inset = style.metrics.start_line();
        // The detail scrolls down with the kit's bar when its parts are taller than it; its
        // lines scroll in their own place with their own bars (BB3-UI F1).
        let detail = |notes| {
            div()
                .id("review-detail")
                .debug_selector(|| "review-detail".into())
                .children(
                    note_badge(
                        notes,
                        self.appearance.clone(),
                        |words| self.painted.label(words),
                        style,
                    )
                    .map(|badge| div().px(inset).child(badge)),
                )
                .flex()
                .flex_col()
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.detail_scroll)
        };
        // The comparison of the shown entry, made off the render, and the scroll place of its
        // lines: kept while the same entry stays shown.
        let shown = preview
            .filter(|_| active.is_some() || new_file.is_some())
            .and_then(|index| Some((index, self.row_changes(index, cx)?)));
        if shown.as_ref().map(|(index, _)| *index) != self.lines.as_ref().map(|l| l.row) {
            self.lines = shown.as_ref().map(|(index, _)| LineScroll::new(*index));
        }
        let widest = shown
            .as_ref()
            .map_or(0, |(index, _)| self.changes.borrow().widest(*index));
        let lines = shown.and_then(|(_, changes)| {
            Some(diff_lines(
                self.lines.as_ref()?,
                changes.lines,
                widest,
                self.painted.clone(),
                style,
            ))
        });
        let mut body = None;
        if let Some(file) = new_file {
            // A new file (contract 59, 4.4 (b)): where it comes from, whether its analysis is
            // stale (package AIC-STALE), its lines (all added), the notes of its analysis.
            // The lines run across the detail's width; the other parts keep its inset.
            let mut part = detail(file.notes.clone()).child(
                div()
                    .px(inset)
                    .child(self.painted.label(new_file_source_text(lang, file))),
            );
            if file.stale {
                part =
                    part.child(stale_line(style, self.painted.label(stale_word(lang))).px(inset));
            }
            body = Some(part.children(lines));
        } else if let Some(row) = active {
            // Line by line (FR-UXB-17): each removed and each added line with its sign and
            // number, in the deleted and created colours. Until the comparison is made, and
            // for a row without one, the two excerpts as before.
            let part = detail(row.notes.clone());
            body = Some(match lines {
                Some(lines) => part.child(lines),
                None => part.child(
                    div()
                        .px(inset)
                        .child(lang.label("Before", "변경 전"))
                        .child(row.before.clone())
                        .child(lang.label("Proposed", "제안"))
                        .child(row.after.clone()),
                ),
            });
        }
        match body {
            Some(body) => {
                content = content.child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(body)
                        .child(self.detail_bar.element(style)),
                );
            }
            None => self.detail_bar.clear(),
        }
        let confirming = self.confirmation.is_some();
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(gpui::px(style.metrics.space()));
        // The mock's review toolbar: a rule under it (package FU3-UI).
        let mut header = div()
            .flex()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .px(style.metrics.start_line())
            .border_b_1()
            .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
            .child(hbs_ui::painted_text(
                lang.select(self.headings[0].clone(), self.headings[1].clone()),
            ))
            .child(div().flex_1());
        let choices = if confirming {
            vec![
                (4, lang.label("Confirm this change", "이 변경 확인"), true),
                (5, lang.label("Cancel", "취소"), true),
            ]
        } else {
            vec![
                (1, lang.label("Reject", "거절"), accepted.is_some()),
                (
                    0,
                    lang.label("Accept", "수락"),
                    accepted.is_some_and(|(selectable, _)| selectable),
                ),
                (3, lang.label("Reject all", "모두 거절"), true),
                (
                    2,
                    lang.label("Accept all", "모두 수락"),
                    frame.bulk_available,
                ),
                (
                    6,
                    lang.label(GO_TO_SOURCE.english, GO_TO_SOURCE.korean),
                    source_refusal(&frame, selected).is_none(),
                ),
            ]
        };
        for (index, label, enabled) in choices {
            let weak = cx.weak_entity();
            let reason: Option<gpui::SharedString> = (!enabled).then(|| {
                let why = match index {
                    0 => accept_refusal(lang, &frame, selected),
                    2 => lang.label(
                        "no individually unconfirmed, eligible fragments",
                        "개별 확인 없이 수락할 조각이 없음",
                    ),
                    6 => source_refusal(&frame, selected)
                        .map_or("", |why| lang.label(why.english, why.korean)),
                    _ => lang.label(CHOOSE_FRAGMENT.english, CHOOSE_FRAGMENT.korean),
                };
                hbs_assist::unavailable(
                    lang.select(hbs_assist::Language::English, hbs_assist::Language::Korean),
                    why,
                )
                .into()
            });
            let button = Button::new(
                ("review-action", index),
                label,
                &self.buttons[index],
                self.appearance.clone(),
            )
            .kind(if index == 2 {
                hbs_ui::ButtonKind::Primary
            } else {
                hbs_ui::ButtonKind::Text
            })
            .disabled_reason(reason.clone())
            .disabled(!enabled)
            .on_activate(move |window, cx| {
                let _ = weak.update(cx, |v, cx| match index {
                    0 => v.accept(window, cx),
                    1 => v.reject(cx),
                    2 => v.bulk(cx),
                    3 => v.ask_reject_all(cx),
                    4 => v.confirm(window, cx),
                    6 => v.go_to_source(cx),
                    _ => v.cancel(window, cx),
                });
            });
            if index == 2 || index == 3 {
                header = header.child(button);
            } else {
                buttons = buttons.child(button);
            }
        }
        let fragment = preview
            .and_then(|i| self.row_changes(i, cx))
            .map(|c| place_text(lang, &c));
        // The fragment's head, as the mock's: its place in the secondary size and the muted
        // colour (design 10: line places are secondary), under the file's name at the depth of
        // its child rows (`padding: 4px 12px 4px 30px`), then its buttons (package FU3-UI).
        area = area.child(header).child(list).child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .pl(style.metrics.start_line() + style.metrics.gap(hbs_ui::metrics::Space::Wide))
                .pr(style.metrics.start_line())
                .py(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .children(fragment.map(|place| {
                    div()
                        .debug_selector(|| "review-fragment-place".into())
                        .text_size(gpui::px(style.metrics.secondary_size()))
                        .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                        .child(self.painted.label(place))
                }))
                .child(buttons),
        );
        area.child(content)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_review_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
