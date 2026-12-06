//! The app's end of one conversation's operation channel (contract 59, 6.2 to 6.4): the named
//! pipe the app makes (this user only, remote clients refused, one instance), the ticket that
//! names it, and the messages the server sends. Owned by `hbs_assist`, one per conversation.
//! Reads run on a background thread; the model polls [`Channel::next_event`] on its executor.
//!
//! The channel carries messages; it judges no operation. What it checks is the contract's
//! first message (6.3): a greeting, with the ticket's secret, of protocol 1. A first message that
//! fails gets its error reply and the pipe is closed; so is a later line that is not one of the
//! contract's messages (6.4), without a reply (the contract writes none for the channel). The
//! pipe has one instance and is not offered again: once its client has gone, the channel is over.
//!
//! A reply waits while the server does not read the pipe. The app ends such a wait by closing
//! the channel from another thread with a [`Closer`] (contract 59, 10: the close that does not
//! take the channel), and writes its last answer before the close with
//! [`Channel::reply_without_waiting`], which does not wait at all.

mod descriptor;
mod random;

use crate::pipe::{self, Done, Event, Line, Lines, excerpt, is_pipe_end};
use futures::future::BoxFuture;
use hbs_wire::operate::{
    CHANNEL_PROTOCOL, ChannelFault, ChannelMessage, OperateError, Operation, Outcome, PIPE_HEX_LEN,
    PIPE_PREFIX, RequestId, SECRET_HEX_LEN, Ticket, decode_channel_line, encode_channel_fault,
    encode_hello_reply, encode_outcome,
};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{ERROR_NOT_FOUND, HANDLE};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::IO::CancelIoEx;
use windows::Win32::System::Pipes::{
    CreateNamedPipeW, NAMED_PIPE_MODE, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::core::HSTRING;

/// How many events wait for the model at most; the reader waits for room beyond that, so a
/// client that floods the pipe is held back by the pipe itself.
const EVENT_CAPACITY: usize = 16;
/// The pipe's buffer sizes the system is asked for (advisory; a longer line still passes).
const PIPE_BUFFER_BYTES: u32 = 64 * 1024;
/// The pipe's mode (6.3): bytes, blocking calls, no client from another computer.
const PIPE_MODE: NAMED_PIPE_MODE = NAMED_PIPE_MODE(
    PIPE_TYPE_BYTE.0 | PIPE_READMODE_BYTE.0 | PIPE_WAIT.0 | PIPE_REJECT_REMOTE_CLIENTS.0,
);

/// One conversation's channel. Made by [`Channel::open`]; closing it closes the pipe.
pub struct Channel {
    shared: Arc<Shared>,
    reader: Option<JoinHandle<()>>,
}

/// Closes a channel without taking it ([`Channel::closer`]): from any thread, while the owner
/// may be in a [`Channel::reply`] that waits for the server, and without waiting itself. Every
/// copy closes the same channel; a closer that outlives its channel closes nothing more.
#[derive(Clone)]
pub struct Closer {
    shared: Arc<Shared>,
}

/// What the app reads from the channel, in the order it arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelEvent {
    /// The server greeted with the ticket's secret and the app's protocol.
    Connected { server_version: String },
    /// One operation the agent asks for. The app answers it with [`Channel::reply`].
    Request { id: RequestId, operation: Operation },
    /// The agent cancelled the request `id` (`operate.withdraw`).
    Withdrawn { id: RequestId },
    /// The channel ended; no event follows.
    Ended(ChannelEnd),
}

/// Why the channel ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelEnd {
    /// The server closed its end (a read or a write of the app met it), or the app closed the
    /// channel.
    Closed,
    /// The greeting's secret was not the ticket's (`ticket_refused`): the app closed the pipe.
    TicketRefused,
    /// The first message was refused for its form (6.3: `hello_required` before a greeting,
    /// `protocol_unsupported` for another protocol; the app closed the pipe), or a later line is
    /// not this contract's message (a bounded excerpt as received).
    Protocol(String),
    /// The pipe failed for another cause than its end: the system's text.
    Io(String),
}

/// Why the channel could not be made or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelError {
    /// The channel has ended. A write that met the server's end gone is `Ended(Closed)`.
    Ended(ChannelEnd),
    /// A system call failed for another cause than the pipe's end: its text.
    Io(String),
    /// The outcome is not one the codec writes as a channel line (`encode_outcome`'s cause: a
    /// card 0, an empty reason, facts that are not one object, a line over the bound). Nothing
    /// was written; the channel goes on.
    Unwritable(OperateError),
}

impl std::fmt::Display for ChannelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChannelError::Ended(end) => write!(f, "the operation channel ended: {end:?}"),
            ChannelError::Io(text) => f.write_str(text),
            ChannelError::Unwritable(error) => write!(f, "the answer was not written: {error}"),
        }
    }
}

