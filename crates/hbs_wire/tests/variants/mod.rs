//! `variants.lines` (`hbs_wire.md` 9.2): its bytes, its id rule, and that it holds, with the
//! sessions, every spelling of every enumeration of bundle A and one this version does not
//! know, and every member shape that no session holds.

use crate::support::{Line, lines, message, text, transcripts, variants};
use hbs_schema::{ClockName, Origin};
use hbs_wire::device::{ErrorKind, OpenMode, Outcome};
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn the_variants_are_lf_utf8_without_bom_tab_or_blank_line() {
    let file = variants();
    let bytes = file.text.as_bytes();
    assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    assert!(!bytes.contains(&b'\r'));
    assert!(!bytes.contains(&b'\t'));
    assert!(bytes.is_ascii());
    assert!(file.text.ends_with('\n'));
    assert!(!file.text.contains("\n\n"));
    assert!(!file.text.contains(" \n"));
    assert_eq!(file.text.lines().count(), file.lines);
}

/// Every request and reply of the sessions and of the variants, with the method of the
/// request a reply answers.
fn messages() -> Vec<(String, String, Value)> {
    let mut all = Vec::new();
    let mut files = transcripts();
    files.push(variants());
    for file in &files {
        let mut method = String::new();
        for (index, line) in lines(file).iter().enumerate().skip(1) {
            let context = format!("{} line {}", file.name, index + 1);
            match message(&context, line) {
                Line::Request {
                    method: m, params, ..
                } => {
                    method = m;
                    all.push((format!("{context} params"), method.clone(), params));
                }
                Line::Reply { body, .. } => {
                    all.push((format!("{context} reply"), method.clone(), body))
                }
                Line::Exit(_) => {}
            }
        }
    }
    all
}

#[test]
fn a_reply_in_the_variants_answers_the_closest_request_above_it() {
    let file = variants();
    let mut request = 0;
    for (index, line) in lines(&file).iter().enumerate().skip(1) {
        let context = format!("variants line {}", index + 1);
        match message(&context, line) {
            Line::Request { id, .. } => {
                request += 1;
                assert_eq!(id, format!("rpc:{request}"), "{context}");
            }
            Line::Reply { id, .. } => {
                assert!(request > 0, "{context}: a reply before the first request");
                assert_eq!(id, format!("rpc:{request}"), "{context}");
            }
            Line::Exit(_) => panic!("{context}: no exit line in the variants"),
        }
    }
}

fn spelled<'a>(
    all: &'a [(String, String, Value)],
    pick: impl Fn(&'a str, &'a Value) -> Vec<&'a Value>,
) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (context, method, value) in all {
        for item in pick(method, value) {
            found.insert(text(context, item).to_owned());
        }
    }
    found
}

fn result(value: &Value) -> Option<&Value> {
    value.get("result")
}

fn reading_values<'a>(method: &str, value: &'a Value) -> Vec<&'a Value> {
    if method != "device.invoke" {
        return Vec::new();
    }
    result(value)
        .and_then(|r| r.get("values"))
        .and_then(Value::as_object)
        .map(|values| values.values().collect())
        .unwrap_or_default()
}

/// Every spelling of a closed table and at least one outside it.
fn covers(found: &BTreeSet<String>, known: &[&str], what: &str) {
    for spelling in known {
        assert!(
            found.contains(*spelling),
            "{what}: {spelling} is in no line"
        );
    }
    assert!(
        found.iter().any(|f| !known.contains(&f.as_str())),
        "{what}: no spelling this version does not know: {found:?}"
    );
}

fn origins() -> Vec<&'static str> {
    // A match without a wildcard: an origin added to the schema fails to compile here. The origin
    // `computed` (ADR 0059) is a code command's value: no device reading gives it, so bundle A
    // does not spell it and it is not in this list.
    let all = [
        Origin::Commanded,
        Origin::Acknowledged,
        Origin::CommandedUnconfirmed,
        Origin::SetpointReadback,
        Origin::Measured,
        Origin::Unknown,
    ];
    for origin in all {
        match origin {
            Origin::Commanded
            | Origin::Acknowledged
            | Origin::CommandedUnconfirmed
            | Origin::SetpointReadback
            | Origin::Measured
            | Origin::Unknown => {}
            Origin::Computed => panic!("not a device origin"),
        }
    }
    all.iter().map(Origin::as_str).collect()
}

fn clocks() -> Vec<&'static str> {
    let all = [
        ClockName::Engine,
        ClockName::Adapter,
        ClockName::Device,
        ClockName::Virtual,
    ];
    for clock in all {
        match clock {
            ClockName::Engine | ClockName::Adapter | ClockName::Device | ClockName::Virtual => {}
        }
    }
    all.iter().map(ClockName::as_str).collect()
}

