//! The channel's task with a real channel (`hbs_control_mcp::host::Channel`) whose pipe client is
//! the test (contract 59, 5 and 10; AIC-CLOSE): the model's close does not wait for the server.
//! The test plays the model's part on the task's commands and deliveries, and the server's on
//! the pipe: it greets with the channel's own secret and then reads only what a case says.
//!
//! An answer longer than the pipe's buffer is one whose write waits for the guest: the guest
//! takes its first byte (so the write has begun) and no more, and the rest does not fit the
//! buffer.
//!
//! A read that waits for the app runs on a thread of its own and the test awaits it, as it
//! awaits the task: what does not come fails the test at the scheduler's limit for a parked
//! test instead of holding the test's thread. The one test whose reads hold the test's thread
//! (so that the task gets no turn meanwhile) polls the task itself, without an executor, and
//! runs in the bounded supervisor of `hbs_testkit`.

use super::*;
use gpui::TestAppContext;
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::operate::{ChannelReply, Refusal, Ticket, decode_reply_line};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::time::Duration;

/// The limits of a supervised case: test constants, not product timeouts.
const LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(10),
};
/// The message of the panic a test's channel thread stops by.
const STOP: &str = "EXAMPLE stop of the channel's thread";

const LOOK: &str = include_str!("../../../../../fixtures/s10/control/look.operate");
const CHANNEL_CLOSED: &str =
    include_str!("../../../../../fixtures/s10/control/channel-closed.operate");
const BUSY: &str = include_str!("../../../../../fixtures/s10/control/busy.operate");
/// The hand ticket's secret, which the references' greetings carry.
const REFERENCE_SECRET: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

/// The reference's lines after `head`, in order.
fn lines(reference: &'static str, head: &str) -> Vec<&'static str> {
    reference
        .lines()
        .filter_map(|line| line.strip_prefix(head))
        .collect()
}

/// The request and the outcome of a reference's answer line.
fn answer_of(line: &str) -> (RequestId, Outcome) {
    match decode_reply_line(line.as_bytes()) {
        Ok(ChannelReply::Answered { id, outcome }) => (id, outcome),
        other => panic!("not an answer: {other:?}"),
    }
}

/// The look's answer (`look.operate`, `op:2`) with a document name of 200 KB: its line is longer
/// than the pipe's 64 KB buffer.
fn long_answer() -> (RequestId, Outcome) {
    let long =
        lines(LOOK, "p< ")[1].replace("welcome.hbt", &format!("{}.hbt", "x".repeat(200 * 1024)));
    answer_of(&long)
}

/// The pipe's client: the test in the server's place.
struct Guest {
    file: File,
    pending: Vec<u8>,
}

impl Guest {
    /// Joins the channel's pipe and greets with the reference's greeting (the channel's secret),
    /// then reads the channel's answer.
    fn greeted(ticket: &Ticket) -> Guest {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ticket.pipe)
            .unwrap_or_else(|error| panic!("{}: {error}", ticket.pipe));
        let mut guest = Guest {
            file,
            pending: Vec::new(),
        };
        let greeting = lines(LOOK, "p> ")[0].replace(REFERENCE_SECRET, &ticket.secret);
        guest
            .file
            .write_all(format!("{greeting}\n").as_bytes())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(guest.line().as_deref(), Some(lines(LOOK, "p< ")[0]));
        guest
    }

    /// The next line the app wrote, without its LF; `None` at the end of the pipe.
    fn line(&mut self) -> Option<String> {
        loop {
            if let Some(at) = self.pending.iter().position(|byte| *byte == b'\n') {
                let rest = self.pending.split_off(at + 1);
                let mut line = std::mem::replace(&mut self.pending, rest);
                line.pop();
                return Some(String::from_utf8(line).unwrap_or_else(|error| panic!("{error}")));
            }
            let mut chunk = [0_u8; 64 * 1024];
            match self.file.read(&mut chunk) {
                Ok(0) => {
                    assert!(self.pending.is_empty(), "bytes without an LF at the end");
                    return None;
                }
                Ok(count) => self.pending.extend_from_slice(&chunk[..count]),
                Err(error) => panic!("reading the pipe failed: {error}"),
            }
        }
    }

    /// Waits for one byte the app writes and takes it.
    async fn take_byte(&mut self) -> u8 {
        assert!(self.pending.is_empty(), "bytes read before");
        let mut file = self.reader();
        off_thread(move || {
            let mut byte = [0_u8; 1];
            file.read_exact(&mut byte)
                .unwrap_or_else(|error| panic!("reading the pipe failed: {error}"));
            byte[0]
        })
        .await
    }

    /// The bytes left up to the pipe's end.
    async fn rest(&mut self) -> Vec<u8> {
        let mut rest = std::mem::take(&mut self.pending);
        let mut file = self.reader();
        let more = off_thread(move || {
            let mut more = Vec::new();
            file.read_to_end(&mut more)
                .unwrap_or_else(|error| panic!("reading the pipe failed: {error}"));
            more
        })
        .await;
        rest.extend(more);
        rest
    }

    /// Another handle of the guest's end, for a read on another thread.
    fn reader(&self) -> File {
        self.file
            .try_clone()
            .unwrap_or_else(|error| panic!("{error}"))
    }
}

