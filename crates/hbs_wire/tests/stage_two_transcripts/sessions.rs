//! The sessions of `fixtures/s2/transcripts/` and `fixtures/s2/demo/transcripts/` on their own:
//! bytes, sides, exchanges, the fixed members of the simulation session, credit and sequence
//! numbers, the virtual stamps of the simulator, the errors, the type-set digest, and the faults
//! `stream_faults` and `sim_streams` are written for (`hbs_wire.md` 20).

use super::data::{
    Exchange, HEADER, Line, Msg, Session, Side, TYPE_FILES_ECU_A, TYPE_FILES_RIG_A, TYPES_ECU_A,
    TYPES_RIG_A, exchanges, read, session, sessions,
};
use super::shapes::{Found, body};
use crate::support::{number, text};
use hbs_record::fixtures::TEXT_RAW_ITEMS_STREAM_FAULTS;
use hbs_wire::device::ErrorKind;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The endpoint the simulator opens for a role (`hbs_sim.md` 13.7 and 21.2, `demo-pack.md`):
/// the twin's groups and ratings, and a channel that is the endpoint id when the type has no
/// channels (`per_channel = false`, S2-C decisions 34 item 1).
fn endpoint(role: &str) -> Value {
    match role {
        "main" => json!({"id": "twin", "type": "supply@1",
            "groups": ["protection", "watchdog", "remote_sense"], "channels": ["1"],
            "ratings": {"items": [{"kind": "voltage", "max": {"value": "30", "unit": "V"}},
                                  {"kind": "current", "max": {"value": "5", "unit": "A"}}]}}),
        "ign" => json!({"id": "twin", "type": "relay@1", "groups": ["readback", "pulse"],
            "channels": ["1"], "ratings": {}}),
        "probe" => json!({"id": "twin", "type": "debugger@1", "groups": ["flash", "symbols"],
            "channels": ["twin"], "ratings": {}}),
        "uart" => json!({"id": "twin", "type": "console@1", "groups": [], "channels": ["twin"],
            "ratings": {}}),
        "bus" => json!({"id": "twin", "type": "can@1", "groups": [], "channels": ["twin"],
            "ratings": {}}),
        "cooler" => json!({"id": "twin", "type": "demo.fan@1", "groups": [],
            "channels": ["twin"],
            "ratings": {"items": [{"kind": "speed", "max": {"value": "5000", "unit": "rpm"}}]}}),
        other => panic!("no role {other} in the stage-2 sessions"),
    }
}

/// The safe verb of a role's type, `None` for a position that sends nothing (`leave`).
fn safe_target(role: &str) -> Option<&'static str> {
    match role {
        "main" => Some("off"),
        "ign" => Some("open"),
        "uart" => Some("close"),
        "bus" => Some("bus_off"),
        "cooler" => Some("stop"),
        "probe" => None,
        other => panic!("no role {other}"),
    }
}

/// The declared origin of the event readings the twins send (`origin` of the type files).
fn event_origin(stream: &str) -> &'static str {
    match stream {
        "line" | "frame" | "log" | "alarm" => "measured",
        other => panic!("no stream {other} in the stage-2 sessions"),
    }
}

fn host_sessions() -> Vec<Session> {
    sessions()
        .into_iter()
        .filter(|s| s.side != Side::Driven)
        .collect()
}

/// The opened channel of each device id, from the open answers.
fn devices(all: &[Exchange]) -> BTreeMap<String, (String, String)> {
    let mut out = BTreeMap::new();
    for x in all.iter().filter(|x| x.method == "device.open") {
        let r = x.result();
        let device = text(&x.context, &r["device"]).to_owned();
        let instance = text(&x.context, &x.params["instance"]).to_owned();
        let channel = text(&x.context, &r["endpoints"][0]["channels"][0]).to_owned();
        out.insert(device, (instance, channel));
    }
    out
}

fn opened<'a>(
    devices: &'a BTreeMap<String, (String, String)>,
    context: &str,
    device: &Value,
) -> &'a (String, String) {
    let id = text(context, device);
    match devices.get(id) {
        Some(entry) => entry,
        None => panic!("{context}: device {id} was not opened"),
    }
}

