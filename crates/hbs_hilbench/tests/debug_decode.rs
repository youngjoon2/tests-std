//! Hand-authored HC-231..235/P1 expectations; proposal, integration unverified.
#![allow(clippy::unwrap_used)]
use hbs_hilbench::*;
use hbs_rpc::{Exit, Message, Output, mcp::ToolList};
use serde_json::{Value, json, value::RawValue};

const CAP: &str =
    r#"{"schema":1,"pause_points":["slot_start"],"modes":["mock"],"max_pause_ms":600000}"#;
fn caps(value: Option<&str>) -> Capabilities {
    let features = value
        .map(|v| format!(r#""debug_control":{v}"#))
        .unwrap_or_default();
    let Reply::Capabilities(c) = Query::Capabilities
        .decode(&Output {
            stdout: format!(r#"{{"schema":"FAKE","features":{{{features}}}}}"#).into_bytes(),
            stderr: vec![],
            exit: Exit { code: Some(0) },
        })
        .unwrap()
    else {
        panic!()
    };
    c
}
fn list() -> ToolList {
    let root: std::collections::BTreeMap<String, Box<RawValue>> =
        serde_json::from_str(include_str!("../fixtures/debug-tools.json")).unwrap();
    ToolList {
        tools: serde_json::from_str(root["tools"].get()).unwrap(),
        pages: vec![],
    }
}
fn message(envelope: &str, error: bool) -> Message {
    Message::parse(json!({"jsonrpc":"2.0","id":1,"result":{"isError":error,"content":[{"type":"text","text":envelope}]}}).to_string().as_bytes()).unwrap()
}
fn data(data: &str) -> Message {
    message(
        &format!(r#"{{"schema_version":1,"ok":true,"data":{data}}}"#),
        false,
    )
}
fn id() -> JobId {
    JobId::from_saved("placeholder-job-id".into())
}
fn shape_debug(raw: &str) {
    let m = data(&format!(
        r#"{{"job_id":"placeholder-job-id","status":"running","debug":{raw}}}"#
    ));
    assert!(
        GetJobOutcome::decode(&m, &id())
            .contracts()
            .iter()
            .any(|c| c.id == "HC-234")
    );
    assert!(
        StartOutcome::decode(&m)
            .contracts()
            .iter()
            .any(|c| c.id == "HC-234")
    );
    assert!(
        matches!(
            GetJobOutcome::decode(&m, &id()),
            GetJobOutcome::Failed(JobFailure::Invalid(_))
        ),
        "{raw}"
    );
    assert!(
        matches!(
            StartOutcome::decode(&m),
            StartOutcome::Unknown(JobFailure::Invalid(_))
        ),
        "{raw}"
    );
    assert!(
        matches!(
            DebugControlOutcome::decode(&m, &id()),
            DebugControlOutcome::Unknown(JobFailure::Invalid(_))
        ),
        "{raw}"
    );
}

#[test]
fn capability_failures_are_distinct_and_preserve_raw() {
    let c = caps(Some(CAP));
    let a = DebugAvailability::assess(&c, &list());
    assert!(a.result.is_ok());
    assert_eq!(a.raw.unwrap().as_str(), CAP);
    assert!(matches!(
        DebugAvailability::assess(&caps(None), &list()).result,
        Err(DebugUnavailableReason::CapabilityAbsent)
    ));
    assert!(matches!(
        DebugAvailability::assess(
            &caps(Some(&CAP.replace("\"schema\":1", "\"schema\":2"))),
            &list()
        )
        .result,
        Err(DebugUnavailableReason::UnknownSchema(_))
    ));
    assert!(matches!(
        DebugAvailability::assess(&caps(Some(&CAP.replace("slot_start", "future"))), &list())
            .result,
        Err(DebugUnavailableReason::SlotStartAbsent)
    ));
    assert!(matches!(
        DebugAvailability::assess(&caps(Some(&CAP.replace("mock", "hardware"))), &list()).result,
        Err(DebugUnavailableReason::MockAbsent)
    ));
    for raw in [
        "null",
        "[]",
        r#"{"schema":1}"#,
        r#"{"schema":1,"schema":1,"pause_points":[],"modes":[]}"#,
        r#"{"schema":1.0,"pause_points":["slot_start"],"modes":["mock"]}"#,
        r#"{"schema":1,"pause_points":["slot_start",null],"modes":["mock"]}"#,
        r#"{"schema":1,"pause_points":["slot_start"],"modes":["mock"],"max_pause_ms":-1}"#,
    ] {
        let a = DebugAvailability::assess(&caps(Some(raw)), &list());
        assert!(
            matches!(a.result, Err(DebugUnavailableReason::Shape(_))),
            "{raw}"
        );
        assert_eq!(a.raw.unwrap().as_str(), raw);
    }
}

#[test]
fn every_tool_must_be_unique_and_declares_sent_arguments() {
    for index in 0..6 {
        let mut tools = list();
        tools.tools.remove(index);
        assert!(
            matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {reason,..}) if matches!(*reason,UnavailableReason::ToolAbsent))
        );
        let mut tools = list();
        tools.tools.push(tools.tools[index].clone());
        assert!(
            matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {reason,..}) if matches!(*reason,UnavailableReason::AmbiguousTool))
        );
    }
    let mut tools = list();
    let mut start: Value = serde_json::from_str(tools.tools[0].get()).unwrap();
    start["inputSchema"]["properties"]
        .as_object_mut()
        .unwrap()
        .remove("debug");
    tools.tools[0] = RawValue::from_string(start.to_string()).unwrap();
    assert!(
        matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {feature:DebugFeature::Start,reason}) if matches!(&*reason,UnavailableReason::ArgumentAbsent(k) if k == "debug"))
    );
    let mut tools = list();
    tools.tools[3] = RawValue::from_string(
        r#"{"name":"hilbench_debug_pause","inputSchema":{"properties":{"job_id":{},"job_id":{}}}}"#
            .into(),
    )
    .unwrap();
    assert!(
        matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {reason,..}) if matches!(*reason,UnavailableReason::Shape(_)))
    );
    let mut tools = list();
    tools.tools[3] = RawValue::from_string(r#"{"name":"hilbench_debug_pause","inputSchema":{"properties":{"job_id":{}} ,"required":["future"]}}"#.into()).unwrap();
    assert!(
        matches!(DebugAvailability::assess(&caps(Some(CAP)),&tools).result,Err(DebugUnavailableReason::Tool {reason,..}) if matches!(*reason,UnavailableReason::UnsupportedRequired(_)))
    );
}

