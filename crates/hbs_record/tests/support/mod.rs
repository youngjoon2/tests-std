//! Helpers of the tests: the scenarios as a table, the lines of a text, the executable lines
//! of a hand-built script with their place in the file, and small records built by hand
//! ([`record`]). Nothing here is the code under test.

pub mod record;

use hbs_bench::fixtures::{
    digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a, digest_sim_board_a_foreign,
};
use hbs_record::fixtures::{
    TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN, TEXT_RUN_FOREIGN_SETPOINT,
    TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING, TEXT_RUN_PASS,
    TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST, events_fail_current, events_fail_teardown,
    events_foreign_setpoint, events_limit_static, events_no_verdict, events_nothing, events_pass,
    events_peer_faults, events_sim_lost, exit_fail_current, exit_fail_teardown,
    exit_foreign_setpoint, exit_limit_static, exit_no_verdict, exit_nothing, exit_pass,
    exit_peer_faults, exit_sim_lost, result_fail_current, result_fail_teardown,
    result_foreign_setpoint, result_limit_static, result_no_verdict, result_nothing, result_pass,
    result_peer_faults, result_sim_lost,
};
use hbs_record::fixtures::{
    run_input_digest_fail_current, run_input_digest_fail_teardown,
    run_input_digest_foreign_setpoint, run_input_digest_limit_static, run_input_digest_no_verdict,
    run_input_digest_nothing, run_input_digest_pass, run_input_digest_peer_faults,
    run_input_digest_sim_lost,
};
use hbs_record::{Event, ExitCode, RunResult};
use hbs_schema::{Digest, Name, ScopeSeg};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_nothing, digest_pass, digest_peer_faults, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_limit_static, document_no_verdict,
    document_nothing, document_pass, document_peer_faults, script_fail_current,
    script_fail_teardown, script_foreign_setpoint, script_limit_static, script_no_verdict,
    script_nothing, script_pass, script_peer_faults,
};
use hbs_script::{Condition, Node, NodeKind, Operand, Script};
use hbs_text::TextDocument;

/// One scenario of plan 1.3 with every hand-made form this crate and the script crate have.
pub struct Scenario {
    pub id: &'static str,
    pub record: &'static str,
    pub events: fn() -> Vec<Event>,
    pub result: fn() -> RunResult,
    pub exit: fn() -> ExitCode,
    /// The test file the scenario runs.
    pub test: fn() -> Digest,
    pub document: fn() -> TextDocument,
    pub script: fn() -> Script,
    /// The DUT profile and simulation model of the run.
    pub dut: fn() -> Digest,
    pub sim: fn() -> Digest,
    /// The run input digest the header cites.
    pub input: fn() -> Digest,
}

pub fn scenarios() -> Vec<Scenario> {
    vec![
        Scenario {
            id: "pass",
            record: TEXT_RUN_PASS,
            events: events_pass,
            result: result_pass,
            exit: exit_pass,
            test: digest_pass,
            document: document_pass,
            script: script_pass,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_pass,
        },
        Scenario {
            id: "fail_current",
            record: TEXT_RUN_FAIL_CURRENT,
            events: events_fail_current,
            result: result_fail_current,
            exit: exit_fail_current,
            test: digest_fail_current,
            document: document_fail_current,
            script: script_fail_current,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_fail_current,
        },
        Scenario {
            id: "fail_teardown",
            record: TEXT_RUN_FAIL_TEARDOWN,
            events: events_fail_teardown,
            result: result_fail_teardown,
            exit: exit_fail_teardown,
            test: digest_fail_teardown,
            document: document_fail_teardown,
            script: script_fail_teardown,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_fail_teardown,
        },
        Scenario {
            id: "limit_static",
            record: TEXT_RUN_LIMIT_STATIC,
            events: events_limit_static,
            result: result_limit_static,
            exit: exit_limit_static,
            test: digest_limit_static,
            document: document_limit_static,
            script: script_limit_static,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_limit_static,
        },
        Scenario {
            id: "foreign_setpoint",
            record: TEXT_RUN_FOREIGN_SETPOINT,
            events: events_foreign_setpoint,
            result: result_foreign_setpoint,
            exit: exit_foreign_setpoint,
            test: digest_foreign_setpoint,
            document: document_foreign_setpoint,
            script: script_foreign_setpoint,
            dut: digest_dut_board_a_foreign,
            sim: digest_sim_board_a_foreign,
            input: run_input_digest_foreign_setpoint,
        },
        Scenario {
            id: "nothing",
            record: TEXT_RUN_NOTHING,
            events: events_nothing,
            result: result_nothing,
            exit: exit_nothing,
            test: digest_nothing,
            document: document_nothing,
            script: script_nothing,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_nothing,
        },
        Scenario {
            id: "no_verdict",
            record: TEXT_RUN_NO_VERDICT,
            events: events_no_verdict,
            result: result_no_verdict,
            exit: exit_no_verdict,
            test: digest_no_verdict,
            document: document_no_verdict,
            script: script_no_verdict,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_no_verdict,
        },
        Scenario {
            id: "peer_faults",
            record: TEXT_RUN_PEER_FAULTS,
            events: events_peer_faults,
            result: result_peer_faults,
            exit: exit_peer_faults,
            test: digest_peer_faults,
            document: document_peer_faults,
            script: script_peer_faults,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_peer_faults,
        },
        Scenario {
            id: "sim_lost",
            record: TEXT_RUN_SIM_LOST,
            events: events_sim_lost,
            result: result_sim_lost,
            exit: exit_sim_lost,
            test: digest_pass,
            document: document_pass,
            script: script_pass,
            dut: digest_dut_board_a,
            sim: digest_sim_board_a,
            input: run_input_digest_sim_lost,
        },
    ]
}