impl std::error::Error for ChannelError {}

impl Channel {
    /// Makes the pipe of a new conversation with a new random name and secret, and the ticket
    /// that names them. The caller writes the ticket into the conversation folder (`hbs_agent`).
    pub fn open() -> Result<(Channel, Ticket), ChannelError> {
        let io = |error: io::Error| ChannelError::Io(error.to_string());
        let ticket = Ticket {
            pipe: format!("{PIPE_PREFIX}{}", random::hex(PIPE_HEX_LEN).map_err(io)?),
            secret: random::hex(SECRET_HEX_LEN).map_err(io)?,
        };
        let pipe = make_pipe(&ticket.pipe).map_err(io)?;
        let at_once = Event::new().map_err(io)?;
        at_once.set().map_err(io)?;
        let shared = Arc::new(Shared {
            calls: raw(&pipe).0 as isize,
            state: Mutex::new(State::default()),
            room: Condvar::new(),
            writer: Mutex::new(Writer {
                pipe: PipeState::Open(pipe),
                done: Event::new().map_err(io)?,
            }),
            stop: Event::new().map_err(io)?,
            at_once,
        });
        let reading = Arc::clone(&shared);
        let secret = ticket.secret.clone();
        let reader = thread::Builder::new()
            .name("hbs_control_mcp channel".to_owned())
            .spawn(move || read_channel(&reading, &secret))
            .map_err(io)?;
        Ok((
            Channel {
                shared,
                reader: Some(reader),
            },
            ticket,
        ))
    }

    /// The next event of the channel. After [`ChannelEvent::Ended`] the future gives
    /// [`ChannelError::Ended`]. One future at a time: the one polled last is the one woken.
    pub fn next_event(&mut self) -> BoxFuture<'static, Result<ChannelEvent, ChannelError>> {
        let shared = Arc::clone(&self.shared);
        Box::pin(futures::future::poll_fn(move |context| {
            shared.poll_event(context)
        }))
    }

    /// Answers the request `request` with `outcome` (6.4). Returns once the line is written to
    /// the pipe. When the server's end has gone (the server ended) the line is not written and
    /// the error is `Ended(Closed)`, also before the events have come to that end; a write that
    /// fails otherwise is `Io`. A [`Closer`] that closes the channel while the line waits for
    /// the server ends the wait: the line is not written whole and the error is `Ended(Closed)`.
    pub fn reply(&self, request: &RequestId, outcome: &Outcome) -> Result<(), ChannelError> {
        if let Some(end) = lock(&self.shared.state).end.clone() {
            return Err(ChannelError::Ended(end));
        }
        let line = encode_outcome(request, outcome).map_err(ChannelError::Unwritable)?;
        self.shared
            .write_line(&line, &self.shared.stop)
            .map_err(|unwritten| match unwritten {
                Unwritten::Ended(end) => ChannelError::Ended(end),
                Unwritten::Failed(text) => ChannelError::Io(text),
                // The app closed the channel (a closer, or `close`) while the line waited.
                Unwritten::Stopped => ChannelError::Ended(ChannelEnd::Closed),
            })
    }

    /// Answers as [`Channel::reply`] does, without waiting for the server: the line is written
    /// when the pipe takes it whole at once. When it does not (the server does not read and the
    /// pipe has no room for the line), the line is not written whole and the channel closes as
    /// a [`Closer`] closes it: the error is `Ended(Closed)`. The app's last answer before it
    /// closes the channel (contract 59, 5: the conversation's close). Lines are written one at
    /// a time: a [`Channel::reply`] of another thread that waits for the server is waited for
    /// (a closer ends that wait).
    pub fn reply_without_waiting(
        &self,
        request: &RequestId,
        outcome: &Outcome,
    ) -> Result<(), ChannelError> {
        if let Some(end) = lock(&self.shared.state).end.clone() {
            return Err(ChannelError::Ended(end));
        }
        let line = encode_outcome(request, outcome).map_err(ChannelError::Unwritable)?;
        match self.shared.write_line(&line, &self.shared.at_once) {
            Ok(()) => Ok(()),
            Err(Unwritten::Ended(end)) => Err(ChannelError::Ended(end)),
            Err(Unwritten::Failed(text)) => Err(ChannelError::Io(text)),
            // A line not taken whole may be in the pipe in part: the channel cannot go on.
            Err(Unwritten::Stopped) => {
                self.shared.close_now()?;
                Err(ChannelError::Ended(ChannelEnd::Closed))
            }
        }
    }

    /// A [`Closer`] of this channel: it closes the channel without taking it, so that a reply
    /// that waits for the server can be ended while the owner is in it.
    pub fn closer(&self) -> Closer {
        Closer {
            shared: Arc::clone(&self.shared),
        }
    }

    /// Closes the pipe; the server's next read ends.
    pub fn close(mut self) -> Result<(), ChannelError> {
        self.shut()
    }

    /// Stops the reader, waits for it, closes the pipe and ends the events (`Closed` when the
    /// channel had not ended).
    fn shut(&mut self) -> Result<(), ChannelError> {
        let Some(reader) = self.reader.take() else {
            return Ok(());
        };
        lock(&self.shared.state).stopping = true;
        self.shared.room.notify_all();
        // Without the stop event the reader would not wake; it is not waited for then.
        self.shared
            .stop
            .set()
            .map_err(|error| ChannelError::Io(error.to_string()))?;
        let joined = reader.join();
        self.shared.finish(ChannelEnd::Closed);
        joined.map_err(|_| ChannelError::Io("the channel's reader stopped by a panic".to_owned()))
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        // A channel dropped without `close` is closed the same way; there is no one to tell
        // when that fails.
        let _ = self.shut();
    }
}

