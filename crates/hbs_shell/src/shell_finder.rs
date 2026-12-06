//! The finder overlay (contract 48; S2-CG plan 6.2, 6.3 items 1 to 5): a kit `Picker` over
//! labelled items a registrant gives, filtered, ranked and capped by the shell, and the
//! file finder key.
//!
//! A child module of `shell`, so it reads the shell's private fields. The rules are
//! `hbs_shell.md` 48.4 and 48.5. The rows are built by [`finder_rows`], a pure function of
//! the items and the query: in the query handler for up to `FINDER_FOREGROUND_MAX` items, on
//! the background executor above that, one run at a time with the newest query waiting.
//
// The picker and its matcher are kit parts (`hbs_ui.md` 46.16); the gpui calls are the
// subscription, focus, defer and executor API of the Apache-2.0 sources listed in
// ../NOTICE.md. The ranking and the last rows are original ([출발점] of `ux.md` 2.1.2).

use super::{Layer, LayerKind, Shell, palette::offer};
use crate::{
    FILE_FINDER, FINDER_FOREGROUND_MAX, FINDER_MORE, FINDER_RESULTS_MAX, FinderEvent, FinderId,
    FinderItem, FinderQuery, FinderSpec, OneLine, ShellError, ShellNotice, finder_more_reason,
    line_query, position_in, split_position,
};
use gpui::{
    AppContext, Context, Entity, EventEmitter, Focusable, SharedString, Subscription, Task, Window,
};
use hbs_ui::UiLanguage;
use hbs_ui::picker::{MatchRank, Picker, PickerContent, PickerEvent, PickerItem, match_label};
use std::{ops::Range, sync::Arc};

/// The id of the last row that says more items matched than the picker gets. The row cannot
/// be chosen, so the id is never reported.
const MORE_ROW: &str = "shell.finder.more";
/// The id of the last row that says the registrant's list is cut.
const INCOMPLETE_ROW: &str = "shell.finder.incomplete";
/// The id of the one row of a 「줄로 가기」 finder (`FinderQuery::Lines`).
const LINE_ROW: &str = "shell.finder.line";
/// The reason of a 「줄로 가기」 row whose place is not in the text (`ux.md` 4.9).
const NOT_IN_TEXT: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new(
    "Navigation target missing from the document",
    "가려는 자리가 글에 없음",
);

/// The rows of a 「줄로 가기」 finder for `query` over a text whose lines hold `lines` scalars
/// (`ux.md` 4.9): none for an empty query; the place as one row when the text has it
/// (`{n}줄, {c}칸`, `{n}줄`); else one row that cannot be chosen, `{query}` with the reason
/// `가려는 자리가 글에 없음`, for a query that is no place as for a place the text does not have.
/// Nothing is cut to a nearer place.
pub(super) fn line_rows(query: &str, lines: &[u32], language: UiLanguage) -> Vec<PickerItem> {
    if query.is_empty() {
        return Vec::new();
    }
    match line_query(query).filter(|at| position_in(lines, *at)) {
        Some(at) => {
            let label = match at.column {
                // The place in the form of `ux.md` 13.3 (package UXR-FIN2); the status bar's
                // item keeps its short `Ln, Col`.
                Some(column) => hbs_ui::ui_format!(
                    language,
                    "Line {}, column {column}",
                    "{}줄, {column}칸",
                    at.line
                ),
                None => hbs_ui::ui_format!(language, "Line {}", "{}줄", at.line),
            };
            vec![PickerItem::new(SharedString::new_static(LINE_ROW), label)]
        }
        None => vec![PickerItem {
            disabled_reason: Some(NOT_IN_TEXT.text(language).into()),
            ..PickerItem::new(SharedString::new_static(LINE_ROW), query.to_owned())
        }],
    }
}

impl EventEmitter<FinderEvent> for Shell {}

/// A finder while it is shown: the registrant's list as given (the shared slice, not a copy),
/// and the state of its background run.
pub(super) struct FinderLayer {
    pub(super) id: FinderId,
    pub(super) picker: Entity<Picker>,
    /// What the query says besides a name (package UXR-NAV).
    query: FinderQuery,
    placeholder: OneLine,
    empty: OneLine,
    items: Arc<[FinderItem]>,
    pending: bool,
    incomplete: Option<OneLine>,
    /// Counts the lists given since the finder opened; a background run for an earlier list
    /// answers nothing.
    list: u64,
    /// The background run in flight; dropped with the layer, which cancels it.
    running: Option<Task<()>>,
    /// The newest query that came while a run was in flight; it runs next.
    waiting: Option<SharedString>,
    /// The watch on the query field while a reset waits for its composition to end (48.4 item
    /// 2, 48.20 item 1): dropped when it ended or the picker was replaced.
    composing: Option<Subscription>,
}