// Slips: a CR, a tab, a BOM, a blank line, a trailing space, a missing final LF, a line count or
// format line that differs from the table of section 20.1, a mask `*` outside the two versions.
#[test]
fn every_stage_two_transcript_is_lf_ascii_without_bom_tab_or_blank_line() {
    for s in sessions() {
        let file = &s.file;
        let bytes = file.text.as_bytes();
        assert!(bytes.is_ascii(), "{}: not ASCII", file.name);
        assert!(!bytes.contains(&b'\r'), "{}: CR", file.name);
        assert!(!bytes.contains(&b'\t'), "{}: tab", file.name);
        assert!(file.text.ends_with('\n'), "{}: no final LF", file.name);
        assert!(!file.text.contains("\n\n"), "{}: blank line", file.name);
        assert!(!file.text.contains(" \n"), "{}: trailing space", file.name);
        assert_eq!(
            file.text.lines().count(),
            file.lines,
            "{}: lines",
            file.name
        );
        assert!(file.text.starts_with(HEADER), "{}: format line", file.name);
        // The mask stands only where `mask_transcript_line` writes it (`hbs_wire.md` 9.3).
        assert_eq!(file.text.matches("\"*\"").count(), 2, "{}", file.name);
        assert_eq!(
            file.text.matches(r#""version":"*""#).count(),
            2,
            "{}",
            file.name
        );
    }
}

// Slips: a second request while one is outstanding, a skipped or repeated id, a reply on the
// wrong id, a notification of the wrong side or outside an exchange, a session that ends with
// an unanswered request other than the one `stream_faults` leaves (20.2).
#[test]
fn one_exchange_is_outstanding_and_every_request_but_one_has_its_reply() {
    for s in sessions() {
        let all = exchanges(&s);
        let unanswered: Vec<&Exchange> = all.iter().filter(|x| x.reply.is_none()).collect();
        if s.file.name == "stream_faults" {
            assert_eq!(unanswered.len(), 1, "stream_faults");
            let last = &all[all.len() - 1];
            assert!(
                last.reply.is_none(),
                "stream_faults: the unanswered one is the last"
            );
            assert_eq!(last.method, "sim.advance", "stream_faults");
        } else {
            assert!(
                unanswered.is_empty(),
                "{}: a request without reply",
                s.file.name
            );
        }
        for x in &all {
            for (method, _) in &x.before {
                assert!(
                    method == "device.event" || (method == "log" && s.side == Side::Replay),
                    "{}: {method} from the adapter (the simulator sends only device.event)",
                    x.context
                );
            }
            assert!(
                x.credits.is_empty() || s.side == Side::Driven,
                "{}: a host credit before a reply",
                x.context
            );
        }
    }
}

// Slips: a session that does not start with initialize, the opens and the stored plans in the
// order of the record, or does not end with the closes in open order and shutdown (the host
// sessions), or a method the session shape does not use.
#[test]
fn a_host_session_opens_stores_the_plans_tests_safes_and_closes() {
    for s in host_sessions() {
        let all = exchanges(&s);
        let methods: Vec<&str> = all.iter().map(|x| x.method.as_str()).collect();
        let n = s.roles.len();
        assert_eq!(methods[0], "initialize", "{}", s.file.name);
        assert!(
            methods[1..=n].iter().all(|m| *m == "device.open"),
            "{}",
            s.file.name
        );
        let opened: Vec<&str> = all[1..=n]
            .iter()
            .map(|x| text(&x.context, &x.params["instance"]))
            .collect();
        assert_eq!(opened, s.roles, "{}: open order", s.file.name);
        assert!(
            methods[n + 1..=2 * n]
                .iter()
                .all(|m| *m == "device.safe_plan"),
            "{}",
            s.file.name
        );
        let body = &methods[2 * n + 1..];
        for method in body {
            assert!(
                [
                    "device.invoke",
                    "sim.advance",
                    "device.subscribe",
                    "device.mark",
                    "device.safe",
                    "device.close",
                    "shutdown"
                ]
                .contains(method),
                "{}: {method}",
                s.file.name
            );
        }
        if s.side == Side::Replay {
            // The host stops using the port after the fault (`hbs_cli.md` 6.6 2).
            assert_eq!(methods.last(), Some(&"sim.advance"), "{}", s.file.name);
            assert!(!methods.contains(&"device.close"), "{}", s.file.name);
            continue;
        }
        let tail = &all[all.len() - n - 1..];
        let closed: Vec<&str> = tail[..n]
            .iter()
            .map(|x| {
                assert_eq!(x.method, "device.close", "{}", x.context);
                text(&x.context, &x.params["device"])
            })
            .collect();
        let expected: Vec<String> = (1..=n).map(|k| format!("d{k}")).collect();
        assert_eq!(closed, expected, "{}: closes in open order", s.file.name);
        assert_eq!(tail[n].method, "shutdown", "{}", s.file.name);
    }
}

// Slips: a member of the simulation session that differs from `hbs_wire.md` 7 as widened by
// 17.3 and `hbs_sim.md` 21.2: the initialize members and digest, an open request or answer, a
// device number out of open order, a group, rating or channel of a twin, a stored plan that is
// not the role's safe verb on its opened channel, a call serial out of order, a deadline, a
// subscribe that is not on the opened channel or not with credit 1 from the host.
#[test]
fn the_simulation_session_has_its_fixed_members() {
    for s in sessions() {
        let all = exchanges(&s);
        let devices = devices(&all);
        let mut call = 0;
        let mut k = 0;
        for x in &all {
            let p = &x.params;
            let c = &x.context;
            match x.method.as_str() {
                "initialize" => {
                    assert_eq!(
                        *p,
                        json!({"protocol": 1, "host": {"name": "hbs", "version": "*"},
                               "manifest_sha256": s.manifest}),
                        "{c}"
                    );
                    assert_eq!(
                        *x.result(),
                        json!({"protocol": 1, "adapter": {"name": "hbs-sim", "version": "*"},
                               "manifest_sha256": s.manifest}),
                        "{c}"
                    );
                }
                "device.open" => {
                    k += 1;
                    let role = text(c, &p["instance"]);
                    assert_eq!(
                        *p,
                        json!({"instance": role, "driver": "sim", "address": format!("sim:{role}"),
                               "settings": {}, "mode": "normal", "deadline_ms": 5000}),
                        "{c}"
                    );
                    assert_eq!(
                        *x.result(),
                        json!({"device": format!("d{k}"), "identity": null,
                               "endpoints": [endpoint(role)], "sent": []}),
                        "{c}"
                    );
                }
                "device.safe_plan" => {
                    let (role, channel) = opened(&devices, c, &p["device"]);
                    let plan = match safe_target(role) {
                        Some(target) => json!([{"endpoint": "twin", "channel": channel,
                            "target": target, "delay_ms": 0, "grace_ms": 0}]),
                        None => json!([]),
                    };
                    assert_eq!(
                        *p,
                        json!({"device": p["device"], "revision": 1, "plan": plan}),
                        "{c}"
                    );
                    assert_eq!(*x.result(), json!({"stored": 1}), "{c}");
                }
                "device.invoke" => {
                    call += 1;
                    let (_, channel) = opened(&devices, c, &p["device"]);
                    assert_eq!(p["endpoint"], "twin", "{c}");
                    assert_eq!(p["channel"], channel.as_str(), "{c}");
                    assert_eq!(text(c, &p["call"]), format!("c{call}"), "{c}: call serial");
                    assert_eq!(p["deadline_ms"], 5000, "{c}");
                    assert!(p["args"].is_object(), "{c}");
                    if x.reply.is_some() {
                        assert_eq!(x.result()["outcome"], "done", "{c}");
                    }
                }
                "device.safe" => {
                    let (_, channel) = opened(&devices, c, &p["device"]);
                    assert_eq!(
                        *p,
                        json!({"device": p["device"], "deadline_ms": 5000}),
                        "{c}"
                    );
                    assert_eq!(
                        *x.result(),
                        json!({"channels": [{"endpoint": "twin", "channel": channel,
                                             "commanded": true}]}),
                        "{c}"
                    );
                }
                "device.subscribe" => {
                    let (_, channel) = opened(&devices, c, &p["device"]);
                    assert_eq!(p["endpoint"], "twin", "{c}");
                    assert_eq!(p["channel"], channel.as_str(), "{c}");
                    assert_eq!(p["credit"], 1, "{c}: STREAM_CREDIT");
                }
                "device.close" => {
                    let _ = opened(&devices, c, &p["device"]);
                    assert_eq!(*x.result(), json!({}), "{c}");
                }
                "shutdown" => {
                    assert_eq!(*p, json!({}), "{c}");
                    assert_eq!(*x.result(), json!({}), "{c}");
                }
                "device.mark" | "sim.advance" => {}
                other => panic!("{c}: {other} in a session"),
            }
        }
        let mut got: Vec<&str> = devices.values().map(|(role, _)| role.as_str()).collect();
        got.sort_unstable();
        let mut expected: Vec<&str> = s.roles.to_vec();
        expected.sort_unstable();
        assert_eq!(got, expected, "{}: opened roles", s.file.name);
    }
}

// Slips: `hbs.exe` sends no credit, a credit of another size, a credit for another
// subscription or out of the order of the messages, a credit for the unknown subscription of
// `stream_faults`, or its next request before the credit (B8, `hbs_cli.md` 21.3 7).
#[test]
fn the_host_returns_one_credit_per_message_before_its_next_request() {
    for s in host_sessions() {
        let mut known: BTreeSet<String> = BTreeSet::new();
        let mut owed: VecDeque<String> = VecDeque::new();
        let mut pending: Option<(String, String)> = None;
        let mut credits = 0;
        for line in read(&s.file, HEADER) {
            let c = &line.context;
            match &line.msg {
                Msg::Request { method, id, .. } => {
                    assert!(
                        owed.is_empty(),
                        "{c}: a request before the credits {owed:?}"
                    );
                    pending = Some((id.clone(), method.clone()));
                }
                Msg::Reply { id, body } => {
                    if let Some((open, method)) = pending.take() {
                        assert_eq!(*id, open, "{c}");
                        if method == "device.subscribe"
                            && let Some(sub) = body["result"]["subscription"].as_str()
                        {
                            known.insert(sub.to_owned());
                        }
                    }
                }
                Msg::Note { method, params } if method == "device.event" => {
                    let sub = text(c, &params["subscription"]);
                    if known.contains(sub) {
                        owed.push_back(sub.to_owned());
                    } else {
                        assert_eq!(
                            (s.file.name, sub),
                            ("stream_faults", "u3"),
                            "{c}: a message of a subscription the host never got"
                        );
                    }
                }
                Msg::Note { method, params } if method == "device.credit" => {
                    credits += 1;
                    let Some(next) = owed.pop_front() else {
                        panic!("{c}: a credit no message asked for");
                    };
                    assert_eq!(*params, json!({"subscription": next, "credit": 1}), "{c}");
                }
                Msg::Note { .. } => {}
            }
        }
        assert!(
            owed.is_empty(),
            "{}: credits never sent {owed:?}",
            s.file.name
        );
        let events = s.file.text.matches("\"device.event\"").count();
        let unknown = usize::from(s.file.name == "stream_faults");
        assert_eq!(credits, events - unknown, "{}", s.file.name);
    }
}

fn subscription_of_reply(x: &Exchange) -> Option<String> {
    if x.method != "device.subscribe" || x.error().is_some() {
        return None;
    }
    x.result()["subscription"].as_str().map(str::to_owned)
}

// Slips: an adapter message on a subscription with no credit left (B6), a sequence number that
// skips or repeats where the simulator writes the message (B10), a different gap in
// `stream_faults`, a subscription id that repeats or skips after a refused subscribe (B2,
// `hbs_sim.md` 21.2 `u<k>`).
#[test]
fn the_adapter_sends_within_credit_and_counts_each_subscription_from_one() {
    for s in sessions() {
        let mut credit: BTreeMap<String, u64> = BTreeMap::new();
        let mut seqs: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        let mut ids: Vec<String> = Vec::new();
        let mut pending: Option<(String, Value)> = None;
        for line in read(&s.file, HEADER) {
            let c = &line.context;
            match &line.msg {
                Msg::Request { method, params, .. } => {
                    pending = Some((method.clone(), params.clone()));
                }
                Msg::Reply { body, .. } => {
                    if let Some((method, params)) = pending.take()
                        && method == "device.subscribe"
                        && let Some(sub) = body["result"]["subscription"].as_str()
                    {
                        credit.insert(sub.to_owned(), number(c, &params["credit"]));
                        ids.push(sub.to_owned());
                    }
                }
                Msg::Note { method, params } if method == "device.credit" => {
                    let sub = text(c, &params["subscription"]);
                    if let Some(left) = credit.get_mut(sub) {
                        *left += number(c, &params["credit"]);
                    }
                }
                Msg::Note { method, params } if method == "device.event" => {
                    let sub = text(c, &params["subscription"]);
                    let seq = number(c, &params["seq"]);
                    match credit.get_mut(sub) {
                        Some(left) => {
                            assert!(*left > 0, "{c}: a message without credit on {sub}");
                            *left -= 1;
                            seqs.entry(sub.to_owned()).or_default().push(seq);
                        }
                        None => assert_eq!(
                            (s.file.name, sub, seq),
                            ("stream_faults", "u3", 1),
                            "{c}: a message of an unknown subscription"
                        ),
                    }
                }
                Msg::Note { .. } => {}
            }
        }
        let expected_ids: Vec<String> = (1..=ids.len()).map(|k| format!("u{k}")).collect();
        assert_eq!(ids, expected_ids, "{}: subscription ids", s.file.name);
        for (sub, got) in &seqs {
            let expected: Vec<u64> = if s.file.name == "stream_faults" && sub == "u1" {
                vec![1, 3, 4]
            } else {
                (1..=got.len() as u64).collect()
            };
            assert_eq!(*got, expected, "{}: seq of {sub}", s.file.name);
        }
    }
    // The subscriptions that answered `done` in each session.
    for (name, expected) in [
        ("s1_boot", vec!["u1"]),
        ("s2_flash", vec![]),
        ("s3_cycle", vec!["u1", "u2"]),
        ("suite", vec!["u1", "u2"]),
        ("stream_faults", vec!["u1", "u2"]),
        ("pair", vec![]),
        ("sim_streams", vec!["u1", "u2"]),
        ("demo_fan", vec!["u1"]),
    ] {
        let got: Vec<String> = exchanges(&session(name))
            .iter()
            .filter_map(subscription_of_reply)
            .collect();
        assert_eq!(got, expected, "{name}");
    }
}

// Slips: a time the simulator stamps on another clock or at another instant than its virtual
// now (`hbs_wire.md` 6 rule 4, 6.1 V1 and V2), an item with another origin than the reading
// declares, an event message without its watermark or with a watermark other than its instant
// (B15, `hbs_sim.md` 21.2), an early stop without a message at that instant or an answer above
// `to_ns` or not above now (V3), a host request for no time at all (`hbs_wire.md` 6 rule 2).
#[test]
fn what_the_simulator_sends_is_stamped_on_the_virtual_clock() {
    for s in sessions().into_iter().filter(|s| s.side != Side::Replay) {
        let all = exchanges(&s);
        let streams: BTreeMap<String, String> = all
            .iter()
            .filter_map(|x| {
                subscription_of_reply(x)
                    .map(|sub| (sub, text(&x.context, &x.params["stream"]).to_owned()))
            })
            .collect();
        let mut now = 0;
        for x in &all {
            let c = &x.context;
            let instant = if x.method == "sim.advance" {
                let to = number(c, &x.params["to_ns"]);
                assert!(to > now, "{c}: an advance for no time");
                let answer = number(c, &x.result()["delivered_through_ns"]);
                assert!(now < answer && answer <= to, "{c}: answer {answer}");
                if answer < to {
                    assert!(
                        !x.events().is_empty(),
                        "{c}: an early stop without a message"
                    );
                }
                answer
            } else {
                now
            };
            for params in x.events() {
                assert_eq!(params["through_ns"], instant, "{c}: watermark");
                assert_eq!(params["clock"], "virtual", "{c}");
                let stream = &streams[text(c, &params["subscription"])];
                let Some(items) = params["items"].as_array() else {
                    panic!("{c}: items");
                };
                assert!(
                    !items.is_empty(),
                    "{c}: the simulator sends a message with items"
                );
                for item in items {
                    assert_eq!(item["t"], json!([instant, instant]), "{c}");
                    assert_eq!(item["clock"], "virtual", "{c}");
                    assert_eq!(item["origin"], event_origin(stream), "{c}");
                }
            }
            now = instant;
            if let Some(result) = x.reply.as_ref().and_then(|r| r.get("result")) {
                if let Some(values) = result.get("values").and_then(Value::as_object) {
                    for value in values.values() {
                        assert_eq!(value["t"], json!([now, now]), "{c}");
                        assert_eq!(value["clock"], "virtual", "{c}");
                    }
                }
                if x.method == "device.mark" {
                    assert_eq!(result["t"], json!([now, now]), "{c}");
                    assert_eq!(result["clock"], "virtual", "{c}");
                }
            }
        }
    }
}

// Slips: an advance that stops early at another instant or for another wait than the plan and
// the model give, a stop the simulator would not make (no message at that instant), or a
// missing stop. Each target is the engine's `WaitUntil` (`hbs_engine.md` 4.1, 16.3): the next
// sample instant, the end of a window or of a `wait`; each answer is the instant a subscribed
// stream gets its item (V3).
#[test]
fn every_early_stop_is_the_one_the_plan_and_the_model_give() {
    let ms = 1_000_000_u64;
    for s in sessions() {
        let stops: Vec<(u64, u64)> = exchanges(&s)
            .iter()
            .filter(|x| x.method == "sim.advance" && x.reply.is_some())
            .map(|x| {
                (
                    number(&x.context, &x.params["to_ns"]),
                    number(&x.context, &x.result()["delivered_through_ns"]),
                )
            })
            .filter(|(to, answer)| answer < to)
            .collect();
        let expected: Vec<(u64, u64)> = match s.file.name {
            // `M8`'s frame at 100 ms before the first sample of the delayed window at 200 ms;
            // the banner of the second ignition inside `wait 1 s` from 2 s.
            "suite" => vec![(200 * ms, 100 * ms), (3000 * ms, 2300 * ms)],
            // The frame 0x123 100 ms after each `psu.on`, inside `within 500 ms` from it.
            "s3_cycle" => vec![
                (600 * ms, 200 * ms),
                (1700 * ms, 1300 * ms),
                (6800 * ms, 6400 * ms),
            ],
            // The item of a weak origin at 3.2 s inside `within 0 s .. 500 ms` from 3 s.
            "stream_faults" => vec![(3500 * ms, 3200 * ms)],
            // The alarm 200 ms after `cooler.start` at 1 s, inside `within 1 s`.
            "demo_fan" => vec![(2000 * ms, 1200 * ms)],
            // The two banners, 300 ms after each `ign.close`.
            "sim_streams" => vec![(1000 * ms, 300 * ms), (1000 * ms, 600 * ms)],
            _ => vec![],
        };
        assert_eq!(stops, expected, "{}", s.file.name);
    }
}

fn errors(s: &Session) -> Vec<(String, String, Option<String>)> {
    exchanges(s)
        .iter()
        .filter_map(|x| {
            let error = x.error()?;
            let kind = text(&x.context, &error["data"]["kind"]);
            let Some(known) = ErrorKind::parse(kind) else {
                panic!("{}: kind {kind} outside the table", x.context);
            };
            assert_eq!(error["code"], known.code(), "{}", x.context);
            assert_eq!(error["message"], kind, "{}", x.context);
            let detail = error["data"]
                .get("detail")
                .map(|d| text(&x.context, d).to_owned());
            Some((x.method.clone(), kind.to_owned(), detail))
        })
        .collect()
}

// Slips: an error in a session of the real simulator that `hbs_sim.md` 22 does not give, an
// error object whose code or message is not its kind's, a `detail` on `unsupported`, a refusal
// of `stream_faults` other than the two annex C 1 asks for.
#[test]
fn errors_stand_only_where_the_session_is_written_for_them() {
    for s in sessions() {
        let got = errors(&s);
        let expected: Vec<(&str, &str, Option<&str>)> = match s.file.name {
            "stream_faults" => vec![
                ("device.subscribe", "rejected", Some("subscription refused")),
                ("device.mark", "rejected", Some("mark refused")),
            ],
            "sim_streams" => vec![
                (
                    "device.subscribe",
                    "rejected",
                    Some("stream line of d3 already has subscription u1"),
                ),
                ("device.subscribe", "unsupported", None),
                (
                    "device.mark",
                    "rejected",
                    Some("subscription u1 is not live"),
                ),
            ],
            _ => vec![],
        };
        let got: Vec<(&str, &str, Option<&str>)> = got
            .iter()
            .map(|(m, k, d)| (m.as_str(), k.as_str(), d.as_deref()))
            .collect();
        assert_eq!(got, expected, "{}", s.file.name);
    }
}

// Slips: a session that cites another type-set digest than the one of the type files its run
// gives the simulator, or a hashed text that names other files than the record's header
// (`hbs_cli.md` 20.8: the header's `type` inputs are those files).
#[test]
fn every_initialize_cites_the_type_set_digest_of_its_run() {
    for s in sessions() {
        assert_eq!(
            s.file
                .text
                .matches(&format!("\"manifest_sha256\":\"{}\"", s.manifest))
                .count(),
            2,
            "{}",
            s.file.name
        );
        let Some(record) = s.record else { continue };
        let Some(header) = record.lines().next() else {
            panic!("{}: an empty record", s.file.name);
        };
        let header: Value = crate::support::parse(s.file.name, header);
        let Some(inputs) = header["inputs"].as_array() else {
            panic!("{}: header inputs", s.file.name);
        };
        let mut types: Vec<&str> = inputs
            .iter()
            .filter(|input| input["kind"] == "type")
            .map(|input| text(s.file.name, &input["in"]))
            .collect();
        types.sort_unstable();
        let hashed: &[(&str, &str)] = match s.manifest {
            TYPES_RIG_A => &TYPE_FILES_RIG_A,
            TYPES_ECU_A => &TYPE_FILES_ECU_A,
            other => panic!("{}: digest {other}", s.file.name),
        };
        let mut named: Vec<&str> = hashed.iter().map(|(_, digest)| *digest).collect();
        named.sort_unstable();
        assert_eq!(types, named, "{}: type files", s.file.name);
        let mut ids: Vec<&str> = hashed.iter().map(|(id, _)| *id).collect();
        let sorted = {
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            sorted
        };
        assert_eq!(ids, sorted, "{}: hashed lines sorted by bytes", s.file.name);
        ids.dedup();
        assert_eq!(ids.len(), hashed.len(), "{}", s.file.name);
    }
}

// Slips: a session line with a member out of the table order, a missing member, or an unknown
// member or spelling other than the one line of `stream_faults` whose items are written not to
// be understood (21.3 4 of `hbs_cli.md`).
#[test]
fn every_session_line_follows_the_member_tables() {
    for s in sessions() {
        let mut methods: BTreeMap<String, String> = BTreeMap::new();
        let mut unusual: Vec<(usize, Found)> = Vec::new();
        for line in read(&s.file, HEADER) {
            let found = match &line.msg {
                Msg::Request { id, method, params } => {
                    methods.insert(id.clone(), method.clone());
                    body(&line.context, method, false, params)
                }
                Msg::Reply { id, body: reply } => body(&line.context, &methods[id], true, reply),
                Msg::Note { method, params } => body(&line.context, method, false, params),
            };
            if found != Found::default() {
                unusual.push((line.number, found));
            }
        }
        if s.file.name == "stream_faults" {
            assert_eq!(unusual.len(), 1, "stream_faults: {unusual:?}");
            let (_, found) = &unusual[0];
            assert_eq!(found.unknown, ["items.0.note"], "stream_faults");
            assert_eq!(
                found.spellings,
                [("items.1.origin".to_owned(), "estimated".to_owned())],
                "stream_faults"
            );
        } else {
            assert!(unusual.is_empty(), "{}: {unusual:?}", s.file.name);
        }
    }
}

fn exchange_with_events<'a>(all: &'a [Exchange], sub: &str) -> Vec<(&'a Exchange, &'a Value)> {
    all.iter()
        .flat_map(|x| x.events().into_iter().map(move |e| (x, e)))
        .filter(|(_, e)| e["subscription"] == sub)
        .collect()
}

