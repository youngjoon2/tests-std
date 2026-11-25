//! FX-FMT (judgment 99, GEN-R-13): the modbus_tcp framing and register quantities through the
//! real driver process against a 127.0.0.1 loopback peer (the only network this package's
//! tests use). Every byte the peer receives and writes is hand-written in
//! `fixtures/s9/register/session.lines`.
use super::*;

const SESSION: &str = include_str!("../../../../fixtures/s9/register/session.lines");

fn session(name: &str) -> &'static str {
    SESSION
        .lines()
        .find_map(|line| {
            line.split_once('|')
                .filter(|(key, _)| *key == name)
                .map(|(_, value)| value)
        })
        .unwrap()
}

/// Spaced hexadecimal bytes of the hand session; independent of the driver's codec.
fn bytes(text: &str) -> Vec<u8> {
    text.split_ascii_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).unwrap())
        .collect()
}

#[test]
fn modbus_tcp_numbers_each_request_frames_registers_and_refuses_another_transaction() {
    // Mutation: a request is not numbered or numbered twice, the MBAP length or unit is
    // wrong, a register is written in the wrong word order, a reply of another transaction
    // is read as this one's, or the lost association still lets a normal exchange through.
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
    assert_eq!(exchanges.len(), 5);
    let layout = Layout::new("register");
    let journal = layout.scratch.join("mbap.journal");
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
    let opened = reply(&mut process, 2);
    assert!(
        opened.contains(data("device_opened")) && opened.contains(data("no_sent")),
        "{opened}"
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
    let received = std::fs::read(journal).unwrap();
    let start = received.iter().position(|byte| *byte == b'\n').unwrap() + 1;
    assert_eq!(
        received[start..],
        exchanges
            .iter()
            .flat_map(|(request, _)| bytes(request))
            .collect::<Vec<_>>()
    );
    layout.remove();
}