impl Closer {
    /// Closes the channel at once (contract 59, 10): a reply that waits for the server returns
    /// `Ended(Closed)` with its line not written whole, and every reply after the close writes
    /// no line and is `Ended(Closed)`; the events end with `Ended(Closed)` after those that had
    /// come; the reader stops and closes the pipe. It does not wait for the reader (the
    /// channel's `close` or drop joins it). A channel closed already, by a closer, `close`, drop
    /// or its own end, stays as it is: the first end stays. `Io` when the reader and a waiting
    /// write could not be told to stop (the system's text); the replies and the events are
    /// closed all the same.
    pub fn close(&self) -> Result<(), ChannelError> {
        self.shared.close_now()
    }
}

/// Makes the pipe (6.3): two-way, bytes, overlapped calls, the first and only instance of its
/// name, remote clients refused, this user only.
fn make_pipe(name: &str) -> io::Result<OwnedHandle> {
    let descriptor = descriptor::UserOnly::new()?;
    // SAFETY: the name is a valid wide string for the call; the attributes point into
    // `descriptor`, which lives until the call returns.
    let handle = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(name),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_MODE,
            1,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(descriptor.attributes()),
        )
    };
    if handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a valid handle that this call created and nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}

/// What the reader thread and the app's threads share.
struct Shared {
    /// The pipe's handle as a number, for the close to cancel the calls on it
    /// ([`Shared::close_now`]) without the writer's lock, which a write holds while it waits.
    /// The handle is open while the events have not ended: only `finish` closes it, after it
    /// has ended them under the state's lock.
    calls: isize,
    /// Also the lock under which a write call begins ([`Shared::write_line`]) and the close
    /// cancels the pipe's calls: a write begins before the close, which cancels it, or not at
    /// all.
    state: Mutex<State>,
    /// Signalled when an event was taken, or when the channel stops.
    room: Condvar,
    /// The pipe for writing (one line at a time) and for closing.
    writer: Mutex<Writer>,
    /// Set by `close` and the closer: ends the reader's waits and a reply's wait.
    stop: Event,
    /// Set from the start: the wait of an answer that does not wait for the server.
    at_once: Event,
}

struct Writer {
    pipe: PipeState,
    done: Event,
}

enum PipeState {
    Open(OwnedHandle),
    /// Closed when the channel ended, for this end.
    Closed(ChannelEnd),
}

/// Why a line was not written.
enum Unwritten {
    /// The channel had ended, or the other end has gone: the channel's end.
    Ended(ChannelEnd),
    /// The write failed for another cause: the system's text.
    Failed(String),
    /// The write's wait ended before the line was written whole: the app closed the channel,
    /// or the line was not to wait.
    Stopped,
}

#[derive(Default)]
struct State {
    events: VecDeque<ChannelEvent>,
    waker: Option<Waker>,
    /// Set when the channel ended; the `Ended` event may still wait in `events`. No line is
    /// written after it.
    end: Option<ChannelEnd>,
    /// The end given to the model as `Ended`; later polls give it as the error.
    delivered: Option<ChannelEnd>,
    /// Set by `close` and the closer: the reader stops waiting for room.
    stopping: bool,
}