// Slips: `stream_faults` without one of the faults of annex C 1 as `hbs_record.md` 16.3 and the
// record place them: the item the flush of the first barrier brings (B13), the gap (B12) and a
// `log`, the three items not understood exactly as `stream_faults_raw.lines` holds them with a
// watermark on the adapter's clock (B16), the item of a weak origin inside the sixth window, the
// message of a subscription the host never got as the last line (B9).
#[test]
fn stream_faults_holds_the_faults_of_annex_c_1() {
    let s = session("stream_faults");
    let all = exchanges(&s);
    let u1 = exchange_with_events(&all, "u1");
    assert_eq!(u1.len(), 3);
    let (flush, first) = u1[0];
    assert_eq!(flush.method, "device.mark");
    assert_eq!(first["seq"], 1);
    assert_eq!(
        flush.result()["mark_seq"],
        1,
        "the barrier counts the flushed message"
    );
    let (gap, third) = u1[1];
    assert_eq!(third["seq"], 3);
    assert!(
        gap.before
            .iter()
            .any(|(method, params)| method == "log" && params["level"] == "warn"),
        "a log message"
    );
    let (weak, fourth) = u1[2];
    assert_eq!(weak.method, "sim.advance");
    assert_eq!(fourth["items"][0]["origin"], "commanded_unconfirmed");
    assert_eq!(fourth["items"][0]["data"]["text"]["value"], "QUIET");
    assert_eq!(weak.result()["delivered_through_ns"], 3_200_000_000_u64);
    let u2 = exchange_with_events(&all, "u2");
    assert_eq!(u2.len(), 1);
    let (_, raw) = u2[0];
    assert_eq!(raw["through_ns"], 3_000_000_000_u64);
    assert_eq!(raw["clock"], "adapter");
    let Some(items) = raw["items"].as_array() else {
        panic!("items");
    };
    let written: Vec<String> = items.iter().map(Value::to_string).collect();
    let Some(listed) = TEXT_RAW_ITEMS_STREAM_FAULTS.strip_prefix("hbs-lines 1 raw item\n") else {
        panic!("raw items: format line");
    };
    let listed: Vec<&str> = listed.lines().collect();
    assert_eq!(written, listed, "the items not understood, byte for byte");
    let lines: Vec<Line> = read(&s.file, HEADER);
    let Some(last) = lines.last() else {
        panic!("no lines");
    };
    let Msg::Note { method, params } = &last.msg else {
        panic!("{}: the last line is not a notification", last.context);
    };
    assert_eq!(method, "device.event");
    assert_eq!(params["subscription"], "u3");
    assert!(!last.down);
}

