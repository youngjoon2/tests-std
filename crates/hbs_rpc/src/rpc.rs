use crate::{
    DropCount, Error, ErrorKind, Exit, Id, Lane, LaunchSpec, MAX_LINE_BYTES, MAX_PENDING_REQUESTS,
    Message, MessageKind, Outcome, RawValue, Reaped, framing, platform,
    process::Spawned,
    protocol,
    queue::{self, lock},
    task,
    termination::TerminationNotice,
};
use futures::{
    Future, FutureExt, Stream,
    channel::oneshot,
    future::{BoxFuture, Shared},
};
use std::{
    collections::{BTreeMap, VecDeque},
    io::{BufReader, Read, Write},
    pin::Pin,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll},
    thread,
    time::Duration,
};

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

pub struct Events(queue::Receiver);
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
    slots: Arc<AtomicUsize>,
    pending: BTreeMap<String, Reply>,
    end: Option<EndReason>,
}
pub(crate) struct Core {
    requests: Mutex<Requests>,
    events: queue::Sender,
    writer: std::sync::Weak<Writer>,
    termination: TerminationNotice,
}
impl Core {
    pub(crate) fn end_reason(&self) -> Option<EndReason> {
        lock(&self.requests).end.clone()
    }
    pub(crate) fn termination(&self) -> crate::TerminationSignal {
        self.termination.signal()
    }
    fn end(&self, reason: EndReason) {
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
    fn event(&self, event: Event) -> bool {
        let bytes = match &event {
            Event::Message(message) => message.raw().as_bytes(),
            Event::Stderr(bytes) => bytes,
            Event::Fault(error) => &error.excerpt,
            Event::StderrDropped(_) | Event::Ended(_) | Event::Dropped(_) => &[],
        };
        let excerpt = bytes[..bytes.len().min(512)].to_vec();
        if self.events.send(event) {
            return true;
        }
        let error = Error::new(
            ErrorKind::QueueFull,
            "receive events",
            "event capacity exceeded or receiver dropped; transport stopped",
        )
        .bytes(&excerpt);
        self.end(EndReason::Fault(error.clone()));
        self.events.finish(Event::Fault(error));
        false
    }
    fn dispatch(&self, message: Message) -> bool {
        let MessageKind::Response { ref id, .. } = message.kind else {
            return self.event(Event::Message(message));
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
}
struct WriteItem {
    bytes: Vec<u8>,
    ack: oneshot::Sender<Result<(), Error>>,
}
struct Writes {
    items: VecDeque<WriteItem>,
    closed: bool,
}
pub(crate) struct Writer {
    state: Mutex<Writes>,
    ready: Condvar,
}
impl Writer {
    fn push(&self, bytes: Vec<u8>) -> Result<Receipt, Error> {
        let mut state = lock(&self.state);
        if state.closed {
            return Err(Error::new(ErrorKind::Closed, "queue write", "stdin closed"));
        }
        if state.items.len() >= crate::EVENT_CAPACITY {
            return Err(Error::new(
                ErrorKind::QueueFull,
                "queue write",
                "outbound queue is full",
            ));
        }
        let (ack, receive) = oneshot::channel();
        state.items.push_back(WriteItem { bytes, ack });
        self.ready.notify_one();
        Ok(Receipt(receive))
    }
    pub(crate) fn close(&self, discard: bool) {
        let mut state = lock(&self.state);
        state.closed = true;
        if discard {
            for item in state.items.drain(..) {
                let _ = item.ack.send(Err(Error::new(
                    ErrorKind::Closed,
                    "write",
                    "connection ended before write",
                )));
            }
        }
        self.ready.notify_one();
    }
    fn run(&self, mut stdin: impl Write, core: &Core) {
        loop {
            let mut state = lock(&self.state);
            while state.items.is_empty() && !state.closed {
                state = match self.ready.wait(state) {
                    Ok(state) => state,
                    Err(e) => e.into_inner(),
                };
            }
            let Some(item) = state.items.pop_front() else {
                return;
            };
            drop(state);
            let result = stdin
                .write_all(&item.bytes)
                .and_then(|()| stdin.flush())
                .map_err(|e| Error::new(ErrorKind::Write, "stdin", e).bytes(&item.bytes));
            if let Err(error) = &result {
                core.end(EndReason::Fault(error.clone()));
                core.event(Event::Fault(error.clone()));
                self.close(true);
            }
            let failed = result.is_err();
            let _ = item.ack.send(result);
            if failed {
                return;
            }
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
    /// has its own pending slot and reserved send slot and is written first.
    pub fn request_in(
        &mut self,
        lane: Lane,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        let _ = (lane, method, params);
        Err(Error::new(
            ErrorKind::NotInThisStage,
            "request_in",
            "contract 20 skeleton: send lanes are not in this stage",
        ))
    }
    /// Wait on the calling thread, up to `limit`, for what `wait` gives.
    /// `StillRunning` changes nothing; a `Cooperative` child is never killed.
    pub fn reap_within(&self, limit: Duration) -> Reaped {
        let _ = limit;
        Reaped::Failed(Error::new(
            ErrorKind::NotInThisStage,
            "reap_within",
            "contract 20 skeleton: bounded reaping is not in this stage",
        ))
    }
    pub fn request(
        &mut self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<PendingResponse, Error> {
        let mut requests = lock(&self.core.requests);
        if requests.end.is_some() {
            return Err(Error::new(ErrorKind::Closed, "request", "transport ended"));
        }
        if requests.slots.load(Ordering::Acquire) >= MAX_PENDING_REQUESTS {
            return Err(Error::new(
                ErrorKind::PendingLimit,
                "request",
                "outstanding or unconsumed response limit reached",
            ));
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
        self.writer.push(bytes)?;
        requests.slots.fetch_add(1, Ordering::Relaxed);
        let slot = Arc::new(ResponseSlot(requests.slots.clone()));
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
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error> {
        self.send(method_message(None, method, params)?)
    }
    pub fn respond(&self, id: &Id, outcome: Outcome<'_>) -> Result<Receipt, Error> {
        let id = id.raw()?;
        let version = version()?;
        let (key, value) = match outcome {
            Outcome::Result(value) => ("result", value),
            Outcome::Error(value) => ("error", value),
        };
        self.send(protocol::encode(BTreeMap::from([
            ("jsonrpc", &*version),
            ("id", &*id),
            (key, value),
        ]))?)
    }
    fn send(&self, bytes: Vec<u8>) -> Result<Receipt, Error> {
        if lock(&self.core.requests).end.is_some() {
            return Err(Error::new(ErrorKind::Closed, "send", "transport ended"));
        }
        self.writer.push(bytes)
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
    task::background("rpc-connect", move || start(spec)).await
}
fn worker(
    name: &str,
    work: impl FnOnce() + Send + 'static,
) -> Result<thread::JoinHandle<()>, Error> {
    thread::Builder::new()
        .name(name.into())
        .spawn(work)
        .map_err(|e| Error::new(ErrorKind::Worker, name, e))
}
fn start(spec: LaunchSpec) -> Result<(Connection, Events), Error> {
    let Spawned {
        mut child,
        stdin,
        stdout,
        mut stderr,
        owner,
    } = spec.spawn()?;
    let pid = child.id();
    let (events, receive) = queue::channel();
    let writer = Arc::new(Writer {
        state: Mutex::new(Writes {
            items: VecDeque::new(),
            closed: false,
        }),
        ready: Condvar::new(),
    });
    let core = Arc::new(Core {
        requests: Mutex::new(Requests {
            next: 1,
            slots: Arc::new(AtomicUsize::new(0)),
            pending: BTreeMap::new(),
            end: None,
        }),
        events,
        writer: Arc::downgrade(&writer),
        termination: TerminationNotice::new(),
    });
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
            let mut read = BufReader::with_capacity(4096, stdout);
            loop {
                match framing::line(&mut read, MAX_LINE_BYTES) {
                    Ok(Some(bytes)) => {
                        let keep = match Message::parse(&bytes) {
                            Ok(message) => core.dispatch(message),
                            Err(error) => core.event(Event::Fault(error)),
                        };
                        if !keep {
                            break;
                        }
                    }
                    Ok(None) => {
                        core.end(EndReason::StdoutClosed);
                        break;
                    }
                    Err(error) => {
                        core.end(EndReason::Fault(error.clone()));
                        core.event(Event::Fault(error));
                        break;
                    }
                }
            }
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
