//! Only the failures of the record, and the next and the previous failure (FX-RES, judgment 97;
//! FR-UXB-33). A failure is a result row whose verdict is 실패, 판정 불가, 오류 or 중단, or a
//! cause row (`record::failing`). The record's rows are made once; showing only the failures
//! gives the tree the same rows through a list of the kept ones, so nothing is made again.
use super::*;
use hbs_ui::UiPhrase;

/// The record has no failure to go to.
const NO_FAILURE: UiPhrase = UiPhrase::new("no failure in the record", "기록에 실패 없음");
/// No failure after the selected row.
const NO_NEXT: UiPhrase = UiPhrase::new("no next failure", "다음 실패 없음");
/// No failure before the selected row.
const NO_PREVIOUS: UiPhrase = UiPhrase::new("no previous failure", "이전 실패 없음");

impl ResultsView {
    /// Shows only the failures, or every row again. The selected row stays selected when it is
    /// shown.
    pub(super) fn toggle_failures_only(&mut self, cx: &mut Context<Self>) {
        self.failures_only = !self.failures_only;
        let items = Items::clone(&self.rows_data);
        self.set_rows(items, cx);
    }
    /// The item of the failure after (`forward`) or before the selected record row; from no
    /// selection, the first or the last failure. Why there is none.
    pub(super) fn failure_target(&self, forward: bool) -> Result<usize, UiPhrase> {
        let failures = &self.rows_data.failures;
        if failures.is_empty() {
            return Err(NO_FAILURE);
        }
        let target = match (forward, self.row_selected) {
            (true, None) => failures.first(),
            (false, None) => failures.last(),
            (true, Some(at)) => failures.get(failures.partition_point(|f| *f <= at)),
            (false, Some(at)) => failures[..failures.partition_point(|f| *f < at)].last(),
        };
        target
            .copied()
            .ok_or(if forward { NO_NEXT } else { NO_PREVIOUS })
    }
    /// Selects the next or the previous failure in the record's rows, brings it into view and
    /// goes to its line as Enter on it does (contract change UXR-C2, `ux.md` 7 「판정 행과 실패
    /// 훑기」): the source's line when the record's line is `같음` or `옮겨짐` in the document now,
    /// else the row stays selected and the notice says why. It stops at the ends.
    pub(super) fn go_to_failure(
        &mut self,
        forward: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        let target = self.failure_target(forward).map_err(|reason| {
            ResultsViewError::Unavailable(crate::said(|lang| reason.text(lang).to_owned()))
        })?;
        let id = self.rows_data.id_of(target);
        if self.rows_data.position(&id).is_none() {
            let mut items = (*self.rows_data).clone();
            let mut at = items.items[target].parent;
            while let Some(i) = at {
                items.folded.remove(&i);
                at = items.items[i].parent;
            }
            items.filter(self.failures_only);
            self.rows_data = Rc::new(items);
            self.rows
                .update(cx, |tree, cx| tree.set_source(self.rows_data.clone(), cx));
        }
        self.rows
            .update(cx, |tree, cx| tree.select(&id, cx))
            .map_err(|e| ResultsViewError::Unavailable(crate::said(|lang| e.message_in(lang))))?;
        // The tree's `Selected` comes later; the next move starts here now.
        self.row_selected = Some(target);
        let item = &self.rows_data.items[target];
        let row = match (item.result, item.cause, item.unrun) {
            (Some(i), _, _) => Some(crate::record::RowRef::Result(i)),
            (None, Some(i), _) => Some(crate::record::RowRef::Cause(i)),
            (None, None, Some(i)) => Some(crate::record::RowRef::Unrun(i)),
            (None, None, None) => None,
        };
        if let Some(row) = row
            && let Err(e) = self.follow(row, cx)
        {
            self.notice(|lang| e.text_in(lang), cx);
        }
        cx.notify();
        Ok(())
    }
    /// The record toolbar: the filter and failure navigation, then export (review L10). The
    /// record walk's buttons are in the walk band under the header (`walk_band`); every one of
    /// these is also in the panel's More menu (`more_actions`), so a narrow header hides none.
    pub(super) fn action_row(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let lang = self.language;
        let style = self.appearance.read(cx).snapshot();
        let separator = |name: &'static str| {
            div()
                .debug_selector(move || name.into())
                .flex_shrink_0()
                .w(gpui::px(style.metrics.line()))
                .h(gpui::px(style.metrics.icon_size()))
                .bg(style.theme.color(hbs_ui::theme::Token::BorderVariant))
        };
        let mut row = style.header_tools();
        {
            row = row
                .child(
                    self.action_button(
                        crate::RecordAction::FailuresOnly,
                        "record-failures-only",
                        lang.label("Failures only", "실패만 보기"),
                        cx,
                    )
                    .tooltip_label(self.failures_only_tooltip())
                    .selected(self.failures_only),
                )
                .child(
                    self.action_button(
                        crate::RecordAction::PreviousFailure,
                        "record-previous-failure",
                        // Not the words of the reason `앞의 실패` / `Previous failure` (FX-UI3).
                        lang.label("Previous failure row", "이전 실패"),
                        cx,
                    )
                    .icon_only(Icon::UpArrow),
                )
                .child(
                    self.action_button(
                        crate::RecordAction::NextFailure,
                        "record-next-failure",
                        lang.label("Next failure row", "다음 실패"),
                        cx,
                    )
                    .icon_only(Icon::DownArrow),
                )
                .child(separator("results-before-export"))
                .child(
                    div()
                        .flex()
                        .debug_selector(|| "results-export".into())
                        .map(|row| {
                            if self
                                .action_reason(crate::RecordAction::ExportJunit)
                                .is_some()
                            {
                                row.child(self.action_button(
                                    crate::RecordAction::ExportJunit,
                                    "record-export",
                                    lang.label("Export", "내보내기"),
                                    cx,
                                ))
                            } else {
                                row.child(self.export_menu.clone())
                            }
                        }),
                );
        }
        Some(row.into_any_element())
    }
    /// The walk band under the header (review L10): the record walk's buttons and where the
    /// walk stands, one line in the region's start line.
    pub(super) fn walk_band(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .debug_selector(|| "results-walk-band".into())
            .flex()
            .flex_shrink_0()
            .items_center()
            .min_w_0()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .px(style.metrics.start_line())
            .border_b_1()
            .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
            .children(self.walk_buttons(cx))
            .children(self.position_line().map(|words| {
                div()
                    .debug_selector(|| "results-position".into())
                    .min_w_0()
                    .ml(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    .child(hbs_ui::painted_text(words).truncate())
            }))
            .into_any_element()
    }
    /// The tooltip of [실패만 보기] (package UXR-RUN2, `ux.md` 7 「판정 행과 실패 훑기」): the
    /// verdict words of the rows it keeps, from the one list of failures (`record::FAILING`), in
    /// the window's language.
    pub fn failures_only_tooltip(&self) -> gpui::SharedString {
        let lang = self.language;
        let model = crate::model_language(lang);
        let kept = crate::record::FAILING
            .iter()
            .map(|kind| hbs_runs::verdict_word_in(model, *kind))
            .collect::<Vec<_>>()
            .join(", ");
        hbs_ui::ui_format!(
            lang,
            "Failures only · Verdicts kept: {kept}",
            "실패만 보기 · 남기는 판정: {kept}"
        )
        .into()
    }
    /// With only failures shown, the line that says how many rows of how many are shown.
    pub(super) fn failures_line(&self) -> Option<gpui::AnyElement> {
        let lang = self.language;
        let items = &self.rows_data;
        if !self.failures_only || items.shown.is_none() {
            return None;
        }
        let (kept, total) = (items.kept.len(), items.items.len());
        let rows = hbs_ui::english_noun(total, "row", "rows");
        let text = hbs_ui::ui_format!(
            lang,
            "Failures only · {kept} of {total} {rows}",
            "실패만 보기 · 전체 {total}행 중 {kept}행"
        );
        hbs_ui::StatusLabel::new(
            text,
            Icon::Info,
            hbs_ui::StatusTone::Info,
            self.appearance.clone(),
        )
        .ok()
        .map(IntoElement::into_any_element)
    }
}
