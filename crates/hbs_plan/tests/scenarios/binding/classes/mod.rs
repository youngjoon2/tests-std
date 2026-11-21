//! The class rules of design 6.6 that the binding of S2-N9a gives (annex A 1.2 and 4.6 item 4;
//! description document, 4.10 item 6), one case per kind, and what each place takes: an event
//! is read in a window and in a `watch`, a level everywhere. The two class rules S2-N9b gives
//! with the static checks (`needs-hold`, `order-on-word`) have their cases in `binding::checks`;
//! here they stand where a level is compared by a range in a window and a word by an order.

use hbs_catalog::ReadingClass;
use hbs_plan::{ObservedSource, PlanNodeKind, PlanTestExpr, WindowEntry};

use super::support::{Declarations, at, binding_of, written};

/// A case: a file with `uses supply main` and `uses console uart`, and the findings `build`
/// gives with `ecu_a`.
fn case(lines: &str) -> (super::support::FileOf, hbs_plan::Plan) {
    let text = format!("uses supply main\nuses console uart\ntest T\n{lines}");
    let file = written(&text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    (file, plan)
}

#[test]
fn an_event_read_outside_a_window_is_needs_window() {
    let (file, plan) = case("  expect uart.line contains \"OK\"\n  let banner = uart.line\n");
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(4, "uart.line", "needs-window"),
            at(5, "uart.line", "needs-window")
        ]
    );
    assert!(plan.tests()[0].body.is_empty() && plan.slots().is_empty());
}

#[test]
fn a_level_without_a_test_is_occurs_needs_event() {
    let (file, plan) = case(
        "  expect main.output\n  uart.send_line text=\"x\"\n    within 1 s\n      never main.current\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(4, "main.output", "occurs-needs-event"),
            at(7, "main.current", "occurs-needs-event"),
        ]
    );
}

#[test]
fn wait_until_on_an_event_is_wait_until_event() {
    let (file, plan) = case("  wait until uart.line contains \"OK\" timeout 1 s\n");
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(4, "uart.line", "wait-until-event")]
    );
}

#[test]
fn a_hold_on_an_event_is_hold_on_event() {
    let (file, plan) = case(
        "  uart.send_line text=\"x\"\n    within 1 s\n      expect uart.line contains \"OK\" for 100 ms\n      expect main.current in 0.1 A .. 0.5 A for 100 ms\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(6, "100 ms", "hold-on-event")]
    );
    // The held level is an observer.
    let PlanNodeKind::Invoke(send) = &plan.tests()[0].body[0].kind else {
        panic!("the send binds");
    };
    assert_eq!(send.windows[0].entries.len(), 1);
}

#[test]
fn an_event_in_a_window_or_a_watch_and_a_level_anywhere_bind() {
    let (file, plan) = case(
        "  watch never uart.line contains \"PANIC\"\n  wait until main.current > 0.1 A timeout 1 s\n  expect main.output == on\n  uart.send_line text=\"x\"\n    within 1 s\n      expect uart.line contains \"OK\"\n      expect uart.line\n      let line = uart.line\n      expect main.current in 0.1 A .. 0.5 A\n  expect main.output > off\n",
    );
    // The level held against a range in the window without `for` is `needs-hold`, the order on
    // a word `order-on-word` (S2-N9b, 4.13.1): the first keeps its observer, the second has no
    // node.
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(12, "expect main.current in 0.1 A .. 0.5 A", "needs-hold"),
            at(13, ">", "order-on-word"),
        ]
    );
    let test = &plan.tests()[0];
    let ObservedSource::Reading(watched) = &test.watches[0].observation.source else {
        panic!("the watch reads the line");
    };
    assert_eq!(watched.class, ReadingClass::Event);
    assert_eq!(watched.poll_period, None);
    let PlanNodeKind::Invoke(send) = &test.body[2].kind else {
        panic!("the send binds");
    };
    let kinds: Vec<&str> = send.windows[0]
        .entries
        .iter()
        .map(|entry| match entry {
            WindowEntry::Observer(observer) => match &observer.observation.test {
                PlanTestExpr::Contains(_) => "contains",
                PlanTestExpr::Occurs => "occurs",
                PlanTestExpr::InRange { .. } => "range",
                _ => "other",
            },
            WindowEntry::Let(_) => "let",
        })
        .collect();
    assert_eq!(kinds, ["contains", "occurs", "let", "range"]);
    assert_eq!(test.body.len(), 3);
}
