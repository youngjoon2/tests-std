use crate::{
    DevicePolicy, DropCount, Elapsed, Error, ErrorKind, Exit, Id, Intake, Lane, LaunchSpec,
    MAX_LINE_BYTES, MAX_PENDING_REQUESTS, Message, MessageKind, Outcome, RawValue, Reaped, framing,
    platform,
    process::Spawned,
    protocol,
    queue::{self, lock},
    task,
    termination::TerminationNotice,
    wait_until,
};
use futures::{
    Future, FutureExt, Stream,
    channel::oneshot,
    future::{BoxFuture, Shared},
};
use std::{
    collections::{BTreeMap, VecDeque},
    io::{BufRead, BufReader, Read, Write},
    pin::Pin,
    process::ChildStdin,
    sync::{
        Arc, Condvar, Mutex, Weak,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    thread,
    time::Duration,
};

// ST-3, contract 20: the urgent lane's own pending slot, outside
// MAX_PENDING_REQUESTS. Normal requests past their deadline keep their slots
// until a reply or the end; this one still admits a safe request. One slot,
// so one urgent request is outstanding at a time.
const URGENT_PENDING_REQUESTS: usize = 1;
// ST-3, contract 20: the urgent lane's own send slot, outside the 16 of the
// send queue, so a full queue of normal frames still admits it.
const URGENT_SEND_SLOTS: usize = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EndReason {
    StdoutClosed,
    OwnerDropped,
    Fault(Error),
    /// Served side (`serve_stdio`): this process's stdin reached EOF. Input
    /// ended; responses can still be written until the output is closed.
    InputClosed,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequestError {
    NoResponse(EndReason),
}
impl std::fmt::Display for RequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::NoResponse(reason) = self;
        write!(f, "request ended without response: {reason:?}")
    }
}
impl std::error::Error for RequestError {}
#[derive(Clone, Debug)]
pub enum Event {
    Message(Message),
    Stderr(Vec<u8>),
    /// Bytes discarded since the preceding loss notification, not a fault.
    StderrDropped(StderrLoss),
    Fault(Error),
    Ended(EndReason),
    /// Device connections only: items dropped since the preceding `Dropped`,
    /// delivered before the next event. Not a fault and not an end.
    Dropped(DropCount),
}

/// Discarded stderr bytes. With `overflowed`, `bytes` is a lower bound.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StderrLoss {
    pub bytes: u64,
    pub overflowed: bool,
}
impl StderrLoss {
    pub(crate) fn add(&mut self, bytes: u64) {
        match self.bytes.checked_add(bytes) {
            Some(total) => self.bytes = total,
            None => {
                self.bytes = u64::MAX;
                self.overflowed = true;
            }
        }
    }
}