/// Ends the events with `end` once: the first end stays. The last event goes in even when the
/// queue is full: it is the only one that follows. Gives the waker to wake when this was the
/// first end.
fn end_events(state: &mut State, end: ChannelEnd) -> Option<Waker> {
    if state.end.is_some() {
        return None;
    }
    state.end = Some(end.clone());
    state.events.push_back(ChannelEvent::Ended(end));
    state.waker.take()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // No code holding these locks panics; a poisoned guard still holds consistent data.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    fn poll_event(&self, context: &mut Context<'_>) -> Poll<Result<ChannelEvent, ChannelError>> {
        let mut state = lock(&self.state);
        if let Some(event) = state.events.pop_front() {
            if let ChannelEvent::Ended(end) = &event {
                state.delivered = Some(end.clone());
            }
            self.room.notify_all();
            return Poll::Ready(Ok(event));
        }
        if let Some(end) = &state.delivered {
            return Poll::Ready(Err(ChannelError::Ended(end.clone())));
        }
        state.waker = Some(context.waker().clone());
        Poll::Pending
    }

    /// Queues one event of the reader, waiting for room. False when the channel stops.
    fn push(&self, event: ChannelEvent) -> bool {
        let mut state = lock(&self.state);
        while state.events.len() >= EVENT_CAPACITY && !state.stopping {
            state = self
                .room
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        if state.stopping {
            return false;
        }
        state.events.push_back(event);
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
        true
    }

    /// Ends the events with `end` (the first end stays) and closes the pipe. Called by the
    /// reader when it ends and by `close` once the reader has ended: nothing else uses the
    /// pipe's handle then.
    fn finish(&self, end: ChannelEnd) {
        let (first, waker) = {
            let mut state = lock(&self.state);
            let waker = end_events(&mut state, end);
            (state.end.clone(), waker)
        };
        // A reply that is writing finishes its line first (or its wait ends with the stop);
        // the pipe closes after it.
        if let Some(first) = first {
            lock(&self.writer).pipe = PipeState::Closed(first);
        }
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// The closer's close: ends the events with `Closed` (the first end stays), so that no
    /// line is written after it, and when it is the first end cancels the calls on the pipe
    /// before it returns: a write that waits for the server ends with its line not written
    /// whole, even when the server reads on at once and the writing thread has not run since
    /// (LOAD-11). Then it tells the reader to stop, which also ends a write's wait on `stop`.
    /// The reader closes the pipe when it has stopped. Takes no lock that a write holds while
    /// it waits.
    fn close_now(&self) -> Result<(), ChannelError> {
        let (waker, cancelled) = {
            let mut state = lock(&self.state);
            state.stopping = true;
            self.end_and_cancel(&mut state)
        };
        self.room.notify_all();
        if let Some(waker) = waker {
            waker.wake();
        }
        let stopped = self
            .stop
            .set()
            .map_err(|error| ChannelError::Io(error.to_string()));
        cancelled.and(stopped)
    }

    /// Ends the events with `Closed` when they had not ended, and then cancels every call of
    /// this process on the pipe: a write, the reader's read or its wait for the client. Each
    /// ends as the stop ends it (`pipe::Done::Stopped`). It takes the state as only the state's
    /// lock gives it, so the cancel is made under that lock: a write call begins under it too
    /// (`write_line`), so a call begins before the cancel, which ends it, or after the end,
    /// which it sees and does not begin; and while the events had not ended the handle is open
    /// (only `finish` closes it, after it has ended them under the lock). A channel that had
    /// ended stays as it is. Gives the waker to wake and the cancel's result.
    fn end_and_cancel(&self, state: &mut State) -> (Option<Waker>, Result<(), ChannelError>) {
        if state.end.is_some() {
            return (None, Ok(()));
        }
        let waker = end_events(state, ChannelEnd::Closed);
        // SAFETY: the handle is open (the events had not ended; see `Shared::calls`); no
        // request is named, so the call reads no storage of ours.
        let cancelled = match unsafe { CancelIoEx(HANDLE(self.calls as *mut c_void), None) } {
            Ok(()) => Ok(()),
            // No call was in progress.
            Err(error) if error.code() == ERROR_NOT_FOUND.to_hresult() => Ok(()),
            Err(error) => Err(ChannelError::Io(pipe::os_error(error).to_string())),
        };
        (waker, cancelled)
    }

    /// Writes one line and its LF. The write waits for the server until `wait` is set: the
    /// channel's `stop` for a reply, `at_once` (set from the start) for an answer that does not
    /// wait. A channel that has ended writes nothing. A write that meets the other end gone is
    /// the channel's end (`Closed`), as a read that meets it is ([`is_pipe_end`]).
    fn write_line(&self, line: &str, wait: &Event) -> Result<(), Unwritten> {
        let writer = lock(&self.writer);
        let pipe = match &writer.pipe {
            PipeState::Open(pipe) => raw(pipe),
            PipeState::Closed(end) => return Err(Unwritten::Ended(end.clone())),
        };
        let mut bytes = Vec::with_capacity(line.len() + 1);
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        // Each write call begins under the state's lock, after the end is looked at: a close
        // that came before is seen (nothing is written, even while the pipe is still open), and
        // one that comes later cancels the call.
        let mut closed = None;
        let begin = |call: pipe::BeginWrite<'_>| {
            let state = lock(&self.state);
            if let Some(end) = &state.end {
                closed = Some(end.clone());
                return None;
            }
            Some(call())
        };
        let written = pipe::write_all(pipe, &bytes, &writer.done, wait, begin);
        if let Some(end) = closed {
            return Err(Unwritten::Ended(end));
        }
        match written {
            Ok(Done::Completed(())) => Ok(()),
            Ok(Done::Stopped) => Err(Unwritten::Stopped),
            Err(error) if is_pipe_end(&error) => Err(Unwritten::Ended(ChannelEnd::Closed)),
            Err(error) => Err(Unwritten::Failed(error.to_string())),
        }
    }

    /// The pipe's handle for the reader. The reader is the only one that closes it while it
    /// runs (`finish`), and `close` closes it only after the reader has ended.
    fn reading_handle(&self) -> Option<HANDLE> {
        match &lock(&self.writer).pipe {
            PipeState::Open(pipe) => Some(raw(pipe)),
            PipeState::Closed(_) => None,
        }
    }
}

