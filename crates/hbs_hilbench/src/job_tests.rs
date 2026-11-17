//! Independent hand-authored HC-215–222 server plans on T027's test transport.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::inspect_tests::bounded::{self, block_on};
use crate::inspect_tests::{Fixture, count, drive, drive_ping, drive_tests};
use futures::{Future, StreamExt};
use hbs_rpc::{Event, mcp::*};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    task::{Context, Poll},
};

const TOOLS: &str = include_str!("../fixtures/job-tools.json");

fn carrier(envelope: &str) -> String {
    json!({"content":[{"type":"text","text":envelope}]}).to_string()
}
fn plan() -> Value {
    let mut p = inspect_tests::plan();
    // The hand-written JSON file ends with LF; a protocol message must not.
    p["list"] = TOOLS.trim().into();
    p["calls"] = json!({
        "hilbench_start_run":carrier(include_str!("../fixtures/job-start.json")),
        "hilbench_get_job":carrier(include_str!("../fixtures/job-running.json")),
        "hilbench_cancel_job":carrier(r#"{"schema_version":1,"ok":true,"data":{"accepted":true}}"#),
    });
    p
}
fn run(f: &Fixture) -> MockRun {
    MockRun {
        script: f.path(),
        bench_config: None,
        elf_path: None,
        report: None,
    }
}
fn calls(journal: &[Value]) -> Vec<&Value> {
    journal
        .iter()
        .filter(|m| m["method"] == "tools/call")
        .collect()
}
fn without(p: &mut Value, name: &str) {
    let mut list: Value = serde_json::from_str(p["list"].as_str().unwrap()).unwrap();
    list["tools"]
        .as_array_mut()
        .unwrap()
        .retain(|t| t["name"] != name);
    p["list"] = list.to_string().into();
}

async fn request_seen(events: &mut McpEvents) {
    while let Some(event) = events.next().await {
        if matches!(event, McpEvent::Transport(Event::Message(ref m)) if m.raw().contains("fixture/request_seen"))
        {
            return;
        }
    }
    panic!("peer ended without receiving request");
}

#[test]
fn abandoning_pending_job_calls_sends_no_cancellation_or_retry() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-099/220/222: enqueue is synchronous; abandoning a future is local.
    for feature in [Feature::Start, Feature::Get, Feature::Cancel] {
        let mut p = plan();
        p["silence"] = "call".into();
        let mut f = Fixture::start(p);
        f.prepare().unwrap();
        let id = JobId::from_saved("fake-id".into());
        match feature {
            Feature::Start => drop(f.session.start_mock(run(&f)).unwrap()),
            Feature::Get => drop(f.session.get_job(id).unwrap()),
            Feature::Cancel => drop(f.session.cancel_job(id).unwrap()),
            _ => panic!(),
        }
        block_on(request_seen(&mut f.events));
        let journal = f.finish();
        assert_eq!(journal.len(), 4); // initialize, initialized, list, one call.
        assert_eq!(calls(&journal).len(), 1);
    }
}

