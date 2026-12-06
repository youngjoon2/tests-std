//! Bounded session mailbox. Losing the control channel has a dedicated slot and cannot be
//! displaced by a pending ordinary or urgent request.
use crate::{CliError, Install, run_bridge::RunBridge};
use futures::task::AtomicWaker;
use hbs_machine_store::read::StoreRoot;
use hbs_record::ControlLoss;
use hbs_rpc::Id;
use hbs_wire::control as c;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard},
    task::{Context, Poll},
    thread::JoinHandle,
};

pub(crate) enum Command {
    ManagePack(Box<c::PackAction>),
    Manual(Box<c::ManualRequest>),
    Observe(c::BenchConnection),
    Discover(c::DiscoveryQuery),
    Inspect(c::BenchFiles),
    Connect(c::BenchFiles),
    Arm(c::BenchApproval),
    Keep(c::BenchConnection),
    Safe(c::BenchConnection),
    Close(c::BenchConnection),
    /// `hbs safe --bench` of a bench file without a connection (FX-SAFE, `hbs_wire.md` 29.1).
    /// It names no session: an open bench refuses it (`busy / bench_connected`).
    Recover(c::BenchRecovery),
    Permit(c::BenchPermitRequest),
    Start {
        session: u64,
        request: crate::RunRequest,
        bridge: Arc<RunBridge>,
    },
}
impl Command {
    fn urgent(&self) -> bool {
        matches!(self, Self::Safe(_) | Self::Close(_) | Self::Recover(_))
    }
    pub(super) fn session(&self) -> Option<u64> {
        match self {
            Self::Arm(a) => Some(a.session),
            Self::Manual(m) => Some(m.session),
            Self::Observe(a) | Self::Keep(a) | Self::Safe(a) | Self::Close(a) => Some(a.session),
            Self::Permit(a) => Some(a.approval.session),
            Self::Start { session, .. } => Some(*session),
            _ => None,
        }
    }
}
pub(crate) enum Response {
    Pack(Box<c::PackReport>),
    Manual(c::ManualResult),
    Monitoring(c::BenchConnection),
    Discovery(c::DiscoveryResult),
    Observation(c::BenchObservation),
    Recovery(c::RecoveryReport),
    /// A refusal: the kind, the detail of 29 (original data or a contract spelling) and the
    /// host's two-language reason when those do not say why ([`control_reason`]).
    Error(
        c::ErrorKind,
        Option<String>,
        Option<hbs_schema::language::LocalizedText>,
    ),
}
impl Response {
    /// The refusal of `error`: [`control_error`] and [`control_reason`].
    pub(crate) fn refusal(error: &CliError) -> Self {
        let (kind, detail) = control_error(error);
        Self::Error(kind, detail, control_reason(error))
    }
}
/// The host's words of a refusal whose kind and detail do not say why (FR-FNB-3): a pack
/// request's refusal, a store host's refusal without a spelling of its own, and every error the
/// table of [`control_error`] gives as `bench_request_refused`. A refusal that is a contract
/// spelling has none: the spelling is the reason.
pub(crate) fn control_reason(error: &CliError) -> Option<hbs_schema::language::LocalizedText> {
    // A refused local layer (ADR 0057): the engine has no console line for its findings, so the
    // reason names them after the line that counts them.
    if let CliError::BenchLayer(fault) = error
        && let crate::BenchLayerFault::Problems { found, .. } = fault.as_ref()
    {
        return Some(hbs_schema::language::LocalizedText::render(|lang| {
            format!(
                "{} · {}",
                crate::text::bench_layer_in(lang, fault),
                found.text(lang)
            )
        }));
    }
    match error {
        CliError::IncompleteBench(cause) => control_reason(cause),
        CliError::BenchRequest(..)
        | CliError::MachineHost {
            control: Some(_), ..
        } => None,
        CliError::Pack { .. } | CliError::MachineHost { control: None, .. } => {
            Some(super::localized(error))
        }
        _ if control_error(error).1.as_deref() == Some("bench_request_refused") => {
            Some(super::localized(error))
        }
        _ => None,
    }
}
/// Only original input/OS/driver data and contract spellings cross this boundary.
pub(super) fn control_error(error: &CliError) -> (c::ErrorKind, Option<String>) {
    use c::ErrorKind as K;
    use hbs_machine_store::read::StoreError as Machine;
    use hbs_run_store::StoreError as Record;
    // A local layer that could not be read is refused as the file read it is (ADR 0057,
    // `hbs_wire.md` "P2-C"): the system's words as the detail, or a limit's reason.
    if let CliError::BenchLayer(fault) = error
        && let crate::BenchLayerFault::Unreadable { error, .. } = fault.as_ref()
    {
        return control_error(&CliError::Input(error.clone()));
    }
    let (kind, raw) = match error {
        CliError::BenchRequest(kind, raw) => return (*kind, raw.clone()),
        CliError::MachineHost {
            control: Some((kind, raw)),
            ..
        } => (*kind, raw.clone()),
        // An exceeded input limit is no original data (package FU-LIM: a value, no longer words
        // in a read's `detail`): the host's refusal, its reason in both languages
        // ([`control_reason`]), as a profile chain's refusal.
        CliError::Input(hbs_files::InputError::Limit { .. }) => {
            (K::InvalidRequest, "bench_request_refused".into())
        }
        CliError::Input(hbs_files::InputError::Read { detail, .. })
        | CliError::Store(
            Record::Create { detail, .. }
            | Record::Write { detail, .. }
            | Record::Read { detail, .. },
        )
        | CliError::AbsolutePath { detail, .. }
        | CliError::OutPath { detail, .. }
        | CliError::Output { detail, .. } => (K::Io, detail.clone()),
        CliError::Input(hbs_files::InputError::DigestMismatch { .. })
        | CliError::InputDigest { .. } => (K::InvalidRequest, "digest_mismatch".into()),
        CliError::Machine(e) => match e.as_ref() {
            Machine::Io { detail, .. } => (K::Io, detail.clone()),
            Machine::WriteBusy { .. } => (K::Busy, "store_busy".into()),
            Machine::Format { .. } | Machine::Malformed { .. } => {
                (K::InvalidRequest, "store_format".into())
            }
            Machine::VersionUnknown { found, .. } => (K::Unsupported, found.clone()),
            _ => (K::Io, "machine_store_failed".into()),
        },
        CliError::Store(_) => (K::Io, "record_failed".into()),
        CliError::IncompleteBench(cause) => return control_error(cause),
        CliError::Engine(_) => (K::InvalidRequest, "engine_refused".into()),
        CliError::Toml {
            error: hbs_files::TomlError::Syntax { detail, .. },
            ..
        } => (K::InvalidRequest, detail.clone()),
        CliError::Text { .. } | CliError::Toml { .. } => (K::InvalidRequest, "invalid_utf8".into()),
        CliError::Link(e) => match e.kind {
            hbs_link::LinkErrorKind::Transport => (K::Io, e.detail.clone()),
            _ => (K::Io, "link_failed".into()),
        },
        _ => (K::InvalidRequest, "bench_request_refused".into()),
    };
    (kind, Some(raw))
}
pub(crate) enum Update {
    Diagnostic(Vec<u8>),
    DiagnosticFailed,
    Reply(Id, Box<Response>),
    Changed(Arc<c::BenchObservation>),
    Monitor(Arc<c::MonitorUpdate>),
    Ended(Result<(), hbs_schema::language::LocalizedText>),
}
pub(crate) struct Request {
    pub id: Id,
    pub command: Command,
}
pub(super) enum Input {
    Lost(ControlLoss),
    Request(Box<Request>),
}
#[derive(Default)]
struct State {
    normal: Option<Box<Request>>,
    urgent: Option<Box<Request>>,
    outstanding: Vec<Id>,
    loss: Option<ControlLoss>,
    lost: bool,
    stopped: bool,
    replies: VecDeque<(Id, Box<Response>)>,
    changed: Option<Arc<c::BenchObservation>>,
    monitor: crate::monitor::MonitorQueue,
    ended: Option<Result<(), hbs_schema::language::LocalizedText>>,
    connected: bool,
    normal_busy: Option<Id>,
    urgent_busy: Option<Id>,
}
#[derive(Default)]
pub(super) struct Mailbox {
    diagnostics: Arc<RunBridge>,
    state: Mutex<State>,
    work: AtomicWaker,
    owner: AtomicWaker,
}
impl Mailbox {
    pub fn diagnostics(&self) -> crate::run_bridge::Diagnostics {
        crate::run_bridge::Diagnostics(self.diagnostics.clone())
    }
    pub fn available(&self) -> bool {
        !self.state().lost
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }
    fn submit(&self, id: Id, command: Command) -> Result<(), c::ErrorKind> {
        let urgent = command.urgent();
        let mut s = self.state();
        if s.lost || s.stopped {
            return Err(c::ErrorKind::Io);
        }
        if s.outstanding.len() >= hbs_rpc::MAX_PENDING_REQUESTS
            || s.outstanding.contains(&id)
            || (if urgent {
                s.urgent_busy.is_some()
            } else {
                s.normal_busy.is_some()
            })
        {
            return Err(c::ErrorKind::Busy);
        }
        let connect = matches!(command, Command::Connect(_));
        let req = Box::new(Request {
            id: id.clone(),
            command,
        });
        s.outstanding.push(id.clone());
        if urgent {
            s.urgent_busy = Some(id);
            s.urgent = Some(req)
        } else {
            s.normal_busy = Some(id);
            s.normal = Some(req)
        }
        if connect {
            s.connected = true;
        }
        drop(s);
        self.work.wake();
        Ok(())
    }
    pub fn reply(&self, id: Id, response: Response) {
        let mut s = self.state();
        if s.lost {
            return;
        }
        if s.normal_busy.as_ref() == Some(&id) {
            s.normal_busy = None;
        }
        if s.urgent_busy.as_ref() == Some(&id) {
            s.urgent_busy = None;
        }
        s.replies.push_back((id, Box::new(response)));
        drop(s);
        self.owner.wake();
    }
    pub fn started_request(&self, id: &Id) {
        let mut s = self.state();
        s.outstanding.retain(|i| i != id);
        if s.normal_busy.as_ref() == Some(id) {
            s.normal_busy = None;
        }
    }
    pub fn reject(&self, id: Id, error: CliError) {
        crate::text::say(&mut self.diagnostics(), &crate::text::bench_error(&error));
        self.reply(id, Response::refusal(&error));
    }
    pub fn changed(&self, report: &c::BenchObservation) {
        let mut s = self.state();
        if s.lost {
            return;
        }
        s.changed = Some(Arc::new(report.clone()));
        drop(s);
        self.owner.wake();
    }
    /// The consumer sees evictions as gaps in the producer's per-session sequence.
    pub fn monitor(&self, batch: c::MonitorUpdate) {
        let mut state = self.state();
        if state.lost {
            return;
        }
        state.monitor.push(batch);
        drop(state);
        self.owner.wake();
    }
    pub fn connected(&self, active: bool) {
        self.state().connected = active;
        self.owner.wake();
    }
    fn lose(&self, reason: ControlLoss) {
        let mut s = self.state();
        if !s.lost {
            s.loss = Some(reason);
            s.lost = true;
            if let Some(req) = s.normal.take()
                && let Command::Start { bridge, .. } = req.command
            {
                let fail = hbs_schema::human_text!(
                    "The control channel ended before the run started",
                    "실행 시작 전 제어 통로 종료"
                );
                // The message of a refused start is the control protocol's, Korean like
                // `engine_control`'s other start refusals; the error keeps both languages.
                let message = fail.korean.clone();
                bridge.rejected(super::error(fail), message);
            }
        }
        drop(s);
        self.work.wake();
    }
    pub fn poll(&self, cx: &mut Context<'_>) -> Poll<Input> {
        self.work.register(cx.waker());
        let mut s = self.state();
        if let Some(reason) = s.loss.take() {
            return Poll::Ready(Input::Lost(reason));
        }
        if s.lost {
            return Poll::Pending;
        }
        if let Some(req) = s.urgent.take().or_else(|| s.normal.take()) {
            return Poll::Ready(Input::Request(req));
        }
        Poll::Pending
    }
    fn output(&self, cx: &mut Context<'_>) -> Poll<Update> {
        self.owner.register(cx.waker());
        let mut s = self.state();
        if let Some((id, response)) = s.replies.pop_front() {
            s.outstanding.retain(|p| p != &id);
            return Poll::Ready(Update::Reply(id, response));
        }
        if let Some(report) = s.changed.take() {
            return Poll::Ready(Update::Changed(report));
        }
        match self.diagnostics.poll_output(false, cx) {
            Poll::Ready(crate::run_bridge::Update::Diagnostic(bytes)) => {
                return Poll::Ready(Update::Diagnostic(bytes));
            }
            Poll::Ready(crate::run_bridge::Update::DiagnosticFailed) => {
                return Poll::Ready(Update::DiagnosticFailed);
            }
            _ => {}
        }
        if let Some(reason) = s.ended.take() {
            return Poll::Ready(Update::Ended(reason));
        }
        if let Some(batch) = s.monitor.next() {
            return Poll::Ready(Update::Monitor(Arc::new(batch)));
        }
        Poll::Pending
    }
}
pub(crate) struct Service {
    mail: Arc<Mailbox>,
    worker: Option<JoinHandle<()>>,
}
impl Service {
    pub fn start(install: Install, root: StoreRoot, version: String) -> Result<Self, CliError> {
        let mail = Arc::new(Mailbox::default());
        let port = mail.clone();
        let worker = std::thread::Builder::new()
            .name("hbs-bench-session".into())
            .spawn(move || {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    super::interactive::serve(&port, &install, &root, &version)
                }));
                let result = match outcome {
                    Ok(Ok(())) => Ok(()),
                    Ok(Err(e)) => Err(super::localized(&e)),
                    // The worker's end is said on the engine's console, in its language.
                    Err(_) => Err(hbs_schema::human_text!(
                        "The bench worker ended",
                        "벤치 작업자 종료"
                    )),
                };
                let mut s = port.state();
                s.stopped = true;
                s.ended = Some(result);
                s.connected = false;
                drop(s);
                port.owner.wake();
            })
            .map_err(|e| super::no_worker(&e))?;
        Ok(Self {
            mail,
            worker: Some(worker),
        })
    }
    pub fn monitor_credit(&self, credit: c::MonitorCredit) {
        let mut s = self.mail.state();
        if s.monitor.credit(&credit) {
            drop(s);
            self.mail.owner.wake();
        }
    }
    pub fn dispatch(&self, id: &Id, command: Command) -> Result<(), c::ErrorKind> {
        self.mail.submit(id.clone(), command)
    }
    pub fn connected(&self) -> bool {
        self.mail.state().connected
    }
    pub fn busy(&self) -> bool {
        let s = self.mail.state();
        s.connected || !s.outstanding.is_empty()
    }
    pub fn poll(&self, cx: &mut Context<'_>) -> Poll<Update> {
        self.mail.output(cx)
    }
    pub fn lose(&self, reason: ControlLoss) {
        self.mail.lose(reason);
    }
    pub fn join(&mut self) -> Result<(), CliError> {
        if let Some(worker) = self.worker.take() {
            worker.join().map_err(|_| {
                super::error(hbs_schema::human_text!(
                    "Could not confirm that the bench worker ended",
                    "벤치 작업자 종료 확인 실패"
                ))
            })?;
        }
        Ok(())
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.lose(ControlLoss::Eof);
        let _joined = self.join();
    }
}