fn raw(pipe: &OwnedHandle) -> HANDLE {
    HANDLE(pipe.as_raw_handle())
}

/// The reader thread: waits for the client, checks the first message, then passes the
/// messages on until the channel ends. The pipe is closed when it ends; a reader that `close`
/// or a closer stopped ends the channel as closed by the app.
fn read_channel(shared: &Shared, secret: &str) {
    shared.finish(run(shared, secret).unwrap_or(ChannelEnd::Closed));
}

/// How the channel ended, or `None` when `close` or a closer stopped it.
fn run(shared: &Shared, secret: &str) -> Option<ChannelEnd> {
    let io = |error: io::Error| Some(ChannelEnd::Io(error.to_string()));
    let pipe = shared.reading_handle()?;
    let mut lines = match Lines::new() {
        Ok(lines) => lines,
        Err(error) => return io(error),
    };
    let connecting = match Event::new() {
        Ok(event) => event,
        Err(error) => return io(error),
    };
    match pipe::connect(pipe, &connecting, &shared.stop) {
        Ok(Done::Completed(())) => {}
        Ok(Done::Stopped) => return None,
        Err(error) => return io(error),
    }
    match first_message(shared, &mut lines, pipe, secret) {
        First::Greeted => {}
        First::Ended(end) => return end,
    }
    loop {
        let line = match lines.next(pipe, &shared.stop) {
            Line::Text(line) => line,
            Line::TooLong(head) | Line::Unterminated(head) => {
                return Some(ChannelEnd::Protocol(excerpt(&head)));
            }
            Line::End(error) => return Some(end_of(&error)),
            Line::Stopped => return None,
        };
        let event = match decode_channel_line(&line) {
            Ok(ChannelMessage::Request { id, operation }) => {
                ChannelEvent::Request { id, operation }
            }
            Ok(ChannelMessage::Withdraw { request }) => ChannelEvent::Withdrawn { id: request },
            // A second greeting and every line the codec does not read are outside the
            // contract's messages after the greeting (6.4).
            Ok(ChannelMessage::Hello { .. }) | Err(_) => {
                return Some(ChannelEnd::Protocol(excerpt(&line)));
            }
        };
        if !shared.push(event) {
            return None;
        }
    }
}

enum First {
    Greeted,
    /// The channel is over (`None`: stopped by `close` or a closer).
    Ended(Option<ChannelEnd>),
}

/// The first message of the first client (6.3), in the contract's order: not a greeting is
/// `hello_required`, another secret `ticket_refused`, another protocol `protocol_unsupported`.
/// A refusal is answered before the pipe is closed.
fn first_message(shared: &Shared, lines: &mut Lines, pipe: HANDLE, secret: &str) -> First {
    let line = match lines.next(pipe, &shared.stop) {
        Line::Text(line) => line,
        // Not a line the codec reads, so not a greeting.
        Line::TooLong(_) | Line::Unterminated(_) => {
            return refuse(shared, None, &ChannelFault::HelloRequired);
        }
        Line::End(error) => return First::Ended(Some(end_of(&error))),
        Line::Stopped => return First::Ended(None),
    };
    let (id, hello) = match decode_channel_line(&line) {
        Ok(ChannelMessage::Hello { id, hello }) => (id, hello),
        Ok(ChannelMessage::Request { id, .. }) => {
            return refuse(shared, Some(&id), &ChannelFault::HelloRequired);
        }
        Ok(ChannelMessage::Withdraw { .. }) | Err(_) => {
            return refuse(shared, None, &ChannelFault::HelloRequired);
        }
    };
    if !same_secret(&hello.secret, secret) {
        return refuse(shared, Some(&id), &ChannelFault::TicketRefused);
    }
    if hello.protocol != CHANNEL_PROTOCOL {
        return refuse(shared, Some(&id), &ChannelFault::protocol_unsupported());
    }
    let reply = match encode_hello_reply(&id) {
        Ok(reply) => reply,
        Err(error) => return First::Ended(Some(ChannelEnd::Io(error.to_string()))),
    };
    match shared.write_line(&reply, &shared.stop) {
        Ok(()) => {}
        // The guest left before it read the answer: the channel ends as at the pipe's end.
        Err(Unwritten::Ended(end)) => return First::Ended(Some(end)),
        Err(Unwritten::Failed(text)) => return First::Ended(Some(ChannelEnd::Io(text))),
        Err(Unwritten::Stopped) => return First::Ended(None),
    }
    let connected = ChannelEvent::Connected {
        server_version: hello.server_version,
    };
    if shared.push(connected) {
        First::Greeted
    } else {
        First::Ended(None)
    }
}

