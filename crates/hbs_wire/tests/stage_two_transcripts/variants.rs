//! The message variants of bundle B (`fixtures/s2/transcripts/variants.lines`, `hbs_wire.md`
//! 20.7): every member and spelling of 17.1 and 17.3 that no session holds, each fixed once by
//! hand, with the bundle-A members contract 29b widened (`as`, `ratings`).

use super::data::{HEADER_VARIANTS, Line, Msg, read, variants};
use super::shapes::{Found, body};
use hbs_schema::{ClockName, Origin};
use hbs_wire::device::{LogLevel, ValueKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

// Slips: a CR, a tab, a BOM, a blank line, a trailing space, a missing final LF, another line
// count or format line (the format line keeps the file from being a replay script).
#[test]
fn the_variants_of_bundle_b_are_lf_ascii_lines() {
    let file = variants();
    let bytes = file.text.as_bytes();
    assert!(bytes.is_ascii());
    assert!(!bytes.contains(&b'\r'));
    assert!(!bytes.contains(&b'\t'));
    assert!(file.text.ends_with('\n'));
    assert!(!file.text.contains("\n\n"));
    assert!(!file.text.contains(" \n"));
    assert_eq!(file.text.lines().count(), file.lines);
    assert!(file.text.starts_with(HEADER_VARIANTS));
}

/// Each line with the method its body is read as: a reply answers the closest request above it
/// and takes that request's id.
fn messages() -> Vec<(Line, String, bool)> {
    let mut request: Option<(String, String)> = None;
    let mut count = 0;
    read(&variants(), HEADER_VARIANTS)
        .into_iter()
        .map(|line| {
            let (method, reply) = match &line.msg {
                Msg::Request { id, method, .. } => {
                    count += 1;
                    assert_eq!(*id, format!("rpc:{count}"), "{}: request id", line.context);
                    request = Some((id.clone(), method.clone()));
                    (method.clone(), false)
                }
                Msg::Reply { id, .. } => {
                    let Some((open, method)) = &request else {
                        panic!("{}: a reply before the first request", line.context);
                    };
                    assert_eq!(
                        id, open,
                        "{}: a reply answers the request above",
                        line.context
                    );
                    (method.clone(), true)
                }
                Msg::Note { method, .. } => (method.clone(), false),
            };
            (line, method, reply)
        })
        .collect()
}

fn found(line: &Line, method: &str, reply: bool) -> Found {
    let value = match &line.msg {
        Msg::Request { params, .. } | Msg::Note { params, .. } => params,
        Msg::Reply {
            body: reply_body, ..
        } => reply_body,
    };
    body(&line.context, method, reply, value)
}

// Slips: a member out of the order of the message tables, a missing member, an unknown member
// or an unknown spelling on another line than the ones `hbs_wire.md` 20.7 lists, or a listed one
// that is missing (S2-N12 lists the same lines as not written back to the same bytes).
#[test]
fn the_unknown_members_and_spellings_are_the_listed_ones() {
    let mut unknown: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut ratings: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut spellings: BTreeMap<usize, Vec<(String, String)>> = BTreeMap::new();
    for (line, method, reply) in messages() {
        let f = found(&line, &method, reply);
        if !f.unknown.is_empty() {
            unknown.insert(line.number, f.unknown);
        }
        if !f.ratings_unknown.is_empty() {
            ratings.insert(line.number, f.ratings_unknown);
        }
        if !f.spellings.is_empty() {
            spellings.insert(line.number, f.spellings);
        }
    }
    let owned = |list: &[&str]| -> Vec<String> { list.iter().map(|s| (*s).to_owned()).collect() };
    assert_eq!(
        unknown,
        BTreeMap::from([
            (34, owned(&["items.0.quality"])),
            (35, owned(&["items.0.data.text.lang", "dropped"])),
            (41, owned(&["source"])),
        ])
    );
    assert_eq!(
        ratings,
        BTreeMap::from([(5, owned(&["items.0.quality", "source"]))])
    );
    let pair = |path: &str, spelled: &str| (path.to_owned(), spelled.to_owned());
    assert_eq!(
        spellings,
        BTreeMap::from([
            (8, vec![pair("args.ratio.as", "float")]),
            (10, vec![pair("values.ratio.as", "float")]),
            (22, vec![pair("clock", "wall")]),
            (31, vec![pair("items.2.origin", "estimated")]),
            (
                33,
                vec![
                    pair("items.0.clock", "wall"),
                    pair("items.0.data.ratio.as", "float"),
                    pair("clock", "wall"),
                ]
            ),
            (40, vec![pair("level", "trace")]),
        ])
    );
}

/// The `as` spellings of every value under `values`, `args` or `data` of a body.
fn kinds_under(value: &Value, member: &str, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                if key == member
                    && let Some(named) = inner.as_object()
                {
                    for each in named.values() {
                        if let Some(kind) = each.get("as").and_then(Value::as_str) {
                            out.insert(kind.to_owned());
                        }
                    }
                }
                kinds_under(inner, member, out);
            }
        }
        Value::Array(list) => {
            for inner in list {
                kinds_under(inner, member, out);
            }
        }
        _ => {}
    }
}

