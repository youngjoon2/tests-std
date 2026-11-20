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
    /// `Closed`, then the lane's pending limit, the id space, the frame, and last the send
    /// queue (`Writer::push`), which on `Lane::Flow` is the contract-29a stub.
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
            // Contract 29a: a request on the flow lane counts against the
            // normal pending limit; only its send slot differs.
            Lane::Flow | Lane::Normal => (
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
    /// The urgent lane: written before any queued normal frame.
    urgent: VecDeque<WriteItem>,
    items: VecDeque<WriteItem>,
    closed: bool,
}
impl Writes {
    /// The next frame to write: urgent first, each lane in its push order.
    fn pop(&mut self) -> Option<WriteItem> {
        self.urgent.pop_front().or_else(|| self.items.pop_front())
    }
    fn is_empty(&self) -> bool {
        self.urgent.is_empty() && self.items.is_empty()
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
                items: VecDeque::new(),
                closed: false,
            }),
            ready: Condvar::new(),
            stream,
        }
    }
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
            Lane::Flow => {
                return Err(Error::new(
                    ErrorKind::NotInThisStage,
                    "queue write",
                    "contract 29a skeleton: the flow lane is not in this stage",
                ));
            }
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
    owner: platform::Owner,
    core: Arc<Core>,
    writer: Arc<Writer>,
    completion: Shared<BoxFuture<'static, Result<Exit, Error>>>,
}
impl Connection {
    pub fn pid(&self) -> u32 {
        self.pid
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
    /// and uses the flow lane's send slots.
    pub fn request_in(
        &mut self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        self.core.request(&self.writer, lane, method, params)
    }
    /// Wait on the calling thread, up to `limit`, for what `wait` gives.
    /// `StillRunning` changes nothing; a `Cooperative` child is never killed.
    pub fn reap_within(&self, limit: Duration) -> Reaped {
        // A clone of the shared completion: dropping it after the limit
        // cancels nothing. The reap worker keeps driving the real wait.
        let mut completion = self.completion.clone();
        match wait_until(&mut completion, limit) {
            Ok(Ok(exit)) => Reaped::Exited(exit),
            Ok(Err(error)) => Reaped::Failed(error),
            Err(Elapsed) => Reaped::StillRunning,
        }
    }
    pub fn request(
        &mut self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        self.request_in(Lane::Normal, method, params)
    }
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error> {
        self.send(method_message(None, method, params)?)
    }
    /// Queue a notification in `lane` (contract 29a). `Lane::Normal` is
    /// `notify`; `Lane::Flow` has its own `FLOW_SEND_SLOTS` and is written
    /// after any urgent frame and before every queued normal frame.
    pub fn notify_in(
        &self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Receipt, Error> {
        let _ = (lane, method, params);
        Err(Error::new(
            ErrorKind::NotInThisStage,
            "notify_in",
            "contract 29a skeleton: notifications by lane are not in this stage",
        ))
    }
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        self.send(response_message(id, outcome)?)
    }
    fn send(&self, bytes: Vec<u8>) -> Result<Receipt, Error> {
        if lock(&self.core.requests).end.is_some() {
            return Err(Error::new(ErrorKind::Closed, "send", "transport ended"));
        }
        self.writer.push(bytes, Lane::Normal)
    }
    /// Drain accepted writes, then close stdin. This does not synthesize a message.
    pub fn close_stdin(&self) {
        self.writer.close(false);
    }
    /// Resolves after process exit AND pipe/worker completion, preserving its last reply.
    pub async fn wait(&self) -> Result<Exit, Error> {
        self.completion.clone().await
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
fn method_message(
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
    task::background("rpc-connect", move || start(spec, None)).await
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
/// Launch and wire the four host threads of a launched connection. `intake`
/// is the receive policy of `connect_device`; None for `connect`.
pub(crate) fn start(
    spec: LaunchSpec,
    intake: Option<DevicePolicy>,
) -> Result<(Connection, Events), Error> {
    let Spawned {
        mut child,
        stdin,
        stdout,
        mut stderr,
        owner,
    } = spec.spawn()?;
    let pid = child.id();
    let (events, receive) = queue::channel();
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
        })?
    };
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
    startup.armed = false;
    Ok((
        Connection {
            pid,
            owner,
            core,
            writer,
            completion,
        },
        Events(receive),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(writes: &mut Writes) -> Vec<Vec<u8>> {
        std::iter::from_fn(|| writes.pop().map(|item| item.bytes)).collect()
    }

    /// An output whose writes fail, or (`writes`) whose close fails.
    struct Broken {
        writes: bool,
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
    fn a_writer_names_its_pipe_in_refusals_and_failures() {
        // Contract 10 kept "stdin" for a child's input; the served side's
        // output is "stdout". A writer that loses the name reports "write".
        for stream in ["stdin", "stdout"] {
            let (events, _receive) = queue::channel();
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
            let (events, _receive) = queue::channel();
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
        let (events, _receive) = queue::channel();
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

    fn queued(writer: &Writer) -> usize {
        let state = lock(&writer.state);
        state.urgent.len() + state.items.len()
    }

    /// Take the queued frames away, as the writing thread would.
    fn drain(writer: &Writer) {
        let mut state = lock(&writer.state);
        state.urgent.clear();
        state.items.clear();
    }

    fn refusal(result: Result<PendingResponse, Error>) -> Error {
        match result {
            Ok(pending) => panic!("expected a refusal, got the request {:?}", pending.id),
            Err(error) => error,
        }
    }

    #[test]
    fn a_flow_request_meets_the_refusals_of_request_before_the_stage_stub() {
        // Contract 29a, "이 단계의 상태": `request_in(Lane::Flow, ..)` refuses
        // as `request` does first (Closed, PendingLimit, IdExhausted,
        // LineLimit) and only then with NotInThisStage. No refusal uses an id
        // or a pending slot, and nothing is queued.
        let core = unconnected();
        let writer = Writer::new("stdin");
        let stub = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(
            (stub.kind, stub.operation.as_str()),
            (ErrorKind::NotInThisStage, "queue write")
        );
        assert_eq!(registry(&core), (1, 0, 0, 0));
        assert_eq!(queued(&writer), 0);
        // The id the refused request did not take goes to the next request.
        let first = core.request(&writer, Lane::Normal, "m", None).unwrap();
        assert_eq!(first.id, Id::String("rpc:1".into()));
        drain(&writer);

        let long = "m".repeat(MAX_LINE_BYTES + 1);
        let too_long = refusal(core.request(&writer, Lane::Flow, &long, None));
        assert_eq!(too_long.kind, ErrorKind::LineLimit);

        let next = lock(&core.requests).next;
        lock(&core.requests).next = u64::MAX;
        let exhausted = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(exhausted.kind, ErrorKind::IdExhausted);
        lock(&core.requests).next = next;
        assert_eq!(registry(&core), (2, 1, 1, 0));

        core.end(EndReason::StdoutClosed);
        let closed = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(
            (closed.kind, closed.detail.as_str()),
            (ErrorKind::Closed, "transport ended")
        );
        assert_eq!(registry(&core).0, 2);
        assert_eq!(queued(&writer), 0);
    }

    #[test]
    fn a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot() {
        // Contract 29a: the flow lane shares MAX_PENDING_REQUESTS with Normal.
        // The urgent lane's own slot, taken here, does not refuse it.
        let core = unconnected();
        let writer = Writer::new("stdin");
        let urgent = core.request(&writer, Lane::Urgent, "safe", None).unwrap();
        drain(&writer);
        let stub = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(stub.kind, ErrorKind::NotInThisStage);
        let mut normal = Vec::new();
        for _ in 0..MAX_PENDING_REQUESTS - 1 {
            normal.push(core.request(&writer, Lane::Normal, "m", None).unwrap());
            drain(&writer);
        }
        // One normal slot is left: the flow request passes the limit, meets
        // the stub and leaves that slot to the next normal request.
        let stub = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(stub.kind, ErrorKind::NotInThisStage);
        normal.push(core.request(&writer, Lane::Normal, "m", None).unwrap());
        drain(&writer);
        // Every normal slot is taken: the normal limit refuses it first.
        let full = refusal(core.request(&writer, Lane::Flow, "m", None));
        assert_eq!(
            (full.kind, full.detail.as_str()),
            (
                ErrorKind::PendingLimit,
                "outstanding or unconsumed response limit reached"
            )
        );
        // The ids run on without a gap: rpc:1 urgent, then the normal ones.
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

    #[test]
    fn the_writer_refuses_a_flow_frame_as_closed_first_and_queues_none() {
        // Contract 29a stub of the send queue: on an open writer the flow
        // lane is NotInThisStage; a closed writer refuses every lane with
        // Closed, the flow lane too.
        let writer = Writer::new("stdin");
        let stub = writer.push(b"f".to_vec(), Lane::Flow).err().unwrap();
        assert_eq!(stub.kind, ErrorKind::NotInThisStage);
        assert_eq!(queued(&writer), 0);
        writer.close(false);
        let closed = writer.push(b"f".to_vec(), Lane::Flow).err().unwrap();
        assert_eq!(
            (closed.kind, closed.detail.as_str()),
            (ErrorKind::Closed, "stdin closed")
        );
        assert_eq!(queued(&writer), 0);
    }
}
