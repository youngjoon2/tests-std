//! The control owner never waits for a device reply or writes the run record.
use crate::bench::service::{self, Command, Service};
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
            if c::Method::parse(method)
                .is_some_and(|method| method.class() == hbs_wire::device::MessageClass::Urgent) =>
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

/// The answer to a bench run start (FR-FNB-14): without an open bench the refusal is
/// `invalid_request / no_open_bench` and nothing is dispatched; a refusal of the service keeps
/// its own kind (`io` for a closed work channel, `busy` for a request in progress) without that
/// detail.
fn start_refusal(
    connected: bool,
    dispatch: impl FnOnce() -> Result<(), c::ErrorKind>,
) -> Result<(), (c::ErrorKind, Option<String>)> {
    if !connected {
        return Err((
            c::ErrorKind::InvalidRequest,
            Some("no_open_bench".to_owned()),
        ));
    }
    dispatch().map_err(|kind| (kind, None))
}

fn reject(
    server: &Server,
    id: &Id,
    kind: c::ErrorKind,
    detail: Option<String>,
) -> Result<hbs_rpc::Receipt, CliError> {
    refuse(server, id, kind, detail, None)
}

/// An error reply with the host's two-language reason when it has one (FR-FNB-3).
fn refuse(
    server: &Server,
    id: &Id,
    kind: c::ErrorKind,
    detail: Option<String>,
    reason: Option<hbs_schema::language::LocalizedText>,
) -> Result<hbs_rpc::Receipt, CliError> {
    let object = c::ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: c::ErrorData {
            kind: Known::Known(kind),
            detail,
            reason: reason.map(|reason| {
                Box::new(c::ErrorReason {
                    english: reason.english,
                    korean: reason.korean,
                })
            }),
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
    let target = match (&start.target, start.bench_session) {
        (Known::Known(c::Target::Simulated), None) => hbs_engine::RunTarget::Simulated,
        (Known::Known(c::Target::Bench), Some(_)) => hbs_engine::RunTarget::Bench,
        _ => return Err(failure("run target and bench session do not agree")),
    };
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
        target,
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

pub fn error_message_in(lang: hbs_schema::language::Language, error: &CliError) -> String {
    match error {
        CliError::ExpectedChain { detail } => hbs_schema::human_format!(
            lang,
            "hbs: Profile chain: Unavailable ({detail})",
            "hbs: 프로필 사슬: 쓸 수 없음({detail})"
        ),
        CliError::InputDigest { expected, actual } => hbs_schema::human_format!(
            lang,
            "hbs: run input digest mismatch: expected {}, actual {}",
            "hbs: 실행 입력 다이제스트가 다르다: 기대 {}, 실제 {}",
            expected.as_str(),
            actual.as_str()
        ),
        CliError::Control { detail } => hbs_schema::human_format!(
            lang,
            "hbs: Engine control: Unavailable ({detail})",
            "hbs: 엔진 제어: 쓸 수 없음({detail})"
        ),
        _ => crate::text::bench_error_in(lang, error),
    }
}
fn error_message(error: &CliError) -> String {
    error_message_in(crate::presentation::language(), error)
}
/// The control loss an end or a fault of the control channel is (`hbs_cli.md` 22.5, FR-FNB-13):
/// a write that failed is `output_failed`; an input that ended, by its EOF, a read that failed or
/// a last line cut off by its end, is `eof`; a line the engine control cannot take while the
/// input stays open (no JSON, no UTF-8, over its bound, a reply nothing asked for, a message of
/// no protocol) is `protocol_fault`. The diagnostic line names the same fault with its transport
/// text ("Transport message: …").
fn control_loss(event: &Event) -> ControlLoss {
    match event {
        Event::Fault(error) | Event::Ended(hbs_rpc::EndReason::Fault(error)) => match error.kind {
            hbs_rpc::ErrorKind::Write => ControlLoss::OutputFailed,
            hbs_rpc::ErrorKind::Read | hbs_rpc::ErrorKind::UnterminatedLine => ControlLoss::Eof,
            _ => ControlLoss::ProtocolFault,
        },
        Event::Ended(_) => ControlLoss::Eof,
        Event::Message(_) | Event::Stderr(_) | Event::StderrDropped(_) | Event::Dropped(_) => {
            ControlLoss::ProtocolFault
        }
    }
}

fn protocol_message(error: &CliError) -> String {
    if let CliError::Input(hbs_files::InputError::DigestMismatch {
        path,
        expected,
        actual,
    }) = error
    {
        return format!(
            "hbs: {}: 다이제스트가 다르다: 기대 {}, 읽은 바이트 {}",
            path.display(),
            expected.hex(),
            actual.hex()
        );
    }
    error_message_in(hbs_schema::language::Language::Korean, error)
}

struct Active {
    target: c::Target,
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
    bridge: Arc<RunBridge>,
) -> Result<Active, CliError> {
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
            finish_run(&worker, result, &mut diagnostics);
        })
        .map_err(|error| failure(format!("run worker: {error}")))?;
    Ok(Active {
        target: c::Target::Simulated,
        bridge,
        start_id: Some(id),
        started: None,
        credit: true,
    })
}

