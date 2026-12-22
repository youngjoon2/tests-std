//! A per-pack supervised stdio connection. Polling uses the caller's event
//! waker so an adapter cannot block equipment safety or an incoming stop.
//!
//! Each fault is a [`Fault`]: the detail the run host gives the engine is the text of before
//! (the record keeps it), and the words for a console say the same in its language, with the
//! transport's and the system's own text as written (package FU3-ENG E3, E4).
use super::{Exchange, Fault, Request, classify};
use futures::{FutureExt, Stream};
use hbs_engine::command::Invocation;
use hbs_rpc::{
    Connection, DevicePolicy, EndReason, Environment, Event, Events, Id, LaunchSpec, Message,
    MessageKind, Outcome, PendingResponse, RawValue, Reaped, RequestError, Termination,
    connect_device,
};
use hbs_schema::language::LocalizedText;
use hbs_wire::{
    Known, PROTOCOL,
    command::{Finished, Run},
    program::{Ended, Outline, Outlined, Run as TestRun},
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
    /// The syntax of a test file (ADR 0076).
    Outlined {
        invocation: Invocation,
        result: Result<Outlined, CompletionError>,
    },
    /// The end of a test's code.
    Ended {
        invocation: Invocation,
        result: Result<Ended, CompletionError>,
    },
    Diagnostic(String),
    Detail(Fault),
    Closed(Fault),
}
pub struct PackProcess {
    connection: Connection,
    events: Events,
    exchange: Exchange,
    pending: Option<(Invocation, Asked, PendingResponse)>,
    closed: bool,
}

/// What the host's outstanding request is.
#[derive(Clone, Copy)]
enum Asked {
    Command,
    Outline,
    Test,
}

/// A result this host understands whole.
fn whole<T: Body>(body: &RawValue) -> Option<T> {
    let got = T::decode(body).ok()?;
    got.unknown_fields.is_empty().then_some(got.value)
}

/// The result of the host's request, or the error the process answered with.
fn result<T>(
    reply: Result<Message, RequestError>,
    read: impl FnOnce(&RawValue) -> Option<T>,
) -> Result<(T, String), CompletionError> {
    let message = reply.map_err(|error| CompletionError::Lost(unanswered(&error)))?;
    let raw = message.raw().to_owned();
    if let Some(body) = message.field("error") {
        return Err(match whole::<ErrorObject>(body) {
            Some(ErrorObject {
                code,
                data:
                    ErrorData {
                        kind: Known::Known(kind),
                        ..
                    },
                ..
            }) if code == kind.code() => CompletionError::Remote(kind, raw),
            _ => CompletionError::Malformed(raw),
        });
    }
    match message.field("result").and_then(read) {
        Some(value) => Ok((value, raw)),
        None => Err(CompletionError::Malformed(raw)),
    }
}

// Each fault of the connection, made in one place so that its detail (the bytes the record keeps,
// those of before FU3-ENG) and its words are held by a test (`tests` below, FU3-ENG F6).

/// An error of `hbs_rpc`: its `Display` as the detail, `hbs_rpc`'s words of it.
fn transport(error: &hbs_rpc::Error) -> Fault {
    Fault::kept(error.to_string(), LocalizedText::same(error.said()))
}

