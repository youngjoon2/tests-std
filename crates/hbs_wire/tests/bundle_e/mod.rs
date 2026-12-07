//! Contract change P3-C2 (ADR 0061; `hbs_wire.md`, "P3-C2"): the hand bytes of bundle E checked
//! against the rules they were written from (fixtures rule 8: two hand forms of one thing are
//! compared early). The transcripts keep the safety order of ADR 0061 decision 6, and every body
//! of `variants.lines` has the members of the contract's tables in their order. The codec of
//! package P3-N3W against the same bytes is `codec`.

mod codec;

use serde_json::{Map, Value};

const SIM: &str = include_str!("../../../../fixtures/s15/bundle_e/session.transcript");
const BENCH: &str = include_str!("../../../../fixtures/s15/bundle_e/bench.transcript");
const VARIANTS: &str = include_str!("../../../../fixtures/s15/bundle_e/variants.lines");

/// The messages of a transcript, in order, with their direction (`>` host to adapter).
fn messages(transcript: &str) -> Vec<(char, Map<String, Value>)> {
    let mut lines = transcript.lines();
    let head = lines.next().unwrap_or_default();
    assert!(head.starts_with("hbs-transcript 1 bundle E"), "{head}");
    lines
        .map(|line| {
            let (direction, json) = line
                .split_once(' ')
                .unwrap_or_else(|| panic!("a line without a direction: {line}"));
            let direction = match direction {
                ">" => '>',
                "<" => '<',
                other => panic!("no direction `{other}`: {line}"),
            };
            match serde_json::from_str::<Value>(json) {
                Ok(Value::Object(object)) => (direction, object),
                other => panic!("not a JSON object ({other:?}): {line}"),
            }
        })
        .collect()
}

fn text<'a>(object: &'a Map<String, Value>, key: &str) -> &'a str {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("no text `{key}` in {object:?}"))
}

fn object<'a>(object: &'a Map<String, Value>, key: &str) -> &'a Map<String, Value> {
    object
        .get(key)
        .and_then(Value::as_object)
        .unwrap_or_else(|| panic!("no object `{key}` in {object:?}"))
}

fn keys(object: &Map<String, Value>) -> Vec<&str> {
    object.keys().map(String::as_str).collect()
}

/// A session id is the engine's serial text `r<n>`: `r`, then a number without a leading zero.
fn is_serial(id: &str) -> bool {
    id.strip_prefix('r').is_some_and(|number| {
        !number.is_empty() && !number.starts_with('0') && number.bytes().all(|b| b.is_ascii_digit())
    })
}

/// The plan entries of a `device.safe_plan` request whose reply said `stored`, by device, kept
/// as the device's stored plan.
struct Plans {
    /// The request id and the plan of a plan sent and not yet answered.
    pending: Vec<(String, StoredPlan)>,
    stored: Vec<StoredPlan>,
}

/// (device, revision, entries) of one plan.
type StoredPlan = (String, u64, Vec<Map<String, Value>>);

impl Plans {
    fn current(&self, device: &str) -> Option<&StoredPlan> {
        self.stored.iter().rev().find(|(of, _, _)| of == device)
    }
}

