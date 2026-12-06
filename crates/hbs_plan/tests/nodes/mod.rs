//! The plan fixtures against the other hand-made forms of the same scenario: every plan part
//! (test, node, window, observer) sits at an executable line of the hand-built script with
//! the step, source, role, verb, arguments, durations and observation that line gives, every
//! executable line has exactly one part, the roles are the `uses` lines bound to `supply@1`,
//! and the diagnostics and below-minimum notes are the ones the timelines of plan 1.3 name.

use hbs_bench::{DutProfile, LimitLookup};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, EffectDecl, ReadingClass, SafeDecl};
use hbs_plan::{
    Invoke, Observation, ObserveMode, ObservedReading, ObservedSource, Plan, PlanKind, PlanNode,
    PlanNodeKind, PlanTestExpr, PlanValue, SourceMap, WindowEntry,
};
use hbs_schema::fixtures::{name, unit};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, LimitNote, Name, Quantity, Severity,
    StepRef, Value,
};
use hbs_script::{Condition, ConditionTest, NodeKind, Operand, ValueExpr};
use hbs_text::ByteRange;

use crate::support::{ScriptLine, scenarios, script_lines};

/// A part of a plan that points at a line.
#[derive(Debug)]
enum Part<'p> {
    Test(&'p str),
    Node(&'p PlanNodeKind),
    Window(&'p PlanValue),
    Observer(ObserveMode, &'p Observation),
}

fn parts(plan: &Plan) -> Vec<(StepRef, SourceMap, Part<'_>)> {
    let mut found = Vec::new();
    for test in plan.tests() {
        found.push((test.step.clone(), test.source, Part::Test(&test.title)));
        let nodes = test.setup.iter().chain(&test.body).chain(&test.teardown);
        for node in nodes {
            node_parts(node, &mut found);
        }
    }
    found
}

fn node_parts<'p>(node: &'p PlanNode, found: &mut Vec<(StepRef, SourceMap, Part<'p>)>) {
    found.push((node.step.clone(), node.source, Part::Node(&node.kind)));
    if let PlanNodeKind::Invoke(Invoke { windows, .. }) = &node.kind {
        for window in windows {
            found.push((
                window.step.clone(),
                window.source,
                Part::Window(&window.length),
            ));
            for entry in &window.entries {
                let WindowEntry::Observer(observer) = entry else {
                    panic!("the stage-1 binding makes no `let`: {entry:?}");
                };
                found.push((
                    observer.step.clone(),
                    observer.source,
                    Part::Observer(observer.mode, &observer.observation),
                ));
            }
        }
    }
}

/// A value as written, as the plan holds it.
fn value(expr: &ValueExpr) -> Value {
    match expr {
        ValueExpr::Quantity {
            number,
            unit: written,
        } => Value::Quantity(Quantity {
            value: *number,
            unit: unit(&written.value),
        }),
        ValueExpr::Word(word) => Value::Word(word.clone()),
        other => panic!("the scenarios write no {other:?}"),
    }
}

/// What a condition of the file asks, read the way the type declares it.
fn observation(supply: &DeviceType, condition: &Condition) -> Observation {
    let (role, reading) = match &condition.left {
        Operand::Reading {
            role,
            reading,
            field: None,
            ..
        } => (role.value.clone(), reading.value.clone()),
        other => panic!("the scenarios judge single-valued readings, not {other:?}"),
    };
    with_test(supply, role, reading, condition)
}

fn with_test(supply: &DeviceType, role: Name, reading: Name, condition: &Condition) -> Observation {
    let declared = supply
        .reading(&reading)
        .unwrap_or_else(|| panic!("supply@1 has no reading {reading:?}"));
    let test = match &condition.test {
        ConditionTest::Compare { op, value: right } => PlanTestExpr::Compare {
            op: op.value,
            value: PlanValue::Literal(value(&right.value)),
        },
        ConditionTest::InRange { low, high } => PlanTestExpr::InRange {
            low: PlanValue::Literal(value(&low.value)),
            high: PlanValue::Literal(value(&high.value)),
        },
        other => panic!("the scenarios write no {other:?}"),
    };
    // The stage-1 binding observes polled levels and gives no estimate of the effective
    // period (plan OD-32 is the wave package's).
    Observation {
        source: ObservedSource::Reading(ObservedReading {
            role,
            field: reading.clone(),
            reading,
            args: Vec::new(),
            class: ReadingClass::Level,
            poll_period: Some(
                declared
                    .poll_period
                    .unwrap_or_else(|| panic!("a level reading has a poll period")),
            ),
            effective_period: None,
        }),
        test,
    }
}

fn check_part(id: &str, line: &ScriptLine, part: &Part<'_>) {
    let supply = supply_v1();
    let number = line.line;
    match (&line.node.kind, part) {
        (NodeKind::Test(title), Part::Test(planned)) => assert_eq!(*planned, title.value),
        (NodeKind::Action(action), Part::Node(PlanNodeKind::Invoke(invoke))) => {
            assert_eq!(invoke.role, action.role.value, "{id}: line {number}");
            assert_eq!(invoke.verb, action.verb.value, "{id}: line {number}");
            assert!(action.primary.is_none());
            let written: Vec<(Name, PlanValue)> = action
                .args
                .iter()
                .map(|arg| {
                    let bound = PlanValue::Literal(value(&arg.value.value));
                    (arg.name.value.clone(), bound)
                })
                .collect();
            assert_eq!(invoke.args, written, "{id}: arguments of line {number}");
            let has_window = line
                .node
                .children
                .iter()
                .any(|child| matches!(child.kind, NodeKind::Within(_)));
            assert_eq!(
                !invoke.windows.is_empty(),
                has_window,
                "{id}: window of line {number}"
            );
        }
        (NodeKind::Within(within), Part::Window(length)) => {
            assert!(within.delay.is_none() && within.full.is_none());
            let written = PlanValue::Literal(value(&within.length.value));
            assert_eq!(**length, written, "{id}: line {number}");
        }
        (NodeKind::Expect(condition), Part::Observer(ObserveMode::Expect, planned))
        | (NodeKind::Always(condition), Part::Observer(ObserveMode::Always, planned)) => {
            assert!(
                line.in_window,
                "{id}: observer of line {number} outside a window"
            );
            assert_eq!(
                **planned,
                observation(&supply, &condition.condition),
                "{id}: line {number}"
            );
        }
        (NodeKind::Expect(condition), Part::Node(PlanNodeKind::Check(planned))) => {
            assert!(
                !line.in_window,
                "{id}: check of line {number} inside a window"
            );
            assert_eq!(
                *planned,
                observation(&supply, &condition.condition),
                "{id}: line {number}"
            );
        }
        (NodeKind::Wait(duration), Part::Node(PlanNodeKind::Wait { duration: planned })) => {
            let written = PlanValue::Literal(value(&duration.value));
            assert_eq!(*planned, written, "{id}: line {number}");
        }
        (kind, part) => panic!("{id}: line {number} is {kind:?}, the plan has {part:?}"),
    }
}

#[test]
fn every_part_of_every_plan_sits_at_its_line_of_the_script() {
    for scenario in scenarios() {
        let id = scenario.id;
        let document = (scenario.document)();
        let lines = script_lines(&document, &(scenario.script)());
        let plan = (scenario.plan)();
        let found = parts(&plan);
        // Plan order is file order: test line, setup, body (a window after its action), teardown.
        let order: Vec<u32> = found.iter().map(|(step, _, _)| step.line).collect();
        assert!(
            order.windows(2).all(|pair| pair[0] < pair[1]),
            "{id}: {order:?}"
        );
        let script_order: Vec<u32> = lines.iter().map(|line| line.line).collect();
        assert_eq!(order, script_order, "{id}: one part per executable line");
        for ((step, source, part), line) in found.iter().zip(&lines) {
            assert_eq!(step.input, (scenario.test)(), "{id}: line {}", line.line);
            assert_eq!(step.path, line.path, "{id}: path of line {}", line.line);
            assert_eq!(
                source.line, line.node.line,
                "{id}: line id of line {}",
                line.line
            );
            assert_eq!(
                source.range, line.node.range,
                "{id}: range of line {}",
                line.line
            );
            check_part(id, line, part);
        }
    }
}

#[test]
fn every_role_is_a_uses_line_bound_to_supply_v1_with_its_safe_state() {
    let supply = supply_v1();
    let SafeDecl::Fixed(safe) = &supply.safe else {
        panic!("supply@1 has one fixed safe state");
    };
    let off = supply
        .verb(&safe.verb)
        .unwrap_or_else(|| panic!("supply@1 has its safe verb"));
    let Operand::Bare(confirmed) = &safe.confirm.left else {
        panic!("the safe confirmation of supply@1 names a reading");
    };
    for scenario in scenarios() {
        let uses: Vec<Name> = (scenario.script)()
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Uses(uses) => {
                    assert_eq!(uses.type_name.value.as_str(), "supply");
                    Some(uses.role.value.clone())
                }
                _ => None,
            })
            .collect();
        let plan = (scenario.plan)();
        let roles: Vec<Name> = plan.roles().iter().map(|role| role.role.clone()).collect();
        assert_eq!(roles, uses, "{}", scenario.id);
        for role in plan.roles() {
            assert_eq!(role.type_id, supply.id);
            let reached = role
                .reach()
                .unwrap_or_else(|| panic!("a supply@1 role reaches its safe state"));
            assert_eq!(role.position, None);
            assert_eq!(reached.verb, safe.verb);
            assert_eq!(EffectDecl::Always(reached.effect), off.effect);
            let confirm = with_test(
                &supply,
                role.role.clone(),
                confirmed.value.clone(),
                &safe.confirm,
            );
            assert_eq!(reached.confirm, confirm, "{}", scenario.id);
        }
    }
}

/// The note of `value` against the binding of `kind` for `main`: the maximum, or with
/// `below` the minimum.
fn note(dut: &DutProfile, kind: &str, got: &Value, from: &str, below: bool) -> LimitNote {
    let LimitLookup::Bound(binding) = dut.limit(&name("main"), &name(kind)) else {
        panic!("main has a binding for {kind}");
    };
    let Value::Quantity(got) = got else {
        panic!("a limit-bound value is a quantity");
    };
    let (bound, limit) = if below {
        (
            binding
                .min
                .unwrap_or_else(|| panic!("the binding has a minimum")),
            binding
                .min_origin
                .unwrap_or_else(|| panic!("the minimum has its origin")),
        )
    } else {
        (binding.max, binding.origin)
    };
    LimitNote {
        limit,
        limit_kind: name(kind),
        bound,
        got: got.clone(),
        from: from.to_owned(),
    }
}

/// The written value of argument `arg` of the action at line `line`, and its range.
fn argument(lines: &[ScriptLine], line: u32, arg: &str) -> (Value, ByteRange) {
    let found = lines.iter().find(|candidate| candidate.line == line);
    let Some(NodeKind::Action(action)) = found.map(|line| &line.node.kind) else {
        panic!("line {line} is no action");
    };
    let Some(argument) = action
        .args
        .iter()
        .find(|candidate| candidate.name.value.as_str() == arg)
    else {
        panic!("line {line} has no argument {arg}");
    };
    (value(&argument.value.value), argument.value.range)
}

#[test]
fn the_diagnostics_are_the_warnings_of_always_and_the_limit_of_limit_static() {
    for scenario in scenarios() {
        let document = (scenario.document)();
        let lines = script_lines(&document, &(scenario.script)());
        // Every `always` in a window without a delay is judged from the send instant
        // (design 6.5): a warning on its keyword.
        let mut expected: Vec<Diagnostic> = lines
            .iter()
            .filter(|line| line.in_window && matches!(line.node.kind, NodeKind::Always(_)))
            .map(|line| {
                let keyword = ByteRange {
                    start: line.node.range.start,
                    end: line.node.range.start + "always".len(),
                };
                assert_eq!(document.text(keyword), Some("always"));
                Diagnostic::paired(
                    Severity::Warning,
                    Layer::Binding,
                    DiagnosticKind(PlanKind::WindowFromSend.as_str()),
                    keyword,
                    hbs_schema::language::LocalizedText {
                        english: String::new(),
                        korean: String::new(),
                    },
                    DiagnosticData::None,
                )
            })
            .collect();
        if scenario.id == "limit_static" {
            // Plan 1.3: `20V` is above `rail.vbat.max`.
            let (got, range) = argument(&lines, 5, "voltage");
            expected.push(Diagnostic::paired(
                Severity::Error,
                Layer::Binding,
                DiagnosticKind(PlanKind::LimitExceeded.as_str()),
                range,
                hbs_schema::language::LocalizedText {
                    english: String::new(),
                    korean: String::new(),
                },
                DiagnosticData::Limit(note(
                    &(scenario.dut)(),
                    "voltage",
                    &got,
                    "arg:voltage",
                    false,
                )),
            ));
        }
        let plan = (scenario.plan)();
        // Equality of diagnostics does not look at the message.
        assert_eq!(plan.diagnostics(), expected.as_slice(), "{}", scenario.id);
        let starts: Vec<usize> = plan
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.range.start)
            .collect();
        assert!(
            starts.windows(2).all(|pair| pair[0] <= pair[1]),
            "{}",
            scenario.id
        );
    }
}

#[test]
fn below_minimum_notes_are_on_the_set_of_no_verdict_only() {
    for scenario in scenarios() {
        let document = (scenario.document)();
        let lines = script_lines(&document, &(scenario.script)());
        let plan = (scenario.plan)();
        for test in plan.tests() {
            for node in test.setup.iter().chain(&test.body).chain(&test.teardown) {
                let PlanNodeKind::Invoke(invoke) = &node.kind else {
                    continue;
                };
                let expected = if scenario.id == "no_verdict" && node.step.line == 5 {
                    // Plan 1.3: `5V` is below `rail.vbat.min`. The read-back of `on` is the
                    // guard's matter, not the plan's.
                    let (got, _) = argument(&lines, 5, "voltage");
                    vec![note(
                        &(scenario.dut)(),
                        "voltage",
                        &got,
                        "arg:voltage",
                        true,
                    )]
                } else {
                    Vec::new()
                };
                assert_eq!(
                    invoke.below_min, expected,
                    "{}: line {}",
                    scenario.id, node.step.line
                );
            }
        }
    }
}
