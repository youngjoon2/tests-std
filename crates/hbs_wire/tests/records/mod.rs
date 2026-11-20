//! Each transcript against the reference record of the same scenario (plan 5, rule 8): the
//! two were written by hand from the same timeline, and here they must tell the same story.
//! Every record line whose request was written (an `action` or `read` with `t`) is the next
//! `device.invoke` of the session with the same member, arguments and answer; every `wait`
//! and every later sampling instant is a `sim.advance` to that time; every `safe` line is the
//! `device.safe` exchange; a refused action has no request. Generic JSON reads both files.

use crate::support::{Exchange, number, object, parse, session, text, transcript};
use hbs_record::fixtures::{
    TEXT_RAW_RESULTS, TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN, TEXT_RUN_FOREIGN_SETPOINT,
    TEXT_RUN_NO_VERDICT, TEXT_RUN_PASS, TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST,
};
use serde_json::{Value, json};

fn span(context: &str, value: &Value) -> (u64, u64) {
    match value.as_array().map(Vec::as_slice) {
        Some([start, end]) => (number(context, start), number(context, end)),
        _ => panic!("{context}: not an interval: {value}"),
    }
}

fn member<'a>(context: &str, line: &'a Value, key: &str) -> &'a str {
    let joined = text(context, &line[key]);
    match joined.split_once('.') {
        Some(("main", name)) => name,
        _ => panic!("{context}: not a member of role main: {joined}"),
    }
}

struct Walk {
    name: &'static str,
    exchanges: Vec<Exchange>,
    at: usize,
    now: u64,
}

impl Walk {
    fn next(&mut self, context: &str) -> &Exchange {
        let Some(x) = self.exchanges.get(self.at) else {
            panic!("{}: {context}: the session has no more requests", self.name);
        };
        self.at += 1;
        x
    }

    /// Takes the `sim.advance` exchanges in front of the next request: each moves the time.
    fn advance(&mut self) {
        while let Some(x) = self.exchanges.get(self.at)
            && x.method == "sim.advance"
        {
            let to = number(&x.context, &x.params["to_ns"]);
            assert!(
                to > self.now,
                "{}: no advance by zero or backwards",
                x.context
            );
            assert_eq!(x.result()["delivered_through_ns"], to, "{}", x.context);
            self.now = to;
            self.at += 1;
        }
    }
}

/// The answer the record line says the exchange had, held against the reply.
fn answer(context: &str, line: &Value, x: &Exchange, values: &Value) {
    let outcome = text(context, &line["outcome"]);
    let detail = &line["detail"];
    let error_is = |x: &Exchange| {
        let data = &x.error()["data"];
        assert_eq!(data["kind"], detail["kind"], "{context}: error kind");
        assert_eq!(
            data.get("detail"),
            detail.get("text"),
            "{context}: error detail"
        );
    };
    match outcome {
        "done" => {
            assert_eq!(
                *x.result(),
                json!({"outcome": "done", "values": values}),
                "{context}"
            );
        }
        "device_rejected" => {
            assert_eq!(*detail, json!({"kind": "rejected"}), "{context}");
            assert_eq!(
                *x.result(),
                json!({"outcome": "rejected", "values": {}}),
                "{context}"
            );
        }
        "failed" => {
            assert_eq!(*detail, json!({"kind": "failed"}), "{context}");
            assert_eq!(
                *x.result(),
                json!({"outcome": "failed", "values": {}}),
                "{context}"
            );
        }
        "not_sent" | "adapter_rejected" => error_is(x),
        "unknown" => match text(context, &detail["kind"]) {
            "reply_lost" => assert!(x.reply.is_none(), "{context}: the reply was not lost"),
            "not_understood" => {
                // The record keeps the received result as its JSON text.
                assert_eq!(
                    x.result().to_string(),
                    text(context, &detail["text"]),
                    "{context}: raw result"
                );
            }
            _ => error_is(x),
        },
        other => panic!("{context}: outcome {other} on a written request"),
    }
}

