use super::*;
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};
#[derive(Clone, Debug)]
pub struct AttachmentChoice {
    pub id: hbs_assist::AttachmentId,
    pub name: gpui::SharedString,
    pub redacted: bool,
    pub selected: bool,
    pub revision: Option<SharedString>,
    /// The keys a redacted copy leaves out, by name (FR-UXB-32); `None` when they could not be
    /// read. A whole-file attachment hides nothing.
    pub hidden: Option<Arc<[SharedString]>>,
}
impl AttachmentChoice {
    /// What the copy hides, in one word for the panel and the list (FR-UXB-32): `가린 필드 ·
    /// <keys>`, `가린 필드 · 알 수 없음` when the keys could not be read, `None` for a whole file.
    pub fn hidden_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        if !self.redacted {
            return None;
        }
        let keys = match self.hidden.as_deref() {
            Some(keys) if keys.is_empty() => lang.label("None", "없음").to_owned(),
            Some(keys) => keys
                .iter()
                .map(|k| k.as_ref())
                .collect::<Vec<_>>()
                .join(", "),
            None => word(lang, hbs_assist::StatusWord::Unknown).to_owned(),
        };
        Some(hbs_ui::ui_format!(
            lang,
            "Hidden fields · {keys}",
            "가린 필드 · {keys}"
        ))
    }
}
pub(super) struct AttachPicker {
    pub picker: Entity<Picker>,
    rows: Arc<[AttachmentChoice]>,
    ids: Vec<hbs_assist::AttachmentId>,
}
impl ConversationPanel {
    pub fn offered_attachments(&self) -> Option<&[AttachmentChoice]> {
        self.attachment_picker.as_ref().map(|p| p.rows.as_ref())
    }
    pub fn attachment_labels(&mut self, chosen: Vec<AttachmentChoice>, cx: &mut Context<Self>) {
        self.chips = chosen.into();
        cx.notify();
    }
    pub fn attachment_choices(
        &mut self,
        rows: Arc<[AttachmentChoice]>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.frame(cx).phase, Phase::Ready(_)) {
            return;
        }
        let look = self.appearance.clone();
        let lang = look.read(cx).snapshot().language;
        let picker = cx.new(|cx| {
            Picker::new(
                look,
                lang.label("Choose an attachment", "첨부 선택"),
                lang.label("No matching documents", "일치하는 문서 없음"),
                8,
                window,
                cx,
            )
        });
        cx.subscribe_in(&picker, window, |this: &mut Self, p, event, w, cx| {
            if !this
                .attachment_picker
                .as_ref()
                .is_some_and(|o| o.picker == *p)
            {
                return;
            }
            match event {
                PickerEvent::Confirmed { index, .. } => {
                    if let Some(id) = this
                        .attachment_picker
                        .as_ref()
                        .and_then(|o| o.ids.get(*index))
                        .copied()
                    {
                        cx.emit(ConversationAction::ToggleAttachment(id));
                    }
                    this.attachment_picker = None;
                    this.buttons[3].focus(w, cx);
                }
                PickerEvent::RenderFailed(reason) => {
                    cx.emit(ConversationAction::InputRefused(reason.clone()))
                }
                PickerEvent::QueryChanged(q) => this.filter_attachments(q, cx),
                PickerEvent::Dismissed => {
                    this.attachment_picker = None;
                    this.buttons[3].focus(w, cx);
                }
                PickerEvent::Rejected(e) => cx.emit(ConversationAction::Rejected(
                    crate::ConversationRefusal::Input(*e),
                )),
            }
            cx.notify();
        })
        .detach();
        self.attachment_picker = Some(AttachPicker {
            picker: picker.clone(),
            rows,
            ids: vec![],
        });
        self.filter_attachments("", cx);
        picker.focus_handle(cx).focus(window, cx);
        cx.notify();
    }
    pub(super) fn translate_attachments(
        &mut self,
        lang: hbs_ui::UiLanguage,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = &self.attachment_picker else {
            return;
        };
        let q = p.picker.read(cx).input().read(cx).value().to_owned();
        p.picker.update(cx, |picker, cx| {
            picker.set_labels(
                lang.label("Choose an attachment", "첨부 선택"),
                lang.label("No matching documents", "일치하는 문서 없음"),
                w,
                cx,
            )
        });
        self.filter_attachments(&q, cx);
    }
    fn filter_attachments(&mut self, q: &str, cx: &mut Context<Self>) {
        let Some(p) = &mut self.attachment_picker else {
            return;
        };
        let lang = self.appearance.read(cx).snapshot().language;
        let mut ids = Vec::new();
        let items = p
            .rows
            .iter()
            .filter_map(|c| {
                let m = match_label(q, &c.name)?;
                ids.push(c.id);
                // One word for one thing: the chip and the list both say what is hidden
                // (FR-UXB-32).
                let note = if c.selected {
                    Some(
                        lang.label("Attached · select to remove", "첨부됨 · 선택하여 제거")
                            .to_owned(),
                    )
                } else {
                    c.hidden_text(lang).map(|hidden| {
                        hbs_ui::ui_format!(
                            lang,
                            "Redacted copy · {hidden}",
                            "가린 사본 · {hidden}"
                        )
                    })
                };
                Some(PickerItem {
                    id: c.id.0.to_string().into(),
                    label: c.name.clone(),
                    detail: note.map(Into::into),
                    hint: None,
                    matches: m.ranges,
                    disabled_reason: None,
                })
            })
            .collect();
        match p.picker.update(cx, |v, cx| v.set_items(q, items, cx)) {
            Ok(true) => p.ids = ids,
            Ok(false) => {}
            Err(e) => {
                p.ids.clear();
                cx.emit(ConversationAction::Rejected(
                    crate::ConversationRefusal::Picker(e),
                ));
            }
        }
    }
}
