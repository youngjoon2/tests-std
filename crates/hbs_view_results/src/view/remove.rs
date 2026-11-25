//! Confirmation holds the inspected filesystem selection, tied to this viewer's generation.
//!
//! FX-RES (judgment 97 4): records marked in the history (Ctrl and Shift with a press or a list
//! key) are deleted after one confirmation that counts them and their size and names the ones
//! left out and why: the record of the running run, a folder not listed as a run or one that
//! cannot be inspected. Only run folders are deleted, and the answer names each one that was not
//! and why. The record this view has open is deleted with the others when it is marked, and the
//! view closes it, as the deletion of the one selected record does (FX-UI2e, FX-RES request 3):
//! the marks' line and the confirmation say so.
use super::*;
use crate::{RecordAction, RemovalPrompt};
use gpui::SharedString;
use hbs_ui::UiPhrase;

/// The record the results view has open is among the marked ones: it is deleted and closed.
const OPEN_CLOSED: UiPhrase = UiPhrase::new(
    "The record open in the results view is deleted and closed too",
    "결과 보기가 연 기록도 지우고 닫음",
);
/// The answer of a deletion of marked records that deleted the record the view had open.
const OPEN_DELETED: UiPhrase = UiPhrase::new(
    "The record open in the results view was closed",
    "결과 보기가 연 기록을 닫음",
);
/// How many left-out or undeleted records a confirmation or an answer names; the rest are
/// counted.
const NAMED_MAX: usize = 8;

/// A record and why it is not deleted, in both languages.
type LeftOut = (Arc<Path>, [String; 2]);

/// `list` as `<folder>: <reason>; …` in `lang`, the first [`NAMED_MAX`] named and the rest
/// counted.
fn named(lang: hbs_ui::UiLanguage, list: &[LeftOut]) -> String {
    let at = lang.select(0, 1);
    let mut parts: Vec<String> = list
        .iter()
        .take(NAMED_MAX)
        .map(|(folder, why)| format!("{}: {}", folder.display(), why[at]))
        .collect();
    let more = list.len().saturating_sub(NAMED_MAX);
    if more > 0 {
        parts.push(hbs_ui::ui_format!(lang, "{more} more", "외 {more}건"));
    }
    parts.join("; ")
}

/// A model refusal in both languages.
fn both(error: &hbs_runs::RunError) -> [String; 2] {
    [
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    ]
    .map(|lang| error.reason_in(lang))
}