#[test]
fn shared_session_prepares_once_interleaves_features_and_drives_ping() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // AC1/3/6/9/10, HC-209/216/217/220/222, document 04 §3 L39–41.
    let mut p = plan();
    p["ping"] = true.into();
    let mut f = Fixture::start(p);
    let ready = block_on(drive_ping(&mut f.events, f.session.prepare()))
        .0
        .unwrap();
    assert!(
        ready.inspect.is_ok() && ready.start.is_ok() && ready.get.is_ok() && ready.cancel.is_ok()
    );
    let inspection = f.session.inspect(f.path()).unwrap();
    assert!(matches!(
        block_on(drive_ping(&mut f.events, inspection)).0.outcome,
        InspectOutcome::Inspection(_)
    ));
    let mut input = run(&f);
    input.bench_config = Some(r"C:\FAKE-ONLY\outside\config.yaml".into());
    input.elf_path = Some(r"D:\FAKE-ONLY\outside\firmware.elf".into());
    input.report = Some("caller-confirmed".into());
    let pending = f.session.start_mock(input.clone()).unwrap();
    let (response, events) = block_on(drive_tests::response_before_ping(&mut f.events, pending));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))
    );
    assert_eq!(response.request.input, input);
    assert_eq!(response.request.call.workspace, f.directory);
    assert_eq!(response.request.call.protocol_version, "2025-11-25");
    assert_eq!(response.request.call.tool, ready.start.unwrap());
    let StartOutcome::Started(job) = response.outcome else {
        panic!()
    };
    let get = f.session.get_job(job.id.clone()).unwrap();
    assert!(matches!(
        block_on(drive_ping(&mut f.events, get)).0.outcome,
        GetJobOutcome::Snapshot(_)
    ));
    let cancel = f.session.cancel_job(job.id.clone()).unwrap();
    assert!(matches!(
        block_on(drive_ping(&mut f.events, cancel)).0.outcome,
        CancelOutcome::Accepted { .. }
    ));
    let journal = f.finish();
    assert_eq!(count(&journal, "initialize"), 1);
    assert_eq!(count(&journal, "tools/list"), 1);
    let sent = calls(&journal);
    assert_eq!(sent.len(), 4);
    let expected = json!({"script":input.script.to_str().unwrap().replace('\\',"/"), "mode":"mock", "bench_config":"C:/FAKE-ONLY/outside/config.yaml", "elf_path":"D:/FAKE-ONLY/outside/firmware.elf", "report":"caller-confirmed"});
    assert_eq!(sent[1]["params"]["arguments"], expected);
    // Raw request argument text is the exact compact JSON received by the peer.
    let raw_lines = std::fs::read_to_string(f.directory.join("received.jsonl")).unwrap();
    assert!(raw_lines.contains(response.request.call.arguments.as_str()));
    assert_eq!(
        sent[2]["params"],
        json!({"name":"hilbench_get_job","arguments":{"job_id":job.id.as_str()}})
    );
    assert_eq!(
        sent[3]["params"],
        json!({"name":"hilbench_cancel_job","arguments":{"job_id":job.id.as_str()}})
    );
    assert_eq!(
        journal.iter().filter(|m| m["id"] == "server-ping").count(),
        5
    );
}

#[test]
fn unavailable_features_do_not_close_other_features_or_an_empty_session() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // AC2: capability failure is local; initialize/list failures still close.
    for missing in ["hilbench_inspect_script", "hilbench_start_run", "all"] {
        let mut p = plan();
        if missing == "all" {
            p["list"] = r#"{"tools":[]}"#.into();
            p["after_list_ping"] = true.into();
        } else {
            without(&mut p, missing);
        }
        let mut f = Fixture::start(p);
        let ready = f.prepare().unwrap();
        assert!(f.session.ready().is_some());
        if missing == "hilbench_inspect_script" || missing == "all" {
            assert!(matches!(ready.inspect, Err(UnavailableReason::ToolAbsent)));
            let error = f.session.inspect(f.path()).err().unwrap();
            assert!(error.tool_list.is_some());
        }
        if missing == "hilbench_start_run" || missing == "all" {
            let error = f.session.start_mock(run(&f)).err().unwrap();
            assert!(matches!(*error.reason, UnavailableReason::ToolAbsent));
            assert!(error.tool_list.is_some());
        }
        if missing != "all" {
            let pending = f
                .session
                .get_job(JobId::from_saved("opaque".into()))
                .unwrap();
            assert!(matches!(
                block_on(drive(&mut f.events, pending)).0.outcome,
                GetJobOutcome::Snapshot(_)
            ));
            if missing == "hilbench_inspect_script" {
                let pending = f.session.start_mock(run(&f)).unwrap();
                assert!(matches!(
                    block_on(drive(&mut f.events, pending)).0.outcome,
                    StartOutcome::Started(_)
                ));
            }
        } else {
            assert!(ready.start.is_err() && ready.get.is_err() && ready.cancel.is_err());
            // A reply sent after list completion proves stdin stayed open.
            block_on(async {
                loop {
                    let event = f.events.next().await.unwrap();
                    if matches!(event, McpEvent::Transport(Event::Message(ref m)) if m.raw().contains("fixture/list_ping_done"))
                    {
                        break;
                    }
                }
            });
        }
        // Session still owns an open stdin until the explicit caller close.
        assert!(f.session.end_reason().is_none());
        let journal = f.finish();
        assert_eq!(count(&journal, "initialize"), 1);
        assert_eq!(count(&journal, "tools/list"), 1);
        assert_eq!(
            calls(&journal).len(),
            match missing {
                "all" => 0,
                "hilbench_inspect_script" => 2,
                _ => 1,
            }
        );
    }
}