#[test]
fn debug_start_control_and_get_share_strict_snapshot_reading() {
    let m = message(include_str!("../fixtures/debug-paused.json"), false);
    assert!(
        GetJobOutcome::decode(&m, &id())
            .contracts()
            .iter()
            .any(|c| c.id == "HC-234")
    );
    assert!(
        StartOutcome::decode(&m)
            .contracts()
            .iter()
            .any(|c| c.id == "HC-232")
    );
    let ordinary = data(r#"{"job_id":"placeholder-job-id","status":"running"}"#);
    assert_eq!(
        GetJobOutcome::decode(&ordinary, &id()).contracts(),
        Feature::Get.contracts()
    );
    assert_eq!(
        StartOutcome::decode(&ordinary).contracts(),
        Feature::Start.contracts()
    );
    let StartOutcome::Started(start) = StartOutcome::decode(&m) else {
        panic!()
    };
    let GetJobOutcome::Snapshot(job) = GetJobOutcome::decode(&m, &id()) else {
        panic!()
    };
    let DebugControlOutcome::Accepted(control) = DebugControlOutcome::decode(&m, &id()) else {
        panic!()
    };
    assert_eq!(start.debug().unwrap().as_ref(), job.debug.as_deref());
    assert_eq!(job.debug.as_deref(), Some(&control.debug));
    let d = control.debug;
    assert_eq!(d.state, Some(DebugState::Paused));
    assert_eq!(d.reason, Some(DebugReason::Entry));
    assert_eq!(d.pause_seq.as_str(), "1");
    assert_eq!(d.paused_ms.unwrap().as_str(), "4200");
    assert_eq!(d.max_pause_ms.unwrap().as_str(), "600000");
    assert_eq!(
        d.breakpoints
            .unwrap()
            .iter()
            .map(|b| b.verified)
            .collect::<Vec<_>>(),
        [true, false]
    );
    assert!(job.status.is_active());
    for raw in [
        "null",
        "[]",
        r#"{"pause_seq":1}"#,
        r#"{"state":"paused"}"#,
        r#"{"state":"paused","pause_seq":-1}"#,
        r#"{"state":"paused","pause_seq":1e0}"#,
        r#"{"state":"paused","pause_seq":1,"paused_ms":null}"#,
        r#"{"state":"paused","pause_seq":1,"next_slot":{"tc":1}}"#,
        r#"{"state":"paused","pause_seq":1,"breakpoints":[{"tc":1,"sequence":1}]}"#,
        r#"{"state":"paused","pause_seq":1,"future":1,"future":2}"#,
        r#"{"state":"paused","pause_seq":1,"next_slot":{"tc":1,"sequence":2,"\u0074c":2}}"#,
    ] {
        shape_debug(raw);
    }
}

#[test]
fn terminal_and_unknown_debug_values_never_invent_a_state_or_reason() {
    let GetJobOutcome::Snapshot(job) = GetJobOutcome::decode(
        &data(
            r#"{"status":"error","debug":{"pause_seq":3,"paused_ms":600001},"placeholder-reason":{"x":1,"x":2}}"#,
        ),
        &id(),
    ) else {
        panic!()
    };
    assert!(job.status.is_terminal());
    let d = job.debug.unwrap();
    assert_eq!(d.state, None);
    assert_eq!(d.reason, None);
    assert_eq!(d.pending_stop, None);
    assert!(
        job.data
            .as_str()
            .contains(r#""placeholder-reason":{"x":1,"x":2}"#)
    );
    let m = data(
        r#"{"status":"running","debug":{"schema":-7,"state":"future-state","pause_seq":184467440737095516160,"reason":"future-reason","pending_stop":"future-stop","next_slot":{"tc":-2,"sequence":0}}}"#,
    );
    let GetJobOutcome::Snapshot(job) = GetJobOutcome::decode(&m, &id()) else {
        panic!()
    };
    let d = job.debug.unwrap();
    assert_eq!(d.state, Some(DebugState::Other("future-state".into())));
    assert_eq!(d.reason, Some(DebugReason::Other("future-reason".into())));
    assert_eq!(d.pending_stop, Some(DebugStop::Other("future-stop".into())));
    assert_eq!(d.pause_seq.as_str(), "184467440737095516160");
    assert_eq!(d.next_slot.unwrap().tc, "-2");
}

#[test]
fn control_rejection_and_uncertainty_keep_their_evidence() {
    for (code, kind) in [
        ("stale_pause", DebugRejectionKind::StalePause),
        ("not_paused", DebugRejectionKind::NotPaused),
        ("debug_not_enabled", DebugRejectionKind::NotEnabled),
        (
            "debug_unsupported_mode",
            DebugRejectionKind::UnsupportedMode,
        ),
        ("Future Code", DebugRejectionKind::Other),
    ] {
        for error in [false, true] {
            let m = message(
                &format!(
                    r#"{{"schema_version":1,"ok":false,"error":{{"code":"{code}","message":" raw reason "}}}}"#
                ),
                error,
            );
            let DebugControlOutcome::Rejected(r) = DebugControlOutcome::decode(&m, &id()) else {
                panic!()
            };
            assert_eq!(r.kind, kind);
            assert_eq!(r.code, code);
            assert_eq!(r.message, " raw reason ");
        }
    }
    assert!(matches!(
        DebugControlOutcome::decode(
            &message(include_str!("../fixtures/debug-paused.json"), true),
            &id()
        ),
        DebugControlOutcome::Unknown(JobFailure::ToolFailure { .. })
    ));
    for raw in [
        r#"{"status":"running"}"#,
        r#"{"job_id":"other","status":"running","debug":{"state":"paused","pause_seq":1}}"#,
    ] {
        assert!(matches!(
            DebugControlOutcome::decode(&data(raw), &id()),
            DebugControlOutcome::Unknown(JobFailure::Invalid(_))
        ));
    }
    let rejected = message(
        r#"{"schema_version":1,"ok":false,"error":{"code":"busy","message":"placeholder"}}"#,
        false,
    );
    assert!(matches!(
        StartOutcome::decode(&rejected),
        StartOutcome::NotStarted(_)
    ));
}

#[test]
fn event_pages_preserve_kind_fields_source_and_large_integers() {
    let m = data(
        r#"{"events":[{"seq":1,"t_ms":12030,"kind":"command_started","tc":1,"command":"Fake","source_line":{"x":1, "x":2}},{"seq":2,"t_ms":12031,"kind":"future-kind","resource":{"future":null}}],"last_seq":2,"more":true}"#,
    );
    let DebugEventsOutcome::Events(page) = DebugEventsOutcome::decode(&m, &DebugNumber::new(0))
    else {
        panic!()
    };
    assert_eq!(page.events.len(), 2);
    assert_eq!(page.last_seq.as_str(), "2");
    assert!(page.more);
    assert_eq!(page.events[0].kind, DebugEventKind::CommandStarted);
    assert_eq!(
        page.events[0].source_line.as_ref().unwrap().as_str(),
        r#"{"x":1, "x":2}"#
    );
    assert_eq!(
        page.events[1].kind,
        DebugEventKind::Other("future-kind".into())
    );
    assert_eq!(
        page.events[1].fields["resource"].as_str(),
        r#"{"future":null}"#
    );
    let m = data(
        r#"{"events":[{"seq":184467440737095516160,"t_ms":184467440737095516161,"kind":"paused"}],"last_seq":184467440737095516160,"more":false}"#,
    );
    assert!(matches!(
        DebugEventsOutcome::decode(
            &m,
            &DebugNumber::from_token("184467440737095516159").unwrap()
        ),
        DebugEventsOutcome::Events(_)
    ));
}

#[test]
fn event_slot_preserves_zero_and_large_integer_tokens() {
    for (raw, tc, sequence) in [
        (
            r#"{"schema_version":1,"ok":true,"data":{"events":[{"seq":1,"t_ms":0,"kind":"slot_started","tc":0,"sequence":12}],"last_seq":1,"more":false}}"#,
            "0",
            "12",
        ),
        (
            include_str!("../fixtures/debug-event-slot.json"),
            "184467440737095516160",
            "184467440737095516161",
        ),
    ] {
        let DebugEventsOutcome::Events(page) =
            DebugEventsOutcome::decode(&message(raw, false), &DebugNumber::new(0))
        else {
            panic!("{raw}")
        };
        let event = &page.events[0];
        let original = event.clone();
        let slot = event.slot().unwrap();
        assert_eq!(slot.tc.as_str(), tc);
        assert_eq!(slot.sequence.as_str(), sequence);
        assert_eq!(event, &original);
    }
}

#[test]
fn event_slot_absence_identifies_the_missing_component_before_value_validation() {
    for (raw, reason) in [
        (
            r#"{"events":[{"seq":1,"t_ms":0,"kind":"slot_started"}],"last_seq":1,"more":false}"#,
            DebugEventSlotUnavailable::BothAbsent,
        ),
        (
            r#"{"events":[{"seq":1,"t_ms":0,"kind":"slot_started","tc":1}],"last_seq":1,"more":false}"#,
            DebugEventSlotUnavailable::Missing(DebugSlotComponent::Sequence),
        ),
        (
            r#"{"events":[{"seq":1,"t_ms":0,"kind":"slot_started","sequence":1}],"last_seq":1,"more":false}"#,
            DebugEventSlotUnavailable::Missing(DebugSlotComponent::Tc),
        ),
        (
            r#"{"events":[{"seq":1,"t_ms":0,"kind":"slot_started","tc":"1"}],"last_seq":1,"more":false}"#,
            DebugEventSlotUnavailable::Missing(DebugSlotComponent::Sequence),
        ),
    ] {
        let DebugEventsOutcome::Events(page) =
            DebugEventsOutcome::decode(&data(raw), &DebugNumber::new(0))
        else {
            panic!("{raw}")
        };
        assert_eq!(page.events[0].slot(), Err(reason));
    }
}

#[test]
fn event_slot_invalid_numbers_keep_component_and_exact_raw_value() {
    for (fields, component, token) in [
        (
            r#""tc":"\u0031","sequence":1"#,
            DebugSlotComponent::Tc,
            r#""\u0031""#,
        ),
        (
            r#""tc":1,"sequence":"1""#,
            DebugSlotComponent::Sequence,
            r#""1""#,
        ),
        (r#""tc":-1,"sequence":1"#, DebugSlotComponent::Tc, "-1"),
        (
            r#""tc":1,"sequence":-1"#,
            DebugSlotComponent::Sequence,
            "-1",
        ),
        (r#""tc":1.50,"sequence":1"#, DebugSlotComponent::Tc, "1.50"),
        (
            r#""tc":1,"sequence":1.50"#,
            DebugSlotComponent::Sequence,
            "1.50",
        ),
        (r#""tc":1e0,"sequence":1"#, DebugSlotComponent::Tc, "1e0"),
        (
            r#""tc":1,"sequence":-0"#,
            DebugSlotComponent::Sequence,
            "-0",
        ),
        (
            r#""tc":1,"sequence":true"#,
            DebugSlotComponent::Sequence,
            "true",
        ),
        (r#""tc":[],"sequence":1"#, DebugSlotComponent::Tc, "[]"),
        (
            r#""tc":1,"sequence":{"x":1, "x":2}"#,
            DebugSlotComponent::Sequence,
            r#"{"x":1, "x":2}"#,
        ),
        (r#""tc":-1,"sequence":-2"#, DebugSlotComponent::Tc, "-1"),
    ] {
        // Handwritten wire values: only the envelope is shared across cases.
        let raw = format!(
            r#"{{"events":[{{"seq":1,"t_ms":0,"kind":"slot_started",{fields},"source_line":{{"raw":true}}}}],"last_seq":1,"more":false}}"#
        );
        let DebugEventsOutcome::Events(page) =
            DebugEventsOutcome::decode(&data(&raw), &DebugNumber::new(0))
        else {
            panic!("{raw}")
        };
        let event = &page.events[0];
        let original = event.clone();
        let Err(DebugEventSlotUnavailable::InvalidNumber {
            component: actual,
            raw,
        }) = event.slot()
        else {
            panic!("{fields}")
        };
        assert_eq!(actual, component);
        assert_eq!(raw.as_str(), token);
        let key = match component {
            DebugSlotComponent::Tc => "tc",
            DebugSlotComponent::Sequence => "sequence",
        };
        assert_eq!(event.fields[key].as_str(), token);
        assert_eq!(event, &original);
        assert!(event.raw.as_str().contains(fields));
        assert_eq!(
            event.source_line.as_ref().unwrap().as_str(),
            r#"{"raw":true}"#
        );
    }
}

#[test]
fn event_gaps_duplicates_reversals_and_malformed_fields_fail_whole_page() {
    for events in [
        r#"[{"seq":2,"t_ms":0,"kind":"paused"}]"#,
        r#"[{"seq":1,"t_ms":0,"kind":"paused"},{"seq":3,"t_ms":0,"kind":"paused"}]"#,
        r#"[{"seq":1,"t_ms":0,"kind":"paused"},{"seq":1,"t_ms":0,"kind":"paused"}]"#,
        r#"[{"t_ms":0,"kind":"paused"}]"#,
        r#"[{"seq":0,"t_ms":0,"kind":"paused"}]"#,
        r#"[{"seq":1,"t_ms":null,"kind":"paused"}]"#,
        r#"[{"seq":1,"t_ms":0,"kind":7}]"#,
        r#"[{"seq":1,"t_ms":0,"kind":"paused","tc":null,"sequence":1}]"#,
        r#"[{"seq":1,"t_ms":0,"kind":"paused","future":1,"future":2}]"#,
    ] {
        let m = data(&format!(
            r#"{{"events":{events},"last_seq":3,"more":false}}"#
        ));
        assert!(
            matches!(
                DebugEventsOutcome::decode(&m, &DebugNumber::new(0)),
                DebugEventsOutcome::Failed(JobFailure::Invalid(_))
            ),
            "{events}"
        );
    }
    for raw in [
        r#"{"events":[],"last_seq":0}"#,
        r#"{"events":null,"last_seq":0,"more":false}"#,
        r#"{"events":[],"last_seq":0,"more":null}"#,
    ] {
        assert!(matches!(
            DebugEventsOutcome::decode(&data(raw), &DebugNumber::new(0)),
            DebugEventsOutcome::Failed(_)
        ));
    }
    let refusal = message(
        r#"{"schema_version":1,"ok":false,"error":{"code":"unknown_job","message":" raw "}}"#,
        false,
    );
    assert!(
        matches!(DebugEventsOutcome::decode(&refusal,&DebugNumber::new(0)),DebugEventsOutcome::Rejected(r) if r.message == " raw ")
    );
    let failure = message(
        r#"{"schema_version":1,"ok":false,"error":{"code":"unknown_job","message":" raw "}}"#,
        true,
    );
    assert!(matches!(
        DebugEventsOutcome::decode(&failure, &DebugNumber::new(0)),
        DebugEventsOutcome::Failed(JobFailure::ToolFailure { .. })
    ));
}