/// Every session a transcript starts is in its device's stored plan, by its id and declared name,
/// before the start is sent: the plan was stored, and the reply said so, first (ADR 0061 decision
/// 6). In every stored plan the session entries stand before the verb entries (sessions are
/// stopped first), revisions go up by one, and a session whose stop was answered with an ended
/// state is gone from the next plan. Every session a safe's reply answers was in the stored plan.
/// Catches a hand transcript that starts a session before its stop is stored, a plan that stops a
/// channel before a session, and a stale entry.
#[test]
fn the_transcripts_store_each_session_s_stop_before_its_start() {
    for transcript in [SIM, BENCH] {
        let mut plans = Plans {
            pending: Vec::new(),
            stored: Vec::new(),
        };
        let mut requests: Vec<(String, Map<String, Value>)> = Vec::new();
        let mut ended: Vec<String> = Vec::new();
        let mut started = 0;
        for (direction, message) in messages(transcript) {
            if direction == '>' {
                let method = text(&message, "method").to_owned();
                let params = object(&message, "params").clone();
                let id = text(&message, "id").to_owned();
                if method == "device.safe_plan" {
                    let entries: Vec<Map<String, Value>> = params["plan"]
                        .as_array()
                        .map(|entries| {
                            entries
                                .iter()
                                .filter_map(|entry| entry.as_object().cloned())
                                .collect()
                        })
                        .unwrap_or_default();
                    let device = text(&params, "device").to_owned();
                    let revision = params["revision"].as_u64().unwrap_or_default();
                    let before = plans.current(&device).map_or(0, |(_, at, _)| *at);
                    assert_eq!(revision, before + 1, "{params:?}");
                    let first_verb = entries
                        .iter()
                        .position(|entry| !entry.contains_key("session_id"))
                        .unwrap_or(entries.len());
                    assert!(
                        entries[first_verb..]
                            .iter()
                            .all(|entry| !entry.contains_key("session_id")),
                        "a session entry after a verb entry: {params:?}"
                    );
                    for entry in &entries {
                        if let Some(Value::String(session)) = entry.get("session_id") {
                            assert!(!ended.contains(session), "a stale entry: {params:?}");
                        }
                    }
                    plans
                        .pending
                        .push((id.clone(), (device, revision, entries)));
                }
                if method == "device.session_start" {
                    let device = text(&params, "device");
                    let session_id = text(&params, "session_id");
                    assert!(is_serial(session_id), "{session_id}");
                    let Some((_, _, entries)) = plans.current(device) else {
                        panic!("a start before any stored plan: {params:?}");
                    };
                    assert!(
                        entries
                            .iter()
                            .any(|entry| entry.get("session_id") == params.get("session_id")
                                && entry.get("target") == params.get("session")),
                        "the stored plan does not stop {session_id}: {entries:?}"
                    );
                    started += 1;
                }
                requests.push((id, message));
            } else if let Some(Value::String(id)) = message.get("id") {
                let Some((_, request)) = requests.iter().find(|(of, _)| of == id) else {
                    panic!("a reply to no request: {message:?}");
                };
                let method = text(request, "method");
                let result = message.get("result").and_then(Value::as_object);
                if let (true, Some(result)) = (method.starts_with("device.session_"), result) {
                    assert_eq!(keys(result)[..2], ["outcome", "state"], "{message:?}");
                }
                if method == "device.safe_plan" {
                    let Some(at) = plans.pending.iter().position(|(of, _)| of == id) else {
                        panic!("no pending plan for {id}");
                    };
                    let (_, (device, revision, entries)) = plans.pending.remove(at);
                    let stored = result.and_then(|result| result["stored"].as_u64());
                    assert_eq!(stored, Some(revision), "{message:?}");
                    plans.stored.push((device, revision, entries));
                }
                if method == "device.session_stop" {
                    let state = result.map(|result| text(result, "state"));
                    if matches!(state, Some("stopped" | "finished" | "failed")) {
                        ended.push(text(object(request, "params"), "session_id").to_owned());
                    }
                }
                if method == "device.safe" {
                    let device = text(object(request, "params"), "device");
                    let Some((_, _, entries)) = plans.current(device) else {
                        panic!("a safe before any stored plan");
                    };
                    let answered = result
                        .and_then(|result| result.get("sessions"))
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let in_plan = entries
                        .iter()
                        .filter(|entry| entry.contains_key("session_id"))
                        .count();
                    assert_eq!(answered.len(), in_plan, "{message:?}");
                    for (session, entry) in answered.iter().zip(entries) {
                        assert_eq!(session.get("session_id"), entry.get("session_id"));
                    }
                }
            }
        }
        assert!(started >= 2, "the transcript starts two sessions or more");
    }
}