#[test]
fn feature_schemas_reject_independently_and_keep_original_list() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-209/216: exact name, single descriptor, supplied properties, known required.
    for (name, key, feature) in [
        ("hilbench_start_run", "mode", Feature::Start),
        ("hilbench_get_job", "job_id", Feature::Get),
        ("hilbench_cancel_job", "job_id", Feature::Cancel),
    ] {
        for defect in [
            "absent",
            "duplicate",
            "property",
            "required",
            "properties_duplicate",
        ] {
            let mut p = plan();
            let mut list: Value = serde_json::from_str(TOOLS).unwrap();
            let tools = list["tools"].as_array_mut().unwrap();
            let index = tools.iter().position(|t| t["name"] == name).unwrap();
            match defect {
                "absent" => {
                    tools[index]["name"] = format!("{name}_like").into();
                }
                "duplicate" => {
                    tools.push(tools[index].clone());
                }
                "property" => {
                    tools[index]["inputSchema"]["properties"]
                        .as_object_mut()
                        .unwrap()
                        .remove(key);
                }
                "required" => {
                    tools[index]["inputSchema"]["required"] = json!([key, "future_required"]);
                }
                "properties_duplicate" => {}
                _ => panic!(),
            }
            let original = tools[index].to_string();
            let mut raw = list.to_string();
            if defect == "properties_duplicate" {
                // Only the selected descriptor gets duplicate properties.
                let bad = original.replace(
                    &format!(r#""{key}":{{}}"#),
                    &format!(r#""{key}":{{}},"{key}":{{}}"#),
                );
                assert_ne!(original, bad);
                raw = raw.replace(&original, &bad);
            }
            p["list"] = raw.clone().into();
            let mut f = Fixture::start(p);
            let ready = f.prepare().unwrap();
            let error = match feature {
                Feature::Start => f.session.start_mock(run(&f)).err().unwrap(),
                Feature::Get => f
                    .session
                    .get_job(JobId::from_saved("id".into()))
                    .err()
                    .unwrap(),
                Feature::Cancel => f
                    .session
                    .cancel_job(JobId::from_saved("id".into()))
                    .err()
                    .unwrap(),
                _ => panic!(),
            };
            match (defect, &*error.reason) {
                ("absent", UnavailableReason::ToolAbsent)
                | ("duplicate", UnavailableReason::AmbiguousTool) => {}
                ("property", UnavailableReason::ArgumentAbsent(k)) => assert_eq!(k, key),
                ("required", UnavailableReason::UnsupportedRequired(keys)) => {
                    assert_eq!(keys, &["future_required"])
                }
                (
                    "properties_duplicate",
                    UnavailableReason::Shape(ErrorKind::Shape {
                        problem: ShapeProblem::DuplicateKey { key: k },
                        ..
                    }),
                ) => assert_eq!(k, key),
                _ => panic!("{defect}: {error:?}"),
            }
            assert_eq!(
                error.tool_list.unwrap().pages[0]
                    .field("result")
                    .unwrap()
                    .get(),
                raw
            );
            assert!(ready.inspect.is_ok());
            let inspect = f.session.inspect(f.path()).unwrap();
            assert!(matches!(
                block_on(drive(&mut f.events, inspect)).0.outcome,
                InspectOutcome::Inspection(_)
            ));
            assert_eq!(calls(&f.finish()).len(), 1);
        }
    }
}

#[test]
fn start_preflight_and_reserved_devices_send_nothing() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-210/217, F2: same lexical checker for inspect and script, no filesystem read.
    let mut f = Fixture::start(plan());
    let error = f.session.start_mock(run(&f)).err().unwrap();
    assert!(matches!(*error.reason, UnavailableReason::NotPrepared));
    f.prepare().unwrap();
    for path in [
        PathBuf::from("relative.csv"),
        f.directory.join("../outside.csv"),
        f.directory.clone(),
    ] {
        let mut input = run(&f);
        input.script = path;
        assert!(matches!(
            *f.session.start_mock(input).err().unwrap().reason,
            UnavailableReason::File(_)
        ));
    }
    // Microsoft naming rules, plus extensions; independent of GetFullPathNameW.
    for name in [
        "NUL",
        "sub/nul",
        "NUL.csv",
        "CON",
        "PRN",
        "AUX",
        "COM1",
        "COM9",
        "LPT1",
        "LPT9",
        "COM¹",
        "COM²",
        "COM³",
        "LPT¹",
        "LPT²",
        "LPT³",
        "sub/LpT2.csv",
        "NUL .csv",
    ] {
        let path = f.directory.join(name);
        let inspect = f.session.inspect(path.clone()).err().unwrap();
        assert!(
            matches!(
                *inspect.reason,
                UnavailableReason::File(InspectPathProblem::DevicePath)
            ),
            "{name}"
        );
        let mut input = run(&f);
        input.script = path;
        assert!(
            matches!(
                *f.session.start_mock(input).err().unwrap().reason,
                UnavailableReason::File(InspectPathProblem::DevicePath)
            ),
            "{name}"
        );
    }
    for which in [0, 1] {
        let mut input = run(&f);
        if which == 0 {
            input.bench_config = Some("relative.yaml".into());
        } else {
            input.elf_path = Some("relative.elf".into());
        }
        assert!(matches!(
            *f.session.start_mock(input).err().unwrap().reason,
            UnavailableReason::InputPath {
                problem: InspectPathProblem::Relative,
                ..
            }
        ));
    }
    assert_eq!(calls(&f.finish()).len(), 0);
    for name in ["COM0", "COM10", "LPT0", "LPT10", "nul-file.csv", "null.csv"] {
        assert!(
            inspect_path::contained(
                std::path::Path::new(r"C:\FAKE-ONLY\w"),
                &PathBuf::from(r"C:\FAKE-ONLY\w").join(name)
            )
            .is_ok()
        );
    }
    for (key, missing_property) in ["bench_config", "elf_path", "report"]
        .into_iter()
        .flat_map(|key| [(key, true), (key, false)])
    {
        let mut p = plan();
        let mut list: Value = serde_json::from_str(TOOLS).unwrap();
        let schema = &mut list["tools"][1]["inputSchema"];
        if missing_property {
            schema["properties"].as_object_mut().unwrap().remove(key);
        } else {
            schema["required"] = json!(["script", "mode", key]);
        }
        p["list"] = list.to_string().into();
        let mut f = Fixture::start(p);
        f.prepare().unwrap();
        let mut input = run(&f);
        if missing_property {
            match key {
                "bench_config" => input.bench_config = Some(r"C:\FAKE-ONLY\config.yaml".into()),
                "elf_path" => input.elf_path = Some(r"D:\FAKE-ONLY\firmware.elf".into()),
                "report" => input.report = Some("confirmed".into()),
                _ => panic!(),
            }
        }
        let error = f.session.start_mock(input).err().unwrap();
        match *error.reason {
            UnavailableReason::ArgumentAbsent(k) => {
                assert!(missing_property);
                assert_eq!(k, key);
            }
            UnavailableReason::MissingRequired(keys) => {
                assert!(!missing_property);
                assert_eq!(keys, [key]);
            }
            e => panic!("{e:?}"),
        }
        assert_eq!(calls(&f.finish()).len(), 0);
    }
}

