//! The member tables of bundle A (`hbs_wire.md` 3) held against every hand-written line of
//! the sessions and of `variants.lines`: the members of each object are known ones in table
//! order with every required one present, or, in `variants.lines` only, members this version
//! does not know. The JSON types are checked where the table fixes one.

use crate::support::{Line, keys, lines, message, object, transcripts, variants};
use serde_json::{Map, Value};

/// Members of one object in table order, and which of them may be absent.
struct Table {
    members: &'static [&'static str],
    optional: &'static [&'static str],
}

const fn table(members: &'static [&'static str], optional: &'static [&'static str]) -> Table {
    Table { members, optional }
}

const PEER: Table = table(&["name", "version"], &[]);
const ENDPOINT: Table = table(&["id", "type", "groups", "channels", "ratings"], &[]);
const PLAN_ENTRY: Table = table(
    &["endpoint", "channel", "target", "delay_ms", "grace_ms"],
    &[],
);
const ARG: Table = table(&["value", "unit"], &["unit"]);
const VALUE: Table = table(&["value", "unit", "origin", "t", "clock"], &["unit"]);
const SAFE_CHANNEL: Table = table(&["endpoint", "channel", "commanded"], &[]);
const ERROR: Table = table(&["code", "message", "data"], &[]);
const ERROR_DATA: Table = table(&["kind", "detail"], &["detail"]);

fn params(method: &str) -> Option<Table> {
    Some(match method {
        "initialize" => table(&["protocol", "host", "manifest_sha256"], &[]),
        "device.open" => table(
            &[
                "instance",
                "driver",
                "address",
                "unit",
                "settings",
                "target",
                "mode",
                "deadline_ms",
            ],
            &["unit", "target"],
        ),
        "device.safe_plan" => table(&["device", "revision", "plan"], &[]),
        "device.invoke" => table(
            &[
                "device",
                "endpoint",
                "call",
                "verb",
                "channel",
                "args",
                "deadline_ms",
            ],
            &["channel"],
        ),
        "device.safe" => table(&["device", "deadline_ms"], &[]),
        "device.close" => table(&["device"], &[]),
        "shutdown" => table(&[], &[]),
        "sim.advance" => table(&["to_ns"], &[]),
        _ => return None,
    })
}

fn result(method: &str) -> Option<Table> {
    Some(match method {
        "initialize" => table(&["protocol", "adapter", "manifest_sha256"], &[]),
        "device.open" => table(&["device", "identity", "endpoints", "sent"], &[]),
        "device.safe_plan" => table(&["stored"], &[]),
        "device.invoke" => table(&["outcome", "values"], &[]),
        "device.safe" => table(&["channels"], &[]),
        "device.close" | "shutdown" => table(&[], &[]),
        "sim.advance" => table(&["delivered_through_ns"], &[]),
        _ => return None,
    })
}

/// Checks one object against its table. Returns the names of its unknown members.
fn members(context: &str, map: &Map<String, Value>, table: &Table) -> Vec<String> {
    let mut unknown = Vec::new();
    let mut last = None;
    for key in keys(map) {
        match table.members.iter().position(|m| *m == key) {
            Some(at) => {
                assert!(last < Some(at), "{context}: {key} out of table order");
                last = Some(at);
            }
            None => unknown.push(key.to_owned()),
        }
    }
    for required in table.members {
        if !table.optional.contains(required) {
            assert!(map.contains_key(*required), "{context}: {required} missing");
        }
    }
    unknown
}

fn strings(context: &str, value: &Value) {
    let Some(items) = value.as_array() else {
        panic!("{context}: not an array: {value}");
    };
    assert!(items.iter().all(Value::is_string), "{context}: {value}");
}

fn u64_member(context: &str, map: &Map<String, Value>, key: &str) {
    if let Some(value) = map.get(key) {
        assert!(
            value.is_u64(),
            "{context}: {key} is no unsigned integer: {value}"
        );
    }
}

