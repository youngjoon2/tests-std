//! Independent reading of the ordered body tables in wire 24 and 25.

use serde_json::Value;

use crate::support::{keys, object};

pub fn fields(value: &Value, expected: &[&str]) {
    assert_eq!(keys(object("ordered fields", value)), expected, "{value}");
}

fn optional(value: &Value, required: &[&str], rest: &[&str]) {
    let mut expected = required.to_vec();
    expected.extend(
        rest.iter()
            .copied()
            .filter(|name| value.get(*name).is_some()),
    );
    fields(value, &expected);
}

fn peer(value: &Value) {
    fields(value, &["name", "version"]);
}

pub fn envelope(value: &Value) {
    if value.get("method").is_some() {
        if value.get("id").is_some() {
            fields(value, &["id", "jsonrpc", "method", "params"]);
        } else {
            fields(value, &["jsonrpc", "method", "params"]);
        }
    } else if value.get("error").is_some() {
        fields(value, &["error", "id", "jsonrpc"]);
    } else {
        fields(value, &["id", "jsonrpc", "result"]);
    }
    assert_eq!(value["jsonrpc"], "2.0");
}

pub fn control(value: &Value) {
    envelope(value);
    let p = &value["params"];
    if let Some(method) = value["method"].as_str() {
        match method {
            "engine.initialize" => {
                optional(p, &["protocol", "client"], &["example_extra"]);
                peer(&p["client"]);
            }
            "run.start" => {
                fields(
                    p,
                    &[
                        "tests",
                        "profile_chain",
                        "input_sha256",
                        "target",
                        "selection",
                        "output_parent",
                    ],
                );
                for list in ["tests", "profile_chain"] {
                    let Some(items) = p[list].as_array() else {
                        panic!("input list")
                    };
                    assert!(!items.is_empty());
                    for input in items {
                        fields(input, &["path", "sha256"]);
                    }
                }
                fields(&p["selection"], &["tests", "tags"]);
            }
            "run.stop" | "run.credit" => fields(p, &["run"]),
            "engine.heartbeat" | "engine.shutdown" => fields(p, &[]),
            "run.progress" => {
                fields(p, &["target", "run", "frames"]);
                let Some(frames) = p["frames"].as_array() else {
                    panic!("frames")
                };
                for frame in frames {
                    fields(frame, &["kind", "title", "step", "iteration"]);
                    fields(&frame["step"], &["in", "line", "path"]);
                    assert!(frame["step"]["line"].as_u64().is_some_and(|n| n > 0));
                    let Some(iterations) = frame["iteration"].as_array() else {
                        panic!("iterations")
                    };
                    assert!(iterations.iter().all(|v| {
                        v.as_u64()
                            .is_some_and(|n| n > 0 && n <= u64::from(u32::MAX))
                    }));
                }
            }
            "run.finished" => fields(p, &["target", "run", "exit_code", "complete", "directory"]),
            other => panic!("undeclared control method: {other}"),
        }
    } else if let Some(error) = value.get("error") {
        fields(error, &["code", "message", "data"]);
        optional(&error["data"], &["kind"], &["detail"]);
    } else {
        let r = &value["result"];
        match r["status"].as_str() {
            Some("started") => fields(r, &["status", "target", "run", "directory", "started_utc"]),
            Some("not_started") => {
                fields(r, &["status", "target", "kind", "data", "message"]);
                let d = &r["data"];
                match r["kind"].as_str() {
                    Some("digest_mismatch") => {
                        if d.get("path").is_some() {
                            fields(d, &["path", "expected", "actual"]);
                        } else {
                            fields(d, &["expected", "actual"]);
                        }
                    }
                    Some("usage") => fields(d, &["detail"]),
                    Some("load") => fields(d, &["path", "detail"]),
                    Some("busy") => fields(d, &["run"]),
                    Some("example_refusal") => fields(d, &["example_payload"]),
                    _ => panic!("undeclared refusal variant"),
                }
            }
            Some("requested") => fields(r, &["status"]),
            Some("example_status") => fields(r, &["status", "target", "example_payload"]),
            None if r.get("protocol").is_some() => {
                fields(r, &["protocol", "engine", "targets"]);
                peer(&r["engine"]);
            }
            None => fields(r, &[]),
            _ => panic!("undeclared result shape"),
        }
    }
}

pub fn device(value: &Value) {
    envelope(value);
    let p = &value["params"];
    if let Some(method) = value["method"].as_str() {
        match method {
            "device.cancel" => fields(p, &["call"]),
            "device.kick" | "device.health" => fields(p, &["device"]),
            "tunnel.write" | "tunnel.read" => {
                fields(p, &["tunnel", "bytes"]);
                assert_eq!(p["tunnel"], "tunnel:EXAMPLE0001");
                let Some(bytes) = p["bytes"].as_str() else {
                    panic!("bytes")
                };
                assert_eq!(bytes.len() % 2, 0);
                assert!(
                    bytes
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                );
            }
            "device.open" => fields(
                p,
                &[
                    "instance",
                    "driver",
                    "address",
                    "settings",
                    "mode",
                    "deadline_ms",
                ],
            ),
            "device.safe" => fields(p, &["device", "deadline_ms"]),
            _ => panic!("undeclared C method"),
        }
        return;
    }
    let r = &value["result"];
    if r.get("protocol").is_some() {
        optional(
            r,
            &["protocol", "adapter", "manifest_sha256"],
            &["eof_deadline_ms", "latency_bound_ms"],
        );
        peer(&r["adapter"]);
    } else if r.get("status").is_some() {
        optional(r, &["status"], &["detail", "example_extra"]);
    } else if r.get("device").is_some() {
        fields(
            r,
            &["device", "identity", "endpoints", "sent", "control_lines"],
        );
        optional(
            &r["control_lines"],
            &["cts", "dsr", "ring", "carrier"],
            &["example_extra"],
        );
        for key in ["cts", "dsr", "ring", "carrier"] {
            assert!(r["control_lines"][key].is_boolean());
        }
        let Some(endpoints) = r["endpoints"].as_array() else {
            panic!("endpoints")
        };
        for endpoint in endpoints {
            fields(endpoint, &["id", "type", "groups", "channels", "ratings"]);
            fields(&endpoint["ratings"], &["items"]);
        }
    } else {
        fields(r, &["channels"]);
        let Some(channels) = r["channels"].as_array() else {
            panic!("channels")
        };
        for channel in channels {
            optional(channel, &["endpoint", "channel", "commanded"], &["reason"]);
            if let Some(reason) = channel.get("reason") {
                assert_eq!(channel["commanded"], false);
                optional(reason, &["kind"], &["detail", "example_extra"]);
            }
        }
    }
}