impl EventEmitter<RemovalPrompt> for ResultsView {}
impl ResultsView {
    pub(super) fn remove_button(&self, cx: &mut Context<Self>) -> Option<hbs_ui::Button> {
        let lang = self.language;
        if self.wanted.is_none() && self.marked.is_empty() {
            return None;
        }
        let label: SharedString = if self.marked.is_empty() {
            lang.label("Delete selected record", "선택한 기록 삭제")
                .into()
        } else {
            let n = self.marked.len();
            hbs_ui::ui_format!(lang, "Delete {n} marked records", "고른 기록 {n}개 삭제").into()
        };
        Some(self.action_button(RecordAction::Remove, "remove-record", label, cx))
    }
    /// The line that counts the marked history records and their size (FX-RES), when rows are
    /// marked.
    pub(super) fn marks_line(&self) -> Option<gpui::AnyElement> {
        let text = self.frame.marks.clone()?;
        hbs_ui::StatusLabel::new(
            text,
            Icon::Info,
            hbs_ui::StatusTone::Info,
            self.appearance.clone(),
        )
        .ok()
        .map(IntoElement::into_any_element)
    }
    /// Reads the history's marks again: which entries are marked, how many, and their size as
    /// the history read it. A size the history could not read is not added in: it is counted
    /// as unknown.
    pub(super) fn update_marks(&mut self, cx: &mut Context<Self>) {
        let lang = self.language;
        let entries = self
            .displayed_history
            .clone()
            .unwrap_or_else(|| Arc::from([]));
        let marked: Arc<[usize]> = self
            .history
            .read(cx)
            .marked()
            .iter()
            .filter_map(|id| self.history_rows.position(id))
            .filter(|at| *at < entries.len())
            .collect();
        let folders: Arc<[Arc<Path>]> = marked
            .iter()
            .map(|at| entries[*at].folder.clone())
            .collect();
        self.frame.marks = (!marked.is_empty()).then(|| {
            let n = marked.len();
            let mut known = 0u64;
            let mut unknown = 0usize;
            for at in marked.iter() {
                match &entries[*at].owned_bytes {
                    Ok(bytes) => known = known.saturating_add(*bytes),
                    Err(_) => unknown += 1,
                }
            }
            let mut text = if unknown == 0 {
                hbs_ui::ui_format!(
                    lang,
                    "{n} records marked · {known} B",
                    "고른 기록 {n}개 · {known} B"
                )
            } else {
                hbs_ui::ui_format!(
                    lang,
                    "{n} records marked · known size {known} B · size unknown {unknown}",
                    "고른 기록 {n}개 · 알 수 있는 크기 {known} B · 크기 알 수 없음 {unknown}개"
                )
            };
            if folders
                .iter()
                .any(|folder| self.wanted.as_ref() == Some(folder))
            {
                text.push_str(&format!(" · {}", OPEN_CLOSED.text(lang)));
            }
            text.into()
        });
        self.frame.marked = folders;
        self.marked = marked;
        cx.notify();
    }
    pub fn ask_removal(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        if !self.marked.is_empty() {
            return self.ask_removals(cx);
        }
        let lang = self.language;
        let error = |s: &str| ResultsViewError::Unavailable(s.into());
        if self.selecting_removal || self.removal.is_some() || self.removals.is_some() {
            return Err(error(
                lang.label("Awaiting deletion confirmation", "삭제 확인 중"),
            ));
        }
        let folder = self
            .wanted
            .clone()
            .ok_or_else(|| error(lang.label("No record selected", "고른 기록 없음")))?;
        let generation = self.generation;
        let task = self
            .services
            .runs
            .update(cx, |runs, cx| runs.select_removal(&folder, cx))
            .map_err(ResultsViewError::Run)?;
        self.selecting_removal = true;
        cx.spawn(async move |view, cx| {
            let selected = task.await;
            let _ = view.update(cx, |v, cx| {
                if v.generation != generation || v.wanted.as_ref() != Some(&folder) {
                    return;
                }
                v.selecting_removal = false;
                let selected = match selected {
                    Ok(s) => s,
                    Err(e) => {
                        v.notice(
                            e.message_in(lang.select(
                                hbs_schema::language::Language::English,
                                hbs_schema::language::Language::Korean,
                            )),
                            cx,
                        );
                        return;
                    }
                };
                let size = match selected.owned_bytes() {
                    Ok(n) => n,
                    Err(e) => {
                        v.notice(
                            e.message_in(lang.select(
                                hbs_schema::language::Language::English,
                                hbs_schema::language::Language::Korean,
                            )),
                            cx,
                        );
                        return;
                    }
                };
                let detail = hbs_ui::ui_format!(
                    lang,
                    "{} UTC · {} B when selected · {}",
                    "{} UTC · 선택 당시 {} B · {}",
                    selected.started_utc(),
                    size,
                    folder.display()
                );
                let spec = hbs_ui::modal::ModalSpec::new(
                    lang.label("Delete run record", "실행 기록 삭제").into(),
                    lang.label(
                        "Delete this run record and its attachments?",
                        "이 실행 기록과 그 첨부를 삭제할까요?",
                    )
                    .into(),
                    Some(detail.into()),
                    vec![
                        lang.label("Cancel", "취소").into(),
                        lang.label("Delete", "삭제").into(),
                    ],
                    0,
                    0,
                );
                let spec = match spec {
                    Ok(s) => s,
                    Err(e) => {
                        v.notice(e.text_in(lang).to_owned(), cx);
                        return;
                    }
                };
                let Some(id) = v.next_prompt_id("hbstudio.remove-record") else {
                    v.notice(
                        lang.label(
                            "Deletion confirmation IDs exhausted",
                            "삭제 확인 번호를 모두 사용함",
                        )
                        .into(),
                        cx,
                    );
                    return;
                };
                v.removal = Some((id.clone(), selected));
                cx.emit(RemovalPrompt { id, spec });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    /// The deletion of the marked history records: the model checks and inspects them on the
    /// background executor, and one question counts the ones it can delete and their size when
    /// inspected, names the ones left out, and says when the record this view has open is among
    /// them (it is deleted and closed).
    fn ask_removals(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let lang = self.language;
        if self.selecting_removal || self.removal.is_some() || self.removals.is_some() {
            return Err(ResultsViewError::Unavailable(
                lang.label("Awaiting deletion confirmation", "삭제 확인 중")
                    .into(),
            ));
        }
        let asked = self.frame.marked.to_vec();
        let task = self
            .services
            .runs
            .update(cx, |runs, cx| runs.select_removals(&asked, cx));
        self.selecting_removal = true;
        cx.spawn(async move |view, cx| {
            let selected = task.await;
            let _ = view.update(cx, |v, cx| v.removals_selected(selected, cx));
        })
        .detach();
        cx.notify();
        Ok(())
    }
    fn removals_selected(&mut self, selected: hbs_runs::SelectedRemovals, cx: &mut Context<Self>) {
        let lang = self.language;
        self.selecting_removal = false;
        let mut left_out: Vec<LeftOut> = selected
            .excluded
            .iter()
            .map(|(folder, error)| (folder.clone(), both(error)))
            .collect();
        // A record whose size cannot be read is not deleted: the question says what it deletes.
        let mut chosen = Vec::new();
        let mut size = 0u64;
        for record in selected.chosen {
            match record.owned_bytes() {
                Ok(bytes) => {
                    size = size.saturating_add(bytes);
                    chosen.push(record);
                }
                Err(error) => left_out.push((Arc::from(record.folder()), both(&error))),
            }
        }
        if chosen.is_empty() {
            let reason = lang.label("No record can be deleted", "지울 수 있는 기록 없음");
            let text = hbs_ui::ui_format!(
                lang,
                "Unavailable ({reason}) · {}",
                "쓸 수 없음({reason}) · {}",
                named(lang, &left_out)
            );
            self.notice(text, cx);
            return;
        }
        let n = chosen.len();
        let open = self
            .wanted
            .as_ref()
            .is_some_and(|open| chosen.iter().any(|record| record.folder() == open.as_ref()));
        let detail = |lang: hbs_ui::UiLanguage| -> SharedString {
            let mut text = hbs_ui::ui_format!(lang, "{size} B when selected", "선택 당시 {size} B");
            if open {
                text.push_str(&format!(" · {}", OPEN_CLOSED.text(lang)));
            }
            if !left_out.is_empty() {
                let k = left_out.len();
                text.push_str(&hbs_ui::ui_format!(
                    lang,
                    " · {k} left out: {}",
                    " · 빠짐 {k}개: {}",
                    named(lang, &left_out)
                ));
            }
            text.into()
        };
        let both_languages = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            ["Delete run records".into(), "실행 기록 삭제".into()],
            both_languages.map(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Delete {n} run records and their attachments?",
                    "실행 기록 {n}개와 그 첨부를 삭제할까요?"
                )
                .into()
            }),
            Some(both_languages.map(detail)),
            vec![
                ["Cancel".into(), "취소".into()],
                ["Delete".into(), "삭제".into()],
            ],
            0,
            0,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(e) => {
                self.notice(e.text_in(lang).to_owned(), cx);
                return;
            }
        };
        let Some(id) = self.next_prompt_id("hbstudio.remove-records") else {
            self.notice(
                lang.label(
                    "Deletion confirmation IDs exhausted",
                    "삭제 확인 번호를 모두 사용함",
                )
                .into(),
                cx,
            );
            return;
        };
        self.removals = Some((id.clone(), chosen));
        cx.emit(RemovalPrompt { id, spec });
        cx.notify();
    }
    /// What the model answered for a deletion of several records: how many were deleted, and
    /// each one that was not with why. When the record this view has open was deleted, the view
    /// closes it, as after the deletion of the one selected record, and says so.
    pub(super) fn removals_finished(
        &mut self,
        results: &[(Arc<Path>, Result<(), hbs_runs::RunError>)],
        cx: &mut Context<Self>,
    ) {
        let lang = self.language;
        let deleted = results.iter().filter(|(_, answer)| answer.is_ok()).count();
        let failed: Vec<LeftOut> = results
            .iter()
            .filter_map(|(folder, answer)| Some((folder.clone(), both(answer.as_ref().err()?))))
            .collect();
        let mut text =
            hbs_ui::ui_format!(lang, "{deleted} records deleted", "기록 {deleted}개 삭제함");
        let open = self.wanted.as_ref().is_some_and(|open| {
            results
                .iter()
                .any(|(folder, answer)| folder == open && answer.is_ok())
        });
        if open {
            self.clear_record(cx);
            text.push_str(&format!(" · {}", OPEN_DELETED.text(lang)));
        }
        if failed.is_empty() {
            self.message_icon = Icon::Info;
            self.frame.message = Some(text.into());
            cx.notify();
            return;
        }
        let m = failed.len();
        text.push_str(&hbs_ui::ui_format!(
            lang,
            " · {m} not deleted: {}",
            " · {m}개 삭제하지 못함: {}",
            named(lang, &failed)
        ));
        self.notice(text, cx);
    }
    /// The answer to a question of this view: a deletion's confirmation or a question of an
    /// export (FX-RES). `false` for a question that is not this view's.
    pub fn removal_answer(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
        if self.export_answer(id, choice, cx) {
            return true;
        }
        if let Some((_, chosen)) = self.removals.take_if(|(key, _)| key.as_ref() == id) {
            if choice == 1
                && let Err(e) = self
                    .services
                    .runs
                    .update(cx, |r, cx| r.confirm_removals(chosen, cx))
            {
                self.notice(e.message_in(crate::model_language(self.language)), cx);
            }
            cx.notify();
            return true;
        }
        let Some((_, selected)) = self.removal.take_if(|(key, _)| key.as_ref() == id) else {
            return false;
        };
        if choice == 1
            && self.wanted.as_deref() == Some(selected.folder())
            && let Err(e) = self
                .services
                .runs
                .update(cx, |r, cx| r.confirm_removal(selected, cx))
        {
            self.notice(
                e.message_in(self.language.select(
                    hbs_schema::language::Language::English,
                    hbs_schema::language::Language::Korean,
                )),
                cx,
            );
        }
        cx.notify();
        true
    }
}
