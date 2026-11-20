//! The two hand-made forms of each scenario against each other (plan 5, rule 8; acceptance
//! criterion 5): every step reference of `hbs_record::fixtures::events_<id>()` names a place of
//! `hbs_plan::fixtures::plan_<id>()` of the kind that fits the line, and the members that both
//! forms hold agree (title, role, verb, arguments, reading, mode, duration, safe verb, the
//! refusing diagnostics and the roles of the header).
//!
//! Both fixtures are expectations of the engine: S1-11 compares the engine's lines with the
//! events while it runs the plans. A step that names nothing of the plan, or the wrong kind of
//! line, would make that comparison fail for a reason that is not in the engine.

use hbs_catalog::fixtures::registry_std;
use hbs_plan::fixtures::plan_demo_fan_limit;
use hbs_plan::{
    Invoke, Observation, ObserveMode, ObservedReading, ObservedSource, Observer, Plan,
    PlanNodeKind, PlanRole, PlanTest, PlanValue, WindowEntry,
};
use hbs_record::fixtures::events_demo_fan_limit;
use hbs_record::{Event, EventBody, LineLimitNote, LineValue, Mode, ReadCause};
use hbs_schema::{DiagnosticData, Name, Nanos, Severity, StepRef, Value};

use crate::support::scenarios;

