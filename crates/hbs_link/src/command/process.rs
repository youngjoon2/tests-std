//! A per-pack supervised stdio connection. Polling uses the caller's event
//! waker so an adapter cannot block equipment safety or an incoming stop.
use super::{Exchange, Request, classify};
use futures::{FutureExt, Stream};
use hbs_engine::command::Invocation;
use hbs_rpc::{
    Connection, DevicePolicy, Environment, Event, Events, Id, LaunchSpec, Message, MessageKind,
    Outcome, PendingResponse, RawValue, Termination, connect_device,
};
use hbs_wire::{
    Known, PROTOCOL,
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
    Lost(String),
}
#[derive(Debug)]
pub enum ProcessEvent {
    Callback(Request),
    Finished {
        invocation: Invocation,
        result: Result<(Finished, String), CompletionError>,
    },
    Diagnostic(String),
    Detail(String),
    Closed(String),
}
pub struct PackProcess {
    connection: Connection,
    events: Events,
    exchange: Exchange,
    pending: Option<(Invocation, PendingResponse)>,
    closed: bool,
}
impl PackProcess {
    /// Launch only with a previously admitted, pinned executable and pack folder.
    /// This future must be raced with the parent deadline by the host.
    pub async fn open(program: PackProgram) -> Result<Self, String> {
        if !program.executable.is_absolute() || !program.directory.is_absolute() {
            return Err("command launch requires absolute paths".into());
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
        .map_err(|e| e.to_string())?;
        let body = Initialize {
            protocol: PROTOCOL,
            host: PeerInfo {
                name: "hbs".into(),
                version: program.version,
            },
            manifest_sha256: program.manifest_sha256.clone(),
        }
        .encode()
        .map_err(|e| format!("{e:?}"))?;
        let mut hello = connection
            .request(device::Method::Initialize.as_str(), Some(&body))
            .map_err(|e| e.to_string())?
            .fuse();
        let reply = loop {
            use futures::StreamExt;
            futures::select_biased! {
                reply=hello=>break reply.map_err(|e|format!("{e:?}"))?,
                event=events.next().fuse()=>match event{
                    Some(Event::Message(message))=>{
                        if let MessageKind::Request{id,..}=&message.kind {refusal(&connection,id,ErrorKind::Rejected,"command not active")?;}
                    }
                    Some(Event::Ended(reason))=>return Err(format!("{reason:?}")),
                    None=>return Err("command handshake stream closed".into()),
                    _=>{},
                },
            }
        };
        let raw = reply
            .field("result")
            .ok_or_else(|| reply.raw().to_owned())?;
        let got = Initialized::decode(raw).map_err(|_| reply.raw().to_owned())?;
        if !got.unknown_fields.is_empty()
            || got.value.protocol != PROTOCOL
            || got.value.manifest_sha256 != program.manifest_sha256
        {
            return Err(format!("command initialization mismatch: {}", reply.raw()));
        }
        Ok(Self {
            connection,
            events,
            exchange: Exchange::default(),
            pending: None,
            closed: false,
        })
    }
    pub fn start(&mut self, id: Invocation, run: &Run) -> Result<(), String> {
        if self.closed || self.pending.is_some() {
            return Err("command pack unavailable or busy".into());
        }
        let params = run.encode().map_err(|e| format!("{e:?}"))?;
        let pending = self
            .connection
            .request(hbs_wire::command::Method::Run.as_str(), Some(&params))
            .map_err(|e| e.to_string())?;
        self.exchange.begin(id, &pending.id).map_err(|e| e.detail)?;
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
                .map_err(|e| CompletionError::Lost(format!("{e:?}")))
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
            Poll::Ready(None) => self.ended("command event stream closed".into()),
            Poll::Ready(Some(Event::Ended(reason))) => self.ended(format!("{reason:?}")),
            Poll::Ready(Some(Event::Message(message))) => Poll::Ready(self.message(message)),
            Poll::Ready(Some(Event::Stderr(bytes))) => Poll::Ready(ProcessEvent::Diagnostic(
                String::from_utf8_lossy(&bytes).into_owned(),
            )),
            Poll::Ready(Some(event)) => Poll::Ready(ProcessEvent::Detail(format!("{event:?}"))),
        }
    }
    fn ended(&mut self, detail: String) -> Poll<ProcessEvent> {
        self.closed = true;
        if let Some((id, _)) = self.pending.take() {
            self.exchange.end(id);
        }
        Poll::Ready(ProcessEvent::Closed(detail))
    }
    fn message(&mut self, message: Message) -> ProcessEvent {
        let MessageKind::Request { id, .. } = &message.kind else {
            return ProcessEvent::Detail(message.raw().into());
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
                    Ok(()) => ProcessEvent::Detail(message.raw().into()),
                    Err(error) => {
                        self.closed = true;
                        ProcessEvent::Closed(error)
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
    ) -> Result<(), String> {
        let id = self
            .exchange
            .take_reply(parent, ticket)
            .ok_or_else(|| "callback has no active request".to_owned())?;
        match result {
            Ok(body) => {
                self.connection
                    .respond(&id, Outcome::Result(body))
                    .map_err(|e| e.to_string())?;
                Ok(())
            }
            Err((kind, why)) => refusal(&self.connection, &id, kind, why),
        }
    }
    /// Conformance owns no equipment. Await actual process/pipe completion
    /// before treating the last vector as passed or opening another process.
    pub fn finish_test(mut self, limit: std::time::Duration) -> Result<(), String> {
        self.close();
        match self.connection.reap_within(limit) {
            hbs_rpc::Reaped::Exited(exit) if exit.code == Some(0) => {}
            other => return Err(format!("command process did not exit cleanly: {other:?}")),
        }
        use futures::StreamExt;
        while let Some(Some(event)) = self.events.next().now_or_never() {
            match event {
                Event::Ended(hbs_rpc::EndReason::StdoutClosed) | Event::Stderr(_) => {}
                other => return Err(format!("after command completion: {other:?}")),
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
fn refusal(conn: &Connection, id: &Id, kind: ErrorKind, why: &str) -> Result<(), String> {
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().into(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: Some(why.into()),
        },
    };
    let raw = error.encode().map_err(|e| format!("{e:?}"))?;
    conn.respond(id, Outcome::Error(&raw))
        .map_err(|e| e.to_string())?;
    Ok(())
}