#[test]
fn every_enumeration_is_spelled_with_all_its_words_and_one_unknown() {
    let all = messages();
    let modes = spelled(&all, |method, value| {
        if method == "device.open" {
            value.get("mode").into_iter().collect()
        } else {
            Vec::new()
        }
    });
    covers(
        &modes,
        &[OpenMode::Normal.as_str(), OpenMode::SafeOnly.as_str()],
        "mode",
    );

    let outcomes = spelled(&all, |method, value| {
        if method == "device.invoke" {
            result(value)
                .and_then(|r| r.get("outcome"))
                .into_iter()
                .collect()
        } else {
            Vec::new()
        }
    });
    let known: Vec<&str> = [Outcome::Done, Outcome::Rejected, Outcome::Failed]
        .iter()
        .map(Outcome::as_str)
        .collect();
    covers(&outcomes, &known, "outcome");

    let kinds = spelled(&all, |_, value| {
        value
            .get("error")
            .and_then(|e| e.get("data"))
            .and_then(|d| d.get("kind"))
            .into_iter()
            .collect()
    });
    let known: Vec<&str> = ErrorKind::ALL.iter().map(ErrorKind::as_str).collect();
    covers(&kinds, &known, "error kind");

    let origin = spelled(&all, |method, value| {
        reading_values(method, value)
            .into_iter()
            .filter_map(|v| v.get("origin"))
            .collect()
    });
    covers(&origin, &origins(), "origin");

    let clock = spelled(&all, |method, value| {
        reading_values(method, value)
            .into_iter()
            .filter_map(|v| v.get("clock"))
            .collect()
    });
    covers(&clock, &clocks(), "clock");
}

#[test]
fn the_variants_hold_the_shapes_no_session_holds() {
    let file = variants();
    let mut shapes = BTreeSet::new();
    let mut method = String::new();
    for (index, line) in lines(&file).iter().enumerate().skip(1) {
        let context = format!("variants line {}", index + 1);
        let (side, value) = match message(&context, line) {
            Line::Request {
                method: m, params, ..
            } => {
                method = m;
                ("params", params)
            }
            Line::Reply { body, .. } => match body.get("result") {
                Some(r) => ("result", r.clone()),
                None => continue,
            },
            Line::Exit(_) => continue,
        };
        let mut note = |shape: &str| {
            shapes.insert(shape.to_owned());
        };
        match (method.as_str(), side) {
            ("device.open", "params") => {
                if value.get("unit").is_some() && value.get("target").is_some() {
                    note("open with unit and target");
                }
                if !value["settings"].as_object().is_some_and(|s| s.is_empty()) {
                    note("open with settings");
                }
            }
            ("device.open", "result") => {
                if !value["identity"].is_null() {
                    note("identity");
                }
                let endpoint = &value["endpoints"][0];
                if endpoint["groups"].as_array().is_some_and(|g| !g.is_empty())
                    && endpoint["ratings"]
                        .as_object()
                        .is_some_and(|r| !r.is_empty())
                    && endpoint["channels"].as_array().is_some_and(|c| c.len() > 1)
                {
                    note("endpoint with groups, ratings and two channels");
                }
                if value["sent"].as_array().is_some_and(|s| !s.is_empty()) {
                    note("sent bytes");
                }
            }
            ("device.safe_plan", "params") => {
                if value["plan"].as_array().is_some_and(|p| {
                    p.len() > 1 && p.iter().any(|e| e["delay_ms"] != 0 && e["grace_ms"] != 0)
                }) {
                    note("plan of two entries with delays");
                }
            }
            ("device.invoke", "params") => {
                if value.get("channel").is_none() {
                    note("invoke without channel");
                }
                if value["args"]
                    .as_object()
                    .is_some_and(|a| a.values().any(|v| v.get("unit").is_none()))
                {
                    note("argument without unit");
                }
            }
            ("device.invoke", "result") => {
                for v in value["values"]
                    .as_object()
                    .into_iter()
                    .flat_map(|m| m.values())
                {
                    if v["value"].is_boolean() {
                        note("bool value");
                    }
                    if v["t"][0].is_null() {
                        note("t with an unknown earlier bound");
                    }
                }
            }
            ("device.safe", "result") => match value["channels"].as_array().map(Vec::len) {
                Some(0) => note("safe without channels"),
                Some(2) => note("safe with two channels"),
                _ => {}
            },
            ("initialize", "result") if value["protocol"] != 1 => note("another protocol"),
            _ => {}
        }
    }
    let expected: BTreeSet<String> = [
        "another protocol",
        "open with unit and target",
        "open with settings",
        "identity",
        "endpoint with groups, ratings and two channels",
        "sent bytes",
        "plan of two entries with delays",
        "invoke without channel",
        "argument without unit",
        "bool value",
        "t with an unknown earlier bound",
        "safe without channels",
        "safe with two channels",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(shapes, expected);
}
