//! The class rules of design 6.6 that the binding of S2-N9a gives (annex A 1.2 and 4.6 item 4;
//! description document, 4.10 item 6), one case per kind, and what each place takes: an event
//! is read in a window (by `expect` without `for`, `never` and `let`) and in a `watch never`, a
//! level everywhere. `always-on-event` (package S2-N9c) refuses `always` on an event in a
//! window and as `watch always`. The two class rules S2-N9b gives with the static checks
//! (`needs-hold`, `order-on-word`) have their cases in `binding::checks`; here they stand where
//! a level is compared by a range in a window and a word by an order.

use hbs_catalog::ReadingClass;
use hbs_plan::{ObserveMode, ObservedSource, PlanNodeKind, PlanTestExpr, PlanWindow, WindowEntry};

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

/// `expect … for D` holds a level for D (design 6.6); on an event it is `hold-on-event` on the
/// time and the line has no observer, and the same hold on a level binds. Catches: a hold on an
/// event let through (E9's `ContextMismatch` in the engine), the rule put on a level.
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

/// The judging lines of `windows` that read a role's reading: their mode and its class.
fn observed(windows: &[PlanWindow]) -> Vec<(ObserveMode, ReadingClass)> {
    windows
        .iter()
        .flat_map(|window| &window.entries)
        .filter_map(|entry| match entry {
            WindowEntry::Observer(observer) => match &observer.observation.source {
                ObservedSource::Reading(reading) => Some((observer.mode, reading.class)),
                _ => None,
            },
            WindowEntry::Let(_) | WindowEntry::Ordered(_) => None,
        })
        .collect()
}

/// `always` in a window judges "true through the whole span" (design 6.6); an event is an
/// instant, so on an event it is `always-on-event` on the source token and the line has no
/// observer (package S2-N9c, S2-C decisions 49 item 1). The same `always` on a level and
/// `never` on the event bind, at every place a window stands: a block place, under an action,
/// under a `start`. Catches: an `always` on an event let through (the plan the engine answers
/// with E9's `ContextMismatch`), the rule put on `never` or on a level, a refused line that
/// keeps its observer, the finding on another token.
#[test]
fn always_on_an_event_in_a_window_is_always_on_event() {
    let (file, plan) = case(concat!(
        "  within 1 s\n",
        "    always uart.line contains \"OK\"\n",
        "    always main.output == on\n",
        "  uart.send_line text=\"x\"\n",
        "    within 0 s .. 1 s\n",
        "      always uart.line\n",
        "      never uart.line contains \"PANIC\"\n",
        "      always main.current < 0.5 A\n",
        "  start uart.capture as log\n",
        "    within 0 s .. 1 s\n",
        "      always uart.line matches 'OK*'\n",
        "      never uart.line contains \"PANIC\"\n",
        "  stop log\n",
    ));
    // `uart.send_line` declares no confirming reading: its `never` is the warning of 3.6.
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(5, "uart.line", "always-on-event"),
            at(9, "uart.line", "always-on-event"),
            at(10, "never", "stimulus-unconfirmed"),
            at(14, "uart.line", "always-on-event"),
        ]
    );
    let body = &plan.tests()[0].body;
    let [block, send, start, _stop] = body.as_slice() else {
        panic!("four nodes: {body:?}");
    };
    let PlanNodeKind::Window(block) = &block.kind else {
        panic!("the block window binds");
    };
    assert_eq!(
        observed(std::slice::from_ref(block)),
        [(ObserveMode::Always, ReadingClass::Level)]
    );
    let PlanNodeKind::Invoke(send) = &send.kind else {
        panic!("the send binds");
    };
    assert_eq!(
        observed(&send.windows),
        [
            (ObserveMode::Never, ReadingClass::Event),
            (ObserveMode::Always, ReadingClass::Level),
        ]
    );
    let PlanNodeKind::Start(start) = &start.kind else {
        panic!("the start binds");
    };
    assert_eq!(
        observed(&start.windows),
        [(ObserveMode::Never, ReadingClass::Event)]
    );
    assert!(plan.into_runnable().is_err());
}

/// `watch always` judges a level through the test (design 6.6); on an event it is
/// `always-on-event` on the source token and the test has no such watch. `watch always` on a
/// level and `watch never` on the event bind. Catches: a `watch always` on an event let
/// through, the rule put on `watch never`, a refused watch kept.
#[test]
fn watch_always_on_an_event_is_always_on_event() {
    let (file, plan) = case(concat!(
        "  watch always uart.line contains \"OK\"\n",
        "  watch always main.voltage in 11 V .. 13 V\n",
        "  watch never uart.line contains \"PANIC\"\n",
        "  main.off\n",
    ));
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(4, "uart.line", "always-on-event")]
    );
    let watches: Vec<(ObserveMode, ReadingClass)> = plan.tests()[0]
        .watches
        .iter()
        .filter_map(|watch| match &watch.observation.source {
            ObservedSource::Reading(reading) => Some((watch.mode, reading.class)),
            _ => None,
        })
        .collect();
    assert_eq!(
        watches,
        [
            (ObserveMode::Always, ReadingClass::Level),
            (ObserveMode::Never, ReadingClass::Event),
        ]
    );
    assert!(plan.into_runnable().is_err());
}

/// The words of `always-on-event` (package S2-N9c; the lead reads them at its intake, as with
/// S2-C decisions 37): the form of `needs-window` with the source as written, design 6.5's
/// "레벨 … 에만 쓴다", design 6.6's "구간 내내 참", and the reason of S2-C decisions 49 item 1.
/// A group's line gets the finding at its own line and the `call` line `call-has-errors`.
/// Catches: the kind's words without the source, the source of another line, a group whose
/// `always` on an event is let through.
#[test]
fn always_on_an_event_names_the_source_and_stands_in_a_group_too() {
    let text = concat!(
        "uses supply main\n",
        "uses console uart\n",
        "\n",
        "group probe_line\n",
        "  param con console\n",
        "  con.send_line text=\"x\"\n",
        "    within 0 s .. 1 s\n",
        "      always con.line contains \"OK\"\n",
        "\n",
        "test T\n",
        "  watch always uart.line contains \"OK\"\n",
        "  call probe_line con=uart\n",
    );
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(8, "con.line", "always-on-event"),
            at(11, "uart.line", "always-on-event"),
            at(12, "call probe_line con=uart", "call-has-errors"),
        ]
    );
    let messages: Vec<&str> = plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 == "always-on-event")
        .map(|diagnostic| diagnostic.message_in(hbs_schema::language::Language::Korean))
        .collect();
    assert_eq!(
        messages,
        [
            "`con.line` 읽기는 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다.",
            "`uart.line` 읽기는 사건이다. `always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다.",
        ]
    );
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
            WindowEntry::Ordered(_) => "ordered",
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
