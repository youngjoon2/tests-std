//! Early agreement of the two independent hand forms, before the record codec exists.

mod headers;

use crate::support::{keys, object, parse};
use hbs_record::fixtures::{TEXT_VARIANTS_C, line_variants_c};
use hbs_record::{EventBody, LineThrough, LineValue};
use hbs_schema::{Detail, Value as DataValue};
use serde_json::Value;

fn fields(value: &Value, expected: &[&str]) {
    assert_eq!(keys(object("hand line fields", value)), expected, "{value}");
}
fn array(value: &Value) -> &[Value] {
    match value.as_array() {
        Some(items) => items,
        None => panic!("not an array: {value}"),
    }
}
fn detail(json: &Value, expected: &Detail) {
    fields(
        json,
        if expected.text.is_some() {
            &["kind", "text"]
        } else {
            &["kind"]
        },
    );
    assert_eq!(json["kind"], expected.kind);
    assert_eq!(json["text"].as_str(), expected.text.as_deref());
}

#[test]
fn each_new_record_body_has_the_ordered_members_and_the_independent_typed_facts() {
    // Mutation: wrong state/time/source, omitted optional detail, or loss of report/raw member data.
    let written: Vec<_> = TEXT_VARIANTS_C
        .lines()
        .skip(1)
        .map(|line| parse("variant", line))
        .collect();
    let events = line_variants_c();
    assert_eq!(written.len(), events.len());
    for (json, event) in written.iter().zip(&events) {
        assert_eq!(json["n"], event.n);
        assert_eq!(json["source"], event.source.as_str());
        match &event.body {
            EventBody::Header(header) => headers::compare(json, header),
            EventBody::Arm(arm) => {
                let mut expected = vec!["k", "n", "state"];
                if arm.reason.is_some() {
                    expected.push("reason");
                }
                expected.extend(["at", "clock", "source"]);
                fields(json, &expected);
                assert_eq!(json["state"], arm.state.as_str());
                assert_eq!(json["at"], arm.at.0);
                assert_eq!(json["clock"], arm.clock.as_str());
                if let Some(reason) = &arm.reason {
                    detail(&json["reason"], reason);
                }
            }
            EventBody::Pause(pause) => {
                let mut expected = vec!["k", "n", "action", "at"];
                if pause.until.is_some() {
                    expected.push("until");
                }
                expected.extend(["clock", "source"]);
                fields(json, &expected);
                assert_eq!(json["action"], pause.action.as_str());
                assert_eq!(json["at"], pause.at.0);
                assert_eq!(json["clock"], pause.clock.as_str());
                assert_eq!(json["until"].as_u64(), pause.until.map(|v| v.0));
            }
            EventBody::Ladder(ladder) => {
                let mut expected = vec!["k", "n", "connection", "step", "at"];
                if ladder.deadline.is_some() {
                    expected.push("deadline");
                }
                expected.push("clock");
                if ladder.detail.is_some() {
                    expected.push("detail");
                }
                expected.push("source");
                fields(json, &expected);
                assert_eq!(json["connection"], ladder.connection);
                assert_eq!(json["step"], ladder.step.as_str());
                assert_eq!(json["at"], ladder.at.0);
                assert_eq!(json["clock"], ladder.clock.as_str());
                assert_eq!(json["deadline"].as_u64(), ladder.deadline.map(|v| v.0));
                if let Some(reason) = &ladder.detail {
                    detail(&json["detail"], reason);
                }
            }
            EventBody::Connection(connection) => {
                let mut expected = vec!["k", "n", "connection", "action", "at", "clock"];
                if connection.detail.is_some() {
                    expected.push("detail");
                }
                expected.push("source");
                fields(json, &expected);
                assert_eq!(json["connection"], connection.connection);
                assert_eq!(json["action"], connection.action.as_str());
                assert_eq!(json["at"], connection.at.0);
                assert_eq!(json["clock"], connection.clock.as_str());
                if let Some(reason) = &connection.detail {
                    detail(&json["detail"], reason);
                }
            }
            EventBody::ControlLost(control) => {
                let mut expected = vec!["k", "n", "reason"];
                if let Some(step) = &control.step {
                    expected.push("step");
                    assert_eq!(json["step"]["in"], step.input.as_str());
                    assert_eq!(json["step"]["line"], step.line);
                    let path = match event.n {
                        43 | 50 => vec!["file", "test:1"],
                        44 => vec!["file", "test:1", "setup"],
                        45 => vec!["file", "test:1", "teardown"],
                        46 | 51 => vec!["file", "setup"],
                        _ => panic!("unexpected hand control position"),
                    };
                    assert_eq!(json["step"]["path"], serde_json::json!(path));
                }
                if let Some(scope) = control.engine_release {
                    expected.push("engine_release");
                    assert_eq!(json["engine_release"], scope.as_str());
                }
                expected.extend(["at", "clock", "source"]);
                fields(json, &expected);
                assert_eq!(json["reason"], control.reason.as_str());
                assert_eq!(json["at"], control.at.0);
                assert_eq!(json["clock"], control.clock.as_str());
            }
            EventBody::Verdict(verdict) => {
                fields(
                    json,
                    &[
                        "k", "n", "step", "unrun", "mode", "samples", "verdict", "reason", "source",
                    ],
                );
                let unrun = verdict.unrun.as_ref().unwrap();
                fields(&json["unrun"], &["planned_step", "blocked_by"]);
                for (raw, position) in [
                    (&json["step"], &verdict.step),
                    (&json["unrun"]["planned_step"], &unrun.planned_step),
                    (&json["unrun"]["blocked_by"], &unrun.blocked_by),
                ] {
                    fields(raw, &["in", "line", "path"]);
                    assert_eq!(raw["in"], position.input.as_str());
                    assert_eq!(raw["line"], position.line);
                    assert_eq!(
                        raw["path"],
                        serde_json::json!(
                            position
                                .path
                                .iter()
                                .map(|part| part.as_text())
                                .collect::<Vec<_>>()
                        )
                    );
                }
                assert_eq!(json["samples"], 0);
                assert_eq!(json["verdict"], "not_evaluated");
                assert_eq!(json["reason"], "earlier_error");
            }
            EventBody::JournalFailure(failure) => {
                fields(
                    json,
                    &["k", "n", "device", "detail", "at", "clock", "source"],
                );
                assert_eq!(json["device"], failure.device);
                detail(&json["detail"], &failure.detail);
                assert_eq!(json["at"], failure.at.0);
                assert_eq!(json["clock"], failure.clock.as_str());
            }
            EventBody::NodeError(error) => {
                let mut expected = vec!["k", "n", "step", "phase", "cause"];
                if error.value.is_some() {
                    expected.push("value");
                }
                expected.push("source");
                fields(json, &expected);
                assert_eq!(json["phase"], error.phase.as_str());
                detail(&json["cause"], &error.cause);
                assert_eq!(json["step"]["in"], error.step.input.as_str());
                assert_eq!(json["step"]["line"], error.step.line);
                let path: Vec<_> = error.step.path.iter().map(|part| part.as_text()).collect();
                assert_eq!(json["step"]["path"], serde_json::json!(path));
                match &error.value {
                    None => assert!(json.get("value").is_none()),
                    Some(LineValue::Known(DataValue::Int(n))) => {
                        fields(&json["value"], &["value", "as"]);
                        assert_eq!(json["value"]["value"], n.to_string());
                        assert_eq!(json["value"]["as"], "int");
                    }
                    Some(LineValue::Known(DataValue::Text(text))) => {
                        fields(&json["value"], &["value", "as"]);
                        assert_eq!(json["value"]["value"], *text);
                        assert_eq!(json["value"]["as"], "text");
                    }
                    other => panic!("unexpected hand node value: {other:?}"),
                }
            }
            EventBody::Safe(safe) => {
                fields(
                    json,
                    &[
                        "k", "n", "role", "t", "clock", "outcome", "channels", "source",
                    ],
                );
                assert_eq!(json["role"], safe.role.as_str());
                assert_eq!(json["outcome"], safe.outcome.as_str());
                let t = safe.t.unwrap();
                assert_eq!(json["t"], serde_json::json!([t.start.0, t.end.0]));
                assert_eq!(json["clock"], safe.clock.unwrap().as_str());
                assert_eq!(array(&json["channels"]).len(), safe.channels.len());
                for (channel, typed) in array(&json["channels"]).iter().zip(&safe.channels) {
                    fields(channel, &["channel", "commanded", "reason"]);
                    assert_eq!(channel["channel"], typed.channel);
                    assert_eq!(channel["commanded"].as_bool(), typed.commanded);
                    detail(&channel["reason"], typed.reason.as_ref().unwrap());
                }
            }
            EventBody::EndState(end) => {
                fields(
                    json,
                    &["k", "n", "role", "channel", "state", "reason", "source"],
                );
                assert_eq!(json["role"], end.role.as_str());
                assert_eq!(json["channel"], end.channel);
                assert_eq!(json["state"], end.state.as_str());
                detail(&json["reason"], end.reason.as_ref().unwrap());
            }
            EventBody::Stream(stream) => {
                fields(
                    json,
                    &[
                        "k",
                        "n",
                        "stream",
                        "seq",
                        "at",
                        "clock",
                        "items",
                        "through_raw",
                        "unknown_fields",
                        "source",
                    ],
                );
                assert_eq!(json["stream"], stream.stream.as_text());
                assert_eq!(json["seq"], stream.seq);
                assert_eq!(json["at"], stream.at.0);
                assert_eq!(json["clock"], stream.clock.as_str());
                assert!(array(&json["items"]).is_empty() && stream.items.is_empty());
                let Some(LineThrough::Raw { ns, clock }) = &stream.through else {
                    panic!("raw watermark")
                };
                assert_eq!(json["through_raw"], serde_json::json!([ns.0, clock]));
                assert_eq!(
                    array(&json["unknown_fields"]).len(),
                    stream.unknown_fields.len()
                );
                for (unknown, typed) in array(&json["unknown_fields"])
                    .iter()
                    .zip(&stream.unknown_fields)
                {
                    fields(unknown, &["path", "raw"]);
                    assert_eq!(unknown["path"], typed.path);
                    assert_eq!(unknown["raw"], typed.raw);
                }
            }
            EventBody::Refused(refused) => {
                fields(json, &["k", "n", "stage", "diagnostics", "source"]);
                assert_eq!(json["stage"], refused.stage.as_str());
                assert_eq!(array(&json["diagnostics"]).len(), refused.diagnostics.len());
                for (diagnostic, typed) in
                    array(&json["diagnostics"]).iter().zip(&refused.diagnostics)
                {
                    assert_eq!(diagnostic["in"], typed.input.as_str());
                    assert_eq!(diagnostic["kind"], typed.kind);
                    assert_eq!(diagnostic["line"], typed.position.line);
                    assert_eq!(diagnostic["column"], typed.position.column);
                    assert_eq!(
                        diagnostic["range"],
                        serde_json::json!([typed.range.start, typed.range.end])
                    );
                }
            }
            EventBody::Fault(fault) => {
                fields(json, &["k", "n", "kind", "detail", "at", "clock", "source"]);
                assert_eq!(json["kind"], fault.kind.as_str());
                detail(&json["detail"], fault.detail.as_ref().unwrap());
                assert_eq!(json["at"].as_u64(), fault.at.map(|v| v.0));
                assert_eq!(json["clock"].as_str(), fault.clock.map(|v| v.as_str()));
            }
            other => panic!("unexpected variant body: {other:?}"),
        }
    }
}

