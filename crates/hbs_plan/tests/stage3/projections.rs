//! The hand projections of `hbs_plan::fixtures` (description document 18.8, rows P1 and P2 of
//! 18.4) against their test files and against the hand plans of the same files
//! (`plan_suite()`, `plan_s3_cycle()`): every part is a line of the plan, in the plan's order,
//! with the plan's values (no loop unrolled, no unknown length made zero); and together they
//! hold every kind of part and mark at least once.

use hbs_plan::fixtures::{plan_s3_cycle, plan_suite, projection_s3_cycle, projection_suite};
use hbs_plan::{
    Count, Lane, Length, LengthUnknown, MarkMode, ObserveMode, Plan, PlanNode, PlanNodeKind,
    PlanValue, PlanWindow, Projected, ProjectedKind, ProjectedMark, ProjectedWindow, Projection,
    SourceMap, WindowAnchor, WindowEntry,
};
use hbs_schema::{StepRef, Value};
use hbs_script::fixtures::{digest_s3_cycle, digest_suite, document_s3_cycle, document_suite};
use hbs_text::TextDocument;

type Line = (StepRef, SourceMap);

#[test]
fn the_projection_function_matches_both_complete_hand_answers() {
    for (plan, expected) in [
        (plan_suite(), projection_suite()),
        (plan_s3_cycle(), projection_s3_cycle()),
    ] {
        assert_eq!(hbs_plan::project(&plan, 0), Ok(expected));
        assert_eq!(
            hbs_plan::project(&plan, 99),
            Err(hbs_plan::ProjectionError::FileUnknown { file: 99 })
        );
    }
}

fn window_lines(window: &PlanWindow, out: &mut Vec<Line>) {
    out.push((window.step.clone(), window.source));
    for entry in &window.entries {
        match entry {
            WindowEntry::Observer(observer) => out.push((observer.step.clone(), observer.source)),
            WindowEntry::Let(found) => out.push((found.step.clone(), found.source)),
            WindowEntry::Ordered(ordered) => {
                for line in &ordered.lines {
                    out.push((line.step.clone(), line.source));
                }
            }
        }
    }
}

fn node_lines(nodes: &[PlanNode], out: &mut Vec<Line>) {
    for node in nodes {
        out.push((node.step.clone(), node.source));
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                invoke
                    .windows
                    .iter()
                    .for_each(|window| window_lines(window, out));
            }
            PlanNodeKind::Start(start) => {
                start
                    .windows
                    .iter()
                    .for_each(|window| window_lines(window, out));
            }
            PlanNodeKind::Window(window) => window_lines(window, out),
            PlanNodeKind::Step(step) => node_lines(&step.nodes, out),
            PlanNodeKind::Call(call) => {
                node_lines(&call.nodes, out);
                call.windows
                    .iter()
                    .for_each(|window| window_lines(window, out));
            }
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
                node_lines(nodes, out);
            }
            _ => {}
        }
    }
}

/// The plan's lines of the file scope `file`, in the order of a projection: the file `setup`,
/// the file `teardown`, then test by test its `test` line, its `watch` lines, its `setup`,
/// body and `teardown`.
fn plan_lines(plan: &Plan, file: u32) -> Vec<Line> {
    let Some(scope) = plan.scopes().iter().find(|scope| scope.file == file) else {
        panic!("the plan has the file scope {file}");
    };
    let mut out = Vec::new();
    node_lines(&scope.setup, &mut out);
    node_lines(&scope.teardown, &mut out);
    for test in &plan.tests()[scope.tests.clone()] {
        out.push((test.step.clone(), test.source));
        for watch in &test.watches {
            out.push((watch.step.clone(), watch.source));
        }
        node_lines(&test.setup, &mut out);
        node_lines(&test.body, &mut out);
        node_lines(&test.teardown, &mut out);
    }
    out
}

fn projected_window_lines(window: &ProjectedWindow, out: &mut Vec<Line>) {
    out.push((window.step.clone(), window.source));
    for mark in &window.marks {
        out.push((mark.step.clone(), mark.source));
    }
}