#[cfg(test)]
mod recovery_lane {
    //! FX-SAFE (`hbs_wire.md` 29.1): where a recovery waits in the session mailbox.
    use super::*;

    fn recovery() -> Command {
        Command::Recover(c::BenchRecovery {
            bench: "EXAMPLE.bench.toml".into(),
        })
    }

    /// Catches a recovery queued behind a normal request (a connection being opened, a
    /// discovery), which safing must outrun as `bench.safe` does, and a recovery that names a
    /// session, which an open bench would then take instead of refusing as `bench_connected`.
    #[test]
    fn a_recovery_takes_the_urgent_slot_and_names_no_session() {
        assert!(recovery().urgent());
        assert_eq!(recovery().session(), None);
        let mail = Mailbox::default();
        let query = c::DiscoveryQuery {
            driver: "example".into(),
            transport: "serial".into(),
        };
        mail.submit(Id::Number("1".into()), Command::Discover(query.clone()))
            .unwrap();
        assert_eq!(
            mail.submit(Id::Number("2".into()), Command::Discover(query)),
            Err(c::ErrorKind::Busy)
        );
        mail.submit(Id::Number("3".into()), recovery()).unwrap();
        assert_eq!(
            mail.submit(Id::Number("4".into()), recovery()),
            Err(c::ErrorKind::Busy)
        );
        let waker = futures::task::noop_waker();
        let mut cx = Context::from_waker(&waker);
        let Poll::Ready(Input::Request(first)) = mail.poll(&mut cx) else {
            panic!("no request is waiting")
        };
        assert!(matches!(first.command, Command::Recover(_)));
    }
}