/// How a matched item sorts (48.4, 3): its group (a match of `label` before a match of
/// `detail` only), the rank, where the first match starts in scalars of the matched text, the
/// length of `label` in scalars, and the registrant's order. The order makes every key
/// distinct.
type RankKey = (u8, MatchRank, usize, usize, usize);

/// The rows of a finder for `query` (`hbs_shell.md` 48.4, items 3 to 6). An empty query keeps
/// the registrant's order. A query keeps the items whose `label` matches by `match_label`,
/// then those whose `detail` only matches, each group ordered by rank, where the first match
/// starts (Unicode scalars of the matched text, decision B3), the length of `label` in
/// scalars, and the registrant's order; only a `label` match carries its ranges. At most
/// `FINDER_RESULTS_MAX` matched rows; more matches give the disabled last row `더 있음` with
/// the reason `외 {n}개`, and a cut list (`incomplete`) gives the disabled last row `더 있음`
/// with its text, after that one, whatever matched.
pub(super) fn finder_rows(
    items: &[FinderItem],
    query: &str,
    incomplete: Option<&OneLine>,
    language: UiLanguage,
) -> Vec<PickerItem> {
    let (mut rows, more) = if query.is_empty() {
        let rows: Vec<PickerItem> = items
            .iter()
            .take(FINDER_RESULTS_MAX)
            .map(|item| row(item, Vec::new()))
            .collect();
        (rows, items.len().saturating_sub(FINDER_RESULTS_MAX))
    } else {
        let mut matched: Vec<(RankKey, Vec<Range<usize>>)> = items
            .iter()
            .enumerate()
            .filter_map(|(order, item)| ranked(order, item, query))
            .collect();
        let more = matched.len().saturating_sub(FINDER_RESULTS_MAX);
        if more > 0 {
            // The keys are distinct, so the rows before the selected place are exactly the
            // best ones; only they are sorted.
            matched.select_nth_unstable_by_key(FINDER_RESULTS_MAX, |(key, _)| *key);
            matched.truncate(FINDER_RESULTS_MAX);
        }
        matched.sort_unstable_by_key(|(key, _)| *key);
        let rows = matched
            .into_iter()
            .map(|((_, _, _, _, order), ranges)| row(&items[order], ranges))
            .collect();
        (rows, more)
    };
    if more > 0 {
        rows.push(last_row(
            MORE_ROW,
            finder_more_reason(language, more).into(),
            language,
        ));
    }
    if let Some(reason) = incomplete {
        rows.push(last_row(
            INCOMPLETE_ROW,
            reason.text_in(language).to_owned().into(),
            language,
        ));
    }
    rows
}

/// The sort key and the label's match ranges of `item` for a non-empty `query`; `None` when
/// neither its label nor its detail matches.
fn ranked(order: usize, item: &FinderItem, query: &str) -> Option<(RankKey, Vec<Range<usize>>)> {
    let label = item.label.as_str();
    let length = label.chars().count();
    if let Some(found) = match_label(query, label) {
        let start = scalars_before(label, &found.ranges);
        return Some(((0, found.rank, start, length, order), found.ranges));
    }
    let detail = item.detail.as_ref()?.as_str();
    let found = match_label(query, detail)?;
    let start = scalars_before(detail, &found.ranges);
    Some(((1, found.rank, start, length, order), Vec::new()))
}

/// The scalars of `text` before its first match range.
fn scalars_before(text: &str, ranges: &[Range<usize>]) -> usize {
    ranges
        .first()
        .map_or(0, |range| text[..range.start].chars().count())
}

fn row(item: &FinderItem, matches: Vec<Range<usize>>) -> PickerItem {
    PickerItem {
        id: item.id.clone(),
        label: item.label.shared(),
        detail: item.detail.as_ref().map(OneLine::shared),
        hint: None,
        matches,
        disabled_reason: None,
    }
}

/// A last row that cannot be chosen: the label [`FINDER_MORE`] in `language` and a reason that
/// is not empty.
fn last_row(id: &'static str, reason: SharedString, language: UiLanguage) -> PickerItem {
    PickerItem {
        disabled_reason: Some(reason),
        ..PickerItem::new(SharedString::new_static(id), FINDER_MORE.text(language))
    }
}

