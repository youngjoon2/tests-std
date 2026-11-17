//! Independent P1 peer plans exercise enqueue, schema validation and ping.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::inspect_tests::{
    self, Fixture,
    bounded::{self, block_on},
    drive, drive_ping,
};
use futures::StreamExt;
use hbs_rpc::{Event, mcp::McpEvent};
use serde_json::{Value, json};

fn caps() -> Capabilities {
    let Reply::Capabilities(c) = Query::Capabilities.decode(&hbs_rpc::Output {
        stdout:br#"{"schema":1,"features":{"debug_control":{"schema":1,"pause_points":["slot_start"],"modes":["mock"]}}}"#.to_vec(),
        stderr:vec![],exit:hbs_rpc::Exit {code:Some(0)},
    }).unwrap() else {panic!()};
    c
}
fn plan() -> Value {
    let mut p = inspect_tests::plan();
    // The readable fixture has line breaks; MCP frames must be single lines.
    p["list"] = serde_json::from_str::<Value>(include_str!("../fixtures/debug-tools.json"))
        .unwrap()
        .to_string()
        .into();
    p["call"] =
        json!({"content":[{"type":"text","text":include_str!("../fixtures/debug-paused.json")}]})
            .to_string()
            .into();
    p
}
fn input(f: &Fixture) -> MockRun {
    MockRun {
        script: f.path(),
        bench_config: None,
        elf_path: None,
        report: None,
    }
}
fn options() -> DebugOptions {
    DebugOptions {
        pause_on_entry: false,
        breakpoints: vec![
            DebugBreakpoint {
                tc: DebugNumber::new(0),
                sequence: DebugNumber::new(2),
            },
            DebugBreakpoint {
                tc: DebugNumber::new(0),
                sequence: DebugNumber::new(2),
            },
        ],
    }
}
fn id() -> JobId {
    JobId::from_saved("placeholder-job-id".into())
}
fn calls(journal: &[Value]) -> Vec<&Value> {
    journal
        .iter()
        .filter(|v| v["method"] == "tools/call")
        .collect()
}

#[test]
fn debug_start_enqueues_once_with_exact_options_and_drives_server_ping() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    let mut p = plan();
    p["ping"] = true.into();
    let mut f = Fixture::start(p);
    f.prepare().unwrap();
    let pending = f
        .session
        .start_debug_mock(&caps(), input(&f), options())
        .unwrap();
    let (response, events) = block_on(drive_ping(&mut f.events, pending));
    assert!(matches!(response.outcome, StartOutcome::Started(_)));
    assert!(!events.is_empty());
    assert!(response.contracts.iter().any(|c| c.id == "HC-232"));
    let journal = f.finish();
    let calls = calls(&journal);
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0]["params"]["arguments"]["debug"],
        json!({"pause_on_entry":false,"breakpoints":[{"tc":0,"sequence":2},{"tc":0,"sequence":2}]})
    );
    assert_eq!(calls[0]["params"]["arguments"]["mode"], "mock");
}

#[test]
fn rejected_debug_inputs_never_send_and_event_options_are_not_implicit() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    let mut p = plan();
    p["call"]=json!({"content":[{"type":"text","text":r#"{"schema_version":1,"ok":true,"data":{"events":[],"last_seq":0,"more":false}}"#}]}).to_string().into();
    let mut f = Fixture::start(p);
    f.prepare().unwrap();
    let mut wrong = input(&f);
    wrong.script = "relative.csv".into();
    assert!(
        f.session
            .start_debug_mock(&caps(), wrong, options())
            .is_err()
    );
    let req = DebugEventsRequest {
        after_seq: DebugNumber::new(0),
        limit: Some(DebugNumber::new(0)),
        wait_ms: None,
    };
    assert!(f.session.debug_events(&caps(), id(), req).is_err());
    let req = DebugEventsRequest {
        after_seq: DebugNumber::new(0),
        limit: None,
        wait_ms: None,
    };
    let response = block_on(drive(
        &mut f.events,
        f.session.debug_events(&caps(), id(), req).unwrap(),
    ))
    .0;
    assert!(matches!(response.outcome, DebugEventsOutcome::Events(_)));
    let journal = f.finish();
    let sent = calls(&journal);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0]["params"]["arguments"],
        json!({"job_id":"placeholder-job-id","after_seq":0})
    );

    for (key, value) in [("limit", 1), ("wait_ms", 0)] {
        let mut p = plan();
        let mut list: Value = serde_json::from_str(p["list"].as_str().unwrap()).unwrap();
        list["tools"][5]["inputSchema"]["properties"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        p["list"] = list.to_string().into();
        let mut f = Fixture::start(p);
        f.prepare().unwrap();
        assert!(f.session.debug_availability(&caps()).result.is_ok());
        let req = DebugEventsRequest {
            after_seq: DebugNumber::new(0),
            limit: (key == "limit").then(|| DebugNumber::new(value)),
            wait_ms: (key == "wait_ms").then(|| DebugNumber::new(value)),
        };
        let err = match f.session.debug_events(&caps(), id(), req) {
            Err(e) => e,
            Ok(_) => panic!(),
        };
        assert!(
            matches!(*err.reason,DebugUnavailableReason::Request(reason) if matches!(&*reason,UnavailableReason::ArgumentAbsent(k) if k==key))
        );
        assert!(calls(&f.finish()).is_empty());
    }
}

#[test]
fn abandoned_controls_do_not_retry_and_transport_errors_remain_unknown() {
    if bounded::supervise("inspect-tests") {
        return;
    }
    for control in [
        DebugControl::Continue {
            pause_seq: DebugNumber::new(1),
        },
        DebugControl::Step {
            pause_seq: DebugNumber::new(1),
            unit: DebugStep::Tc,
        },
        DebugControl::Pause,
        DebugControl::SetBreakpoints(vec![]),
    ] {
        let mut p = plan();
        p["silence"] = "call".into();
        let mut f = Fixture::start(p);
        f.prepare().unwrap();
        drop(f.session.debug_control(&caps(), id(), control).unwrap());
        block_on(async {
            while let Some(e) = f.events.next().await {
                if matches!(e,McpEvent::Transport(Event::Message(ref m)) if m.raw().contains("fixture/request_seen"))
                {
                    return;
                }
            }
            panic!("request not observed");
        });
        assert_eq!(calls(&f.finish()).len(), 1);
    }
    let mut p = plan();
    p["reject"] = "call".into();
    let mut f = Fixture::start(p);
    f.prepare().unwrap();
    let response = block_on(drive(
        &mut f.events,
        f.session
            .debug_control(&caps(), id(), DebugControl::Pause)
            .unwrap(),
    ))
    .0;
    assert!(matches!(
        response.outcome,
        DebugControlOutcome::Unknown(JobFailure::Mcp(_))
    ));
    assert_eq!(calls(&f.finish()).len(), 1);
}
