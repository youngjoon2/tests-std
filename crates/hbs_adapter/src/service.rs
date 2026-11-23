use crate::{
    AdapterError, AdapterExit, AdapterIdentity, AdapterLimits, Device, DeviceError, DriverOutput,
    SafeScope, SavedPlans, codec,
    dispatch::{Dispatch, Incoming, Loss, Signal, merge_exit},
    safety::{SafetyRun, Trace},
    streams::{Emission, Streams},
    workers::{self, Completion, Control, Job, Operation, Reply},
};
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{EndReason, Event, Id, MessageKind, Outcome, Receipt, Server};
use hbs_wire::{
    Known,
    device::{self, Body, ErrorKind, Method, OpenMode},
};
use std::{
    collections::VecDeque,
    io::Write,
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};

mod ending;
mod requests;

enum ActiveKind {
    Discover,
    Open(OpenMode),
    Invoke(device::Invoke),
    Store,
    Subscribe(String),
    Close(String),
    Safe {
        device: Option<String>,
        run: Arc<SafetyRun>,
        traces: Vec<Trace>,
    },
    CloseAll,
}
struct Active {
    id: Option<Id>,
    kind: ActiveKind,
    deadline: Instant,
    replied: bool,
    cancel_sent: bool,
}
struct PendingSafe {
    id: Id,
    device: String,
    deadline: Instant,
    origin: Instant,
}
#[derive(PartialEq, Eq)]
enum Phase {
    Safety,
    Close,
    Drain,
}
struct Ending {
    deadline: Instant,
    origin: Instant,
    exit: AdapterExit,
    shutdown: Option<Id>,
    phase: Phase,
    excluded: Vec<String>,
    named: Vec<String>,
    causes: Vec<String>,
    report: bool,
    traces: Vec<Trace>,
    safety_done: bool,
}

struct Session {
    server: Arc<Server>,
    dispatch: Arc<Dispatch<Completion>>,
    io: SyncSender<Job>,
    control: workers::ControlSender,
    receipts: SyncSender<Receipt>,
    diagnostics: SyncSender<String>,
    writes: usize,
    diagnostic_writes: usize,
    diagnostic_failed: bool,
    declaration: device::Initialized,
    limits: AdapterLimits,
    initialized: bool,
    plans: SavedPlans,
    modes: Vec<(String, OpenMode)>,
    streams: Streams,
    active: Option<Active>,
    safe: VecDeque<PendingSafe>,
    ending: Option<Ending>,
    dropped_logs: u64,
}