/// A request whose answer was lost with its connection: its `Debug` as the detail.
fn unanswered(error: &RequestError) -> Fault {
    Fault::kept(
        format!("{error:?}"),
        LocalizedText::render(|lang| error.said(lang.labels())),
    )
}
/// The end of the connection's events: its `Debug` as the detail.
fn ended_by(reason: &EndReason) -> Fault {
    Fault::kept(
        format!("{reason:?}"),
        LocalizedText::render(|lang| reason.said(lang.labels())),
    )
}
/// An event the connection does not take: its `Debug` as the detail.
fn unexpected(event: &Event) -> Fault {
    Fault::kept(
        format!("{event:?}"),
        LocalizedText::render(|lang| event.said(lang.labels())),
    )
}
/// A message as received (its raw line), the detail and the words.
fn received(raw: &str) -> Fault {
    Fault::kept(raw.to_owned(), LocalizedText::same(raw.to_owned()))
}
/// The command's `initialize` answer without a result: the answer as received.
fn no_result(raw: &str) -> Fault {
    Fault::kept(
        raw.to_owned(),
        hbs_schema::human_text!(
            "the command's initialize answer has no result: {}",
            "명령의 initialize 답에 결과가 없다: {}",
            raw
        ),
    )
}
/// The command's `initialize` result this host cannot read: the answer as received.
fn unrecognized_initialize(raw: &str) -> Fault {
    Fault::kept(
        raw.to_owned(),
        hbs_schema::human_text!(
            "unrecognized initialize answer of the command: {}",
            "알아듣지 못한 명령의 initialize 답: {}",
            raw
        ),
    )
}
/// The connection's refusal of a run: its spelling as the detail.
fn refused_run(spelling: String) -> Fault {
    let words = hbs_schema::human_text!(
        "the command's run was refused ({})",
        "명령의 실행을 거부했다({})",
        spelling
    );
    Fault::kept(spelling, words)
}
/// A command process that did not exit cleanly after its test: the wait's `Debug`.
fn unclean_exit(reaped: &Reaped) -> Fault {
    Fault::kept(
        format!("command process did not exit cleanly: {reaped:?}"),
        hbs_schema::human_text!(
            |lang| "command process did not exit cleanly: {}",
            "명령 프로세스가 깨끗이 끝나지 않았다: {}",
            reaped.said(lang.labels())
        ),
    )
}
/// A launch with a relative path.
fn relative_launch() -> Fault {
    Fault::said(hbs_schema::human_text!(
        "command launch requires absolute paths",
        "명령을 띄우려면 절대 경로가 필요하다"
    ))
}
/// The events ended before the `initialize` answer.
fn handshake_closed() -> Fault {
    Fault::said(hbs_schema::human_text!(
        "command handshake stream closed",
        "명령의 악수 중에 사건 흐름이 닫혔다"
    ))
}
/// An `initialize` result that does not match what this host sent: the answer as received.
fn mismatch(raw: &str) -> Fault {
    Fault::said(hbs_schema::human_text!(
        "command initialization mismatch: {}",
        "명령의 초기화가 맞지 않는다: {}",
        raw
    ))
}
/// A run asked of a closed or busy connection.
fn busy() -> Fault {
    Fault::said(hbs_schema::human_text!(
        "command pack unavailable or busy",
        "명령 팩을 쓸 수 없거나 바쁘다"
    ))
}
/// The events ended without an end reason.
fn events_closed() -> Fault {
    Fault::said(hbs_schema::human_text!(
        "command event stream closed",
        "명령의 사건 흐름이 닫혔다"
    ))
}
/// An answer to a callback that has no request waiting.
fn no_callback() -> Fault {
    Fault::said(hbs_schema::human_text!(
        "callback has no active request",
        "콜백에 걸린 요청이 없다"
    ))
}
/// An event after the command's completion: its `Debug`.
fn after_completion(event: &Event) -> Fault {
    Fault::kept(
        format!("after command completion: {event:?}"),
        hbs_schema::human_text!(
            |lang| "after command completion: {}",
            "명령이 끝난 뒤: {}",
            event.said(lang.labels())
        ),
    )
}

/// The result of a command with no member this host does not understand. It gives a command no
/// folder for artifacts (bundle E), so a result that reports some is not understood.
fn finished(body: &RawValue) -> Option<Finished> {
    let done = Finished::decode(body).ok()?;
    (done.unknown_fields.is_empty() && done.value.artifacts.is_none()).then_some(done.value)
}

