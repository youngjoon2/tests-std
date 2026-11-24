//! Each row is one selectable semantic fragment of the worker's review.
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, Render, Window,
    actions, div, prelude::*,
};
use hbs_assist::{Assist, AssistEvent, ReviewSnapshot};
use hbs_ui::list::{ListSelection, VirtualList};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope};
use std::sync::Arc;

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
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-y", AcceptCurrent, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-z", RejectCurrent, Some(CONTEXT)),
        KeyBinding::new("shift-alt-y", AcceptAll, Some(CONTEXT)),
        KeyBinding::new("shift-alt-z", RejectAll, Some(CONTEXT)),
        KeyBinding::new("escape", CancelConfirmation, Some(CONTEXT)),
    ]);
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
}
pub struct ReviewPanel {
    painted: hbs_ui::TextFrame,
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    list: Entity<VirtualList>,
    buttons: [FocusHandle; 6],
    focus: FocusHandle,
    confirmation: Option<(Arc<ReviewSnapshot>, usize)>,
}
impl EventEmitter<ReviewAction> for ReviewPanel {}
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
        let list = cx.new(|cx| {
            VirtualList::new(
                model.read(cx).review().rows.len(),
                "",
                appearance.clone(),
                0,
                move |i, style, _, cx| {
                    let current = source.read(cx).review();
                    let Some(row) = current.rows.get(i) else {
                        return div().into_any_element();
                    };
                    let mut label = div().child(row.name.clone());
                    if let Some((note, _)) = row.notes.first() {
                        label = label.child(style.language.label(note.english, note.korean));
                    }
                    label.into_any_element()
                },
                cx,
            )
        });
        cx.subscribe(&model, |this: &mut Self, _, event, cx| {
            if matches!(event, AssistEvent::ReviewChanged) {
                this.confirmation = None;
                let count = this.frame(cx).rows.len();
                this.list.update(cx, |l, cx| {
                    l.clear_selection(cx);
                    l.set_count(count, cx);
                });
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
        Self {
            painted: Default::default(),
            model,
            appearance,
            list,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(2 + i as isize, cx)),
            confirmation: None,
        }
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
        let Some(unit) = basis.rows.get(row).filter(|r| r.selectable) else {
            return;
        };
        if unit.individual {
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
    fn reject(&mut self, all: bool, cx: &mut Context<Self>) {
        if self.confirmation.is_some() {
            return;
        }
        let basis = self.frame(cx);
        let row = self.current(cx);
        if all || row.is_some() {
            self.model.update(cx, |m, cx| {
                m.reject_review(&basis, if all { None } else { row }, cx)
            });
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
            .on_action(cx.listener(|v, _: &RejectCurrent, _, cx| v.reject(false, cx)))
            .on_action(cx.listener(|v, _: &AcceptAll, _, cx| v.bulk(cx)))
            .on_action(cx.listener(|v, _: &RejectAll, _, cx| v.reject(true, cx)))
            .on_action(cx.listener(|v, _: &CancelConfirmation, w, cx| v.cancel(w, cx)));
        if frame.rows.is_empty() {
            return area.child(
                self.painted
                    .label(lang.label("No proposed changes", "변경 제안 없음")),
            );
        }
        area = area.child(div().flex_1().min_h_0().child(self.list.clone()));
        let active = self.current(cx).and_then(|i| frame.rows.get(i));
        if let Some(row) = active {
            let mut detail = div()
                .id("review-detail")
                .max_h(gpui::px(240.))
                .overflow_y_scroll()
                .child(lang.label("Before", "변경 전"))
                .child(row.before.clone())
                .child(lang.label("Proposed", "제안"))
                .child(row.after.clone());
            for (note, raw) in row.notes.iter() {
                detail = detail
                    .child(self.painted.label(lang.label(note.english, note.korean)))
                    .child(lang.select(&raw[0], &raw[1]).clone());
            }
            area = area.child(detail);
        }
        let confirming = self.confirmation.is_some();
        let mut buttons = div().flex();
        let choices = if confirming {
            vec![
                (4, lang.label("Confirm this change", "이 변경 확인"), true),
                (5, lang.label("Cancel", "취소"), true),
            ]
        } else {
            vec![
                (
                    0,
                    lang.label("Accept", "수락"),
                    active.is_some_and(|r| r.selectable),
                ),
                (1, lang.label("Reject", "거절"), active.is_some()),
                (
                    2,
                    lang.label("Accept all", "모두 수락"),
                    frame.bulk_available,
                ),
                (3, lang.label("Reject all", "모두 거절"), true),
            ]
        };
        for (index, label, enabled) in choices {
            let weak = cx.weak_entity();
            buttons = buttons.child(
                Button::new(
                    ("review-action", index),
                    label,
                    &self.buttons[index],
                    self.appearance.clone(),
                )
                .disabled(!enabled)
                .on_activate(move |window, cx| {
                    let _ = weak.update(cx, |v, cx| match index {
                        0 => v.accept(window, cx),
                        1 => v.reject(false, cx),
                        2 => v.bulk(cx),
                        3 => v.reject(true, cx),
                        4 => v.confirm(window, cx),
                        _ => v.cancel(window, cx),
                    });
                }),
            );
            if !enabled {
                let why = match index {
                    0 if active.is_some_and(|r| r.stale) => {
                        lang.label("the document changed", "원문이 바뀜")
                    }
                    0 if active.is_some() => {
                        lang.label("this fragment cannot be accepted", "수락할 수 없는 조각")
                    }
                    2 => lang.label(
                        "no individually unconfirmed, eligible fragments",
                        "개별 확인 없이 수락할 조각이 없음",
                    ),
                    _ => lang.label("choose a review fragment", "검토 조각을 고르세요"),
                };
                buttons = buttons.child(match lang {
                    hbs_ui::UiLanguage::English => format!("Unavailable ({why})"),
                    hbs_ui::UiLanguage::Korean => format!("쓸 수 없음({why})"),
                });
            }
        }
        area.child(buttons)
    }
}

#[cfg(test)]
mod tests;
