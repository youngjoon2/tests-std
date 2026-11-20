//! The reference transcripts the real simulator answers, read as exchanges with the
//! `hbs_rpc` message parser (contract 10). Not the codec under test: `hbs_wire` is a skeleton
//! here, and these helpers only split lines and read the raw JSON members by name.

use hbs_rpc::{Message, MessageKind, RawValue, object_fields};
use std::collections::BTreeMap;

/// The format line of a session (`hbs_wire.md` 9.1).
const FORMAT: &str = "hbs-transcript 1 bundle A";

/// The sessions `hbs-sim.exe` itself answers (`hbs_wire.md` 9.1): the five real-simulator
/// sessions and `sim_faults`. `peer_faults` and `sim_lost` are answered by the replay peer.
pub const SIMULATOR: [(&str, &str); 6] = [
    (
        "pass",
        include_str!("../../../../fixtures/s1/transcripts/pass.transcript"),
    ),
    (
        "fail_current",
        include_str!("../../../../fixtures/s1/transcripts/fail_current.transcript"),
    ),
    (
        "fail_teardown",
        include_str!("../../../../fixtures/s1/transcripts/fail_teardown.transcript"),
    ),
    (
        "foreign_setpoint",
        include_str!("../../../../fixtures/s1/transcripts/foreign_setpoint.transcript"),
    ),
    (
        "no_verdict",
        include_str!("../../../../fixtures/s1/transcripts/no_verdict.transcript"),
    ),
    (
        "sim_faults",
        include_str!("../../../../fixtures/s1/transcripts/sim_faults.transcript"),
    ),
];

/// One request of a session and the reply line under it.
pub struct Exchange {
    /// `<file>:<line of the request>`, for messages.
    pub context: String,
    pub method: String,
    pub request: Message,
    pub reply: Message,
}

impl Exchange {
    /// The `params` member of the request.
    pub fn params(&self) -> BTreeMap<String, &RawValue> {
        members(&self.context, field(&self.context, &self.request, "params"))
    }

    /// The `result` member of the reply, `None` for an error reply.
    pub fn result(&self) -> Option<BTreeMap<String, &RawValue>> {
        self.reply
            .field("result")
            .map(|raw| members(&self.context, raw))
    }

    /// The `error` member of the reply, `None` for a result.
    pub fn error(&self) -> Option<BTreeMap<String, &RawValue>> {
        self.reply
            .field("error")
            .map(|raw| members(&self.context, raw))
    }
}

/// The exchanges of one session, in order. Every request has exactly one reply under it in
/// the sessions the simulator answers.
pub fn exchanges(name: &str, text: &str) -> Vec<Exchange> {
    let mut lines = text.lines().enumerate();
    assert_eq!(lines.next().map(|(_, line)| line), Some(FORMAT), "{name}");
    let mut all = Vec::new();
    while let Some((index, line)) = lines.next() {
        let context = format!("{name}:{}", index + 1);
        let request = line
            .strip_prefix("> ")
            .unwrap_or_else(|| panic!("{context}: a request line"));
        let Some((_, reply)) = lines.next() else {
            panic!("{context}: no reply under the request");
        };
        let reply = reply
            .strip_prefix("< ")
            .unwrap_or_else(|| panic!("{context}: a reply line under the request"));
        let request = Message::parse(request.as_bytes()).unwrap();
        let MessageKind::Request { method, .. } = &request.kind else {
            panic!("{context}: not a request");
        };
        let method = method.clone();
        let reply = Message::parse(reply.as_bytes()).unwrap();
        assert!(
            matches!(reply.kind, MessageKind::Response { .. }),
            "{context}: not a reply"
        );
        all.push(Exchange {
            context,
            method,
            request,
            reply,
        });
    }
    all
}

/// The member `name` of a message.
fn field<'a>(context: &str, message: &'a Message, name: &str) -> &'a RawValue {
    message
        .field(name)
        .unwrap_or_else(|| panic!("{context}: no member {name}"))
}

/// The members of a JSON object, by name.
pub fn members<'a>(context: &str, raw: &'a RawValue) -> BTreeMap<String, &'a RawValue> {
    object_fields(raw).unwrap_or_else(|e| panic!("{context}: not an object: {e:?}"))
}

/// The member `name` of an object, as its JSON text.
pub fn text<'a>(context: &str, object: &BTreeMap<String, &'a RawValue>, name: &str) -> &'a str {
    object
        .get(name)
        .unwrap_or_else(|| panic!("{context}: no member {name}"))
        .get()
}

/// The JSON text of a string without escapes.
pub fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

/// The JSON text of a string token as its text. The transcripts are ASCII without escapes.
pub fn unquoted<'a>(context: &str, json: &'a str) -> &'a str {
    json.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or_else(|| panic!("{context}: {json} is not a string"))
}

/// The value of the one member of the `params` of a `sim.advance` (the target time). The
/// member is not named here: its name is a wire field name (`tools/policy/wire-fields.txt`).
pub fn advance_target(exchange: &Exchange) -> u64 {
    let params = exchange.params();
    assert_eq!(params.len(), 1, "{}: one member", exchange.context);
    let raw = params.values().next().unwrap().get();
    raw.parse()
        .unwrap_or_else(|_| panic!("{}: {raw} is not a time", exchange.context))
}
