//! The pipe lines both ways (6.3, 6.4): what the server writes and the app reads, what the app
//! writes and the server reads.

use super::{Line, all_lines, heads};
use hbs_wire::WireError;
use hbs_wire::operate::{
    Approval, CHANNEL_LINE_BYTES, ChannelFault, ChannelMessage, ChannelReply, Hello, OperateError,
    Operation, Outcome, Refusal, RequestId, SimulationStart, Words, decode_channel_line,
    decode_outcome, decode_reply_line, encode_channel_fault, encode_channel_message,
    encode_hello_reply, encode_outcome, encode_request,
};

fn id(text: &str) -> RequestId {
    RequestId(text.to_owned())
}

fn words(en: &str, ko: &str) -> Words {
    Words {
        en: en.to_owned(),
        ko: ko.to_owned(),
    }
}

fn pipe(head: &str) -> Vec<Line> {
    all_lines()
        .into_iter()
        .filter(|line| line.head == head)
        .collect()
}

/// Every `p>` line of the references reads, and the message read is written back as the
/// line's bytes: the greetings (with protocol 2 too), the requests (one before any greeting
/// too) and the withdrawals. Catches a member written in another order, an argument dropped or
/// added on the way, a greeting refused for its protocol by the reader, and a withdrawal written
/// with an id.
#[test]
fn every_pipe_line_toward_the_app_reads_and_is_written_back_as_its_bytes() {
    let (mut hellos, mut requests, mut withdrawals, mut other_protocol) = (0, 0, 0, 0);
    for line in pipe("p>") {
        let message = decode_channel_line(line.body.as_bytes())
            .unwrap_or_else(|error| panic!("{}:{}: {error:?}", line.case, line.number));
        match &message {
            ChannelMessage::Hello { hello, .. } => {
                hellos += 1;
                if hello.protocol != 1 {
                    other_protocol += 1;
                }
            }
            ChannelMessage::Request { id, operation } => {
                requests += 1;
                assert_eq!(
                    encode_request(id, operation).as_deref(),
                    Ok(line.body),
                    "{}:{}",
                    line.case,
                    line.number
                );
            }
            ChannelMessage::Withdraw { .. } => withdrawals += 1,
        }
        assert_eq!(
            encode_channel_message(&message).as_deref(),
            Ok(line.body),
            "{}:{}",
            line.case,
            line.number
        );
    }
    assert_eq!(
        hellos, 16,
        "every reference with a pipe greets but hello-required"
    );
    assert_eq!(other_protocol, 1, "protocol-unsupported greets with 2");
    assert_eq!(requests, 28, "the operate.request lines of the references");
    assert_eq!(withdrawals, 2, "withdrawn withdraws two requests");
}

/// The values read from the hand lines are the ones the lines say, typed by hand: the greeting
/// of `look`, the greeting with protocol 2, the request before a greeting, and a withdrawal.
/// Catches a reader that swaps the secret and the server's name, reads the version into the
/// name, or reads a request as a greeting.
#[test]
fn the_messages_read_are_the_hand_values() {
    let secret = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
    let hello = |protocol| ChannelMessage::Hello {
        id: id("op:1"),
        hello: Hello {
            protocol,
            secret: secret.to_owned(),
            server_name: "hbs_control_mcp".to_owned(),
            server_version: "*".to_owned(),
        },
    };
    let read = |case, at: usize| {
        let line = heads(case, "p>")[at];
        decode_channel_line(line.as_bytes())
    };
    assert_eq!(read("look", 0), Ok(hello(1)));
    assert_eq!(read("protocol-unsupported", 0), Ok(hello(2)));
    assert_eq!(
        read("hello-required", 0),
        Ok(ChannelMessage::Request {
            id: id("op:1"),
            operation: Operation::GetState,
        })
    );
    assert_eq!(
        read("allowed-simulation", 1),
        Ok(ChannelMessage::Request {
            id: id("op:2"),
            operation: Operation::StartSimulation(SimulationStart {
                file: "welcome.hbt".to_owned(),
                test: None,
                tag: None,
                profile: None,
                debug: false,
            }),
        })
    );
    assert_eq!(
        read("withdrawn", 2),
        Ok(ChannelMessage::Withdraw {
            request: id("op:2")
        })
    );
}