#[test]
fn all_stage_three_spellings_have_a_hand_row_and_unknown_data_is_not_normalized() {
    // Mutation: removing a revocation/phase, inventing a higher verification level, or normalizing raw JSON.
    let values: Vec<_> = TEXT_VARIANTS_C
        .lines()
        .skip(1)
        .map(|line| parse("variant", line))
        .collect();
    let select = |kind: &str, field: &str| -> Vec<String> {
        values
            .iter()
            .filter(|v| v["k"] == kind)
            .map(|v| v[field].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        select("arm", "state"),
        [
            "armed", "armed", "refused", "disarmed", "disarmed", "disarmed", "disarmed",
            "disarmed", "disarmed", "disarmed", "kept"
        ]
    );
    assert_eq!(
        values[6..13]
            .iter()
            .map(|v| v["reason"]["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "fingerprint_changed",
            "safety_requested",
            "connection_lost",
            "adapter_restarted",
            "idle_expired",
            "pause_expired",
            "suspended"
        ]
    );
    assert_eq!(select("pause", "action"), ["paused", "resumed", "kept"]);
    assert_eq!(
        select("ladder", "step"),
        [
            "cancel",
            "wait_t1",
            "end_adapter",
            "restart_safe_only",
            "safe",
            "wait_t2",
            "unknown"
        ]
    );
    assert_eq!(
        select("connection", "action"),
        ["unresponsive", "lost", "restarted", "restart_failed"]
    );
    assert_eq!(
        select("control_lost", "reason"),
        [
            "eof",
            "heartbeat_expired",
            "output_failed",
            "eof",
            "heartbeat_expired",
            "output_failed",
            "eof",
            "eof",
            "eof"
        ]
    );
    assert_eq!(
        select("node_error", "phase"),
        ["wait", "repeat", "for_each", "teardown"]
    );
    assert_eq!(values[40]["detail"]["kind"], "received_message_lost");
    assert_eq!(values[41]["detail"]["kind"], "empty_subscription");
    assert!(values[41]["detail"].get("text").is_none());
    assert_eq!(
        values[37]["unknown_fields"][0]["raw"],
        "{\"z\": 1, \"a\":2}"
    );
    assert_eq!(values[37]["unknown_fields"][1]["raw"], "[ 3, 4 ]");
    assert_eq!(
        values[37]["unknown_fields"][0]["path"],
        values[37]["unknown_fields"][1]["path"]
    );
    assert_eq!(
        values[0]["roles"][0]["verification"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["level"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["declared", "self_simulated", "declared"]
    );
}

#[test]
fn reissued_headers_match_the_typed_inputs_without_running_a_fold_or_codec() {
    // Mutation: using the old type-set digest or old supply type for the reissued limit header.
    use hbs_record::fixtures::{
        TEXT_RUN_S3_DEMO_FAN_LIMIT, TEXT_RUN_S3_LIMIT_STATIC, events_s3_demo_fan_limit,
        events_s3_limit_static,
    };
    for (text, events) in [
        (TEXT_RUN_S3_LIMIT_STATIC, events_s3_limit_static()),
        (TEXT_RUN_S3_DEMO_FAN_LIMIT, events_s3_demo_fan_limit()),
    ] {
        let value = parse("reissued header", text.lines().next().unwrap());
        let EventBody::Header(header) = &events[0].body else {
            panic!("header")
        };
        headers::compare(&value, header);
    }
}
