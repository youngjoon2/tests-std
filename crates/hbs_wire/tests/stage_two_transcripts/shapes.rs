//! The member tables of every body of bundles A and B (`hbs_wire.md` 3, 4.1, 17.1, 17.3),
//! written by hand, and a walk of a line's body against them: the members it knows must be in
//! the table's order with the required ones present; a member the table does not have is an
//! unknown member, written as its path from the body (`hbs_wire.md` 5: `items.0.quality`); a
//! closed spelling (`clock`, `origin`, `as`, `level`, `outcome`, `mode`, `kind`) outside its
//! table is an unknown spelling. The content of `ratings` is opaque to the bodies of bundle A
//! (`RawJson`), so its unknown members are written as paths from `ratings`, as
//! `ratings_from_wire` reports them (17.3).

use hbs_schema::{ClockName, Origin};
use hbs_wire::device::{ErrorKind, LogLevel, OpenMode, Outcome, ValueKind};
use serde_json::Value;

/// (member, shape of its value, required).
type Table = &'static [(&'static str, &'static str, bool)];

fn table(shape: &str) -> Table {
    match shape {
        "params:initialize" => &[
            ("protocol", "leaf", true),
            ("host", "peer", true),
            ("manifest_sha256", "leaf", true),
        ],
        "result:initialize" => &[
            ("protocol", "leaf", true),
            ("adapter", "peer", true),
            ("manifest_sha256", "leaf", true),
        ],
        "peer" => &[("name", "leaf", true), ("version", "leaf", true)],
        "params:device.open" => &[
            ("instance", "leaf", true),
            ("driver", "leaf", true),
            ("address", "leaf", true),
            ("unit", "leaf", false),
            ("settings", "opaque", true),
            ("target", "opaque", false),
            ("mode", "spell:mode", true),
            ("deadline_ms", "leaf", true),
        ],
        "result:device.open" => &[
            ("device", "leaf", true),
            ("identity", "opaque", true),
            ("endpoints", "list:endpoint", true),
            ("sent", "leaf", true),
        ],
        "endpoint" => &[
            ("id", "leaf", true),
            ("type", "leaf", true),
            ("groups", "leaf", true),
            ("channels", "leaf", true),
            ("ratings", "ratings", true),
        ],
        "params:device.safe_plan" => &[
            ("device", "leaf", true),
            ("revision", "leaf", true),
            ("plan", "list:entry", true),
        ],
        "entry" => &[
            ("endpoint", "leaf", true),
            ("channel", "leaf", true),
            ("target", "leaf", true),
            ("delay_ms", "leaf", true),
            ("grace_ms", "leaf", true),
        ],
        "result:device.safe_plan" => &[("stored", "leaf", true)],
        "params:device.invoke" => &[
            ("device", "leaf", true),
            ("endpoint", "leaf", true),
            ("call", "leaf", true),
            ("verb", "leaf", true),
            ("channel", "leaf", false),
            ("args", "named:arg", true),
            ("deadline_ms", "leaf", true),
        ],
        "arg" => &[
            ("value", "leaf", true),
            ("unit", "leaf", false),
            ("as", "spell:as", false),
        ],
        "result:device.invoke" => &[
            ("outcome", "spell:outcome", true),
            ("values", "named:value", true),
        ],
        "value" => &[
            ("value", "leaf", true),
            ("unit", "leaf", false),
            ("as", "spell:as", false),
            ("origin", "spell:origin", true),
            ("t", "leaf", true),
            ("clock", "spell:clock", true),
        ],
        "params:device.safe" => &[("device", "leaf", true), ("deadline_ms", "leaf", true)],
        "result:device.safe" => &[("channels", "list:channel", true)],
        "channel" => &[
            ("endpoint", "leaf", true),
            ("channel", "leaf", true),
            ("commanded", "leaf", true),
        ],
        "params:device.close" => &[("device", "leaf", true)],
        "params:shutdown" | "result:device.close" | "result:shutdown" => &[],
        "params:sim.advance" => &[("to_ns", "leaf", true)],
        "result:sim.advance" => &[("delivered_through_ns", "leaf", true)],
        "params:device.subscribe" => &[
            ("device", "leaf", true),
            ("endpoint", "leaf", true),
            ("stream", "leaf", true),
            ("channel", "leaf", false),
            ("credit", "leaf", true),
        ],
        "result:device.subscribe" => &[("subscription", "leaf", true)],
        "params:device.mark" => &[("subscription", "leaf", true)],
        "result:device.mark" => &[
            ("mark_seq", "leaf", true),
            ("t", "leaf", true),
            ("clock", "spell:clock", true),
        ],
        "params:device.credit" => &[("subscription", "leaf", true), ("credit", "leaf", true)],
        "params:device.event" => &[
            ("subscription", "leaf", true),
            ("seq", "leaf", true),
            ("items", "list:item", true),
            ("through_ns", "leaf", false),
            ("clock", "spell:clock", false),
        ],
        "item" => &[
            ("t", "leaf", true),
            ("clock", "spell:clock", true),
            ("origin", "spell:origin", true),
            ("data", "named:arg", true),
        ],
        "params:log" => &[("level", "spell:level", true), ("text", "leaf", true)],
        "error" => &[
            ("code", "leaf", true),
            ("message", "leaf", true),
            ("data", "error_data", true),
        ],
        "error_data" => &[("kind", "spell:kind", true), ("detail", "leaf", false)],
        "ratings" => &[("items", "list:rating", false)],
        "rating" => &[
            ("kind", "leaf", true),
            ("min", "quantity", false),
            ("max", "quantity", true),
        ],
        "quantity" => &[("value", "leaf", true), ("unit", "leaf", true)],
        other => panic!("no member table {other}"),
    }
}