/// Starts the background run of `finder` for `query`; its result comes back to
/// `Shell::finder_ran` with the list and the picker it was made for.
fn run_in_background(
    finder: &mut FinderLayer,
    query: SharedString,
    language: UiLanguage,
    cx: &mut Context<Shell>,
) {
    let items = finder.items.clone();
    let incomplete = finder.incomplete.clone();
    let list = finder.list;
    let picker = finder.picker.clone();
    let named = matches!(finder.query, FinderQuery::NamesAt);
    let work = cx.background_spawn({
        let query = query.clone();
        async move {
            let name = if named {
                split_position(&query).0
            } else {
                &query
            };
            finder_rows(&items, name, incomplete.as_ref(), language)
        }
    });
    finder.running = Some(cx.spawn(async move |shell, cx| {
        let rows = work.await;
        // A released shell has no finder left to answer.
        shell
            .update(cx, |shell, cx| {
                shell.finder_ran(&picker, list, query, rows, cx)
            })
            .ok();
    }));
}

impl Shell {
    /// Shows the finder `spec` on the overlay layer with focus in its query field
    /// (`hbs_shell.md` 48.4). While another overlay is shown it is `OverlayOpen` and nothing
    /// changes. The shell keeps the shared slice of the items and copies nothing of it.
    pub fn open_finder(
        &mut self,
        spec: FinderSpec,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        self.open_finder_with(spec, FinderQuery::Names, window, cx)
    }

    /// [`Shell::open_finder`] whose query says `query` besides a name (package UXR-NAV): a
    /// place after the name (`이름:줄`), or a place alone (「줄로 가기」). A choice with a place
    /// is `FinderEvent::ConfirmedAt`.
    pub fn open_finder_with(
        &mut self,
        spec: FinderSpec,
        query: FinderQuery,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        let FinderSpec {
            id,
            placeholder,
            empty,
            items,
            pending,
            incomplete,
        } = spec;
        let picker = self.finder_picker(&placeholder, &empty, window, cx);
        let events = cx.subscribe_in(&picker, window, Self::finder_event);
        let focus = picker.focus_handle(cx);
        let finder = FinderLayer {
            id,
            picker,
            query,
            placeholder,
            empty,
            items,
            pending,
            incomplete,
            list: 0,
            running: None,
            waiting: None,
            composing: None,
        };
        self.open_layer(
            LayerKind::Finder(Box::new(finder)),
            Some(events),
            focus,
            window,
            cx,
        );
        self.answer_finder(SharedString::default(), cx);
        Ok(())
    }

    /// Gives the finder `id` a new list while it is shown: the registrant's list arrived or
    /// changed (48.4, 8), and the current query is answered from it. A finder that is not
    /// shown is `FinderNotShown` and nothing changes. With `pending` the list says `찾는 중`
    /// again; a picker that shows rows of the earlier list is replaced by one with the same
    /// query after this update, because the kit's picker goes back to `찾는 중` only for a new
    /// query.
    pub fn set_finder_items(
        &mut self,
        id: &FinderId,
        items: Arc<[FinderItem]>,
        pending: bool,
        incomplete: Option<OneLine>,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        let Some(finder) = self.shown_finder().filter(|finder| finder.id == *id) else {
            return Err(ShellError::FinderNotShown(id.clone()));
        };
        finder.items = items;
        finder.pending = pending;
        finder.incomplete = incomplete;
        finder.list += 1;
        // A query that waited is answered from the new list below, or not at all.
        finder.waiting = None;
        let picker = finder.picker.clone();
        if pending {
            if picker.read(cx).frame().content != PickerContent::Searching {
                self.reset_finder_later(cx);
            }
        } else {
            let query = SharedString::from(picker.read(cx).input().read(cx).value().to_owned());
            self.answer_finder(query, cx);
        }
        Ok(())
    }

