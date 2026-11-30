//! A per-pack supervised stdio connection. Polling uses the caller's event
//! waker so an adapter cannot block equipment safety or an incoming stop.
//!
//! Each fault is a [`Fault`]: the detail the run host gives the engine is the text of before
//! (the record keeps it), and the words for a console say the same in its language, with the
//! transport's and the system's own text as written (package FU3-ENG E3, E4).
use super::{Exchange, Fault, Request, classify};
use crate::words;
use futures::{FutureExt, Stream};
use hbs_engine::command::Invocation;
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Id, LaunchSpec, Message, MessageKind,
    Outcome, PendingResponse, RawValue, Termination, connect_device,
};
use hbs_schema::language::LocalizedText;
use hbs_wire::{
    Known, PROTOCOL, WireError,
    command::{Finished, Run},
    device::{self, Body, ErrorData, ErrorKind, ErrorObject, Initialize, Initialized, PeerInfo},
};
use std::{
    ffi::OsString,
    future::Future,
    path::PathBuf,
    pin::Pin,
    task::{Context, Poll},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackProgram {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub directory: PathBuf,
    pub manifest_sha256: String,
    pub version: String,
}
#[derive(Debug)]
pub enum CompletionError {
    Remote(ErrorKind, String),
    Malformed(String),
    Lost(Fault),
}
impl CompletionError {
    /// The words of the end of an invocation that gave no result: the command's error answer
    /// or the answer this host could not read, as received, or the lost answer's fault.
    pub fn words(&self) -> LocalizedText {
        match self {
            Self::Remote(kind, raw) => hbs_schema::human_text!(
                "the command answered with the error {}: {}",
                "명령이 오류 {}로 답했다: {}",
                kind.as_str(),
                raw
            ),
            Self::Malformed(raw) => hbs_schema::human_text!(
                "unrecognized command answer: {}",
                "알아듣지 못한 명령의 답: {}",
                raw
            ),
            Self::Lost(fault) => fault.words.clone(),
        }
    }
}
#[derive(Debug)]
pub enum ProcessEvent {
    Callback(Request),
    Finished {
        invocation: Invocation,
        result: Result<(Finished, String), CompletionError>,
    },
    Diagnostic(String),
    Detail(Fault),
    Closed(Fault),
}
pub struct PackProcess {
    connection: Connection,
    events: Events,
    exchange: Exchange,
    pending: Option<(Invocation, PendingResponse)>,
    closed: bool,
}

/// An error of `hbs_rpc`: its `Display` as the detail, its words ([`words::rpc_error`]).
fn transport(error: &hbs_rpc::Error) -> Fault {
    Fault::kept(
        error.to_string(),
        LocalizedText::same(words::rpc_error(error)),
    )
}
/// A body the codec refused to encode: its `Debug` as the detail, the codec's words.
fn unencodable(error: &WireError) -> Fault {
    Fault::kept(
        format!("{error:?}"),
        LocalizedText::render(|lang| error.message_in(lang)),
    )
}

impl PackProcess {
    /// Launch only with a previously admitted, pinned executable and pack folder.
    /// This future must be raced with the parent deadline by the host.
    pub async fn open(program: PackProgram) -> Result<Self, Fault> {
        if !program.executable.is_absolute() || !program.directory.is_absolute() {
            return Err(Fault::said(hbs_schema::human_text!(
                "command launch requires absolute paths",
                "명령을 띄우려면 절대 경로가 필요하다"
            )));
        }
        let (mut connection, mut events) = connect_device(
            LaunchSpec {
                executable: program.executable,
                args: program.args,
                cwd: program.directory,
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::OwnedTree,
            },
            DevicePolicy {
                classify,
                reserve: crate::RECEIVE_RESERVE,
            },
        )
        .await
        .map_err(|e| transport(&e))?;
        let body = Initialize {
            protocol: PROTOCOL,
            host: PeerInfo {
                name: "hbs".into(),
                version: program.version,
            },
            manifest_sha256: program.manifest_sha256.clone(),
        }
        .encode()
        .map_err(|e| unencodable(&e))?;
        let mut hello = connection
            .request(device::Method::Initialize.as_str(), Some(&body))
            .map_err(|e| transport(&e))?
            .fuse();
        let reply = loop {
            use futures::StreamExt;
            futures::select_biased! {
                reply=hello=>break reply.map_err(|e|Fault::kept(format!("{e:?}"),LocalizedText::render(|lang|words::request_error_in(&e,lang))))?,
                event=events.next().fuse()=>match event{
                    Some(Event::Message(message))=>{
                        if let MessageKind::Request{id,..}=&message.kind {refusal(&connection,id,ErrorKind::Rejected,"parent_closed")?;}
                    }
                    Some(Event::Ended(reason))=>return Err(Fault::kept(format!("{reason:?}"),LocalizedText::render(|lang|words::end_reason_in(&reason,lang)))),
                    None=>return Err(Fault::said(hbs_schema::human_text!("command handshake stream closed","명령의 악수 중에 사건 흐름이 닫혔다"))),
                    _=>{},
                },
            }
        };
        let raw = reply.field("result").ok_or_else(|| {
            Fault::kept(
                reply.raw().to_owned(),
                hbs_schema::human_text!(
                    "the command's initialize answer has no result: {}",
                    "명령의 initialize 답에 결과가 없다: {}",
                    reply.raw()
                ),
            )
        })?;
        let got = Initialized::decode(raw).map_err(|_| {
            Fault::kept(
                reply.raw().to_owned(),
                hbs_schema::human_text!(
                    "unrecognized initialize answer of the command: {}",
                    "알아듣지 못한 명령의 initialize 답: {}",
                    reply.raw()
                ),
            )
        })?;
        if !got.unknown_fields.is_empty()
            || got.value.protocol != PROTOCOL
            || got.value.manifest_sha256 != program.manifest_sha256
        {
            return Err(Fault::said(hbs_schema::human_text!(
                "command initialization mismatch: {}",
                "명령의 초기화가 맞지 않는다: {}",
                reply.raw()
            )));
        }
        Ok(Self {
            connection,
            events,
            exchange: Exchange::default(),
            pending: None,
            closed: false,
        })
    }
    pub fn start(&mut self, id: Invocation, run: &Run) -> Result<(), Fault> {
        if self.closed || self.pending.is_some() {
            return Err(Fault::said(hbs_schema::human_text!(
                "command pack unavailable or busy",
                "명령 팩을 쓸 수 없거나 바쁘다"
            )));
        }
        let params = run.encode().map_err(|e| unencodable(&e))?;
        let pending = self
            .connection
            .request(hbs_wire::command::Method::Run.as_str(), Some(&params))
            .map_err(|e| transport(&e))?;
        self.exchange.begin(id, &pending.id).map_err(|e| {
            let words = hbs_schema::human_text!(
                "the command's run was refused ({})",
                "명령의 실행을 거부했다({})",
                e.detail
            );
            Fault::kept(e.detail, words)
        })?;
        self.pending = Some((id, pending));
        Ok(())
    }
    pub fn poll(&mut self, cx: &mut Context<'_>) -> Poll<ProcessEvent> {
        if self.closed {
            return Poll::Pending;
        }
        if let Some((id, outer)) = self.pending.as_mut()
            && let Poll::Ready(reply) = Pin::new(outer).poll(cx)
        {
            let invocation = *id;
            self.pending = None;
            self.exchange.end(invocation);
            let result = reply
                .map_err(|e| {
                    CompletionError::Lost(Fault::kept(
                        format!("{e:?}"),
                        LocalizedText::render(|lang| words::request_error_in(&e, lang)),
                    ))
                })
                .and_then(|message| {
                    let raw = message.raw().to_owned();
                    if let Some(body) = message.field("error") {
                        let decoded = ErrorObject::decode(body)
                            .map_err(|_| CompletionError::Malformed(raw.clone()))?;
                        if decoded.unknown_fields.is_empty()
                            && let Known::Known(kind) = decoded.value.data.kind
                            && decoded.value.code == kind.code()
                        {
                            return Err(CompletionError::Remote(kind, raw));
                        }
                        return Err(CompletionError::Malformed(raw));
                    }
                    let body = message
                        .field("result")
                        .ok_or_else(|| CompletionError::Malformed(raw.clone()))?;
                    let done = Finished::decode(body)
                        .map_err(|_| CompletionError::Malformed(raw.clone()))?;
                    if !done.unknown_fields.is_empty() {
                        return Err(CompletionError::Malformed(raw));
                    }
                    Ok((done.value, raw))
                });
            return Poll::Ready(ProcessEvent::Finished { invocation, result });
        }
        match Pin::new(&mut self.events).poll_next(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(None) => self.ended(Fault::said(hbs_schema::human_text!(
                "command event stream closed",
                "명령의 사건 흐름이 닫혔다"
            ))),
            Poll::Ready(Some(Event::Ended(reason))) => self.ended(Fault::kept(
                format!("{reason:?}"),
                LocalizedText::render(|lang| words::end_reason_in(&reason, lang)),
            )),
            Poll::Ready(Some(Event::Message(message))) => Poll::Ready(self.message(message)),
            Poll::Ready(Some(Event::Stderr(bytes))) => Poll::Ready(ProcessEvent::Diagnostic(
                String::from_utf8_lossy(&bytes).into_owned(),
            )),
            Poll::Ready(Some(event)) => Poll::Ready(ProcessEvent::Detail(Fault::kept(
                format!("{event:?}"),
                LocalizedText::render(|lang| words::event_in(&event, lang)),
            ))),
        }
    }
    fn ended(&mut self, fault: Fault) -> Poll<ProcessEvent> {
        self.closed = true;
        if let Some((id, _)) = self.pending.take() {
            self.exchange.end(id);
        }
        Poll::Ready(ProcessEvent::Closed(fault))
    }
    fn message(&mut self, message: Message) -> ProcessEvent {
        let received = || {
            Fault::kept(
                message.raw().to_owned(),
                LocalizedText::same(message.raw().to_owned()),
            )
        };
        let MessageKind::Request { id, .. } = &message.kind else {
            return ProcessEvent::Detail(received());
        };
        match self.exchange.receive(&message) {
            Ok(req) => ProcessEvent::Callback(req),
            Err(why) => {
                let kind = if super::callback(&message).is_some() {
                    ErrorKind::Rejected
                } else {
                    ErrorKind::Unsupported
                };
                match refusal(&self.connection, id, kind, &why.detail) {
                    Ok(()) => ProcessEvent::Detail(received()),
                    Err(fault) => {
                        self.closed = true;
                        ProcessEvent::Closed(fault)
                    }
                }
            }
        }
    }
    pub fn answer(
        &mut self,
        parent: Invocation,
        ticket: u64,
        result: Result<&RawValue, (ErrorKind, &str)>,
    ) -> Result<(), Fault> {
        let id = self.exchange.take_reply(parent, ticket).ok_or_else(|| {
            Fault::said(hbs_schema::human_text!(
                "callback has no active request",
                "콜백에 걸린 요청이 없다"
            ))
        })?;
        match result {
            Ok(body) => {
                self.connection
                    .respond(&id, Outcome::Result(body))
                    .map_err(|e| transport(&e))?;
                Ok(())
            }
            Err((kind, why)) => refusal(&self.connection, &id, kind, why),
        }
    }
    /// Conformance owns no equipment. Await actual process/pipe completion
    /// before treating the last vector as passed or opening another process.
    pub fn finish_test(mut self, limit: std::time::Duration) -> Result<(), Fault> {
        self.close();
        match self.connection.reap_within(limit) {
            hbs_rpc::Reaped::Exited(exit) if exit.code == Some(0) => {}
            other => {
                return Err(Fault::kept(
                    format!("command process did not exit cleanly: {other:?}"),
                    hbs_schema::human_text!(
                        |lang| "command process did not exit cleanly: {}",
                        "명령 프로세스가 깨끗이 끝나지 않았다: {}",
                        words::reaped_in(&other, lang)
                    ),
                ));
            }
        }
        use futures::StreamExt;
        while let Some(Some(event)) = self.events.next().now_or_never() {
            match event {
                Event::Ended(hbs_rpc::EndReason::StdoutClosed) | Event::Stderr(_) => {}
                other => {
                    return Err(Fault::kept(
                        format!("after command completion: {other:?}"),
                        hbs_schema::human_text!(
                            |lang| "after command completion: {}",
                            "명령이 끝난 뒤: {}",
                            words::event_in(&other, lang)
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
    /// Keep the owned tree alive while the writer drains the final reply.
    /// At the limit, dropping the connection terminates an uncooperative pack.
    pub fn reap_closed(self, limit: std::time::Duration) {
        self.connection.reap_within(limit);
    }
    pub fn close(&mut self) {
        if let Some((id, _)) = self.pending.take() {
            self.exchange.end(id);
        }
        self.closed = true;
        self.connection.close_stdin()
    }
}
fn refusal(conn: &Connection, id: &Id, kind: ErrorKind, why: &str) -> Result<(), Fault> {
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some(why.into()),
        },
    };
    let raw = error.encode().map_err(|e| unencodable(&e))?;
    conn.respond(id, Outcome::Error(&raw))
        .map_err(|e| transport(&e))?;
    Ok(())
}
