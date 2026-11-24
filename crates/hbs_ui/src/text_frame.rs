//! Selected labels of a painted frame. A view starts a new record at render.
use gpui::{IntoElement, SharedString, canvas, div, prelude::*, px};
use std::{cell::RefCell, rc::Rc};

/// The debug selector of a text the kit painted: `text:` and the text as it was drawn, after the
/// language was chosen and values were interpolated. A windowless test reads
/// `VisualTestContext::debug_bounds` with it to learn whether those words were painted in the
/// last frame. gpui records selectors only in debug builds with its test support; elsewhere the
/// call is a no-op and the selector is never built.
pub fn text_selector(text: &str) -> String {
    format!("text:{text}")
}

/// `text` as a child that carries [`text_selector`] for its words.
pub fn painted_text(text: impl Into<SharedString>) -> gpui::Div {
    let text = text.into();
    let words = text.clone();
    div()
        .debug_selector(move || text_selector(&words))
        .child(text)
}

#[derive(Clone, Default)]
pub struct TextFrame(Rc<RefCell<Vec<SharedString>>>);
impl TextFrame {
    pub fn texts(&self) -> Vec<SharedString> {
        self.0.borrow().clone()
    }
    pub fn label(&self, value: impl Into<SharedString>) -> gpui::AnyElement {
        let value = value.into();
        let painted = self.0.clone();
        div()
            .relative()
            .child(value.clone())
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| {
                        if bounds.size.width > px(0.) && bounds.size.height > px(0.) {
                            painted.borrow_mut().push(value);
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }
}