/// The lines of a text, cut after each line feed, without the line feed.
pub fn lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// What an executable line of a script is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    Test {
        title: String,
    },
    Action {
        role: Name,
        verb: Name,
    },
    Within,
    /// `expect` or `always`; `in_window` when it stands under a `within`.
    Judging {
        always: bool,
        role: Name,
        reading: Name,
        in_window: bool,
    },
    Wait,
}

/// An executable line of a script and the step path it has in a plan and a record.
#[derive(Clone, Debug)]
pub struct ScriptLine {
    pub line: u32,
    pub path: Vec<ScopeSeg>,
    pub kind: LineKind,
}

fn number(document: &TextDocument, node: &Node) -> u32 {
    let found = document.line(node.line).map(|line| line.number);
    match found.and_then(|number| u32::try_from(number).ok()) {
        Some(number) => number,
        None => panic!("a node of the script is not a line of the document"),
    }
}

fn operand(condition: &Condition) -> (Name, Name) {
    match &condition.left {
        Operand::Reading { role, reading, .. } => (role.value.clone(), reading.value.clone()),
        other => panic!("the scenarios judge readings, not {other:?}"),
    }
}

/// Every line of `script` that a plan node or a record line can point at, in line order.
pub fn script_lines(document: &TextDocument, script: &Script) -> Vec<ScriptLine> {
    let mut found = Vec::new();
    let mut k = 0;
    for node in &script.nodes {
        let NodeKind::Test(title) = &node.kind else {
            continue;
        };
        k += 1;
        let body = vec![ScopeSeg::File, ScopeSeg::Test(k)];
        found.push(ScriptLine {
            line: number(document, node),
            path: body.clone(),
            kind: LineKind::Test {
                title: title.value.clone(),
            },
        });
        for child in &node.children {
            match &child.kind {
                NodeKind::Setup | NodeKind::Teardown => {
                    let segment = if matches!(child.kind, NodeKind::Setup) {
                        ScopeSeg::Setup
                    } else {
                        ScopeSeg::Teardown
                    };
                    let mut path = body.clone();
                    path.push(segment);
                    for line in &child.children {
                        executable(document, line, &path, &mut found);
                    }
                }
                _ => executable(document, child, &body, &mut found),
            }
        }
    }
    found.sort_by_key(|line| line.line);
    found
}

fn executable(
    document: &TextDocument,
    node: &Node,
    path: &[ScopeSeg],
    found: &mut Vec<ScriptLine>,
) {
    let line = number(document, node);
    let kind = match &node.kind {
        NodeKind::Action(action) => LineKind::Action {
            role: action.role.value.clone(),
            verb: action.verb.value.clone(),
        },
        NodeKind::Wait(_) => LineKind::Wait,
        NodeKind::Expect(condition) | NodeKind::Always(condition) => {
            let (role, reading) = operand(&condition.condition);
            LineKind::Judging {
                always: matches!(node.kind, NodeKind::Always(_)),
                role,
                reading,
                in_window: false,
            }
        }
        NodeKind::About(_) => return,
        other => panic!("line {line}: the scenarios have no {other:?} here"),
    };
    found.push(ScriptLine {
        line,
        path: path.to_vec(),
        kind,
    });
    for child in &node.children {
        let NodeKind::Within(_) = &child.kind else {
            panic!("line {line}: an action of the scenarios holds only a `within`");
        };
        found.push(ScriptLine {
            line: number(document, child),
            path: path.to_vec(),
            kind: LineKind::Within,
        });
        for judging in &child.children {
            let (NodeKind::Expect(condition) | NodeKind::Always(condition)) = &judging.kind else {
                panic!("line {line}: a window of the scenarios holds only judging lines");
            };
            let (role, reading) = operand(&condition.condition);
            found.push(ScriptLine {
                line: number(document, judging),
                path: path.to_vec(),
                kind: LineKind::Judging {
                    always: matches!(judging.kind, NodeKind::Always(_)),
                    role,
                    reading,
                    in_window: true,
                },
            });
        }
    }
}
