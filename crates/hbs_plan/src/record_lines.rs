//! GEN-R-19: a test whose run writes more record lines than a record holds is told so before
//! it runs. The count is from the plan and from below: every line the engine surely writes
//! for a node (an action, a wait, a judged line, a `let`, a resource line, a judged entry of a
//! window), each round of a `repeat` or `for each` whose count the plan knows. Nothing is
//! guessed upward: a loop whose count a run fills in counts no round.
//!
//! Contract change P3-C1: the same call estimates the items of each capture of a stream that
//! declares `max_rate` against the same limit (`capture-lines-exceeded`).

use hbs_schema::{Diagnostic, DiagnosticData, Nanos, Value};

use crate::kind::{Findings, PlanKind};
use crate::message::Wording;
use crate::node::{PlanNode, PlanNodeKind, PlanValue, PlanWindow, SlotId};
use crate::plan::Plan;

/// The record lines a run of `nodes` writes at least.
fn lines_of(nodes: &[PlanNode]) -> u64 {
    nodes
        .iter()
        .fold(0, |sum, node| sum.saturating_add(lines_of_node(node)))
}

fn windows(windows: &[PlanWindow]) -> u64 {
    windows.iter().fold(0, |sum, window| {
        sum.saturating_add(u64::try_from(window.entries.len()).unwrap_or(u64::MAX))
    })
}

fn lines_of_node(node: &PlanNode) -> u64 {
    match &node.kind {
        PlanNodeKind::Invoke(invoke) => windows(&invoke.windows).saturating_add(1),
        PlanNodeKind::Start(start) => windows(&start.windows).saturating_add(1),
        PlanNodeKind::StartSession(start) => windows(&start.windows).saturating_add(1),
        PlanNodeKind::Update(update) => windows(&update.windows).saturating_add(1),
        PlanNodeKind::Wait { .. }
        | PlanNodeKind::Check(_)
        | PlanNodeKind::WaitUntil { .. }
        | PlanNodeKind::Let { .. }
        | PlanNodeKind::Stop { .. }
        | PlanNodeKind::Attach { .. }
        | PlanNodeKind::Operator { .. } => 1,
        // An `ask` writes its `ask` line and its verdict line (FX-ASK1, judgment C3), when the
        // plan holds its text; a text a run fills in may hold no value, and then only the
        // verdict line (an error) is written.
        PlanNodeKind::Ask { text } => match text {
            PlanValue::Literal(_) | PlanValue::Default(_) | PlanValue::Dut { .. } => 2,
            _ => 1,
        },
        PlanNodeKind::Window(window) => windows(std::slice::from_ref(window)),
        PlanNodeKind::Step(step) => lines_of(&step.nodes),
        PlanNodeKind::Call(call) => lines_of(&call.nodes).saturating_add(windows(&call.windows)),
        PlanNodeKind::Repeat { count, nodes } => rounds(count).saturating_mul(lines_of(nodes)),
        PlanNodeKind::ForEach { values, nodes, .. } => u64::try_from(values.len())
            .unwrap_or(u64::MAX)
            .saturating_mul(lines_of(nodes)),
    }
}

/// The rounds of a `repeat` whose count the plan holds; none when a run fills it in.
fn rounds(count: &PlanValue) -> u64 {
    match count {
        PlanValue::Literal(Value::Int(count))
        | PlanValue::Default(Value::Int(count))
        | PlanValue::Dut {
            value: Value::Int(count),
            ..
        } => u64::try_from(*count).unwrap_or(0),
        _ => 0,
    }
}