fn part_lines(parts: &[Projected], out: &mut Vec<Line>) {
    for part in parts {
        out.push((part.step.clone(), part.source));
        match &part.kind {
            ProjectedKind::Action(action) => {
                action
                    .windows
                    .iter()
                    .for_each(|window| projected_window_lines(window, out));
            }
            ProjectedKind::Start(start) => {
                start
                    .windows
                    .iter()
                    .for_each(|window| projected_window_lines(window, out));
            }
            ProjectedKind::Window(window) => projected_window_lines(window, out),
            ProjectedKind::Step { parts, .. }
            | ProjectedKind::Repeat { parts, .. }
            | ProjectedKind::ForEach { parts, .. } => part_lines(parts, out),
            ProjectedKind::Call(call) => {
                part_lines(&call.parts, out);
                call.windows
                    .iter()
                    .for_each(|window| projected_window_lines(window, out));
            }
            _ => {}
        }
    }
}

fn projection_lines(projection: &Projection) -> Vec<Line> {
    let mut out = Vec::new();
    part_lines(&projection.setup, &mut out);
    part_lines(&projection.teardown, &mut out);
    for test in &projection.tests {
        out.push((test.step.clone(), test.source));
        for watch in &test.watches {
            out.push((watch.step.clone(), watch.source));
        }
        part_lines(&test.setup, &mut out);
        part_lines(&test.body, &mut out);
        part_lines(&test.teardown, &mut out);
    }
    out
}

/// The length of a plan value: a time in ns, or the slot the run gives.
fn length_of(value: &PlanValue) -> Length {
    match value {
        PlanValue::Literal(Value::Quantity(quantity))
        | PlanValue::Dut {
            value: Value::Quantity(quantity),
            ..
        } => match quantity.to_nanos() {
            Ok(nanos) => Length::Known(nanos),
            Err(error) => panic!("{quantity:?} is no time of the plan: {error:?}"),
        },
        PlanValue::Slot(slot) => Length::Unknown(LengthUnknown::Slot(*slot)),
        other => panic!("no length: {other:?}"),
    }
}

fn same_window(plan: &PlanWindow, projected: &ProjectedWindow) {
    assert_eq!(projected.anchor, plan.anchor, "{:?}", plan.step);
    assert_eq!(projected.full, plan.full, "{:?}", plan.step);
    assert_eq!(
        projected.delay,
        plan.delay.as_ref().map(length_of),
        "{:?}",
        plan.step
    );
    assert_eq!(projected.length, length_of(&plan.length), "{:?}", plan.step);
    assert_eq!(projected.marks.len(), plan.entries.len(), "{:?}", plan.step);
    for (entry, mark) in plan.entries.iter().zip(&projected.marks) {
        let mode = match entry {
            WindowEntry::Observer(observer) => match observer.mode {
                ObserveMode::Expect => MarkMode::Expect {
                    hold: observer.hold.as_ref().map(length_of),
                },
                ObserveMode::Always => MarkMode::Always,
                ObserveMode::Never => MarkMode::Never,
            },
            WindowEntry::Let(found) => MarkMode::Let { slot: found.slot },
            // The hand plans of stage 3 hold no ordered expectation (one mark per line, ADR 0067).
            WindowEntry::Ordered(ordered) => panic!("no ordered expectation: {ordered:?}"),
        };
        assert_eq!(mark.mode, mode, "{:?}", mark.step);
    }
}

fn same_windows(plan: &[PlanWindow], projected: &[ProjectedWindow]) {
    assert_eq!(plan.len(), projected.len());
    for (plan, projected) in plan.iter().zip(projected) {
        same_window(plan, projected);
    }
}