/// Runs `read` on a thread of its own and awaits what it gives.
async fn off_thread<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, read_out) = oneshot::channel();
    thread::spawn(move || {
        // The test has gone when no one awaits the read.
        let _ = done.send(read());
    });
    read_out.await.expect("the read's thread panicked")
}

/// The task over a channel whose guest has greeted, and the model's ends of it.
struct Started {
    guest: Guest,
    commands: Option<mpsc::UnboundedSender<Command>>,
    deliveries: mpsc::Receiver<Delivery>,
    task: gpui::Task<()>,
}

impl Started {
    /// The task over a new channel, once it has handed over the greeting's event.
    async fn new(cx: &mut TestAppContext) -> Started {
        Started::serving(cx, serve).await
    }

    /// [`Started::new`], with the channel's thread serving the orders by `serve`.
    async fn serving(cx: &mut TestAppContext, serve: Serve) -> Started {
        cx.executor().allow_parking();
        let (channel, ticket) = Channel::open().unwrap_or_else(|error| panic!("{error}"));
        let guest = Guest::greeted(&ticket);
        let (commands, orders) = mpsc::unbounded();
        let (deliveries, mut delivered) = mpsc::channel(DELIVERIES);
        let task = cx
            .executor()
            .spawn(drive_with(channel, orders, deliveries, serve));
        let greeting = delivered.next().await;
        assert!(
            matches!(
                greeting,
                Some(Delivery::Event(ChannelEvent::Connected { .. }))
            ),
            "{greeting:?}"
        );
        Started {
            guest,
            commands: Some(commands),
            deliveries: delivered,
            task,
        }
    }

    fn send(&mut self, command: Command) {
        self.commands
            .as_ref()
            .unwrap_or_else(|| panic!("the link was dropped"))
            .unbounded_send(command)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    /// An answer longer than the pipe's buffer, whose write has begun and waits for the guest.
    async fn long_answer_waits(&mut self, cx: &mut TestAppContext) {
        let (id, outcome) = long_answer();
        self.send(Command::Reply {
            card: 1,
            id,
            outcome,
        });
        // The task hands the answer to its thread, which writes it.
        cx.run_until_parked();
        assert_eq!(self.guest.take_byte().await, b'{');
    }

    /// What the task delivered after the greeting's event, once it has ended: nothing (no
    /// answer was told as not written, no event after the model's close, and the channel's end
    /// is the model's own close).
    fn delivered_the_greeting_only(&mut self) {
        let delivered = self.delivered();
        assert!(delivered.is_empty(), "{delivered:?}");
    }

    /// What the task delivered after the greeting's event and the test has not taken yet.
    fn delivered(&mut self) -> Vec<Delivery> {
        let mut delivered = Vec::new();
        while let Ok(delivery) = self.deliveries.try_recv() {
            delivered.push(delivery);
        }
        delivered
    }
}

/// A channel's thread that gives the events' futures as [`serve`] does and stops by a panic
/// (with [`STOP`]) at the first answer, before it writes anything of it.
fn stops_at_the_first_answer(
    channel: &mut Channel,
    orders: &std::sync::mpsc::Receiver<Order>,
    _: &mpsc::UnboundedSender<Report>,
    _: &AtomicU64,
) {
    for order in orders {
        match order {
            Order::NextEvent(give) => {
                let _ = give.send(channel.next_event());
            }
            Order::Reply(_) | Order::Last(_) => panic!("{STOP}"),
        }
    }
}

/// AC 4 (the model drops the link): an answer the server does not read is being written, and
/// the model drops the link. The task ends (its future completes) without the guest reading on
/// or closing its end, and the guest then reads the pipe's end without the answer's whole line.
/// Catches a close that waits for the answer (the task would not end while the guest does not
/// read), and an answer written whole after the close.
#[gpui::test]
async fn a_dropped_link_does_not_wait_for_an_answer_the_server_does_not_read(
    cx: &mut TestAppContext,
) {
    let mut started = Started::new(cx).await;
    started.long_answer_waits(cx).await;
    drop(started.commands.take());
    (&mut started.task).await;
    let rest = started.guest.rest().await;
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the close ({} bytes)",
        rest.len()
    );
    started.delivered_the_greeting_only();
}