/// GEN-R-19: the warning `record-lines-exceeded` on the title of each test that its file's
/// `setup` and `teardown` and its own lines write more record lines than `limit` (the record
/// line limit of `hbs_record`, which the caller gives: the plan does not know the record), as
/// counted by [`lines_of`]. A test the plan skips writes none of its lines. The warning does not
/// refuse the plan: the record would stop at its limit, and the words say so.
pub fn warn_record_lines(plan: &mut Plan, limit: u64) {
    let mut found = Findings::default();
    for scope in plan.scopes() {
        let file_lines = lines_of(&scope.setup).saturating_add(lines_of(&scope.teardown));
        for test in plan.tests().get(scope.tests.clone()).unwrap_or_default() {
            if test.skip.is_some() {
                continue;
            }
            let lines = file_lines
                .saturating_add(lines_of(&test.setup))
                .saturating_add(lines_of(&test.body))
                .saturating_add(lines_of(&test.teardown));
            if lines > limit {
                let file = usize::try_from(test.source.file).unwrap_or(usize::MAX);
                found.report_message(
                    file,
                    PlanKind::RecordLinesExceeded,
                    test.source.range,
                    DiagnosticData::None,
                    Wording {
                        english: format!(
                            "A run of this test writes at least {lines} record lines; a record holds {limit}. The record would stop at its limit."
                        ),
                        korean: format!(
                            "이 테스트의 실행은 기록 줄을 적어도 {lines}개 쓴다. 기록 하나는 {limit}줄까지 담으므로 기록이 그 상한에서 끊긴다."
                        ),
                    },
                );
            }
        }
    }
    captures(plan, limit, &mut found);
    let made: Vec<(usize, Diagnostic)> = found.into_vec();
    plan.add_diagnostics(made);
}

/// One point of the ordered walk of a scope for the capture estimate: a handle taken or let go,
/// or a time that surely passes.
enum Point {
    Start(SlotId),
    Stop(SlotId),
    Time(u64),
}

/// The nanoseconds of a time the plan knows: written, a declared default or a `$dut.` value.
fn known_nanos(value: &PlanValue) -> Option<u64> {
    match value {
        PlanValue::Literal(Value::Quantity(time))
        | PlanValue::Default(Value::Quantity(time))
        | PlanValue::Dut {
            value: Value::Quantity(time),
            ..
        } => time.to_nanos().ok().map(|nanos| nanos.0),
        _ => None,
    }
}

/// The sure time of the `within … full` windows of a line: each lasts its known length.
fn full_windows(windows: &[PlanWindow]) -> u64 {
    windows
        .iter()
        .filter(|window| window.full)
        .filter_map(|window| known_nanos(&window.length))
        .fold(0, u64::saturating_add)
}

/// The time the points surely take.
fn time_of(points: &[Point]) -> u64 {
    points
        .iter()
        .map(|point| match point {
            Point::Time(time) => *time,
            _ => 0,
        })
        .fold(0, u64::saturating_add)
}

/// The ordered walk of `nodes` (`hbs_plan.md`, "P3-C1", the capture estimate): the starts and
/// stops of handles and the sure times between them: a known `wait`, a slot's known length (the
/// step lasts it at least), a `within … full`'s known length, and a loop's body as many times as
/// its known count. A body that takes or lets go a handle is walked once.
fn walk(nodes: &[PlanNode], into: &mut Vec<Point>) {
    for node in nodes {
        match &node.kind {
            PlanNodeKind::Start(start) => {
                into.push(Point::Start(start.slot));
                into.push(Point::Time(full_windows(&start.windows)));
            }
            PlanNodeKind::StartSession(start) => {
                into.push(Point::Start(start.slot));
                into.push(Point::Time(full_windows(&start.windows)));
            }
            PlanNodeKind::Stop { slot } => into.push(Point::Stop(*slot)),
            PlanNodeKind::Wait { duration } => {
                into.push(Point::Time(known_nanos(duration).unwrap_or(0)));
            }
            PlanNodeKind::Invoke(invoke) => into.push(Point::Time(full_windows(&invoke.windows))),
            PlanNodeKind::Update(update) => into.push(Point::Time(full_windows(&update.windows))),
            PlanNodeKind::Window(window) => {
                into.push(Point::Time(full_windows(std::slice::from_ref(window))));
            }
            PlanNodeKind::Step(step) => {
                let mut inner = Vec::new();
                walk(&step.nodes, &mut inner);
                let slot = step
                    .slot
                    .as_ref()
                    .and_then(|slot| known_nanos(&slot.length))
                    .unwrap_or(0);
                let rest = slot.saturating_sub(time_of(&inner));
                into.extend(inner);
                into.push(Point::Time(rest));
            }
            PlanNodeKind::Call(call) => {
                walk(&call.nodes, into);
                into.push(Point::Time(full_windows(&call.windows)));
            }
            PlanNodeKind::Repeat { count, nodes } => {
                looped(nodes, rounds(count), into);
            }
            PlanNodeKind::ForEach { values, nodes, .. } => {
                looped(nodes, u64::try_from(values.len()).unwrap_or(u64::MAX), into);
            }
            PlanNodeKind::Check(_)
            | PlanNodeKind::WaitUntil { .. }
            | PlanNodeKind::Let { .. }
            | PlanNodeKind::Attach { .. }
            | PlanNodeKind::Ask { .. }
            | PlanNodeKind::Operator { .. } => {}
        }
    }
}

