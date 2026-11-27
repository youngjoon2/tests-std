//! Contract 59 (6.3, 6.4, 9): the model with a real channel (`hbs_control_mcp::host::Channel`)
//! whose pipe client is the test. The test writes the hand references' `p>` lines (the
//! greeting with the channel's own secret) and reads the `p<` lines the channel and the model
//! write. The card logic against every reference is the unit test `operate::tests`; this test
//! sees the way between the pipe and the model: the greeting and its three refusals, a look
//! operation, one at a time on the pipe, and a long answer and the close behind it.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use gpui::{AppContext, Entity, TestAppContext};
use hbs_assist::{
    Agent, AgentInputs, Assist, AssistEvent, CodexPaths, LaunchTicket, Line,
    operate::{CardAnswer, CardState, ChannelEnd, ChannelState, Link, Outcome},
};
use hbs_control_mcp::host::Channel;
use hbs_wire::operate::{ChannelFault, ChannelReply, Ticket, decode_reply_line, encode_outcome};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
};

const REFERENCE_SECRET: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

fn reference(name: &str) -> &'static str {
    match name {
        "look" => include_str!("../../../fixtures/s10/control/look.operate"),
        "busy" => include_str!("../../../fixtures/s10/control/busy.operate"),
        "ticket-refused" => include_str!("../../../fixtures/s10/control/ticket-refused.operate"),
        "protocol-unsupported" => {
            include_str!("../../../fixtures/s10/control/protocol-unsupported.operate")
        }
        "hello-required" => include_str!("../../../fixtures/s10/control/hello-required.operate"),
        other => panic!("no reference {other}"),
    }
}

/// The reference's lines after `prefix`, in order.
fn lines(name: &str, prefix: &str) -> Vec<&'static str> {
    reference(name)
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .collect()
}

fn preview() -> Line {
    let root = Path::new(r"C:\EXAMPLE");
    Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(root.join("claude-adapter.exe")),
            copilot: Ok(root.join("copilot.exe")),
            codex: Ok(CodexPaths {
                node: root.join("node.exe"),
                entry: root.join("codex-acp.js"),
                cli: root.join("codex.exe"),
            }),
            local_app_data: Ok(root.join("local")),
        })
        .unwrap()
}

/// The pipe's client: the test in the server's place.
struct Guest {
    reader: BufReader<File>,
    writer: File,
}

impl Guest {
    fn connect(ticket: &Ticket) -> Guest {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ticket.pipe)
            .unwrap();
        Guest {
            writer: file.try_clone().unwrap(),
            reader: BufReader::new(file),
        }
    }

    fn send(&mut self, line: &str) {
        self.writer.write_all(line.as_bytes()).unwrap();
        self.writer.write_all(b"\n").unwrap();
    }

    /// One line the app wrote, without its LF.
    fn read(&mut self) -> String {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        assert!(line.ends_with('\n'), "{line:?}");
        line.pop();
        line
    }
}

/// A model with an opened conversation and the channel attached to it.
async fn opened(cx: &mut TestAppContext) -> (Entity<Assist>, LaunchTicket, Ticket) {
    cx.executor().allow_parking();
    let model = cx.new(Assist::new);
    let (channel, ticket) = Channel::open().unwrap();
    let launched = model.update(cx, |m, cx| {
        let launched = m.ask_to_launch(preview(), cx).unwrap();
        m.accept_launch(&launched, cx).unwrap();
        assert!(m.opened(&launched, cx));
        m.attach_operations(&launched, Link::ready(channel), cx);
        launched
    });
    model
        .condition::<AssistEvent>(cx, |m, _| {
            matches!(m.operations().channel, ChannelState::AwaitingServer)
        })
        .await;
    (model, launched, ticket)
}

/// The reference's greeting with the channel's own secret.
fn greeting(name: &str, ticket: &Ticket) -> String {
    lines(name, "p> ")[0].replace(REFERENCE_SECRET, &ticket.secret)
}

async fn greeted(cx: &mut TestAppContext, model: &Entity<Assist>, ticket: &Ticket) -> Guest {
    let mut guest = Guest::connect(ticket);
    guest.send(&greeting("look", ticket));
    assert_eq!(guest.read(), lines("look", "p< ")[0]);
    model
        .condition::<AssistEvent>(cx, |m, _| {
            matches!(m.operations().channel, ChannelState::Open { .. })
        })
        .await;
    guest
}

async fn cards(cx: &mut TestAppContext, model: &Entity<Assist>, count: usize) {
    model
        .condition::<AssistEvent>(cx, move |m, _| m.operations().cards.len() == count)
        .await;
}

/// The outcome of a reference's answer line.
fn outcome(line: &str) -> Outcome {
    match decode_reply_line(line.as_bytes()).unwrap() {
        ChannelReply::Answered { outcome, .. } => outcome,
        other => panic!("{other:?}"),
    }
}

/// AC 3 (`look.operate` on the pipe): the greeting with the ticket's secret is answered and the
/// channel is `Open`; the turn's request is a card the assembly checks, that performs with no
/// approval and whose answer reaches the pipe as the reference's bytes. Catches a channel the
/// model does not take, a request lost between the pipe and the model, and an answer that does
/// not reach the pipe.
#[gpui::test]
async fn a_look_operation_goes_from_the_pipe_to_its_card_and_back(cx: &mut TestAppContext) {
    let (model, _launched, ticket) = opened(cx).await;
    let mut guest = greeted(cx, &model, &ticket).await;
    model.update(cx, |m, cx| m.begin_prompt("look".into(), cx).unwrap());
    guest.send(lines("look", "p> ")[1]);
    cards(cx, &model, 1).await;
    assert!(matches!(
        model.read_with(cx, |m, _| m.operations().cards[0].state.clone()),
        CardState::Checking
    ));
    let answer = lines("look", "p< ")[1];
    model.update(cx, |m, cx| {
        m.card_available(1, cx).unwrap();
        m.finish_operation(1, outcome(answer), cx).unwrap();
    });
    cx.run_until_parked();
    assert_eq!(guest.read(), answer);
}