/// The app's replies written from hand-typed values are lines of the references: the
/// greeting's reply, every outcome kind with the five refusals, and the three refusals of a
/// first message. Catches a wrong member order of any outcome, a refusal spelled otherwise, an
/// error code or `data` of a first-message refusal that is not 6.6's, and a reason pair written
/// in the other order.
#[test]
fn the_apps_replies_written_from_typed_values_are_the_references_lines() {
    let replies: Vec<(&str, String)> = vec![
        ("look", encode_hello_reply(&id("op:1")).unwrap()),
        (
            "refused",
            encode_outcome(
                &id("op:2"),
                &Outcome::Refused {
                    card: 1,
                    by: Refusal::Person,
                },
            )
            .unwrap(),
        ),
        (
            "turn-cancel",
            encode_outcome(
                &id("op:2"),
                &Outcome::Refused {
                    card: 1,
                    by: Refusal::TurnCancelled,
                },
            )
            .unwrap(),
        ),
        (
            "turn-cancel",
            encode_outcome(
                &id("op:4"),
                &Outcome::Refused {
                    card: 3,
                    by: Refusal::NoTurn,
                },
            )
            .unwrap(),
        ),
        (
            "busy",
            encode_outcome(
                &id("op:3"),
                &Outcome::Refused {
                    card: 2,
                    by: Refusal::Busy,
                },
            )
            .unwrap(),
        ),
        (
            "channel-closed",
            encode_outcome(
                &id("op:2"),
                &Outcome::Refused {
                    card: 1,
                    by: Refusal::ConversationClosed,
                },
            )
            .unwrap(),
        ),
        (
            "unavailable",
            encode_outcome(
                &id("op:2"),
                &Outcome::Unavailable {
                    card: 1,
                    reason: words("Another run is in progress", "다른 실행이 진행 중임"),
                },
            )
            .unwrap(),
        ),
        (
            "unavailable",
            encode_outcome(
                &id("op:3"),
                &Outcome::Unavailable {
                    card: 2,
                    reason: words(
                        r"Path inside a conversation folder C:\EXAMPLE\conversations\session-1-1\edits\new.csv",
                        r"대화 폴더 안의 경로 C:\EXAMPLE\conversations\session-1-1\edits\new.csv",
                    ),
                },
            )
            .unwrap(),
        ),
        (
            "bench-arming",
            encode_outcome(
                &id("op:2"),
                &Outcome::CouldNotPerform {
                    card: 1,
                    approval: Approval::Asked,
                    reason: words("Arming cancelled", "무장 확인 취소"),
                },
            )
            .unwrap(),
        ),
        (
            "bench-armed",
            encode_outcome(
                &id("op:3"),
                &Outcome::CouldNotPerform {
                    card: 2,
                    approval: Approval::WithoutApproval,
                    reason: words("Bench run confirmation cancelled", "벤치 실행 확인 취소"),
                },
            )
            .unwrap(),
        ),
        (
            "withdrawn",
            encode_outcome(&id("op:2"), &Outcome::Withdrawn { card: 1 }).unwrap(),
        ),
        (
            "ticket-refused",
            encode_channel_fault(Some(&id("op:1")), &ChannelFault::TicketRefused).unwrap(),
        ),
        (
            "protocol-unsupported",
            encode_channel_fault(Some(&id("op:1")), &ChannelFault::protocol_unsupported())
                .unwrap(),
        ),
        (
            "hello-required",
            encode_channel_fault(Some(&id("op:1")), &ChannelFault::HelloRequired).unwrap(),
        ),
    ];
    for (case, line) in replies {
        assert!(
            heads(case, "p<").contains(&line.as_str()),
            "{case}: {line} is no reply of the reference"
        );
    }
}

