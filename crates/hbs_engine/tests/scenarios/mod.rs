//! The simulator scenarios on the twin port (description document, section 13): the runnable
//! plan of each scenario runs against the twins of its DUT profile and model, and the record
//! lines the engine gives are the reference record without its header and tail
//! (`hbs_record::fixtures::events_<id>()`). The call log is the twin's call table
//! (`hbs_sim.md` 13.2): a refused call is not in it.

use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign, sim_board_a, sim_board_a_foreign};
use hbs_bench::{DutProfile, SimModel};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{CallCause, CallKind, RunEnd};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass,
};
use hbs_record::fixtures::{
    events_fail_current, events_fail_teardown, events_foreign_setpoint, events_no_verdict,
    events_nothing, events_pass,
};
use hbs_record::{Event, EventBody};

use crate::harness::{Ran, Twin, drive, engine, started};
use crate::lines::assert_lines;

/// The lines of a reference record that the engine writes: all but the header and the tail.
pub fn engine_lines(events: Vec<Event>) -> Vec<EventBody> {
    events
        .into_iter()
        .map(|event| event.body)
        .filter(|body| !matches!(body, EventBody::Header(_) | EventBody::Tail))
        .collect()
}

fn on_twin(plan: RunnablePlan, dut: DutProfile, model: SimModel) -> Ran {
    let registry = registry_std();
    let mut engine = engine(plan, &registry, &dut);
    let mut port = Twin::new(&registry, &dut, Some(&model));
    drive(&mut engine, started(&["main"]), &mut port)
}

/// The calls of `pass` and `sim_lost`'s plan on the twin: set, the precondition read, on, the
/// window's samples (current and voltage at 0, P, 2P and 3P, then voltage alone up to 10P), the
/// check, the teardown's off and the confirm read (the safe request is not a call).
fn pass_members() -> Vec<&'static str> {
    let mut members = vec!["set", "setpoint", "on"];
    for _ in 0..4 {
        members.extend(["current", "voltage"]);
    }
    members.extend(["voltage"; 7]);
    members.extend(["output", "off", "output"]);
    members
}

#[test]
fn pass_gives_the_reference_lines() {
    let ran = on_twin(runnable_pass(), dut_board_a(), sim_board_a());
    assert_lines(&ran.lines, &engine_lines(events_pass()), "pass");
    assert_eq!(ran.end, RunEnd::Completed);
    assert_eq!(ran.members(), pass_members());
    let causes: Vec<CallCause> = ran.calls.iter().map(|call| call.cause).collect();
    assert_eq!(causes[1], CallCause::Precondition);
    assert_eq!(causes[3], CallCause::Window);
    assert_eq!(causes[18], CallCause::Line);
    assert_eq!(causes[20], CallCause::SafeConfirm);
    assert_eq!(ran.calls[2].kind, CallKind::Verb);
    assert_eq!(ran.calls[3].kind, CallKind::Reading);
}

#[test]
fn fail_current_gives_the_reference_lines() {
    let ran = on_twin(runnable_fail_current(), dut_board_a(), sim_board_a());
    assert_lines(
        &ran.lines,
        &engine_lines(events_fail_current()),
        "fail_current",
    );
    // Every instant reads both lines; the expect fails at the end of the window, the always is
    // read and passes at the same instant, the check after the wait is not run.
    let mut members = vec!["set", "setpoint", "on"];
    for _ in 0..11 {
        members.extend(["current", "voltage"]);
    }
    members.extend(["off", "output"]);
    assert_eq!(ran.members(), members);
}

#[test]
fn fail_teardown_gives_the_reference_lines() {
    let ran = on_twin(runnable_fail_teardown(), dut_board_a(), sim_board_a());
    assert_lines(
        &ran.lines,
        &engine_lines(events_fail_teardown()),
        "fail_teardown",
    );
}

#[test]
fn foreign_setpoint_refuses_the_on_and_never_calls_it() {
    let ran = on_twin(
        runnable_foreign_setpoint(),
        dut_board_a_foreign(),
        sim_board_a_foreign(),
    );
    assert_lines(
        &ran.lines,
        &engine_lines(events_foreign_setpoint()),
        "foreign_setpoint",
    );
    assert_eq!(ran.members(), ["setpoint", "output", "off", "output"]);
}

#[test]
fn no_verdict_gives_the_reference_lines() {
    let ran = on_twin(runnable_no_verdict(), dut_board_a(), sim_board_a());
    assert_lines(&ran.lines, &engine_lines(events_no_verdict()), "no_verdict");
    assert_eq!(ran.members(), ["set", "setpoint", "on", "off", "output"]);
}

/// A plan without tests ends at once: no safe plan, no line.
#[test]
fn nothing_ends_at_once() {
    let ran = on_twin(runnable_nothing(), dut_board_a(), sim_board_a());
    assert_lines(&ran.lines, &engine_lines(events_nothing()), "nothing");
    assert!(ran.calls.is_empty());
    assert_eq!(ran.asked.len(), 1, "{:?}", ran.asked);
    assert_eq!(ran.end, RunEnd::Completed);
}

/// Determinism (guarantee 4): the same plan, declarations, configuration and inputs give the
/// same effects, twice.
#[test]
fn the_same_inputs_give_the_same_effects() {
    for (plan, dut, model) in [
        (
            runnable_pass as fn() -> RunnablePlan,
            dut_board_a(),
            sim_board_a(),
        ),
        (runnable_fail_current, dut_board_a(), sim_board_a()),
        (
            runnable_foreign_setpoint,
            dut_board_a_foreign(),
            sim_board_a_foreign(),
        ),
    ] {
        let first = on_twin(plan(), dut.clone(), model.clone());
        let second = on_twin(plan(), dut, model);
        assert_eq!(first, second);
    }
}
