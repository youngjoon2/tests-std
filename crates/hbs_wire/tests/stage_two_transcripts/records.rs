//! Every session with a reference record tells the story of that record (`hbs_wire.md` 20.4,
//! the stage-1 rule of 9.1 widened by bundle B). The two forms are written by hand from one
//! timeline each (rule 8 of `fixtures/README.md`); this is their early comparison. The record is
//! read as generic JSON, not by the codec under test (its part-B lines are S2-N12's).
//!
//! Walking the session in order, each exchange gives the record lines it causes, in the order
//! the host appends them (`hbs_cli.md` 21.2: the messages before a reply go to the engine
//! before the reply):
//!
//! | on the wire | in the record |
//! |---|---|
//! | `device.event` of a subscription the host got | `event`: the stream of that subscription, `seq`, the items (an item the host does not understand is `raw` with its JSON text), `through` |
//! | `device.event` of a subscription the host never got | `fault` `port_lost`, `{kind: subscription_unknown, text: <id>}` (B9) |
//! | `device.safe_plan` | `safe_plan`: the role, the revision, the entries without the endpoint |
//! | `device.invoke` with `values` `{}` | `action`: `<role>.<verb>`, the same `args` (none when `{}`) |
//! | `device.invoke` with values | `read`: `<role>.<reading>`, the same `args` and `values` |
//! | `device.subscribe` | `subscribe`: `<role>.<stream>`; `done` with the subscription, or `adapter_rejected` with `{kind, text: detail}` |
//! | `device.mark` | `mark`: the stream of the subscription, `mark_seq`; or `adapter_rejected` |
//! | `device.safe` | `safe`: the role, the channels without the endpoint |
//! | `initialize`, `device.open`, `sim.advance`, `device.credit`, `device.close`, `shutdown`, `log` | nothing |
//!
//! Every record line of those kinds has its exchange, in order. Time: the engine's now is the
//! last answer of `sim.advance`; a line with `t` has [now, now]; an `event` line's `at` is the
//! answer of the advance it came under (`hbs_record.md` 16.5 reading 1), otherwise now. The
//! roles open in the order of the header's `roles`, without those the run does not open.

use super::data::{Exchange, exchanges, sessions};
use crate::support::{number, parse, text};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The kinds of record lines an exchange causes.
const WIRE_KINDS: [&str; 8] = [
    "safe_plan",
    "action",
    "read",
    "subscribe",
    "mark",
    "event",
    "safe",
    "fault",
];

fn record_lines(name: &str, text: &str) -> Vec<Value> {
    text.lines()
        .enumerate()
        .map(|(index, line)| parse(&format!("{name} record n {index}"), line))
        .collect()
}

/// The record line a wire item becomes: the item as written, or `raw` with its JSON text.
fn items_of(record: &Value) -> Vec<Value> {
    let Some(items) = record["items"].as_array() else {
        panic!("an event line without items: {record}");
    };
    items
        .iter()
        .map(|item| match item.get("raw").and_then(Value::as_str) {
            Some(raw) => parse("raw item", raw),
            None => item.clone(),
        })
        .collect()
}

fn args_of(record: &Value) -> Value {
    record.get("args").cloned().unwrap_or_else(|| json!({}))
}

fn without_endpoint(list: &Value) -> Value {
    let Some(entries) = list.as_array() else {
        panic!("not an array: {list}");
    };
    Value::Array(
        entries
            .iter()
            .map(|entry| {
                let Some(map) = entry.as_object() else {
                    panic!("not an object: {entry}");
                };
                let kept: Map<String, Value> = map
                    .iter()
                    .filter(|(key, _)| key.as_str() != "endpoint")
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect();
                Value::Object(kept)
            })
            .collect(),
    )
}

struct Walk<'a> {
    name: &'a str,
    lines: Vec<&'a Value>,
    next: usize,
    now: u64,
    roles: BTreeMap<String, String>,
    streams: BTreeMap<String, String>,
}

