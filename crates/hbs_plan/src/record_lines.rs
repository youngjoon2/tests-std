//! GEN-R-19: a test whose run writes more record lines than a record holds is told so before
//! it runs. The count is from the plan and from below: every line the engine surely writes
//! for a node (an action, a wait, a judged line, a `let`, a resource line, a judged entry of a
//! window), each round of a `repeat` or `for each` whose count the plan knows. Nothing is
//! guessed upward: a loop whose count a run fills in counts no round.

use hbs_schema::{Diagnostic, DiagnosticData, Value};

use crate::kind::{Findings, PlanKind};
use crate::message::Wording;
use crate::node::{PlanNode, PlanNodeKind, PlanValue, PlanWindow};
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
    let made: Vec<(usize, Diagnostic)> = found.into_vec();
    plan.add_diagnostics(made);
}
