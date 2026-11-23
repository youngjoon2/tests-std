use gpui::{
    Context, Render, TestAppContext, VisualTestContext, Window, canvas, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

struct Probe(Rc<Cell<bool>>);
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let painted = self.0.clone();
        canvas(
            |_, _, _| {},
            move |bounds, _, _, _| {
                if bounds.size.width > px(0.) && bounds.size.height > px(0.) {
                    painted.set(true);
                }
            },
        )
        .size_full()
    }
}
#[gpui::test]
fn v5_diagram_canvas_paints_a_nonempty_region_in_the_headless_window(cx: &mut TestAppContext) {
    let painted = Rc::new(Cell::new(false));
    let window = cx.open_window(size(px(160.), px(80.)), |_, _| Probe(painted.clone()));
    let mut context = VisualTestContext::from_window(window.into(), cx);
    context.update(|window, app| window.draw(app).clear(app));
    assert!(painted.get());
}