impl<'a> Walk<'a> {
    fn take(&mut self, context: &str, kind: &str) -> &'a Value {
        let Some(line) = self.lines.get(self.next) else {
            panic!("{context}: the record has no {kind} line left");
        };
        self.next += 1;
        assert_eq!(line["k"], kind, "{context}: record line {line}");
        line
    }

    fn role(&self, context: &str, params: &Value) -> String {
        let device = text(context, &params["device"]);
        match self.roles.get(device) {
            Some(role) => role.clone(),
            None => panic!("{context}: device {device} was not opened"),
        }
    }

    fn now_interval(&self) -> Value {
        json!([self.now, self.now])
    }

    fn events(&mut self, x: &Exchange, at: u64) {
        for params in x.events() {
            let c = &x.context;
            let sub = text(c, &params["subscription"]);
            let Some(stream) = self.streams.get(sub).cloned() else {
                let line = self.take(c, "fault");
                assert_eq!(line["kind"], "port_lost", "{c}");
                assert_eq!(
                    line["detail"],
                    json!({"kind": "subscription_unknown", "text": sub}),
                    "{c}"
                );
                assert_eq!(line["at"], self.now, "{c}: the fault at the engine's now");
                continue;
            };
            let line = self.take(c, "event");
            assert_eq!(line["stream"], stream.as_str(), "{c}");
            assert_eq!(line["seq"], params["seq"], "{c}");
            assert_eq!(line["at"], at, "{c}: at");
            assert_eq!(line["clock"], "virtual", "{c}");
            let Some(items) = params["items"].as_array() else {
                panic!("{c}: items");
            };
            assert_eq!(items_of(line), *items, "{c}: items");
            let through = match params.get("through_ns") {
                Some(ns) => json!([ns, params["clock"]]),
                None => Value::Null,
            };
            assert_eq!(
                line.get("through").cloned().unwrap_or(Value::Null),
                through,
                "{c}: through"
            );
        }
    }

    fn exchange(&mut self, x: &Exchange) {
        let c = &x.context;
        let p = &x.params;
        match x.method.as_str() {
            "device.open" => {
                let device = text(c, &x.result()["device"]).to_owned();
                self.roles
                    .insert(device, text(c, &p["instance"]).to_owned());
            }
            "sim.advance" => match &x.reply {
                Some(_) => {
                    let answer = number(c, &x.result()["delivered_through_ns"]);
                    self.events(x, answer);
                    self.now = answer;
                }
                None => {
                    let now = self.now;
                    self.events(x, now);
                }
            },
            "device.safe_plan" => {
                let line = self.take(c, "safe_plan");
                assert_eq!(line["role"], self.role(c, p).as_str(), "{c}");
                assert_eq!(line["revision"], p["revision"], "{c}");
                assert_eq!(line["plan"], without_endpoint(&p["plan"]), "{c}");
                assert_eq!(line["outcome"], "done", "{c}");
            }
            "device.safe" => {
                let line = self.take(c, "safe");
                assert_eq!(line["role"], self.role(c, p).as_str(), "{c}");
                assert_eq!(line["t"], self.now_interval(), "{c}");
                assert_eq!(line["outcome"], "done", "{c}");
                assert_eq!(
                    line["channels"],
                    without_endpoint(&x.result()["channels"]),
                    "{c}"
                );
            }
            "device.invoke" => {
                let now = self.now;
                self.events(x, now);
                let result = x.result();
                let named = format!("{}.{}", self.role(c, p), text(c, &p["verb"]));
                let values = &result["values"];
                let empty = values.as_object().is_some_and(Map::is_empty);
                let line = if empty {
                    let line = self.take(c, "action");
                    assert_eq!(line["verb"], named.as_str(), "{c}");
                    line
                } else {
                    let line = self.take(c, "read");
                    assert_eq!(line["reading"], named.as_str(), "{c}");
                    assert_eq!(line["values"], *values, "{c}: values");
                    line
                };
                assert_eq!(args_of(line), p["args"], "{c}: args");
                assert_eq!(line["outcome"], result["outcome"], "{c}");
                assert_eq!(line["t"], self.now_interval(), "{c}");
            }
            "device.subscribe" => {
                let line = self.take(c, "subscribe");
                let named = format!("{}.{}", self.role(c, p), text(c, &p["stream"]));
                assert_eq!(line["reading"], named.as_str(), "{c}");
                assert_eq!(line["t"], self.now_interval(), "{c}");
                let stream = text(c, &line["stream"]).to_owned();
                match x.error() {
                    None => {
                        assert_eq!(line["outcome"], "done", "{c}");
                        let sub = text(c, &x.result()["subscription"]).to_owned();
                        self.streams.insert(sub, stream);
                    }
                    Some(error) => {
                        assert_eq!(line["outcome"], "adapter_rejected", "{c}");
                        assert_eq!(
                            line["detail"],
                            json!({"kind": error["data"]["kind"],
                                   "text": error["data"]["detail"]}),
                            "{c}"
                        );
                    }
                }
            }
            "device.mark" => {
                let now = self.now;
                self.events(x, now);
                let line = self.take(c, "mark");
                let sub = text(c, &p["subscription"]);
                assert_eq!(
                    self.streams.get(sub).map(String::as_str),
                    line["stream"].as_str(),
                    "{c}"
                );
                assert_eq!(line["t"], self.now_interval(), "{c}");
                match x.error() {
                    None => {
                        assert_eq!(line["outcome"], "done", "{c}");
                        assert_eq!(line["mark_seq"], x.result()["mark_seq"], "{c}");
                    }
                    Some(error) => {
                        assert_eq!(line["outcome"], "adapter_rejected", "{c}");
                        assert!(line.get("mark_seq").is_none(), "{c}");
                        assert_eq!(
                            line["detail"],
                            json!({"kind": error["data"]["kind"],
                                   "text": error["data"]["detail"]}),
                            "{c}"
                        );
                    }
                }
            }
            "initialize" | "device.close" | "shutdown" => {}
            other => panic!("{c}: {other}"),
        }
    }
}

