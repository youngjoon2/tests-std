//! Lossless, deadline-bounded process exchanges for the isolated conformance session.
//! A fault of the transport is said by `hbs_rpc`'s own words of it (`Error::said` and the others),
//! never its `Debug` form.
use super::{TunnelCall, peer::Peer, peer_rsp::VirtualTarget};
use crate::conformance::Said;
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

/// The independent peer behind the conformance tunnel: a byte descriptor's `[sim]` table or the
/// RSP virtual target (`conformance.md`). The twin has none.
pub(super) enum BytePeer {
    Descriptor(Box<Peer>),
    Rsp(VirtualTarget),
}

impl BytePeer {
    fn receive(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        match self {
            Self::Descriptor(peer) => peer.receive(bytes),
            Self::Rsp(target) => target.receive(bytes).map_err(|refused| refused.text),
        }
    }

    fn kept(&mut self) {
        if let Self::Rsp(target) = self {
            target.kept();
        }
    }
}

pub(super) struct Child {
    connection: Connection,
    events: Events,
    peer: Option<BytePeer>,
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

/// The transport's words of its error, the operation's and the system's: one text in both
/// languages (`hbs_rpc::Error::said`).
fn transport(error: &hbs_rpc::Error) -> Said {
    Said::raw(error.said())
}

/// A request that ended without its answer.
fn no_response(error: &hbs_rpc::RequestError) -> Said {
    Said::render(|lang| error.said(lang.labels()))
}

fn request_deadline() -> Said {
    human!(
        "conformance request deadline",
        "적합성 요청의 기한이 지났다"
    )
}

fn barrier_deadline() -> Said {
    human!("observation barrier deadline", "관찰 장벽의 기한이 지났다")
}

fn no_write() -> Said {
    human!(
        "no write before the request deadline",
        "요청의 기한 전에 쓰기가 없었다"
    )
}

fn eof_deadline() -> Said {
    human!("EOF exit deadline", "EOF 뒤 종료의 기한이 지났다")
}

fn no_byte_peer() -> Said {
    human!("independent byte peer absent", "독립 바이트 상대가 없다")
}

impl Child {
    pub(super) fn launch(spec: LaunchSpec, peer: Option<BytePeer>) -> Result<Self, Said> {
        if spec.termination != Termination::SafeOnEof {
            return Err(human!(
                "conformance requires SafeOnEof",
                "적합성은 SafeOnEof로만 띄운다"
            ));
        }
        let mut launch = Box::pin(connect_device_capturing_stderr(
            spec,
            DevicePolicy {
                classify,
                reserve: 0,
            },
        ));
        let (connection, events, capture) = wait_until(&mut launch, LIMIT)
            .map_err(|_| human!("process launch deadline", "프로세스를 띄우는 기한이 지났다"))?
            .map_err(|error| transport(&error))?;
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

    fn begin<B: Body>(&mut self, method: Method, body: &B) -> Result<Pending, Said> {
        let raw = body.encode().map_err(|error| {
            human!(
                |lang| "request encoding: {}",
                "요청을 부호화하지 못했다: {}",
                error.message_in(lang)
            )
        })?;
        let response = self
            .connection
            .request_in(crate::session::lane(method), method.as_str(), Some(&raw))
            .map_err(|error| transport(&error))?;
        Ok(Pending {
            response,
            started: Instant::now(),
        })
    }

    pub(super) fn request<B: Body>(&mut self, method: Method, body: &B) -> Result<Pending, Said> {
        if method == Method::DeviceInvoke {
            return Err(human!(
                "invoke requires private tunnel authority",
                "invoke에는 비공개 터널 권한이 필요하다"
            ));
        }
        self.begin(method, body)
    }

    pub(super) fn invoke(&mut self, call: TunnelCall) -> Result<Pending, Said> {
        self.begin(Method::DeviceInvoke, &call.invoke)
    }

    pub(super) fn notify<B: Body>(&self, method: Method, body: &B) -> Result<(), Said> {
        if method == Method::DeviceInvoke {
            return Err(human!(
                "invoke is not a notification",
                "invoke는 알림이 아니다"
            ));
        }
        let raw = body.encode().map_err(|error| {
            human!(
                |lang| "notification encoding: {}",
                "알림을 부호화하지 못했다: {}",
                error.message_in(lang)
            )
        })?;
        // The product link's lane of the method (FR-FNB-20): `device.cancel` and credit are on
        // the flow lane, so conformance checks the order the product writes.
        let lane = crate::session::lane(method);
        let mut receipt = self
            .connection
            .notify_in(lane, method.as_str(), Some(&raw))
            .map_err(|error| transport(&error))?;
        wait_until(&mut receipt, LIMIT)
            .map_err(|_| human!("notification write deadline", "알림을 쓰는 기한이 지났다"))?
            .map_err(|error| transport(&error))
    }

    fn account(&mut self, count: usize) -> Result<(), Said> {
        self.journal_bytes = self.journal_bytes.checked_add(count).ok_or_else(|| {
            human!(
                "conformance journal overflow",
                "적합성 일지의 크기가 넘쳤다"
            )
        })?;
        if self.journal_bytes > JOURNAL_BYTES
            || self.writes.len() + self.reads.len() + self.notifications.len() + self.held.len()
                >= JOURNAL_FRAMES
        {
            return Err(human!(
                "conformance journal bound",
                "적합성 일지의 상한을 넘었다"
            ));
        }
        Ok(())
    }

    fn event(&mut self, event: Event, reply: bool) -> Result<(), Said> {
        match event {
            Event::Message(message) => {
                self.account(message.raw().len())?;
                if matches!(&message.kind, MessageKind::Notification { method } if method == Method::TunnelWrite.as_str())
                {
                    let raw = message.field("params").ok_or_else(|| {
                        human!(
                            "tunnel notification lacks params",
                            "터널 알림에 params가 없다"
                        )
                    })?;
                    let decoded = TunnelWrite::decode(raw).map_err(|error| {
                        human!(
                            |lang| "tunnel write: {}",
                            "터널 쓰기를 읽지 못했다: {}",
                            error.message_in(lang)
                        )
                    })?;
                    if !decoded.unknown_fields.is_empty() || decoded.value.tunnel.as_str() != TUNNEL
                    {
                        return Err(human!(
                            "unexpected tunnel or tunnel extension",
                            "예상하지 않은 터널이거나 터널에 모르는 멤버가 있다"
                        ));
                    }
                    let bytes = decoded.value.bytes;
                    self.writes.push(Frame {
                        at: Instant::now(),
                        bytes: bytes.clone(),
                    });
                    let peer = self.peer.as_mut().ok_or_else(|| {
                        human!(
                            "twin emitted byte tunnel traffic",
                            "쌍둥이가 바이트 터널에 썼다"
                        )
                    })?;
                    if let Some(answer) = peer.receive(&bytes)? {
                        if reply && !self.closed {
                            self.input(answer)?;
                        } else {
                            peer.kept();
                            self.account(answer.len())?;
                            self.held.push(answer);
                        }
                    }
                } else if matches!(&message.kind, MessageKind::Notification { method } if method == Method::DeviceEvent.as_str() || method == Method::Log.as_str())
                {
                    self.notifications.push(message);
                } else {
                    return Err(human!(
                        "unexpected process message: {}",
                        "예상하지 않은 프로세스 메시지: {}",
                        message.raw()
                    ));
                }
            }
            Event::Stderr(_) | Event::StderrDropped(_) => {
                return Err(human!(
                    "unexpected streamed stderr during separate conformance capture",
                    "적합성이 stderr를 따로 모으는 동안 흘러온 stderr를 받았다"
                ));
            }
            Event::Ended(hbs_rpc::EndReason::StdoutClosed) => self.ended = true,
            Event::Ended(reason) => {
                self.ended = true;
                return Err(human!(
                    |lang| "conformance process stream ended: {}",
                    "적합성 프로세스의 흐름이 끝났다: {}",
                    reason.said(lang.labels())
                ));
            }
            Event::Fault(error) => return Err(transport(&error)),
            Event::Dropped(count) => {
                return Err(human!(
                    |lang| "conformance protocol observation dropped: {}",
                    "적합성 프로토콜 관찰을 버렸다: {}",
                    count.said(lang.labels())
                ));
            }
        }
        Ok(())
    }

    pub(super) fn wait(&mut self, pending: &mut Pending, reply: bool) -> Result<Message, Said> {
        loop {
            let left = LIMIT.saturating_sub(pending.started.elapsed());
            if left.is_zero() {
                return Err(request_deadline());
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
            match wait_until(&mut next, left).map_err(|_| request_deadline())? {
                Ok(event) => self.event(event, reply)?,
                Err(answer) => {
                    return answer.map_err(|error| no_response(&error));
                }
            }
        }
    }

    pub(super) fn input(&mut self, bytes: Vec<u8>) -> Result<(), Said> {
        self.account(bytes.len())?;
        self.notify(
            Method::TunnelRead,
            &TunnelRead {
                tunnel: TunnelAddress::parse(TUNNEL).ok_or_else(|| {
                    human!("invalid product tunnel id", "제품 터널 id가 올바르지 않다")
                })?,
                bytes: bytes.clone(),
            },
        )?;
        self.reads.push(bytes);
        Ok(())
    }

    /// The driver opens the device anew: the byte peer numbers Modbus TCP requests from 1, the
    /// RSP virtual target takes a new connection.
    pub(super) fn peer_opened(&mut self) -> Result<(), Said> {
        match self.peer.as_mut().ok_or_else(no_byte_peer)? {
            BytePeer::Descriptor(peer) => peer.opened(),
            BytePeer::Rsp(target) => target.opened(),
        }
        Ok(())
    }

    /// The last Modbus TCP transaction number the byte peer accepted since the open; 0 for the
    /// RSP virtual target, which numbers nothing.
    pub(super) fn peer_transaction(&self) -> Result<u16, Said> {
        Ok(match self.peer.as_ref().ok_or_else(no_byte_peer)? {
            BytePeer::Descriptor(peer) => peer.transaction(),
            BytePeer::Rsp(_) => 0,
        })
    }

    /// A model observation after EOF, deliberately outside the actual IO journal.
    pub(super) fn inspect_peer(&mut self, query: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        match self.peer.as_mut().ok_or_else(no_byte_peer)? {
            BytePeer::Descriptor(peer) => peer.receive(query),
            BytePeer::Rsp(_) => Err(no_byte_peer()),
        }
    }

    /// The RSP virtual target behind the tunnel, for its model observations (outside the IO
    /// journal), its notes and its error case.
    pub(super) fn rsp(&mut self) -> Result<&mut VirtualTarget, Said> {
        match self.peer.as_mut() {
            Some(BytePeer::Rsp(target)) => Ok(target),
            _ => Err(human!(
                "the RSP virtual target is absent",
                "RSP 가상 타깃이 없다"
            )),
        }
    }

    pub(super) fn until_activity(
        &mut self,
        writes: usize,
        notification: Option<usize>,
    ) -> Result<(), Said> {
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
                return Err(human!(
                    "process ended before the observation barrier",
                    "관찰 장벽 전에 프로세스가 끝났다"
                ));
            }
            let left = LIMIT.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(barrier_deadline());
            }
            let mut next = poll_fn(|cx| Pin::new(&mut self.events).poll_next(cx));
            match wait_until(&mut next, left).map_err(|_| barrier_deadline())? {
                Some(event) => self.event(event, true)?,
                None => {
                    return Err(human!(
                        "process event stream ended before the barrier",
                        "장벽 전에 프로세스의 사건 흐름이 끝났다"
                    ));
                }
            }
        }
    }

