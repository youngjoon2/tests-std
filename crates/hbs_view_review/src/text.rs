//! Local review text delegates layout and paint to GPUI and uses the kit tooltip.
//! GPUI Element/StyledText API: zed e8bc16acee5ae1937600d571d441c4b5d7b0d288,
//! crates/gpui/src/elements/text.rs (Apache-2.0). See ../NOTICE.md.
use gpui::{
    App, Bounds, Element, ElementId, Entity, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, SharedString, StyledText, Window, div, prelude::*,
};
use hbs_ui::{Tooltip, UiAppearance};

pub fn label(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    appearance: Entity<UiAppearance>,
) -> impl IntoElement {
    let text = text.into();
    let full = text.clone();
    div()
        .id(id)
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .text_ellipsis()
        .tooltip(move |_, cx| {
            cx.new(|cx| Tooltip::new(full.clone(), appearance.clone(), cx))
                .into()
        })
        .child(ReviewText {
            inner: StyledText::new(text.clone()),
            #[cfg(test)]
            source: text,
        })
}
struct ReviewText {
    inner: StyledText,
    #[cfg(test)]
    source: SharedString,
}
impl IntoElement for ReviewText {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for ReviewText {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.inner.request_layout(id, inspector, window, cx)
    }
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .prepaint(id, inspector, bounds, state, window, cx);
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        before: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .paint(id, inspector, bounds, state, before, window, cx);
        #[cfg(test)]
        PAINTED.with(|items| {
            items
                .borrow_mut()
                .push((self.source.clone(), self.inner.layout().text(), bounds))
        });
    }
}
#[cfg(test)]
thread_local! { static PAINTED: std::cell::RefCell<Vec<(SharedString, String, Bounds<Pixels>)>> = const { std::cell::RefCell::new(Vec::new()) }; }
#[cfg(test)]
pub(crate) fn take_painted() -> Vec<(SharedString, String, Bounds<Pixels>)> {
    PAINTED.with(|items| std::mem::take(&mut *items.borrow_mut()))
}
