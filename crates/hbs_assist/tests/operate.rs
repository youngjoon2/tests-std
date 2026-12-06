//! Contract 59 (6.3, 6.4, 9): the model with a real channel (`hbs_control_mcp::host::Channel`)
//! whose pipe client is the test. The test writes the hand references' `p>` lines (the
//! greeting with the channel's own secret) and reads the `p<` lines the channel and the model
//! write. The card logic against every reference is the unit test `operate::tests`; this test
//! sees the way between the pipe and the model: the greeting and its three refusals, a look
//! operation, one at a time on the pipe, and the close that does not wait for a long answer the
//! server does not read (AIC-CLOSE).
//!
//! Each test runs under the bounded supervisor (`hbs_testkit::supervise`, package FU3-UI). The
//! guest's reads are events: a line's LF or the pipe's end. No read is made on the test's
//! thread: that thread is the test scheduler's only one, and the model's task that hands an
//! answer to the channel's thread runs on it. Each read runs on a thread of its own that the
//! test awaits ([`off_thread`]), so the scheduler runs whatever the read waits for meanwhile,
//! whenever its wake comes (LOAD-11: a read on the test's thread after `run_until_parked` waited
//! forever when the channel's thread had woken the model's task in that turn, and so absorbed
//! the test's own wake, but queued the task only after the turn had ended). No read and no
//! wait of these tests is bounded by a clock of the test: an await that nothing wakes fails at
//! the scheduler's limit for a parked test, and the supervisor bounds the worker in any case.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use gpui::{AppContext, Entity, TestAppContext};
use hbs_assist::{
    Agent, AgentInputs, Assist, AssistEvent, CodexPaths, LaunchTicket, Line,
    operate::{CardAnswer, CardState, ChannelEnd, ChannelState, Link, Outcome},
};
use hbs_control_mcp::host::Channel;
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::operate::{ChannelFault, ChannelReply, Ticket, decode_reply_line, encode_outcome};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    time::Duration,
};

/// The limits of a supervised case: test constants, not product timeouts. No read of the tests
/// waits by them; they end a worker whose read never ends.
const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};

/// Whether this process is the supervisor of `name`: it returns and the worker runs the body.
fn supervised(name: &str) -> bool {
    supervise(name, LIMITS) == Role::Supervisor
}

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

/// The pipe's client: the test in the server's place. Its handle is a synchronous one, whose
/// calls the system serializes (a write would wait for a read in progress), so the test writes
/// only when no read is in progress: every read is awaited before the next write.
struct Guest {
    /// Away while a read holds it on its thread.
    reader: Option<BufReader<File>>,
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
            reader: Some(BufReader::new(file)),
        }
    }

    fn send(&mut self, line: &str) {
        self.writer.write_all(line.as_bytes()).unwrap();
        self.writer.write_all(b"\n").unwrap();
    }

    /// One line the app wrote, without its LF: the event of its LF, read off the scheduler's
    /// thread ([`off_thread`]).
    async fn read(&mut self) -> String {
        let mut reader = self.reader.take().expect("one read at a time");
        let (reader, mut line) = off_thread(move || {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            (reader, line)
        })
        .await;
        self.reader = Some(reader);
        assert!(line.ends_with('\n'), "{line:?}");
        line.pop();
        line
    }

    /// What the app wrote until the pipe's end (the event of the end), read as [`Guest::read`]
    /// reads.
    async fn rest(&mut self) -> Vec<u8> {
        let mut reader = self.reader.take().expect("one read at a time");
        let (reader, rest) = off_thread(move || {
            let mut rest = Vec::new();
            reader.read_to_end(&mut rest).unwrap();
            (reader, rest)
        })
        .await;
        self.reader = Some(reader);
        rest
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
    // The channel's thread answers the greeting: the read waits for that line.
    assert_eq!(guest.read().await, lines("look", "p< ")[0]);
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
    if supervised("a_look_operation_goes_from_the_pipe_to_its_card_and_back") {
        return;
    }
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
    // The model's task hands the answer to the channel's thread; the read waits for its line.
    assert_eq!(guest.read().await, answer);
}

/// AC 3 (`ticket-refused`, `protocol-unsupported`, `hello-required`): a first message that is
/// not this channel's greeting is refused with the reference's bytes and the pipe closed, and
/// the model's channel ends with the reason the conversation shows (`AI 조작 · 쓸 수
/// 없음(통로 인증 실패)` or `(통로 규약 오류 <이름>)`). Catches a channel that takes another secret
/// or protocol, and an end the model does not show.
#[gpui::test]
async fn a_refused_first_message_ends_the_models_channel(cx: &mut TestAppContext) {
    if supervised("a_refused_first_message_ends_the_models_channel") {
        return;
    }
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
        // The channel's thread refuses and closes the pipe: the refusal's line, then the end.
        assert_eq!(guest.read().await, lines(name, "p< ")[0], "{name}");
        let rest = guest.rest().await;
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
    if supervised("a_second_request_while_one_waits_is_busy_on_the_pipe") {
        return;
    }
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
    // The busy answer and then the refusal: each handed to the channel's thread by the model's
    // task, each read as its line.
    assert_eq!(guest.read().await, answers[1]);
    model.update(cx, |m, cx| {
        m.answer_card(1, CardAnswer::Refuse, cx).unwrap()
    });
    assert_eq!(guest.read().await, answers[2]);
}

