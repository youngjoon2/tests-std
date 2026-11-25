//! Lossless, deadline-bounded process exchanges for the isolated conformance session.
use super::{TunnelCall, peer::Peer};
use futures::{Stream, future::poll_fn};
use hbs_rpc::{
    Connection, DevicePolicy, Event, Events, Intake, LaunchSpec, Message, MessageKind,
    PendingResponse, Reaped, StderrCapture, Termination, connect_device_capturing_stderr,
    wait_until,
};
use hbs_wire::device::{Body, Method, TunnelAddress, TunnelRead, TunnelWrite};
use std::{
    future::Future,
    pin::Pin,
    task::Poll,
    time::{Duration, Instant},
};

pub(super) const LIMIT: Duration = Duration::from_secs(5);
const JOURNAL_BYTES: usize = 1024 * 1024;
const JOURNAL_FRAMES: usize = 4096;
pub(super) const TUNNEL: &str = "tunnel:conformance";

pub(super) struct Pending {
    response: PendingResponse,
    started: Instant,
}

pub(super) struct Frame {
    pub at: Instant,
    pub bytes: Vec<u8>,
}

pub(super) struct Child {
    connection: Connection,
    events: Events,
    peer: Option<Peer>,
    pub writes: Vec<Frame>,
    pub reads: Vec<Vec<u8>>,
    pub notifications: Vec<Message>,
    pub diagnostics: Vec<u8>,
    pub held: Vec<Vec<u8>>,
    capture: Option<StderrCapture>,
    closed: bool,
    ended: bool,
    journal_bytes: usize,
}

fn classify(_: &Message) -> Intake {
    Intake::Normal
}

impl Child {
    pub(super) fn launch(spec: LaunchSpec, peer: Option<Peer>) -> Result<Self, String> {
        if spec.termination != Termination::SafeOnEof {
            return Err("conformance requires SafeOnEof".into());
        }
        let mut launch = Box::pin(connect_device_capturing_stderr(
            spec,
            DevicePolicy {
                classify,
                reserve: 0,
            },
        ));
        let (connection, events, capture) = wait_until(&mut launch, LIMIT)
            .map_err(|_| "process launch deadline")?
            .map_err(|error| error.to_string())?;
        Ok(Self {
            connection,
            events,
            peer,
            writes: Vec::new(),
            reads: Vec::new(),
            notifications: Vec::new(),
            diagnostics: Vec::new(),
            held: Vec::new(),
            capture: Some(capture),
            closed: false,
            ended: false,
            journal_bytes: 0,
        })
    }

    fn begin<B: Body>(&mut self, method: Method, body: &B) -> Result<Pending, String> {
        let raw = body
            .encode()
            .map_err(|error| format!("request encoding: {error:?}"))?;
        let response = self
            .connection
            .request_in(crate::session::lane(method), method.as_str(), Some(&raw))
            .map_err(|error| error.to_string())?;
        Ok(Pending {
            response,
            started: Instant::now(),
        })
    }

    pub(super) fn request<B: Body>(&mut self, method: Method, body: &B) -> Result<Pending, String> {
        if method == Method::DeviceInvoke {
            return Err("invoke requires private tunnel authority".into());
        }
        self.begin(method, body)
    }

    pub(super) fn invoke(&mut self, call: TunnelCall) -> Result<Pending, String> {
        self.begin(Method::DeviceInvoke, &call.invoke)
    }

    pub(super) fn notify<B: Body>(&self, method: Method, body: &B) -> Result<(), String> {
        if method == Method::DeviceInvoke {
            return Err("invoke is not a notification".into());
        }
        let raw = body
            .encode()
            .map_err(|error| format!("notification encoding: {error:?}"))?;
        // The product link's lane of the method (FR-FNB-20): `device.cancel` and credit are on
        // the flow lane, so conformance checks the order the product writes.
        let lane = crate::session::lane(method);
        let mut receipt = self
            .connection
            .notify_in(lane, method.as_str(), Some(&raw))
            .map_err(|error| error.to_string())?;
        wait_until(&mut receipt, LIMIT)
            .map_err(|_| "notification write deadline")?
            .map_err(|error| error.to_string())
    }

