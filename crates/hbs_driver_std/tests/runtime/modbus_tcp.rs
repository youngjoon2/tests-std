//! FX-FMT (judgment 99, GEN-R-13): the modbus_tcp framing and register quantities through the
//! real driver process against a 127.0.0.1 loopback peer (the only network this package's
//! tests use). Every byte the peer receives and writes is hand-written in
//! `fixtures/s9/register/session.lines` and `replies.lines`.
use super::*;

const SESSION: &str = include_str!("../../../../fixtures/s9/register/session.lines");
const REPLIES: &str = include_str!("../../../../fixtures/s9/register/replies.lines");

fn value(text: &'static str, name: &str) -> &'static str {
    text.lines()
        .find_map(|line| {
            line.split_once('|')
                .filter(|(key, _)| *key == name)
                .map(|(_, value)| value)
        })
        .unwrap()
}

fn session(name: &str) -> &'static str {
    value(SESSION, name)
}

/// Spaced hexadecimal bytes of the hand session; independent of the driver's codec.
fn bytes(text: &str) -> Vec<u8> {
    text.split_ascii_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).unwrap())
        .collect()
}

/// Compact lowercase hexadecimal of hand bytes, as `received_hex` writes them.
fn digits(text: &str) -> String {
    text.split_ascii_whitespace().collect()
}

/// One driver process with `pack/` opened over a fresh 127.0.0.1 peer that answers these
/// exchanges; the open's identify is the first. The open answer is returned.
fn opened(
    exchanges: &[(&str, &str)],
    journal: &str,
) -> (Layout, hbs_testkit::LoopbackPeer, Started, String) {
    let layout = Layout::new("register");
    let journal = layout.scratch.join(journal);
    let peer = hbs_testkit::loopback_peer(
        exchanges
            .iter()
            .map(|(request, reply)| hbs_testkit::Exchange {
                receive: bytes(request).len(),
                reply: bytes(reply),
            })
            .collect(),
        &journal,
        Duration::from_secs(25),
    );
    let address = format!("tcp:127.0.0.1:{}", peer.port());
    let mut process = layout.start();
    assert!(initialize(&mut process, &layout.hash).contains(data("has_result")));
    // No unit on the bench device: refused before any connection, never defaulted.
    open(&mut process, &layout, &address, "");
    let refused = reply(&mut process, 2);
    assert!(
        refused.contains(data("has_error")) && refused.contains("bench file"),
        "{refused}"
    );
    open(&mut process, &layout, &address, session("unit"));
    let answer = reply(&mut process, 2);
    assert!(answer.contains(data("device_opened")), "{answer}");
    (layout, peer, process, answer)
}

/// The peer's journal after its first line: every byte the driver wrote.
fn journal_bytes(layout: &Layout, journal: &str) -> Vec<u8> {
    let received = std::fs::read(layout.scratch.join(journal)).unwrap();
    let start = received.iter().position(|byte| *byte == b'\n').unwrap() + 1;
    received[start..].to_vec()
}

#[test]
fn modbus_tcp_numbers_each_request_frames_registers_and_refuses_another_transaction() {
    // Mutation: a request is not numbered or numbered twice, the open reports the bytes
    // before numbering, the MBAP length or unit is wrong, a register is written in the
    // wrong word order, a reply of another transaction is read as this one's, or the lost
    // association still lets a normal exchange through.
    if hbs_testkit::supervise(
        "runtime::modbus_tcp::modbus_tcp_numbers_each_request_frames_registers_and_refuses_another_transaction",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let mut lines = SESSION.lines();
    assert_eq!(lines.next(), Some("hbs-register-session 1"));
    let exchanges = lines
        .filter_map(|line| line.strip_prefix("exchange|"))
        .map(|line| line.split_once('|').unwrap())
        .collect::<Vec<_>>();
    assert_eq!(exchanges.len(), 6);
    let (layout, peer, mut process, answer) = opened(&exchanges, "mbap.journal");
    // F2: the open reports the identify request as written, with its transaction number.
    assert!(
        answer.contains(session("sent_identify")) && answer.contains(session("received_identify")),
        "{answer}"
    );
    safe_plan(&mut process, "1", "off");
    invoke(&mut process, 4, "set", "1", session("set_args"));
    let answer = reply(&mut process, 4);
    assert!(answer.contains(data("invoke_done")), "{answer}");
    invoke(&mut process, 5, "voltage", "1", "{}");
    let answer = reply(&mut process, 5);
    assert!(answer.contains(session("voltage_value")), "{answer}");
    invoke(&mut process, 6, "current", "1", "{}");
    let answer = reply(&mut process, 6);
    assert!(answer.contains(session("current_value")), "{answer}");
    invoke(&mut process, 7, "setpoint", "1", "{}");
    let answer = reply(&mut process, 7);
    assert!(
        answer.contains("outcome_unknown")
            && answer.contains("transaction identifier differs")
            && answer.contains(session("setpoint_received"))
            && !answer.contains(data("has_values")),
        "{answer}"
    );
    // The reply of another transaction lost the association: no normal request is written.
    invoke(&mut process, 8, "output", "1", "{}");
    let answer = reply(&mut process, 8);
    assert!(
        answer.contains("rejected") && answer.contains("response association was lost"),
        "{answer}"
    );
    // The safe verb is still written, numbered after the last written request.
    send(&mut process, 9, "device.safe", data("safe_request"));
    assert!(reply(&mut process, 9).contains(data("safe_commanded")));
    finish(process);
    peer.finish();
    assert_eq!(
        journal_bytes(&layout, "mbap.journal"),
        exchanges
            .iter()
            .flat_map(|(request, _)| bytes(request))
            .collect::<Vec<_>>()
    );
    layout.remove();
}

/// One hand session of `replies.lines`.
struct ReplySession {
    name: &'static str,
    exchanges: Vec<(&'static str, &'static str)>,
    /// What the driver received of the reply whose length field it refused.
    refused: &'static str,
}

fn reply_sessions() -> Vec<ReplySession> {
    let mut lines = REPLIES.lines();
    assert_eq!(lines.next(), Some("hbs-register-replies 1"));
    let mut sessions: Vec<ReplySession> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        match line.split('|').collect::<Vec<_>>()[..] {
            ["session", name] => sessions.push(ReplySession {
                name,
                exchanges: Vec::new(),
                refused: "",
            }),
            ["exchange", request, reply] => sessions
                .last_mut()
                .unwrap()
                .exchanges
                .push((request, reply)),
            ["refused", received] => sessions.last_mut().unwrap().refused = received,
            [_, _] => {}
            _ => panic!("hand line {line}"),
        }
    }
    sessions
}