fn strings_at(value: &Value, member: &str, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                if key == member
                    && let Some(text) = inner.as_str()
                {
                    out.insert(text.to_owned());
                }
                strings_at(inner, member, out);
            }
        }
        Value::Array(list) => {
            for inner in list {
                strings_at(inner, member, out);
            }
        }
        _ => {}
    }
}

/// The spellings of `as` this file holds: every one of `ValueKind` but `unit`, which S2-N12
/// added after row j2 wrote the file (S2-C decisions 31 item 10, `hbs_wire.md` 20.7); the
/// codec's tests write the lines with `unit` by hand.
fn kinds_before_unit() -> impl Iterator<Item = &'static str> {
    ValueKind::ALL
        .iter()
        .filter(|kind| **kind != ValueKind::Unit)
        .map(ValueKind::as_str)
}

fn all_with<'a>(
    words: impl Iterator<Item = &'a str>,
    unknown: &str,
    found: &BTreeSet<String>,
    what: &str,
) {
    for word in words {
        assert!(found.contains(word), "{what}: no line with {word}");
    }
    assert!(
        found.contains(unknown),
        "{what}: no line with the unknown {unknown}"
    );
}

// Slips: a shape the sessions do not hold and annex C 3.2.4 asks for that no variant fixes: an
// event that is only a watermark and one that is empty without it, an earlier bound `null`, each
// `LogLevel` and an unknown one, every clock and origin of an item and an unknown one, every
// `as` in `args`, `values` and `data` and an unknown one, a watermark on the adapter's clock, a
// subscribe without `channel` and one with credit 0, `mark_seq` 0, a credit above 1, an item with
// two fields one of them a quantity, two items in one message, the errors of subscribe and mark,
// a rating with `min`, a rating in a pack unit.
#[test]
fn the_variants_hold_the_shapes_no_session_holds() {
    let all = messages();
    let notes = |name: &str| -> Vec<Value> {
        all.iter()
            .filter_map(|(line, _, _)| match &line.msg {
                Msg::Note { method, params } if method == name => Some(params.clone()),
                _ => None,
            })
            .collect()
    };
    let replies = |name: &str| -> Vec<Value> {
        all.iter()
            .filter_map(|(line, method, reply)| match &line.msg {
                Msg::Reply { body, .. } if *reply && method == name => Some(body.clone()),
                _ => None,
            })
            .collect()
    };
    let requests = |name: &str| -> Vec<Value> {
        all.iter()
            .filter_map(|(line, _, _)| match &line.msg {
                Msg::Request { method, params, .. } if method == name => Some(params.clone()),
                _ => None,
            })
            .collect()
    };
    let events = notes("device.event");
    let is_empty_list = |v: &Value| v.as_array().is_some_and(Vec::is_empty);
    assert!(
        events
            .iter()
            .any(|e| is_empty_list(&e["items"]) && e.get("through_ns").is_some())
    );
    assert!(
        events
            .iter()
            .any(|e| is_empty_list(&e["items"]) && e.get("through_ns").is_none())
    );
    assert!(events.iter().any(|e| e["items"][0]["t"][0].is_null()));
    assert!(events.iter().any(|e| e["clock"] == "adapter"));
    assert!(
        events
            .iter()
            .any(|e| e["items"].as_array().is_some_and(|i| i.len() >= 2))
    );
    assert!(events.iter().any(|e| {
        e["items"][0]["data"]
            .as_object()
            .is_some_and(|d| d.len() >= 2 && d.values().any(|v| v.get("unit").is_some()))
    }));
    let mut clocks = BTreeSet::new();
    let mut origins = BTreeSet::new();
    for event in &events {
        if let Some(items) = event["items"].as_array() {
            for item in items {
                strings_at(item, "clock", &mut clocks);
                strings_at(item, "origin", &mut origins);
            }
        }
    }
    // The closed tables of `hbs_schema`, written out (they have no list of their own).
    let clock_words = ["engine", "adapter", "device", "virtual"];
    let origin_words = [
        "commanded",
        "acknowledged",
        "commanded_unconfirmed",
        "setpoint_readback",
        "measured",
        "unknown",
    ];
    assert!(clock_words.iter().all(|w| ClockName::parse(w).is_some()));
    assert!(origin_words.iter().all(|w| Origin::parse(w).is_some()));
    all_with(clock_words.into_iter(), "wall", &clocks, "item clock");
    all_with(
        origin_words.into_iter(),
        "estimated",
        &origins,
        "item origin",
    );
    let mut levels = BTreeSet::new();
    for log in notes("log") {
        strings_at(&log, "level", &mut levels);
    }
    all_with(
        LogLevel::ALL.iter().map(LogLevel::as_str),
        "trace",
        &levels,
        "log level",
    );
    let mut data = BTreeSet::new();
    for event in &events {
        kinds_under(event, "data", &mut data);
    }
    all_with(kinds_before_unit(), "float", &data, "data as");
    let mut args = BTreeSet::new();
    for invoke in requests("device.invoke") {
        kinds_under(&invoke, "args", &mut args);
    }
    all_with(kinds_before_unit(), "float", &args, "args as");
    let mut values = BTreeSet::new();
    for invoked in replies("device.invoke") {
        kinds_under(&invoked, "values", &mut values);
    }
    all_with(kinds_before_unit(), "float", &values, "values as");
    let subscribes = requests("device.subscribe");
    assert!(subscribes.iter().any(|p| p.get("channel").is_none()));
    assert!(subscribes.iter().any(|p| p["credit"] == 0));
    let marks = replies("device.mark");
    assert!(marks.iter().any(|m| m["result"]["mark_seq"] == 0));
    assert!(marks.iter().any(|m| m["result"]["t"][0].is_null()));
    assert!(
        marks
            .iter()
            .any(|m| m["error"]["data"]["kind"] == "rejected")
    );
    let errors: BTreeSet<String> = replies("device.subscribe")
        .iter()
        .filter_map(|r| r["error"]["data"]["kind"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        errors,
        BTreeSet::from(["rejected".to_owned(), "unsupported".to_owned()])
    );
    assert!(
        notes("device.credit")
            .iter()
            .any(|c| c["credit"].as_u64() > Some(1))
    );
    let ratings: Vec<Value> = replies("device.open")
        .iter()
        .map(|r| r["result"]["endpoints"][0]["ratings"].clone())
        .collect();
    assert!(ratings.iter().any(|r| r["items"][0].get("min").is_some()));
    assert!(
        ratings
            .iter()
            .any(|r| r["items"][0]["max"]["unit"] == "rpm")
    );
}