/// Every `p<` line reads on the server's side and is written back as its bytes by the app's
/// writer of its kind, and the references hold every kind the contract lists: the greeting's
/// reply, `performed`, `unavailable`, the five `refused`, `could_not_perform`, `withdrawn`,
/// -32030, -32031, -32032. Catches a reader that loses a member and a kind no reference
/// exercises.
#[test]
fn every_app_reply_reads_on_the_servers_side_and_is_written_back() {
    let mut kinds: Vec<String> = Vec::new();
    for line in pipe("p<") {
        let reply = decode_reply_line(line.body.as_bytes())
            .unwrap_or_else(|error| panic!("{}:{}: {error:?}", line.case, line.number));
        let (kind, written) = match &reply {
            ChannelReply::Greeted { id, protocol } => {
                assert_eq!(*protocol, 1);
                ("greeted".to_owned(), encode_hello_reply(id))
            }
            ChannelReply::Answered { id, outcome } => {
                let kind = match outcome {
                    Outcome::Refused { by, .. } => format!("refused {}", by.as_str()),
                    other => other.kind().as_str().to_owned(),
                };
                (kind, encode_outcome(id, outcome))
            }
            ChannelReply::Refused { id, fault } => (
                fault.code().to_string(),
                encode_channel_fault(id.as_ref(), fault),
            ),
        };
        assert_eq!(
            written.as_deref(),
            Ok(line.body),
            "{}:{}",
            line.case,
            line.number
        );
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds.sort();
    let mut expected = vec![
        "greeted",
        "performed",
        "unavailable",
        "refused person",
        "refused turn_cancelled",
        "refused no_turn",
        "refused busy",
        "refused conversation_closed",
        "could_not_perform",
        "withdrawn",
        "-32030",
        "-32031",
        "-32032",
    ];
    expected.sort_unstable();
    assert_eq!(kinds, expected);
}

/// The reader refuses what is not this contract's message, each with its cause. Catches a
/// reader that takes a key twice, an unknown member at any level, an id of another form, a
/// withdrawal with an id, an unknown method, another JSON-RPC version, a line over the bound
/// or not UTF-8, or an operation the table does not hold.
#[test]
fn a_line_that_is_not_the_contracts_is_refused_with_its_cause() {
    let request = |id: &str, params: &str| {
        format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"operate.request","params":{params}}}"#)
    };
    let get_state = r#"{"operation":"get_state","arguments":{}}"#;
    let cases: Vec<(String, OperateError)> = vec![
        (
            r#"{"jsonrpc":"2.0","id":"op:2","id":"op:3","method":"operate.request","params":{"operation":"get_state","arguments":{}}}"#.to_owned(),
            OperateError::Wire(WireError::DuplicateKey { key: "id".to_owned() }),
        ),
        (
            request("\"op:2\"", r#"{"operation":"get_state","arguments":{},"extra":1}"#),
            OperateError::UnknownMember("params.extra".to_owned()),
        ),
        (
            request("\"op:2\"", r#"{"operation":"save_document","arguments":{"path":"a","extra":1}}"#),
            OperateError::UnknownMember("params.arguments.extra".to_owned()),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:2","method":"operate.request","params":{"operation":"get_state","arguments":{}},"extra":1}"#.to_owned(),
            OperateError::UnknownMember("extra".to_owned()),
        ),
        (
            request("\"op:0\"", get_state),
            OperateError::Wire(WireError::WrongType { field: "id" }),
        ),
        (
            request("\"op:01\"", get_state),
            OperateError::Wire(WireError::WrongType { field: "id" }),
        ),
        (
            request("\"2\"", get_state),
            OperateError::Wire(WireError::WrongType { field: "id" }),
        ),
        (
            request("2", get_state),
            OperateError::Wire(WireError::WrongType { field: "id" }),
        ),
        (
            request("\"op:18446744073709551616\"", get_state),
            OperateError::Wire(WireError::WrongType { field: "id" }),
        ),
        (
            r#"{"jsonrpc":"2.0","method":"operate.request","params":{"operation":"get_state","arguments":{}}}"#.to_owned(),
            OperateError::Wire(WireError::Missing { field: "id" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:3","method":"operate.withdraw","params":{"request":"op:2"}}"#.to_owned(),
            OperateError::UnknownMember("id".to_owned()),
        ),
        (
            r#"{"jsonrpc":"2.0","method":"operate.withdraw","params":{"request":"2"}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "request" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:2","method":"operate.arm","params":{}}"#.to_owned(),
            OperateError::UnknownMethod("operate.arm".to_owned()),
        ),
        (
            r#"{"jsonrpc":"1.0","id":"op:2","method":"operate.request","params":{"operation":"get_state","arguments":{}}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "jsonrpc" }),
        ),
        (
            request("\"op:2\"", r#"{"operation":"arm_bench","arguments":{}}"#),
            OperateError::UnknownTool("arm_bench".to_owned()),
        ),
        (
            request("\"op:2\"", r#"{"operation":"get_state"}"#),
            OperateError::Wire(WireError::Missing { field: "arguments" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","method":"operate.hello","params":{"protocol":1,"secret":"00","server":{"name":"x","version":"y","os":"z"}}}"#.to_owned(),
            OperateError::UnknownMember("params.server.os".to_owned()),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","method":"operate.hello","params":{"protocol":"1","secret":"00","server":{"name":"x","version":"y"}}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "protocol" }),
        ),
        (
            "[1]".to_owned(),
            OperateError::Wire(WireError::NotObject),
        ),
    ];
    for (line, expected) in cases {
        assert_eq!(
            decode_channel_line(line.as_bytes()),
            Err(expected),
            "{line}"
        );
    }
    assert_eq!(
        decode_channel_line(&[b'{', 0xff, b'}']),
        Err(OperateError::Wire(WireError::NotObject))
    );
    let long = vec![b' '; CHANNEL_LINE_BYTES + 1];
    assert_eq!(
        decode_channel_line(&long),
        Err(OperateError::LineTooLong {
            bytes: CHANNEL_LINE_BYTES + 1
        })
    );
    // A line of exactly the bound is not refused for its length: here it is white space and
    // so no object.
    let full = vec![b' '; CHANNEL_LINE_BYTES];
    assert_eq!(
        decode_channel_line(&full),
        Err(OperateError::Wire(WireError::NotObject))
    );
}

/// The server reads only replies of this contract: a result that is not in the app's one form
/// (so that its bytes could not be carried on), the server's own `channel_closed`, an error
/// code that is not a first-message refusal, a refusal with another message or `data`, a
/// reply with both or neither of `result` and `error`, an outcome with an unknown member or a
/// card 0. Catches a reader that re-spaces the app's bytes, takes an error for another, or
/// lets a member through.
#[test]
fn a_reply_that_is_not_the_apps_is_refused_with_its_cause() {
    let answer = |result: &str| format!(r#"{{"jsonrpc":"2.0","id":"op:2","result":{result}}}"#);
    let cases: Vec<(String, OperateError)> = vec![
        (
            answer(r#"{"outcome":"withdrawn", "card":1}"#),
            OperateError::NotCanonical,
        ),
        (
            answer(r#"{"card":1,"outcome":"withdrawn"}"#),
            OperateError::NotCanonical,
        ),
        (
            answer(r#"{"outcome":"channel_closed","card":1}"#),
            OperateError::Wire(WireError::WrongType { field: "outcome" }),
        ),
        (
            answer(r#"{"outcome":"withdrawn","card":0}"#),
            OperateError::Wire(WireError::WrongType { field: "card" }),
        ),
        (
            answer(r#"{"outcome":"withdrawn","card":1,"note":"x"}"#),
            OperateError::UnknownMember("note".to_owned()),
        ),
        (
            answer(r#"{"outcome":"refused","card":1,"by":"agent"}"#),
            OperateError::Wire(WireError::WrongType { field: "by" }),
        ),
        (
            answer(r#"{"outcome":"unavailable","card":1,"reason":{"en":"","ko":"x"}}"#),
            OperateError::Wire(WireError::WrongType { field: "en" }),
        ),
        (
            answer(r#"{"outcome":"performed","card":1,"approval":"none","facts":[]}"#),
            OperateError::Wire(WireError::WrongType { field: "facts" }),
        ),
        (
            answer(r#"{"protocol":1,"extra":2}"#),
            OperateError::UnknownMember("result.extra".to_owned()),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","error":{"code":-32602,"message":"invalid_params","data":null}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "code" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","error":{"code":-32030,"message":"hello_required","data":null}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "message" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","error":{"code":-32030,"message":"ticket_refused","data":{}}}"#.to_owned(),
            OperateError::Wire(WireError::WrongType { field: "data" }),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1","result":{"protocol":1},"error":{"code":-32030,"message":"ticket_refused","data":null}}"#.to_owned(),
            OperateError::UnknownMember("error".to_owned()),
        ),
        (
            r#"{"jsonrpc":"2.0","id":"op:1"}"#.to_owned(),
            OperateError::Wire(WireError::Missing { field: "result" }),
        ),
    ];
    for (line, expected) in cases {
        assert_eq!(decode_reply_line(line.as_bytes()), Err(expected), "{line}");
    }
    // A refusal of a line the app could not read names no id.
    let refusal = encode_channel_fault(None, &ChannelFault::HelloRequired).unwrap();
    assert_eq!(
        refusal,
        r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32032,"message":"hello_required","data":null}}"#
    );
    assert_eq!(
        decode_reply_line(refusal.as_bytes()),
        Ok(ChannelReply::Refused {
            id: None,
            fault: ChannelFault::HelloRequired
        })
    );
    assert_eq!(
        decode_outcome(r#"{"outcome":"withdrawn","card":7}"#),
        Ok(Outcome::Withdrawn { card: 7 })
    );
    // The facts are the app's text as it is: their bytes are carried, white space and all.
    let spaced = r#"{"outcome":"performed","card":1,"approval":"none","facts":{ "a":1}}"#;
    let outcome = decode_outcome(spaced).unwrap();
    assert_eq!(
        hbs_wire::operate::tool_result(&outcome).unwrap().get(),
        format!(
            r#"{{"content":[{{"type":"text","text":{}}}],"isError":false}}"#,
            serde_json::to_string(spaced).unwrap()
        )
    );
}

/// The writers refuse what the readers would not read back: an id that is not `op:<n>`, card
/// 0, facts that are no object, an empty reason, an argument the table refuses. Catches a
/// writer that lets through a line the other end must refuse.
#[test]
fn nothing_is_written_that_would_not_read_back() {
    let unencodable = |result: Result<String, OperateError>| {
        assert!(
            matches!(
                result,
                Err(OperateError::Wire(WireError::Unencodable { .. }))
            ),
            "{result:?}"
        );
    };
    unencodable(encode_outcome(&id("2"), &Outcome::Withdrawn { card: 1 }));
    unencodable(encode_outcome(&id("op:2"), &Outcome::Withdrawn { card: 0 }));
    unencodable(encode_outcome(
        &id("op:2"),
        &Outcome::Unavailable {
            card: 1,
            reason: words("Another run is in progress", ""),
        },
    ));
    let facts =
        hbs_wire::RawJson::new(serde_json::value::RawValue::from_string("[1]".to_owned()).unwrap());
    unencodable(encode_outcome(
        &id("op:2"),
        &Outcome::Performed {
            card: 1,
            approval: Approval::None,
            facts,
        },
    ));
    unencodable(encode_hello_reply(&id("op:0")));
    unencodable(encode_channel_fault(
        Some(&id("1")),
        &ChannelFault::TicketRefused,
    ));
    unencodable(encode_request(
        &id("op:2"),
        &Operation::SaveDocument {
            path: String::new(),
        },
    ));
    unencodable(encode_request(
        &id("op:2"),
        &Operation::SetBreakpoint {
            file: "a.hbt".to_owned(),
            line: 0,
            on: true,
        },
    ));
    unencodable(encode_channel_message(&ChannelMessage::Withdraw {
        request: id("op:x"),
    }));
}
