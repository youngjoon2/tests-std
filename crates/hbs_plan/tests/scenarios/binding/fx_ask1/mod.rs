//! Package FX-ASK1: the person lines `ask` and `operator` in the plan (design 6.6). They bind
//! their text as a text argument does, in a setup, a body, a teardown and a group, and are
//! refused while a watch of the test is armed: in the body of a test with a `watch` line, and
//! through a call of a group that holds one there.

use hbs_plan::{PlanNodeKind, PlanValue};
use hbs_schema::Value;

use super::support::{Declarations, at, binding_of, every_node, written};

/// The text of a person line's node, and whether it is an `ask`.
fn person(kind: &PlanNodeKind) -> Option<(bool, &PlanValue)> {
    match kind {
        PlanNodeKind::Ask { text } => Some((true, text)),
        PlanNodeKind::Operator { text } => Some((false, text)),
        _ => None,
    }
}

fn literal(text: &str) -> PlanValue {
    PlanValue::Literal(Value::Text(text.to_owned()))
}

/// Catches a person line dropped by the binding (no node), a text bound as another type, and
/// a `$dut.` text not read from the profile.
#[test]
fn a_person_line_binds_its_text_in_a_setup_a_body_a_teardown_and_a_group() {
    let text = "uses supply main\n\
group told\n  param psu supply\n  operator \"Connect the cable\"\n  psu.off\n\
test T\n  setup\n    operator \"Plug the cable\"\n  ask \"Is the LED green?\"\n  ask $dut.var.boot_banner\n  call told psu=main\n  teardown\n    ask 'Is the LED off?'\n";
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(binding_of(&plan, &file.document), []);
    let test = &plan.tests()[0];
    let setup: Vec<_> = every_node(&test.setup)
        .into_iter()
        .filter_map(|node| person(&node.kind))
        .collect();
    assert_eq!(setup, [(false, &literal("Plug the cable"))]);
    let body: Vec<_> = every_node(&test.body)
        .into_iter()
        .filter_map(|node| person(&node.kind))
        .collect();
    assert_eq!(body.len(), 3, "{body:?}");
    assert_eq!(body[0], (true, &literal("Is the LED green?")));
    assert!(
        matches!(body[1], (true, PlanValue::Dut { path, value: Value::Text(_) }) if path == "var.boot_banner"),
        "{:?}",
        body[1]
    );
    // The group's line, expanded at the call site.
    assert_eq!(body[2], (false, &literal("Connect the cable")));
    let teardown: Vec<_> = every_node(&test.teardown)
        .into_iter()
        .filter_map(|node| person(&node.kind))
        .collect();
    assert_eq!(teardown, [(true, &literal("Is the LED off?"))]);
}

/// Catches the watch rule missing, applied to the setup or the teardown (a watch is armed
/// after the setup and disarmed before the teardown), not carried into a group the body calls,
/// and applied to a test without a `watch` line.
#[test]
fn a_person_line_while_a_watch_is_armed_is_refused_on_its_line() {
    let text = "uses supply main\n\
group told\n  param psu supply\n  operator \"Connect the cable\"\n\
test Watched\n  watch never main.output == tripped\n  setup\n    operator \"Plug the cable\"\n  ask \"Is the LED green?\"\n  step Check\n    operator \"Press the button\"\n  call told psu=main\n  teardown\n    ask \"Is the LED off?\"\n\
test Unwatched\n  ask \"Is the LED green?\"\n  call told psu=main\n";
    let file = written(text, 'b');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(9, "ask \"Is the LED green?\"", "ask-while-watching"),
            at(
                11,
                "operator \"Press the button\"",
                "operator-while-watching"
            ),
            at(12, "call told psu=main", "operator-while-watching"),
        ]
    );
    let watched = &plan.tests()[0];
    assert!(
        every_node(&watched.body)
            .iter()
            .all(|node| person(&node.kind).is_none())
    );
    assert_eq!(
        every_node(&watched.setup)
            .into_iter()
            .filter_map(|node| person(&node.kind))
            .count(),
        1
    );
    let unwatched = &plan.tests()[1];
    assert_eq!(
        every_node(&unwatched.body)
            .into_iter()
            .filter_map(|node| person(&node.kind))
            .count(),
        2
    );
}

/// Judgment C3 on the FX-ASK1 review (GEN-R-19): an `ask` whose text the plan holds (written or
/// from the profile) writes two record lines, its `ask` line and its verdict line; an
/// `operator` writes one. A test of 100 rounds of two `ask`s and an `operator` writes at least
/// 500: warned above 499, not at 500. Catches an `ask` counted as one line, an `operator`
/// counted as two, and an `ask` of the profile's text counted otherwise.
#[test]
fn an_ask_counts_two_record_lines_and_an_operator_one() {
    let text = "uses supply main\ntest Asked\n  repeat 100\n    ask \"Is the LED green?\"\n    ask $dut.var.boot_banner\n    operator \"Press the button\"\n";
    let file = written(text, 'd');
    let warned = |limit| {
        let mut plan = Declarations::ecu_a().build(&[file.source()], &[]);
        hbs_plan::warn_record_lines(&mut plan, limit);
        plan.diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.kind.0 == "record-lines-exceeded")
            .map(|diagnostic| {
                diagnostic
                    .translation
                    .as_ref()
                    .map(|(_, text)| text.to_string())
                    .unwrap_or_default()
            })
            .collect::<Vec<String>>()
    };
    let over = warned(499);
    assert_eq!(over.len(), 1, "{over:?}");
    assert!(over[0].contains("at least 500 record lines"), "{over:?}");
    assert_eq!(warned(500), Vec::<String>::new());
}

/// Catches a text place that takes any value: a quantity is not a text (`value-type`).
#[test]
fn a_person_line_takes_a_text_only() {
    let text = "uses supply main\ntest T\n  ask 3 V\n  operator \"Plug the cable\"\n";
    let file = written(text, 'c');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    let found = binding_of(&plan, &file.document);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].0, found[0].2.as_str()), (3, "value-type"));
}
