//! Independent SUMMARY peer plans under the T040 test-side watchdog.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::inspect_tests::bounded::{self, block_on};
use crate::inspect_tests::{Fixture, count, drive};
use hbs_rpc::{Message, mcp::*};
use serde_json::{Value, json};

const TOOLS: &str = include_str!("../fixtures/summary-tools.json");
const NORMAL: &str = include_str!("../fixtures/summary-normal.json");

fn carrier(envelope: &str) -> String {
    json!({"content":[{"type":"text","text":envelope}]}).to_string()
}
fn plan() -> Value {
    let mut p = inspect_tests::plan();
    p["list"] = TOOLS.trim().into();
    p["calls"] = json!({
        "hilbench_start_run":carrier(include_str!("../fixtures/job-start.json")),
        "hilbench_get_job":carrier(r#"{"schema_version":1,"ok":true,"data":{"status":"passed","exit_code":0}}"#),
        "hilbench_cancel_job":carrier(r#"{"schema_version":1,"ok":true,"data":{}}"#),
        "hilbench_result_summary":carrier(NORMAL),
    });
    p
}
fn observed(status: &str, id: &str) -> JobSnapshot {
    let envelope =
        json!({"schema_version":1,"ok":true,"data":{"status":status,"exit_code":0}}).to_string();
    let message = Message::parse(
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"result":{}}}"#,
            carrier(&envelope)
        )
        .as_bytes(),
    )
    .unwrap();
    let GetJobOutcome::Snapshot(job) =
        GetJobOutcome::decode(&message, &JobId::from_saved(id.into()))
    else {
        panic!()
    };
    job
}
fn calls(journal: &[Value]) -> Vec<&Value> {
    journal
        .iter()
        .filter(|m| m["method"] == "tools/call")
        .collect()
}
fn assert_contracts(rows: &[Contract]) {
    // AC11: all results and local rejection retain explicitly unverified basis.
    for id in [
        "HC-091", "HC-112", "HC-113", "HC-120", "HC-121", "HC-215", "HC-216", "HC-223", "HC-224",
    ] {
        assert!(rows.iter().any(|row| row.id == id));
    }
    assert!(rows.iter().all(|row| matches!(
        row.status,
        ContractStatus::AssumedUnverified | ContractStatus::DocumentedUnverified
    )));
}

#[test]
fn summary_schema_defects_disable_only_summary_and_preserve_all_other_calls() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-216, AC1: exact single name/properties/known required, local failure.
    for defect in ["absent", "duplicate", "argument", "required", "shape"] {
        let mut p = plan();
        let mut list: Value = serde_json::from_str(TOOLS).unwrap();
        let tools = list["tools"].as_array_mut().unwrap();
        let index = tools.len() - 1;
        match defect {
            "absent" => tools[index]["name"] = "FAKE-ONLY-summary-like".into(),
            "duplicate" => tools.push(tools[index].clone()),
            "argument" => tools[index]["inputSchema"]["properties"] = json!({}),
            "required" => {
                tools[index]["inputSchema"]["required"] = json!(["job_id", "FAKE-ONLY-required"])
            }
            "shape" => {}
            _ => panic!(),
        }
        let original = tools[index].to_string();
        let raw = if defect == "shape" {
            list.to_string().replace(
                &original,
                &original.replace(r#""job_id":{}"#, r#""job_id":{},"\u006aob_id":{}"#),
            )
        } else {
            list.to_string()
        };
        p["list"] = raw.clone().into();
        let mut f = Fixture::start(p);
        let ready = f.prepare().unwrap();
        assert!(
            ready.inspect.is_ok()
                && ready.start.is_ok()
                && ready.get.is_ok()
                && ready.cancel.is_ok()
        );
        assert!(ready.summary.is_err());
        assert_contracts(ready.summary_contracts);
        if defect == "argument" {
            assert!(
                matches!(&ready.summary, Err(UnavailableReason::ArgumentAbsent(key)) if key == "job_id")
            );
        }
        let error = f
            .session
            .result_summary(&observed("passed", "FAKE-ONLY-id"))
            .err()
            .unwrap();
        assert_contracts(error.contracts);
        assert_eq!(
            error.tool_list.as_ref().unwrap().pages[0]
                .field("result")
                .unwrap()
                .get(),
            raw
        );
        match (defect, *error.reason) {
            ("absent", UnavailableReason::ToolAbsent)
            | ("duplicate", UnavailableReason::AmbiguousTool) => {}
            ("argument", UnavailableReason::ArgumentAbsent(key)) => assert_eq!(key, "job_id"),
            ("required", UnavailableReason::UnsupportedRequired(keys)) => {
                assert_eq!(keys, ["FAKE-ONLY-required"])
            }
            (
                "shape",
                UnavailableReason::Shape(ErrorKind::Shape {
                    problem: ShapeProblem::DuplicateKey { key },
                    ..
                }),
            ) => assert_eq!(key, "job_id"),
            other => panic!("{other:?}"),
        }
        let pending = f.session.inspect(f.path()).unwrap();
        assert!(matches!(
            block_on(drive(&mut f.events, pending)).0.outcome,
            InspectOutcome::Inspection(_)
        ));
        let pending = f
            .session
            .start_mock(MockRun {
                script: f.path(),
                bench_config: None,
                elf_path: None,
                report: None,
            })
            .unwrap();
        assert!(matches!(
            block_on(drive(&mut f.events, pending)).0.outcome,
            StartOutcome::Started(_)
        ));
        let pending = f
            .session
            .get_job(JobId::from_saved("FAKE-ONLY-id".into()))
            .unwrap();
        assert!(matches!(
            block_on(drive(&mut f.events, pending)).0.outcome,
            GetJobOutcome::Snapshot(_)
        ));
        let pending = f
            .session
            .cancel_job(JobId::from_saved("FAKE-ONLY-id".into()))
            .unwrap();
        assert!(matches!(
            block_on(drive(&mut f.events, pending)).0.outcome,
            CancelOutcome::Accepted { .. }
        ));
        let journal = f.finish();
        assert_eq!(calls(&journal).len(), 4);
        assert!(
            calls(&journal)
                .iter()
                .all(|call| call["params"]["name"] != "hilbench_result_summary")
        );
        assert_eq!(count(&journal, "initialize"), 1);
        assert_eq!(count(&journal, "tools/list"), 1);
    }
}