/// Answers a refused first message and ends the channel with the refusal. When the answer
/// cannot be written (the client has gone already), the refusal is still why it ended. The
/// answer of an id the codec read is always written (the codec writes what it read).
fn refuse(shared: &Shared, id: Option<&RequestId>, fault: &ChannelFault) -> First {
    if let Ok(line) = encode_channel_fault(id, fault) {
        let _ = shared.write_line(&line, &shared.stop);
    }
    First::Ended(Some(match fault {
        ChannelFault::TicketRefused => ChannelEnd::TicketRefused,
        other => ChannelEnd::Protocol(other.message().to_owned()),
    }))
}

/// The end the pipe's end or failure stands for.
fn end_of(error: &io::Error) -> ChannelEnd {
    if is_pipe_end(error) {
        ChannelEnd::Closed
    } else {
        ChannelEnd::Io(error.to_string())
    }
}

/// Whether the greeting's secret is the ticket's, comparing every byte (no early return on the
/// first difference).
fn same_secret(sent: &str, ticket: &str) -> bool {
    sent.len() == ticket.len()
        && sent
            .bytes()
            .zip(ticket.bytes())
            .fold(0_u8, |differ, (a, b)| differ | (a ^ b))
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_testkit::{Limits, Role, supervise};
    use hbs_wire::operate::Refusal;
    use std::fs::{File, OpenOptions};
    use std::future::Future;
    use std::io::{Read, Write};
    use std::pin::pin;
    use std::task::Wake;
    use std::thread::Thread;
    use std::time::Duration;

    /// The limits of a supervised case: test constants, not product timeouts.
    const LIMITS: Limits = Limits {
        case: Duration::from_secs(60),
        reap: Duration::from_secs(10),
    };

    struct Parker(Thread);

    impl Wake for Parker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    /// Polls `future` on this thread until it is ready, parked between wakes.
    fn block_on<F: Future>(future: F) -> F::Output {
        let waker = Waker::from(Arc::new(Parker(thread::current())));
        let mut context = Context::from_waker(&waker);
        let mut future = pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => thread::park(),
            }
        }
    }

    /// The hand reference of a greeting and a look (contract 59, 9) and the hand ticket whose
    /// secret its greeting carries.
    const LOOK: &str = include_str!("../../../fixtures/s10/control/look.operate");
    const TICKET: &[u8] = include_bytes!("../../../fixtures/s10/control/ticket.json");

    /// The lines of `LOOK` of one head (`p> `, `p< `), in order.
    fn look(head: &str) -> Vec<&'static str> {
        LOOK.split_terminator('\n')
            .filter_map(|line| line.strip_prefix(head))
            .collect()
    }

    /// The next line the guest reads, without its LF.
    fn read_line(guest: &mut File) -> Vec<u8> {
        let mut line = Vec::new();
        let mut byte = [0_u8; 1];
        while line.last() != Some(&b'\n') {
            guest
                .read_exact(&mut byte)
                .unwrap_or_else(|error| panic!("reading the pipe: {error}"));
            line.push(byte[0]);
        }
        line.pop();
        line
    }

    /// A reply after the server's end has gone is the channel's end, not a failure of the
    /// system (review F2 of AIC-M). The test is the server on the pipe: it greets with the
    /// reference's greeting (the channel's secret in place of the hand ticket's) and reads the
    /// reference's answer, then sends the reference's request, numbered on, as many times as the
    /// channel holds events, so that the reader holds the last one and waits for room; it reads
    /// no further and cannot have seen the pipe's end. The test closes its end, as the server's
    /// exit closes it. The reply's write then meets the closed end (`ERROR_NO_DATA`, "The pipe is
    /// being closed") and is `Ended(Closed)`; the events still give the greeting and every
    /// request, then `Ended(Closed)`. Catches a reply that gives the system's text (`Io`) for the
    /// end of the pipe.
    #[test]
    fn a_reply_after_the_server_has_gone_is_the_channels_end() {
        if supervise(
            "host::tests::a_reply_after_the_server_has_gone_is_the_channels_end",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        let (mut channel, ticket) = Channel::open().unwrap_or_else(|error| panic!("{error}"));
        let mut guest = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ticket.pipe)
            .unwrap_or_else(|error| panic!("{}: {error}", ticket.pipe));
        let hand = Ticket::decode(TICKET).unwrap_or_else(|error| panic!("{error}"));
        let greeting = look("p> ")[0].replace(&hand.secret, &ticket.secret);
        guest
            .write_all(format!("{greeting}\n").as_bytes())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            String::from_utf8_lossy(&read_line(&mut guest)),
            look("p< ")[0]
        );
        // The reference's request `op:2`, numbered on. The greeting's event and these fill the
        // events but for the last request.
        let numbers = 2..EVENT_CAPACITY + 2;
        let requests: String = numbers
            .clone()
            .map(|n| {
                let request = look("p> ")[1].replace("\"op:2\"", &format!("\"op:{n}\""));
                format!("{request}\n")
            })
            .collect();
        guest
            .write_all(requests.as_bytes())
            .unwrap_or_else(|error| panic!("{error}"));
        drop(guest);
        let answer = Outcome::Refused {
            card: 1,
            by: Refusal::Person,
        };
        assert_eq!(
            channel.reply(&RequestId("op:2".to_owned()), &answer),
            Err(ChannelError::Ended(ChannelEnd::Closed))
        );
        assert_eq!(
            block_on(channel.next_event()),
            Ok(ChannelEvent::Connected {
                server_version: "*".to_owned()
            })
        );
        for n in numbers {
            assert_eq!(
                block_on(channel.next_event()),
                Ok(ChannelEvent::Request {
                    id: RequestId(format!("op:{n}")),
                    operation: Operation::GetState
                })
            );
        }
        assert_eq!(
            block_on(channel.next_event()),
            Ok(ChannelEvent::Ended(ChannelEnd::Closed))
        );
        channel.close().unwrap_or_else(|error| panic!("{error}"));
    }

    /// No line after the close (contract 59, 10, AIC-CLOSE): a channel whose events have ended
    /// writes nothing even while its pipe is still open. The test takes the closer's first step
    /// only (the events end with `Closed`; the reader is not told to stop, so it keeps the pipe
    /// open and nothing races the writes): a reply, an answer that does not wait, and the write
    /// beneath them (the reader's own) are `Ended(Closed)`. The guest, which reads nothing until
    /// the channel's `close`, then reads the pipe's end and no byte. Catches a write that asks
    /// only whether the pipe is open, which the closer's close would let through until the
    /// reader has closed the pipe, and a write call that begins without looking at the end
    /// under the state's lock (`write_line`'s `begin`, its only look at the end since LOAD-11
    /// round 1): the write beneath would then write its line.
    #[test]
    fn a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open() {
        if supervise(
            "host::tests::a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        let (mut channel, ticket) = Channel::open().unwrap_or_else(|error| panic!("{error}"));
        let mut guest = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ticket.pipe)
            .unwrap_or_else(|error| panic!("{}: {error}", ticket.pipe));
        let hand = Ticket::decode(TICKET).unwrap_or_else(|error| panic!("{error}"));
        let greeting = look("p> ")[0].replace(&hand.secret, &ticket.secret);
        guest
            .write_all(format!("{greeting}\n").as_bytes())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            String::from_utf8_lossy(&read_line(&mut guest)),
            look("p< ")[0]
        );
        assert!(matches!(
            block_on(channel.next_event()),
            Ok(ChannelEvent::Connected { .. })
        ));
        let waker = end_events(&mut lock(&channel.shared.state), ChannelEnd::Closed);
        assert!(waker.is_none(), "no future waited");
        let answer = Outcome::Refused {
            card: 1,
            by: Refusal::Person,
        };
        let op2 = RequestId("op:2".to_owned());
        assert_eq!(
            channel.reply(&op2, &answer),
            Err(ChannelError::Ended(ChannelEnd::Closed))
        );
        assert_eq!(
            channel.reply_without_waiting(&op2, &answer),
            Err(ChannelError::Ended(ChannelEnd::Closed))
        );
        assert!(matches!(
            channel.shared.write_line("{}", &channel.shared.at_once),
            Err(Unwritten::Ended(ChannelEnd::Closed))
        ));
        assert!(
            channel.shared.reading_handle().is_some(),
            "the pipe is still open"
        );
        channel.close().unwrap_or_else(|error| panic!("{error}"));
        let mut rest = Vec::new();
        guest
            .read_to_end(&mut rest)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(rest.is_empty(), "{} bytes after the end", rest.len());
    }

    /// A closer's close ends a write that waits for the server before the close returns
    /// (contract 59, 10: whether the server reads or not; LOAD-11), not only when the writing
    /// thread next runs. The guest greets and reads no more. The answer to the look with a
    /// document name of 200 KB (more than the pipe's 64 KB buffer) is written on a thread of its
    /// own whose write waits on an event no one sets: a writing thread that has not yet reacted
    /// to the close's stop, held so for the whole test. Once the write has begun (the guest's read
    /// of no bytes returns), the closer closes the channel, and only then does the guest read on,
    /// to the pipe's end: no LF. The write ends `Stopped`, and the events end with
    /// `Ended(Closed)`. Catches a close that only tells the writing thread to stop: the guest then
    /// reads the whole line, and the write completes.
    #[test]
    fn a_closer_ends_a_waiting_write_before_it_returns() {
        if supervise(
            "host::tests::a_closer_ends_a_waiting_write_before_it_returns",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        let (mut channel, ticket) = Channel::open().unwrap_or_else(|error| panic!("{error}"));
        let mut guest = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ticket.pipe)
            .unwrap_or_else(|error| panic!("{}: {error}", ticket.pipe));
        let hand = Ticket::decode(TICKET).unwrap_or_else(|error| panic!("{error}"));
        let greeting = look("p> ")[0].replace(&hand.secret, &ticket.secret);
        guest
            .write_all(format!("{greeting}\n").as_bytes())
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            String::from_utf8_lossy(&read_line(&mut guest)),
            look("p< ")[0]
        );
        assert!(matches!(
            block_on(channel.next_event()),
            Ok(ChannelEvent::Connected { .. })
        ));
        let long =
            look("p< ")[1].replace("welcome.hbt", &format!("{}.hbt", "x".repeat(200 * 1024)));
        let shared = Arc::clone(&channel.shared);
        let writing = thread::spawn(move || {
            let never = Event::new().unwrap_or_else(|error| panic!("{error}"));
            matches!(shared.write_line(&long, &never), Err(Unwritten::Stopped))
        });
        // A read of no bytes returns once bytes wait: the write has begun. It takes none.
        let taken = guest
            .read(&mut [])
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(taken, 0);
        channel
            .closer()
            .close()
            .unwrap_or_else(|error| panic!("{error}"));
        let mut rest = Vec::new();
        guest
            .read_to_end(&mut rest)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(
            !rest.contains(&b'\n'),
            "a whole line after the close ({} bytes)",
            rest.len()
        );
        let stopped = writing
            .join()
            .unwrap_or_else(|_| panic!("the writing thread panicked"));
        assert!(stopped, "the write was not stopped by the close");
        assert_eq!(
            block_on(channel.next_event()),
            Ok(ChannelEvent::Ended(ChannelEnd::Closed))
        );
        channel.close().unwrap_or_else(|error| panic!("{error}"));
    }

    /// A pipe another program made first under the name (with room for more instances and its
    /// own descriptor) makes the app's pipe fail: the app does not join it as a second
    /// instance, which would carry the other program's descriptor. Catches a pipe made without
    /// FILE_FLAG_FIRST_PIPE_INSTANCE (the system then makes the second instance).
    #[test]
    fn a_pipe_made_first_by_another_is_not_joined() {
        let name = format!(
            "{PIPE_PREFIX}{}",
            random::hex(PIPE_HEX_LEN).unwrap_or_else(|error| panic!("{error}"))
        );
        // SAFETY: a valid name; the default descriptor; the handle is owned below.
        let other = unsafe {
            CreateNamedPipeW(
                &HSTRING::from(name.as_str()),
                PIPE_ACCESS_DUPLEX,
                PIPE_MODE,
                255,
                0,
                0,
                0,
                None,
            )
        };
        assert!(!other.is_invalid(), "{}", io::Error::last_os_error());
        // SAFETY: the handle was just made and nothing else owns it.
        let other = unsafe { OwnedHandle::from_raw_handle(other.0) };
        let made = make_pipe(&name);
        assert!(made.is_err(), "the app's pipe joined another program's");
        drop(other);
    }

    /// The random parts are lowercase hex of their length and differ between calls. Catches a
    /// fixed or short secret and upper-case digits the ticket would refuse.
    #[test]
    fn random_parts_are_lowercase_hex_of_their_length() {
        let one = random::hex(SECRET_HEX_LEN).unwrap_or_else(|error| panic!("{error}"));
        let two = random::hex(SECRET_HEX_LEN).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(one.len(), SECRET_HEX_LEN);
        assert!(
            one.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        assert_ne!(one, two);
    }

    /// The secret comparison is equality. Catches a comparison that takes a prefix or ignores
    /// the length.
    #[test]
    fn the_secret_is_compared_whole() {
        assert!(same_secret("00ff", "00ff"));
        assert!(!same_secret("00ff", "00fe"));
        assert!(!same_secret("00f", "00ff"));
        assert!(!same_secret("00ff0", "00ff"));
    }
}