#[test]
fn start_failure_records_are_complete_and_never_retried() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-219, document 04 §5 L78: any unproven start stays unknown.
    for mode in [
        "exit",
        "silence",
        "reject",
        "missing",
        "envelope_duplicate",
        "result_duplicate",
        "tool",
        "busy",
        "future",
    ] {
        let mut p = plan();
        match mode {
            "exit" | "reject" | "silence" => p[mode] = "hilbench_start_run".into(),
            "missing" => p["calls"]["hilbench_start_run"] = carrier(r#"{"schema_version":1,"ok":true,"data":{"status":"queued"}}"#).into(),
            "envelope_duplicate" => p["calls"]["hilbench_start_run"] = carrier(r#"{"schema_version":1,"ok":false,"ok":true,"data":{"job_id":"x","status":"queued"}}"#).into(),
            "result_duplicate" => p["calls"]["hilbench_start_run"] = r#"{"content":[],"content":[]}"#.into(),
            "tool" => p["calls"]["hilbench_start_run"] = r#"{"isError":true,"content":[]}"#.into(),
            "busy" | "future" => p["calls"]["hilbench_start_run"] = carrier(&json!({"schema_version":1,"ok":false,"error":{"code":mode,"message":"raw reason"}}).to_string()).into(),
            _ => panic!(),
        }
        let mut f = Fixture::start(p.clone());
        f.prepare().unwrap();
        let input = run(&f);
        let mut pending = f.session.start_mock(input.clone()).unwrap();
        if mode == "silence" {
            block_on(request_seen(&mut f.events));
            assert!(
                pending
                    .as_mut()
                    .poll(&mut Context::from_waker(futures::task::noop_waker_ref()))
                    .is_pending()
            );
            f.session.close_stdin();
        }
        let response = block_on(drive(&mut f.events, pending)).0;
        match (mode, &response.outcome) {
            (
                "exit" | "silence",
                StartOutcome::Unknown(JobFailure::Mcp(McpError::NoResponse(_))),
            ) => {
                assert!(response.response.is_none())
            }
            (
                "reject",
                StartOutcome::Unknown(JobFailure::Mcp(McpError::Rejected { response, .. })),
            ) => assert!(response.raw().contains("FAKE-ONLY rejection")),
            (
                "result_duplicate",
                StartOutcome::Unknown(JobFailure::Mcp(McpError::InvalidResult {
                    response, ..
                })),
            ) => assert!(response.raw().contains(r#""content":[],"content":[]"#)),
            ("missing" | "envelope_duplicate", StartOutcome::Unknown(JobFailure::Invalid(_))) => {
                assert!(response.response.is_some())
            }
            ("tool", StartOutcome::Unknown(JobFailure::ToolFailure { .. })) => {
                assert!(response.response.is_some())
            }
            ("busy" | "future", StartOutcome::NotStarted(e)) => assert_eq!(e.code, mode),
            _ => panic!("{mode}: {:?}", response.outcome),
        }
        assert_eq!(response.request.input, input);
        assert_eq!(response.request.call.workspace, f.directory);
        assert_eq!(
            response.request.sent_script,
            f.path().to_str().unwrap().replace('\\', "/")
        );
        let expected = json!({"script":response.request.sent_script,"mode":"mock"});
        assert_eq!(
            serde_json::from_str::<Value>(response.request.call.arguments.as_str()).unwrap(),
            expected
        );
        let journal = f.finish();
        assert_eq!(calls(&journal).len(), 1);
        assert_eq!(calls(&journal)[0]["params"]["arguments"], expected);
        assert_eq!(count(&journal, "initialize"), 1);
        assert_eq!(count(&journal, "tools/list"), 1);
    }
}

#[test]
fn lost_get_and_cancel_responses_are_not_job_completion_or_retries() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-108/220/222; deterministic notification barrier, never sleep.
    for cancel in [false, true] {
        for mode in ["silence", "reject", "result_duplicate"] {
            let name = if cancel {
                "hilbench_cancel_job"
            } else {
                "hilbench_get_job"
            };
            let mut p = plan();
            if mode == "result_duplicate" {
                p["calls"][name] = r#"{"content":[],"content":[]}"#.into();
            } else {
                p[mode] = name.into();
            }
            let mut f = Fixture::start(p);
            f.prepare().unwrap();
            let id = JobId::from_saved(" opaque ".into());
            let pending = if cancel {
                let pending = f.session.cancel_job(id.clone()).unwrap();
                Box::pin(async move {
                    let r = pending.await;
                    match r.outcome {
                        CancelOutcome::Unknown(e) => e,
                        o => panic!("{o:?}"),
                    }
                }) as std::pin::Pin<Box<dyn Future<Output = JobFailure>>>
            } else {
                let pending = f.session.get_job(id).unwrap();
                Box::pin(async move {
                    let r = pending.await;
                    match r.outcome {
                        GetJobOutcome::Failed(e) => e,
                        o => panic!("{o:?}"),
                    }
                })
            };
            let mut pending = pending;
            if mode == "silence" {
                block_on(async {
                    while let Some(e) = f.events.next().await {
                        if matches!(e, McpEvent::Transport(Event::Message(ref m)) if m.raw().contains("fixture/request_seen"))
                        {
                            break;
                        }
                    }
                });
                let waker = futures::task::noop_waker();
                assert!(matches!(
                    pending.as_mut().poll(&mut Context::from_waker(&waker)),
                    Poll::Pending
                ));
                f.session.close_stdin();
            }
            let failure = block_on(drive(&mut f.events, pending)).0;
            assert!(matches!(
                (mode, failure),
                ("silence", JobFailure::Mcp(McpError::NoResponse(_)))
                    | ("reject", JobFailure::Mcp(McpError::Rejected { .. }))
                    | (
                        "result_duplicate",
                        JobFailure::Mcp(McpError::InvalidResult { .. })
                    )
            ));
            assert_eq!(calls(&f.finish()).len(), 1);
        }
    }
}

#[test]
fn saved_ids_reconnect_to_same_workspace_without_restart() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    // HC-097/168/220: A start -> close -> B query, no automatic reconnect.
    for id in ["한글", "  ", "a\"b\\c\n", ""] {
        let mut p = plan();
        p["calls"]["hilbench_start_run"] = carrier(
            &json!({"schema_version":1,"ok":true,"data":{"job_id":id,"status":"queued"}})
                .to_string(),
        )
        .into();
        let mut a = Fixture::start(p);
        a.prepare().unwrap();
        let start = a.session.start_mock(run(&a)).unwrap();
        let StartOutcome::Started(job) = block_on(drive(&mut a.events, start)).0.outcome else {
            panic!()
        };
        let saved = job.id.as_str().to_owned();
        assert_eq!(calls(&a.finish()).len(), 1);
        let mut b = Fixture::start_at(plan(), a.directory.clone());
        b.prepare().unwrap();
        let query = b.session.get_job(JobId::from_saved(saved)).unwrap();
        let GetJobOutcome::Snapshot(job) = block_on(drive(&mut b.events, query)).0.outcome else {
            panic!()
        };
        assert_eq!(job.id.as_str().as_bytes(), id.as_bytes());
        let journal = b.finish();
        assert_eq!(calls(&journal).len(), 1);
        assert_eq!(
            calls(&journal)[0]["params"],
            json!({"name":"hilbench_get_job","arguments":{"job_id":id}})
        );
    }
}