pub(crate) fn serve(
    mut device: impl Device,
    identity: AdapterIdentity,
    limits: AdapterLimits,
) -> Result<AdapterExit, AdapterError> {
    let plans = SavedPlans::with_limits(limits)?;
    // Encode declarations before taking the process's one stdio server.
    let initialized = device::Initialized {
        protocol: hbs_wire::PROTOCOL,
        adapter: identity.peer.clone(),
        manifest_sha256: identity.manifest_digest.clone(),
        eof_deadline_ms: device
            .declares_safety_timing()
            .then_some(limits.eof_deadline_ms),
        latency_bound_ms: device
            .declares_safety_timing()
            .then_some(limits.latency_bound_ms),
    };
    initialized
        .encode()
        .map_err(|error| AdapterError::Protocol {
            detail: format!("adapter identity: {error:?}"),
        })?;
    let dispatch = Dispatch::new();
    let control = workers::control(device.control(), &dispatch)?;
    device.attach(dispatch.output_sender());
    let io = workers::io(device, plans.clone(), &dispatch)?;
    let (server, mut events) =
        hbs_rpc::serve_stdio(crate::policy()).map_err(|error| AdapterError::Io {
            detail: error.to_string(),
        })?;
    let server = Arc::new(server);
    let shared = dispatch.clone();
    let end = server.termination();
    workers::spawn("adapter-eof", &dispatch, move || {
        match crate::watch_eof(end) {
            Ok(reason) => lost(&shared, reason),
            Err(error) => shared.lose(
                AdapterExit::Io,
                format!("EOF watcher: {error:?}"),
                Instant::now(),
            ),
        }
    })?;
    let shared = dispatch.clone();
    let serving = server.clone();
    workers::spawn("adapter-receive", &dispatch, move || {
        while let Some(event) = block_on(events.next()) {
            match event {
                Event::Message(message) => shared.push(message, Instant::now()),
                Event::Fault(error) if serving.end_reason().is_none() => {
                    shared.complete(Completion::Malformed(error.to_string()))
                }
                Event::Fault(error) => {
                    shared.lose(AdapterExit::Protocol, error.to_string(), Instant::now())
                }
                Event::Ended(reason) => {
                    lost(&shared, reason);
                    return;
                }
                Event::Dropped(count) => shared.notice(Completion::Notice(format!(
                    "lossy input dropped: {count:?}"
                ))),
                Event::Stderr(_) | Event::StderrDropped(_) => shared.lose(
                    AdapterExit::Protocol,
                    "unexpected stderr event on served input",
                    Instant::now(),
                ),
            }
        }
        if let Some(reason) = serving.end_reason() {
            lost(&shared, reason);
        } else {
            shared.lose(
                AdapterExit::Protocol,
                "input events ended without a termination reason",
                Instant::now(),
            );
        }
    })?;
    let (receipts, receive) = mpsc::sync_channel::<Receipt>(hbs_rpc::MAX_PENDING_REQUESTS);
    let shared = dispatch.clone();
    workers::spawn("adapter-receipts", &dispatch, move || {
        while let Ok(receipt) = receive.recv() {
            if let Err(error) = block_on(receipt) {
                shared.lose(
                    AdapterExit::Io,
                    format!("stdout receipt: {error}"),
                    Instant::now(),
                );
            }
            shared.complete(Completion::Written);
        }
    })?;
    let capacity = crate::MAX_DEVICES * (crate::MAX_SAFE_ITEMS_PER_DEVICE + 1)
        + 2 * hbs_rpc::EVENT_CAPACITY
        + 16;
    let (diagnostics, receive) = mpsc::sync_channel::<String>(capacity);
    let shared = dispatch.clone();
    workers::spawn("adapter-diagnostics", &dispatch, move || {
        let mut stderr = std::io::stderr().lock();
        while let Ok(line) = receive.recv() {
            let result = writeln!(stderr, "{line}")
                .and_then(|()| stderr.flush())
                .map_err(|error| error.to_string());
            shared.complete(Completion::Diagnostic(result));
        }
    })?;
    let mut session = Session {
        server,
        dispatch,
        io,
        control,
        receipts,
        diagnostics,
        writes: 0,
        diagnostic_writes: 0,
        diagnostic_failed: false,
        declaration: initialized,
        limits,
        initialized: false,
        plans,
        modes: Vec::new(),
        streams: Streams::default(),
        active: None,
        safe: VecDeque::new(),
        ending: None,
        dropped_logs: 0,
    };
    let exit = session.run();
    session.dispatch.stop();
    session.server.close_output();
    Ok(exit)
}

fn lost(dispatch: &Dispatch<Completion>, reason: EndReason) {
    let exit = match reason {
        EndReason::InputClosed => AdapterExit::Done,
        EndReason::Fault(_) => AdapterExit::Io,
        _ => AdapterExit::Protocol,
    };
    dispatch.lose(
        exit,
        format!("connection ended: {reason:?}"),
        Instant::now(),
    );
}