// Slips: `sim_streams` without the cases of plan 1.3 as `hbs_sim.md` 20.1 and 21.2 answer them:
// a mark with nothing pending answered at once (B11), an early stop (V3), the simulator that
// writes a message before the credit it needs or answers the advance before that message (V4),
// a credit for an unknown subscription that changes anything, a refused subscribe that takes a
// number, a mark of a closed device's subscription that is not refused (B3).
#[test]
fn sim_streams_waits_for_the_credit_inside_the_advance() {
    let s = session("sim_streams");
    let all = exchanges(&s);
    for x in all.iter().filter(|x| x.method == "device.mark") {
        assert!(x.before.is_empty(), "{}: nothing pending", x.context);
    }
    let advances: Vec<&Exchange> = all.iter().filter(|x| x.method == "sim.advance").collect();
    let answers: Vec<u64> = advances
        .iter()
        .map(|x| number(&x.context, &x.result()["delivered_through_ns"]))
        .collect();
    assert_eq!(answers, [300_000_000, 600_000_000, 1_000_000_000]);
    let waiting = advances[1];
    assert_eq!(
        waiting.credits,
        [
            json!({"subscription": "u9", "credit": 1}),
            json!({"subscription": "u1", "credit": 1})
        ],
        "the two credits come while the advance waits"
    );
    // On the lines: nothing of the adapter between the request and the second credit.
    let lines = read(&s.file, HEADER);
    let Some(at) = lines.iter().position(|l| l.context == waiting.context) else {
        panic!("the waiting advance");
    };
    assert!(
        lines[at + 1].down && lines[at + 2].down,
        "two `> ` lines first"
    );
    assert!(
        !lines[at + 3].down && !lines[at + 4].down,
        "then the message and the reply"
    );
    let after_close = all.iter().skip_while(|x| x.method != "device.close").nth(1);
    let Some(mark) = after_close else {
        panic!("a request after the close");
    };
    assert_eq!(mark.method, "device.mark");
    assert!(
        mark.error().is_some(),
        "the subscription ended with its device"
    );
}
