//! Contract change SLOT-C (ADR 0067; `hbs_plan.md`, "SLOT-C"): the slot types of a plan and the
//! skeleton of the key rule, and the hand plan timeline of the slot fixture checked against the
//! file it was written from (fixtures rule 8: two hand forms of one thing are compared early).

use hbs_catalog::ReadingClass;
use hbs_plan::step_slot::{StepSlotError, observed_key};
use hbs_plan::{ObservedReading, PlanValue};
use hbs_schema::Value;
use hbs_schema::fixtures::name;

const SLOT_HBT: &str = include_str!("../../../../fixtures/s13/slot/syntax/slot.hbt");
const SLOT_PLAN: &str = include_str!("../../../../fixtures/s13/slot/plan/slot.timeline");

/// The key rule is the stage skeleton: it answers `NotInThisStage` and no key. Catches a
/// skeleton that makes up a key (a key the binder never checked would let `then` lines of two
/// streams pass as one ordered expectation); package SLOT-N1 replaces this test with the cases
/// of `then-other-source`.
#[test]
fn the_key_rule_is_a_skeleton() {
    let frame = ObservedReading {
        role: name("BUS_B"),
        reading: name("frame"),
        field: name("data"),
        args: vec![(name("id"), PlanValue::Literal(Value::Int(256)))],
        class: ReadingClass::Event,
        poll_period: None,
        effective_period: None,
    };
    assert_eq!(observed_key(&frame), Err(StepSlotError::NotInThisStage));
}

/// One line of the hand plan timeline: test line, slot line, length, anchor, from, to.
fn planned() -> Vec<(usize, usize, u64, String, u64, u64)> {
    let mut lines = SLOT_PLAN.lines();
    assert_eq!(lines.next(), Some("hbs-slot-plan 1"));
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let cells: Vec<&str> = line.split(' ').collect();
            let [test, slot, length, anchor, span] = cells.as_slice() else {
                panic!("five cells: {line}");
            };
            let Some((from, to)) = span.split_once("..") else {
                panic!("an interval: {line}");
            };
            let number = |text: &str| -> u64 {
                text.parse()
                    .unwrap_or_else(|error| panic!("{text}: {error}"))
            };
            (
                number(test) as usize,
                number(slot) as usize,
                number(length),
                (*anchor).to_owned(),
                number(from),
                number(to),
            )
        })
        .collect()
}

/// The hand timeline names the `slot` lines of the hand file under their tests, each length is
/// the one the line writes, a chain starts at 0 and a grid slot starts at the previous slot's
/// end. Catches a fixture that names another line, a length typed otherwise than the file, or
/// a grid start that is not the previous nominal end (the rule the timeline stands for).
#[test]
fn the_hand_plan_timeline_is_the_hand_files() {
    let lines: Vec<&str> = SLOT_HBT.lines().collect();
    let mut previous_end = None;
    let rows = planned();
    assert_eq!(rows.len(), 4);
    for (test, slot, length, anchor, from, to) in rows {
        assert!(lines[test - 1].starts_with("test "), "line {test}");
        let written = lines[slot - 1].trim_start();
        let Some(spelled) = written.strip_prefix("slot ") else {
            panic!("line {slot} is no slot line: {written}");
        };
        let Some(ms) = spelled.strip_suffix(" ms") else {
            panic!("line {slot}: {spelled}");
        };
        let ms: u64 = ms.parse().unwrap_or_else(|error| panic!("{ms}: {error}"));
        assert_eq!(length, ms * 1_000_000, "line {slot}");
        assert_eq!(to - from, length, "line {slot}");
        match anchor.as_str() {
            "start" => assert_eq!(from, 0, "line {slot}"),
            "grid" => assert_eq!(Some(from), previous_end, "line {slot}"),
            other => panic!("line {slot}: anchor {other}"),
        }
        previous_end = Some(to);
    }
}