#[test]
fn summary_requires_terminal_and_sends_exactly_one_opaque_id_request() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // Decision C, HC-223: use the caller's existing get result, no implicit get.
    let mut p = plan();
    p["ping"] = true.into();
    let mut f = Fixture::start(p);
    let error = f
        .session
        .result_summary(&observed("passed", "FAKE-ONLY"))
        .err()
        .unwrap();
    assert!(matches!(*error.reason, UnavailableReason::NotPrepared));
    assert_contracts(error.contracts);
    let ready = f.prepare().unwrap();
    assert!(ready.summary.is_ok());
    for status in ["queued", "running", "cancelling", "FAKE-ONLY-future"] {
        let snapshot = observed(status, "FAKE-ONLY");
        let error = f.session.result_summary(&snapshot).err().unwrap();
        assert!(
            matches!(*error.reason, UnavailableReason::JobNotTerminal(s) if s == snapshot.status)
        );
        assert_contracts(error.contracts);
    }
    let mut expected_args = Vec::new();
    for (status, id) in [
        ("passed", " FAKE-ONLY 한글 🚀 "),
        ("failed", "FAKE-ONLY\"\\\n"),
        ("error", ""),
        ("cancelled", "  "),
    ] {
        let snapshot = observed(status, id);
        let before = snapshot.clone();
        let pending = f.session.result_summary(&snapshot).unwrap();
        let response = block_on(drive(&mut f.events, pending)).0;
        assert_contracts(response.contracts);
        assert_contracts(response.outcome.contracts());
        assert_eq!(snapshot, before);
        assert_eq!(response.request.observed_job, before);
        assert_eq!(response.request.call.feature, Feature::Summary);
        assert_eq!(response.request.call.workspace, f.directory);
        assert_eq!(response.request.call.protocol_version, "2025-11-25");
        assert_eq!(
            response.request.call.tool,
            ready.summary.as_ref().unwrap().clone()
        );
        let expected = format!(r#"{{"job_id":{}}}"#, serde_json::to_string(id).unwrap());
        assert_eq!(
            response.request.call.arguments.as_str().as_bytes(),
            expected.as_bytes()
        );
        expected_args.push(expected);
        let SummaryOutcome::Summary(summary) = response.outcome else {
            panic!()
        };
        assert_eq!(summary.observed_job, before);
        assert_eq!(summary.facts.reported_passed(), Some(true));
        assert!(response.response.is_some());
    }
    let journal = f.finish();
    let sent = std::fs::read_to_string(f.directory.join("received.jsonl")).unwrap();
    let raw_calls = sent
        .lines()
        .filter_map(|line| {
            let message = Message::parse(line.as_bytes()).unwrap();
            if message.field("method")?.get() != r#""tools/call""# {
                return None;
            }
            let params = hbs_rpc::object_fields(message.field("params").unwrap()).unwrap();
            assert_eq!(params["name"].get(), r#""hilbench_result_summary""#);
            Some(params["arguments"].get().to_owned())
        })
        .collect::<Vec<_>>();
    assert_eq!(raw_calls, expected_args); // request bytes, not just parsed values
    assert_eq!(calls(&journal).len(), 4); // active/unknown send zero, terminal one each
    assert_eq!(count(&journal, "tools/list"), 1);
}

