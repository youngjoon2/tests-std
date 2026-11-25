//! Confirmation holds the inspected filesystem selection, tied to this viewer's generation.
use super::*;
use crate::RemovalPrompt;
use gpui::SharedString;
impl EventEmitter<RemovalPrompt> for ResultsView {}
impl ResultsView {
    pub(super) fn remove_button(&self, cx: &mut Context<Self>) -> Option<hbs_ui::Button> {
        let lang = self.language;
        let folder = self.wanted.clone()?;
        let generation = self.generation;
        let view = cx.weak_entity();
        Some(
            hbs_ui::Button::new(
                "remove-record",
                lang.label("Delete selected record", "선택한 기록 삭제"),
                &self.actions[6],
                self.appearance.clone(),
            )
            .unavailable(self.button_reason(crate::RecordAction::Remove))
            .on_activate(move |_, cx| {
                let _ = view.update(cx, |v, cx| {
                    if v.generation == generation
                        && v.wanted.as_ref() == Some(&folder)
                        && let Err(e) = v.perform(crate::RecordAction::Remove, cx)
                    {
                        v.notice(e.text_in(lang), cx);
                    }
                });
            }),
        )
    }
    pub fn ask_removal(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError> {
        let lang = self.language;
        let error = |s: &str| ResultsViewError::Unavailable(s.into());
        if self.selecting_removal || self.removal.is_some() {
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
                let Some(next) = v.next_prompt.checked_add(1) else {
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
                v.next_prompt = next;
                let id: SharedString = format!("hbstudio.remove-record.{next}").into();
                v.removal = Some((id.clone(), selected));
                cx.emit(RemovalPrompt { id, spec });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    pub fn removal_answer(&mut self, id: &str, choice: usize, cx: &mut Context<Self>) -> bool {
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