fn known_spelling(table: &str, text: &str) -> bool {
    match table {
        "mode" => OpenMode::parse(text).is_some(),
        "as" => ValueKind::parse(text).is_some(),
        "outcome" => Outcome::parse(text).is_some(),
        "origin" => Origin::parse(text).is_some(),
        "clock" => ClockName::parse(text).is_some(),
        "level" => LogLevel::parse(text).is_some(),
        "kind" => ErrorKind::parse(text).is_some(),
        other => panic!("no spelling table {other}"),
    }
}

/// What a walk found besides the known members.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Found {
    /// Unknown members of the body, as paths from the body.
    pub unknown: Vec<String>,
    /// Unknown members inside `ratings`, as paths from `ratings`.
    pub ratings_unknown: Vec<String>,
    /// Closed spellings outside their table: (path, text).
    pub spellings: Vec<(String, String)>,
}

fn join(path: &str, member: &str) -> String {
    if path.is_empty() {
        member.to_owned()
    } else {
        format!("{path}.{member}")
    }
}

fn walk(
    context: &str,
    value: &Value,
    shape: &str,
    path: &str,
    rpath: Option<&str>,
    found: &mut Found,
) {
    if shape == "leaf" || shape == "opaque" {
        return;
    }
    if let Some(table) = shape.strip_prefix("spell:") {
        let Some(spelled) = value.as_str() else {
            panic!("{context}: {path} is not a string: {value}");
        };
        if !known_spelling(table, spelled) {
            found.spellings.push((path.to_owned(), spelled.to_owned()));
        }
        return;
    }
    if let Some(element) = shape.strip_prefix("list:") {
        let Some(list) = value.as_array() else {
            panic!("{context}: {path} is not an array: {value}");
        };
        for (index, each) in list.iter().enumerate() {
            let at = index.to_string();
            walk(
                context,
                each,
                element,
                &join(path, &at),
                rpath.map(|r| join(r, &at)).as_deref(),
                found,
            );
        }
        return;
    }
    let Some(map) = value.as_object() else {
        panic!("{context}: {path} is not an object: {value}");
    };
    if let Some(element) = shape.strip_prefix("named:") {
        for (name, each) in map {
            walk(
                context,
                each,
                element,
                &join(path, name),
                rpath.map(|r| join(r, name)).as_deref(),
                found,
            );
        }
        return;
    }
    let table = table(shape);
    let mut last = 0;
    for (member, each) in map {
        match table.iter().position(|(name, _, _)| name == member) {
            Some(at) => {
                assert!(
                    at >= last,
                    "{context}: member {member} of {shape} out of the table order"
                );
                last = at;
                let inner = table[at].1;
                if inner == "ratings" {
                    walk(
                        context,
                        each,
                        "ratings",
                        &join(path, member),
                        Some(""),
                        found,
                    );
                } else {
                    walk(
                        context,
                        each,
                        inner,
                        &join(path, member),
                        rpath.map(|r| join(r, member)).as_deref(),
                        found,
                    );
                }
            }
            None => match rpath {
                Some(r) => found.ratings_unknown.push(join(r, member)),
                None => found.unknown.push(join(path, member)),
            },
        }
    }
    for (name, _, required) in table {
        assert!(
            !required || map.contains_key(*name),
            "{context}: {shape} without its member {name}"
        );
    }
}

/// Walks one body: `params` of a request or notification of `method`, or a reply's `result` or
/// `error` (the reply to a request of `method`).
pub fn body(context: &str, method: &str, reply: bool, value: &Value) -> Found {
    let mut found = Found::default();
    if reply {
        if let Some(error) = value.get("error") {
            walk(context, error, "error", "", None, &mut found);
        } else {
            walk(
                context,
                &value["result"],
                &format!("result:{method}"),
                "",
                None,
                &mut found,
            );
        }
    } else {
        walk(
            context,
            value,
            &format!("params:{method}"),
            "",
            None,
            &mut found,
        );
    }
    if !reply && method == "device.event" {
        // `through_ns` and `clock` come together or not at all (`Through`, 17.1).
        assert_eq!(
            value.get("through_ns").is_some(),
            value.get("clock").is_some(),
            "{context}: a watermark without its clock or a clock without a watermark"
        );
    }
    found
}
