//! The control owner never waits for a device reply or writes the run record.
use crate::run_bridge::{Diagnostics, RunBridge, Signal, Update};
use crate::{
    CliError, EngineCode, ExpectedInput, HostLimits, InputRef, Install, RunExpectations, RunRequest,
};
use futures::{Stream, future::poll_fn};
use hbs_record::ControlLoss;
use hbs_rpc::{Event, Events, Id, Intake, Message, MessageKind, Outcome, Server};
use hbs_schema::{Digest, Name};
use hbs_wire::{
    Known, control as c,
    device::{Body, PeerInfo},
};
use std::{
    io::Write,
    path::PathBuf,
    pin::Pin,
    sync::Arc,
    task::Poll,
    time::{Duration, Instant},
};

const HEARTBEAT_LIMIT: Duration = Duration::from_millis(3000);
const FINAL_WRITE_LIMIT: Duration = Duration::from_secs(5);

pub(crate) fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Request { method, .. }
            if c::Method::parse(method) == Some(c::Method::Stop) =>
        {
            Intake::Urgent
        }
        _ => Intake::Normal,
    }
}

pub(crate) fn failure(detail: impl Into<String>) -> CliError {
    CliError::Control {
        detail: detail.into(),
    }
}

fn body<T: Body>(message: &Message) -> Result<T, CliError> {
    let raw = message
        .field("params")
        .ok_or_else(|| failure(format!("missing params: {}", message.raw())))?;
    let body = T::decode(raw).map_err(|error| failure(format!("{error:?}: {}", message.raw())))?;
    if !body.unknown_fields.is_empty() {
        return Err(failure(format!(
            "unknown members {:?}: {}",
            body.unknown_fields,
            message.raw()
        )));
    }
    Ok(body.value)
}

fn respond<T: Body>(server: &Server, id: &Id, body: &T) -> Result<hbs_rpc::Receipt, CliError> {
    let raw = body
        .encode()
        .map_err(|error| failure(format!("{error:?}")))?;
    server
        .respond(id, Outcome::Result(&raw))
        .map_err(|error| failure(error.to_string()))
}

fn notify<T: Body>(
    server: &Server,
    method: c::Method,
    body: &T,
) -> Result<hbs_rpc::Receipt, CliError> {
    let raw = body
        .encode()
        .map_err(|error| failure(format!("{error:?}")))?;
    server
        .notify(method.as_str(), Some(&raw))
        .map_err(|error| failure(error.to_string()))
}

fn reject(
    server: &Server,
    id: &Id,
    kind: c::ErrorKind,
    detail: Option<String>,
) -> Result<hbs_rpc::Receipt, CliError> {
    let object = c::ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: c::ErrorData {
            kind: Known::Known(kind),
            detail,
        },
    };
    let raw = object
        .encode()
        .map_err(|error| failure(format!("{error:?}")))?;
    server
        .respond(id, Outcome::Error(&raw))
        .map_err(|error| failure(error.to_string()))
}

fn finish_output(server: &Server, mut receipt: hbs_rpc::Receipt) -> Result<(), CliError> {
    server.close_output();
    hbs_rpc::wait_until(&mut receipt, FINAL_WRITE_LIMIT)
        .map_err(|_| failure("control output did not finish before its deadline"))?
        .map_err(|error| failure(error.to_string()))
}

