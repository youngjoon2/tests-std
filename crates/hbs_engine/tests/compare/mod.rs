//! Comparing a value with the test of an observation (description document, section 5.3): the
//! integers of a field are compared by number, by order and by equality, as quantities are; the
//! truth values only as equal or not, as words are. An order or a range on truth values is no
//! line of a plan: the planner refuses it with `order-on-word` (contract 25, `hbs_plan.md`
//! 4.13.1, S2-N9b), so the engine never holds a truth value against one. The type is `supply@1` changed by hand: an integer reading `count`,
//! a truth-value reading `enabled`, and the safe state confirmed by `enabled == false`. The port
//! is scripted, so every value is the one the case gives.

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::{reading_field, supply_v1};
use hbs_catalog::{DeviceType, Reading, ReadingClass, Registry, SafeDecl};
use hbs_engine::{CallReply, ExchangeOutcome, SafeChannelResult};
use hbs_record::{EndState, EventBody, Flow, LineOutcome, ReadCause, VerdictEvent};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Origin, UnitTable, Value, ValueType, Verdict};
use hbs_script::parse_condition;

use crate::harness::{Ran, Scripted, Step, drive, engine, observed, started};
use crate::lines::{
    In, P, assert_lines, at, checked, done, end_state, enter, leave, plan_of, read_one,
    runnable_of, safe, safe_plan, span, tests_of, verdicts,
};

/// A level reading of one field of its own name, sampled every 100 ms.
fn level(reading: &str, origin: Origin, value_type: ValueType) -> Reading {
    Reading {
        poll_period: Some(Nanos(P)),
        ..hbs_catalog::fixtures::reading(
            name(reading),
            ReadingClass::Level,
            origin,
            vec![reading_field(name(reading), value_type)],
        )
    }
}

/// `supply@1` with the readings `count` (an integer) and `enabled` (a truth value), whose safe
/// state is confirmed by `enabled == false`.
fn registry() -> Registry {
    let kind = supply_v1();
    let mut readings = kind.readings.clone();
    readings.push(level("count", Origin::Measured, ValueType::Int));
    readings.push(level("enabled", Origin::SetpointReadback, ValueType::Bool));
    // The stage-1 type has one fixed safe state (contract 24 made `safe` an enumeration).
    let SafeDecl::Fixed(mut safe) = kind.safe.clone() else {
        panic!("supply@1 has one fixed safe state");
    };
    safe.confirm = match parse_condition("enabled == false") {
        Ok(condition) => condition,
        Err(error) => panic!("the confirm condition does not parse: {error:?}"),
    };
    let kind = DeviceType {
        readings,
        safe: SafeDecl::Fixed(safe),
        ..kind
    };
    match Registry::new(vec![kind], UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("a registry of one type: {error:?}"),
    }
}

/// The answer to a read of `reading`: its one field holds `value` of `origin`.
fn answer(reading: &'static str, value: Value, origin: Origin) -> Step {
    Step::Reply {
        member: reading,
        reply: CallReply::Done {
            values: vec![observed(reading, value, origin, Nanos(0))],
        },
        end: None,
    }
}

/// The end safing of the scripted port: the safe request done with channel `1` commanded, then
/// the confirm read of `enabled` answered with `enabled`.
fn safing(enabled: bool) -> Vec<Step> {
    vec![
        Step::Safe {
            outcome: ExchangeOutcome::Done,
            channels: vec![SafeChannelResult {
                channel: "1".to_owned(),
                commanded: Some(true),
            }],
        },
        answer("enabled", Value::Bool(enabled), Origin::SetpointReadback),
    ]
}

/// Runs `text` against `board_a` with the scripted answers `steps`, which must all be used.
fn run(text: &str, steps: Vec<Step>) -> Ran {
    let registry = registry();
    let dut = dut_board_a();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let mut port = Scripted::new(steps);
    let ran = drive(&mut engine, started(&["main"]), &mut port);
    assert!(port.used_up(), "every scripted answer was given");
    ran
}

const OFF: &str = "uses supply main\n\ntest Off\n  main.off\n";

