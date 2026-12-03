//! The stage-2 plan fixtures against their own inputs (description document, section 10): the
//! runnable fixtures are what `into_runnable` gives, every part's step reference and source
//! name the same line of the same file, every slot a part names is in the plan, the file
//! scopes cover the tests in order, every role is a role of the profile with the type the
//! registry holds and the position the profile writes, and the paths of steps, calls and
//! the lines a call expands follow section 3.2.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_rig_a};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::{registry_demo, std_registry};
use hbs_plan::fixtures::{
    runnable_demo_fan, runnable_ex_boot_ecu_a, runnable_ex_boot_ecu_b, runnable_pair,
    runnable_s1_boot, runnable_s2_flash, runnable_s3_cycle, runnable_stream_faults, runnable_suite,
};
use hbs_plan::{
    Observation, ObservedSource, Observer, Plan, PlanNode, PlanNodeKind, PlanTestExpr, PlanValue,
    PlanWindow, RunnablePlan, SlotId, SourceMap, WindowEntry,
};
use hbs_schema::{ScopeSeg, StepRef, TypeName};
use hbs_script::fixtures::{
    document_boot, document_demo_fan, document_demo_fan_limit, document_demo_spin_up,
    document_pair_a, document_pair_b, document_power, document_s1_boot, document_s2_flash,
    document_s3_cycle, document_stream_faults, document_suite,
};
use hbs_text::TextDocument;

use crate::plan_texts::texts;

/// The documents of a scenario's plan files, in the order of `Plan::files`, its profile and
/// its registry.
fn inputs(id: &str) -> (Vec<TextDocument>, DutProfile, Registry) {
    let example = |documents: Vec<TextDocument>| (documents, dut_ecu_a(), std_registry());
    match id {
        "s1_boot" => example(vec![document_s1_boot()]),
        "s2_flash" => example(vec![document_s2_flash()]),
        "s3_cycle" => example(vec![document_s3_cycle()]),
        "suite" => example(vec![document_suite()]),
        "stream_faults" => example(vec![document_stream_faults()]),
        "pair" => example(vec![document_pair_a(), document_pair_b()]),
        "ex_boot_ecu_a" => example(vec![document_boot(), document_power()]),
        "ex_boot_ecu_b" => (
            vec![document_boot(), document_power()],
            dut_ecu_b(),
            std_registry(),
        ),
        "demo_fan" => (
            vec![document_demo_fan(), document_demo_spin_up()],
            dut_rig_a(),
            registry_demo(),
        ),
        "demo_fan_limit" => (
            vec![document_demo_fan_limit()],
            dut_rig_a(),
            registry_demo(),
        ),
        other => panic!("no inputs for {other}"),
    }
}

#[test]
fn the_runnable_fixtures_are_what_into_runnable_gives() {
    type Runnable = (&'static str, fn() -> RunnablePlan);
    let runnable: [Runnable; 9] = [
        ("s1_boot", runnable_s1_boot),
        ("s2_flash", runnable_s2_flash),
        ("s3_cycle", runnable_s3_cycle),
        ("suite", runnable_suite),
        ("stream_faults", runnable_stream_faults),
        ("pair", runnable_pair),
        ("ex_boot_ecu_a", runnable_ex_boot_ecu_a),
        ("ex_boot_ecu_b", runnable_ex_boot_ecu_b),
        ("demo_fan", runnable_demo_fan),
    ];
    let plans = texts();
    for (id, fixture) in runnable {
        let Some((_, plan, _)) = plans.iter().find(|(name, ..)| *name == id) else {
            panic!("{id} has a plan fixture");
        };
        assert_eq!(plan().into_runnable(), Ok(fixture()), "{id}");
    }
    let Some((_, limit, _)) = plans.iter().find(|(name, ..)| *name == "demo_fan_limit") else {
        panic!("demo_fan_limit has a plan fixture");
    };
    assert!(limit().into_runnable().is_err());
}

/// Every place of a plan: the step reference and source of each test, node, window, judging
/// line, `let` line and watch, in plan order.
fn places(plan: &Plan) -> Vec<(StepRef, SourceMap)> {
    let mut found = Vec::new();
    for scope in plan.scopes() {
        nodes(&scope.setup, &mut found);
        nodes(&scope.teardown, &mut found);
    }
    for test in plan.tests() {
        found.push((test.step.clone(), test.source));
        for watch in &test.watches {
            found.push((watch.step.clone(), watch.source));
        }
        for section in [&test.setup, &test.body, &test.teardown] {
            nodes(section, &mut found);
        }
    }
    for slot in plan.slots() {
        found.push((slot.step.clone(), slot.source));
    }
    found
}

fn nodes(nodes_of: &[PlanNode], found: &mut Vec<(StepRef, SourceMap)>) {
    for node in nodes_of {
        found.push((node.step.clone(), node.source));
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => windows(&invoke.windows, found),
            PlanNodeKind::Step(step) => nodes(&step.nodes, found),
            PlanNodeKind::Call(call) => {
                nodes(&call.nodes, found);
                windows(&call.windows, found);
            }
            PlanNodeKind::Window(window) => windows(std::slice::from_ref(window), found),
            PlanNodeKind::Start(start) => windows(&start.windows, found),
            PlanNodeKind::Repeat { nodes: inner, .. }
            | PlanNodeKind::ForEach { nodes: inner, .. } => nodes(inner, found),
            _ => {}
        }
    }
}

