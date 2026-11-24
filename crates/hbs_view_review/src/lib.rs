//! Review view of the current proposal (contract 42).
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, KeyBinding, Render, Window, actions, div,
    prelude::*, uniform_list,
};
use hbs_assist::{Assist, ReviewSnapshot};
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use std::sync::Arc;
pub const CONTEXT: &str = "HbsReview";
actions!(
    hbs_review,
    [AcceptCurrent, RejectCurrent, AcceptAll, RejectAll]
);
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-y", AcceptCurrent, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-z", RejectCurrent, Some(CONTEXT)),
        KeyBinding::new("shift-alt-y", AcceptAll, Some(CONTEXT)),
        KeyBinding::new("shift-alt-z", RejectAll, Some(CONTEXT)),
    ]);
}
pub struct ReviewPanel {
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
}
impl Focusable for ReviewPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl ReviewPanel {
    pub fn new(
        model: Entity<Assist>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            appearance,
            focus: focus_handle(0, cx),
        }
    }
    pub fn frame(&self, cx: &App) -> Arc<ReviewSnapshot> {
        self.model.read(cx).review()
    }
}
impl Render for ReviewPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame(cx);
        let style = self.appearance.read(cx).snapshot();
        let area = focus_scope("review", &self.focus, style)
            .key_context(CONTEXT)
            .size_full();
        if frame.rows.is_empty() {
            return area.child(
                style
                    .language
                    .label("No proposed changes", "변경 제안 없음"),
            );
        }
        area.child(
            uniform_list("review-rows", frame.rows.len(), move |visible, _, _| {
                frame.rows[visible]
                    .iter()
                    .map(|row| {
                        div()
                            .child(row.name.clone())
                            .child(row.before.clone())
                            .child(row.after.clone())
                    })
                    .collect::<Vec<_>>()
            })
            .size_full(),
        )
    }
}