/// The confirm read of a truth value: `false` meets `enabled == false`, so the end state is
/// confirmed; `true` does not, so it is failed. Neither is commanded (unconfirmed): the read can
/// be used.
#[test]
fn a_truth_value_confirms_the_safe_state() {
    for (enabled, state) in [(false, EndState::Confirmed), (true, EndState::Failed)] {
        let mut steps = vec![
            Step::Store(ExchangeOutcome::Done),
            Step::Reply {
                member: "off",
                reply: CallReply::Done { values: Vec::new() },
                end: None,
            },
        ];
        steps.extend(safing(enabled));
        let ran = run(OFF, steps);
        let expected = vec![
            safe_plan("main", LineOutcome::Done, None),
            enter(at(3, In::Body(1)), "Off", 0),
            done(at(4, In::Body(1)), "off", Vec::new(), 0),
            leave(at(3, In::Body(1)), Flow::RanToEnd, 0),
            safe(
                "main",
                Some(span(0, 0)),
                LineOutcome::Done,
                vec![("1", Some(true))],
                None,
            ),
            read_one(
                None,
                "enabled",
                ReadCause::SafeConfirm,
                0,
                Value::Bool(enabled),
                Origin::SetpointReadback,
            ),
            end_state("main", state),
        ];
        assert_lines(&ran.lines, &expected, &format!("enabled {enabled}"));
    }
}

const CHECKS: &str = "\
uses supply main

test Integers
  expect main.count == 3
  expect main.count != 4
  expect main.count < 4
  expect main.count >= 3
  expect main.count in 1 .. 3

test An integer above
  expect main.count > 3

test Truth values
  expect main.enabled == true
  expect main.enabled != false

test Another truth value
  expect main.enabled == false
";

/// The two lines this test ran until S2-N9b: an order and a range on a truth value. The engine
/// judged them errors (the value cannot be held against them); since contract 25's static
/// checks the planner refuses them (`order-on-word` on `<` and on `in`), so no plan holds them.
const ORDERS: &str = "\
uses supply main

test No order on truth values
  expect main.enabled < true

test No range on truth values
  expect main.enabled in false .. true
";

fn the(line: EventBody) -> VerdictEvent {
    match line {
        EventBody::Verdict(verdict) => verdict,
        other => panic!("not a verdict line: {other:?}"),
    }
}

/// `expect` on an integer and on a truth value: `3` meets `== 3`, `!= 4`, `< 4`, `>= 3` and
/// `in 1 .. 3` (a range holds its ends) and fails `> 3`; `true` meets `== true` and `!= false`
/// and fails `== false`.
#[test]
fn integers_and_truth_values_are_judged_by_their_value() {
    let count = || answer("count", Value::Int(3), Origin::Measured);
    let enabled = || answer("enabled", Value::Bool(true), Origin::SetpointReadback);
    let mut steps = vec![Step::Store(ExchangeOutcome::Done)];
    steps.extend((0..6).map(|_| count()));
    steps.extend((0..3).map(|_| enabled()));
    steps.extend(safing(false));
    let ran = run(CHECKS, steps);
    let int = |line, k, verdict_word| {
        the(checked(
            at(line, In::Body(k)),
            0,
            Value::Int(3),
            Origin::Measured,
            verdict_word,
        ))
    };
    let truth = |line, k, verdict_word| {
        the(checked(
            at(line, In::Body(k)),
            0,
            Value::Bool(true),
            Origin::SetpointReadback,
            verdict_word,
        ))
    };
    let expected = vec![
        int(4, 1, Verdict::Pass),
        int(5, 1, Verdict::Pass),
        int(6, 1, Verdict::Pass),
        int(7, 1, Verdict::Pass),
        int(8, 1, Verdict::Pass),
        int(11, 2, Verdict::Fail),
        truth(14, 3, Verdict::Pass),
        truth(15, 3, Verdict::Pass),
        truth(18, 4, Verdict::Fail),
    ];
    let expected: Vec<&VerdictEvent> = expected.iter().collect();
    assert_eq!(verdicts(&ran.lines), expected);
    assert_eq!(
        tests_of(&ran.lines),
        [
            (Verdict::Pass, false, false),
            (Verdict::Fail, false, false),
            (Verdict::Pass, false, false),
            (Verdict::Fail, false, false),
        ]
    );
    assert_eq!(
        ran.lines.last(),
        Some(&end_state("main", EndState::Confirmed))
    );
}

/// An order and a range on a truth value do not reach the engine: the planner gives
/// `order-on-word` on the operator and on `in`, the lines have no node, and the plan does not
/// run (contract 25, `hbs_plan.md` 4.13.1).
#[test]
fn an_order_or_a_range_on_a_truth_value_is_refused_by_the_planner() {
    let registry = registry();
    let plan = plan_of(ORDERS, &registry, &dut_board_a());
    let found: Vec<(&str, usize)> = plan
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                diagnostic.range.end - diagnostic.range.start,
            )
        })
        .collect();
    assert_eq!(found, [("order-on-word", 1), ("order-on-word", 2)]);
    assert!(plan.tests().iter().all(|test| test.body.is_empty()));
    assert!(plan.into_runnable().is_err());
}