    /// Stop at the first observed byte write without inventing a clock delay. The caller
    /// retains the outstanding request and can now cancel it or send EOF.
    pub(super) fn until_write(
        &mut self,
        pending: &mut Pending,
        baseline: usize,
    ) -> Result<(), Said> {
        while self.writes.len() == baseline {
            let left = LIMIT.saturating_sub(pending.started.elapsed());
            if left.is_zero() {
                return Err(no_write());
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
            match wait_until(&mut next, left).map_err(|_| no_write())? {
                Ok(event) => self.event(event, false)?,
                Err(answer) => {
                    let answer = match answer {
                        Ok(message) => Said::raw(message.raw().to_owned()),
                        Err(error) => no_response(&error),
                    };
                    return Err(human!(
                        |lang| "request completed before its byte barrier: {}",
                        "요청이 바이트 장벽 전에 끝났다: {}",
                        answer.text(lang)
                    ));
                }
            }
        }
        Ok(())
    }

    /// Wait for the answer of `pending` or for a byte write after the first `baseline` writes,
    /// whichever the driver gives first: `Some` is the answer, `None` a new write (the request
    /// stays outstanding). Every answer of the byte peer is held, as in [`Child::until_write`].
    pub(super) fn until_answer_or_write(
        &mut self,
        pending: &mut Pending,
        baseline: usize,
    ) -> Result<Option<Message>, Said> {
        while self.writes.len() == baseline {
            let left = LIMIT.saturating_sub(pending.started.elapsed());
            if left.is_zero() {
                return Err(request_deadline());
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
            match wait_until(&mut next, left).map_err(|_| request_deadline())? {
                Ok(event) => self.event(event, false)?,
                Err(answer) => {
                    return answer.map(Some).map_err(|error| no_response(&error));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn eof(&mut self, limit: Duration) -> Result<(Instant, i64), Said> {
        let started = Instant::now();
        self.closed = true;
        self.connection.close_stdin();
        while !self.ended {
            let left = limit.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(eof_deadline());
            }
            let mut next = poll_fn(|cx| Pin::new(&mut self.events).poll_next(cx));
            match wait_until(&mut next, left).map_err(|_| eof_deadline())? {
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
                        .map_err(|_| {
                            human!("EOF stderr deadline", "EOF 뒤 stderr를 받는 기한이 지났다")
                        })?
                        .map_err(|e| transport(&e))?;
                    self.account(bytes.len())?;
                    self.diagnostics = bytes;
                }
                exit.code.map(|code| (started, code)).ok_or_else(|| {
                    human!(
                        "EOF process has no exit code",
                        "EOF 뒤 프로세스에 종료 코드가 없다"
                    )
                })
            }
            other => Err(human!(
                |lang| "EOF process result: {}",
                "EOF 뒤 프로세스의 결과: {}",
                other.said(lang.labels())
            )),
        }
    }

    pub(super) fn cleanup(&mut self) -> Result<(), Said> {
        let previously_closed = self.closed;
        match self.eof(LIMIT) {
            Ok((_, code)) if previously_closed || code == 0 => Ok(()),
            Ok((_, code)) => Err(human!(
                "cleanup exit code: {code}",
                "정리 뒤 종료 코드: {code}"
            )),
            Err(original) => {
                let mut end = Box::pin(self.connection.terminate());
                let result = match wait_until(&mut end, LIMIT) {
                    Ok(Ok(exit)) => {
                        let exit = Reaped::Exited(exit);
                        Said::render(|lang| exit.said(lang.labels()))
                    }
                    Ok(Err(error)) => transport(&error),
                    Err(_) => human!("No end within the limit", "한도 안에 끝나지 않았다"),
                };
                Err(human!(
                    |lang| "{}; bounded conformance cleanup: {}",
                    "{}; 한도 있는 적합성 정리: {}",
                    original.text(lang),
                    result.text(lang)
                ))
            }
        }
    }
}