/// The session events are notifications (no `id`) from the adapter, each session's `seq` counts
/// from 1 by one, and each event's state is one of the five words. `artifact_dir` goes only to a
/// bench adapter, never to the simulator, and a secret's value never to the simulator either.
/// Catches an event written as a request, a `seq` that starts at 0 or skips, and a simulation
/// transcript that hands the simulator a folder or a value it must not have.
#[test]
fn the_events_and_the_places_keep_their_rules() {
    let words = ["running", "finished", "failed", "stopped", "unknown"];
    for (transcript, bench) in [(SIM, false), (BENCH, true)] {
        let mut seqs: Vec<(String, u64)> = Vec::new();
        let mut events = 0;
        for (direction, message) in messages(transcript) {
            let method = message.get("method").and_then(Value::as_str);
            if method == Some("device.session_event") {
                assert_eq!(direction, '<');
                assert!(!message.contains_key("id"), "{message:?}");
                let params = object(&message, "params");
                let session = text(params, "session_id").to_owned();
                let seq = params["seq"].as_u64().unwrap_or_default();
                let last = seqs
                    .iter()
                    .rev()
                    .find(|(of, _)| *of == session)
                    .map_or(0, |(_, seq)| *seq);
                assert_eq!(seq, last + 1, "{params:?}");
                seqs.push((session, seq));
                assert!(words.contains(&text(params, "state")), "{params:?}");
                events += 1;
            }
            if direction == '>' {
                let params = object(&message, "params");
                assert_eq!(
                    params.contains_key("artifact_dir"),
                    bench
                        && method.is_some_and(|m| {
                            m == "device.session_start" && text(params, "session") == "profile"
                                || m == "device.invoke" && text(params, "verb") == "dump"
                        }),
                    "{message:?}"
                );
                let line = serde_json::to_string(&message).unwrap_or_default();
                assert_eq!(
                    line.contains("EXAMPLE-KEY-0001"),
                    bench && line.contains("unlock")
                );
            }
        }
        assert_eq!(events, 1);
    }
}

/// The members of a call to a device with a verb and its arguments, in the contract's order.
const INVOKE: &[&str] = &[
    "device",
    "endpoint",
    "call",
    "verb",
    "channel",
    "args",
    "deadline_ms",
];

/// The variants' bodies, by line (the first line is the file's head): what each is and the
/// members of its first level in the contract's order.
const SHAPES: [(&str, &[&str]); 25] = [
    (
        "start, bench",
        &[
            "device",
            "endpoint",
            "call",
            "session",
            "session_id",
            "channel",
            "args",
            "deadline_ms",
            "artifact_dir",
        ],
    ),
    (
        "start, simulator",
        &[
            "device",
            "endpoint",
            "call",
            "session",
            "session_id",
            "channel",
            "args",
            "deadline_ms",
        ],
    ),
    (
        "update",
        &["device", "call", "session_id", "args", "deadline_ms"],
    ),
    ("read", &["device", "call", "session_id", "deadline_ms"]),
    ("stop", &["device", "call", "session_id", "deadline_ms"]),
    ("reply with values", &["outcome", "state", "values"]),
    (
        "stop's reply with an artifact",
        &["outcome", "state", "artifacts"],
    ),
    (
        "reply in a state this version does not know",
        &["outcome", "state"],
    ),
    ("start the device refused", &["outcome", "state"]),
    ("session event", &["jsonrpc", "method", "params"]),
    ("safe plan with a session", &["device", "revision", "plan"]),
    ("safe with sessions", &["channels", "sessions"]),
    (
        "invoke with a place",
        &[
            "device",
            "endpoint",
            "call",
            "verb",
            "channel",
            "args",
            "deadline_ms",
            "artifact_dir",
        ],
    ),
    (
        "invoked with an artifact",
        &["outcome", "values", "artifacts"],
    ),
    ("aggregate read", INVOKE),
    ("aggregate's answer", &["outcome", "values", "basis"]),
    ("secret to a bench adapter", INVOKE),
    ("secret to the simulator", INVOKE),
    (
        "command run",
        &["command", "args", "roles", "deadline_ms", "artifact_dir"],
    ),
    ("command finished", &["outcome", "outputs", "artifacts"]),
    ("refused: seq 0", &["jsonrpc", "method", "params"]),
    (
        "refused: basis without clock",
        &["outcome", "values", "basis"],
    ),
    (
        "refused: upper-case digest",
        &["outcome", "state", "artifacts"],
    ),
    (
        "refused: empty session id",
        &["device", "call", "session_id", "deadline_ms"],
    ),
    ("refused: a secret with a value", INVOKE),
];