/// The task the executor drops (as it drops a task it lets go of) while an answer the server
/// does not read is being written, and while the model still holds the link, closes its channel
/// (`hbs_assist.md`, 「닫기는 서버를 기다리지 않는다」): the waiting answer ends, and the guest,
/// which has neither read on nor closed its end, then reads the pipe's end without the answer's
/// whole line; nothing is handed over. Catches a `Closing` whose drop does not close the
/// channel: the answer would wait for the guest, whose read to the end would then take the line
/// whole before the thread closes the channel.
#[gpui::test]
async fn a_task_the_executor_drops_closes_its_channel(cx: &mut TestAppContext) {
    let mut started = Started::new(cx).await;
    started.long_answer_waits(cx).await;
    drop(std::mem::replace(&mut started.task, gpui::Task::ready(())));
    // The executor drops the task's future when it runs the cancelled task.
    cx.run_until_parked();
    let rest = started.guest.rest().await;
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the task was dropped ({} bytes)",
        rest.len()
    );
    started.delivered_the_greeting_only();
}

/// A panic of the channel's thread (it serves the greeting's event, then stops at the first
/// answer before writing it) is the channel's end with the panic's text, `Ended(Io(..))`, while
/// the model still holds the link: nothing else is handed over (no `Ended(Closed)` of the close
/// that follows the panic, before or after it), the task ends, and the guest reads the pipe's
/// end and no byte. Catches the panic told as the app's own close `Ended(Closed)` (the
/// conversation-close review's F2), a panic's text lost, and a task or a pipe that the panic
/// leaves open.
#[gpui::test]
async fn a_panic_of_the_channels_thread_is_the_channels_end_with_its_text(cx: &mut TestAppContext) {
    let mut started = Started::serving(cx, stops_at_the_first_answer).await;
    let (id, outcome) = answer_of(lines(BUSY, "p< ")[1]);
    started.send(Command::Reply {
        card: 2,
        id,
        outcome,
    });
    (&mut started.task).await;
    let delivered = started.delivered();
    assert!(
        matches!(
            delivered.as_slice(),
            [Delivery::Event(ChannelEvent::Ended(ChannelEnd::Io(text)))] if text == STOP
        ),
        "{delivered:?}"
    );
    assert_eq!(started.guest.rest().await, b"");
    assert!(started.commands.is_some(), "the model still holds the link");
}

/// The text of a panic is its message, a `&str` or a `String` as the panic gave it, else the
/// spelling of what it gave. Catches a `String` message told by its `Debug` spelling (the
/// panic of `panic!` with arguments) and a message told with quotes.
#[test]
fn a_panic_is_told_by_its_message_or_by_the_spelling_of_what_it_gave() {
    assert_eq!(panic_text(&"EXAMPLE stop"), "EXAMPLE stop");
    assert_eq!(
        panic_text(&String::from("EXAMPLE stop 2")),
        "EXAMPLE stop 2"
    );
    assert_eq!(panic_text(&7_u8), "Any { .. }");
}

