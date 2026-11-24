//! Selected labels of a painted frame. A view starts a new record at render.
use gpui::{IntoElement, SharedString, canvas, div, prelude::*, px};
use std::{cell::RefCell, rc::Rc};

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
