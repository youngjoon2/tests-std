//! The values a run fills at run time and where they go (decision 47's C9, with F4 and F7;
//! description document, sections 16.8 and 16.11 "값"): a value a `let` read is held, when a
//! line uses it, against what its place declares. An argument whose value is not of its
//! parameter's declared type or is outside its declared range is refused (`arg_unfit`, never
//! clipped); a `repeat` count below 0 or above `MAX_REPEAT` and a time that is no duration are
//! the node's error. The planner sees none of these values: they come with the run. On the
//! twins of `ecu_a`, the values a case needs answered by a hook.

use hbs_catalog::Reading;
use hbs_engine::{CallParts, CallReply, Input};
use hbs_record::{ActionOutcome, EventBody, LineValue, RefusalError, UnfitArg};
use hbs_schema::fixtures::{name, seconds, unit, volts};
use hbs_schema::{Dimension, Nanos, Origin, TimeSpan, Value, ValueType};

use super::guard::{param_of, std_with};
use super::{Case, assert_lines, between};
use crate::harness::{Hooked, Ran, observed};

/// Every read of `member` answered `done` with `value` in its one field of that name.
fn answered(member: &'static str, value: Value) -> impl FnMut(&CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == member {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed(member, value.clone(), Origin::Measured, now)],
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    }
}

/// The refusal of the first refused action of a run.
fn refusal(run: &Ran) -> Option<RefusalError> {
    run.lines.iter().find_map(|line| match line {
        EventBody::Action(action) => match &action.outcome {
            ActionOutcome::Refused(error) => Some(error.clone()),
            ActionOutcome::Issued(_) => None,
        },
        _ => None,
    })
}

const SET_FROM_LET: &str = "\
uses supply main

test Slot
  let v = main.voltage
  main.set voltage=$v limit=2A
  expect main.output == off
";

/// C9: the value of `$v` is held against the declared type and range of `voltage` when
/// `main.set` sends it. With the range `0 V .. 10 V` declared, 12 V (inside the role's limit,
/// 6 V to 16 V) is refused `arg_unfit` with the value, and `set` is not called; 8 V passes. A
/// word in place of a voltage (an answer of another type than the field declares) is refused the
/// same way, not as the limit's `incomparable`. Catches: a slot's value let through outside its
/// declared range, a value clipped to the range, a type check left to the limit check or to the
/// planner, a range that refuses what lies inside it.
#[test]
fn an_argument_a_let_filled_is_held_against_its_declared_type_and_range() {
    let ranged = || {
        std_with(|types| {
            param_of(types, "supply", "set", "voltage").range =
                Some((Value::Quantity(volts(0, 0)), Value::Quantity(volts(10, 0))));
        })
    };
    let mut case = Case::ecu(&[SET_FROM_LET]);
    case.registry = ranged();
    let run = case
        .hook(answered("voltage", Value::Quantity(volts(12, 0))))
        .run();
    assert_eq!(
        refusal(&run),
        Some(RefusalError::ArgUnfit(vec![UnfitArg {
            from: "arg:voltage".to_owned(),
            got: LineValue::Known(Value::Quantity(volts(12, 0))),
        }]))
    );
    assert!(run.members().iter().all(|member| *member != "set"));
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    assert!(
        lines.contains(
            &"verdict expect file/test:1 not_evaluated:earlier_error samples=0".to_owned()
        ) && lines.contains(&"leave test file/test:1 stopped_on_error @0".to_owned()),
        "{lines:#?}"
    );
    let mut case = Case::ecu(&[SET_FROM_LET]);
    case.registry = ranged();
    let run = case
        .hook(answered("voltage", Value::Quantity(volts(8, 0))))
        .run();
    assert_eq!(refusal(&run), None);
    assert!(run.members().contains(&"set"), "{:?}", run.members());
    let run = Case::ecu(&[SET_FROM_LET])
        .hook(answered("voltage", Value::Word(name("high"))))
        .run();
    assert_eq!(
        refusal(&run),
        Some(RefusalError::ArgUnfit(vec![UnfitArg {
            from: "arg:voltage".to_owned(),
            got: LineValue::Known(Value::Word(name("high"))),
        }]))
    );
    assert!(run.members().iter().all(|member| *member != "set"));
}

/// The same rule for the argument of a read: `probe.read32 addr=$a` with an `$a` that holds an
/// integer, not an address, is refused (`read` line `refused`, `arg_unfit`), and the check that
/// reads it errs. Catches: the check of declared values on verb calls only.
#[test]
fn a_reading_argument_a_let_filled_is_held_against_its_declared_type() {
    let text = "\
uses debugger probe

test Read
  let a = probe.read32 addr=0x1FFF0000
  expect probe.read32 addr=$a == 0
";
    // The plan is built against a `read32` whose field is an address, so `$a` is typed as one;
    // the engine and the twins are given the std `read32`, whose field is an integer, and the
    // run fills `$a` with an integer.
    let address_field = std_with(|types| {
        for reading in types
            .iter_mut()
            .filter(|declared| declared.id.name.as_str() == "debugger")
            .flat_map(|declared| declared.readings.iter_mut())
            .filter(|reading| reading.name.as_str() == "read32")
        {
            for field in &mut reading.fields {
                field.value_type = ValueType::Address;
            }
        }
    });
    let lines = Case::ecu(&[text])
        .plan_registry(address_field)
        .hook(answered("read32", Value::Int(5)))
        .lines();
    let part = between(&lines, "read probe.read32(addr=5", "leave test");
    assert_lines(
        &part,
        &[
            "read probe.read32(addr=5,mask=4294967295) line @- refused:arg_unfit",
            "verdict expect file/test:1 error samples=0",
            "leave test file/test:1 stopped_on_error @0",
        ],
    );
}

