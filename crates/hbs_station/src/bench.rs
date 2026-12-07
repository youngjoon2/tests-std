//! Bench model contract 37. Requests carry their own authorization evidence. Only the
//! engine can supply an observation; an accepted local request grants no equipment access.
use super::*;
use futures::FutureExt;
pub use hbs_engine_client::{
    BenchApproval, BenchChannel, BenchConnection, BenchDevice, BenchEvidence, BenchFiles,
    BenchIdleTime, BenchLabels, BenchObservation, BenchPermitRequest, BenchPhase, ChannelOutcome,
    DeviceIdentity, DevicePhase, DiscoveryCandidate, DiscoveryHint, DiscoveryIssue,
    DiscoveryIssueKind, DiscoveryQuery, EvidenceAbsence, EvidenceKind, EvidenceSource,
    EvidenceSubject, EvidenceValue, Known, bench_reason_in,
};
use hbs_engine_client::{ClientError, DiscoveryResult, Reply};
#[path = "recovery.rs"]
mod recovery;
pub use recovery::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchOperation {
    Observe,
    Manual,
    Discover,
    Preflight,
    Connect,
    Arm,
    Keep,
    MakeSafe,
    Close,
    IssuePermit,
    /// FX-SAFE: the ledger's channels of a bench file, made safe without a connection.
    Recover,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchRequest {
    Observe,
    Manual(Box<monitor::ManualRequest>),
    Discover(DiscoveryQuery),
    Preflight(BenchFiles),
    Connect(BenchFiles),
    Arm(BenchApproval),
    Keep,
    MakeSafe,
    Close,
    IssuePermit(BenchPermitRequest),
    /// FX-SAFE (`bench.recover`): needs an engine session, not a connection.
    Recover(RecoveryRequest),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchFault {
    ReplySession {
        expected: Option<u64>,
        reported: u64,
    },
    Client(ClientError),
    SessionMismatch {
        expected: Option<u64>,
        reported: Arc<BenchObservation>,
    },
}
impl BenchFault {
    /// What went wrong, in `lang`. The connection numbers are written as the engine gave them.
    pub fn description_in(&self, lang: hbs_schema::language::Language) -> String {
        self.description_with(lang, Places::Written)
    }
    /// [`BenchFault::description_in`] with each host location the engine's words of it hold as
    /// `places` names them (judgment J91, `ClientError::detail_with`): an AI operation's words.
    pub fn description_with(
        &self,
        lang: hbs_schema::language::Language,
        places: Places<'_>,
    ) -> String {
        let expected = |expected: &Option<u64>| {
            expected.map_or_else(|| lang.label("None", "없음").to_owned(), |n| n.to_string())
        };
        match self {
            Self::Client(e) => e.detail_with(lang, places),
            Self::ReplySession {
                expected: e,
                reported,
            } => hbs_schema::human_format!(
                lang,
                "Reply connection generation mismatch · {} · {reported}",
                "응답의 연결 세대 불일치 · {} · {reported}",
                expected(e)
            ),
            Self::SessionMismatch {
                expected: e,
                reported,
            } => hbs_schema::human_format!(
                lang,
                "Connection generation mismatch · {} · {}",
                "연결 세대 불일치 · {} · {}",
                expected(e),
                reported.session
            ),
        }
    }
}
/// An unattended permit the engine issued during this app run: the name its reply gave
/// (`hbs run --arm <id>` takes it), with what the person asked it to bind (FR-GAP-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuedPermit {
    pub id: String,
    pub session: u64,
    pub expires_utc: i64,
    pub test_bundle: Option<String>,
    pub without_watchdog: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BenchSnapshot {
    /// The permits issued in this app run, oldest first. A new engine session keeps them: the
    /// engine stored them on this PC.
    pub permits: Arc<[IssuedPermit]>,
    pub observing: Option<u64>,
    pub monitor: Arc<monitor::MonitorSnapshot>,
    /// UXR-C4: the manual results of the current connection.
    pub manual_results: Arc<monitor::ManualResults>,
    pub(super) halt: Option<(String, u64)>,
    /// The query of the last discovery request of this engine session (FX-WIZ): the driver
    /// and the transport `candidates` and `discovery_issues` answer. `None` before any.
    pub discovery: Option<DiscoveryQuery>,
    /// The answer to `discovery`; `None` while it is not answered (pending, or refused with
    /// `error`). An answer with no address is an empty list, a different value.
    pub candidates: Option<Arc<[DiscoveryCandidate]>>,
    pub discovery_issues: Arc<[DiscoveryIssue]>,
    pub observation: Option<Arc<BenchObservation>>,
    generation: u64,
    /// A later connection cannot confirm the last channels of an earlier bench.
    unconfirmed: Arc<Vec<(u64, Arc<BenchObservation>)>>,
    control_lost: bool,
    /// Local receipt time of the current engine clock pair. Unrelated frames do not extend it.
    pub idle_received: Option<std::time::Instant>,
    pub preflight: Option<Arc<BenchObservation>>,
    /// The last saved-file inspection remains visible until a new matching answer arrives.
    pub preflight_stale: bool,
    pub connection: Option<u64>,
    /// Pinned files the host actually accepted for the current connection.
    pub files: Option<Arc<BenchFiles>>,
    pub pending: Option<BenchOperation>,
    pub error: Option<Arc<BenchFault>>,
    /// The last host observation is retained as historical evidence after a lost reply.
    pub stale: bool,
    pub selection_changed: bool,
    selected: Option<SelectedFiles>,
    /// A process notification can arrive before the connect reply future is polled.
    early: Option<Arc<BenchObservation>>,
    /// FX-SAFE: the last recovery without a connection and what came of it.
    pub recovery: Option<Arc<LedgerRecovery>>,
    /// FX-SAFE: this PC's energization ledger as the app last read it, the read given that
    /// began last (`Station::note_ledger_read`, BB-X-4); `None` before any read.
    pub ledger: Option<LedgerReading>,
    /// UXR-W3I: this PC's unattended permits as the engine last read them, and a request of
    /// them waiting for its answer ([`super::PcPermits`]).
    pub pc_permits: super::PcPermits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SelectedFiles {
    dut: Option<Arc<Path>>,
    bench: Option<Arc<Path>>,
}
impl SelectedFiles {
    fn matches(&self, files: &BenchFiles) -> bool {
        self.bench.as_deref() == Some(Path::new(&files.bench.path))
            && self.dut.as_deref() == files.profile_chain.first().map(|f| Path::new(&f.path))
    }
}
impl BenchSnapshot {
    pub(super) fn start_generation(&mut self, generation: u64) {
        self.retain_unconfirmed();
        *self = Self {
            generation,
            unconfirmed: std::mem::take(&mut self.unconfirmed),
            selected: self.selected.take(),
            permits: std::mem::take(&mut self.permits),
            // The PC's ledger and a recovery of it are not of one engine session.
            recovery: self.recovery.take(),
            ledger: self.ledger.take(),
            // This PC's permits are not of one engine session either.
            pc_permits: std::mem::take(&mut self.pc_permits),
            ..Self::default()
        };
    }

    fn retain_unconfirmed(&mut self) {
        if let Some(r) = &self.observation
            && !self.current_close_confirmed(r.session)
        {
            Arc::make_mut(&mut self.unconfirmed).push((self.generation, r.clone()));
        }
    }

    pub fn fresh(&self) -> bool {
        !self.stale && !self.selection_changed && self.pending.is_none()
    }
    pub fn current_observation(&self) -> Option<&Arc<BenchObservation>> {
        self.observation
            .as_ref()
            .filter(|r| self.fresh() && !r.closed && Some(r.session) == self.connection)
    }
    pub fn safety_editable(&self) -> bool {
        self.fresh()
            && (self.connection.is_none()
                || self.current_observation().is_some_and(|r| {
                    matches!(
                        r.state,
                        Known::Known(BenchPhase::Disarmed | BenchPhase::SafeConfirmed)
                    )
                }))
    }
    pub fn can_request_safety(&self) -> bool {
        // Whether there is a reason, not its words: either half answers the same.
        self.safety_request_unavailable_in(|english, _| english)
            .is_none()
    }
    /// Why a press of "안전 상태로" would send nothing now; `None` when it goes to the connected
    /// bench or, without one, to the ledger's channels (FX-SAFE, [`Self::recovery_available`]).
    pub fn safety_request_unavailable_in(
        &self,
        lang: hbs_engine_client::BenchLabels,
    ) -> Option<&'static str> {
        let session = self.session_safety_unavailable_in(lang);
        if session.is_none() || self.recovery_available() {
            return None;
        }
        if self.pending == Some(BenchOperation::Recover) {
            return Some(lang("awaiting engine response", "엔진 응답 대기"));
        }
        session
    }
    /// Why `bench.safe` cannot go to a connected bench now.
    fn session_safety_unavailable_in(
        &self,
        lang: hbs_engine_client::BenchLabels,
    ) -> Option<&'static str> {
        if self.control_lost {
            Some(lang("no open engine session", "열린 엔진 세션 없음"))
        } else if self.connection.is_none() {
            Some(lang("disconnected", "연결 안 됨"))
        } else if matches!(
            self.pending,
            Some(BenchOperation::MakeSafe | BenchOperation::Close)
        ) {
            Some(lang("awaiting engine response", "엔진 응답 대기"))
        } else {
            None
        }
    }
    /// The severity of [`BenchSnapshot::status_in`]'s words: a fault is an error; a
    /// stale or replaced observation, a pending safety request and an unconfirmed earlier bench
    /// are warnings; otherwise the current bench state's own, and a closed or absent
    /// observation (disconnected) is information.
    pub fn status_severity(&self) -> super::Severity {
        if self.error.is_some() {
            return super::Severity::Error;
        }
        if self.stale
            || self.selection_changed
            || self.pending.is_some()
            || !self.unconfirmed.is_empty()
        {
            return super::Severity::Warning;
        }
        match self.observation.as_deref() {
            Some(r) if !r.closed => match &r.state {
                Known::Known(phase) => super::phase_severity(phase),
                Known::Unrecognized(_) => super::Severity::Warning,
            },
            _ => super::Severity::Info,
        }
    }
    pub fn status_in(&self, lang: hbs_engine_client::BenchLabels) -> String {
        let mut status = match self.observation.as_ref() {
            Some(r) if !r.closed => super::status_text_in(lang, &r.state).into_owned(),
            Some(r) if self.stale || self.selection_changed || !self.close_confirmed(r.session) => {
                format!(
                    "{} · {}",
                    lang("Disconnected", "연결 안 됨"),
                    super::status_text_in(lang, &r.state)
                )
            }
            _ => lang("Disconnected", "연결 안 됨").into(),
        };
        if self.stale || self.selection_changed {
            status.push_str(lang(" · Stale", " · 낡음"));
        }
        if let Some((generation, r)) = self.unconfirmed.last() {
            status.push_str(&format!(
                " · {} {generation} · {} {} · {} · {}",
                lang("Engine", "엔진"),
                lang("Bench", "벤치"),
                r.session,
                super::status_text_in(lang, &r.state),
                lang("Stale", "낡음")
            ));
        }
        let operation = match self.pending {
            Some(BenchOperation::MakeSafe | BenchOperation::Recover) => {
                Some(lang("Make safe", "안전 상태로"))
            }
            Some(BenchOperation::Close) => Some(lang("Close connection", "연결 닫기")),
            _ => None,
        };
        if let Some(operation) = operation {
            use hbs_schema::language::StatusWord as W;
            for p in [
                operation,
                super::words::label(lang, W::Requested),
                super::words::label(lang, W::AwaitingEngineResponse),
            ] {
                status.push_str(" · ");
                status.push_str(p);
            }
        }
        status
    }
    /// A closed session whose last observation left any channel uncertain still needs
    /// the window's explicit review. The connection field itself only names an open session.
    pub fn window_close_session(&self) -> Option<u64> {
        self.window_close_target().map(|(_, session)| session)
    }

    /// Bench numbers belong to their engine generation. The two numbers together
    /// identify the observations presented by a pending window-close question.
    pub fn window_close_target(&self) -> Option<(u64, u64)> {
        if let Some(session) = self.connection {
            return Some((self.generation, session));
        }
        if let Some(r) = &self.observation
            && r.closed
            && !self.close_confirmed(r.session)
        {
            return Some((self.generation, r.session));
        }
        self.unconfirmed
            .last()
            .map(|(generation, r)| (*generation, r.session))
    }

    pub fn close_confirmed(&self, session: u64) -> bool {
        self.unconfirmed.is_empty() && self.current_close_confirmed(session)
    }

    fn current_close_confirmed(&self, session: u64) -> bool {
        !self.stale
            && self.observation.as_ref().is_some_and(|r| {
                r.session == session
                    && r.closed
                    && r.state == Known::Known(BenchPhase::SafeConfirmed)
                    && !r.channels.is_empty()
                    && r.channels
                        .iter()
                        .all(|ch| ch.outcome == Some(Known::Known(ChannelOutcome::Confirmed)))
            })
    }

    /// Last known end states of every reported channel, including unwired channels.
    /// A lost control connection makes even the last confirmed reading historical.
    pub fn close_review(&self, lang: BenchLabels, session: u64, reason: &str) -> String {
        let mut rows = vec![reason.to_owned()];
        for (generation, r) in self.unconfirmed.iter() {
            Self::review_observation(lang, &mut rows, *generation, r, true);
        }
        if let Some(r) = self.observation.as_ref().filter(|r| r.session == session) {
            Self::review_observation(
                lang,
                &mut rows,
                self.generation,
                r,
                self.stale || self.control_lost,
            );
        }
        if rows.len() == 1 {
            rows.push(format!(
                "{} · {}",
                lang("Channel", "채널"),
                super::words::label(lang, hbs_schema::language::StatusWord::Unknown)
            ));
        }
        rows.join("\n")
    }

    fn review_observation(
        lang: BenchLabels,
        rows: &mut Vec<String>,
        generation: u64,
        report: &BenchObservation,
        historical: bool,
    ) {
        let age = if historical {
            lang(" · Stale", " · 낡음")
        } else {
            ""
        };
        rows.push(format!(
            "{} {generation} · {} {} · {}{age}",
            lang("Engine", "엔진"),
            lang("Bench", "벤치"),
            report.session,
            super::status_text_in(lang, &report.state)
        ));
        if let Some(detail) = &report.detail {
            rows.push(bench_reason_in(lang, detail));
        }
        if report.channels.is_empty() {
            rows.push(format!(
                "{} · {}",
                lang("Channel", "채널"),
                super::words::label(lang, hbs_schema::language::StatusWord::Unknown)
            ));
        }
        for ch in &report.channels {
            let state = ch.outcome.as_ref().map_or(
                super::words::label(lang, hbs_schema::language::StatusWord::Unknown).into(),
                |v| super::status_text_in(lang, v),
            );
            let stale = if historical && ch.outcome == Some(Known::Known(ChannelOutcome::Confirmed))
            {
                age
            } else {
                ""
            };
            rows.push(format!(
                "{}.{}.{} · {state}{stale}",
                ch.device, ch.endpoint, ch.channel
            ));
            if let Some(detail) = &ch.detail {
                rows.push(bench_reason_in(lang, detail));
            }
        }
    }
    /// A connected, previously selected wiring needs human acceptance unless every observed
    /// wired channel and the host agree it is safe. Control loss never supplies confirmation.
    pub fn outgoing_wiring_confirmed(&self) -> bool {
        if self.stale || self.pending.is_some() {
            return false;
        }
        let Some(id) = self.connection else {
            return true;
        };
        self.observation.as_deref().is_some_and(|r| {
            let mut wired = r.channels.iter().filter(|ch| ch.role.is_some()).peekable();
            r.session == id
                && !r.closed
                && r.state == Known::Known(BenchPhase::SafeConfirmed)
                && wired.peek().is_some()
                && wired.all(|ch| ch.outcome == Some(Known::Known(ChannelOutcome::Confirmed)))
        })
    }
    fn publish(&mut self, report: Arc<BenchObservation>) -> bool {
        if let Some(previous) = &self.observation
            && previous.session == report.session
            && let Some(revision) = previous.revision
            && report.revision.is_none_or(|n| n <= revision)
        {
            return false;
        }
        if self
            .observation
            .as_ref()
            .is_some_and(|old| old.session != report.session)
        {
            self.retain_unconfirmed();
        }
        if report.idle_time.is_none() {
            self.idle_received = None;
        } else if self
            .observation
            .as_ref()
            .is_none_or(|old| old.session != report.session || old.idle_time != report.idle_time)
        {
            self.idle_received = Some(std::time::Instant::now());
        }
        if report.closed {
            self.connection = None;
            self.files = None;
            self.selection_changed = false;
        }
        self.observation = Some(report);
        self.stale = false;
        true
    }
    fn answered(
        &mut self,
        op: BenchOperation,
        requested: Option<u64>,
        report: Arc<BenchObservation>,
    ) {
        if op != BenchOperation::Connect && requested != Some(report.session) {
            self.stale = true;
            self.error = Some(Arc::new(BenchFault::SessionMismatch {
                expected: requested,
                reported: report,
            }));
            return;
        }
        // Closing is terminal for this session. Its close notification may have won the
        // race against a response even though that response arrived at the caller later.
        if self.connection.is_none()
            && self
                .observation
                .as_ref()
                .is_some_and(|old| old.session == report.session && old.closed)
        {
            return;
        }
        let session = report.session;
        if op == BenchOperation::Connect && !report.closed {
            self.connection = Some(session);
            self.observing = None;
            self.monitor = Arc::new(monitor::MonitorSnapshot::for_session(
                monitor::MonitorSession::Bench(session),
            ));
            self.halt = None;
            self.manual_results = Arc::default();
        }
        self.publish(report);
        if op == BenchOperation::Connect
            && let Some(early) = self.early.take()
            && early.session == session
        {
            self.publish(early);
        }
    }
    pub(super) fn observed(&mut self, report: Arc<BenchObservation>) -> bool {
        if report.revision.is_none() {
            return false;
        }
        if self.connection == Some(report.session) {
            return self.publish(report);
        }
        if self.pending == Some(BenchOperation::Connect)
            && self.early.as_ref().is_none_or(|held| {
                (report.session, report.revision) > (held.session, held.revision)
            })
        {
            self.early = Some(report);
        }
        false
    }
}

enum Response {
    Monitoring(BenchConnection),
    Manual(monitor::ManualResult),
    Observation(BenchObservation),
    Discovery(DiscoveryResult),
}

impl Station {
    pub fn select_bench_files(
        &mut self,
        dut: Option<&Path>,
        bench: Option<&Path>,
        cx: &mut Context<Self>,
    ) {
        let b = &mut Arc::make_mut(&mut self.snapshot).bench;
        let selection = SelectedFiles {
            dut: dut.map(Arc::from),
            bench: bench.map(Arc::from),
        };
        if b.selected.as_ref() == Some(&selection) {
            return;
        }
        b.preflight_stale = b.preflight.is_some();
        b.selection_changed = b.files.as_ref().is_some_and(|f| !selection.matches(f));
        b.selected = Some(selection);
        cx.emit(StationEvent::Changed(self.snapshot()));
    }
    /// The files of a preflight or a connection (`bench.preflight`, `bench.connect`): the bench
    /// file, this PC's local layer beside it as the model read it (ADR 0057; `None` when its
    /// folder has none: the member is then not sent), and the DUT profile's chain, each by its
    /// path and the hex digest of the bytes read. The engine reads the local layer at its one
    /// place itself and refuses a bench whose layer is not this one (`bench_local_mismatch`):
    /// a bench is never sent with its shared layer alone in place of its local one.
    pub fn bench_files(
        bench: (&std::path::Path, &str),
        bench_local: Option<(&std::path::Path, &str)>,
        chain: &[(&std::path::Path, &str)],
    ) -> Result<BenchFiles, hbs_schema::language::LocalizedText> {
        let file = |(path, digest): (&std::path::Path, &str)| {
            Ok::<_, hbs_schema::language::LocalizedText>(hbs_engine_client::InputFile {
                path: path
                    .to_str()
                    .ok_or_else(|| {
                        hbs_schema::human_text!(
                            "The path cannot be sent over the control channel",
                            "경로를 제어 통로에 보낼 수 없음"
                        )
                    })?
                    .into(),
                sha256: digest.into(),
            })
        };
        Ok(BenchFiles {
            manual: None,
            bench: file(bench)?,
            bench_local: bench_local.map(file).transpose()?,
            profile_chain: chain.iter().copied().map(file).collect::<Result<_, _>>()?,
        })
    }
    /// Accepts one request at a time. Safety may supersede an outstanding normal operation.
    pub fn request_bench(
        &mut self,
        mut request: BenchRequest,
        cx: &mut Context<Self>,
    ) -> Result<(), StationError> {
        // UXR-C4: every manual read asks for the values it reads; a verb has none to ask for.
        if let BenchRequest::Manual(manual) = &mut request {
            manual.values =
                (manual.kind == Known::Known(monitor::ManualKind::Read)).then_some(true);
        }
        if self.snapshot.session != SessionState::Ready {
            return Err(StationError::NoSession);
        }
        let bench = &self.snapshot.bench;
        if let Some(pending) = bench.pending
            && (!matches!(request, BenchRequest::MakeSafe)
                || matches!(pending, BenchOperation::MakeSafe | BenchOperation::Close))
        {
            return Err(StationError::BenchPending);
        }
        if (bench.stale || bench.selection_changed)
            && matches!(
                request,
                BenchRequest::Arm(_)
                    | BenchRequest::Keep
                    | BenchRequest::Manual(_)
                    | BenchRequest::IssuePermit(_)
            )
        {
            return Err(StationError::BenchDataStale);
        }
        if let BenchRequest::Recover(asked) = request {
            return self.request_recovery(asked, cx);
        }
        let requested_session = bench.connection;
        let port = self.bench_port.as_ref().ok_or(StationError::NoSession)?;
        let current = || {
            bench
                .connection
                .map(|session| BenchConnection { session })
                .ok_or(StationError::NoSession)
        };
        let serial = self
            .bench_serial
            .checked_add(1)
            .ok_or(StationError::GenerationExhausted)?;
        let generation = self.snapshot.generation;
        let mut control = port.borrow_mut();
        let observation = |reply: Reply<BenchObservation>| {
            reply
                .map(|result| result.map(Response::Observation))
                .boxed()
        };
        let (op, reply) = match &request {
            BenchRequest::Manual(req) => {
                bench.manual_available(req)?;
                (
                    BenchOperation::Manual,
                    control.manual(req).map(|r| r.map(Response::Manual)).boxed(),
                )
            }
            BenchRequest::Observe => {
                let connection = current()?;
                if bench.observing == Some(connection.session) {
                    return Ok(());
                }
                (
                    BenchOperation::Observe,
                    control
                        .observe(&connection)
                        .map(|r| r.map(Response::Monitoring))
                        .boxed(),
                )
            }
            BenchRequest::Discover(query) => (
                BenchOperation::Discover,
                control
                    .discover(query)
                    .map(|r| r.map(Response::Discovery))
                    .boxed(),
            ),
            BenchRequest::Preflight(files) => (
                BenchOperation::Preflight,
                observation(control.preflight(files)),
            ),
            BenchRequest::Connect(files) if bench.connection.is_none() => {
                (BenchOperation::Connect, observation(control.connect(files)))
            }
            BenchRequest::Connect(_) => return Err(StationError::SessionBusy),
            BenchRequest::Arm(approval) if approval.session == current()?.session => {
                (BenchOperation::Arm, observation(control.arm(approval)))
            }
            BenchRequest::IssuePermit(data) if data.approval.session == current()?.session => (
                BenchOperation::IssuePermit,
                observation(control.issue_permit(data)),
            ),
            BenchRequest::Keep => (BenchOperation::Keep, observation(control.keep(&current()?))),
            BenchRequest::MakeSafe => (
                BenchOperation::MakeSafe,
                observation(control.make_safe(&current()?)),
            ),
            BenchRequest::Close => (
                BenchOperation::Close,
                observation(control.close_bench(&current()?)),
            ),
            BenchRequest::Recover(_) => return Err(StationError::NoSession),
            BenchRequest::Arm(_) | BenchRequest::IssuePermit(_) => {
                return Err(StationError::NoSession);
            }
        };
        drop(control);
        self.bench_serial = serial;
        let data = Arc::make_mut(&mut self.snapshot);
        if op == BenchOperation::Connect {
            data.bench.early = None;
        }
        if op == BenchOperation::Preflight {
            data.bench.preflight_stale = data.bench.preflight.is_some();
        }
        // A new query: the answer of another one is not its answer (FX-WIZ).
        if let BenchRequest::Discover(query) = &request {
            data.bench.discovery = Some(query.clone());
            data.bench.candidates = None;
            data.bench.discovery_issues = Arc::default();
        }
        data.bench.pending = Some(op);
        data.bench.error = None;
        cx.emit(StationEvent::Changed(self.snapshot()));
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |station, cx| {
                if station.snapshot.generation != generation
                    || station.bench_serial != serial
                    || station.snapshot.bench.pending != Some(op)
                {
                    return;
                }
                let data = &mut Arc::make_mut(&mut station.snapshot).bench;
                data.pending = None;
                match result {
                    Ok(Response::Manual(answer)) => {
                        if Some(answer.session) == requested_session
                            && data.connection == requested_session
                        {
                            if let BenchRequest::Manual(sent) = request {
                                Arc::make_mut(&mut data.manual_results).push(
                                    monitor::ManualEntry {
                                        request: *sent,
                                        result: answer,
                                    },
                                );
                            }
                        } else {
                            data.stale = true;
                            data.error = Some(Arc::new(BenchFault::ReplySession {
                                expected: requested_session,
                                reported: answer.session,
                            }));
                        }
                    }
                    Ok(Response::Monitoring(connected)) => {
                        if data.connection == Some(connected.session)
                            && data.connection == requested_session
                        {
                            data.observing = data.connection;
                        } else {
                            data.error = Some(Arc::new(BenchFault::ReplySession {
                                expected: requested_session,
                                reported: connected.session,
                            }));
                        }
                    }
                    Ok(Response::Discovery(list)) => {
                        data.candidates = Some(list.candidates.into());
                        data.discovery_issues = list.issues.into();
                    }
                    Ok(Response::Observation(report)) if op == BenchOperation::Preflight => {
                        if let BenchRequest::Preflight(files) = &request
                            && data.selected.as_ref().is_none_or(|v| v.matches(files))
                        {
                            data.preflight = Some(Arc::new(report));
                            data.preflight_stale = false;
                        }
                    }
                    Ok(Response::Observation(report)) => {
                        let session = report.session;
                        if let (BenchRequest::IssuePermit(asked), Some(id)) =
                            (&request, report.permit.as_ref())
                        {
                            let mut permits = data.permits.to_vec();
                            permits.push(IssuedPermit {
                                id: id.clone(),
                                session,
                                expires_utc: asked.expires_utc,
                                test_bundle: asked.test_bundle.clone(),
                                without_watchdog: asked.without_watchdog == Some(true),
                            });
                            data.permits = permits.into();
                        }
                        data.answered(op, requested_session, Arc::new(report));
                        if data.connection == Some(session)
                            && let BenchRequest::Connect(files) = &request
                        {
                            data.files = Some(Arc::new(files.clone()));
                            data.selection_changed =
                                data.selected.as_ref().is_some_and(|v| !v.matches(files));
                        }
                    }
                    Err(error) => {
                        if !matches!(
                            op,
                            BenchOperation::Preflight
                                | BenchOperation::Discover
                                | BenchOperation::Observe
                        ) && !matches!(
                            (&error, op),
                            (ClientError::Remote(_), BenchOperation::Connect)
                        ) {
                            data.stale = true;
                        }
                        data.error = Some(Arc::new(BenchFault::Client(error)));
                    }
                }
                cx.emit(StationEvent::Changed(station.snapshot()));
            });
        })
        .detach();
        Ok(())
    }
    pub(super) fn bench_control_lost(&mut self, end: &SessionState) {
        self.bench_port = None;
        let data = &mut Arc::make_mut(&mut self.snapshot).bench;
        data.recovery_lost(end);
        data.pc_permits.lost(end);
        data.control_lost = true;
        data.stale |= data.pending.is_some() || data.connection.is_some();
        data.pending = None;
        data.early = None;
    }
}

#[cfg(test)]
#[path = "../tests/bench/revisions.rs"]
mod revisions;