/// Answers the task has taken are written by the channel's thread without another turn of the
/// task: the two answers of `busy.operate`, sent before one turn of the task, reach the guest in
/// their order while the task is not polled again. The test polls the task itself (no
/// executor): until it has handed over the greeting's event, then once after the two answers,
/// and not again until both lines are read. A turn of an executor would not do: the test could
/// not know that the turn it ran took the answers (LOAD-11: the channel's thread may have woken
/// the task in that turn and so absorbed the test's wake, the task's run then coming after the
/// turn). Catches answers that wait for the task to take the channel back between them: the
/// second would wait for a poll the test does not give, so the worker would not end, and the
/// supervisor fails the test at its case limit with the worker's output (the reads hold the
/// test's thread).
#[test]
fn answers_taken_are_written_without_the_tasks_next_turn() {
    if supervise(
        "operate::link::tests::answers_taken_are_written_without_the_tasks_next_turn",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (channel, ticket) = Channel::open().unwrap_or_else(|error| panic!("{error}"));
    let mut guest = Guest::greeted(&ticket);
    let (commands, orders) = mpsc::unbounded();
    let (deliveries, mut delivered) = mpsc::channel(DELIVERIES);
    let mut task = std::pin::pin!(drive_with(channel, orders, deliveries, serve));
    let waker = std::task::Waker::from(Arc::new(Unpark(thread::current())));
    let mut turn = std::task::Context::from_waker(&waker);
    // The task's turns until it has handed over the greeting's event, parked between wakes.
    let greeting = loop {
        assert!(task.as_mut().poll(&mut turn).is_pending(), "the task ended");
        if let Ok(delivery) = delivered.try_recv() {
            break delivery;
        }
        thread::park();
    };
    assert!(
        matches!(greeting, Delivery::Event(ChannelEvent::Connected { .. })),
        "{greeting:?}"
    );
    let answered = lines(BUSY, "p< ");
    for (line, card) in [(answered[1], 2), (answered[2], 1)] {
        let (id, outcome) = answer_of(line);
        commands
            .unbounded_send(Command::Reply { card, id, outcome })
            .unwrap_or_else(|error| panic!("{error}"));
    }
    // One turn: the task takes both answers in it (a command comes before the events' futures).
    assert!(task.as_mut().poll(&mut turn).is_pending(), "the task ended");
    assert_eq!(guest.line().as_deref(), Some(answered[1]));
    assert_eq!(guest.line().as_deref(), Some(answered[2]));
    // The model drops the link; the task's turns until it ends.
    drop(commands);
    while task.as_mut().poll(&mut turn).is_pending() {
        thread::park();
    }
    assert_eq!(guest.line(), None);
    let mut after = Vec::new();
    while let Ok(delivery) = delivered.try_recv() {
        after.push(delivery);
    }
    assert!(after.is_empty(), "{after:?}");
}

/// Wakes the test's thread, which polls a task itself and parks between its turns.
struct Unpark(thread::Thread);

impl std::task::Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// The conversation's close with its last answer while no answer is being written (contract
/// 59, 5; `channel-closed.operate`): the pipe takes the answer at once, so the guest, which has
/// read nothing since the greeting, finds the reference's answer line, then the pipe's end; the
/// task ends. Catches a close that drops its last answer (as a close before it would) and one
/// that leaves the pipe open.
#[gpui::test]
async fn the_close_writes_its_last_answer_when_the_pipe_takes_it(cx: &mut TestAppContext) {
    let mut started = Started::new(cx).await;
    let answered = lines(CHANNEL_CLOSED, "p< ")[1];
    let (id, outcome) = answer_of(answered);
    assert!(matches!(
        outcome,
        Outcome::Refused {
            card: 1,
            by: Refusal::ConversationClosed
        }
    ));
    started.send(Command::Close {
        card: 1,
        id,
        outcome,
    });
    drop(started.commands.take());
    (&mut started.task).await;
    assert_eq!(started.guest.line().as_deref(), Some(answered));
    assert_eq!(started.guest.line(), None);
    started.delivered_the_greeting_only();
}

/// The conversation's close with its last answer while an answer the server does not read is
/// being written: that answer ends, the last answer is not written after it, and the task ends;
/// the guest reads no whole line, then the pipe's end. Catches a close that waits for the
/// answer before its last one (the task does not end), and a last answer that reaches the pipe
/// after the cut line, by the task or the channel (the server would read one line of neither).
#[gpui::test]
async fn the_last_answer_is_not_written_after_an_answer_the_close_ended(cx: &mut TestAppContext) {
    let mut started = Started::new(cx).await;
    started.long_answer_waits(cx).await;
    let (id, outcome) = answer_of(lines(CHANNEL_CLOSED, "p< ")[1]);
    started.send(Command::Close {
        card: 1,
        id,
        outcome,
    });
    drop(started.commands.take());
    (&mut started.task).await;
    let rest = started.guest.rest().await;
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the close ({} bytes)",
        rest.len()
    );
    started.delivered_the_greeting_only();
}

