//! Helpers of the tests: the scenarios as a table, and the lines of a hand-built script that a
//! plan points at, with their place in the file. Nothing here is the code under test.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign};
use hbs_plan::fixtures::{
    plan_fail_current, plan_fail_teardown, plan_foreign_setpoint, plan_limit_static,
    plan_no_verdict, plan_nothing, plan_pass, plan_peer_faults, plan_sim_lost,
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass, runnable_peer_faults, runnable_sim_lost,
};
use hbs_plan::{Plan, RunnablePlan};
use hbs_schema::{Digest, ScopeSeg};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_nothing, digest_pass, digest_peer_faults, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_limit_static, document_no_verdict,
    document_nothing, document_pass, document_peer_faults, script_fail_current,
    script_fail_teardown, script_foreign_setpoint, script_limit_static, script_no_verdict,
    script_nothing, script_pass, script_peer_faults,
};
use hbs_script::{Node, NodeKind, Script};
use hbs_text::TextDocument;

/// One scenario of plan 1.3 with the plan fixtures and the hand-made inputs of `build`.
pub struct Scenario {
    pub id: &'static str,
    pub plan: fn() -> Plan,
    /// `None` for the one scenario whose plan is not runnable.
    pub runnable: Option<fn() -> RunnablePlan>,
    pub test: fn() -> Digest,
    pub document: fn() -> TextDocument,
    pub script: fn() -> Script,
    pub dut: fn() -> DutProfile,
}

pub fn scenarios() -> Vec<Scenario> {
    let scenario =
        |id, plan, runnable, test, document, script, dut: fn() -> DutProfile| -> Scenario {
            Scenario {
                id,
                plan,
                runnable,
                test,
                document,
                script,
                dut,
            }
        };
    vec![
        scenario(
            "pass",
            plan_pass,
            Some(runnable_pass),
            digest_pass,
            document_pass,
            script_pass,
            dut_board_a,
        ),
        scenario(
            "fail_current",
            plan_fail_current,
            Some(runnable_fail_current),
            digest_fail_current,
            document_fail_current,
            script_fail_current,
            dut_board_a,
        ),
        scenario(
            "fail_teardown",
            plan_fail_teardown,
            Some(runnable_fail_teardown),
            digest_fail_teardown,
            document_fail_teardown,
            script_fail_teardown,
            dut_board_a,
        ),
        scenario(
            "limit_static",
            plan_limit_static,
            None,
            digest_limit_static,
            document_limit_static,
            script_limit_static,
            dut_board_a,
        ),
        scenario(
            "foreign_setpoint",
            plan_foreign_setpoint,
            Some(runnable_foreign_setpoint),
            digest_foreign_setpoint,
            document_foreign_setpoint,
            script_foreign_setpoint,
            dut_board_a_foreign,
        ),
        scenario(
            "nothing",
            plan_nothing,
            Some(runnable_nothing),
            digest_nothing,
            document_nothing,
            script_nothing,
            dut_board_a,
        ),
        scenario(
            "no_verdict",
            plan_no_verdict,
            Some(runnable_no_verdict),
            digest_no_verdict,
            document_no_verdict,
            script_no_verdict,
            dut_board_a,
        ),
        scenario(
            "peer_faults",
            plan_peer_faults,
            Some(runnable_peer_faults),
            digest_peer_faults,
            document_peer_faults,
            script_peer_faults,
            dut_board_a,
        ),
        scenario(
            "sim_lost",
            plan_sim_lost,
            Some(runnable_sim_lost),
            digest_pass,
            document_pass,
            script_pass,
            dut_board_a,
        ),
    ]
}

/// A line of a script that a plan part points at.
#[derive(Clone, Debug)]
pub struct ScriptLine {
    pub line: u32,
    pub path: Vec<ScopeSeg>,
    /// Whether the line stands under a `within`.
    pub in_window: bool,
    pub node: Node,
}

fn number(document: &TextDocument, node: &Node) -> u32 {
    let found = document.line(node.line).map(|line| line.number);
    match found.and_then(|number| u32::try_from(number).ok()) {
        Some(number) => number,
        None => panic!("a node of the script is not a line of the document"),
    }
}

/// The `test` lines and every line under them except `about`, `setup` and `teardown`, in line
/// order.
pub fn script_lines(document: &TextDocument, script: &Script) -> Vec<ScriptLine> {
    let mut found = Vec::new();
    let mut k = 0;
    for node in &script.nodes {
        let NodeKind::Test(_) = &node.kind else {
            continue;
        };
        k += 1;
        let body = vec![ScopeSeg::File, ScopeSeg::Test(k)];
        found.push(ScriptLine {
            line: number(document, node),
            path: body.clone(),
            in_window: false,
            node: node.clone(),
        });
        for child in &node.children {
            let segment = match child.kind {
                NodeKind::Setup => ScopeSeg::Setup,
                NodeKind::Teardown => ScopeSeg::Teardown,
                NodeKind::About(_) => continue,
                _ => {
                    under(document, child, &body, false, &mut found);
                    continue;
                }
            };
            let mut path = body.clone();
            path.push(segment);
            for line in &child.children {
                under(document, line, &path, false, &mut found);
            }
        }
    }
    found.sort_by_key(|line| line.line);
    found
}

fn under(
    document: &TextDocument,
    node: &Node,
    path: &[ScopeSeg],
    in_window: bool,
    found: &mut Vec<ScriptLine>,
) {
    found.push(ScriptLine {
        line: number(document, node),
        path: path.to_vec(),
        in_window,
        node: node.clone(),
    });
    let window = matches!(node.kind, NodeKind::Within(_));
    for child in &node.children {
        under(document, child, path, in_window || window, found);
    }
}