fn walk(name: &'static str, record: &str) -> Walk {
    let (exchanges, _) = session(&transcript(name));
    let mut walk = Walk {
        name,
        exchanges,
        at: 3,
        now: 0,
    };
    for (index, raw) in record.lines().enumerate() {
        let context = format!("{name}.run.jsonl line {}", index + 1);
        let line = parse(&context, raw);
        let c = context.as_str();
        match text(c, &line["k"]) {
            "header" => {
                assert_eq!(
                    line["roles"],
                    json!([{"role": "main", "type": "supply@1", "source": "simulated",
                            "driver": null}]),
                    "{c}"
                );
                let opened = &walk.exchanges[1];
                assert_eq!(opened.params["instance"], "main", "{c}");
                assert_eq!(opened.result()["endpoints"][0]["type"], "supply@1", "{c}");
            }
            "safe_plan" => {
                let stored = &walk.exchanges[2];
                assert_eq!(line["revision"], stored.params["revision"], "{c}");
                assert_eq!(stored.result()["stored"], line["revision"], "{c}");
                assert_eq!(line["outcome"], "done", "{c}");
                let wire = &stored.params["plan"][0];
                assert_eq!(
                    line["plan"],
                    json!([{"channel": wire["channel"], "target": wire["target"],
                            "delay_ms": wire["delay_ms"], "grace_ms": wire["grace_ms"]}]),
                    "{c}"
                );
            }
            kind @ ("action" | "read") => {
                let Some(t) = line.get("t") else {
                    assert_eq!(line["outcome"], "refused", "{c}: no request without t");
                    continue;
                };
                walk.advance();
                let (start, end) = span(c, t);
                assert_eq!((start, end), (walk.now, walk.now), "{c}: t of the exchange");
                let key = if kind == "action" { "verb" } else { "reading" };
                let wanted = member(c, &line, key).to_owned();
                let x = walk.next(c);
                let xc = format!("{c} / {}", x.context);
                assert_eq!(x.method, "device.invoke", "{xc}");
                assert_eq!(x.params["verb"], Value::from(wanted), "{xc}");
                let args = line.get("args").cloned().unwrap_or_else(|| json!({}));
                assert_eq!(x.params["args"], args, "{xc}");
                let values = if kind == "read" {
                    line.get("values").cloned().unwrap_or_else(|| json!({}))
                } else {
                    json!({})
                };
                answer(&xc, &line, x, &values);
            }
            "wait" => {
                let (start, end) = span(c, &line["t"]);
                assert_eq!(start, walk.now, "{c}: a wait starts now");
                let x = walk.next(c);
                assert_eq!(x.method, "sim.advance", "{c} / {}", x.context);
                assert_eq!(x.params, json!({"to_ns": end}), "{c} / {}", x.context);
                assert_eq!(x.result()["delivered_through_ns"], end, "{c}");
                walk.now = end;
            }
            "safe" => {
                let (start, end) = span(c, &line["t"]);
                assert_eq!((start, end), (walk.now, walk.now), "{c}");
                let x = walk.next(c);
                assert_eq!(x.method, "device.safe", "{c} / {}", x.context);
                assert_eq!(line["outcome"], "done", "{c}");
                let wire: Vec<Value> = x.result()["channels"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|ch| json!({"channel": ch["channel"], "commanded": ch["commanded"]}))
                    .collect();
                assert_eq!(line["channels"], Value::from(wire), "{c}");
            }
            "enter" | "leave" | "verdict" | "end_state" | "fault" | "tail" => {
                object(c, &line);
            }
            other => panic!("{c}: line kind {other} not expected in this scenario"),
        }
    }
    walk
}

/// After the record's last line only the closing exchanges are left.
fn closes(walk: &Walk) {
    let rest: Vec<&str> = walk.exchanges[walk.at..]
        .iter()
        .map(|x| x.method.as_str())
        .collect();
    assert_eq!(rest, ["device.close", "shutdown"], "{}", walk.name);
}

#[test]
fn pass_tells_the_story_of_its_record() {
    closes(&walk("pass", TEXT_RUN_PASS));
}

#[test]
fn fail_current_tells_the_story_of_its_record() {
    closes(&walk("fail_current", TEXT_RUN_FAIL_CURRENT));
}

#[test]
fn fail_teardown_tells_the_story_of_its_record() {
    closes(&walk("fail_teardown", TEXT_RUN_FAIL_TEARDOWN));
}

#[test]
fn foreign_setpoint_tells_the_story_of_its_record_and_never_sends_on() {
    let walk = walk("foreign_setpoint", TEXT_RUN_FOREIGN_SETPOINT);
    closes(&walk);
    let verbs: Vec<String> = walk
        .exchanges
        .iter()
        .filter(|x| x.method == "device.invoke")
        .map(|x| x.params["verb"].to_string())
        .collect();
    assert_eq!(
        verbs,
        [r#""setpoint""#, r#""output""#, r#""off""#, r#""output""#]
    );
}

#[test]
fn no_verdict_tells_the_story_of_its_record() {
    closes(&walk("no_verdict", TEXT_RUN_NO_VERDICT));
}

#[test]
fn peer_faults_tells_the_story_of_its_record() {
    closes(&walk("peer_faults", TEXT_RUN_PEER_FAULTS));
}

#[test]
fn peer_faults_replies_with_the_raw_results_the_record_keeps() {
    let Some(raw) = TEXT_RAW_RESULTS.strip_prefix("hbs-lines 1 raw result\n") else {
        panic!("peer_faults_results.lines: format line");
    };
    let text = transcript("peer_faults").text;
    let results: Vec<&str> = raw.lines().collect();
    assert_eq!(results.len(), 2);
    for result in results {
        // Byte for byte as the reply's `result` member, the last member of its envelope.
        let reply = format!(r#""jsonrpc":"2.0","result":{result}}}"#);
        assert_eq!(text.matches(&reply).count(), 1, "{result}");
    }
}

#[test]
fn sim_lost_ends_with_the_request_whose_reply_the_record_lost() {
    let walk = walk("sim_lost", TEXT_RUN_SIM_LOST);
    assert_eq!(
        walk.at,
        walk.exchanges.len(),
        "no request after the lost one"
    );
    let (_, exit) = session(&transcript("sim_lost"));
    assert_eq!(exit, Some(1));
}