pub(crate) fn finish_run(
    worker: &Arc<RunBridge>,
    result: Result<hbs_record::ExitCode, CliError>,
    diagnostics: &mut dyn Write,
) {
    if let Some(started) = worker.identity() {
        if let Err(error) = &result {
            let _unreported = writeln!(diagnostics, "{}", error_message(error));
        }
        let (exit_code, complete) =
            match hbs_run_store::fold_run(std::path::Path::new(&started.directory)) {
                Ok(folded) => (
                    hbs_record::exit_code(&folded.result) as u8,
                    folded.result.complete,
                ),
                Err(error) => {
                    let _unreported = writeln!(
                        diagnostics,
                        "{}",
                        crate::text::store(&error, std::path::Path::new(crate::text::RECORD_FILE))
                    );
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
        let message = protocol_message(&error);
        worker.rejected(error, message);
    }
}

enum Ready {
    Control(Option<Event>),
    Run(Update),
    Bench(service::Update),
}

pub(crate) fn engine(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
) -> Result<EngineCode, CliError> {
    let places = hbs_files::app_places(install.sim_host());
    let root = hbs_machine_store::read::product_root(places.folders.as_ref())
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    engine_at(install, pipe, version, err, root)
}

pub(crate) fn engine_at(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
    root: hbs_machine_store::read::StoreRoot,
) -> Result<EngineCode, CliError> {
    // The app's simulation runs read this PC's trust record as `hbs run` does (FR-FNB-4).
    let install = install.clone().with_machine_root(root.clone());
    serve(&install, pipe, version, err, simulated_worker, Some(root))
}
#[cfg(test)]
pub(crate) fn engine_with(
    install: &Install,
    pipe: (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
) -> Result<EngineCode, CliError> {
    serve(install, pipe, version, err, perform, None)
}

fn serve(
    install: &Install,
    (server, mut events): (Server, Events),
    version: &str,
    err: &mut dyn Write,
    perform: RunWorker,
    root: Option<hbs_machine_store::read::StoreRoot>,
) -> Result<EngineCode, CliError> {
    let mut initialized = false;
    let mut bench_control = false;
    let mut bench: Option<Service> = None;
    let mut active: Option<Active> = None;
    let mut last_heartbeat = Instant::now();
    let mut lost: Option<ControlLoss> = None;
    let mut output_failed = false;
    let mut last_receipt = None;
    let mut run_first = false;
    loop {
        if (active.is_some() || bench.as_ref().is_some_and(Service::connected))
            && lost.is_none()
            && last_heartbeat.elapsed() >= HEARTBEAT_LIMIT
        {
            lost = Some(ControlLoss::HeartbeatExpired);
            if let Some(active) = &active {
                active
                    .bridge
                    .signal(Signal::Lost(ControlLoss::HeartbeatExpired));
            }
        }
        if let Some(loss) = lost
            && let Some(service) = &bench
        {
            service.lose(loss);
        }
        if lost.is_some() && active.is_none() && bench.is_none() {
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
            // Give the control pipe a turn between batches of equipment and run events.
            if !run_first
                && lost.is_none()
                && let Poll::Ready(event) = Pin::new(&mut events).poll_next(cx)
            {
                return Poll::Ready(Ready::Control(event));
            }
            if let Some(active) = &active
                && let Poll::Ready(update) = active.bridge.poll_output(active.credit, cx)
            {
                return Poll::Ready(Ready::Run(update));
            }
            if let Some(service) = &bench
                && let Poll::Ready(update) = service.poll(cx)
            {
                return Poll::Ready(Ready::Bench(update));
            }
            if run_first
                && lost.is_none()
                && let Poll::Ready(event) = Pin::new(&mut events).poll_next(cx)
            {
                return Poll::Ready(Ready::Control(event));
            }
            Poll::Pending
        });
        let ready = if (active.is_some() || bench.as_ref().is_some_and(Service::connected))
            && lost.is_none()
        {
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
                            crate::presentation::label(
                                "hbs: Engine control: Unavailable (message is neither a request nor a notification)",
                                "hbs: 엔진 제어: 쓸 수 없음(요청이나 알림이 아닌 메시지)",
                            ),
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
                                    if body.bench_control == Some(true)
                                        && let Some(root) = &root
                                    {
                                        bench = Some(Service::start(
                                            install.clone(),
                                            root.clone(),
                                            version.into(),
                                        )?);
                                    }
                                    bench_control = body.bench_control == Some(true);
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
                                            targets: if bench.is_some() {
                                                vec![
                                                    Known::Known(c::Target::Simulated),
                                                    Known::Known(c::Target::Bench),
                                                ]
                                            } else {
                                                vec![Known::Known(c::Target::Simulated)]
                                            },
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
                        (
                            Some(
                                method @ (c::Method::ManagePack
                                | c::Method::Discover
                                | c::Method::Inspect
                                | c::Method::Connect
                                | c::Method::Arm
                                | c::Method::Keep
                                | c::Method::MakeSafe
                                | c::Method::CloseBench
                                | c::Method::Manual
                                | c::Method::Observe
                                | c::Method::IssuePermit),
                            ),
                            Some(id),
                        ) => match &bench {
                            None => Some(reject(&server, id, c::ErrorKind::Unsupported, None)),
                            Some(_)
                                if matches!(method, c::Method::Connect | c::Method::ManagePack)
                                    && active.is_some() =>
                            {
                                Some(reject(&server, id, c::ErrorKind::Busy, None))
                            }
                            Some(service) => {
                                let command = match method {
                                    c::Method::Manual => {
                                        body(&message).map(|req| Command::Manual(Box::new(req)))
                                    }
                                    c::Method::Observe => body(&message).map(Command::Observe),
                                    c::Method::ManagePack => {
                                        body(&message).map(|v| Command::ManagePack(Box::new(v)))
                                    }
                                    c::Method::Discover => body(&message).map(Command::Discover),
                                    c::Method::Inspect => body(&message).map(Command::Inspect),
                                    c::Method::Connect => body(&message).map(Command::Connect),
                                    c::Method::Arm => body(&message).map(Command::Arm),
                                    c::Method::Keep => body(&message).map(Command::Keep),
                                    c::Method::MakeSafe => body(&message).map(Command::Safe),
                                    c::Method::CloseBench => body(&message).map(Command::Close),
                                    c::Method::IssuePermit => body(&message).map(Command::Permit),
                                    _ => unreachable!(),
                                };
                                match command {
                                    Err(_) => Some(reject(
                                        &server,
                                        id,
                                        c::ErrorKind::InvalidRequest,
                                        Some("invalid_body".into()),
                                    )),
                                    Ok(command) => match service.dispatch(id, command) {
                                        Ok(()) => {
                                            if method == c::Method::Connect {
                                                last_heartbeat = Instant::now();
                                            }
                                            None
                                        }
                                        Err(kind) => Some(reject(&server, id, kind, None)),
                                    },
                                }
                            }
                        },
                        (Some(c::Method::DebugStart | c::Method::DebugControl), Some(id))
                            if !bench_control =>
                        {
                            Some(reject(&server, id, c::ErrorKind::Unsupported, None))
                        }
                        (Some(method @ (c::Method::Start | c::Method::DebugStart)), Some(id)) => {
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
                                let start = if method == c::Method::DebugStart {
                                    body::<c::DebugStart>(&message).map(|d| {
                                        (d.start, Some((d.breakpoints, d.pause_on_failure)))
                                    })
                                } else {
                                    body::<c::Start>(&message).map(|s| (s, None))
                                };
                                match start {
                                    Err(error) => Some(reject(
                                        &server,
                                        id,
                                        c::ErrorKind::InvalidRequest,
                                        Some(protocol_message(&error)),
                                    )),
                                    Ok((start, debug)) => {
                                        let bridge = Arc::new(RunBridge::configured(debug));
                                        let target = start.target.clone();
                                        let session = start.bench_session;
                                        match request(start) {
                                            Ok(request) if let Some(session) = session => {
                                                let service = bench.as_ref();
                                                match start_refusal(
                                                    service.is_some_and(Service::connected),
                                                    || {
                                                        service
                                                            .ok_or(c::ErrorKind::InvalidRequest)?
                                                            .dispatch(
                                                                id,
                                                                Command::Start {
                                                                    session,
                                                                    request,
                                                                    bridge: bridge.clone(),
                                                                },
                                                            )
                                                    },
                                                ) {
                                                    Ok(()) => {
                                                        active = Some(Active {
                                                            target: c::Target::Bench,
                                                            bridge,
                                                            start_id: Some(id.clone()),
                                                            started: None,
                                                            credit: true,
                                                        });
                                                        last_heartbeat = Instant::now();
                                                        None
                                                    }
                                                    Err((kind, detail)) => {
                                                        Some(reject(&server, id, kind, detail))
                                                    }
                                                }
                                            }
                                            Ok(_)
                                                if bench
                                                    .as_ref()
                                                    .is_some_and(Service::connected) =>
                                            {
                                                Some(reject(
                                                    &server,
                                                    id,
                                                    c::ErrorKind::Busy,
                                                    Some("bench_connected".into()),
                                                ))
                                            }
                                            Ok(request) => {
                                                match launch(
                                                    request,
                                                    install.clone(),
                                                    version.to_owned(),
                                                    id.clone(),
                                                    perform,
                                                    bridge,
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
                                                        Some(crate::text::bench_error(&error)),
                                                    )),
                                                }
                                            }
                                            Err(error) => Some(respond(
                                                &server,
                                                id,
                                                &c::StartReply::NotStarted(c::NotStarted {
                                                    target,
                                                    reason: refusal(&error),
                                                    message: protocol_message(&error),
                                                }),
                                            )),
                                        }
                                    }
                                }
                            }
                        }
                        (Some(c::Method::DebugControl), Some(id)) => {
                            let result = body::<c::DebugControl>(&message)
                                .map_err(|_| {
                                    (c::ErrorKind::InvalidRequest, "invalid_body".to_owned())
                                })
                                .and_then(|control| {
                                    active
                                        .as_ref()
                                        .ok_or_else(|| {
                                            (c::ErrorKind::InvalidRequest, "no_debug_run".into())
                                        })?
                                        .bridge
                                        .request_debug(id.clone(), control)
                                });
                            result
                                .err()
                                .map(|(kind, detail)| reject(&server, id, kind, Some(detail)))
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
                                    &crate::console_format!(
                                        "hbs: Engine control: Unavailable ({})",
                                        "hbs: 엔진 제어: 쓸 수 없음({})",
                                        message.raw()
                                    ),
                                );
                            }
                            None
                        }
                        (Some(c::Method::MonitorCredit), None) => {
                            if let Some(service) = &bench {
                                match body::<c::MonitorCredit>(&message) {
                                    Ok(credit) => service.monitor_credit(credit),
                                    Err(error) => crate::text::say(err, &error_message(&error)),
                                }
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
                            if active.is_some() || bench.as_ref().is_some_and(Service::busy) {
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
                                &crate::console_format!(
                                    "hbs: Engine control: Unavailable ({})",
                                    "hbs: 엔진 제어: 쓸 수 없음({})",
                                    message.raw()
                                ),
                            );
                            None
                        }
                    }
                }
            }
            Ready::Control(Some(Event::Ended(reason))) => {
                let loss = control_loss(&Event::Ended(reason));
                output_failed |= loss == ControlLoss::OutputFailed;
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
                let reason = match &event {
                    Event::Fault(e) | Event::Ended(hbs_rpc::EndReason::Fault(e)) => {
                        crate::console_format!(
                            "Transport message: {} · {}",
                            "통신 원문: {} · {}",
                            e.operation,
                            e.detail
                        )
                    }
                    Event::Ended(hbs_rpc::EndReason::InputClosed) => {
                        crate::presentation::label("Input closed", "입력 닫힘").into()
                    }
                    Event::Ended(hbs_rpc::EndReason::StdoutClosed) => {
                        crate::presentation::label("Output closed", "출력 닫힘").into()
                    }
                    Event::Ended(hbs_rpc::EndReason::OwnerDropped) => crate::presentation::label(
                        "The connection owner closed",
                        "연결 소유자가 닫음",
                    )
                    .into(),
                    Event::Stderr(data) => String::from_utf8_lossy(data).into_owned(),
                    Event::StderrDropped(loss) => crate::console_format!(
                        "Discarded stderr bytes: {}",
                        "생략된 표준 오류 바이트: {}",
                        loss.bytes
                    ),
                    Event::Dropped(loss) => crate::console_format!(
                        "Discarded messages / faults: {} / {}",
                        "생략된 메시지 / 오류: {} / {}",
                        loss.messages,
                        loss.faults
                    ),
                    Event::Message(m) => m.raw().to_owned(),
                };
                crate::text::say(
                    err,
                    &crate::console_format!(
                        "hbs: Engine control: Unavailable ({reason})",
                        "hbs: 엔진 제어: 쓸 수 없음({reason})"
                    ),
                );
                let loss = control_loss(&event);
                output_failed |= loss == ControlLoss::OutputFailed;
                lost = Some(loss);
                if let Some(active) = &active {
                    active.bridge.signal(Signal::Lost(loss));
                }
                None
            }
            Ready::Bench(service::Update::Diagnostic(bytes)) => err
                .write_all(&bytes)
                .err()
                .map(|e| Err(failure(e.to_string()))),
            Ready::Bench(service::Update::DiagnosticFailed) => {
                Some(Err(failure("bench diagnostic queue is full")))
            }
            Ready::Bench(service::Update::Reply(id, response)) => Some(match *response {
                service::Response::Manual(result) => respond(&server, &id, &result),
                service::Response::Monitoring(connection) => respond(&server, &id, &connection),
                service::Response::Pack(data) => respond(&server, &id, &data),
                service::Response::Discovery(data) => respond(&server, &id, &data),
                service::Response::Observation(data) => respond(&server, &id, &data),
                service::Response::Error(kind, detail, reason) => {
                    refuse(&server, &id, kind, detail, reason)
                }
            }),
            Ready::Bench(service::Update::Monitor(batch)) => {
                Some(notify(&server, c::Method::MonitorChanged, &*batch))
            }
            Ready::Bench(service::Update::Changed(report)) => {
                Some(notify(&server, c::Method::BenchChanged, &*report))
            }
            Ready::Bench(service::Update::Ended(result)) => {
                if let Some(mut service) = bench.take() {
                    service.join()?;
                }
                if let Err(e) = result {
                    return Err(failure(e));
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
                        target: Known::Known(run.target),
                        reason: refusal(&error),
                        message,
                    }),
                ))
            }
            Ready::Run(Update::Debug(changed)) => {
                Some(notify(&server, c::Method::DebugChanged, &*changed))
            }
            Ready::Run(Update::DebugReply(id, result)) => Some(match result {
                Ok(()) => respond(&server, &id, &c::StopRequested {}),
                Err((kind, detail)) => reject(&server, &id, kind, Some(detail)),
            }),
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

#[cfg(test)]
mod start_refusals {
    use super::*;

    /// FR-FNB-14: a bench start the service refuses keeps the service's kind and no
    /// `no_open_bench` detail; only a start without an open bench says `no_open_bench` and
    /// dispatches nothing. Before the fix every refusal carried `no_open_bench`.
    #[test]
    fn each_refusal_of_a_bench_start_names_its_own_cause() {
        let mut dispatched = false;
        assert_eq!(
            start_refusal(false, || {
                dispatched = true;
                Ok(())
            }),
            Err((
                c::ErrorKind::InvalidRequest,
                Some("no_open_bench".to_owned())
            ))
        );
        assert!(!dispatched);
        for kind in [c::ErrorKind::Busy, c::ErrorKind::Io] {
            assert_eq!(start_refusal(true, || Err(kind)), Err((kind, None)));
        }
        assert_eq!(start_refusal(true, || Ok(())), Ok(()));
    }
}