pub struct Events(pub(crate) queue::Receiver);
impl Stream for Events {
    type Item = Event;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Event>> {
        Pin::new(&mut self.0).poll_next(cx)
    }
}
/// Dropping this future sends no cancellation and keeps its id reserved until
/// a response/EOF. The connection's outstanding-request limit still applies.
pub struct PendingResponse {
    pub id: Id,
    receive: oneshot::Receiver<Result<Message, RequestError>>,
    slot: Option<Arc<ResponseSlot>>,
}
impl Future for PendingResponse {
    type Output = Result<Message, RequestError>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match Pin::new(&mut self.receive).poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(result) => {
                self.slot.take();
                Poll::Ready(
                    result.unwrap_or(Err(RequestError::NoResponse(EndReason::OwnerDropped))),
                )
            }
        }
    }
}
/// Completion of one queued write. An error can follow a partial write; never
/// treat it as permission to retry the message.
pub struct Receipt(oneshot::Receiver<Result<(), Error>>);
impl Future for Receipt {
    type Output = Result<(), Error>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0)
            .poll(cx)
            .map(|r| r.unwrap_or_else(|e| Err(Error::new(ErrorKind::Closed, "write receipt", e))))
    }
}
/// One pending slot of a lane, held by the registry and by the response
/// future; the lane's count drops when both are gone.
struct ResponseSlot(Arc<AtomicUsize>);
impl Drop for ResponseSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}
struct Reply {
    send: oneshot::Sender<Result<Message, RequestError>>,
    _slot: Arc<ResponseSlot>,
}
impl Reply {
    fn send(self, result: Result<Message, RequestError>) {
        let Self { send, _slot } = self;
        // Release the registry's share before waking the receiver; consuming a
        // completed response must make its slot available immediately.
        drop(_slot);
        let _ = send.send(result);
    }
}
struct Requests {
    next: u64,
    /// Pending slots of the Normal lane (MAX_PENDING_REQUESTS).
    slots: Arc<AtomicUsize>,
    /// Pending slots of the Urgent lane (URGENT_PENDING_REQUESTS).
    urgent: Arc<AtomicUsize>,
    pending: BTreeMap<String, Reply>,
    end: Option<EndReason>,
}
pub(crate) struct Core {
    requests: Mutex<Requests>,
    events: queue::Sender,
    /// The connection's writer, closed when the transport ends. Empty on the
    /// served side: there the end of the input leaves the output open.
    writer: Weak<Writer>,
    termination: TerminationNotice,
    /// The receive classes of a device connection; None for `connect`, which
    /// keeps the contract-10 rule and drops nothing.
    intake: Option<DevicePolicy>,
}
impl Core {
    pub(crate) fn new(
        events: queue::Sender,
        writer: Weak<Writer>,
        intake: Option<DevicePolicy>,
    ) -> Self {
        Self {
            requests: Mutex::new(Requests {
                next: 1,
                slots: Arc::new(AtomicUsize::new(0)),
                urgent: Arc::new(AtomicUsize::new(0)),
                pending: BTreeMap::new(),
                end: None,
            }),
            events,
            writer,
            termination: TerminationNotice::new(),
            intake,
        }
    }
    pub(crate) fn end_reason(&self) -> Option<EndReason> {
        lock(&self.requests).end.clone()
    }
    pub(crate) fn termination(&self) -> crate::TerminationSignal {
        self.termination.signal()
    }
    pub(crate) fn end(&self, reason: EndReason) {
        let mut requests = lock(&self.requests);
        if requests.end.is_some() {
            return;
        }
        requests.end = Some(reason.clone());
        let pending = std::mem::take(&mut requests.pending);
        drop(requests);
        self.termination.publish(reason.clone());
        if let Some(writer) = self.writer.upgrade() {
            writer.close(true);
        }
        for (_, reply) in pending {
            reply.send(Err(RequestError::NoResponse(reason.clone())));
        }
    }
    /// Queue a request in `lane` through `writer` (`Connection::request_in`). Every refusal
    /// comes before anything is written and leaves the id and the pending slots as they were:
    /// `Closed`, then the lane's pending limit, the id space, the frame, and last the lane's
    /// send slots (`Writer::push`).
    pub(crate) fn request(
        &self,
        writer: &Writer,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        let mut requests = lock(&self.requests);
        if requests.end.is_some() {
            return Err(Error::new(ErrorKind::Closed, "request", "transport ended"));
        }
        let (slots, limit, detail) = match lane {
            Lane::Urgent => (
                requests.urgent.clone(),
                URGENT_PENDING_REQUESTS,
                "an urgent request is outstanding or its response unconsumed",
            ),
            // Contract 29a and unit 33a: a request on the flow lane or the
            // kick lane counts against the normal pending limit; only its
            // send slot differs.
            Lane::Kick | Lane::Flow | Lane::Normal => (
                requests.slots.clone(),
                MAX_PENDING_REQUESTS,
                "outstanding or unconsumed response limit reached",
            ),
        };
        if slots.load(Ordering::Acquire) >= limit {
            return Err(Error::new(ErrorKind::PendingLimit, "request", detail));
        }
        let next = requests.next.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::IdExhausted,
                "request",
                "request id space exhausted",
            )
        })?;
        let name = format!("rpc:{}", requests.next);
        let id = Id::String(name.clone());
        let bytes = method_message(Some(&id), method, params)?;
        let (reply, receive) = oneshot::channel();
        // Hold registry lock across enqueue: an immediate reply cannot race insertion.
        writer.push(bytes, lane)?;
        slots.fetch_add(1, Ordering::Relaxed);
        let slot = Arc::new(ResponseSlot(slots));
        requests.next = next;
        requests.pending.insert(
            name,
            Reply {
                send: reply,
                _slot: slot.clone(),
            },
        );
        Ok(PendingResponse {
            id,
            receive,
            slot: Some(slot),
        })
    }
    /// Queue a notification in `lane` through `writer` (`Connection::notify_in`; `notify` is
    /// `Lane::Normal`). The refusals of contract 10's `notify` keep their order: the frame
    /// (`LineLimit`, `InvalidMessage`), then `Closed` once the transport ended, then the lane's
    /// send slots (`Writer::push`). A notification takes no id and no pending slot.
    pub(crate) fn notify(
        &self,
        writer: &Writer,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Receipt, Error> {
        self.send(writer, method_message(None, method, params)?, lane)
    }
    /// Queue one frame of a launched connection in `lane`, refused with `Closed` once the
    /// transport ended.
    fn send(&self, writer: &Writer, bytes: Vec<u8>, lane: Lane) -> Result<Receipt, Error> {
        if lock(&self.requests).end.is_some() {
            return Err(Error::new(ErrorKind::Closed, "send", "transport ended"));
        }
        writer.push(bytes, lane)
    }
    /// Finish the event stream with `Ended` and the first end reason.
    pub(crate) fn finish(&self) {
        if let Some(reason) = self.end_reason() {
            self.events.finish(Event::Ended(reason));
        }
    }
    /// Queue one event. False when a Normal or Urgent event found no slot:
    /// the transport then ends with the final `Fault(QueueFull)`.
    fn deliver(&self, event: Event, intake: queue::Intake) -> bool {
        let Err(event) = self.events.send(event, intake) else {
            return true;
        };
        let bytes = match &event {
            Event::Message(message) => message.raw().as_bytes(),
            Event::Stderr(bytes) => bytes,
            Event::Fault(error) => &error.excerpt,
            Event::StderrDropped(_) | Event::Ended(_) | Event::Dropped(_) => &[],
        };
        let error = Error::new(
            ErrorKind::QueueFull,
            "receive events",
            "event capacity exceeded or receiver dropped; transport stopped",
        )
        .bytes(bytes);
        self.end(EndReason::Fault(error.clone()));
        self.events.finish(Event::Fault(error));
        false
    }
    fn event(&self, event: Event) -> bool {
        self.deliver(event, queue::Intake::Normal)
    }
    /// A line that is not a protocol message (`Message::parse` refused it).
    /// Lossy on a device connection, a contract-10 fault otherwise.
    fn malformed(&self, error: Error) -> bool {
        let intake = match self.intake {
            Some(_) => queue::Intake::LossyFault,
            None => queue::Intake::Normal,
        };
        self.deliver(Event::Fault(error), intake)
    }
    fn dispatch(&self, message: Message) -> bool {
        let MessageKind::Response { ref id, .. } = message.kind else {
            // A request or notification: the caller's table decides on a
            // device connection. Own responses never reach the table.
            let intake = match self.intake.map(|policy| (policy.classify)(&message)) {
                None | Some(Intake::Normal) => queue::Intake::Normal,
                Some(Intake::Urgent) => queue::Intake::Urgent,
                Some(Intake::Lossy) => queue::Intake::LossyMessage,
                Some(Intake::Budgeted { places }) => {
                    queue::Intake::Budgeted(places.min(crate::BUDGET_MAX))
                }
            };
            return self.deliver(Event::Message(message), intake);
        };
        let mut requests = lock(&self.requests);
        let (reply, duplicate) = match id {
            Id::String(id) => {
                let duplicate = id
                    .strip_prefix("rpc:")
                    .and_then(|s| s.parse::<u64>().ok())
                    .is_some_and(|n| n > 0 && n < requests.next && *id == format!("rpc:{n}"));
                (requests.pending.remove(id), duplicate)
            }
            _ => (None, false),
        };
        drop(requests);
        if let Some(reply) = reply {
            reply.send(Ok(message));
            true
        } else {
            self.event(Event::Fault(
                Error::new(
                    if duplicate {
                        ErrorKind::DuplicateResponse
                    } else {
                        ErrorKind::UnknownId
                    },
                    "match response",
                    "response has no outstanding request",
                )
                .bytes(message.raw().as_bytes()),
            ))
        }
    }
    /// Read frames until EOF (then `eof` is the end reason), a fault that ends
    /// reading, or a full receive queue. `stream` names the pipe in errors.
    ///
    /// Receive order (contract 29a): one thread handles the lines one by one,
    /// and a line's event is queued or counted as dropped before the next
    /// line is read. So the future of a reply becomes ready only after every
    /// line read before that reply is in `Events` or counted as dropped.
    pub(crate) fn read(&self, mut read: impl BufRead, stream: &str, eof: EndReason) {
        loop {
            match framing::line(&mut read, MAX_LINE_BYTES, stream) {
                Ok(Some(bytes)) => {
                    let keep = match Message::parse(&bytes) {
                        Ok(message) => self.dispatch(message),
                        Err(error) => self.malformed(error),
                    };
                    if !keep {
                        return;
                    }
                }
                Ok(None) => {
                    self.end(eof);
                    return;
                }
                Err(error) => {
                    self.end(EndReason::Fault(error.clone()));
                    self.event(Event::Fault(error));
                    return;
                }
            }
        }
    }
}

/// Where a writer's frames go. `finish` runs once, when the writer stops.
pub(crate) trait Sink: Write {
    fn finish(self) -> std::io::Result<()>;
}
impl Sink for ChildStdin {
    /// Closing the child's stdin is dropping the pipe.
    fn finish(self) -> std::io::Result<()> {
        drop(self);
        Ok(())
    }
}