/// AC 3 (`ticket-refused`, `protocol-unsupported`, `hello-required`): a first message that is
/// not this channel's greeting is refused with the reference's bytes and the pipe closed, and
/// the model's channel ends with the reason the conversation shows (`AI 조작 · 쓸 수
/// 없음(통로 인증 실패)` or `(통로 규약 오류 <이름>)`). Catches a channel that takes another secret
/// or protocol, and an end the model does not show.
#[gpui::test]
async fn a_refused_first_message_ends_the_models_channel(cx: &mut TestAppContext) {
    for (name, end) in [
        ("ticket-refused", ChannelEnd::TicketRefused),
        (
            "protocol-unsupported",
            ChannelEnd::Protocol(ChannelFault::protocol_unsupported().message().into()),
        ),
        (
            "hello-required",
            ChannelEnd::Protocol(ChannelFault::HelloRequired.message().into()),
        ),
    ] {
        let (model, _launched, ticket) = opened(cx).await;
        let mut guest = Guest::connect(&ticket);
        // The wrong secret is the reference's own; the other two greet with the ticket's.
        let first = if name == "ticket-refused" {
            lines(name, "p> ")[0].to_owned()
        } else {
            greeting(name, &ticket)
        };
        guest.send(&first);
        assert_eq!(guest.read(), lines(name, "p< ")[0], "{name}");
        let mut rest = Vec::new();
        guest.reader.read_to_end(&mut rest).ok();
        assert!(
            rest.is_empty(),
            "{name}: the pipe is closed after the refusal"
        );
        let expected = end.clone();
        model
            .condition::<AssistEvent>(cx, move |m, _| {
                matches!(&m.operations().channel, ChannelState::Ended(end) if *end == expected)
            })
            .await;
    }
}

/// AC 3 (`busy.operate` on the pipe): a second request before the first card has ended is
/// refused `busy` at once, and the first goes on to the person's [거부]; both answers reach the
/// pipe as the reference's bytes, in its order. Catches a second card checked while one waits.
#[gpui::test]
async fn a_second_request_while_one_waits_is_busy_on_the_pipe(cx: &mut TestAppContext) {
    let (model, _launched, ticket) = opened(cx).await;
    let mut guest = greeted(cx, &model, &ticket).await;
    model.update(cx, |m, cx| m.begin_prompt("busy".into(), cx).unwrap());
    let sent = lines("busy", "p> ");
    let answers = lines("busy", "p< ");
    guest.send(sent[1]);
    cards(cx, &model, 1).await;
    model.update(cx, |m, cx| m.card_available(1, cx).unwrap());
    guest.send(sent[2]);
    cards(cx, &model, 2).await;
    cx.run_until_parked();
    assert_eq!(guest.read(), answers[1]);
    model.update(cx, |m, cx| {
        m.answer_card(1, CardAnswer::Refuse, cx).unwrap()
    });
    cx.run_until_parked();
    assert_eq!(guest.read(), answers[2]);
}

/// The model's answers are written by the channel's task, off the foreground: an answer longer
/// than the pipe's buffer is taken by `finish_operation` while nothing reads the pipe, the
/// conversation's close is taken right after it, and the line reaches the server whole once it
/// reads, before the app closes the pipe. Catches an answer dropped, cut or written after the
/// close, and a close that comes before the answers asked before it.
#[gpui::test]
async fn a_long_answer_is_written_whole_before_the_close(cx: &mut TestAppContext) {
    let (model, _launched, ticket) = opened(cx).await;
    let guest = greeted(cx, &model, &ticket).await;
    let Guest { mut reader, writer } = guest;
    let mut writer = writer;
    model.update(cx, |m, cx| m.begin_prompt("long".into(), cx).unwrap());
    writer
        .write_all(lines("look", "p> ")[1].as_bytes())
        .unwrap();
    writer.write_all(b"\n").unwrap();
    cards(cx, &model, 1).await;
    // The reference's get_state answer with a document name of 200 KB: more than the pipe's
    // 64 KB buffer.
    let long =
        lines("look", "p< ")[1].replace("welcome.hbt", &format!("{}.hbt", "x".repeat(200 * 1024)));
    let answer = outcome(&long);
    let expected = encode_outcome(&hbs_wire::operate::RequestId("op:2".into()), &answer).unwrap();
    assert_eq!(expected, long);
    model.update(cx, |m, cx| {
        m.card_available(1, cx).unwrap();
        m.finish_operation(1, answer, cx).unwrap();
        m.closing(cx);
    });
    assert!(matches!(
        model.read_with(cx, |m, _| m.operations().channel.clone()),
        ChannelState::Ended(ChannelEnd::Closed)
    ));
    let server = std::thread::spawn(move || {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).ok();
        (line, rest)
    });
    cx.run_until_parked();
    let (line, rest) = server.join().unwrap();
    assert_eq!(line.trim_end_matches('\n'), expected);
    assert!(
        rest.is_empty(),
        "nothing after the answer: the app closed the pipe"
    );
    drop(writer);
}