/// Every line of `variants.lines` is one JSON object whose first-level members are those of the
/// contract's table in its order; the nested members of the new shapes (a plan's session entry, a
/// safe's session answer, an artifact report, a basis, a secret argument) are too. The five refused
/// lines break exactly the rule they name. Catches a hand line written in another order than
/// `hbs_wire.md` ("P3-C2") and a refused line that breaks something else.
#[test]
fn the_variants_have_the_members_of_the_contract_in_its_order() {
    let mut lines = VARIANTS.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 bundle E"));
    let bodies: Vec<Map<String, Value>> = lines
        .map(|line| match serde_json::from_str::<Value>(line) {
            Ok(Value::Object(object)) => object,
            other => panic!("not a JSON object ({other:?}): {line}"),
        })
        .collect();
    assert_eq!(bodies.len(), SHAPES.len());
    for (body, (what, members)) in bodies.iter().zip(SHAPES) {
        assert_eq!(keys(body), members, "{what}");
    }
    let body = |what: &str| -> &Map<String, Value> {
        let Some(at) = SHAPES.iter().position(|(of, _)| *of == what) else {
            panic!("no variant `{what}`");
        };
        &bodies[at]
    };
    let plan = body("safe plan with a session")["plan"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let entry = |at: usize| plan[at].as_object().cloned().unwrap_or_default();
    assert_eq!(
        keys(&entry(0)),
        [
            "endpoint",
            "channel",
            "target",
            "delay_ms",
            "grace_ms",
            "session_id"
        ]
    );
    assert_eq!(
        keys(&entry(1)),
        ["endpoint", "channel", "target", "delay_ms", "grace_ms"]
    );
    let sessions = body("safe with sessions")["sessions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let answer = |at: usize| sessions[at].as_object().cloned().unwrap_or_default();
    assert_eq!(keys(&answer(0)), ["session_id", "commanded", "state"]);
    assert_eq!(
        keys(&answer(2)),
        ["session_id", "commanded", "state", "reason"]
    );
    let artifact = body("stop's reply with an artifact")["artifacts"][0]
        .as_object()
        .cloned()
        .unwrap_or_default();
    assert_eq!(keys(&artifact), ["name", "bytes", "sha256"]);
    let basis = object(body("aggregate's answer"), "basis");
    assert_eq!(keys(basis), ["samples", "lost", "span", "clock"]);
    let secret = object(object(body("secret to the simulator"), "args"), "key");
    assert_eq!(keys(secret), ["secret"]);
    let event = object(body("session event"), "params");
    assert_eq!(
        keys(event),
        [
            "device",
            "session_id",
            "seq",
            "state",
            "t",
            "clock",
            "detail"
        ]
    );
    let refused = body("start the device refused");
    assert_eq!(text(refused, "outcome"), "rejected");
    assert_eq!(text(refused, "state"), "failed");
    // The refused lines: each breaks the one rule its name says.
    assert_eq!(
        object(body("refused: seq 0"), "params")["seq"].as_u64(),
        Some(0)
    );
    assert!(!object(body("refused: basis without clock"), "basis").contains_key("clock"));
    let upper = body("refused: upper-case digest")["artifacts"][0]["sha256"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(upper.len() == 64 && upper.bytes().any(|b| b.is_ascii_uppercase()));
    assert_eq!(text(body("refused: empty session id"), "session_id"), "");
    assert_eq!(
        keys(object(
            object(body("refused: a secret with a value"), "args"),
            "key"
        )),
        ["secret", "value"]
    );
}