// Slips: any member of a request or answer the transcript and its record write differently
// (a verb, a reading, an argument, a value, an origin, a time, a channel, a stored plan, a
// subscription's stream, a mark's `mark_seq`, a message's `seq`, items or watermark, a refusal's
// detail), a line one form has and the other does not, two lines in another order, a time the
// engine could not have had, a role opened out of the header's order.
#[test]
fn every_transcript_tells_the_story_of_its_record() {
    for s in sessions() {
        let Some(record) = s.record else { continue };
        let name = s.file.name;
        let all_lines = record_lines(name, record);
        let header = &all_lines[0];
        let Some(roles) = header["roles"].as_array() else {
            panic!("{name}: header roles");
        };
        let planned: Vec<&str> = roles.iter().map(|r| text(name, &r["role"])).collect();
        let stored: Vec<&str> = all_lines
            .iter()
            .filter(|l| l["k"] == "safe_plan")
            .map(|l| text(name, &l["role"]))
            .collect();
        let opened: Vec<&str> = planned
            .iter()
            .copied()
            .filter(|role| stored.contains(role))
            .collect();
        assert_eq!(
            opened, s.roles,
            "{name}: the run opens the header's roles in order"
        );
        let mut walk = Walk {
            name,
            lines: all_lines
                .iter()
                .filter(|l| l["k"].as_str().is_some_and(|k| WIRE_KINDS.contains(&k)))
                .collect(),
            next: 0,
            now: 0,
            roles: BTreeMap::new(),
            streams: BTreeMap::new(),
        };
        let all = exchanges(&s);
        for x in &all {
            walk.exchange(x);
        }
        // A `wait D` that ran to its end (a `wait` line with `late`) was one advance to its end
        // that no stream stopped early (`hbs_wire.md` 6 rule 5).
        for wait in all_lines
            .iter()
            .filter(|l| l["k"] == "wait" && l.get("late").is_some())
        {
            let end = &wait["t"][1];
            assert!(
                all.iter().any(|x| x.method == "sim.advance"
                    && x.params["to_ns"] == *end
                    && x.reply
                        .as_ref()
                        .is_some_and(|_| x.result()["delivered_through_ns"] == *end)),
                "{name}: no advance to the end of the wait {wait}"
            );
        }
        // After an early stop the engine, still waiting, asks for the same instant again.
        for pair in all.windows(2) {
            let (first, second) = (&pair[0], &pair[1]);
            if first.method == "sim.advance"
                && second.method == "sim.advance"
                && first.reply.is_some()
                && first.result()["delivered_through_ns"] != first.params["to_ns"]
            {
                assert_eq!(
                    second.params["to_ns"], first.params["to_ns"],
                    "{}: the advance after an early stop",
                    second.context
                );
            }
        }
        assert_eq!(
            walk.next,
            walk.lines.len(),
            "{}: record lines without an exchange, the first: {:?}",
            walk.name,
            walk.lines.get(walk.next)
        );
    }
}
