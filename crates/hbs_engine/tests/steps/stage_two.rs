//! S2-C3 row j1 (plan 5, the early check of the two hand forms): every stage-2 reference record
//! of `hbs_record::fixtures` against the plan fixture of its scenario (contract 25,
//! `hbs_plan::fixtures::plan_<id>()`).
//!
//! - The header binds the roles of the plan, in the plan's order.
//! - Every step of a line names a place of the plan of the kind that fits the line, once the
//!   engine's `iter:<i>` segments are taken out of its path (`hbs_plan.md` 3.2: the plan's own
//!   steps have none). The members both forms hold agree: titles, roles, verbs, arguments,
//!   readings and their arguments, modes, the `stimulus_unconfirmed` note (both ways: a note
//!   only on a line whose stimulus is unconfirmed, and on every passed `never` of such a line,
//!   E7), slot names, the stream a barrier is set on, handles, safe verbs.
//! - A file scope's `enter` and `leave` name the first line of that scope.
//! - The refusal of `demo_fan_limit` is the plan's one error, with its file, range, kind,
//!   severity, layer and limit note, and that record has no stepped line.
//!
//! Both fixtures are expectations of the engine of S2-N14, which compares its lines with the
//! events while it runs the plans (`hbs_engine.md` 16.15). A record whose step names nothing
//! of the plan, or a line of another kind, would fail that comparison for a reason that is not
//! in the engine.

use hbs_plan::fixtures::{
    plan_demo_fan, plan_demo_fan_limit, plan_pair, plan_s1_boot, plan_s2_flash, plan_s3_cycle,
    plan_stream_faults, plan_suite,
};
use hbs_plan::{
    Invoke, ObserveMode, ObservedReading, ObservedSource, Observer, Plan, PlanCall, PlanLet,
    PlanNode, PlanNodeKind, PlanStart, PlanStep, PlanTest, PlanValue, PlanWindow, SlotId,
    WindowEntry,
};
use hbs_record::fixtures::{
    events_demo_fan, events_demo_fan_limit, events_pair, events_s1_boot, events_s2_flash,
    events_s3_cycle, events_stream_faults, events_suite,
};
use hbs_record::{
    Event, EventBody, LineLimitNote, LineValue, Mode, ReadCause, ResourceOp, ScopeKind, StreamRef,
    VerdictNote,
};
use hbs_schema::{DiagnosticData, Name, ScopeSeg, Severity, StepRef, Value, Verdict};