/// A part is what its node is: the same kind and the plan's values. An action's length is
/// unknown; a `wait until`'s own length is unknown and its timeout the plan's; a `repeat`
/// keeps its count and its body once; a `for each` its values.
fn same_parts(nodes: &[PlanNode], parts: &[Projected]) {
    assert_eq!(nodes.len(), parts.len());
    for (node, part) in nodes.iter().zip(parts) {
        match (&node.kind, &part.kind) {
            (PlanNodeKind::Invoke(invoke), ProjectedKind::Action(action)) => {
                assert_eq!(action.role, invoke.role);
                assert_eq!(action.vendor, invoke.vendor);
                assert_eq!(action.verb, invoke.verb);
                assert_eq!(action.length, Length::Unknown(LengthUnknown::Action));
                same_windows(&invoke.windows, &action.windows);
            }
            (PlanNodeKind::Wait { duration }, ProjectedKind::Wait { length }) => {
                assert_eq!(*length, length_of(duration));
            }
            (
                PlanNodeKind::WaitUntil { timeout, .. },
                ProjectedKind::WaitUntil {
                    length,
                    timeout: projected,
                },
            ) => {
                assert_eq!(*length, Length::Unknown(LengthUnknown::Until));
                assert_eq!(*projected, length_of(timeout));
            }
            (PlanNodeKind::Check(_), ProjectedKind::Check) => {}
            (PlanNodeKind::Let { slot, .. }, ProjectedKind::Let { slot: projected }) => {
                assert_eq!(projected, slot);
            }
            (PlanNodeKind::Start(start), ProjectedKind::Start(projected)) => {
                assert_eq!(projected.role, start.role);
                assert_eq!(projected.stream, start.stream);
                assert_eq!(projected.slot, start.slot);
                same_windows(&start.windows, &projected.windows);
            }
            (PlanNodeKind::Stop { slot }, ProjectedKind::Stop { slot: projected })
            | (PlanNodeKind::Attach { slot }, ProjectedKind::Attach { slot: projected }) => {
                assert_eq!(projected, slot);
            }
            (PlanNodeKind::Window(window), ProjectedKind::Window(projected)) => {
                same_window(window, projected);
            }
            (PlanNodeKind::Step(step), ProjectedKind::Step { title, parts, .. }) => {
                assert_eq!(*title, step.title);
                same_parts(&step.nodes, parts);
            }
            (PlanNodeKind::Call(call), ProjectedKind::Call(projected)) => {
                assert_eq!(projected.name, call.name);
                assert_eq!(projected.origin, call.origin);
                same_parts(&call.nodes, &projected.parts);
                same_windows(&call.windows, &projected.windows);
            }
            (
                PlanNodeKind::Repeat { count, nodes },
                ProjectedKind::Repeat {
                    count: projected,
                    parts,
                },
            ) => {
                let expected = match count {
                    PlanValue::Literal(Value::Int(count)) => match u32::try_from(*count) {
                        Ok(count) => Count::Known(count),
                        Err(_) => panic!("a count of the plan is a u32: {count}"),
                    },
                    PlanValue::Slot(slot) => Count::Slot(*slot),
                    other => panic!("no count: {other:?}"),
                };
                assert_eq!(*projected, expected);
                same_parts(nodes, parts);
            }
            (
                PlanNodeKind::ForEach {
                    slot,
                    values,
                    nodes,
                },
                ProjectedKind::ForEach {
                    slot: projected,
                    values: listed,
                    parts,
                },
            ) => {
                assert_eq!(projected, slot);
                assert_eq!(listed, values);
                same_parts(nodes, parts);
            }
            (node, part) => panic!("{node:?} is not {part:?}"),
        }
    }
}

fn same_projection(plan: &Plan, projection: &Projection) {
    let Some(scope) = plan
        .scopes()
        .iter()
        .find(|scope| scope.file == projection.file)
    else {
        panic!("the plan has the file scope {}", projection.file);
    };
    same_parts(&scope.setup, &projection.setup);
    same_parts(&scope.teardown, &projection.teardown);
    let tests = &plan.tests()[scope.tests.clone()];
    assert_eq!(tests.len(), projection.tests.len());
    for (index, (test, projected)) in tests.iter().zip(&projection.tests).enumerate() {
        assert_eq!(projected.test, scope.tests.start + index);
        assert_eq!(projected.title, test.title);
        assert_eq!(projected.skip, test.skip);
        let modes: Vec<MarkMode> = test
            .watches
            .iter()
            .map(|watch| match watch.mode {
                ObserveMode::Always => MarkMode::Always,
                ObserveMode::Never => MarkMode::Never,
                ObserveMode::Expect => panic!("a watch is always or never"),
            })
            .collect();
        let projected_modes: Vec<MarkMode> = projected
            .watches
            .iter()
            .map(|mark| mark.mode.clone())
            .collect();
        assert_eq!(projected_modes, modes);
        same_parts(&test.setup, &projected.setup);
        same_parts(&test.body, &projected.body);
        same_parts(&test.teardown, &projected.teardown);
    }
}