struct WriteItem {
    bytes: Vec<u8>,
    ack: oneshot::Sender<Result<(), Error>>,
}
struct Writes {
    /// The urgent lane: written before any other queued frame.
    urgent: VecDeque<WriteItem>,
    /// Watchdog kicks, with slots independent of every other lane.
    kick: VecDeque<WriteItem>,
    /// The flow lane (contract 29a): written after the urgent frames and
    /// before every queued normal frame.
    flow: VecDeque<WriteItem>,
    /// The normal lane: the 16 of contract 10's send queue.
    items: VecDeque<WriteItem>,
    closed: bool,
}
impl Writes {
    /// The next frame to write: urgent, then flow, then normal, each lane in
    /// its push order.
    fn pop(&mut self) -> Option<WriteItem> {
        self.urgent
            .pop_front()
            .or_else(|| self.kick.pop_front())
            .or_else(|| self.flow.pop_front())
            .or_else(|| self.items.pop_front())
    }
    fn is_empty(&self) -> bool {
        self.urgent.is_empty()
            && self.kick.is_empty()
            && self.flow.is_empty()
            && self.items.is_empty()
    }
}
pub(crate) struct Writer {
    state: Mutex<Writes>,
    ready: Condvar,
    /// The pipe the frames go to, named in refusals and write failures:
    /// "stdin" of a launched child, "stdout" of the served side.
    stream: &'static str,
}
impl Writer {
    pub(crate) fn new(stream: &'static str) -> Self {
        Self {
            state: Mutex::new(Writes {
                urgent: VecDeque::new(),
                kick: VecDeque::new(),
                flow: VecDeque::new(),
                items: VecDeque::new(),
                closed: false,
            }),
            ready: Condvar::new(),
            stream,
        }
    }
    /// Queue one frame in `lane`. Refused before anything is queued: `Closed`
    /// once the writer closed, `QueueFull` when the lane's own slots are full.
    /// The lanes never use each other's slots.
    pub(crate) fn push(&self, bytes: Vec<u8>, lane: Lane) -> Result<Receipt, Error> {
        let mut state = lock(&self.state);
        if state.closed {
            return Err(Error::new(
                ErrorKind::Closed,
                "queue write",
                format!("{} closed", self.stream),
            ));
        }
        let (queue, room, detail) = match lane {
            Lane::Urgent => (
                &mut state.urgent,
                URGENT_SEND_SLOTS,
                "urgent send slot is full",
            ),
            Lane::Kick => (
                &mut state.kick,
                crate::KICK_SEND_SLOTS,
                "kick send slots are full",
            ),
            Lane::Flow => (
                &mut state.flow,
                crate::FLOW_SEND_SLOTS,
                "flow send slots are full",
            ),
            Lane::Normal => (
                &mut state.items,
                crate::EVENT_CAPACITY,
                "outbound queue is full",
            ),
        };
        if queue.len() >= room {
            return Err(Error::new(ErrorKind::QueueFull, "queue write", detail));
        }
        let (ack, receive) = oneshot::channel();
        queue.push_back(WriteItem { bytes, ack });
        self.ready.notify_one();
        Ok(Receipt(receive))
    }
    pub(crate) fn close(&self, discard: bool) {
        let mut state = lock(&self.state);
        state.closed = true;
        if discard {
            while let Some(item) = state.pop() {
                let _ = item.ack.send(Err(Error::new(
                    ErrorKind::Closed,
                    "write",
                    "connection ended before write",
                )));
            }
        }
        self.ready.notify_one();
    }
    pub(crate) fn run(&self, mut out: impl Sink, core: &Core) {
        loop {
            let mut state = lock(&self.state);
            while state.is_empty() && !state.closed {
                state = match self.ready.wait(state) {
                    Ok(state) => state,
                    Err(e) => e.into_inner(),
                };
            }
            // A frame already being written is never cut: the next lane
            // choice happens only here, between frames.
            let Some(item) = state.pop() else {
                break;
            };
            drop(state);
            let result = out
                .write_all(&item.bytes)
                .and_then(|()| out.flush())
                .map_err(|e| Error::new(ErrorKind::Write, self.stream, e).bytes(&item.bytes));
            if let Err(error) = &result {
                core.end(EndReason::Fault(error.clone()));
                core.event(Event::Fault(error.clone()));
                self.close(true);
                let _ = item.ack.send(result);
                // The write failure above is the reported error; closing an
                // output that already failed adds nothing to report.
                let _ = out.finish();
                return;
            }
            let _ = item.ack.send(result);
        }
        if let Err(error) = out.finish() {
            let error = Error::new(ErrorKind::Write, &format!("close {}", self.stream), error);
            core.end(EndReason::Fault(error.clone()));
            core.event(Event::Fault(error));
        }
    }
}