/// A loop's body: its time times `rounds` when it holds no start or stop, else walked once.
fn looped(nodes: &[PlanNode], rounds: u64, into: &mut Vec<Point>) {
    let mut inner = Vec::new();
    walk(nodes, &mut inner);
    let handles = inner
        .iter()
        .any(|point| matches!(point, Point::Start(_) | Point::Stop(_)));
    if handles {
        into.extend(inner);
    } else {
        into.push(Point::Time(time_of(&inner).saturating_mul(rounds)));
    }
}

/// `capture-lines-exceeded` (`hbs_plan.md`, "P3-C1"): for each `start` of a stream that declares
/// `max_rate`, the sure time from the line to the first `stop` of its handle (else the end of the
/// scope: the test with its file's `setup` and `teardown`) times the rate, against `limit`, on the
/// `start`'s handle name. A lower bound: it does not refuse the plan.
fn captures(plan: &Plan, limit: u64, found: &mut Findings) {
    if plan.captures().is_empty() {
        return;
    }
    let mut reported: Vec<SlotId> = Vec::new();
    for scope in plan.scopes() {
        for test in plan.tests().get(scope.tests.clone()).unwrap_or_default() {
            if test.skip.is_some() {
                continue;
            }
            let mut points = Vec::new();
            walk(&scope.setup, &mut points);
            walk(&test.setup, &mut points);
            walk(&test.body, &mut points);
            walk(&test.teardown, &mut points);
            walk(&scope.teardown, &mut points);
            for (at, point) in points.iter().enumerate() {
                let Point::Start(slot) = point else {
                    continue;
                };
                let Some(capture) = plan.captures().iter().find(|capture| capture.slot == *slot)
                else {
                    continue;
                };
                if reported.contains(slot) {
                    continue;
                }
                let held = points[at + 1..]
                    .iter()
                    .take_while(|later| !matches!(later, Point::Stop(stopped) if stopped == slot))
                    .map(|later| match later {
                        Point::Time(time) => *time,
                        _ => 0,
                    })
                    .fold(0, u64::saturating_add);
                let items = crate::session::capture_items(&capture.max_rate, Nanos(held));
                if items > limit {
                    reported.push(*slot);
                    found.report_message(
                        capture.file,
                        PlanKind::CaptureLinesExceeded,
                        capture.handle,
                        DiagnosticData::None,
                        Wording {
                            english: format!(
                                "This capture writes at least {items} items at its highest rate; an attachment holds {limit} lines."
                            ),
                            korean: format!(
                                "이 잡기는 가장 높은 빈도로 적어도 {items}개 항목을 쓴다. 첨부 하나는 {limit}줄까지 담는다."
                            ),
                        },
                    );
                }
            }
        }
    }
}