fn windows(windows_of: &[PlanWindow], found: &mut Vec<(StepRef, SourceMap)>) {
    for window in windows_of {
        found.push((window.step.clone(), window.source));
        for entry in &window.entries {
            match entry {
                WindowEntry::Observer(observer) => {
                    found.push((observer.step.clone(), observer.source));
                }
                WindowEntry::Let(bound) => found.push((bound.step.clone(), bound.source)),
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        found.push((line.step.clone(), line.source));
                    }
                }
            }
        }
    }
}

#[test]
fn every_step_and_source_name_the_same_line_of_the_same_file() {
    for (id, plan, _) in texts() {
        let plan = plan();
        let (documents, ..) = inputs(id);
        assert_eq!(plan.files().len(), documents.len(), "{id}");
        for (step, source) in places(&plan) {
            let file = usize::try_from(source.file).unwrap_or(usize::MAX);
            assert_eq!(plan.files().get(file), Some(&step.input), "{id}: {step:?}");
            let line = documents[file].line(source.line).map(|line| line.number);
            assert_eq!(line, Some(step.line as usize), "{id}: {step:?}");
            assert_eq!(step.path.first(), Some(&ScopeSeg::File), "{id}: {step:?}");
        }
    }
}

/// The slots a value, a source or a node of the plan names.
fn named_slots(plan: &Plan) -> Vec<SlotId> {
    fn value(planned: &PlanValue, found: &mut Vec<SlotId>) {
        if let PlanValue::Slot(slot) = planned {
            found.push(*slot);
        }
    }
    fn observation(observed: &Observation, found: &mut Vec<SlotId>) {
        match &observed.source {
            ObservedSource::Slot(slot) => found.push(*slot),
            ObservedSource::Reading(reading) => {
                for (_, planned) in &reading.args {
                    value(planned, found);
                }
            }
            _ => {}
        }
        match &observed.test {
            PlanTestExpr::Compare { value: planned, .. }
            | PlanTestExpr::Contains(planned)
            | PlanTestExpr::Matches(planned) => value(planned, found),
            PlanTestExpr::InRange { low, high } => {
                value(low, found);
                value(high, found);
            }
            _ => {}
        }
    }
    fn observer(watching: &Observer, found: &mut Vec<SlotId>) {
        observation(&watching.observation, found);
    }
    fn window(opened: &PlanWindow, found: &mut Vec<SlotId>) {
        for entry in &opened.entries {
            match entry {
                WindowEntry::Observer(watching) => observer(watching, found),
                WindowEntry::Let(bound) => found.push(bound.slot),
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        observer(line, found);
                    }
                }
            }
        }
    }
    fn node(planned: &PlanNode, found: &mut Vec<SlotId>) {
        match &planned.kind {
            PlanNodeKind::Invoke(invoke) => {
                for (_, argument) in &invoke.args {
                    value(argument, found);
                }
                invoke
                    .windows
                    .iter()
                    .for_each(|opened| window(opened, found));
            }
            PlanNodeKind::Wait { duration } => value(duration, found),
            PlanNodeKind::Check(observed) => observation(observed, found),
            PlanNodeKind::Step(step) => step.nodes.iter().for_each(|inner| node(inner, found)),
            PlanNodeKind::Call(call) => {
                for (_, argument) in &call.args {
                    value(argument, found);
                }
                call.nodes.iter().for_each(|inner| node(inner, found));
                call.windows.iter().for_each(|opened| window(opened, found));
            }
            PlanNodeKind::WaitUntil {
                observation: observed,
                timeout,
            } => {
                observation(observed, found);
                value(timeout, found);
            }
            PlanNodeKind::Let { slot, .. } => found.push(*slot),
            PlanNodeKind::Window(opened) => window(opened, found),
            PlanNodeKind::Start(start) => {
                found.push(start.slot);
                start
                    .windows
                    .iter()
                    .for_each(|opened| window(opened, found));
            }
            PlanNodeKind::Stop { slot } | PlanNodeKind::Attach { slot } => found.push(*slot),
            PlanNodeKind::Repeat { count, nodes } => {
                value(count, found);
                nodes.iter().for_each(|inner| node(inner, found));
            }
            PlanNodeKind::ForEach {
                slot,
                values,
                nodes,
            } => {
                found.push(*slot);
                values.iter().for_each(|planned| value(planned, found));
                nodes.iter().for_each(|inner| node(inner, found));
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for scope in plan.scopes() {
        scope
            .setup
            .iter()
            .chain(&scope.teardown)
            .for_each(|planned| node(planned, &mut found));
    }
    for test in plan.tests() {
        test.watches
            .iter()
            .for_each(|watching| observer(watching, &mut found));
        for section in [&test.setup, &test.body, &test.teardown] {
            section.iter().for_each(|planned| node(planned, &mut found));
        }
    }
    found
}

#[test]
fn every_slot_is_named_by_its_index_and_every_named_slot_is_in_the_plan() {
    for (id, plan, _) in texts() {
        let plan = plan();
        for (index, slot) in plan.slots().iter().enumerate() {
            assert_eq!(slot.id, SlotId(index as u32), "{id}");
        }
        let named = named_slots(&plan);
        for slot in &named {
            assert!((slot.0 as usize) < plan.slots().len(), "{id}: {slot:?}");
        }
        // Every slot of the plan is named by some part.
        for slot in plan.slots() {
            assert!(
                named.contains(&slot.id),
                "{id}: {:?} is named nowhere",
                slot.id
            );
        }
    }
}

#[test]
fn the_file_scopes_cover_the_tests_in_order() {
    for (id, plan, _) in texts() {
        let plan = plan();
        let mut next = 0;
        for (index, scope) in plan.scopes().iter().enumerate() {
            assert_eq!(scope.file as usize, index, "{id}: one scope per test file");
            assert_eq!(scope.tests.start, next, "{id}");
            next = scope.tests.end;
            for test in &plan.tests()[scope.tests.clone()] {
                assert_eq!(test.source.file, scope.file, "{id}: {}", test.title);
            }
        }
        assert_eq!(next, plan.tests().len(), "{id}");
    }
}

#[test]
fn every_role_is_a_role_of_the_profile_with_its_type_and_position() {
    for (id, plan, _) in texts() {
        let plan = plan();
        let (_, profile, registry) = inputs(id);
        assert_eq!(plan.profile(), Some(&profile.name), "{id}");
        for role in plan.roles() {
            let declared = profile
                .roles
                .iter()
                .find(|declared| declared.name == role.role)
                .unwrap_or_else(|| panic!("{id}: {} is a role of the profile", role.role.as_str()));
            assert_eq!(declared.type_name, role.type_id.name, "{id}");
            assert!(registry.type_by_id(&role.type_id).is_some(), "{id}");
            let position = declared.safe.as_ref().map(|written| &written.value);
            assert_eq!(
                role.position.as_ref(),
                position,
                "{id}: {}",
                role.role.as_str()
            );
        }
    }
}

/// The path rules of section 3.2: the lines under a `step` have its path, the path of a
/// `call` line ends with `call:<its line>`, and the lines it expands have the call's path.
#[test]
fn steps_and_calls_give_their_paths_to_the_lines_under_them() {
    fn check(id: &str, nodes_of: &[PlanNode]) {
        for planned in nodes_of {
            match &planned.kind {
                PlanNodeKind::Step(step) => {
                    assert!(
                        matches!(planned.step.path.last(), Some(ScopeSeg::Step(_))),
                        "{id}: {:?}",
                        planned.step
                    );
                    for inner in &step.nodes {
                        let own_path = matches!(inner.kind, PlanNodeKind::Call(_));
                        if !own_path {
                            assert_eq!(inner.step.path, planned.step.path, "{id}");
                        }
                    }
                    check(id, &step.nodes);
                }
                PlanNodeKind::Call(call) => {
                    assert_eq!(
                        planned.step.path.last(),
                        Some(&ScopeSeg::Call(planned.step.line)),
                        "{id}: {:?}",
                        planned.step
                    );
                    for inner in &call.nodes {
                        assert_eq!(inner.step.path, planned.step.path, "{id}");
                    }
                    let caller = &planned.step.path[..planned.step.path.len() - 1];
                    for opened in &call.windows {
                        assert_eq!(opened.step.path, caller, "{id}: a call's window");
                    }
                    let name: &TypeName = &call.name;
                    assert!(!name.as_str().is_empty(), "{id}");
                }
                PlanNodeKind::Repeat { nodes: inner, .. }
                | PlanNodeKind::ForEach { nodes: inner, .. } => check(id, inner),
                _ => {}
            }
        }
    }
    for (id, plan, _) in texts() {
        let plan = plan();
        for test in plan.tests() {
            check(id, &test.body);
        }
        for scope in plan.scopes() {
            check(id, &scope.setup);
        }
    }
}