impl PackProcess {
    /// Launch only with a previously admitted, pinned executable and pack folder.
    /// This future must be raced with the parent deadline by the host.
    pub async fn open(program: PackProgram) -> Result<Self, Fault> {
        if !program.executable.is_absolute() || !program.directory.is_absolute() {
            return Err(relative_launch());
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
        .map_err(|e| Fault::unencodable(&e))?;
        let mut hello = connection
            .request(device::Method::Initialize.as_str(), Some(&body))
            .map_err(|e| transport(&e))?
            .fuse();
        let reply = loop {
            use futures::StreamExt;
            futures::select_biased! {
                reply=hello=>break reply.map_err(|e|unanswered(&e))?,
                event=events.next().fuse()=>match event{
                    Some(Event::Message(message))=>{
                        if let MessageKind::Request{id,..}=&message.kind {refusal(&connection,id,ErrorKind::Rejected,"parent_closed")?;}
                    }
                    Some(Event::Ended(reason))=>return Err(ended_by(&reason)),
                    None=>return Err(handshake_closed()),
                    _=>{},
                },
            }
        };
        let raw = reply
            .field("result")
            .ok_or_else(|| no_result(reply.raw()))?;
        let got = Initialized::decode(raw).map_err(|_| unrecognized_initialize(reply.raw()))?;
        if !got.unknown_fields.is_empty()
            || got.value.protocol != PROTOCOL
            || got.value.manifest_sha256 != program.manifest_sha256
        {
            return Err(mismatch(reply.raw()));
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
            return Err(busy());
        }
        let pending = self.request(hbs_wire::command::Method::Run.as_str(), run)?;
        self.exchange
            .begin(id, &pending.id)
            .map_err(|e| refused_run(e.detail))?;
        self.pending = Some((id, Asked::Command, pending));
        Ok(())
    }
    /// Reads the syntax of a test file, which runs nothing of it.
    pub fn outline(&mut self, id: Invocation, outline: &Outline) -> Result<(), Fault> {
        if self.closed || self.pending.is_some() {
            return Err(busy());
        }
        let method = hbs_wire::program::Method::Outline.as_str();
        let pending = self.request(method, outline)?;
        self.pending = Some((id, Asked::Outline, pending));
        Ok(())
    }
    /// Runs one test, whose lines come as [`super::CallbackBody::Ask`].
    pub fn start_test(&mut self, id: Invocation, run: &TestRun) -> Result<(), Fault> {
        if self.closed || self.pending.is_some() {
            return Err(busy());
        }
        let pending = self.request(hbs_wire::program::Method::Run.as_str(), run)?;
        self.exchange
            .begin_test(id, &pending.id)
            .map_err(|e| refused_run(e.detail))?;
        self.pending = Some((id, Asked::Test, pending));
        Ok(())
    }
    fn request(&mut self, method: &str, body: &impl Body) -> Result<PendingResponse, Fault> {
        let params = body.encode().map_err(|e| Fault::unencodable(&e))?;
        self.connection
            .request(method, Some(&params))
            .map_err(|e| transport(&e))
    }
    pub fn poll(&mut self, cx: &mut Context<'_>) -> Poll<ProcessEvent> {
        if self.closed {
            return Poll::Pending;
        }
        if let Some((id, asked, outer)) = self.pending.as_mut()
            && let Poll::Ready(reply) = Pin::new(outer).poll(cx)
        {
            let (invocation, asked) = (*id, *asked);
            self.pending = None;
            self.exchange.end(invocation);
            return Poll::Ready(match asked {
                Asked::Command => ProcessEvent::Finished {
                    invocation,
                    result: result(reply, finished),
                },
                Asked::Outline => ProcessEvent::Outlined {
                    invocation,
                    result: result(reply, whole).map(|(outlined, _)| outlined),
                },
                Asked::Test => ProcessEvent::Ended {
                    invocation,
                    result: result(reply, whole).map(|(ended, _)| ended),
                },
            });
        }
        match Pin::new(&mut self.events).poll_next(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(None) => self.ended(events_closed()),
            Poll::Ready(Some(Event::Ended(reason))) => self.ended(ended_by(&reason)),
            Poll::Ready(Some(Event::Message(message))) => Poll::Ready(self.message(message)),
            Poll::Ready(Some(Event::Stderr(bytes))) => Poll::Ready(ProcessEvent::Diagnostic(
                String::from_utf8_lossy(&bytes).into_owned(),
            )),
            Poll::Ready(Some(event)) => Poll::Ready(ProcessEvent::Detail(unexpected(&event))),
        }
    }
    fn ended(&mut self, fault: Fault) -> Poll<ProcessEvent> {
        self.closed = true;
        if let Some((id, ..)) = self.pending.take() {
            self.exchange.end(id);
        }
        Poll::Ready(ProcessEvent::Closed(fault))
    }
    fn message(&mut self, message: Message) -> ProcessEvent {
        let MessageKind::Request { id, .. } = &message.kind else {
            return ProcessEvent::Detail(received(message.raw()));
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
                    Ok(()) => ProcessEvent::Detail(received(message.raw())),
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
        let id = self
            .exchange
            .take_reply(parent, ticket)
            .ok_or_else(no_callback)?;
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
            Reaped::Exited(exit) if exit.code == Some(0) => {}
            other => return Err(unclean_exit(&other)),
        }
        use futures::StreamExt;
        while let Some(Some(event)) = self.events.next().now_or_never() {
            match event {
                Event::Ended(EndReason::StdoutClosed) | Event::Stderr(_) => {}
                other => return Err(after_completion(&other)),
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
        if let Some((id, ..)) = self.pending.take() {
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
    let raw = error.encode().map_err(|e| Fault::unencodable(&e))?;
    conn.respond(id, Outcome::Error(&raw))
        .map_err(|e| transport(&e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Each fault of the connection (FU3-ENG F6): its detail is the record's bytes of base, the
    //! text each site gave before the words came (written here by hand from base's expression),
    //! and its words are those of `hbs_rpc` or the codec, in each language, with no `Debug` form.
    //! The slips: a detail that follows the words (the record would change with the console), a
    //! detail that drops the `Debug` form base wrote, words that show one, the languages swapped.
    use super::*;
    use hbs_rpc::{DropCount, ErrorKind as RpcKind, Exit};
    use hbs_schema::language::Language::{English, Korean};

    fn words(fault: &Fault) -> (String, String) {
        (
            fault.words.text(English).to_owned(),
            fault.words.text(Korean).to_owned(),
        )
    }

    /// Package P3-N3W: a command's result that reports artifacts is not understood, since the
    /// host gave the command no folder; the results without them are. The hand lines are bundle
    /// E's and bundle D's. Catches the report dropped and the command taken as done.
    #[test]
    fn a_result_that_reports_artifacts_is_not_understood() {
        let read = |line: &str| {
            let body = RawValue::from_string(line.to_owned()).unwrap();
            let decoded = Finished::decode(&body).unwrap().value;
            (decoded.artifacts.is_some(), finished(&body).is_some())
        };
        let line = include_str!("../../../../fixtures/s15/bundle_e/variants.lines")
            .lines()
            .nth(20)
            .unwrap();
        assert_eq!(read(line), (true, false), "{line}");
        let line = include_str!("../../../../fixtures/s11/calc/variants.lines")
            .lines()
            .nth(1)
            .unwrap();
        assert_eq!(read(line), (false, true), "{line}");
    }

    #[test]
    fn each_fault_keeps_the_detail_of_base_and_says_it_in_words() {
        let error = hbs_rpc::Error {
            kind: RpcKind::Write,
            operation: "stdin".into(),
            detail: "EXAMPLE system text".into(),
            path: None,
            excerpt: Vec::new(),
        };
        // base: `e.to_string()`.
        let fault = transport(&error);
        assert_eq!(fault.detail, "stdin: Write: EXAMPLE system text");
        assert_eq!(
            words(&fault),
            (
                "stdin · EXAMPLE system text".into(),
                "stdin · EXAMPLE system text".into()
            )
        );
        // base: `format!("{e:?}")`. The words are the codec's, written here by hand (BB3
        // FN-F16: before, the expected words were the codec's function again, which no slip of
        // those words could fail).
        let fault = Fault::unencodable(&hbs_wire::WireError::Missing { field: "frames" });
        assert_eq!(fault.detail, "Missing { field: \"frames\" }");
        assert_eq!(
            words(&fault),
            (
                "Missing member: frames".into(),
                "멤버가 없다: frames".into()
            )
        );
        // base: `format!("{e:?}")` of the request's error.
        let fault = unanswered(&RequestError::NoResponse(EndReason::StdoutClosed));
        assert_eq!(fault.detail, "NoResponse(StdoutClosed)");
        assert_eq!(
            words(&fault),
            (
                "No response: Standard output closed".into(),
                "응답 없음: 표준 출력이 닫힘".into()
            )
        );
        // base: `format!("{reason:?}")`.
        let fault = ended_by(&EndReason::InputClosed);
        assert_eq!(fault.detail, "InputClosed");
        assert_eq!(
            words(&fault),
            ("Standard input closed".into(), "표준 입력이 닫힘".into())
        );
        // base: `format!("{event:?}")`.
        let dropped = Event::Dropped(DropCount {
            messages: 2,
            faults: 1,
            overflowed: false,
        });
        let fault = unexpected(&dropped);
        assert_eq!(
            fault.detail,
            "Dropped(DropCount { messages: 2, faults: 1, overflowed: false })"
        );
        assert_eq!(
            words(&fault),
            (
                "Discarded messages / faults: 2 / 1".into(),
                "버린 메시지 / 형식 위반: 2 / 1".into()
            )
        );
        // base: `message.raw().into()`, and `reply.raw().to_owned()` twice.
        for (fault, english, korean) in [
            (received("EXAMPLE line"), "EXAMPLE line", "EXAMPLE line"),
            (
                no_result("EXAMPLE line"),
                "the command's initialize answer has no result: EXAMPLE line",
                "명령의 initialize 답에 결과가 없다: EXAMPLE line",
            ),
            (
                unrecognized_initialize("EXAMPLE line"),
                "unrecognized initialize answer of the command: EXAMPLE line",
                "알아듣지 못한 명령의 initialize 답: EXAMPLE line",
            ),
        ] {
            assert_eq!(fault.detail, "EXAMPLE line");
            assert_eq!(words(&fault), (english.into(), korean.into()));
        }
        // base: `e.detail`.
        let fault = refused_run("EXAMPLE_spelling".into());
        assert_eq!(fault.detail, "EXAMPLE_spelling");
        assert_eq!(
            words(&fault),
            (
                "the command's run was refused (EXAMPLE_spelling)".into(),
                "명령의 실행을 거부했다(EXAMPLE_spelling)".into()
            )
        );
        // base: `format!("command process did not exit cleanly: {other:?}")`.
        let fault = unclean_exit(&Reaped::Exited(Exit { code: Some(3) }));
        assert_eq!(
            fault.detail,
            "command process did not exit cleanly: Exited(Exit { code: Some(3) })"
        );
        assert_eq!(
            words(&fault),
            (
                "command process did not exit cleanly: Exit code 3".into(),
                "명령 프로세스가 깨끗이 끝나지 않았다: 종료 코드 3".into()
            )
        );
        // base: `format!("after command completion: {other:?}")`.
        let fault = after_completion(&Event::Ended(EndReason::OwnerDropped));
        assert_eq!(
            fault.detail,
            "after command completion: Ended(OwnerDropped)"
        );
        assert_eq!(
            words(&fault),
            (
                "after command completion: Connection owner closed".into(),
                "명령이 끝난 뒤: 연결 소유자가 닫힘".into()
            )
        );
        // base: the literal (and `format!` with the answer) of each site; the Korean words by
        // hand.
        for (fault, detail, korean) in [
            (
                relative_launch(),
                "command launch requires absolute paths",
                "명령을 띄우려면 절대 경로가 필요하다",
            ),
            (
                handshake_closed(),
                "command handshake stream closed",
                "명령의 악수 중에 사건 흐름이 닫혔다",
            ),
            (
                mismatch("EXAMPLE line"),
                "command initialization mismatch: EXAMPLE line",
                "명령의 초기화가 맞지 않는다: EXAMPLE line",
            ),
            (
                busy(),
                "command pack unavailable or busy",
                "명령 팩을 쓸 수 없거나 바쁘다",
            ),
            (
                events_closed(),
                "command event stream closed",
                "명령의 사건 흐름이 닫혔다",
            ),
            (
                no_callback(),
                "callback has no active request",
                "콜백에 걸린 요청이 없다",
            ),
        ] {
            assert_eq!(fault.detail, detail);
            assert_eq!(words(&fault), (detail.into(), korean.into()));
        }
    }
}