    fn account(&mut self, count: usize) -> Result<(), String> {
        self.journal_bytes = self
            .journal_bytes
            .checked_add(count)
            .ok_or("conformance journal overflow")?;
        if self.journal_bytes > JOURNAL_BYTES
            || self.writes.len() + self.reads.len() + self.notifications.len() + self.held.len()
                >= JOURNAL_FRAMES
        {
            return Err("conformance journal bound".into());
        }
        Ok(())
    }

    fn event(&mut self, event: Event, reply: bool) -> Result<(), String> {
        match event {
            Event::Message(message) => {
                self.account(message.raw().len())?;
                if matches!(&message.kind, MessageKind::Notification { method } if method == Method::TunnelWrite.as_str())
                {
                    let raw = message
                        .field("params")
                        .ok_or("tunnel notification lacks params")?;
                    let decoded = TunnelWrite::decode(raw)
                        .map_err(|error| format!("tunnel write: {error:?}"))?;
                    if !decoded.unknown_fields.is_empty() || decoded.value.tunnel.as_str() != TUNNEL
                    {
                        return Err("unexpected tunnel or tunnel extension".into());
                    }
                    let bytes = decoded.value.bytes;
                    self.writes.push(Frame {
                        at: Instant::now(),
                        bytes: bytes.clone(),
                    });
                    let peer = self
                        .peer
                        .as_mut()
                        .ok_or("twin emitted byte tunnel traffic")?;
                    if let Some(answer) = peer.receive(&bytes)? {
                        if reply && !self.closed {
                            self.input(answer)?;
                        } else {
                            self.account(answer.len())?;
                            self.held.push(answer);
                        }
                    }
                } else if matches!(&message.kind, MessageKind::Notification { method } if method == Method::DeviceEvent.as_str() || method == Method::Log.as_str())
                {
                    self.notifications.push(message);
                } else {
                    return Err(format!("unexpected process message: {}", message.raw()));
                }
            }
            Event::Stderr(_) | Event::StderrDropped(_) => {
                return Err(
                    "unexpected streamed stderr during separate conformance capture".into(),
                );
            }
            Event::Ended(hbs_rpc::EndReason::StdoutClosed) => self.ended = true,
            Event::Ended(reason) => {
                self.ended = true;
                return Err(format!("conformance process stream ended: {reason:?}"));
            }
            Event::Fault(error) => return Err(error.to_string()),
            Event::Dropped(count) => {
                return Err(format!(
                    "conformance protocol observation dropped: {count:?}"
                ));
            }
        }
        Ok(())
    }

    pub(super) fn wait(&mut self, pending: &mut Pending, reply: bool) -> Result<Message, String> {
        loop {
            let left = LIMIT.saturating_sub(pending.started.elapsed());
            if left.is_zero() {
                return Err("conformance request deadline".into());
            }
            let mut next = poll_fn(|cx| {
                if let Poll::Ready(Some(event)) = Pin::new(&mut self.events).poll_next(cx) {
                    return Poll::Ready(Ok(event));
                }
                match Pin::new(&mut pending.response).poll(cx) {
                    Poll::Ready(answer) => Poll::Ready(Err(answer)),
                    Poll::Pending => Poll::Pending,
                }
            });
            match wait_until(&mut next, left).map_err(|_| "conformance request deadline")? {
                Ok(event) => self.event(event, reply)?,
                Err(answer) => return answer.map_err(|error| error.to_string()),
            }
        }
    }

    pub(super) fn input(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        self.account(bytes.len())?;
        self.notify(
            Method::TunnelRead,
            &TunnelRead {
                tunnel: TunnelAddress::parse(TUNNEL).ok_or("invalid product tunnel id")?,
                bytes: bytes.clone(),
            },
        )?;
        self.reads.push(bytes);
        Ok(())
    }

    /// The driver opens the device anew: the byte peer numbers Modbus TCP requests from 1.
    pub(super) fn peer_opened(&mut self) -> Result<(), String> {
        self.peer
            .as_mut()
            .ok_or("independent byte peer absent")?
            .opened();
        Ok(())
    }