/// Owns process lifetime. Not Clone: dropping the sole connection closes stdin
/// and releases the owned-tree job. Events/response futures do not own the job.
pub struct Connection {
    pid: u32,
    stamp: Result<crate::ProcessStamp, Error>,
    owner: platform::Owner,
    core: Arc<Core>,
    writer: Arc<Writer>,
    process_exit: Shared<BoxFuture<'static, Result<Exit, Error>>>,
    completion: Shared<BoxFuture<'static, Result<Exit, Error>>>,
}
impl Connection {
    pub fn pid(&self) -> u32 {
        self.pid
    }
    /// Contract 31: the stamp of the child this connection launched, read
    /// when it was launched (the same value after the child ended).
    pub fn stamp(&self) -> Result<crate::ProcessStamp, Error> {
        self.stamp.clone()
    }
    pub fn end_reason(&self) -> Option<EndReason> {
        self.core.end_reason()
    }
    /// Await the first end reason without consuming Events or waiting for
    /// process exit. The signal does not retain this connection's ownership.
    pub fn termination(&self) -> crate::TerminationSignal {
        self.core.termination()
    }
    /// Cumulative loss, including unread stderr discarded when Events is
    /// dropped and bytes drained after its terminal event. Final after wait()
    /// completes and Events has been consumed or dropped.
    pub fn stderr_loss(&self) -> StderrLoss {
        self.core.events.stderr_loss()
    }
    /// Cumulative count of the items a device connection dropped, like
    /// `stderr_loss()`. A connection made with `connect` drops nothing.
    pub fn dropped(&self) -> DropCount {
        self.core.events.dropped()
    }
    /// Queue a request in `lane`. `Lane::Normal` is `request`; `Lane::Urgent`
    /// has its own pending slot and reserved send slot and is written first;
    /// `Lane::Flow` (contract 29a) counts against the normal pending limit
    /// and uses the flow lane's send slots; `Lane::Kick` (unit 33a) is a
    /// independent send lane between Urgent and Flow, sharing the normal pending limit.
    pub fn request_in(
        &mut self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        self.core.request(&self.writer, lane, method, params)
    }
    /// Wait on the calling thread, up to `limit`, for what `wait` gives.
    /// Without it, the child's own exit is looked at once: `Unsettled` when it
    /// was seen. Nothing but `Exited` says that the child's job and pipes are
    /// done. The wait changes nothing; a `Cooperative` child is never killed.
    pub fn reap_within(&self, limit: Duration) -> Reaped {
        // A clone of the shared completion: dropping it after the limit
        // cancels nothing. The reap worker keeps driving the real wait.
        let mut completion = self.completion.clone();
        reaped(wait_until(&mut completion, limit), || {
            // Published before the job's drain and the workers' joins.
            wait_until(&mut self.process_exit.clone(), Duration::ZERO)
        })
    }
    pub fn request(
        &mut self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        self.request_in(Lane::Normal, method, params)
    }
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error> {
        self.notify_in(Lane::Normal, method, params)
    }
    /// Queue a notification in `lane` (contract 29a). `Lane::Normal` is
    /// `notify`; `Lane::Flow` has its own `FLOW_SEND_SLOTS` and is written
    /// after any urgent frame and before every queued normal frame;
    /// `Lane::Urgent` uses the urgent send slot. A full lane refuses with
    /// `QueueFull` before anything is queued. `Lane::Kick` has its own slots between
    /// Urgent and Flow and is refused at its own capacity in the same way.
    pub fn notify_in(
        &self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Receipt, Error> {
        self.core.notify(&self.writer, lane, method, params)
    }
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        self.core
            .send(&self.writer, response_message(id, outcome)?, Lane::Normal)
    }
    /// Drain accepted writes, then close stdin. This does not synthesize a message.
    pub fn close_stdin(&self) {
        self.writer.close(false);
    }
    /// Observes only the OS wait for this child. Dropping this future does not affect the child.
    /// Every clone gives the same result.
    pub fn process_exit(
        &self,
    ) -> impl Future<Output = Result<Exit, Error>> + Clone + Unpin + Send + Sync + use<> {
        self.process_exit.clone()
    }
    /// Resolves after process exit AND pipe/worker completion, preserving its last reply.
    pub fn wait(&self) -> impl Future<Output = Result<Exit, Error>> + Send + use<> {
        self.completion.clone()
    }
    pub(crate) fn completion(&self) -> Shared<BoxFuture<'static, Result<Exit, Error>>> {
        self.completion.clone()
    }
    /// Cooperative policy is rejected without closing or dropping the connection.
    pub async fn terminate(&mut self) -> Result<Exit, Error> {
        let terminate = self.owner.termination_task()?;
        task::background("rpc-terminate-tree", terminate).await?;
        self.wait().await
    }
}
/// What a bounded wait found: `waited` is what `wait` gave within the limit,
/// `exited` looks at the child's own exit.
fn reaped(
    waited: Result<Result<Exit, Error>, Elapsed>,
    exited: impl FnOnce() -> Result<Result<Exit, Error>, Elapsed>,
) -> Reaped {
    let failure = match waited {
        Ok(Ok(exit)) => return Reaped::Exited(exit),
        Ok(Err(error)) => Some(error),
        Err(Elapsed) => None,
    };
    match exited() {
        Ok(Ok(exit)) => Reaped::Unsettled { exit, failure },
        Ok(Err(error)) => Reaped::Failed(failure.unwrap_or(error)),
        Err(Elapsed) => failure.map_or(Reaped::StillRunning, Reaped::Failed),
    }
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.writer.close(true);
        self.core.end(EndReason::OwnerDropped);
        // Owner's field drop closes the job; cooperative Owner has no job.
    }
}
fn version() -> Result<Box<RawValue>, Error> {
    RawValue::from_string("\"2.0\"".into()).map_err(|e| Error::new(ErrorKind::Worker, "version", e))
}
/// The frame of a response to the peer's request `id`.
pub(crate) fn response_message(id: &Id, outcome: Outcome<'_>) -> Result<Vec<u8>, Error> {
    let id = id.raw()?;
    let version = version()?;
    let (key, value) = match outcome {
        Outcome::Result(value) => ("result", value),
        Outcome::Error(value) => ("error", value),
    };
    protocol::encode(BTreeMap::from([
        ("jsonrpc", &*version),
        ("id", &*id),
        (key, value),
    ]))
}
/// The frame of a request (with `id`) or a notification (without).
pub(crate) fn method_message(
    id: Option<&Id>,
    method: &str,
    params: Option<&RawValue>,
) -> Result<Vec<u8>, Error> {
    if method.len() > MAX_LINE_BYTES {
        return Err(
            Error::new(ErrorKind::LineLimit, "method", "method exceeds frame limit")
                .bytes(method.as_bytes()),
        );
    }
    let method = serde_json::value::to_raw_value(method)
        .map_err(|e| Error::new(ErrorKind::InvalidMessage, "method", e))?;
    let id = id.map(Id::raw).transpose()?;
    let version = version()?;
    let mut fields = BTreeMap::from([("jsonrpc", &*version), ("method", &*method)]);
    if let Some(id) = &id {
        fields.insert("id", id);
    }
    if let Some(params) = params {
        fields.insert("params", params);
    }
    protocol::encode(fields)
}