fn request(start: c::Start) -> Result<RunRequest, CliError> {
    if start.target != Known::Known(c::Target::Simulated) {
        return Err(failure("unsupported run target"));
    }
    let file = |input: c::InputFile| -> Result<ExpectedInput, CliError> {
        if input.path.is_empty() {
            return Err(failure("an input path is empty"));
        }
        let digest = Digest::new(&format!("sha256:{}", input.sha256))
            .ok_or_else(|| failure(format!("invalid input digest: {}", input.sha256)))?;
        Ok(ExpectedInput {
            path: PathBuf::from(input.path),
            digest,
        })
    };
    let chain = start
        .profile_chain
        .into_iter()
        .map(file)
        .collect::<Result<Vec<_>, _>>()?;
    let Some(leaf) = chain.first() else {
        return Err(failure("profile chain is empty"));
    };
    let dut = InputRef {
        path: leaf.path.clone(),
        expected: Some(leaf.digest.clone()),
    };
    let tests = start
        .tests
        .into_iter()
        .map(|input| {
            file(input).map(|file| InputRef {
                path: file.path,
                expected: Some(file.digest),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if tests.is_empty() || start.output_parent.is_empty() {
        return Err(failure("tests or output parent is empty"));
    }
    let tags = start
        .selection
        .tags
        .iter()
        .map(|tag| Name::new(tag).ok_or_else(|| failure(format!("invalid tag: {tag}"))))
        .collect::<Result<_, _>>()?;
    let digest = Digest::new(&format!("sha256:{}", start.input_sha256))
        .ok_or_else(|| failure(format!("invalid run input digest: {}", start.input_sha256)))?;
    Ok(RunRequest {
        tests,
        dut,
        target: hbs_engine::RunTarget::Simulated,
        out: PathBuf::from(start.output_parent),
        selection: hbs_plan::Selection {
            tests: start.selection.tests,
            tags,
        },
        images: Vec::new(),
        require: None,
        expected: Some(RunExpectations {
            profile_chain: chain,
            input_digest: digest,
        }),
    })
}

fn refusal(error: &CliError) -> c::RefusalData {
    match error {
        CliError::Input(hbs_files::InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => c::RefusalData::DigestMismatch {
            path: Some(path.to_string_lossy().into_owned()),
            expected: expected.hex().to_owned(),
            actual: actual.hex().to_owned(),
        },
        CliError::InputDigest { expected, actual } => c::RefusalData::DigestMismatch {
            path: None,
            expected: expected.hex().to_owned(),
            actual: actual.hex().to_owned(),
        },
        CliError::Control { detail } => c::RefusalData::Usage {
            detail: detail.clone(),
        },
        CliError::Input(hbs_files::InputError::Read { path, detail }) => c::RefusalData::Load {
            path: Some(path.to_string_lossy().into_owned()),
            detail: detail.clone(),
        },
        _ => c::RefusalData::Load {
            path: None,
            detail: format!("{error:?}"),
        },
    }
}

fn error_message(error: &CliError) -> String {
    match error {
        CliError::Input(hbs_files::InputError::DigestMismatch {
            path,
            expected,
            actual,
        }) => format!(
            "hbs: {}: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            path.display(),
            expected.hex(),
            actual.hex()
        ),
        CliError::Input(error) => crate::text::input(error),
        CliError::ExpectedChain { detail } => format!("hbs: 프로필 사슬: 쓸 수 없음({detail})"),
        CliError::InputDigest { expected, actual } => format!(
            "hbs: 실행 입력 다이제스트가 다르다: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        ),
        CliError::Control { detail } => format!("hbs: 엔진 제어: 쓸 수 없음({detail})"),
        _ => format!("hbs: 실행 입력: 쓸 수 없음({error:?})"),
    }
}

struct Active {
    bridge: Arc<RunBridge>,
    start_id: Option<Id>,
    started: Option<c::Started>,
    credit: bool,
}

type RunWorker = fn(
    &RunRequest,
    &Install,
    &str,
    &mut Diagnostics,
    Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError>;
fn simulated_worker(
    request: &RunRequest,
    install: &Install,
    version: &str,
    diagnostics: &mut Diagnostics,
    bridge: Arc<RunBridge>,
) -> Result<hbs_record::ExitCode, CliError> {
    crate::run::run_observed(
        request,
        install,
        &HostLimits::PRODUCT,
        version,
        &mut std::io::sink(),
        diagnostics,
        Some(bridge),
    )
}
fn launch(
    request: RunRequest,
    install: Install,
    version: String,
    id: Id,
    perform: RunWorker,
) -> Result<Active, CliError> {
    let bridge = Arc::new(RunBridge::default());
    let worker = bridge.clone();
    std::thread::Builder::new()
        .name("hbs-run".to_owned())
        .spawn(move || {
            let mut diagnostics = Diagnostics(worker.clone());
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut guard = crate::console::ConsoleGuard::install(worker.clone())?;
                let result = perform(
                    &request,
                    &install,
                    &version,
                    &mut diagnostics,
                    worker.clone(),
                );
                worker.complete();
                guard.close()?;
                result
            }))
            .unwrap_or_else(|_| Err(failure("run worker panicked")));
            if let Some(started) = worker.identity() {
                if let Err(error @ CliError::Control { .. }) = &result {
                    let _unreported = writeln!(diagnostics, "{}", error_message(error));
                }
                let (exit_code, complete) =
                    match hbs_run_store::fold_run(std::path::Path::new(&started.directory)) {
                        Ok(folded) => (
                            hbs_record::exit_code(&folded.result) as u8,
                            folded.result.complete && folded.trailing.is_none(),
                        ),
                        Err(error) => {
                            let _unreported =
                                writeln!(diagnostics, "hbs: 기록: 쓸 수 없음({error:?})");
                            (hbs_record::ExitCode::Unconfirmed as u8, false)
                        }
                    };
                worker.finished(c::Finished {
                    target: started.target,
                    run: started.run,
                    directory: started.directory,
                    exit_code,
                    complete,
                });
            } else {
                let error = match result {
                    Err(error) => error,
                    Ok(_) => failure("run returned without creating a folder"),
                };
                let message = error_message(&error);
                worker.rejected(error, message);
            }
        })
        .map_err(|error| failure(format!("run worker: {error}")))?;
    Ok(Active {
        bridge,
        start_id: Some(id),
        started: None,
        credit: true,
    })
}

enum Ready {
    Control(Option<Event>),
    Run(Update),
}

pub(crate) fn engine(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
) -> Result<EngineCode, CliError> {
    engine_with(install, pipe, version, err, simulated_worker)
}

pub(crate) fn engine_with(
    install: &Install,
    (server, mut events): (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
) -> Result<EngineCode, CliError> {
    let mut initialized = false;
    let mut active: Option<Active> = None;
    let mut last_heartbeat = Instant::now();
    let mut lost: Option<ControlLoss> = None;
    let mut output_failed = false;
    let mut last_receipt = None;
    let mut run_first = false;
    loop {
        if active.is_some() && lost.is_none() && last_heartbeat.elapsed() >= HEARTBEAT_LIMIT {
            lost = Some(ControlLoss::HeartbeatExpired);
            if let Some(active) = &active {
                active
                    .bridge
                    .signal(Signal::Lost(ControlLoss::HeartbeatExpired));
            }
        }
        if lost.is_some() && active.is_none() {
            if let Some(receipt) = last_receipt {
                let _closed = finish_output(&server, receipt);
            }
            return Ok(if output_failed {
                EngineCode::Errored
            } else {
                EngineCode::Closed
            });
        }
        let mut next = poll_fn(|cx| {
            if run_first
                && let Some(active) = &active
                && let Poll::Ready(update) = active.bridge.poll_output(active.credit, cx)
            {
                return Poll::Ready(Ready::Run(update));
            }
            if lost.is_none()
                && let Poll::Ready(event) = Pin::new(&mut events).poll_next(cx)
            {
                return Poll::Ready(Ready::Control(event));
            }
            if let Some(active) = &active
                && let Poll::Ready(update) = active.bridge.poll_output(active.credit, cx)
            {
                return Poll::Ready(Ready::Run(update));
            }
            Poll::Pending
        });
        let ready = if active.is_some() && lost.is_none() {
            match hbs_rpc::wait_until(
                &mut next,
                HEARTBEAT_LIMIT.saturating_sub(last_heartbeat.elapsed()),
            ) {
                Ok(ready) => ready,
                Err(_) => {
                    lost = Some(ControlLoss::HeartbeatExpired);
                    if let Some(active) = &active {
                        active
                            .bridge
                            .signal(Signal::Lost(ControlLoss::HeartbeatExpired));
                    }
                    continue;
                }
            }
        } else {
            futures::executor::block_on(next)
        };
        run_first = matches!(ready, Ready::Control(_));
        let sent = match ready {
            Ready::Control(Some(Event::Message(message))) => {
                let (id, method) = match &message.kind {
                    MessageKind::Request { id, method } => (Some(id), c::Method::parse(method)),
                    MessageKind::Notification { method } => (None, c::Method::parse(method)),
                    _ => {
                        crate::text::say(
                            err,
                            "hbs: 엔진 제어: 쓸 수 없음(요청이나 알림이 아닌 메시지)",
                        );
                        continue;
                    }
                };
                if !initialized && method != Some(c::Method::Initialize) {
                    id.map(|id| {
                        reject(
                            &server,
                            id,
                            c::ErrorKind::InvalidRequest,
                            Some("initialize required".to_owned()),
                        )
                    })
                } else {
                    match (method, id) {
                        (Some(c::Method::Initialize), Some(id)) => {
                            match body::<c::Initialize>(&message) {
                                Ok(body)
                                    if !initialized && body.protocol == c::CONTROL_PROTOCOL =>
                                {
                                    initialized = true;
                                    last_heartbeat = Instant::now();
                                    Some(respond(
                                        &server,
                                        id,
                                        &c::Initialized {
                                            protocol: c::CONTROL_PROTOCOL,
                                            engine: PeerInfo {
                                                name: "hbs".to_owned(),
                                                version: version.to_owned(),
                                            },
                                            targets: vec![Known::Known(c::Target::Simulated)],
                                        },
                                    ))
                                }
                                Ok(body)
                                    if !initialized && body.protocol != c::CONTROL_PROTOCOL =>
                                {
                                    let receipt =
                                        reject(&server, id, c::ErrorKind::ProtocolMismatch, None)?;
                                    finish_output(&server, receipt)?;
                                    return Ok(EngineCode::Errored);
                                }
                                other => Some(reject(
                                    &server,
                                    id,
                                    c::ErrorKind::InvalidRequest,
                                    Some(format!("{other:?}")),
                                )),
                            }
                        }
                        (Some(c::Method::Start), Some(id)) => {
                            if let Some(active) = &active {
                                Some(match &active.started {
                                    Some(started) => respond(
                                        &server,
                                        id,
                                        &c::StartReply::NotStarted(c::NotStarted {
                                            target: started.target.clone(),
                                            reason: c::RefusalData::Busy {
                                                run: started.run.clone(),
                                            },
                                            message: "hbs: 실행 중인 테스트가 있다".to_owned(),
                                        }),
                                    ),
                                    None => reject(
                                        &server,
                                        id,
                                        c::ErrorKind::Busy,
                                        Some("start is pending".to_owned()),
                                    ),
                                })
                            } else {
                                match body::<c::Start>(&message) {
                                    Err(error) => Some(reject(
                                        &server,
                                        id,
                                        c::ErrorKind::InvalidRequest,
                                        Some(error_message(&error)),
                                    )),
                                    Ok(start) => {
                                        let target = start.target.clone();
                                        match request(start) {
                                            Ok(request) => {
                                                match launch(
                                                    request,
                                                    install.clone(),
                                                    version.to_owned(),
                                                    id.clone(),
                                                    perform,
                                                ) {
                                                    Ok(run) => {
                                                        active = Some(run);
                                                        last_heartbeat = Instant::now();
                                                        None
                                                    }
                                                    Err(error) => Some(reject(
                                                        &server,
                                                        id,
                                                        c::ErrorKind::Io,
                                                        Some(format!("{error:?}")),
                                                    )),
                                                }
                                            }
                                            Err(error) => Some(respond(
                                                &server,
                                                id,
                                                &c::StartReply::NotStarted(c::NotStarted {
                                                    target,
                                                    reason: refusal(&error),
                                                    message: error_message(&error),
                                                }),
                                            )),
                                        }
                                    }
                                }
                            }
                        }
                        (Some(c::Method::Stop), Some(id)) => match body::<c::Stop>(&message) {
                            Ok(stop)
                                if active
                                    .as_ref()
                                    .and_then(|run| run.started.as_ref())
                                    .is_some_and(|run| run.run == stop.run) =>
                            {
                                if let Some(active) = &active {
                                    active.bridge.signal(Signal::Stop);
                                }
                                Some(respond(&server, id, &c::StopRequested {}))
                            }
                            other => Some(reject(
                                &server,
                                id,
                                c::ErrorKind::InvalidRequest,
                                Some(format!("{other:?}")),
                            )),
                        },
                        (Some(c::Method::Heartbeat), None) => {
                            if body::<c::Heartbeat>(&message).is_ok() {
                                last_heartbeat = Instant::now();
                            } else {
                                crate::text::say(
                                    err,
                                    &format!("hbs: 엔진 제어: 쓸 수 없음({})", message.raw()),
                                );
                            }
                            None
                        }
                        (Some(c::Method::Credit), None) => {
                            match body::<c::Credit>(&message) {
                                Ok(credit) => {
                                    if let Some(active) = &mut active
                                        && active
                                            .started
                                            .as_ref()
                                            .is_some_and(|run| run.run == credit.run)
                                    {
                                        active.credit = true;
                                    }
                                }
                                Err(error) => crate::text::say(err, &error_message(&error)),
                            }
                            None
                        }
                        (Some(c::Method::Shutdown), Some(id)) => {
                            if active.is_some() {
                                Some(reject(&server, id, c::ErrorKind::Busy, None))
                            } else if let Err(error) = body::<c::Shutdown>(&message) {
                                Some(reject(
                                    &server,
                                    id,
                                    c::ErrorKind::InvalidRequest,
                                    Some(format!("{error:?}")),
                                ))
                            } else {
                                finish_output(
                                    &server,
                                    respond(&server, id, &c::ShutdownAccepted {})?,
                                )?;
                                return Ok(EngineCode::Closed);
                            }
                        }
                        (_, Some(id)) => Some(reject(
                            &server,
                            id,
                            c::ErrorKind::Unsupported,
                            Some(message.raw().to_owned()),
                        )),
                        (_, None) => {
                            crate::text::say(
                                err,
                                &format!("hbs: 엔진 제어: 쓸 수 없음({})", message.raw()),
                            );
                            None
                        }
                    }
                }
            }
            Ready::Control(Some(Event::Ended(reason))) => {
                let loss = if matches!(reason, hbs_rpc::EndReason::Fault(ref error) if error.kind == hbs_rpc::ErrorKind::Write)
                {
                    output_failed = true;
                    ControlLoss::OutputFailed
                } else {
                    ControlLoss::Eof
                };
                lost = Some(loss);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(loss));
                }
                None
            }
            Ready::Control(None) => {
                lost = Some(ControlLoss::Eof);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(ControlLoss::Eof));
                }
                None
            }
            Ready::Control(Some(event)) => {
                crate::text::say(err, &format!("hbs: 엔진 제어: 쓸 수 없음({event:?})"));
                let loss = if matches!(event, Event::Fault(ref error) if error.kind == hbs_rpc::ErrorKind::Write)
                {
                    output_failed = true;
                    ControlLoss::OutputFailed
                } else {
                    ControlLoss::Eof
                };
                lost = Some(loss);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(loss));
                }
                None
            }
            Ready::Run(Update::Started(started)) => {
                let run = active
                    .as_mut()
                    .ok_or_else(|| failure("started without active run"))?;
                run.started = Some(started.clone());
                let id = run
                    .start_id
                    .take()
                    .ok_or_else(|| failure("duplicate started"))?;
                Some(respond(&server, &id, &c::StartReply::Started(started)))
            }
            Ready::Run(Update::Rejected { error, message }) => {
                let run = active
                    .take()
                    .ok_or_else(|| failure("rejection without active run"))?;
                let id = run
                    .start_id
                    .ok_or_else(|| failure("rejection after started"))?;
                Some(respond(
                    &server,
                    &id,
                    &c::StartReply::NotStarted(c::NotStarted {
                        target: Known::Known(c::Target::Simulated),
                        reason: refusal(&error),
                        message,
                    }),
                ))
            }
            Ready::Run(Update::Progress(frames)) => {
                let active = active
                    .as_mut()
                    .ok_or_else(|| failure("progress without active run"))?;
                active.credit = false;
                let started = active
                    .started
                    .as_ref()
                    .ok_or_else(|| failure("progress before started"))?;
                Some(notify(
                    &server,
                    c::Method::Progress,
                    &c::Progress {
                        target: started.target.clone(),
                        run: started.run.clone(),
                        frames,
                    },
                ))
            }
            Ready::Run(Update::Finished(finished)) => {
                active = None;
                Some(notify(&server, c::Method::Finished, &finished))
            }
            Ready::Run(Update::Diagnostic(bytes)) => match err.write_all(&bytes) {
                Ok(()) => None,
                Err(error) => Some(Err(failure(format!("engine diagnostic output: {error}")))),
            },
            Ready::Run(Update::DiagnosticFailed) => {
                Some(Err(failure("engine diagnostic queue is full")))
            }
        };
        if let Some(sent) = sent {
            match sent {
                Ok(receipt) => last_receipt = Some(receipt),
                Err(error) => {
                    crate::text::say(err, &error_message(&error));
                    lost = Some(ControlLoss::OutputFailed);
                    output_failed = true;
                    if let Some(active) = &active {
                        active
                            .bridge
                            .signal(Signal::Lost(ControlLoss::OutputFailed));
                    }
                }
            }
        }
    }
}