/// A last answer that the pipe does not take at once (the guest reads nothing and the line is
/// longer than the pipe's buffer) is not waited for: the task ends while the guest still reads
/// nothing, and the guest then reads no whole line and the pipe's end. Catches a last answer
/// written with a reply that waits for the server.
#[gpui::test]
async fn a_last_answer_the_pipe_does_not_take_at_once_is_not_waited_for(cx: &mut TestAppContext) {
    let mut started = Started::new(cx).await;
    let (id, outcome) = long_answer();
    started.send(Command::Close {
        card: 1,
        id,
        outcome,
    });
    drop(started.commands.take());
    (&mut started.task).await;
    let rest = started.guest.rest().await;
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the close ({} bytes)",
        rest.len()
    );
    started.delivered_the_greeting_only();
}

/// `ux.md` 1 and 13.1 (package UXR-FIN): a channel error is said in each language, the system's
/// text after the operating system's raw marker, an ended channel in this app's words, a value
/// the codec would not write by the codec's words after the engine's marker; a failed close is
/// the end it met. Catches: the system's text without its marker or with one language's marker
/// in both, an end told by its `Debug` spelling (`Closed`, `TicketRefused`), the codec's refusal
/// told by its `Debug` spelling (`NotCanonical`), a failed close told as `Io` of the spelling of
/// an end it met.
#[test]
fn a_channel_error_is_said_in_each_language_with_its_raw_marker() {
    let said = |error: &ChannelError| {
        [Language::English, Language::Korean].map(|lang| channel_error_in(lang, error))
    };
    assert_eq!(
        said(&ChannelError::Io("EXAMPLE pipe fault".into())),
        [
            "OS raw text: EXAMPLE pipe fault",
            "운영체제 원문: EXAMPLE pipe fault"
        ]
    );
    assert_eq!(
        said(&ChannelError::Ended(ChannelEnd::Closed)),
        ["channel closed", "통로가 닫힘"]
    );
    assert_eq!(
        said(&ChannelError::Ended(ChannelEnd::TicketRefused)),
        ["channel authentication failed", "통로 인증 실패"]
    );
    assert_eq!(
        said(&ChannelError::Ended(ChannelEnd::Protocol(
            "hello-required".into()
        ))),
        [
            "channel protocol error hello-required",
            "통로 규약 오류 hello-required"
        ]
    );
    assert_eq!(
        said(&ChannelError::Ended(ChannelEnd::Io("EXAMPLE gone".into()))),
        [
            "channel closed: OS raw text: EXAMPLE gone",
            "통로가 닫힘: 운영체제 원문: EXAMPLE gone"
        ]
    );
    assert_eq!(
        said(&ChannelError::Unwritable(OperateError::NotCanonical)),
        [
            "Engine raw text: Not in the contract's form",
            "엔진 원문: Not in the contract's form"
        ]
    );
    assert_eq!(
        ended_by(ChannelError::Io("EXAMPLE close".into())),
        ChannelEnd::Io("EXAMPLE close".into())
    );
    assert_eq!(
        ended_by(ChannelError::Ended(ChannelEnd::TicketRefused)),
        ChannelEnd::TicketRefused
    );
}