/// Every part is a line of its test file: its source is in file 0, its line id is the id of
/// the line its step names, its range is inside that line, and its step cites the file.
fn assert_in_file(projection: &Projection, document: &TextDocument, digest: &hbs_schema::Digest) {
    for (step, source) in projection_lines(projection) {
        assert_eq!(source.file, 0, "{step:?}");
        assert_eq!(step.input, *digest, "{step:?}");
        let line = &document.lines()[(step.line - 1) as usize];
        assert_eq!(source.line, line.id, "{step:?}");
        assert!(
            line.content.start <= source.range.start && source.range.end <= line.content.end,
            "{step:?}"
        );
    }
}

#[test]
fn every_part_points_at_its_line() {
    assert_in_file(&projection_suite(), &document_suite(), &digest_suite());
    assert_in_file(
        &projection_s3_cycle(),
        &document_s3_cycle(),
        &digest_s3_cycle(),
    );
}

/// The projections are the plans of the same files, line for line in the plans' order and
/// with the plans' values. Slips this catches: a line left out or twice, two lines swapped, a
/// length or count or anchor or mark copied wrong, a window put under the wrong line.
#[test]
fn the_parts_are_the_plans_lines_with_the_plans_values() {
    let pairs = [
        (plan_suite(), projection_suite()),
        (plan_s3_cycle(), projection_s3_cycle()),
    ];
    for (plan, projection) in &pairs {
        assert_eq!(
            projection_lines(projection),
            plan_lines(plan, projection.file)
        );
        same_projection(plan, projection);
    }
}

/// The lane of `start bus.log as trace` ends at `stop trace` of the teardown, the line of the
/// plan's `stop` of the same handle.
#[test]
fn the_resource_lane_ends_at_its_stop_line() {
    let projection = projection_s3_cycle();
    let test = &projection.tests[0];
    let Some(ProjectedKind::Start(start)) = test.setup.last().map(|part| &part.kind) else {
        panic!("the setup ends with the start");
    };
    let Some(stop) = test.teardown.first() else {
        panic!("the teardown has the stop");
    };
    assert_eq!(stop.kind, ProjectedKind::Stop { slot: start.slot });
    assert_eq!(start.lane, Lane::Stopped(stop.source));
}

/// A test the run's profile skips is shown skipped and has no part.
#[test]
fn a_skipped_test_has_no_part_and_says_why() {
    let projection = projection_suite();
    let skipped = &projection.tests[2];
    assert_eq!(skipped.skip, Some(hbs_schema::SkipReason::NotApplicable));
    assert!(skipped.setup.is_empty() && skipped.body.is_empty() && skipped.teardown.is_empty());
}

fn all_parts(parts: &[Projected], out: &mut Vec<Projected>) {
    for part in parts {
        out.push(part.clone());
        match &part.kind {
            ProjectedKind::Step { parts, .. }
            | ProjectedKind::Repeat { parts, .. }
            | ProjectedKind::ForEach { parts, .. } => all_parts(parts, out),
            ProjectedKind::Call(call) => all_parts(&call.parts, out),
            _ => {}
        }
    }
}

fn all_marks(part: &Projected) -> Vec<ProjectedMark> {
    let windows: Vec<&ProjectedWindow> = match &part.kind {
        ProjectedKind::Action(action) => action.windows.iter().collect(),
        ProjectedKind::Start(start) => start.windows.iter().collect(),
        ProjectedKind::Window(window) => vec![window],
        ProjectedKind::Call(call) => call.windows.iter().collect(),
        _ => Vec::new(),
    };
    windows
        .into_iter()
        .flat_map(|window| window.marks.clone())
        .collect()
}

