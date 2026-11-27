//! The ticket file (6.2).

use super::TICKET;
use hbs_wire::WireError;
use hbs_wire::operate::{OperateError, Ticket};

const PIPE: &str = r"\\.\pipe\hbstudio-operate-0123456789abcdef0123456789abcdef";
const SECRET: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

fn hand() -> Ticket {
    Ticket {
        pipe: PIPE.to_owned(),
        secret: SECRET.to_owned(),
    }
}

/// The hand ticket reads as its pipe name and secret, typed by hand, and is written back as
/// its bytes with the final LF. Catches the members written in another order, white space, a
/// missing LF, and the pipe's backslashes escaped otherwise.
#[test]
fn the_hand_ticket_reads_and_is_written_as_its_bytes() {
    assert_eq!(Ticket::decode(TICKET), Ok(hand()));
    assert_eq!(hand().encode().as_deref(), Ok(TICKET));
    assert!(TICKET.ends_with(b"}\n"));
}

/// A ticket that is not this version's is refused with its cause: another version (before its
/// other members are looked at), an unknown member, a key twice, a pipe name of uppercase hex,
/// of short hex or of another prefix, a short or uppercase secret, a member missing, and a text
/// of the right values in another form (white space, other order, no LF, CRLF). Catches a
/// reader that takes any of them, or names another cause.
#[test]
fn a_ticket_not_of_this_version_is_refused_with_its_cause() {
    let text = |version: &str, pipe: &str, secret: &str| {
        format!(
            "{{\"ticket_version\":{version},\"pipe\":{},\"secret\":\"{secret}\"}}\n",
            serde_json::to_string(pipe).unwrap()
        )
    };
    let upper_pipe = PIPE.replace("abcdef0123", "ABCDEF0123");
    let short_pipe = &PIPE[..PIPE.len() - 1];
    let other_pipe = r"\\.\pipe\other-operate-0123456789abcdef0123456789abcdef";
    let cases: Vec<(String, OperateError)> = vec![
        (
            "{\"ticket_version\":2,\"pipe\":\"x\",\"future\":1}\n".to_owned(),
            OperateError::TicketVersion(2),
        ),
        (
            text("\"1\"", PIPE, SECRET),
            OperateError::Wire(WireError::WrongType {
                field: "ticket_version",
            }),
        ),
        (
            format!(
                "{{\"ticket_version\":1,\"pipe\":{},\"secret\":\"{SECRET}\",\"extra\":1}}\n",
                serde_json::to_string(PIPE).unwrap()
            ),
            OperateError::UnknownMember("extra".to_owned()),
        ),
        (
            format!(
                "{{\"ticket_version\":1,\"pipe\":{},\"secret\":\"{SECRET}\",\"secret\":\"{SECRET}\"}}\n",
                serde_json::to_string(PIPE).unwrap()
            ),
            OperateError::Wire(WireError::DuplicateKey {
                key: "secret".to_owned(),
            }),
        ),
        (
            text("1", &upper_pipe, SECRET),
            OperateError::Wire(WireError::WrongType { field: "pipe" }),
        ),
        (
            text("1", short_pipe, SECRET),
            OperateError::Wire(WireError::WrongType { field: "pipe" }),
        ),
        (
            text("1", other_pipe, SECRET),
            OperateError::Wire(WireError::WrongType { field: "pipe" }),
        ),
        (
            text("1", PIPE, &SECRET[..63]),
            OperateError::Wire(WireError::WrongType { field: "secret" }),
        ),
        (
            text("1", PIPE, &SECRET.to_uppercase()),
            OperateError::Wire(WireError::WrongType { field: "secret" }),
        ),
        (
            format!(
                "{{\"ticket_version\":1,\"pipe\":{}}}\n",
                serde_json::to_string(PIPE).unwrap()
            ),
            OperateError::Wire(WireError::Missing { field: "secret" }),
        ),
        (
            format!(
                "{{\"ticket_version\": 1,\"pipe\":{},\"secret\":\"{SECRET}\"}}\n",
                serde_json::to_string(PIPE).unwrap()
            ),
            OperateError::NotCanonical,
        ),
        (
            format!(
                "{{\"ticket_version\":1,\"secret\":\"{SECRET}\",\"pipe\":{}}}\n",
                serde_json::to_string(PIPE).unwrap()
            ),
            OperateError::NotCanonical,
        ),
        (
            text("1", PIPE, SECRET).trim_end().to_owned(),
            OperateError::NotCanonical,
        ),
        (
            text("1", PIPE, SECRET).replace('\n', "\r\n"),
            OperateError::NotCanonical,
        ),
        (
            "\u{feff}".to_owned() + &text("1", PIPE, SECRET),
            OperateError::Wire(WireError::NotObject),
        ),
    ];
    for (bytes, expected) in cases {
        assert_eq!(Ticket::decode(bytes.as_bytes()), Err(expected), "{bytes}");
    }
    assert_eq!(
        Ticket::decode(&[0xff, b'\n']),
        Err(OperateError::Wire(WireError::NotObject))
    );
}

/// A ticket whose pipe name or secret is not of the contract's form is not written. Catches a
/// writer that leaves a ticket the server would refuse.
#[test]
fn a_ticket_not_of_the_form_is_not_written() {
    let bad = [
        Ticket {
            pipe: PIPE.to_uppercase(),
            secret: SECRET.to_owned(),
        },
        Ticket {
            pipe: PIPE.to_owned(),
            secret: SECRET[1..].to_owned(),
        },
    ];
    for ticket in bad {
        assert!(
            matches!(
                ticket.encode(),
                Err(OperateError::Wire(WireError::Unencodable { .. }))
            ),
            "{ticket:?}"
        );
    }
}