impl Session {
    fn fault(&self, error: DeviceError) {
        self.dispatch
            .lose(AdapterExit::Io, format!("{error:?}"), Instant::now());
    }
    fn diagnostic(&mut self, line: String) {
        if self.diagnostic_failed {
            return;
        }
        match self.diagnostics.try_send(line) {
            Ok(()) => self.diagnostic_writes += 1,
            Err(error) => {
                self.diagnostic_failed = true;
                self.dispatch.lose(
                    AdapterExit::Io,
                    format!("stderr dispatch: {error}"),
                    Instant::now(),
                );
            }
        }
    }
    fn lossy_diagnostic(&mut self, line: String) {
        if self.diagnostic_writes >= hbs_rpc::EVENT_CAPACITY - crate::RECEIVE_RESERVE {
            self.dropped_logs = self.dropped_logs.saturating_add(1);
        } else {
            self.diagnostic(line);
        }
    }
    fn receipt(&mut self, receipt: Result<Receipt, hbs_rpc::Error>) {
        match receipt {
            Ok(receipt) => match self.receipts.try_send(receipt) {
                Ok(()) => self.writes += 1,
                Err(error) => self.dispatch.lose(
                    AdapterExit::Io,
                    format!("receipt queue: {error}"),
                    Instant::now(),
                ),
            },
            Err(error) => self.dispatch.lose(
                AdapterExit::Io,
                format!("stdout enqueue: {error}"),
                Instant::now(),
            ),
        }
    }
    fn reply(&mut self, id: &Id, result: Reply) {
        match result {
            Ok(body) => self.receipt(self.server.respond(id, Outcome::Result(&body))),
            Err(error) => match codec::render(&error).and_then(|error| codec::encode(&error)) {
                Ok(body) => self.receipt(self.server.respond(id, Outcome::Error(&body))),
                Err(error) => self.fault(error),
            },
        }
    }
    fn notify(&mut self, method: Method, body: &impl Body) {
        match codec::encode(body) {
            Ok(body) => self.receipt(self.server.notify(method.as_str(), Some(&body))),
            Err(error) => self.fault(error),
        }
    }
    fn control(&self, work: Control) {
        if let Err(error) = self.control.try_send(work) {
            self.dispatch.lose(
                AdapterExit::Io,
                format!("control queue: {error}"),
                Instant::now(),
            );
        }
    }
    fn start(&mut self, active: Active, operation: Operation) {
        let deadline = active.deadline;
        if let Err(error) = self.io.try_send(Job {
            operation,
            deadline,
        }) {
            self.dispatch.lose(
                AdapterExit::Io,
                format!("IO queue: {error}"),
                Instant::now(),
            );
        } else {
            self.active = Some(active);
        }
    }
    fn deadline(&self, received: Instant, ms: u64) -> Result<Instant, DeviceError> {
        if ms == 0 {
            return Err(codec::error(ErrorKind::OutOfRange, "zero request deadline"));
        }
        received
            .checked_add(Duration::from_millis(ms))
            .ok_or_else(|| codec::error(ErrorKind::OutOfRange, "request deadline overflow"))
    }
    fn mode(&self, id: &str) -> Result<OpenMode, DeviceError> {
        self.modes
            .iter()
            .find(|(device, _)| device == id)
            .map(|(_, mode)| *mode)
            .ok_or_else(|| codec::error(ErrorKind::Rejected, format!("device is not open: {id}")))
    }
    fn normal(&self, id: &str) -> Result<(), DeviceError> {
        if self.mode(id)? == OpenMode::SafeOnly {
            return Err(codec::error(
                ErrorKind::Rejected,
                "device was opened safe_only",
            ));
        }
        Ok(())
    }
    fn run(&mut self) -> AdapterExit {
        loop {
            let now = Instant::now();
            if self
                .ending
                .as_ref()
                .is_some_and(|ending| now >= ending.deadline)
            {
                self.diagnostic(
                    "hbs-adapter: safety deadline; remaining work was not completed".into(),
                );
                return AdapterExit::Deadline;
            }
            self.expire(now);
            self.advance();
            if let Some(ending) = &self.ending
                && ending.phase == Phase::Drain
                && self.active.is_none()
                && self.dispatch.output_drained()
                && self.writes == 0
                && (self.diagnostic_failed || self.diagnostic_writes == 0)
            {
                return ending.exit;
            }
            let allowed = self.active.is_none()
                && self.safe.is_empty()
                && self.ending.is_none()
                && !self.streams.marking();
            let next = self.next_deadline();
            let signal = if let Some(deadline) = next {
                hbs_rpc::wait_until(
                    &mut Box::pin(self.dispatch.next(allowed)),
                    deadline.saturating_duration_since(Instant::now()),
                )
                .ok()
            } else {
                Some(block_on(self.dispatch.next(allowed)))
            };
            match signal {
                Some(Signal::Loss(loss)) => self.loss(loss),
                Some(Signal::Incoming(incoming)) => self.incoming(incoming),
                Some(Signal::Output(output)) => self.output(output),
                Some(Signal::Complete(completion)) => self.complete(completion),
                None => {}
            }
            if self.ending.is_none() {
                self.flush_streams();
            }
        }
    }
    fn output(&mut self, output: DriverOutput) {
        match output {
            DriverOutput::Sample(sample) => {
                if self.ending.is_none()
                    && let Err(error) = self.streams.sample(sample)
                {
                    self.fault(error);
                }
            }
            DriverOutput::Tunnel(bytes) => self.notify(Method::TunnelWrite, &bytes),
            DriverOutput::Log(log) => {
                if self.ending.is_none() {
                    if self.writes >= hbs_rpc::EVENT_CAPACITY - crate::RECEIVE_RESERVE {
                        self.dropped_logs = self.dropped_logs.saturating_add(1);
                    } else {
                        self.notify(Method::Log, &log);
                    }
                }
            }
        }
    }
    fn flush_streams(&mut self) {
        loop {
            match self.streams.next() {
                Ok(Some(Emission::Event(event))) => self.notify(Method::DeviceEvent, &event),
                Ok(Some(Emission::Mark(id, mark))) => self.reply(&id, codec::encode(&mark)),
                Ok(None) => break,
                Err(error) => {
                    self.fault(error);
                    break;
                }
            }
        }
    }
}
