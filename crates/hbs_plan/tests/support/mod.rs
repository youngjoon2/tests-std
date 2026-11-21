//! Helpers of the tests: the scenarios as a table, and the lines of a hand-built script that a
//! plan points at, with their place in the file. Nothing here is the code under test.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign};
use hbs_catalog::Registry;
use hbs_plan::fixtures::{
    plan_fail_current, plan_fail_current_s2, plan_fail_teardown, plan_fail_teardown_s2,
    plan_foreign_setpoint, plan_foreign_setpoint_s2, plan_limit_static, plan_no_verdict,
    plan_nothing, plan_pass, plan_pass_s2, plan_peer_faults, plan_sim_lost, plan_sim_lost_s2,
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass, runnable_peer_faults, runnable_sim_lost,
};
use hbs_plan::{DutInput, Plan, PlanInput, RunnablePlan, SourceFile, build};
use hbs_schema::fixtures::digest;
use hbs_schema::{Diagnostic, Digest, Layer, ScopeSeg};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_nothing, digest_pass, digest_peer_faults, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_limit_static, document_no_verdict,
    document_nothing, document_pass, document_peer_faults, script_fail_current,
    script_fail_teardown, script_foreign_setpoint, script_limit_static, script_no_verdict,
    script_nothing, script_pass, script_peer_faults,
};
use hbs_script::{Node, NodeKind, Script, parse};
use hbs_text::{ByteRange, TextDocument};

/// One scenario of plan 1.3 with the plan fixtures and the hand-made inputs of `build`.
pub struct Scenario {
    pub id: &'static str,
    pub plan: fn() -> Plan,
    /// The plan contract 25's `build` gives for the scenario's input: the stage-2 twin of the
    /// stage-1 plan where the static checks change it (description document, 4.13.4; S2-N9b
    /// moves the stage-1 scenario tests to the twins), else the stage-1 plan, which stays true.
    pub built: fn() -> Plan,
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
                built: plan,
                runnable,
                test,
                document,
                script,
                dut,
            }
        };
    let twin = |built: fn() -> Plan, scenario: Scenario| Scenario { built, ..scenario };
    vec![
        twin(
            plan_pass_s2,
            scenario(
                "pass",
                plan_pass,
                Some(runnable_pass),
                digest_pass,
                document_pass,
                script_pass,
                dut_board_a,
            ),
        ),
        twin(
            plan_fail_current_s2,
            scenario(
                "fail_current",
                plan_fail_current,
                Some(runnable_fail_current),
                digest_fail_current,
                document_fail_current,
                script_fail_current,
                dut_board_a,
            ),
        ),
        twin(
            plan_fail_teardown_s2,
            scenario(
                "fail_teardown",
                plan_fail_teardown,
                Some(runnable_fail_teardown),
                digest_fail_teardown,
                document_fail_teardown,
                script_fail_teardown,
                dut_board_a,
            ),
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
        twin(
            plan_foreign_setpoint_s2,
            scenario(
                "foreign_setpoint",
                plan_foreign_setpoint,
                Some(runnable_foreign_setpoint),
                digest_foreign_setpoint,
                document_foreign_setpoint,
                script_foreign_setpoint,
                dut_board_a_foreign,
            ),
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
        twin(
            plan_sim_lost_s2,
            scenario(
                "sim_lost",
                plan_sim_lost,
                Some(runnable_sim_lost),
                digest_pass,
                document_pass,
                script_pass,
                dut_board_a,
            ),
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

/// A test file written in a test, its script by `hbs_script::parse`, and the plan `build`
/// gives for it.
pub struct Built {
    pub document: TextDocument,
    pub script: Script,
    pub plan: Plan,
}

impl Built {
    /// The range of the `occurrence`-th `text` in line `line` (from 1).
    pub fn at(&self, line: usize, text: &str, occurrence: usize) -> ByteRange {
        hbs_script::fixtures::token("case", &self.document, line, text, occurrence)
    }

    /// The diagnostics of the binding layer, in plan order.
    pub fn binding(&self) -> Vec<Diagnostic> {
        self.plan
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.layer == Layer::Binding)
            .cloned()
            .collect()
    }

    /// The diagnostics of the script, in plan order.
    pub fn syntax(&self) -> Vec<Diagnostic> {
        self.plan
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.layer != Layer::Binding)
            .cloned()
            .collect()
    }
}

/// The digest the plans of the written cases cite. It is no file's digest.
pub fn case_digest() -> Digest {
    digest('c')
}

/// `build` for a text, with the registry and the DUT profile given.
pub fn build_with(text: &str, registry: &Registry, dut: &DutProfile) -> Built {
    let document = match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("a case text is UTF-8: {error:?}"),
    };
    let script = parse(&document);
    let file = case_digest();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &file)],
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    });
    Built {
        document,
        script,
        plan,
    }
}
