//! Gallery page `확인 창` (S1-CG plan 1.4): a button that opens a `Modal`; the chosen
//! answer as text.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/app/test_context.rs
// (Apache-2.0), as `main.rs` does. See ../../NOTICE.md.

use gpui::{
    AnyView, App, Context, Entity, FocusHandle, Focusable, SharedString, WeakEntity, Window, div,
    prelude::*, px,
};
use hbs_ui::{
    Button, UiAppearance, focus_handle,
    modal::{Modal, ModalChosen, ModalSpec, overlay_layer},
    restore_hidden_focus,
};

pub(crate) const TITLE: &str = "확인 창";

pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    tab_base: isize,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    match spec() {
        Ok(spec) => cx
            .new(|cx| ModalPage::new(spec, appearance, tab_base, cx))
            .into(),
        Err(error) => cx
            .new(|_| Refused(error.detail_in(crate::PAGE_LANGUAGE).into()))
            .into(),
    }
}

/// The invented content: three answers, the last one focused first and chosen by `escape`.
fn spec() -> Result<ModalSpec, hbs_ui::modal::ModalError> {
    ModalSpec::new(
        "견본 확인".into(),
        "견본 질문입니다. 어느 답을 고를까요?".into(),
        Some("이 창은 견본이며 아무것도 바꾸지 않습니다.".into()),
        vec!["첫째".into(), "둘째".into(), "취소".into()],
        2,
        2,
    )
}

/// The button that opens the box, the box while it is shown, and the last answer.
struct ModalPage {
    appearance: Entity<UiAppearance>,
    spec: ModalSpec,
    open_focus: FocusHandle,
    modal: Option<Entity<Modal>>,
    answer: SharedString,
}

impl ModalPage {
    fn new(
        spec: ModalSpec,
        appearance: Entity<UiAppearance>,
        tab_base: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            appearance,
            spec,
            open_focus: focus_handle(tab_base, cx),
            modal: None,
            answer: "아직 고른 답 없음".into(),
        }
    }

    /// Shows the box in the overlay layer and moves focus into it (the host's duty).
    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal.is_some() {
            return;
        }
        let spec = self.spec.clone();
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        cx.subscribe_in(&modal, window, Self::chosen).detach();
        window.focus(&modal.read(cx).focus_handle(cx), cx);
        self.modal = Some(modal);
        cx.notify();
    }

    /// Records the answer, hides the box and gives focus back to the button.
    fn chosen(
        &mut self,
        modal: &Entity<Modal>,
        event: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let choice = modal
            .read(cx)
            .spec()
            .choices()
            .get(event.index)
            .cloned()
            .unwrap_or_else(|| "알 수 없는 답".into());
        self.answer = format!("고른 답: {choice}").into();
        let hidden = modal.read(cx).focus_handle(cx);
        restore_hidden_focus(&hidden, &self.open_focus, window, cx);
        self.modal = None;
        cx.notify();
    }
}

impl Render for ModalPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let page: WeakEntity<Self> = cx.weak_entity();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(metrics.space()))
                    .p(px(metrics.padding()))
                    .child(
                        Button::new(
                            "modal-open",
                            "확인 창 열기",
                            &self.open_focus,
                            self.appearance.clone(),
                        )
                        .on_activate(move |window, cx| {
                            // The page outlives its button; a dropped page has nothing to open.
                            let _ = page.update(cx, |page, cx| page.open(window, cx));
                        }),
                    )
                    .child(self.answer.clone()),
            )
            .children(self.modal.clone().map(|modal| {
                // A press outside the box chooses nothing, as the shell's confirmation.
                overlay_layer(style, modal, |_, _, _| {})
            }))
    }
}

/// The page when the content is refused: the reason.
struct Refused(SharedString);

impl Render for Refused {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}

#[cfg(test)]
// In-memory events and frames only; no native window is opened.
#[allow(
    clippy::unwrap_used,
    reason = "test setup and assertions unwrap on purpose: a value that is not there fails the test"
)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext, point, size};

    fn open(cx: &mut TestAppContext) -> (Entity<ModalPage>, VisualTestContext) {
        cx.update(|cx| hbs_ui::install_text_input_keymap(cx).unwrap());
        let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            ModalPage::new(spec().unwrap(), appearance, 100, cx)
        });
        let page = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, cx| {
            window.activate_window();
            let focus = page.read(cx).open_focus.clone();
            window.focus(&focus, cx);
        });
        draw(&mut cx);
        (page, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }

    fn shown(page: &Entity<ModalPage>, cx: &mut VisualTestContext) -> Option<Entity<Modal>> {
        cx.update(|_, cx| page.read(cx).modal.clone())
    }

    #[gpui::test]
    fn the_button_opens_the_box_and_an_answer_closes_it_and_returns_focus(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        assert!(shown(&page, &mut cx).is_none());
        cx.simulate_keystrokes("enter");
        draw(&mut cx);
        let modal = shown(&page, &mut cx).expect("the button opened the box");
        let frame = cx.update(|_, cx| modal.read(cx).frame());
        assert_eq!(
            frame.focused,
            Some(2),
            "the box opens on its initial answer"
        );
        cx.simulate_keystrokes("left enter");
        draw(&mut cx);
        assert!(shown(&page, &mut cx).is_none());
        let (answer, button) = cx.update(|window, cx| {
            let page = page.read(cx);
            (page.answer.to_string(), page.open_focus.is_focused(window))
        });
        assert_eq!(answer, "고른 답: 둘째");
        assert!(button, "focus is back on the button");
    }

    #[gpui::test]
    fn escape_chooses_the_cancel_answer_and_a_press_outside_nothing(cx: &mut TestAppContext) {
        let (page, mut cx) = open(cx);
        cx.simulate_keystrokes("enter");
        draw(&mut cx);
        assert!(shown(&page, &mut cx).is_some());
        cx.simulate_click(point(px(4.), px(596.)), Modifiers::none());
        draw(&mut cx);
        assert!(
            shown(&page, &mut cx).is_some(),
            "a press outside chooses nothing"
        );
        cx.simulate_keystrokes("escape");
        draw(&mut cx);
        assert!(shown(&page, &mut cx).is_none());
        let answer = cx.update(|_, cx| page.read(cx).answer.to_string());
        assert_eq!(answer, "고른 답: 취소");
    }
}
