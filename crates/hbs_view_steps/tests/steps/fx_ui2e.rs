//! Package FX-UI2e (FX-LANE request 3): a [Go to line] button of a move's report asks the host
//! to show that line in the source, by an event the host takes.

use super::publish;
use gpui::{Modifiers, TestAppContext};
use hbs_view_steps::{GoToLine, MoveDirection};
use std::cell::RefCell;
use std::rc::Rc;

/// After a move that changes the owner of a comment, [4줄로 가기] makes the comment the shared
/// selection and sends `GoToLine` with its line once. Catches a button that only moves the shared
/// selection (FX-LANE): the host then had nothing to switch the subview by.
#[gpui::test]
fn go_to_line_asks_the_host_for_the_line(cx: &mut TestAppContext) {
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n    step Check\n      wait 2 s\n\t\twait 3 s\n  wait 4 s\n";
    let mut h = super::open(cx, original.as_bytes());
    let before = h.snapshot();
    let lines = before.text.lines();
    publish(&mut h, super::moves::sweep(lines, 7));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let sink = asked.clone();
    let _subscription = h.cx.update(|_, cx| {
        cx.subscribe(&h.view, move |_, event: &GoToLine, _| {
            sink.borrow_mut().push(event.0);
        })
    });
    assert!(
        h.update(|view, window, cx| view.move_card(lines[4].id, MoveDirection::Down, window, cx))
            .is_ok()
    );
    h.draw();
    assert!(asked.borrow().is_empty(), "a move asked for a line");
    let moved = h.snapshot();
    let Some(go) = h.cx.debug_bounds("text:4줄로 가기") else {
        panic!("no button goes to line 4")
    };
    h.cx.simulate_click(go.center(), Modifiers::none());
    h.draw();
    let comment = moved.text.lines()[3].id;
    assert_eq!(&*asked.borrow(), &[comment]);
    let shared =
        h.cx.update(|_, cx| h.services.navigator.read(cx).selection());
    assert_eq!(shared.map(|selection| selection.line), Some(comment));
    h.finish();
}
