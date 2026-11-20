//! The reference transcripts the real simulator answers, split into exchanges with the
//! `hbs_rpc` message parser (contract 10). Not the codec under test: `hbs_wire` is a skeleton
//! here. Nothing in this crate reads a member of a bundle-A body by name: the field names live
//! only in `hbs_wire` (design 11, rule 5). What needs the members is read with the `hbs_wire`
//! codec, by the tests of the implementation package (`hbs_sim.md` 26).

use hbs_rpc::{Message, MessageKind};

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
    /// The method of the request, as the envelope gives it.
    pub method: String,
    pub request: Message,
    pub reply: Message,
}

impl Exchange {
    /// Whether the reply is an error reply (the envelope's kind, `hbs_rpc`).
    pub fn is_error(&self) -> bool {
        matches!(
            self.reply.kind,
            MessageKind::Response { is_error: true, .. }
        )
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
