use super::*;
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentChoice {
    pub id: hbs_assist::AttachmentId,
    pub name: gpui::SharedString,
    pub redacted: bool,
    pub selected: bool,
    pub revision: Option<SharedString>,
    /// The keys a redacted copy leaves out, by name (FR-UXB-32); `None` when they could not be
    /// read. A whole-file attachment hides nothing.
    pub hidden: Option<Arc<[SharedString]>>,
    /// The step the attachment holds when it is a step range, not the whole file (FR-GAP-18,
    /// package FX-AI).
    pub step: Option<StepLabel>,
    /// The folder of a file of the open folder that no tab has open, relative to the open
    /// folder (empty for its root): its bytes are read from disk, not from a tab (FR-GAP-18).
    /// `None` for an open document.
    pub unopened: Option<SharedString>,
    /// What the attachment was taken from changed since (`낡음`): the document of a step range
    /// has another revision, or a tab opened the unopened file with other bytes. A stale
    /// attachment is not sent.
    pub stale: bool,
    /// The agent's copy the next request carries on with, when an earlier turn left changes in
    /// it that the review still proposes (package FX-AI2); `None` when the next request makes
    /// the copy from the document.
    pub carried: Option<CarriedCopy>,
}
/// The copy an earlier turn left, which the next request works on (package FX-AI2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedCopy {
    /// The turn of the conversation whose copy it is, counted from 1.
    pub turn: u64,
    /// The document changed since the copy's base revision (`낡음`): the next request says so
    /// before it goes, and sent again it makes the copy again from the document.
    pub stale: bool,
}
/// Where a step range is (FR-GAP-18): its test, its step and its lines, as the chip names them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepLabel {
    pub test: SharedString,
    /// `None` for a `step` line without a title.
    pub step: Option<SharedString>,
    /// The first and last line of the step's bytes, counted from 1.
    pub first: u32,
    pub last: u32,
}
impl AttachmentChoice {
    /// The step range in words (FR-GAP-18): `step 범위 · test <T> · step <S> · 줄 <a>–<b>`.
    /// The keywords `test` and `step` stay as written in the script (ux 0, O7). `None` for a
    /// whole file.
    pub fn step_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        let s = self.step.as_ref()?;
        let test = &s.test;
        let step = match &s.step {
            Some(title) => format!("step {title}"),
            None => lang.label("step (untitled)", "step (제목 없음)").to_owned(),
        };
        let lines = if s.first == s.last {
            hbs_ui::ui_format!(lang, "line {}", "{}줄", s.first)
        } else {
            hbs_ui::ui_format!(lang, "lines {}–{}", "{}–{}줄", s.first, s.last)
        };
        Some(hbs_ui::ui_format!(
            lang,
            "Step range · test {test} · {step} · {lines}",
            "step 범위 · test {test} · {step} · {lines}"
        ))
    }
    /// Which turn's copy the next request carries on with (package FX-AI2): `<k>턴의 사본` /
    /// `Copy of turn <k>`. `None` when the copy is made from the document.
    pub fn carried_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        let turn = self.carried?.turn;
        Some(hbs_ui::ui_format!(
            lang,
            "Copy of turn {turn}",
            "{turn}턴의 사본"
        ))
    }
    /// Whether the chip shows `낡음`: its source changed, or the copy it carries is stale.
    pub fn shows_stale(&self) -> bool {
        self.stale || self.carried.is_some_and(|c| c.stale)
    }
    /// That the file is read from disk, not from a tab (FR-GAP-18): `열지 않은 파일`, and its
    /// folder after ` · ` when it is not the open folder's root. `None` for an open document.
    pub fn unopened_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        let folder = self.unopened.as_ref()?;
        let words = lang.label("Unopened file", "열지 않은 파일");
        Some(if folder.is_empty() {
            words.to_owned()
        } else {
            format!("{words} · {folder}")
        })
    }
    /// The list's note for the attachment: attached (and how to remove it), the step range, the
    /// unopened file's folder, what a redacted copy hides, and `낡음`.
    fn detail_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        let mut parts = Vec::new();
        if self.selected {
            parts.push(
                lang.label("Attached · select to remove", "첨부됨 · 선택하여 제거")
                    .to_owned(),
            );
        }
        parts.extend(self.step_text(lang));
        parts.extend(self.unopened_text(lang));
        // One word for one thing: the chip and the list both say what is hidden
        // (FR-UXB-32).
        if !self.selected
            && let Some(hidden) = self.hidden_text(lang)
        {
            parts.push(hbs_ui::ui_format!(
                lang,
                "Redacted copy · {hidden}",
                "가린 사본 · {hidden}"
            ));
        }
        if self.stale {
            parts.push(word(lang, hbs_assist::StatusWord::Stale).to_owned());
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
    /// What the copy hides, in one word for the panel and the list (FR-UXB-32): `가린 필드 ·
    /// <keys>`, `가린 필드 · 알 수 없음` when the keys could not be read, `None` for a whole file.
    pub fn hidden_text(&self, lang: hbs_ui::UiLanguage) -> Option<String> {
        if !self.redacted {
            return None;
        }
        let keys = match self.hidden.as_deref() {
            Some([]) => lang.label("None", "없음").to_owned(),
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
    /// The chips above the input: what the next request sends, as the assembly last gave them.
    pub fn attached(&self) -> &[AttachmentChoice] {
        &self.chips
    }
    pub fn attachment_labels(&mut self, chosen: Vec<AttachmentChoice>, cx: &mut Context<Self>) {
        self.chips = chosen.into();
        self.prepare_chip_strip(cx);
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
                let note = c.detail_text(lang);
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
