//! Only the failures of the record, and the next and the previous failure (FX-RES, judgment 97;
//! FR-UXB-33). A failure is a result row whose verdict is 실패, 판정 불가, 오류 or 중단, or a
//! cause row (`record::failing`). The record's rows are made once; showing only the failures
//! gives the tree the same rows through a list of the kept ones, so nothing is made again.
use super::*;
use hbs_ui::UiPhrase;

/// The record has no failure to go to.
const NO_FAILURE: UiPhrase = UiPhrase::new("No failure in the record", "기록에 실패 없음");
/// No failure after the selected row.
const NO_NEXT: UiPhrase = UiPhrase::new("No next failure", "다음 실패 없음");
/// No failure before the selected row.
const NO_PREVIOUS: UiPhrase = UiPhrase::new("No previous failure", "이전 실패 없음");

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
    /// Selects the next or the previous failure in the record's rows and brings it into view;
    /// Enter on it then goes to its line, as on any result row.
    pub(super) fn go_to_failure(
        &mut self,
        forward: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), ResultsViewError> {
        let lang = self.language;
        let target = self
            .failure_target(forward)
            .map_err(|reason| ResultsViewError::Unavailable(reason.text(lang).into()))?;
        let id = self.rows_data.id_of(target);
        self.rows
            .update(cx, |tree, cx| tree.select(&id, cx))
            .map_err(|e| ResultsViewError::Unavailable(e.message_in(lang).into()))?;
        // The tree's `Selected` comes later; the next move starts here now.
        self.row_selected = Some(target);
        cx.notify();
        Ok(())
    }
    /// The row of buttons over the record (FX-RES): the deletion of the selected or the marked
    /// records, then for a shown record only failures, the previous and the next failure, the
    /// export as JUnit XML, CSV or line CSV (FX-MEAS2), and the record walk's buttons; one row
    /// that wraps, so that the rows keep their place.
    pub(super) fn action_row(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let lang = self.language;
        let remove = self.remove_button(cx);
        if remove.is_none() && self.record.is_none() {
            return None;
        }
        let mut row = div().flex().flex_wrap().children(remove);
        if self.record.is_some() {
            row = row
                .child(
                    self.action_button(
                        crate::RecordAction::FailuresOnly,
                        "record-failures-only",
                        lang.label("Failures only", "실패만 보기"),
                        cx,
                    )
                    .selected(self.failures_only),
                )
                .child(self.action_button(
                    crate::RecordAction::PreviousFailure,
                    "record-previous-failure",
                    // Not the words of the reason `앞의 실패` / `Previous failure` (FX-UI3).
                    lang.label("Previous failure row", "이전 실패"),
                    cx,
                ))
                .child(self.action_button(
                    crate::RecordAction::NextFailure,
                    "record-next-failure",
                    lang.label("Next failure row", "다음 실패"),
                    cx,
                ))
                .child(self.action_button(
                    crate::RecordAction::ExportJunit,
                    "record-export-junit",
                    lang.label("Export JUnit XML", "JUnit XML로 내보내기"),
                    cx,
                ))
                .child(self.action_button(
                    crate::RecordAction::ExportCsv,
                    "record-export-csv",
                    lang.label("Export CSV", "CSV로 내보내기"),
                    cx,
                ))
                // FX-MEAS2: the line report of `hbs export --format csv-lines`.
                .child(self.action_button(
                    crate::RecordAction::ExportLines,
                    "record-export-lines",
                    lang.label("Export line CSV", "줄 단위 CSV로 내보내기"),
                    cx,
                ))
                .children(self.walk_buttons(cx));
        }
        Some(row.into_any_element())
    }
    /// With only failures shown, the line that says how many rows of how many are shown.
    pub(super) fn failures_line(&self) -> Option<gpui::AnyElement> {
        let lang = self.language;
        let items = &self.rows_data;
        if !self.failures_only || items.shown.is_none() {
            return None;
        }
        let (kept, total) = (items.kept.len(), items.items.len());
        let text = hbs_ui::ui_format!(
            lang,
            "Failures only · {kept} of {total} rows",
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