/// The reply to `id`, which must hold `expected`, and the one log line that must come with
/// it (before it or, if the output order differs, right after it).
fn reply_with_log(
    process: &mut Started,
    id: u32,
    expected: &str,
    log: &[&str],
) -> (String, String) {
    let marker = data("reply_id").replace("@ID@", &id.to_string());
    let is_log = |text: &str| log.iter().all(|part| text.contains(part));
    let mut seen = None;
    let answer = loop {
        let text = line(process);
        if text.contains(&marker) {
            break text;
        }
        assert!(is_log(&text) && seen.is_none(), "unexpected line {text}");
        seen = Some(text);
    };
    assert!(answer.contains(expected), "{answer}");
    let seen = seen.unwrap_or_else(|| line(process));
    assert!(is_log(&seen), "{seen}");
    (answer, seen)
}

/// A length field outside 2..254 is refused after the header, with the header as received,
/// and the association is lost: the next normal request is refused without a byte.
fn refuses_the_length_and_then_every_normal_request(
    process: &mut Started,
    id: u32,
    received: &str,
) {
    invoke(process, id, "voltage", "1", "{}");
    let answer = reply(process, id);
    assert!(
        answer.contains("outcome_unknown")
            && answer.contains(value(REPLIES, "length_refused"))
            && answer.contains(received),
        "{answer}"
    );
    invoke(process, id + 1, "voltage", "1", "{}");
    let answer = reply(process, id + 1);
    assert!(
        answer.contains("rejected") && answer.contains("response association was lost"),
        "{answer}"
    );
}

/// One supervised case per hand reply session (package LOAD-9): the three sessions ran one
/// after another in one case of 30 s before, which the load of other builds and tests brought
/// near its limit. The hand file holds exactly these three sessions, so none is left unrun.
//
// Mutation: the reply's end is taken from the reply template instead of its length field
// (the 9-byte exception waits for 11 bytes and times out), the 2..254 bound is dropped (a
// length of 0 or 1 reads as a short frame and keeps the association, 255 times out), or
// the exception log loses its Modbus TCP wording or its received bytes.
fn the_mbap_length_ends_the_reply(test: &str, wanted: &str) {
    if hbs_testkit::supervise(test, LIMITS) == Role::Supervisor {
        return;
    }
    let sessions = reply_sessions();
    assert_eq!(
        sessions
            .iter()
            .map(|session| session.name)
            .collect::<Vec<_>>(),
        ["exception", "length_1", "length_255"]
    );
    let Some(ReplySession {
        name,
        exchanges,
        refused,
    }) = sessions.into_iter().find(|session| session.name == wanted)
    else {
        panic!("no hand session {wanted}")
    };
    let journal = format!("{name}.journal");
    let (layout, peer, mut process, _) = opened(&exchanges, &journal);
    let mut id = 4;
    if name == "exception" {
        // The exception reply is the device's refusal, logged with its received bytes.
        let exception = digits(exchanges[1].1);
        invoke(&mut process, id, "voltage", "1", "{}");
        let (_, log) = reply_with_log(
            &mut process,
            id,
            value(REPLIES, "outcome_rejected"),
            &[
                hbs_wire::device::Method::Log.as_str(),
                value(REPLIES, "exception_log"),
                &format!("received_hex={exception}"),
            ],
        );
        assert!(!log.contains("RTU"), "{log}");
        // The association stays: the next request reads its value.
        invoke(&mut process, id + 1, "voltage", "1", "{}");
        let answer = reply(&mut process, id + 1);
        assert!(answer.contains(session("voltage_value")), "{answer}");
        id += 2;
    }
    refuses_the_length_and_then_every_normal_request(&mut process, id, refused);
    finish(process);
    peer.finish();
    assert_eq!(
        journal_bytes(&layout, &journal),
        exchanges
            .iter()
            .flat_map(|(request, _)| bytes(request))
            .collect::<Vec<_>>(),
        "{name}"
    );
    layout.remove();
}

#[test]
fn an_exception_reply_ends_by_its_mbap_length_and_is_a_refusal() {
    the_mbap_length_ends_the_reply(
        "runtime::modbus_tcp::an_exception_reply_ends_by_its_mbap_length_and_is_a_refusal",
        "exception",
    );
}

#[test]
fn an_mbap_length_of_1_loses_the_reply_and_the_association() {
    the_mbap_length_ends_the_reply(
        "runtime::modbus_tcp::an_mbap_length_of_1_loses_the_reply_and_the_association",
        "length_1",
    );
}

#[test]
fn an_mbap_length_of_255_loses_the_reply_and_the_association() {
    the_mbap_length_ends_the_reply(
        "runtime::modbus_tcp::an_mbap_length_of_255_loses_the_reply_and_the_association",
        "length_255",
    );
}