    /// The last Modbus TCP transaction number the byte peer accepted since the open.
    pub(super) fn peer_transaction(&self) -> Result<u16, String> {
        Ok(self
            .peer
            .as_ref()
            .ok_or("independent byte peer absent")?
            .transaction())
    }

    /// A model observation after EOF, deliberately outside the actual IO journal.
    pub(super) fn inspect_peer(&mut self, query: &[u8]) -> Result<Option<Vec<u8>>, String> {
        self.peer
            .as_mut()
            .ok_or("independent byte peer absent")?
            .receive(query)
    }

    pub(super) fn until_activity(
        &mut self,
        writes: usize,
        notification: Option<usize>,
    ) -> Result<(), String> {
        let started = Instant::now();
        loop {
            let ready = match notification {
                None => self.writes.len() > writes,
                Some(index) => self.notifications[index..].iter().any(|message| matches!(&message.kind, MessageKind::Notification { method } if method == Method::DeviceEvent.as_str())),
            };
            if ready {
                return Ok(());
            }
            if self.ended {
                return Err("process ended before the observation barrier".into());
            }
            let left = LIMIT.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err("observation barrier deadline".into());
            }
            let mut next = poll_fn(|cx| Pin::new(&mut self.events).poll_next(cx));
            match wait_until(&mut next, left).map_err(|_| "observation barrier deadline")? {
                Some(event) => self.event(event, true)?,
                None => return Err("process event stream ended before the barrier".into()),
            }
        }
    }

    /// Stop at the first observed byte write without inventing a clock delay. The caller
    /// retains the outstanding request and can now cancel it or send EOF.
    pub(super) fn until_write(
        &mut self,
        pending: &mut Pending,
        baseline: usize,
    ) -> Result<(), String> {
        while self.writes.len() == baseline {
            let left = LIMIT.saturating_sub(pending.started.elapsed());
            if left.is_zero() {
                return Err("no write before the request deadline".into());
            }
            let mut next = poll_fn(|cx| {
                if let Poll::Ready(Some(event)) = Pin::new(&mut self.events).poll_next(cx) {
                    return Poll::Ready(Ok(event));
                }
                match Pin::new(&mut pending.response).poll(cx) {
                    Poll::Ready(answer) => Poll::Ready(Err(answer)),
                    Poll::Pending => Poll::Pending,
                }
            });
            match wait_until(&mut next, left).map_err(|_| "no write before the request deadline")? {
                Ok(event) => self.event(event, false)?,
                Err(answer) => {
                    return Err(format!(
                        "request completed before its byte barrier: {answer:?}"
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn eof(&mut self, limit: Duration) -> Result<(Instant, i64), String> {
        let started = Instant::now();
        self.closed = true;
        self.connection.close_stdin();
        while !self.ended {
            let left = limit.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err("EOF exit deadline".into());
            }
            let mut next = poll_fn(|cx| Pin::new(&mut self.events).poll_next(cx));
            match wait_until(&mut next, left).map_err(|_| "EOF exit deadline")? {
                Some(event) => self.event(event, false)?,
                None => self.ended = true,
            }
        }
        match self
            .connection
            .reap_within(limit.saturating_sub(started.elapsed()))
        {
            Reaped::Exited(exit) => {
                if let Some(mut capture) = self.capture.take() {
                    let bytes = wait_until(&mut capture, limit.saturating_sub(started.elapsed()))
                        .map_err(|_| "EOF stderr deadline")?
                        .map_err(|e| e.to_string())?;
                    self.account(bytes.len())?;
                    self.diagnostics = bytes;
                }
                exit.code
                    .map(|code| (started, code))
                    .ok_or_else(|| "EOF process has no exit code".into())
            }
            other => Err(format!("EOF process result: {other:?}")),
        }
    }

    pub(super) fn cleanup(&mut self) -> Result<(), String> {
        let previously_closed = self.closed;
        match self.eof(LIMIT) {
            Ok((_, code)) if previously_closed || code == 0 => Ok(()),
            Ok((_, code)) => Err(format!("cleanup exit code: {code}")),
            Err(original) => {
                let mut end = Box::pin(self.connection.terminate());
                let result = wait_until(&mut end, LIMIT);
                Err(format!(
                    "{original}; bounded conformance cleanup: {result:?}"
                ))
            }
        }
    }
}