    /// The picker of the finder while a finder is shown.
    pub fn finder(&self) -> Option<Entity<Picker>> {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Finder(finder),
                ..
            }) => Some(finder.picker.clone()),
            _ => None,
        }
    }

    /// `ctrl-p` (48.5): with the finder `FILE_FINDER` shown it closes it (`Dismissed`); with
    /// another overlay it does nothing; with none it runs the registrant's command
    /// `FILE_FINDER`, which answers with `open_finder`.
    pub(super) fn file_finder_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &self.layer {
            Some(Layer {
                kind: LayerKind::Finder(finder),
                ..
            }) if finder.id.as_str() == FILE_FINDER => self.dismiss_finder(window, cx),
            Some(_) => {}
            None => self.command_key(FILE_FINDER, window, cx),
        }
    }

    /// Closes the shown finder without a choice: focus goes back (46.6), then `Dismissed`.
    pub(super) fn dismiss_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(finder) = self.shown_finder().map(|finder| finder.id.clone()) else {
            return;
        };
        self.close_layer(window, cx);
        cx.emit(FinderEvent::Dismissed { finder });
    }

    fn shown_finder(&mut self) -> Option<&mut FinderLayer> {
        match &mut self.layer {
            Some(Layer {
                kind: LayerKind::Finder(finder),
                ..
            }) => Some(finder),
            _ => None,
        }
    }

    fn finder_picker(
        &self,
        placeholder: &OneLine,
        empty: &OneLine,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Picker> {
        let appearance = self.appearance.clone();
        let language = appearance.read(cx).snapshot().language;
        let placeholder = SharedString::from(placeholder.text_in(language).to_owned());
        let empty = SharedString::from(empty.text_in(language).to_owned());
        cx.new(|cx| Picker::new(appearance, placeholder, empty, 0, window, cx))
    }

    /// The shown finder in a new language (UI-14): the placeholder and the empty line of its
    /// picker, and its rows again for the query it holds; the query and the list stay. A
    /// background run for the old language answers nothing.
    pub(super) fn relabel_finder(
        &mut self,
        language: UiLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(finder) = self.shown_finder() else {
            return;
        };
        finder.list += 1;
        let picker = finder.picker.clone();
        let placeholder = SharedString::from(finder.placeholder.text_in(language).to_owned());
        let empty = SharedString::from(finder.empty.text_in(language).to_owned());
        picker.update(cx, |picker, cx| {
            picker.set_labels(placeholder, empty, window, cx)
        });
        let query = SharedString::from(picker.read(cx).input().read(cx).value().to_owned());
        self.answer_finder(query, cx);
    }

    /// Answers `query` from the shown finder's list (48.4, 2 to 7): nothing while the list is
    /// pending; the rows now for up to `FINDER_FOREGROUND_MAX` items; else a background run,
    /// or, while one is in flight, `query` waits in place of any query that waited before.
    fn answer_finder(&mut self, query: SharedString, cx: &mut Context<Self>) {
        let language = self.appearance.read(cx).snapshot().language;
        let Some(finder) = self.shown_finder() else {
            return;
        };
        if finder.pending {
            return;
        }
        if let FinderQuery::Lines(lines) = &finder.query {
            let rows = line_rows(&query, lines, language);
            offer(&finder.picker, &query, rows, cx);
        } else if finder.items.len() <= FINDER_FOREGROUND_MAX {
            let name = match finder.query {
                FinderQuery::NamesAt => split_position(&query).0,
                _ => &query,
            };
            let rows = finder_rows(&finder.items, name, finder.incomplete.as_ref(), language);
            offer(&finder.picker, &query, rows, cx);
        } else if finder.running.is_some() {
            finder.waiting = Some(query);
        } else {
            run_in_background(finder, query, language, cx);
        }
    }

    /// A background run ended. Its rows go to the picker with their query, which drops them as
    /// a late answer when the field moved on; rows of an earlier list, for a list that is
    /// pending now, or for a picker that was replaced since, are dropped here. Then the query
    /// that waited runs.
    fn finder_ran(
        &mut self,
        picker: &Entity<Picker>,
        list: u64,
        query: SharedString,
        rows: Vec<PickerItem>,
        cx: &mut Context<Self>,
    ) {
        let language = self.appearance.read(cx).snapshot().language;
        let Some(finder) = self.shown_finder() else {
            return;
        };
        // This is the run in flight: one runs at a time, and the run of a finder that closed
        // was cancelled with its layer. It ends here also when its picker was replaced, so the
        // next run is not held back. Let the task end instead of cancelling it.
        if let Some(done) = finder.running.take() {
            done.detach();
        }
        if list == finder.list && !finder.pending && finder.picker == *picker {
            offer(&finder.picker, &query, rows, cx);
        }
        if let Some(next) = finder.waiting.take() {
            run_in_background(finder, next, language, cx);
        }
    }

    fn finder_event(
        &mut self,
        picker: &Entity<Picker>,
        event: &PickerEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((finder, mode)) = self
            .shown_finder()
            .filter(|finder| finder.picker == *picker)
            .map(|finder| (finder.id.clone(), finder.query.clone()))
        else {
            return;
        };
        match event {
            PickerEvent::QueryChanged(query) => self.answer_finder(query.clone(), cx),
            PickerEvent::Confirmed { id, .. } => {
                let item = id.clone();
                let query = picker.read(cx).input().read(cx).value().to_owned();
                let at = match mode {
                    FinderQuery::Names => None,
                    FinderQuery::NamesAt => split_position(&query).1,
                    FinderQuery::Lines(_) => line_query(&query),
                };
                self.close_layer(window, cx);
                cx.emit(match at {
                    Some(at) => FinderEvent::ConfirmedAt { finder, item, at },
                    None => FinderEvent::Confirmed { finder, item },
                });
            }
            PickerEvent::Dismissed => self.dismiss_finder(window, cx),
            // The query field refused input or could not shape its text (48.8).
            PickerEvent::Rejected(error) => cx.emit(ShellNotice::QueryRejected(*error)),
            PickerEvent::RenderFailed(text) => cx.emit(ShellNotice::RenderFailed(text.clone())),
        }
    }

    /// `reset_finder` after the current update: `set_finder_items` gets no window, and a new
    /// picker is built and focused in one. With the shell or its window gone there is no
    /// finder to reset.
    fn reset_finder_later(&self, cx: &mut Context<Self>) {
        let window = self.window;
        let shell = cx.weak_entity();
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    shell.update(cx, |shell, cx| shell.reset_finder(window, cx))
                })
                .ok();
        });
    }

    /// Replaces the picker of a finder whose list became pending while it showed rows, so the
    /// list says `찾는 중` (48.4, 2). The new picker holds the same query and takes focus if
    /// the old one had it. Nothing is done when a list came since or when the picker says
    /// `찾는 중` already. While the query composes the picker is kept (a new field would lose
    /// the composition) and the end of the composition is watched for: a commit that changes the
    /// query makes the list say `찾는 중` itself, and one that ends without a change (cancelled,
    /// the syllable deleted) replaces the picker then (48.20 item 1).
    fn reset_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(finder) = self.shown_finder() else {
            return;
        };
        let old = finder.picker.clone();
        let (query, composing, content) = {
            let picker = old.read(cx);
            let input = picker.input().read(cx);
            (
                input.value().to_owned(),
                input.composition().is_some(),
                picker.frame().content,
            )
        };
        if !finder.pending || content == PickerContent::Searching {
            return;
        }
        if composing {
            if finder.composing.is_none() {
                let input = old.read(cx).input();
                finder.composing =
                    Some(cx.observe_in(&input, window, |shell, input, window, cx| {
                        if input.read(cx).composition().is_none() {
                            shell.composition_ended(window, cx);
                        }
                    }));
            }
            return;
        }
        let (placeholder, empty) = (finder.placeholder.clone(), finder.empty.clone());
        let focused = old.focus_handle(cx).contains_focused(window, cx);
        let picker = self.finder_picker(&placeholder, &empty, window, cx);
        let input = picker.read(cx).input();
        // The old field held this value, so it is one line, and nothing composes in a new
        // field: the new field takes it.
        if let Err(error) = input.update(cx, |input, cx| input.set_value(&query, window, cx)) {
            panic!("the query of the replaced finder: {error:?}");
        }
        let events = cx.subscribe_in(&picker, window, Self::finder_event);
        let focus = picker.focus_handle(cx);
        if let Some(layer) = &mut self.layer
            && let LayerKind::Finder(finder) = &mut layer.kind
        {
            finder.picker = picker;
            finder.composing = None;
            layer._events = Some(events);
        }
        if focused {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// The composition a reset waited for ended (`reset_finder`): the watch ends and the reset
    /// runs now, which does nothing when the commit changed the query (the list says `찾는 중`)
    /// or a list came since.
    fn composition_ended(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(finder) = self.shown_finder() {
            finder.composing = None;
        }
        self.reset_finder(window, cx);
    }
}