/// What a step reference of the plan names.
enum Place<'p> {
    Test(&'p PlanTest),
    Invoke(&'p Invoke),
    Observer(&'p Observer),
    Check(&'p Observation),
    Wait(Nanos),
}

/// The reading an observation of the stage-1 plans reads.
fn read_of(observation: &Observation) -> &ObservedReading {
    match &observation.source {
        ObservedSource::Reading(reading) => reading,
        other => panic!("a stage-1 plan observes readings only: {other:?}"),
    }
}

/// A value of a stage-1 plan: as written.
fn written(value: &PlanValue) -> Value {
    match value {
        PlanValue::Literal(value) => value.clone(),
        other => panic!("a stage-1 plan holds values as written: {other:?}"),
    }
}

/// A duration of a stage-1 plan, in ns.
fn nanos(value: &PlanValue) -> Nanos {
    match written(value) {
        Value::Quantity(duration) => duration
            .to_nanos()
            .unwrap_or_else(|error| panic!("a duration of whole ns: {error:?}")),
        other => panic!("a duration is a quantity: {other:?}"),
    }
}

/// What safing sends for a role of a stage-1 plan.
fn safe_of(role: &PlanRole) -> &hbs_plan::PlanSafe {
    role.reach()
        .unwrap_or_else(|| panic!("a stage-1 role reaches its safe state"))
}

/// Every place of the plan with its step, in plan order.
fn places(plan: &Plan) -> Vec<(&StepRef, Place<'_>)> {
    let mut places = Vec::new();
    for test in plan.tests() {
        places.push((&test.step, Place::Test(test)));
        let nodes = test.setup.iter().chain(&test.body).chain(&test.teardown);
        for node in nodes {
            match &node.kind {
                PlanNodeKind::Invoke(invoke) => {
                    places.push((&node.step, Place::Invoke(invoke)));
                    for window in &invoke.windows {
                        for entry in &window.entries {
                            let WindowEntry::Observer(observer) = entry else {
                                panic!("a stage-1 window holds judging lines only");
                            };
                            places.push((&observer.step, Place::Observer(observer)));
                        }
                    }
                }
                PlanNodeKind::Check(observation) => {
                    places.push((&node.step, Place::Check(observation)));
                }
                PlanNodeKind::Wait { duration } => {
                    places.push((&node.step, Place::Wait(nanos(duration))))
                }
                other => panic!("a plan node of stage 1 has no other kind: {other:?}"),
            }
        }
    }
    places
}

fn place<'a, 'p>(
    id: &str,
    places: &'a [(&'p StepRef, Place<'p>)],
    step: &StepRef,
    n: u64,
) -> &'a Place<'p> {
    match places.iter().find(|(candidate, _)| *candidate == step) {
        Some((_, found)) => found,
        None => panic!("{id}: the step of line {n} names no place of the plan: {step:?}"),
    }
}

/// The place of every step is one place: no two places of a plan share a step.
#[test]
fn every_place_of_a_plan_fixture_has_its_own_step() {
    for scenario in scenarios() {
        let plan = (scenario.plan)();
        let places = places(&plan);
        for (index, (step, _)) in places.iter().enumerate() {
            let later = places[index + 1..].iter().any(|(other, _)| other == step);
            assert!(
                !later,
                "{}: two places share the step {step:?}",
                scenario.id
            );
        }
    }
}

#[test]
fn every_step_of_the_events_names_a_place_of_the_plan_that_fits_the_line() {
    let registry = registry_std();
    for scenario in scenarios() {
        let id = scenario.id;
        let plan = (scenario.plan)();
        let places = places(&plan);
        let mut stepped = 0;
        for event in (scenario.events)() {
            let Event { n, body, .. } = event;
            match &body {
                EventBody::Enter(enter) => {
                    let Place::Test(test) = place(id, &places, &enter.step, n) else {
                        panic!("{id}: enter {n} names no test");
                    };
                    assert_eq!(
                        enter.title.as_ref(),
                        Some(&test.title),
                        "{id}: title of enter {n}"
                    );
                }
                EventBody::Leave(leave) => {
                    let Place::Test(_) = place(id, &places, &leave.step, n) else {
                        panic!("{id}: leave {n} names no test");
                    };
                }
                EventBody::Action(action) => {
                    let Place::Invoke(invoke) = place(id, &places, &action.step, n) else {
                        panic!("{id}: action {n} names no action line");
                    };
                    assert_eq!(action.role, invoke.role, "{id}: role of action {n}");
                    assert_eq!(action.verb, invoke.verb, "{id}: verb of action {n}");
                    let args: Vec<(Name, LineValue)> = invoke
                        .args
                        .iter()
                        .map(|(name, value)| (name.clone(), written(value).into()))
                        .collect();
                    assert_eq!(action.args, args, "{id}: arguments of action {n}");
                    // The notes on written arguments are the ones the static check saw; the
                    // guard adds the notes on read-back fields, which the plan cannot hold.
                    let from_arguments: Vec<_> = action
                        .below_min
                        .iter()
                        .filter(|note| note.from.starts_with("arg:"))
                        .cloned()
                        .collect();
                    let planned: Vec<LineLimitNote> =
                        invoke.below_min.iter().cloned().map(Into::into).collect();
                    assert_eq!(from_arguments, planned, "{id}: below_min of {n}");
                }
                EventBody::Read(read) => match read.cause {
                    ReadCause::SafeConfirm => {
                        assert_eq!(read.step, None, "{id}: confirm read {n} has a step");
                        let safe = plan.roles().iter().find(|role| role.role == read.role);
                        let Some(safe) = safe else {
                            panic!("{id}: confirm read {n} of a role the plan does not bind");
                        };
                        let confirm = read_of(&safe_of(safe).confirm);
                        assert_eq!(read.reading, confirm.reading, "{id}: read {n}");
                    }
                    cause => {
                        let Some(step) = &read.step else {
                            panic!("{id}: read {n} has no step");
                        };
                        match (cause, place(id, &places, step, n)) {
                            (ReadCause::Precondition, Place::Invoke(invoke)) => {
                                assert_eq!(read.role, invoke.role, "{id}: role of read {n}");
                                let fresh = registry.types().iter().find_map(|kind| {
                                    kind.verb(&invoke.verb).map(|verb| &verb.requires_fresh)
                                });
                                let Some(fresh) = fresh else {
                                    panic!("{id}: read {n} is before an undeclared verb");
                                };
                                assert!(fresh.contains(&read.reading), "{id}: read {n}");
                            }
                            (ReadCause::Window, Place::Observer(observer)) => {
                                let observation = read_of(&observer.observation);
                                assert_eq!(read.role, observation.role, "{id}: read {n}");
                                assert_eq!(read.reading, observation.reading, "{id}: read {n}");
                            }
                            (ReadCause::Line, Place::Check(observation)) => {
                                let observation = read_of(observation);
                                assert_eq!(read.role, observation.role, "{id}: read {n}");
                                assert_eq!(read.reading, observation.reading, "{id}: read {n}");
                            }
                            _ => panic!("{id}: read {n} ({cause:?}) names a line of another kind"),
                        }
                    }
                },
                EventBody::Wait(wait) => {
                    let Place::Wait(duration) = place(id, &places, &wait.step, n) else {
                        panic!("{id}: wait {n} names no wait line");
                    };
                    let Some(late) = wait.late else {
                        panic!("{id}: wait {n} has no lateness");
                    };
                    let waited = wait.t.end.0 - wait.t.start.0 - late;
                    assert_eq!(waited, duration.0, "{id}: duration of wait {n}");
                }
                EventBody::Verdict(verdict) => match place(id, &places, &verdict.step, n) {
                    Place::Observer(observer) => {
                        let mode = match observer.mode {
                            ObserveMode::Expect => Mode::Expect,
                            ObserveMode::Always => Mode::Always,
                            ObserveMode::Never => Mode::Never,
                        };
                        assert_eq!(verdict.mode, mode, "{id}: mode of verdict {n}");
                    }
                    Place::Check(_) => assert_eq!(verdict.mode, Mode::Expect, "{id}: {n}"),
                    _ => panic!("{id}: verdict {n} names no judging line"),
                },
                EventBody::SafePlan(safe_plan) => {
                    let bound = plan.roles().iter().find(|role| role.role == safe_plan.role);
                    let Some(bound) = bound else {
                        panic!("{id}: safe plan {n} of a role the plan does not bind");
                    };
                    for line in &safe_plan.plan {
                        assert_eq!(line.target, safe_of(bound).verb, "{id}: target in {n}");
                    }
                }
                EventBody::Safe(safe) => {
                    let bound = plan.roles().iter().any(|role| role.role == safe.role);
                    assert!(bound, "{id}: safe {n} of a role the plan does not bind");
                }
                EventBody::EndState(end) => {
                    let bound = plan.roles().iter().any(|role| role.role == end.role);
                    assert!(
                        bound,
                        "{id}: end state {n} of a role the plan does not bind"
                    );
                }
                EventBody::Header(header) => {
                    let roles: Vec<_> = header
                        .roles
                        .iter()
                        .map(|role| (&role.role, &role.type_id))
                        .collect();
                    let bound: Vec<_> = plan
                        .roles()
                        .iter()
                        .map(|role| (&role.role, &role.type_id))
                        .collect();
                    assert_eq!(roles, bound, "{id}: roles of the header");
                }
                EventBody::Refused(refused) => {
                    let refusing: Vec<_> = plan
                        .diagnostics()
                        .iter()
                        .filter(|diagnostic| {
                            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
                        })
                        .collect();
                    assert_eq!(refused.diagnostics.len(), refusing.len(), "{id}: refused");
                    let file = plan.tests().first().map(|test| &test.step.input);
                    for (line, diagnostic) in refused.diagnostics.iter().zip(refusing) {
                        assert_eq!(Some(&line.input), file, "{id}: file of a refusal");
                        assert_eq!(line.kind, diagnostic.kind.0, "{id}: kind of a refusal");
                        assert_eq!(line.range, diagnostic.range, "{id}: range of a refusal");
                        assert_eq!(line.severity, diagnostic.severity, "{id}: severity");
                        assert_eq!(line.layer, diagnostic.layer, "{id}: layer");
                        let note = match &diagnostic.data {
                            DiagnosticData::Limit(note) => Some(LineLimitNote::from(note.clone())),
                            _ => None,
                        };
                        assert_eq!(line.exceeded, note, "{id}: limit of a refusal");
                    }
                }
                _ => {}
            }
            let has_step = matches!(
                body,
                EventBody::Enter(_)
                    | EventBody::Leave(_)
                    | EventBody::Action(_)
                    | EventBody::Wait(_)
                    | EventBody::Verdict(_)
            ) || matches!(&body, EventBody::Read(read) if read.step.is_some());
            if has_step {
                stepped += 1;
            }
        }
        // `limit_static` and `nothing` enter no test; every other record has stepped lines.
        let expected_none = matches!(id, "limit_static" | "nothing");
        assert_eq!(
            stepped == 0,
            expected_none,
            "{id}: lines with a step: {stepped}"
        );
    }
}

/// S2-C3 row j1 (plan 5, the early check of the two hand forms): the stage-2 record of
/// `demo_fan_limit` against `plan_demo_fan_limit()`. The header binds the roles of the plan,
/// the refusal is the plan's one error with its file, range, kind, severity, layer and limit
/// note, and no line has a step (no test is entered). A refusal at another range or with
/// another limit, bound or value, a header role the plan does not bind, or a stepped line fails
/// here. The other stage-2 records are not written yet (`hbs_record.md` 16.5).
#[test]
fn the_stage_two_records_bind_the_roles_and_refusals_of_their_plans() {
    let cases = [(
        "demo_fan_limit",
        events_demo_fan_limit(),
        plan_demo_fan_limit(),
    )];
    for (id, events, plan) in cases {
        let mut refusals = 0;
        for event in &events {
            match &event.body {
                EventBody::Header(header) => {
                    let roles: Vec<_> = header
                        .roles
                        .iter()
                        .map(|role| (&role.role, &role.type_id))
                        .collect();
                    let bound: Vec<_> = plan
                        .roles()
                        .iter()
                        .map(|role| (&role.role, &role.type_id))
                        .collect();
                    assert_eq!(roles, bound, "{id}: roles of the header");
                }
                EventBody::Refused(refused) => {
                    refusals += 1;
                    let refusing: Vec<_> = plan
                        .diagnostics()
                        .iter()
                        .filter(|diagnostic| {
                            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
                        })
                        .collect();
                    assert_eq!(refused.diagnostics.len(), refusing.len(), "{id}: refused");
                    let file = plan.tests().first().map(|test| &test.step.input);
                    for (line, diagnostic) in refused.diagnostics.iter().zip(refusing) {
                        assert_eq!(Some(&line.input), file, "{id}: file of a refusal");
                        assert_eq!(line.kind, diagnostic.kind.0, "{id}: kind of a refusal");
                        assert_eq!(line.range, diagnostic.range, "{id}: range of a refusal");
                        assert_eq!(line.severity, diagnostic.severity, "{id}: severity");
                        assert_eq!(line.layer, diagnostic.layer, "{id}: layer");
                        let note = match &diagnostic.data {
                            DiagnosticData::Limit(note) => Some(LineLimitNote::from(note.clone())),
                            _ => None,
                        };
                        assert_eq!(line.exceeded, note, "{id}: limit of a refusal");
                    }
                }
                EventBody::Enter(_)
                | EventBody::Leave(_)
                | EventBody::Action(_)
                | EventBody::Read(_)
                | EventBody::Wait(_)
                | EventBody::Verdict(_) => panic!("{id}: line {} is a line of a test", event.n),
                _ => {}
            }
        }
        assert_eq!(refusals, 1, "{id}: refusal lines");
    }
}