#[test]
fn summary_failures_keep_response_evidence_and_never_retry() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-107/108/215/223: each branch is a single call, no alternate tools.
    for mode in [
        "exit",
        "reject",
        "shape",
        "mcp_shape",
        "tool",
        "not_found",
        "unknown_job",
        "future",
        "empty",
    ] {
        let mut p = plan();
        match mode {
            "exit" | "reject" => p[mode] = "hilbench_result_summary".into(),
            "shape" => p["calls"]["hilbench_result_summary"] = carrier(r#"{"schema_version":1,"ok":true,"data":{"run":null}}"#).into(),
            "mcp_shape" => p["calls"]["hilbench_result_summary"] = r#"{"content":[],"content":[]}"#.into(),
            "tool" => p["calls"]["hilbench_result_summary"] = r#"{"content":[],"isError":true}"#.into(),
            "not_found" | "unknown_job" | "future" => p["calls"]["hilbench_result_summary"] = carrier(&json!({"schema_version":1,"ok":false,"error":{"code":mode,"message":"FAKE-ONLY rejection"}}).to_string()).into(),
            "empty" => p["calls"]["hilbench_result_summary"] = carrier(include_str!("../fixtures/summary-empty.json")).into(),
            _ => panic!(),
        }
        let mut f = Fixture::start(p);
        f.prepare().unwrap();
        let snapshot = observed("passed", "FAKE-ONLY-id");
        let pending = f.session.result_summary(&snapshot).unwrap();
        let response = block_on(drive(&mut f.events, pending)).0;
        assert_contracts(response.contracts);
        assert_contracts(response.outcome.contracts());
        match (mode, &response.outcome) {
            ("exit", SummaryOutcome::Failed(JobFailure::Mcp(McpError::NoResponse(_)))) => {
                assert!(response.response.is_none())
            }
            (
                "reject",
                SummaryOutcome::Failed(JobFailure::Mcp(McpError::Rejected { response, .. })),
            ) => assert!(response.raw().contains("FAKE-ONLY rejection")),
            (
                "mcp_shape",
                SummaryOutcome::Failed(JobFailure::Mcp(McpError::InvalidResult {
                    response, ..
                })),
            ) => assert!(response.raw().contains(r#""content":[],"content":[]"#)),
            (
                "shape",
                SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape {
                    path,
                    problem: ShapeProblem::Null,
                    ..
                })),
            ) => assert_eq!(path, "$.data.run"),
            ("tool", SummaryOutcome::Failed(JobFailure::ToolFailure { .. })) => {
                assert!(response.response.is_some())
            }
            ("not_found" | "unknown_job", SummaryOutcome::NotFound(e))
            | ("future", SummaryOutcome::Envelope(e)) => {
                assert_eq!(e.code, mode);
                assert_eq!(e.message, "FAKE-ONLY rejection");
            }
            ("empty", SummaryOutcome::Summary(s)) => assert_eq!(s.facts.executed_tc_count(), None),
            other => panic!("{other:?}"),
        }
        assert_eq!(response.request.observed_job, snapshot);
        assert_eq!(calls(&f.finish()).len(), 1);
    }
}

fn inspect_schema_keeps_stdin_open(defect: &str) {
    let mut p = plan();
    let descriptor = match defect {
        "shape" => {
            r#"{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{"path":{},"\u0070ath":{}}}}"#
        }
        "argument" => {
            r#"{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{}}}"#
        }
        "required" => {
            r#"{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{"path":{}},"required":["path","FAKE-ONLY-required"]}}"#
        }
        _ => panic!(),
    };
    p["list"] = format!(r#"{{"tools":[{descriptor},{{"name":"hilbench_get_job","inputSchema":{{"type":"object","properties":{{"job_id":{{}}}}}}}}]}}"#).into();
    let mut f = Fixture::start(p);
    let ready = f.prepare().unwrap();
    match (defect, ready.inspect) {
        ("shape", Err(UnavailableReason::Shape(_)))
        | ("argument", Err(UnavailableReason::ArgumentAbsent(_)))
        | ("required", Err(UnavailableReason::UnsupportedRequired(_))) => {}
        other => panic!("{other:?}"),
    }
    // AC15 / interface 9.2: sent AFTER prepare returns, so an actual response
    // proves stdin remains open. Merely inspecting end_reason is insufficient.
    let pending = f
        .session
        .get_job(JobId::from_saved("FAKE-ONLY-stdin-probe".into()))
        .unwrap();
    assert!(matches!(
        block_on(drive(&mut f.events, pending)).0.outcome,
        GetJobOutcome::Snapshot(_)
    ));
    assert_eq!(calls(&f.finish()).len(), 1);
}

#[test]
fn inspect_shape_error_keeps_stdin_open_after_prepare() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    inspect_schema_keeps_stdin_open("shape");
}
#[test]
fn inspect_missing_argument_keeps_stdin_open_after_prepare() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    inspect_schema_keeps_stdin_open("argument");
}
#[test]
fn inspect_unknown_required_keeps_stdin_open_after_prepare() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    inspect_schema_keeps_stdin_open("required");
}