#[cfg(test)]
// Assertions deliberately fail the test.
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    //! The rows of a finder on hand-written items: order, ranges, details, the two last rows
    //! and their texts. The integration tests (`tests/finder`) see the picker the shell
    //! shows; these see the rows themselves, whose ids and texts the picker does not give.
    use super::*;

    fn item(id: &'static str, label: &'static str, detail: Option<&'static str>) -> FinderItem {
        FinderItem {
            id: id.into(),
            label: OneLine::new(label).unwrap(),
            detail: detail.map(|text| OneLine::new(text).unwrap()),
        }
    }

    fn ids(rows: &[PickerItem]) -> Vec<&str> {
        rows.iter().map(|row| row.id.as_ref()).collect()
    }

    /// The match ranges of a row with one range.
    fn one(range: Range<usize>) -> Vec<Range<usize>> {
        vec![range]
    }

    /// `n` items `i0`, `i1`, ... labelled `boot{i}.hbt`.
    fn many(n: usize) -> Vec<FinderItem> {
        (0..n)
            .map(|i| FinderItem {
                id: format!("i{i}").into(),
                label: OneLine::new(format!("boot{i}.hbt")).unwrap(),
                detail: None,
            })
            .collect()
    }

    #[test]
    fn an_empty_query_keeps_the_registrants_order_with_details_and_no_ranges() {
        let items = [
            item("c", "c.hbt", Some("tests/c")),
            item("a", "a.hbt", None),
            item("b", "b.hbt", Some("tests")),
        ];
        let rows = finder_rows(&items, "", None, UiLanguage::Korean);
        assert_eq!(ids(&rows), ["c", "a", "b"]);
        assert!(rows.iter().all(|row| row.matches.is_empty()));
        assert!(rows.iter().all(|row| row.disabled_reason.is_none()));
        assert!(rows.iter().all(|row| row.hint.is_none()));
        assert_eq!(rows[0].label.as_ref(), "c.hbt");
        assert_eq!(rows[0].detail.as_deref(), Some("tests/c"));
        assert_eq!(rows[1].detail, None);
    }

    #[test]
    fn rank_then_start_then_length_then_order_and_detail_matches_come_last() {
        let items = [
            // The detail only, as a prefix: still after every label match.
            item("detail", "x.hbt", Some("boot/power")),
            // Scattered in the label.
            item("scattered", "b-o-o-t.hbt", None),
            // A substring at scalar 3.
            item("inner", "pwrboot.hbt", None),
            // A word start at scalar 4.
            item("word", "the boot.hbt", None),
            // A prefix, the longer label.
            item("prefix-long", "boot_sequence.hbt", None),
            // A prefix, the shorter label.
            item("prefix-short", "boot.hbt", None),
            // A prefix of the same length as the one before: the registrant's order decides.
            item("prefix-same", "Boot.hbt", Some("BOOT")),
            // No match anywhere.
            item("none", "power.hbt", Some("tests")),
        ];
        let rows = finder_rows(&items, "boot", None, UiLanguage::Korean);
        assert_eq!(
            ids(&rows),
            [
                "prefix-short",
                "prefix-same",
                "prefix-long",
                "word",
                "inner",
                "scattered",
                "detail"
            ]
        );
        // The ranges are those of the label; a detail match marks nothing.
        assert_eq!(rows[0].matches, one(0..4));
        assert_eq!(rows[1].matches, one(0..4));
        assert_eq!(rows[3].matches, one(4..8));
        assert_eq!(rows[4].matches, one(3..7));
        assert_eq!(rows[5].matches, [0..1, 2..3, 4..5, 6..7]);
        assert_eq!(rows[6].matches, Vec::<Range<usize>>::new());
        assert_eq!(rows[6].detail.as_deref(), Some("boot/power"));
    }

    #[test]
    fn the_start_counted_in_scalars_can_reverse_the_byte_order() {
        // "한글 저장": 저 at scalar 3, byte 7. "abcd 저장": 저 at scalar 5, byte 5.
        let items = [
            item("latin", "abcd 저장.hbt", None),
            item("hangul", "한글 저장.hbt", None),
        ];
        assert_eq!(
            ids(&finder_rows(&items, "저장", None, UiLanguage::Korean)),
            ["hangul", "latin"]
        );
        // The same in the detail group, where the detail's scalars count.
        let items = [
            item("latin", "x1.hbt", Some("abcd 저장")),
            item("hangul", "x2.hbt", Some("한글 저장")),
        ];
        assert_eq!(
            ids(&finder_rows(&items, "저장", None, UiLanguage::Korean)),
            ["hangul", "latin"]
        );
    }

    #[test]
    fn the_label_length_counts_scalars_also_for_detail_matches() {
        // Both details start with the query; the label with fewer scalars comes first though
        // it has more bytes.
        let items = [
            item("bytes-short", "abcdef.hbt", Some("tests")),
            item("scalars-short", "가나다.hbt", Some("tests")),
        ];
        assert_eq!(
            ids(&finder_rows(&items, "tests", None, UiLanguage::Korean)),
            ["scalars-short", "bytes-short"]
        );
    }

    #[test]
    fn case_does_not_matter_and_no_match_gives_no_row() {
        let items = [item("a", "Boot.HBT", None), item("b", "power.hbt", None)];
        assert_eq!(
            ids(&finder_rows(&items, "bOOt.h", None, UiLanguage::Korean)),
            ["a"]
        );
        assert!(finder_rows(&items, "xyz", None, UiLanguage::Korean).is_empty());
    }

    #[test]
    fn more_matches_than_the_cap_give_the_first_rows_and_a_last_row_with_the_count() {
        let items = many(FINDER_RESULTS_MAX + 3);
        let rows = finder_rows(&items, "", None, UiLanguage::Korean);
        assert_eq!(rows.len(), FINDER_RESULTS_MAX + 1);
        assert_eq!(rows[0].id.as_ref(), "i0");
        assert_eq!(rows[FINDER_RESULTS_MAX - 1].id.as_ref(), "i199");
        let last = &rows[FINDER_RESULTS_MAX];
        assert_eq!(last.label.as_ref(), "더 있음");
        assert_eq!(last.disabled_reason.as_deref(), Some("외 3개"));
        // The same rows in English (ADR 0037 A).
        let english = finder_rows(&items, "", None, UiLanguage::English);
        assert_eq!(english[FINDER_RESULTS_MAX].label.as_ref(), "More");
        assert_eq!(
            english[FINDER_RESULTS_MAX].disabled_reason.as_deref(),
            Some("3 more")
        );
        assert!(last.matches.is_empty());
        assert_eq!(last.detail, None);
        // Exactly the cap: no last row.
        let rows = finder_rows(&many(FINDER_RESULTS_MAX), "", None, UiLanguage::Korean);
        assert_eq!(rows.len(), FINDER_RESULTS_MAX);
        assert!(rows.iter().all(|row| row.disabled_reason.is_none()));
    }

    #[test]
    fn a_capped_query_keeps_the_best_rows_by_the_rule_wherever_they_are_listed() {
        // 250 substring matches first, then two prefix matches past the cap.
        let mut items: Vec<FinderItem> = (0..250)
            .map(|i| FinderItem {
                id: format!("s{i}").into(),
                label: OneLine::new(format!("x-boot-{i:03}.hbt")).unwrap(),
                detail: None,
            })
            .collect();
        items.push(item("long", "boot-sequence.hbt", None));
        items.push(item("short", "boot.hbt", None));
        let rows = finder_rows(&items, "boot", None, UiLanguage::Korean);
        assert_eq!(rows.len(), FINDER_RESULTS_MAX + 1);
        assert_eq!(ids(&rows[..3]), ["short", "long", "s0"]);
        assert_eq!(rows[FINDER_RESULTS_MAX - 1].id.as_ref(), "s197");
        assert_eq!(
            rows[FINDER_RESULTS_MAX].disabled_reason.as_deref(),
            Some("외 52개")
        );
    }

    #[test]
    fn a_cut_list_has_its_last_row_whatever_matched_and_after_the_count() {
        let cut = OneLine::new("폴더의 항목이 너무 많아 일부만 훑음").unwrap();
        let items = many(FINDER_RESULTS_MAX + 1);
        // Nothing matches: the row is there, so the list never says that nothing matches.
        let rows = finder_rows(&items, "xyz", Some(&cut), UiLanguage::Korean);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label.as_ref(), "더 있음");
        assert_eq!(rows[0].disabled_reason.as_deref(), Some(cut.as_str()));
        // Both last rows: the count first.
        let rows = finder_rows(&items, "", Some(&cut), UiLanguage::Korean);
        assert_eq!(rows.len(), FINDER_RESULTS_MAX + 2);
        assert_eq!(
            rows[FINDER_RESULTS_MAX].disabled_reason.as_deref(),
            Some("외 1개")
        );
        assert_eq!(
            rows[FINDER_RESULTS_MAX + 1].disabled_reason.as_deref(),
            Some(cut.as_str())
        );
        assert_ne!(rows[FINDER_RESULTS_MAX].id, rows[FINDER_RESULTS_MAX + 1].id);
    }

    // --- the background run (48.4, 7) ----------------------------------------------------

    use crate::{FinderId, FinderSpec, PreparedLayout, Rect, Registry};
    use gpui::{EntityInputHandler, TestAppContext, VisualTestContext, px, size};
    use hbs_ui::UiAppearance;

    /// A shell with nothing registered, drawn once.
    fn bare(cx: &mut TestAppContext) -> (Entity<Shell>, VisualTestContext) {
        cx.update(|cx| {
            crate::keymap::bind_test_keys(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let prepared = PreparedLayout::prepare(None, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
        let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            Shell::new(Registry::default(), appearance, prepared, window, cx)
        });
        let shell = handle.root(cx).unwrap();
        let cx = VisualTestContext::from_window(handle.into(), cx);
        cx.run_until_parked();
        (shell, cx)
    }

    /// Whether a run is in flight, the query that waits, and what the picker shows.
    fn run_state(
        shell: &Entity<Shell>,
        cx: &mut VisualTestContext,
    ) -> (bool, Option<SharedString>, PickerContent) {
        cx.update(|_, cx| {
            let Some(Layer {
                kind: LayerKind::Finder(finder),
                ..
            }) = &shell.read(cx).layer
            else {
                panic!("a finder is shown");
            };
            (
                finder.running.is_some(),
                finder.waiting.clone(),
                finder.picker.read(cx).frame().content,
            )
        })
    }

    /// Types `text` at the caret of the finder's query field, without running any task.
    fn type_text(shell: &Entity<Shell>, cx: &mut VisualTestContext, text: &str) {
        cx.update(|window, cx| {
            let input = shell.read(cx).finder().unwrap().read(cx).input();
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, text, window, cx)
            });
        });
    }

    #[gpui::test]
    fn above_the_foreground_bound_one_run_goes_at_a_time_and_only_the_newest_query_waits(
        cx: &mut TestAppContext,
    ) {
        let (shell, mut cx) = bare(cx);
        let items: Arc<[FinderItem]> = many(FINDER_FOREGROUND_MAX + 1).into();
        let spec = FinderSpec {
            id: FinderId::new("test.finder").unwrap(),
            placeholder: OneLine::new("이름").unwrap(),
            empty: OneLine::new("없음").unwrap(),
            items,
            pending: false,
            incomplete: None,
        };
        cx.update(|window, cx| shell.update(cx, |shell, cx| shell.open_finder(spec, window, cx)))
            .unwrap();
        // The empty query runs in the background; nothing ran yet.
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, None, PickerContent::Searching)
        );
        // Two queries while it runs: the second takes the place of the first.
        type_text(&shell, &mut cx, "boot1");
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, Some("boot1".into()), PickerContent::Searching)
        );
        type_text(&shell, &mut cx, "2");
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, Some("boot12".into()), PickerContent::Searching)
        );
        // The first run's rows are late for the field; the waiting query runs and its rows
        // are shown. Nothing is left to run.
        cx.run_until_parked();
        assert_eq!(
            run_state(&shell, &mut cx),
            (false, None, PickerContent::Items)
        );
        // A new list during a run: the run's rows are of the old list and are dropped; the
        // current query runs again on the new list, where nothing matches it.
        type_text(&shell, &mut cx, "3");
        let other: Arc<[FinderItem]> = (0..=FINDER_FOREGROUND_MAX)
            .map(|i| FinderItem {
                id: format!("p{i}").into(),
                label: OneLine::new(format!("power{i}.hbt")).unwrap(),
                detail: None,
            })
            .collect();
        let id = FinderId::new("test.finder").unwrap();
        cx.update(|_, cx| {
            shell.update(cx, |shell, cx| {
                shell.set_finder_items(&id, other, false, None, cx)
            })
        })
        .unwrap();
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, Some("boot123".into()), PickerContent::Searching)
        );
        let picker = cx.update(|_, cx| shell.read(cx).finder().unwrap());
        let states = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = states.clone();
        let _observed = cx.update(|_, cx| {
            cx.observe(&picker, move |picker, cx| {
                sink.borrow_mut().push(picker.read(cx).frame().content)
            })
        });
        cx.run_until_parked();
        assert_eq!(
            run_state(&shell, &mut cx),
            (false, None, PickerContent::Empty)
        );
        // The rows of the old list, which match, were never shown.
        assert_eq!(*states.borrow(), [PickerContent::Empty]);
    }

    #[gpui::test]
    fn a_run_that_ends_after_its_picker_was_replaced_still_lets_the_next_list_run(
        cx: &mut TestAppContext,
    ) {
        let (shell, mut cx) = bare(cx);
        let id = FinderId::new("test.finder").unwrap();
        let spec = FinderSpec {
            id: id.clone(),
            placeholder: OneLine::new("이름").unwrap(),
            empty: OneLine::new("없음").unwrap(),
            items: many(FINDER_FOREGROUND_MAX + 1).into(),
            pending: false,
            incomplete: None,
        };
        cx.update(|window, cx| shell.update(cx, |shell, cx| shell.open_finder(spec, window, cx)))
            .unwrap();
        cx.run_until_parked();
        assert_eq!(
            run_state(&shell, &mut cx),
            (false, None, PickerContent::Items)
        );
        let set = |cx: &mut VisualTestContext, items: Arc<[FinderItem]>, pending: bool| {
            cx.update(|_, cx| {
                shell.update(cx, |shell, cx| {
                    shell.set_finder_items(&id, items, pending, None, cx)
                })
            })
            .unwrap();
        };
        // A new list: its run starts, and the rows of the earlier list stay for the same
        // query meanwhile.
        set(&mut cx, many(FINDER_FOREGROUND_MAX + 1).into(), false);
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, None, PickerContent::Items)
        );
        // Before that run ends the list becomes pending: the picker that shows rows is
        // replaced by one that says `찾는 중`.
        let old = cx.update(|_, cx| shell.read(cx).finder().unwrap());
        set(&mut cx, Arc::new([]), true);
        let new = cx.update(|_, cx| shell.read(cx).finder().unwrap());
        assert_ne!(old, new);
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, None, PickerContent::Searching)
        );
        // The run ends; its rows are of an earlier list and are dropped, and nothing runs.
        cx.run_until_parked();
        assert_eq!(
            run_state(&shell, &mut cx),
            (false, None, PickerContent::Searching)
        );
        // The next list runs and its rows are shown.
        set(&mut cx, many(FINDER_FOREGROUND_MAX + 1).into(), false);
        assert_eq!(
            run_state(&shell, &mut cx),
            (true, None, PickerContent::Searching)
        );
        cx.run_until_parked();
        assert_eq!(
            run_state(&shell, &mut cx),
            (false, None, PickerContent::Items)
        );
    }
}