/// Checks a body and what it holds. Returns every unknown member, as a dotted path.
fn body(context: &str, method: &str, side: &str, value: &Value) -> Vec<String> {
    let map = object(context, value);
    let tab = if side == "params" {
        params(method)
    } else {
        result(method)
    };
    let Some(tab) = tab else {
        return Vec::new();
    };
    let mut unknown = members(context, map, &tab);
    for key in [
        "protocol",
        "deadline_ms",
        "revision",
        "stored",
        "to_ns",
        "delivered_through_ns",
    ] {
        u64_member(context, map, key);
    }
    for key in ["host", "adapter"] {
        if let Some(peer) = map.get(key) {
            unknown.extend(members(context, object(context, peer), &PEER));
        }
    }
    if let Some(endpoints) = map.get("endpoints").and_then(Value::as_array) {
        for endpoint in endpoints {
            let e = object(context, endpoint);
            unknown.extend(members(context, e, &ENDPOINT));
            strings(context, &e["groups"]);
            strings(context, &e["channels"]);
            assert!(e["ratings"].is_object(), "{context}: ratings");
        }
    }
    if let Some(sent) = map.get("sent") {
        strings(context, sent);
        for hex in sent.as_array().into_iter().flatten() {
            let hex = hex.as_str().unwrap_or_default();
            assert!(
                hex.len() % 2 == 0 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
                "{context}: sent {hex}"
            );
        }
    }
    if let Some(plan) = map.get("plan").and_then(Value::as_array) {
        for entry in plan {
            let e = object(context, entry);
            unknown.extend(members(context, e, &PLAN_ENTRY));
            u64_member(context, e, "delay_ms");
            u64_member(context, e, "grace_ms");
        }
    }
    if method == "device.invoke" && side == "params" {
        for (name, arg) in object(context, &map["args"]) {
            let a = object(context, arg);
            for extra in members(context, a, &ARG) {
                unknown.push(format!("args.{name}.{extra}"));
            }
            assert!(a["value"].is_string(), "{context}: arg {name}");
        }
    }
    if let Some(values) = map.get("values") {
        for (name, entry) in object(context, values) {
            let v = object(context, entry);
            for extra in members(context, v, &VALUE) {
                unknown.push(format!("values.{name}.{extra}"));
            }
            assert!(
                v["value"].is_string() || v["value"].is_boolean(),
                "{context}: value {name}"
            );
            match v["t"].as_array().map(Vec::as_slice) {
                Some([earliest, latest]) => {
                    assert!(
                        earliest.is_u64() || earliest.is_null(),
                        "{context}: t of {name}"
                    );
                    assert!(latest.is_u64(), "{context}: t of {name}");
                }
                _ => panic!("{context}: t of {name}"),
            }
        }
    }
    if let Some(channels) = map.get("channels").and_then(Value::as_array) {
        for channel in channels {
            let c = object(context, channel);
            unknown.extend(members(context, c, &SAFE_CHANNEL));
            assert!(c["commanded"].is_boolean(), "{context}: commanded");
        }
    }
    unknown
}

fn error(context: &str, value: &Value) -> Vec<String> {
    let map = object(context, value);
    let mut unknown = members(context, map, &ERROR);
    assert!(map["code"].is_i64(), "{context}: code");
    assert!(map["message"].is_string(), "{context}: message");
    for extra in members(context, object(context, &map["data"]), &ERROR_DATA) {
        unknown.push(format!("data.{extra}"));
    }
    unknown
}

/// Checks every message line of a file. Returns the unknown members found, with the line.
fn file_members(name: &str, all: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut method = String::new();
    for (index, line) in all.iter().enumerate().skip(1) {
        let context = format!("{name} line {}", index + 1);
        let unknown = match message(&context, line) {
            Line::Request {
                method: m, params, ..
            } => {
                method = m;
                body(&context, &method, "params", &params)
            }
            Line::Reply { body: reply, .. } => match (reply.get("result"), reply.get("error")) {
                (Some(result), None) => body(&context, &method, "result", result),
                (None, Some(e)) => error(&context, e),
                _ => panic!("{context}: neither result nor error"),
            },
            Line::Exit(_) => Vec::new(),
        };
        found.extend(unknown.into_iter().map(|u| format!("{context}: {u}")));
    }
    found
}

#[test]
fn every_session_line_holds_only_known_members_in_table_order() {
    for file in transcripts() {
        let unknown = file_members(file.name, &lines(&file));
        assert!(unknown.is_empty(), "{unknown:?}");
    }
}

#[test]
fn the_variants_hold_known_members_in_table_order_and_four_unknown_ones() {
    let file = variants();
    let unknown = file_members(file.name, &lines(&file));
    assert_eq!(
        unknown,
        [
            "variants line 4: features",
            "variants line 17: values.amps.quality",
            "variants line 18: elapsed_ms",
            "variants line 26: data.errno",
        ]
    );
}