/// Together the two projections hold every kind of part, every kind of mark, every anchor
/// with a delay and `full`, and every reason of an unknown length (18.4, 18.8).
#[test]
fn the_projections_hold_every_part_and_mark() {
    let mut parts = Vec::new();
    let mut marks = Vec::new();
    for projection in [projection_suite(), projection_s3_cycle()] {
        let mut here = Vec::new();
        all_parts(&projection.setup, &mut here);
        all_parts(&projection.teardown, &mut here);
        for test in &projection.tests {
            marks.extend(test.watches.clone());
            all_parts(&test.setup, &mut here);
            all_parts(&test.body, &mut here);
            all_parts(&test.teardown, &mut here);
        }
        parts.extend(here);
    }
    for part in &parts {
        marks.extend(all_marks(part));
    }
    let kinds: Vec<&str> = parts
        .iter()
        .map(|part| match &part.kind {
            ProjectedKind::Action(_) => "action",
            ProjectedKind::Wait { .. } => "wait",
            ProjectedKind::WaitUntil { .. } => "wait until",
            ProjectedKind::Check => "check",
            ProjectedKind::Let { .. } => "let",
            ProjectedKind::Start(_) => "start",
            ProjectedKind::Stop { .. } => "stop",
            ProjectedKind::Attach { .. } => "attach",
            ProjectedKind::Window(_) => "window",
            ProjectedKind::Step { .. } => "step",
            ProjectedKind::Call(_) => "call",
            ProjectedKind::Repeat { .. } => "repeat",
            ProjectedKind::ForEach { .. } => "for each",
            other => panic!("a kind this test does not know: {other:?}"),
        })
        .collect();
    for kind in [
        "action",
        "wait",
        "wait until",
        "check",
        "let",
        "start",
        "stop",
        "attach",
        "window",
        "step",
        "call",
        "repeat",
        "for each",
    ] {
        assert!(kinds.contains(&kind), "no part is a {kind}");
    }
    let has_mark = |wanted: fn(&MarkMode) -> bool| marks.iter().any(|mark| wanted(&mark.mode));
    assert!(has_mark(|mode| matches!(
        mode,
        MarkMode::Expect { hold: None }
    )));
    assert!(has_mark(|mode| matches!(
        mode,
        MarkMode::Expect { hold: Some(_) }
    )));
    assert!(has_mark(|mode| matches!(mode, MarkMode::Always)));
    assert!(has_mark(|mode| matches!(mode, MarkMode::Never)));
    assert!(has_mark(|mode| matches!(mode, MarkMode::Let { .. })));
    let lengths: Vec<Length> = parts
        .iter()
        .flat_map(|part| match &part.kind {
            ProjectedKind::Action(action) => vec![action.length],
            ProjectedKind::Wait { length } => vec![*length],
            ProjectedKind::WaitUntil { length, timeout } => vec![*length, *timeout],
            _ => Vec::new(),
        })
        .collect();
    for unknown in [LengthUnknown::Action, LengthUnknown::Until] {
        assert!(lengths.contains(&Length::Unknown(unknown)), "{unknown:?}");
    }
    assert!(
        lengths
            .iter()
            .any(|length| matches!(length, Length::Unknown(LengthUnknown::Slot(_))))
    );
    assert!(
        lengths
            .iter()
            .any(|length| matches!(length, Length::Known(_)))
    );
    let windows: Vec<ProjectedWindow> = parts
        .iter()
        .flat_map(|part| match &part.kind {
            ProjectedKind::Action(action) => action.windows.clone(),
            ProjectedKind::Start(start) => start.windows.clone(),
            ProjectedKind::Window(window) => vec![window.clone()],
            ProjectedKind::Call(call) => call.windows.clone(),
            _ => Vec::new(),
        })
        .collect();
    for anchor in [
        WindowAnchor::Action,
        WindowAnchor::Call,
        WindowAnchor::Block,
    ] {
        assert!(
            windows.iter().any(|window| window.anchor == anchor),
            "{anchor:?}"
        );
    }
    assert!(windows.iter().any(|window| window.delay.is_some()));
    assert!(windows.iter().any(|window| window.full));
    assert!(parts.iter().any(|part| matches!(
        &part.kind,
        ProjectedKind::Start(start) if matches!(start.lane, Lane::Stopped(_))
    )));
    assert!(parts.iter().any(|part| matches!(
        &part.kind,
        ProjectedKind::Repeat {
            count: Count::Known(_),
            ..
        }
    )));
}