/// The body of a test that repeats one check `$n` times, `$n` read by a `let`.
const REPEATED: &str = "\
uses debugger probe
uses supply main

test Rounds
  let n = probe.read32 addr=0x1FFF0000
  repeat $n
    expect main.output == off
  expect main.output == off
";

/// F4: a `repeat` count a `let` read is used as it is: 2 runs two rounds; -1 and
/// `MAX_REPEAT + 1` are the node's error (its check errs, the body stops `stopped_on_error`, the
/// check after it is not evaluated), never 0 rounds or the bound. Catches: a count below 0 run
/// as no round without a word, a count above the bound clipped or run, a valid count refused.
#[test]
fn a_repeat_count_outside_zero_to_max_repeat_is_the_nodes_error() {
    let lines = Case::ecu(&[REPEATED])
        .hook(answered("read32", Value::Int(2)))
        .lines();
    let rounds = lines
        .iter()
        .filter(|line| line.starts_with("enter iteration"))
        .count();
    assert_eq!(rounds, 2, "{lines:#?}");
    for count in [-1, i128::from(hbs_plan::MAX_REPEAT) + 1] {
        let lines = Case::ecu(&[REPEATED])
            .hook(answered("read32", Value::Int(count)))
            .lines();
        let part = between(&lines, "let n", "leave test");
        let filled = format!("let n file/test:1 probe.read32={count} measured");
        assert_lines(
            &part,
            &[
                filled.as_str(),
                "verdict expect file/test:1 error samples=0",
                "verdict expect file/test:1 not_evaluated:earlier_error samples=0",
                "leave test file/test:1 stopped_on_error @0",
            ],
        );
    }
}

/// The std types with a level `main.delay` whose one field is a duration, polled as the
/// supply's levels are (no std reading holds a duration; the twin has none and a hook answers).
pub(super) fn with_delay() -> hbs_catalog::Registry {
    std_with(|types| {
        let Some(supply) = types
            .iter_mut()
            .find(|declared| declared.id.name.as_str() == "supply")
        else {
            panic!("the std pack has no supply");
        };
        let Some(voltage) = supply.reading(&name("voltage")).cloned() else {
            panic!("the supply has no voltage");
        };
        let mut field = voltage.fields[0].clone();
        field.name = name("delay");
        field.value_type = ValueType::Quantity(Dimension::Duration);
        field.unit = Some(unit("s"));
        supply.readings.push(Reading {
            name: name("delay"),
            fields: vec![field],
            ..voltage
        });
    })
}

/// F7: a time a `let` read that is no duration (below zero) is the node's error with nothing
/// sent: a `wait $d` writes no `wait` line, writes its `node_error` with the value (FX-ENG2,
/// FR-FNA-4: the node has no judging line to err on) and stops the body; an action whose window
/// is `within $d` is not called, its window line errs. Catches: a negative time taken as an input
/// the run does not wait for (the engine refusing the host's answer), the action sent before its
/// window is known, a time clipped to 0, an error of the wait the record does not hold.
#[test]
fn a_time_a_let_read_below_zero_is_the_nodes_error() {
    let waits = "\
uses supply main

test Waits
  let d = main.delay
  wait $d
  expect main.output == off
";
    let mut case = Case::ecu(&[waits]).hook(answered("delay", Value::Quantity(seconds(-1, 0))));
    case.registry = with_delay();
    let lines = case.lines();
    let part = between(&lines, "let d", "leave test");
    assert_lines(
        &part,
        &[
            "let d file/test:1 main.delay=-1 s measured",
            "node_error file/test:1 wait invalid_duration=-1 s",
            "verdict expect file/test:1 not_evaluated:earlier_error samples=0",
            "leave test file/test:1 stopped_on_error @0",
        ],
    );
    let windowed = "\
uses supply main

test Window
  let d = main.delay
  main.set voltage=12V limit=2A
    within $d
      expect main.output == off
";
    let mut case = Case::ecu(&[windowed]).hook(answered("delay", Value::Quantity(seconds(-1, 0))));
    case.registry = with_delay();
    let run = case.run();
    assert!(
        run.members().iter().all(|member| *member != "set"),
        "{:?}",
        run.members()
    );
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "let d", "leave test");
    assert_lines(
        &part,
        &[
            "let d file/test:1 main.delay=-1 s measured",
            "verdict expect file/test:1 error samples=0",
            "leave test file/test:1 stopped_on_error @0",
        ],
    );
}