/// The order of the hang LOAD-11 found, made certain: the wake that lets the model hand an
/// answer over reaches the scheduler from another thread after the test's turn has ended, while
/// the guest waits for that answer. Here the other thread is the test's own: it wakes a
/// foreground task that gives the look's outcome to the model. In the hang it was the channel's
/// thread, whose wake of the model's task (the next event's future) had marked the task
/// scheduled before the test's command could, so the test's wake queued nothing and the task's
/// runnable came after `run_until_parked` had returned. The guest's read waits off the
/// scheduler's thread, so the scheduler runs what the late wake queued and the answer comes as
/// the reference's bytes. Catches a guest read that blocks the scheduler's only thread: the
/// answer is then never handed over, the worker waits for ever and the supervisor fails the
/// case at its limit.
#[gpui::test]
async fn an_answer_whose_wake_comes_after_the_turn_reaches_the_waiting_guest(
    cx: &mut TestAppContext,
) {
    if supervised("an_answer_whose_wake_comes_after_the_turn_reaches_the_waiting_guest") {
        return;
    }
    let (model, _launched, ticket) = opened(cx).await;
    let mut guest = greeted(cx, &model, &ticket).await;
    model.update(cx, |m, cx| m.begin_prompt("look".into(), cx).unwrap());
    guest.send(lines("look", "p> ")[1]);
    cards(cx, &model, 1).await;
    model.update(cx, |m, cx| m.card_available(1, cx).unwrap());
    let answer = lines("look", "p< ")[1];
    let (wake, woken) = futures::channel::oneshot::channel::<()>();
    let finishing = model.clone();
    cx.spawn(move |mut cx| async move {
        woken.await.unwrap();
        finishing.update(&mut cx, |m, cx| {
            m.finish_operation(1, outcome(answer), cx).unwrap();
        });
    })
    .detach();
    // The turn ends with the task waiting for the wake: the card performs, nothing is answered.
    cx.run_until_parked();
    assert!(matches!(
        model.read_with(cx, |m, _| m.operations().cards[0].state.clone()),
        CardState::Performing(_)
    ));
    std::thread::spawn(move || wake.send(()).unwrap());
    assert_eq!(guest.read().await, answer);
}

/// AC 4 of AIC-CLOSE (contract 59, 5 and 10): the conversation's close does not wait for the
/// server. The model's answer is written by the channel's task off the foreground; an answer
/// longer than the pipe's buffer is being written (the guest takes its first byte, so the write
/// has begun, and reads no more: the rest does not fit the buffer). The person closes the
/// conversation: `closing` returns on the foreground while that answer waits, the channel is
/// `Ended(Closed)`, and the pipe's end comes to the guest, which has neither closed its end nor
/// read on, without the answer's whole line. Catches a close that waits for the server to read
/// (the pipe stays open), one that blocks the foreground, and an answer written whole after the
/// close.
#[gpui::test]
async fn a_long_answer_the_server_does_not_read_ends_with_the_close(cx: &mut TestAppContext) {
    if supervised("a_long_answer_the_server_does_not_read_ends_with_the_close") {
        return;
    }
    let (model, _launched, ticket) = opened(cx).await;
    let guest = greeted(cx, &model, &ticket).await;
    let Guest { reader, writer } = guest;
    let reader = reader.expect("no read in progress");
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
    });
    // The channel's task hands the answer to its thread, which writes it. The guest's reads
    // that wait for the app run on a thread the test awaits, so that the close's turn can run
    // meanwhile: what does not come fails the test at the scheduler's limit for a parked test,
    // and the supervisor bounds the worker in any case.
    cx.run_until_parked();
    assert!(reader.buffer().is_empty());
    let mut file = reader.into_inner();
    let (mut file, first) = off_thread(move || {
        let mut first = [0_u8; 1];
        file.read_exact(&mut first).unwrap();
        (file, first[0])
    })
    .await;
    assert_eq!(first, long.as_bytes()[0]);
    model.update(cx, |m, cx| m.closing(cx));
    assert!(matches!(
        model.read_with(cx, |m, _| m.operations().channel.clone()),
        ChannelState::Ended(ChannelEnd::Closed)
    ));
    // The guest reads on only after the channel's task has closed the channel: the close's
    // turn runs it. No other thread wakes the task now (the channel's thread is in the answer's
    // write, the reader waits for a line), so the turn ends with the close made, and the close
    // has ended the waiting write before it returned (LOAD-11). Read on before it, the guest
    // would take the whole line from a write that still waits.
    cx.run_until_parked();
    let rest = off_thread(move || {
        let mut rest = Vec::new();
        file.read_to_end(&mut rest).unwrap();
        rest
    })
    .await;
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the close ({} bytes)",
        rest.len()
    );
    drop(writer);
}

/// Runs `read` (a read of the pipe that waits for the app) on a thread of its own and awaits
/// what it gives.
async fn off_thread<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, read_out) = futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        // The test has gone when no one awaits the read.
        let _ = done.send(read());
    });
    read_out.await.unwrap()
}