pub async fn connect(spec: LaunchSpec) -> Result<(Connection, Events), Error> {
    task::background("rpc-connect", move || start(spec, None, None)).await
}
pub(crate) fn worker(
    name: &str,
    work: impl FnOnce() + Send + 'static,
) -> Result<thread::JoinHandle<()>, Error> {
    thread::Builder::new()
        .name(name.into())
        .spawn(work)
        .map_err(|e| Error::new(ErrorKind::Worker, name, e))
}
/// Separate capture owns the diagnostic pipe of a finite conformance session. Both
/// modes drain to EOF even when the recipient of an individual notification is delayed.
fn drain_stderr(
    core: &Core,
    mut stderr: impl Read,
    stderr_capture: Option<oneshot::Sender<Result<Vec<u8>, Error>>>,
) {
    if let Some(sender) = stderr_capture {
        let _ = sender.send(crate::process::capture_stderr(stderr));
        return;
    }
    let mut bytes = [0; 4096];
    loop {
        match stderr.read(&mut bytes) {
            Ok(0) => break,
            Ok(n) => {
                // Consumer backpressure and transport termination must
                // not close the child's stderr pipe. Reuse this bounded
                // buffer until EOF/read failure; rpc-reap joins us.
                core.events.stderr(&bytes[..n]);
            }
            Err(error) => {
                let error = Error::new(ErrorKind::Read, "stderr", error);
                core.end(EndReason::Fault(error.clone()));
                core.event(Event::Fault(error));
                break;
            }
        }
    }
}
/// Launch and wire the four host threads of a launched connection. `intake`
/// is the receive policy of `connect_device`; None for `connect`.
pub(crate) fn start(
    spec: LaunchSpec,
    intake: Option<DevicePolicy>,
    stderr_capture: Option<oneshot::Sender<Result<Vec<u8>, Error>>>,
) -> Result<(Connection, Events), Error> {
    let Spawned {
        mut child,
        stdin,
        stdout,
        stderr,
        owner,
    } = spec.spawn()?;
    let pid = child.id();
    let stamp = platform::child_stamp(&child);
    let (events, receive) = queue::channel(intake.map_or(0, |policy| policy.reserve));
    let writer = Arc::new(Writer::new("stdin"));
    let core = Arc::new(Core::new(events, Arc::downgrade(&writer), intake));
    // Close the writer even when any subsequent worker cannot be created.
    // Otherwise its Condvar waiter would retain itself forever on setup failure.
    struct Startup {
        writer: Arc<Writer>,
        core: Arc<Core>,
        armed: bool,
    }
    impl Drop for Startup {
        fn drop(&mut self) {
            if self.armed {
                self.writer.close(true);
                self.core.end(EndReason::OwnerDropped);
            }
        }
    }
    let mut startup = Startup {
        writer: writer.clone(),
        core: core.clone(),
        armed: true,
    };
    let write_worker = {
        let writer = writer.clone();
        let core = core.clone();
        worker("rpc-stdin", move || writer.run(stdin, &core))?
    };
    let read_worker = {
        let core = core.clone();
        let writer = writer.clone();
        worker("rpc-stdout", move || {
            core.read(
                BufReader::with_capacity(4096, stdout),
                "stdout",
                EndReason::StdoutClosed,
            );
            writer.close(true);
        })?
    };
    let err_worker = {
        let core = core.clone();
        worker("rpc-stderr", move || {
            drain_stderr(&core, stderr, stderr_capture)
        })?
    };
    let (observed_exit, process_exit) = oneshot::channel();
    let (done, completion) = oneshot::channel();
    let on_exit = owner.on_exit();
    {
        let core = core.clone();
        let writer = writer.clone();
        worker("rpc-reap", move || {
            let status = child
                .wait()
                .map(Exit::from_status)
                .map_err(|e| Error::new(ErrorKind::OperatingSystem, "wait", e));
            let _ = observed_exit.send(status.clone());
            writer.close(true);
            let cleanup = on_exit();
            let mut result = status.and_then(|status| cleanup.map(|()| status));
            for handle in [write_worker, read_worker, err_worker] {
                if handle.join().is_err() {
                    result = Err(Error::new(
                        ErrorKind::Worker,
                        "join IO",
                        "IO worker panicked",
                    ));
                }
            }
            if let Err(error) = &result {
                core.end(EndReason::Fault(error.clone()));
                core.event(Event::Fault(error.clone()));
            }
            let reason = lock(&core.requests)
                .end
                .clone()
                .unwrap_or(EndReason::StdoutClosed);
            core.events.finish(Event::Ended(reason));
            let _ = done.send(result);
        })?;
    }
    let completion = async move {
        completion
            .await
            .map_err(|e| Error::new(ErrorKind::Worker, "completion", e))?
    }
    .boxed()
    .shared();
    let process_exit = async move {
        process_exit
            .await
            .map_err(|e| Error::new(ErrorKind::Worker, "observe process exit", e))?
    }
    .boxed()
    .shared();
    startup.armed = false;
    Ok((
        Connection {
            pid,
            stamp,
            owner,
            core,
            writer,
            process_exit,
            completion,
        },
        Events(receive),
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn frames(writes: &mut Writes) -> Vec<Vec<u8>> {
        std::iter::from_fn(|| writes.pop().map(|item| item.bytes)).collect()
    }

    /// An output whose writes fail, or (`writes`) whose close fails. The writer's tests of
    /// `server` use it too: the crate has one of each test output.
    pub(crate) struct Broken {
        pub(crate) writes: bool,
    }
    impl Write for Broken {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.writes {
                Ok(bytes.len())
            } else {
                Err(std::io::Error::other("broken pipe"))
            }
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Sink for Broken {
        fn finish(self) -> std::io::Result<()> {
            if self.writes {
                Err(std::io::Error::other("close failed"))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn a_bounded_wait_says_running_only_of_a_child_not_seen_to_exit() {
        // SIM-REAP: every pair of what `wait` gave and what was seen of the
        // child's own exit. Only `wait`'s success is `Exited`; a seen exit is
        // never `StillRunning` or `Failed`, and an unseen one never `Unsettled`.
        let exit = Exit { code: Some(7) };
        let failed = |operation| Error::new(ErrorKind::OperatingSystem, operation, "EXAMPLE");
        let (cleanup, wait) = (failed("cleanup"), failed("wait"));
        let settled = |waited, exited| reaped(waited, || exited);
        for exited in [Ok(Ok(exit)), Ok(Err(wait.clone())), Err(Elapsed)] {
            assert_eq!(settled(Ok(Ok(exit)), exited), Reaped::Exited(exit));
        }
        for (waited, failure) in [
            (Err(Elapsed), None),
            (Ok(Err(cleanup.clone())), Some(cleanup.clone())),
        ] {
            assert_eq!(
                settled(waited, Ok(Ok(exit))),
                Reaped::Unsettled { exit, failure }
            );
        }
        assert_eq!(settled(Err(Elapsed), Err(Elapsed)), Reaped::StillRunning);
        assert_eq!(
            settled(Err(Elapsed), Ok(Err(wait.clone()))),
            Reaped::Failed(wait.clone())
        );
        for exited in [Ok(Err(wait)), Err(Elapsed)] {
            assert_eq!(
                settled(Ok(Err(cleanup.clone())), exited),
                Reaped::Failed(cleanup.clone())
            );
        }
    }

    #[test]
    fn a_writer_names_its_pipe_in_refusals_and_failures() {
        // Contract 10 kept "stdin" for a child's input; the served side's
        // output is "stdout". A writer that loses the name reports "write".
        for stream in ["stdin", "stdout"] {
            let (events, _receive) = queue::channel(0);
            let core = Core::new(events, Weak::new(), None);
            let writer = Writer::new(stream);
            let receipt = writer.push(b"frame\n".to_vec(), Lane::Normal).unwrap();
            writer.run(Broken { writes: false }, &core);
            let failed = futures::executor::block_on(receipt).unwrap_err();
            assert_eq!(
                (failed.kind, failed.operation.as_str()),
                (ErrorKind::Write, stream)
            );
            assert_eq!(failed.excerpt, b"frame\n");
            assert_eq!(core.end_reason(), Some(EndReason::Fault(failed)));
            let closed = writer.push(b"x".to_vec(), Lane::Normal).err().unwrap();
            assert_eq!(closed.kind, ErrorKind::Closed);
            assert_eq!(closed.detail, format!("{stream} closed"));

            // A close that fails after the accepted frames were written.
            let (events, _receive) = queue::channel(0);
            let core = Core::new(events, Weak::new(), None);
            let writer = Writer::new(stream);
            let receipt = writer.push(b"frame\n".to_vec(), Lane::Normal).unwrap();
            writer.close(false);
            writer.run(Broken { writes: true }, &core);
            futures::executor::block_on(receipt).unwrap();
            let Some(EndReason::Fault(error)) = core.end_reason() else {
                panic!("expected the close failure as the end reason")
            };
            assert_eq!(error.kind, ErrorKind::Write);
            assert_eq!(error.operation, format!("close {stream}"));
        }
    }

    #[test]
    fn urgent_frames_are_taken_first_and_each_lane_keeps_its_order() {
        let writer = Writer::new("stdin");
        for frame in [b"n1", b"n2"] {
            writer.push(frame.to_vec(), Lane::Normal).unwrap();
        }
        writer.push(b"u1".to_vec(), Lane::Urgent).unwrap();
        writer.push(b"n3".to_vec(), Lane::Normal).unwrap();
        let mut state = lock(&writer.state);
        assert_eq!(state.pop().unwrap().bytes, b"u1");
        drop(state);
        // A second urgent frame after the first was taken: still ahead of
        // every queued normal frame, which keep their push order.
        writer.push(b"u2".to_vec(), Lane::Urgent).unwrap();
        let mut state = lock(&writer.state);
        assert_eq!(frames(&mut state), [b"u2", b"n1", b"n2", b"n3"]);
    }

    #[test]
    fn a_full_send_queue_still_admits_one_urgent_frame() {
        // ST-3: sixteen normal frames, then the urgent lane's own slot.
        let writer = Writer::new("stdin");
        for _ in 0..crate::EVENT_CAPACITY {
            writer.push(b"n".to_vec(), Lane::Normal).unwrap();
        }
        let full = writer.push(b"n".to_vec(), Lane::Normal).err().unwrap();
        assert_eq!(full.kind, ErrorKind::QueueFull);
        writer.push(b"u".to_vec(), Lane::Urgent).unwrap();
        let full = writer.push(b"u".to_vec(), Lane::Urgent).err().unwrap();
        assert_eq!(full.kind, ErrorKind::QueueFull);
        // Closing refuses both lanes before anything is queued.
        writer.close(false);
        for lane in [Lane::Normal, Lane::Urgent] {
            let closed = writer.push(b"x".to_vec(), lane).err().unwrap();
            assert_eq!(closed.kind, ErrorKind::Closed);
        }
        // Accepted frames are still written after a close without discard.
        let mut state = lock(&writer.state);
        assert_eq!(state.urgent.len() + state.items.len(), 17);
        assert_eq!(state.pop().unwrap().bytes, b"u");
    }

    /// A core without a transport. Its writer is passed to each request and
    /// nothing drains it but the test.
    fn unconnected() -> Core {
        let (events, _receive) = queue::channel(0);
        Core::new(events, Weak::new(), None)
    }

    /// The next id, the pending replies, and the pending counts of the
    /// normal and the urgent lane.
    fn registry(core: &Core) -> (u64, usize, usize, usize) {
        let requests = lock(&core.requests);
        (
            requests.next,
            requests.pending.len(),
            requests.slots.load(Ordering::Acquire),
            requests.urgent.load(Ordering::Acquire),
        )
    }

    /// The frames queued in each lane: urgent, flow, normal.
    fn lanes(writer: &Writer) -> (usize, usize, usize) {
        let state = lock(&writer.state);
        (state.urgent.len(), state.flow.len(), state.items.len())
    }

    /// Take the queued frames away, as the writing thread would.
    fn drain(writer: &Writer) {
        let mut state = lock(&writer.state);
        state.urgent.clear();
        state.flow.clear();
        state.items.clear();
    }

    fn refusal(result: Result<PendingResponse, Error>) -> Error {
        match result {
            Ok(pending) => panic!("expected a refusal, got the request {:?}", pending.id),
            Err(error) => error,
        }
    }

    /// An output that keeps what was written, shared with the test (and with the tests of
    /// `server`).
    #[derive(Clone, Default)]
    pub(crate) struct Recorded(pub(crate) Arc<Mutex<Vec<u8>>>);
    impl Write for Recorded {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            lock(&self.0).extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Sink for Recorded {
        fn finish(self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn each_lane_has_its_own_send_slots_and_a_full_lane_refuses_before_queueing() {
        // Contract 29a, ST-3: sixteen normal slots, one urgent slot and
        // FLOW_SEND_SLOTS flow slots. No lane uses another lane's slots, and
        // a full lane is refused with QueueFull and queues nothing.
        let writer = Writer::new("stdin");
        for _ in 0..crate::FLOW_SEND_SLOTS {
            writer.push(b"f".to_vec(), Lane::Flow).unwrap();
        }
        let full = writer.push(b"f".to_vec(), Lane::Flow).err().unwrap();
        assert_eq!(
            (full.kind, full.operation.as_str(), full.detail.as_str()),
            (
                ErrorKind::QueueFull,
                "queue write",
                "flow send slots are full"
            )
        );
        assert_eq!(lanes(&writer), (0, crate::FLOW_SEND_SLOTS, 0));
        // A full flow lane leaves every normal slot and the urgent one.
        for _ in 0..crate::EVENT_CAPACITY {
            writer.push(b"n".to_vec(), Lane::Normal).unwrap();
        }
        writer.push(b"u".to_vec(), Lane::Urgent).unwrap();
        for (lane, detail) in [
            (Lane::Urgent, "urgent send slot is full"),
            (Lane::Flow, "flow send slots are full"),
            (Lane::Normal, "outbound queue is full"),
        ] {
            let full = writer.push(b"x".to_vec(), lane).err().unwrap();
            assert_eq!(
                (full.kind, full.detail.as_str()),
                (ErrorKind::QueueFull, detail)
            );
        }
        assert_eq!(
            lanes(&writer),
            (1, crate::FLOW_SEND_SLOTS, crate::EVENT_CAPACITY)
        );
        // A flow frame taken by the writer frees one flow slot and no slot
        // of the normal lane.
        let mut state = lock(&writer.state);
        assert_eq!(state.pop().unwrap().bytes, b"u");
        assert_eq!(state.pop().unwrap().bytes, b"f");
        drop(state);
        writer.push(b"f".to_vec(), Lane::Flow).unwrap();
        for lane in [Lane::Flow, Lane::Normal] {
            let full = writer.push(b"x".to_vec(), lane).err().unwrap();
            assert_eq!(full.kind, ErrorKind::QueueFull);
        }
        assert_eq!(
            lanes(&writer),
            (0, crate::FLOW_SEND_SLOTS, crate::EVENT_CAPACITY)
        );
    }

    #[test]
    fn the_writer_takes_urgent_then_flow_then_normal_frames_each_in_push_order() {
        // Contract 29a: between frames the writer takes Urgent, then Flow,
        // then Normal; within one lane, push order.
        let writer = Writer::new("stdin");
        for (frame, lane) in [
            (b"n1", Lane::Normal),
            (b"f1", Lane::Flow),
            (b"n2", Lane::Normal),
            (b"f2", Lane::Flow),
            (b"u1", Lane::Urgent),
        ] {
            writer.push(frame.to_vec(), lane).unwrap();
        }
        let mut state = lock(&writer.state);
        assert_eq!(state.pop().unwrap().bytes, b"u1");
        assert_eq!(state.pop().unwrap().bytes, b"f1");
        drop(state);
        // Frames pushed after some were taken join their own lane's order.
        for (frame, lane) in [
            (b"n3", Lane::Normal),
            (b"f3", Lane::Flow),
            (b"u2", Lane::Urgent),
        ] {
            writer.push(frame.to_vec(), lane).unwrap();
        }
        let mut state = lock(&writer.state);
        assert_eq!(
            frames(&mut state),
            [b"u2", b"f2", b"f3", b"n1", b"n2", b"n3"]
        );
    }

    #[test]
    fn the_writer_writes_the_lanes_in_their_order_and_a_discarding_close_refuses_every_lane() {
        // `run` writes Urgent, Flow, Normal and completes each receipt. A
        // discarding close (the transport ended) answers every queued frame
        // of every lane with Closed and writes none of them.
        let core = unconnected();
        let writer = Writer::new("stdin");
        let receipts: Vec<Receipt> = [
            (b"n\n", Lane::Normal),
            (b"f\n", Lane::Flow),
            (b"u\n", Lane::Urgent),
        ]
        .into_iter()
        .map(|(frame, lane)| writer.push(frame.to_vec(), lane).unwrap())
        .collect();
        writer.close(false);
        let out = Recorded::default();
        writer.run(out.clone(), &core);
        assert_eq!(*lock(&out.0), b"u\nf\nn\n");
        for receipt in receipts {
            futures::executor::block_on(receipt).unwrap();
        }
        assert_eq!(core.end_reason(), None);

        let writer = Writer::new("stdin");
        let receipts: Vec<Receipt> = [Lane::Normal, Lane::Flow, Lane::Urgent]
            .into_iter()
            .map(|lane| writer.push(b"x\n".to_vec(), lane).unwrap())
            .collect();
        writer.close(true);
        assert_eq!(lanes(&writer), (0, 0, 0));
        for receipt in receipts {
            let refused = futures::executor::block_on(receipt).unwrap_err();
            assert_eq!(
                (refused.kind, refused.detail.as_str()),
                (ErrorKind::Closed, "connection ended before write")
            );
        }
    }

    #[test]
    fn a_flow_frame_alone_wakes_the_writer() {
        // The writer waits while every lane is empty. A flow frame in an
        // otherwise empty queue must wake it: a credit is often the only
        // frame. The limit is generous; only a writer that sleeps through
        // the frame reaches it.
        let core = Arc::new(unconnected());
        let writer = Arc::new(Writer::new("stdin"));
        let out = Recorded::default();
        let running = {
            let (core, writer, out) = (core.clone(), writer.clone(), out.clone());
            thread::spawn(move || writer.run(out, &core))
        };
        let mut receipt = writer.push(b"f\n".to_vec(), Lane::Flow).unwrap();
        let written = wait_until(&mut receipt, Duration::from_secs(60));
        writer.close(false);
        running.join().unwrap();
        assert!(matches!(written, Ok(Ok(()))), "{written:?}");
        assert_eq!(*lock(&out.0), b"f\n");
    }

    #[test]
    fn a_notification_takes_its_lane_s_send_slot_and_no_id_or_pending_slot() {
        // Contract 29a: the send rules of a lane are the same for requests
        // and notifications, and a notification uses no pending slot.
        // `Lane::Normal` is contract 10's `notify`; an urgent notification
        // takes the urgent send slot (S2-C decisions 9, row a, item 6).
        let core = unconnected();
        let writer = Writer::new("stdin");
        let params = RawValue::from_string("[1]".into()).unwrap();
        for (lane, method) in [
            (Lane::Normal, "normal"),
            (Lane::Flow, "flow"),
            (Lane::Urgent, "urgent"),
        ] {
            core.notify(&writer, lane, method, Some(&params)).unwrap();
        }
        assert_eq!(lanes(&writer), (1, 1, 1));
        assert_eq!(registry(&core), (1, 0, 0, 0));
        let mut state = lock(&writer.state);
        assert_eq!(
            frames(&mut state),
            [
                b"{\"jsonrpc\":\"2.0\",\"method\":\"urgent\",\"params\":[1]}\n".as_slice(),
                b"{\"jsonrpc\":\"2.0\",\"method\":\"flow\",\"params\":[1]}\n",
                b"{\"jsonrpc\":\"2.0\",\"method\":\"normal\",\"params\":[1]}\n",
            ]
        );
        drop(state);

        // An urgent notification holds the urgent send slot: an urgent
        // request is refused before sending and takes no id.
        core.notify(&writer, Lane::Urgent, "urgent", None).unwrap();
        let full = refusal(core.request(&writer, Lane::Urgent, "safe", None));
        assert_eq!(
            (full.kind, full.detail.as_str()),
            (ErrorKind::QueueFull, "urgent send slot is full")
        );
        assert_eq!(registry(&core), (1, 0, 0, 0));
        drain(&writer);

        // Flow requests and flow notifications share the flow send slots.
        let flow = core.request(&writer, Lane::Flow, "flow", None).unwrap();
        for _ in 1..crate::FLOW_SEND_SLOTS {
            core.notify(&writer, Lane::Flow, "flow", None).unwrap();
        }
        let full = core
            .notify(&writer, Lane::Flow, "flow", None)
            .err()
            .unwrap();
        assert_eq!(full.kind, ErrorKind::QueueFull);
        let full = refusal(core.request(&writer, Lane::Flow, "flow", None));
        assert_eq!(full.kind, ErrorKind::QueueFull);
        assert_eq!(flow.id, Id::String("rpc:1".into()));
        assert_eq!(registry(&core), (2, 1, 1, 0));
        assert_eq!(lanes(&writer), (0, crate::FLOW_SEND_SLOTS, 0));
        drain(&writer);

        // Once the transport ended every lane refuses with Closed. The frame
        // is checked first, as contract 10's `notify` always did.
        core.end(EndReason::StdoutClosed);
        let long = "m".repeat(MAX_LINE_BYTES + 1);
        for lane in [Lane::Normal, Lane::Flow, Lane::Urgent] {
            let closed = core.notify(&writer, lane, "late", None).err().unwrap();
            assert_eq!(
                (
                    closed.kind,
                    closed.operation.as_str(),
                    closed.detail.as_str()
                ),
                (ErrorKind::Closed, "send", "transport ended")
            );
            let too_long = core.notify(&writer, lane, &long, None).err().unwrap();
            assert_eq!(too_long.kind, ErrorKind::LineLimit);
        }
        assert_eq!(lanes(&writer), (0, 0, 0));
    }

    #[test]
    fn a_flow_request_meets_the_refusals_of_request_and_is_queued_in_the_flow_lane() {
        // Contract 29a: `request_in(Lane::Flow, ..)` is accepted and queued
        // in the flow lane. It refuses as `request` does (Closed,
        // PendingLimit, IdExhausted, LineLimit, a full lane); no refusal uses
        // an id or a pending slot, and nothing is queued.
        let core = unconnected();
        let writer = Writer::new("stdin");
        let first = core.request(&writer, Lane::Flow, "m", None).unwrap();
        assert_eq!(first.id, Id::String("rpc:1".into()));
        assert_eq!(registry(&core), (2, 1, 1, 0));
        assert_eq!(lanes(&writer), (0, 1, 0));
        let mut state = lock(&writer.state);
        assert_eq!(
            frames(&mut state),
            [b"{\"id\":\"rpc:1\",\"jsonrpc\":\"2.0\",\"method\":\"m\"}\n"]
        );
        drop(state);

        let long = "m".repeat(MAX_LINE_BYTES + 1);
        let too_long = refusal(core.request(&writer, Lane::Flow, &long, None));
        assert_eq!(too_long.kind, ErrorKind::LineLimit);

        let next = lock(&core.requests).next;
        lock(&core.requests).next = u64::MAX;
        let exhausted = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(exhausted.kind, ErrorKind::IdExhausted);
        lock(&core.requests).next = next;
        assert_eq!(registry(&core), (2, 1, 1, 0));
        assert_eq!(lanes(&writer), (0, 0, 0));

        core.end(EndReason::StdoutClosed);
        let closed = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(
            (closed.kind, closed.detail.as_str()),
            (ErrorKind::Closed, "transport ended")
        );
        assert_eq!(registry(&core).0, 2);
        assert_eq!(lanes(&writer), (0, 0, 0));
    }

    #[test]
    fn a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot() {
        // Contract 29a: the flow lane shares MAX_PENDING_REQUESTS with Normal.
        // The urgent lane's own slot, taken here, does not refuse it.
        let core = unconnected();
        let writer = Writer::new("stdin");
        let urgent = core.request(&writer, Lane::Urgent, "safe", None).unwrap();
        drain(&writer);
        let mut normal = vec![core.request(&writer, Lane::Flow, "m", None).unwrap()];
        drain(&writer);
        for _ in 0..MAX_PENDING_REQUESTS - 2 {
            normal.push(core.request(&writer, Lane::Normal, "m", None).unwrap());
            drain(&writer);
        }
        // One normal slot is left: a flow request takes it.
        normal.push(core.request(&writer, Lane::Flow, "m", None).unwrap());
        drain(&writer);
        // Normal and flow requests took every normal slot: both lanes are
        // refused by the normal limit. That it comes before a full flow send
        // lane is the next test's.
        for lane in [Lane::Flow, Lane::Normal] {
            let full = refusal(core.request(&writer, lane, "m", None));
            assert_eq!(
                (full.kind, full.detail.as_str()),
                (
                    ErrorKind::PendingLimit,
                    "outstanding or unconsumed response limit reached"
                )
            );
        }
        // The ids run on without a gap: rpc:1 urgent, then the others.
        assert_eq!(urgent.id, Id::String("rpc:1".into()));
        let ids: Vec<Id> = normal.iter().map(|pending| pending.id.clone()).collect();
        let expected: Vec<Id> = (2..=MAX_PENDING_REQUESTS + 1)
            .map(|n| Id::String(format!("rpc:{n}")))
            .collect();
        assert_eq!(ids, expected);
        assert_eq!(
            registry(&core),
            (
                MAX_PENDING_REQUESTS as u64 + 2,
                MAX_PENDING_REQUESTS + 1,
                MAX_PENDING_REQUESTS,
                1
            )
        );
    }

    /// One flow request on a core whose flow send slots are full, of flow
    /// notifications (they take no id and no pending slot); before it, every
    /// pending slot is taken by normal requests when `pending_full`, the id
    /// space is at its end when `ids_out`, and the transport ended when
    /// `ended`. The kind of the refusal, and whether the registry and the
    /// lanes are as they were before the request.
    fn a_flow_request_on_a_full_flow_lane(
        pending_full: bool,
        ids_out: bool,
        ended: bool,
        method: &str,
    ) -> (ErrorKind, bool) {
        let core = unconnected();
        let writer = Writer::new("stdin");
        let mut pending = Vec::new();
        if pending_full {
            for _ in 0..MAX_PENDING_REQUESTS {
                pending.push(core.request(&writer, Lane::Normal, "m", None).unwrap());
                drain(&writer);
            }
        }
        for _ in 0..crate::FLOW_SEND_SLOTS {
            core.notify(&writer, Lane::Flow, "credit", None).unwrap();
        }
        if ids_out {
            lock(&core.requests).next = u64::MAX;
        }
        if ended {
            core.end(EndReason::StdoutClosed);
        }
        let before = (registry(&core), lanes(&writer));
        let refused = refusal(core.request(&writer, Lane::Flow, method, None));
        let unchanged = (registry(&core), lanes(&writer)) == before;
        drop(pending);
        (refused.kind, unchanged)
    }

    #[test]
    fn a_flow_request_meets_the_refusals_of_request_before_its_full_send_slots() {
        // Contract 29a (`hbs_rpc.md`, "보내는 칸"): the refusal order of
        // `request_in(Lane::Flow, ..)` is that of `request`, `Closed`, the
        // pending limit, the id, the frame, and the flow send slots last
        // (S2-N2 review F3). Each row keeps the state of the row above it and
        // adds the next earlier refusal, so a check moved after the send
        // slots, or two checks swapped, gives another kind in some row. No
        // refusal takes an id, a pending slot or a send slot.
        let long = "m".repeat(MAX_LINE_BYTES + 1);
        for (pending_full, ids_out, ended, method, expected) in [
            (false, false, false, "m", ErrorKind::QueueFull),
            (false, false, false, long.as_str(), ErrorKind::LineLimit),
            (false, true, false, long.as_str(), ErrorKind::IdExhausted),
            (true, true, false, long.as_str(), ErrorKind::PendingLimit),
            (true, true, true, long.as_str(), ErrorKind::Closed),
        ] {
            let (refused, unchanged) =
                a_flow_request_on_a_full_flow_lane(pending_full, ids_out, ended, method);
            assert_eq!(refused, expected);
            assert!(unchanged, "{expected:?}");
        }
    }

    #[test]
    fn a_closed_writer_refuses_the_flow_lane_and_queues_nothing_more() {
        // A closed writer refuses every lane with Closed, the flow lane too;
        // the flow frame accepted before the close is still to be written.
        let writer = Writer::new("stdin");
        writer.push(b"f".to_vec(), Lane::Flow).unwrap();
        writer.close(false);
        let closed = writer.push(b"f".to_vec(), Lane::Flow).err().unwrap();
        assert_eq!(
            (closed.kind, closed.detail.as_str()),
            (ErrorKind::Closed, "stdin closed")
        );
        assert_eq!(lanes(&writer), (0, 1, 0));
    }
}

#[cfg(test)]
#[path = "../tests/eof_observation/mod.rs"]
mod eof_observation;