/// What a step of a stage-2 plan names.
enum Place<'p> {
    Test(&'p PlanTest),
    Step(&'p PlanStep),
    Call(&'p PlanCall),
    Loop,
    Invoke(&'p Invoke),
    /// A judging line of a window, or a `watch` line (`true`).
    Observer(&'p Observer, bool),
    WindowLet(&'p PlanLet),
    Let(SlotId, &'p ObservedSource),
    Check(&'p ObservedSource),
    Wait,
    WaitUntil(&'p ObservedSource),
    Start(&'p PlanStart),
    Stop,
    Attach,
}

fn windows<'p>(places: &mut Vec<(&'p StepRef, Place<'p>)>, windows: &'p [PlanWindow]) {
    for window in windows {
        for entry in &window.entries {
            match entry {
                WindowEntry::Observer(observer) => {
                    places.push((&observer.step, Place::Observer(observer, false)));
                }
                WindowEntry::Let(planned) => {
                    places.push((&planned.step, Place::WindowLet(planned)))
                }
                // The stage-two plans of these cases hold no ordered expectation (ADR 0067).
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        places.push((&line.step, Place::Observer(line, false)));
                    }
                }
            }
        }
    }
}

fn nodes<'p>(places: &mut Vec<(&'p StepRef, Place<'p>)>, list: &'p [PlanNode]) {
    for node in list {
        let step = &node.step;
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                places.push((step, Place::Invoke(invoke)));
                windows(places, &invoke.windows);
            }
            PlanNodeKind::Wait { .. } => places.push((step, Place::Wait)),
            PlanNodeKind::Check(observation) => {
                places.push((step, Place::Check(&observation.source)));
            }
            PlanNodeKind::Step(planned) => {
                places.push((step, Place::Step(planned)));
                nodes(places, &planned.nodes);
            }
            PlanNodeKind::Call(call) => {
                places.push((step, Place::Call(call)));
                nodes(places, &call.nodes);
                windows(places, &call.windows);
            }
            PlanNodeKind::WaitUntil { observation, .. } => {
                places.push((step, Place::WaitUntil(&observation.source)));
            }
            PlanNodeKind::Let { slot, reading } => places.push((step, Place::Let(*slot, reading))),
            PlanNodeKind::Window(window) => windows(places, std::slice::from_ref(window)),
            PlanNodeKind::Start(start) => {
                places.push((step, Place::Start(start)));
                windows(places, &start.windows);
            }
            PlanNodeKind::Stop { .. } => places.push((step, Place::Stop)),
            PlanNodeKind::Attach { .. } => places.push((step, Place::Attach)),
            PlanNodeKind::Repeat { nodes: inner, .. }
            | PlanNodeKind::ForEach { nodes: inner, .. } => {
                places.push((step, Place::Loop));
                nodes(places, inner);
            }
            other => panic!("a node kind the stage-2 scenarios do not hold: {other:?}"),
        }
    }
}

/// Every place of the plan with its step: the file scopes' lines, then each test with its
/// watches and its three sections.
fn places(plan: &Plan) -> Vec<(&StepRef, Place<'_>)> {
    let mut places = Vec::new();
    for scope in plan.scopes() {
        nodes(&mut places, &scope.setup);
        nodes(&mut places, &scope.teardown);
    }
    for test in plan.tests() {
        places.push((&test.step, Place::Test(test)));
        for watch in &test.watches {
            places.push((&watch.step, Place::Observer(watch, true)));
        }
        nodes(&mut places, &test.setup);
        nodes(&mut places, &test.body);
        nodes(&mut places, &test.teardown);
    }
    places
}

/// The step as the plan holds it: the engine's `iter:<i>` segments taken out.
fn planned(step: &StepRef) -> StepRef {
    StepRef {
        input: step.input.clone(),
        line: step.line,
        path: step
            .path
            .iter()
            .filter(|segment| !matches!(segment, ScopeSeg::Iter(_)))
            .cloned()
            .collect(),
    }
}

fn place<'a, 'p>(
    id: &str,
    places: &'a [(&'p StepRef, Place<'p>)],
    step: &StepRef,
    n: u64,
) -> &'a Place<'p> {
    let wanted = planned(step);
    match places.iter().find(|(candidate, _)| **candidate == wanted) {
        Some((_, found)) => found,
        None => panic!("{id}: the step of line {n} names no place of the plan: {step:?}"),
    }
}

/// A value of the plan as it is sent: as written, the profile's value, or the declared default.
fn sent(value: &PlanValue) -> Option<Value> {
    match value {
        PlanValue::Literal(value) | PlanValue::Default(value) => Some(value.clone()),
        PlanValue::Dut { value, .. } => Some(value.clone()),
        _ => None,
    }
}

fn line_args(args: &[(Name, PlanValue)]) -> Vec<(Name, LineValue)> {
    args.iter()
        .map(|(name, value)| match sent(value) {
            Some(value) => (name.clone(), value.into()),
            None => panic!("an argument of a stage-2 record that the run fills in: {name:?}"),
        })
        .collect()
}

fn reading_of(source: &ObservedSource) -> &ObservedReading {
    match source {
        ObservedSource::Reading(reading) => reading,
        other => panic!("a read of a slot: {other:?}"),
    }
}

/// The file scope whose setup or teardown a file-scope line names: the first line of it.
fn first_line_of_scope(plan: &Plan, step: &StepRef, setup: bool) -> bool {
    plan.scopes().iter().any(|scope| {
        let list = if setup { &scope.setup } else { &scope.teardown };
        list.first().is_some_and(|node| node.step == *step)
    })
}

fn check_line(
    id: &str,
    plan: &Plan,
    places: &[(&StepRef, Place<'_>)],
    events: &[Event],
    event: &Event,
) {
    let n = event.n;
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
        EventBody::Enter(enter) => match enter.scope {
            ScopeKind::FileSetup | ScopeKind::FileTeardown => {
                let setup = enter.scope == ScopeKind::FileSetup;
                assert!(
                    first_line_of_scope(plan, &enter.step, setup),
                    "{id}: enter {n}"
                );
            }
            scope => match (scope, place(id, places, &enter.step, n)) {
                (ScopeKind::Test, Place::Test(test)) => {
                    assert_eq!(
                        enter.title.as_ref(),
                        Some(&test.title),
                        "{id}: title of {n}"
                    );
                }
                (ScopeKind::Step, Place::Step(planned)) => {
                    assert_eq!(enter.title, planned.title, "{id}: title of {n}");
                }
                (ScopeKind::Call, Place::Call(call)) => {
                    assert_eq!(
                        enter.title.as_deref(),
                        Some(call.name.as_str()),
                        "{id}: {n}"
                    );
                }
                (ScopeKind::Iteration, Place::Loop) => {
                    let has_round = enter
                        .step
                        .path
                        .last()
                        .is_some_and(|segment| matches!(segment, ScopeSeg::Iter(_)));
                    assert!(
                        has_round,
                        "{id}: the round of enter {n} is not its last segment"
                    );
                    assert!(enter.iter.is_some(), "{id}: enter {n} has no round");
                }
                _ => panic!("{id}: enter {n} ({scope:?}) names a place of another kind"),
            },
        },
        EventBody::Leave(leave) => match leave.scope {
            ScopeKind::FileSetup | ScopeKind::FileTeardown => {
                let setup = leave.scope == ScopeKind::FileSetup;
                assert!(
                    first_line_of_scope(plan, &leave.step, setup),
                    "{id}: leave {n}"
                );
            }
            scope => match (scope, place(id, places, &leave.step, n)) {
                (ScopeKind::Test, Place::Test(_))
                | (ScopeKind::Step, Place::Step(_))
                | (ScopeKind::Call, Place::Call(_))
                | (ScopeKind::Iteration, Place::Loop) => {}
                _ => panic!("{id}: leave {n} ({scope:?}) names a place of another kind"),
            },
        },
        EventBody::Action(action) if action.engine_release => {
            let scope = place(id, places, &action.step, n);
            assert!(
                matches!(scope, Place::Test(_) | Place::Step(_)),
                "{id}: the release {n} names no scope"
            );
            let role = plan.roles().iter().find(|role| role.role == action.role);
            let verb = role.and_then(|role| role.reach()).map(|safe| &safe.verb);
            assert_eq!(
                verb,
                Some(&action.verb),
                "{id}: the release {n} is not the safe verb"
            );
        }
        EventBody::Action(action) => {
            let Place::Invoke(invoke) = place(id, places, &action.step, n) else {
                panic!("{id}: action {n} names no action line");
            };
            assert_eq!(action.role, invoke.role, "{id}: role of action {n}");
            assert_eq!(action.verb, invoke.verb, "{id}: verb of action {n}");
            assert_eq!(
                action.args,
                line_args(&invoke.args),
                "{id}: arguments of action {n}"
            );
        }
        EventBody::Read(read) => {
            if read.cause == ReadCause::SafeConfirm {
                assert_eq!(read.step, None, "{id}: confirm read {n} has a step");
                let role = plan.roles().iter().find(|role| role.role == read.role);
                let confirm = role
                    .and_then(|role| role.reach())
                    .map(|safe| reading_of(&safe.confirm.source));
                assert_eq!(
                    confirm.map(|reading| &reading.reading),
                    Some(&read.reading),
                    "{id}: confirm read {n}"
                );
                return;
            }
            let Some(step) = &read.step else {
                panic!("{id}: read {n} has no step");
            };
            let observed = match (read.cause, place(id, places, step, n)) {
                (ReadCause::Precondition | ReadCause::Identity, Place::Invoke(invoke)) => {
                    assert_eq!(read.role, invoke.role, "{id}: role of read {n}");
                    None
                }
                (ReadCause::Window, Place::Observer(observer, false)) => {
                    Some(reading_of(&observer.observation.source))
                }
                (ReadCause::Line, Place::Check(source))
                | (ReadCause::Let, Place::Let(_, source))
                | (ReadCause::WaitUntil, Place::WaitUntil(source)) => Some(reading_of(source)),
                (cause, _) => panic!("{id}: read {n} ({cause:?}) names a line of another kind"),
            };
            if let Some(observed) = observed {
                assert_eq!(read.role, observed.role, "{id}: role of read {n}");
                assert_eq!(read.reading, observed.reading, "{id}: reading of read {n}");
                assert_eq!(
                    read.args,
                    line_args(&observed.args),
                    "{id}: arguments of read {n}"
                );
                let fields: Vec<&Name> = read.values.iter().map(|value| &value.field).collect();
                assert_eq!(fields, [&observed.field], "{id}: field of read {n}");
            }
        }
        EventBody::Wait(wait) => match place(id, places, &wait.step, n) {
            Place::WaitUntil(_) => assert!(wait.until_met, "{id}: wait {n}"),
            Place::Wait => assert!(!wait.until_met, "{id}: wait {n}"),
            _ => panic!("{id}: wait {n} names no wait line"),
        },
        EventBody::Verdict(verdict) => {
            let (mode, unconfirmed) = match place(id, places, &verdict.step, n) {
                Place::Observer(observer, watch) => {
                    let mode = match (observer.mode, watch) {
                        (ObserveMode::Expect, false) => Mode::Expect,
                        (ObserveMode::Always, false) => Mode::Always,
                        (ObserveMode::Never, false) => Mode::Never,
                        (ObserveMode::Always, true) => Mode::WatchAlways,
                        (ObserveMode::Never, true) => Mode::WatchNever,
                        (ObserveMode::Expect, true) => panic!("{id}: a watch is not an expect"),
                    };
                    (mode, observer.stimulus_unconfirmed)
                }
                Place::Check(_) => (Mode::Expect, false),
                Place::WaitUntil(_) => (Mode::WaitUntil, false),
                Place::WindowLet(_) => (Mode::Let, false),
                _ => panic!("{id}: verdict {n} names no judging line"),
            };
            assert_eq!(verdict.mode, mode, "{id}: mode of verdict {n}");
            let noted = verdict.notes.contains(&VerdictNote::StimulusUnconfirmed);
            assert!(
                !noted || unconfirmed,
                "{id}: verdict {n} has a note its line has not"
            );
            // And the other way (E7, `hbs_engine.md` 16.4): a `never`, or the absence a watch
            // keeps, that passed on a line whose stimulus is unconfirmed carries the note.
            if unconfirmed
                && verdict.verdict == Verdict::Pass
                && matches!(verdict.mode, Mode::Never | Mode::WatchNever)
            {
                assert!(
                    noted,
                    "{id}: verdict {n} passed on an unconfirmed stimulus without the note"
                );
            }
        }
        EventBody::Mark(mark) => {
            let Place::Observer(observer, _) = place(id, places, &mark.step, n) else {
                panic!("{id}: mark {n} names no judging line");
            };
            let observed = reading_of(&observer.observation.source);
            let stream = subscribed(events, mark.stream);
            assert_eq!(
                stream,
                Some((&observed.role, &observed.reading)),
                "{id}: the stream of mark {n} is not the reading of its line"
            );
        }
        EventBody::Let(line) => {
            let slot_name = |source: &ObservedSource| {
                let observed = reading_of(source);
                (observed.role.clone(), observed.reading.clone())
            };
            let (slot, read) = match place(id, places, &line.step, n) {
                Place::WindowLet(planned) => (planned.slot, slot_name(&planned.reading)),
                Place::Let(slot, source) => (*slot, slot_name(source)),
                _ => panic!("{id}: let {n} names no let line"),
            };
            let named = plan.slots().iter().find(|candidate| candidate.id == slot);
            assert_eq!(
                named.map(|slot| &slot.name),
                Some(&line.name),
                "{id}: name of {n}"
            );
            assert_eq!(
                line.source,
                hbs_record::LetSource::Reading {
                    role: read.0,
                    reading: read.1,
                },
                "{id}: reading of {n}"
            );
        }
        EventBody::Resource(resource) => {
            let Some(step) = &resource.step else {
                panic!("{id}: resource {n} has no step");
            };
            match (resource.op, place(id, places, step, n)) {
                (ResourceOp::Start, Place::Start(start)) => {
                    let reading = resource
                        .reading
                        .as_ref()
                        .map(|(role, stream)| (role, stream));
                    assert_eq!(reading, Some((&start.role, &start.stream)), "{id}: {n}");
                }
                (ResourceOp::Stop, Place::Stop) | (ResourceOp::Attach, Place::Attach) => {}
                _ => panic!("{id}: resource {n} names a line of another kind"),
            }
        }
        EventBody::SafePlan(safe_plan) => {
            let role = plan.roles().iter().find(|role| role.role == safe_plan.role);
            let Some(role) = role else {
                panic!("{id}: safe plan {n} of a role the plan does not bind");
            };
            match role.reach() {
                Some(safe) => {
                    assert!(safe_plan.nothing.is_none(), "{id}: safe plan {n}");
                    for line in &safe_plan.plan {
                        assert_eq!(line.target, safe.verb, "{id}: target in {n}");
                    }
                }
                None => assert!(safe_plan.plan.is_empty(), "{id}: safe plan {n}"),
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
        EventBody::Subscribe(subscribe) => {
            let bound = plan.roles().iter().any(|role| role.role == subscribe.role);
            assert!(
                bound,
                "{id}: subscribe {n} of a role the plan does not bind"
            );
        }
        _ => {}
    }
}

/// The role and reading the stream was subscribed as.
fn subscribed(events: &[Event], stream: StreamRef) -> Option<(&Name, &Name)> {
    events.iter().find_map(|event| match &event.body {
        EventBody::Subscribe(subscribe) if subscribe.stream == stream => {
            Some((&subscribe.role, &subscribe.reading))
        }
        _ => None,
    })
}

fn stepped(body: &EventBody) -> bool {
    match body {
        EventBody::Enter(_)
        | EventBody::Leave(_)
        | EventBody::Action(_)
        | EventBody::Wait(_)
        | EventBody::Verdict(_)
        | EventBody::Mark(_)
        | EventBody::Let(_) => true,
        EventBody::Read(read) => read.step.is_some(),
        EventBody::Resource(resource) => resource.step.is_some(),
        _ => false,
    }
}

fn assert_refusal_is_the_plan_error(id: &str, plan: &Plan, events: &[Event]) {
    let mut refusals = 0;
    for event in events {
        let EventBody::Refused(refused) = &event.body else {
            continue;
        };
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
    assert_eq!(refusals, 1, "{id}: refusal lines");
}

/// The stage-2 records against their plans (the case table of `hbs_record.md` 16.5). A step
/// that names no place, or a place of another kind, a title, role, verb, argument, reading,
/// mode, note, slot name or handle that the plan does not hold, a barrier on a stream of
/// another reading, a file scope that does not open at its first line, a header role the plan
/// does not bind, and a refusal other than the plan's error fail here.
#[test]
fn the_stage_two_records_name_places_of_their_plans() {
    let cases: Vec<(&str, Vec<Event>, Plan)> = vec![
        ("s1_boot", events_s1_boot(), plan_s1_boot()),
        ("s2_flash", events_s2_flash(), plan_s2_flash()),
        ("s3_cycle", events_s3_cycle(), plan_s3_cycle()),
        ("suite", events_suite(), plan_suite()),
        (
            "stream_faults",
            events_stream_faults(),
            plan_stream_faults(),
        ),
        ("pair", events_pair(), plan_pair()),
        ("demo_fan", events_demo_fan(), plan_demo_fan()),
        (
            "demo_fan_limit",
            events_demo_fan_limit(),
            plan_demo_fan_limit(),
        ),
    ];
    for (id, events, plan) in cases {
        let places = places(&plan);
        for event in &events {
            check_line(id, &plan, &places, &events, event);
        }
        let lines = events.iter().filter(|event| stepped(&event.body)).count();
        if id == "demo_fan_limit" {
            assert_eq!(lines, 0, "{id}: a line of a test in a refused run");
            assert_refusal_is_the_plan_error(id, &plan, &events);
        } else {
            assert!(lines > 0, "{id}: no line has a step");
        }
    }
}
