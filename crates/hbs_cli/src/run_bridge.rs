//! Bounded communication between the control owner and the one run worker.
//! Progress has one first frame and one replaceable latest frame; it is never a result.
use crate::{CliError, ConsoleSignal};
use futures::task::AtomicWaker;
use hbs_engine::{Input, SafetyInput, SessionControl};
use hbs_record::{ControlLoss, EventBody, ScopeKind};
use hbs_schema::Nanos;
use hbs_wire::{
    Known,
    control::{self, Frame, FrameKind},
};
use std::{
    collections::VecDeque,
    io,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    task::{Context, Poll},
    time::Duration,
};

pub(crate) const SIGNALS_MAX: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Signal {
    Stop,
    Lost(ControlLoss),
    Console(ConsoleSignal),
    Debug,
    /// The client's answer to the asking open (FX-ASK2), taken by [`RunBridge::request_person`].
    Person,
}

impl Signal {
    pub(crate) fn apply(
        self,
        now: Nanos,
        engine: &mut hbs_engine::Engine,
        bridge: Option<&RunBridge>,
    ) -> Result<Vec<hbs_engine::Effect>, hbs_engine::EngineError> {
        let input = match self {
            Self::Debug => {
                let bridge = bridge.ok_or_else(|| hbs_engine::EngineError::UnexpectedInput {
                    detail: "no debug run".into(),
                })?;
                return bridge.apply_debug(now, engine);
            }
            Self::Person => {
                let bridge = bridge.ok_or_else(|| hbs_engine::EngineError::UnexpectedInput {
                    detail: "no run that asks a person".into(),
                })?;
                return bridge.apply_person(now, engine);
            }
            Self::Stop => Input::Safety(Box::new(SafetyInput::Control {
                now,
                control: SessionControl::Stop,
            })),
            Self::Lost(reason) => Input::Safety(Box::new(SafetyInput::ControlLost { now, reason })),
            Self::Console(signal) => crate::stage_three::console_event(signal, now),
        };
        engine.handle(input)
    }
}

pub(crate) type DebugReply = Result<(), (control::ErrorKind, String)>;

pub(crate) enum Update {
    Started(control::Started),
    Rejected {
        error: CliError,
        message: String,
    },
    Progress(Vec<Frame>),
    Finished(control::Finished),
    Diagnostic(Vec<u8>),
    DiagnosticFailed,
    Debug(Box<control::DebugChanged>),
    /// The halt's inspection again, at its token (`run.debug_inspection`, FX-LIVE fix round 1).
    Inspection(Box<control::DebugInspection>),
    DebugReply(hbs_rpc::Id, DebugReply),
    /// A batch of the run's monitor (`run.monitor`, FX-SIMMON).
    Monitor(Box<control::MonitorUpdate>),
    /// The engine asks a person (`run.person_asked`, FX-ASK2).
    Person(Box<control::PersonAsked>),
    /// The engine no longer asks (`run.person_ended`).
    PersonEnded(control::PersonEnded),
    /// The reply to the client's answer (`run.person_answer`).
    PersonReply(hbs_rpc::Id, DebugReply),
}

/// The most bytes of one console line of the simulator's connection held for the run's monitor
/// before its line feed comes [출발점]; a longer line goes to the console in pieces of this
/// size. A code constant (RS-5), not a setting.
pub(crate) const CONSOLE_LINE_BYTES_MAX: usize = 4096;

/// The monitor a simulated start asked for (FX-SIMMON): the projection is made at the run's
/// first projected line, when the run's id and clock are known, and its batches wait in the
/// queue the bench connection's monitor uses.
#[derive(Default)]
struct RunMonitor {
    projection: Option<crate::monitor::Monitor>,
    queue: crate::monitor::MonitorQueue,
    /// What the simulator's connection wrote after its last line feed (a line is written in
    /// pieces: `writeln!` writes its text and then its line feed, stderr comes as received),
    /// with the host time and clock of its last bytes. It goes to the console once its line
    /// ends, or at the run's end as it is.
    partial: Vec<u8>,
    partial_at: Option<(Nanos, hbs_schema::ClockName)>,
}

#[derive(Default)]
struct State {
    start: Option<Result<control::Started, (CliError, String)>>,
    identity: Option<control::Started>,
    first: Option<Vec<Frame>>,
    latest: Option<Vec<Frame>>,
    has_first: bool,
    finished: Option<control::Finished>,
    debug: debug::State,
    /// The askings of a person line (FX-ASK2).
    person: person::State,
    monitor: Option<RunMonitor>,
    signals: VecDeque<Signal>,
    overflow: bool,
    diagnostics: Vec<u8>,
    diagnostic_failed: bool,
    scopes: Vec<hbs_record::Enter>,
    last_frames: Vec<Frame>,
    completed: bool,
    /// The first console or power signal given to this run, kept after the run took it: the
    /// runs of several profiles end with the run it reached (`hbs_cli.md` 20.7.1).
    console: Option<ConsoleSignal>,
}

#[derive(Default)]
pub(crate) struct RunBridge {
    debug_config: Option<(Vec<hbs_schema::StepRef>, bool)>,
    /// The debug start asked for the inspection of each halt (`"inspect":true`, FX-LIVE).
    inspect: bool,
    /// The debug start asked for the names and the stopping verdict of each halt
    /// (`"values":true`, UXR-C4).
    values: bool,
    /// The start asked for real speed (FX-START, FR-GAP-14): the session paces the virtual time
    /// of the simulation against the wall clock (`session::Pacer`).
    real_time: bool,
    /// The run is a run of the engine mode, whose client is the channel to a person (FX-ASK2):
    /// its person lines are asked of the client. A run of the command line has a bridge for its
    /// console's signals and no such channel: its person lines are answered `none`.
    person_channel: bool,
    /// Who started the run, as the start's `requested_by` said (contract 59, 8): the header's
    /// `started_by`, copied and not checked. `None`: the start said nothing (a person's start,
    /// and every run of the command line).
    started_by: Option<hbs_record::started_by::StartedByRecord>,
    state: Mutex<State>,
    to_owner: AtomicWaker,
    to_run: AtomicWaker,
    done: Condvar,
}

impl RunBridge {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn signal(&self, signal: Signal) {
        let mut state = self.state();
        if let Signal::Console(console) = signal {
            state.console.get_or_insert(console);
        }
        if state.signals.len() < SIGNALS_MAX {
            state.signals.push_back(signal);
        } else {
            state.overflow = true;
        }
        drop(state);
        self.to_run.wake();
    }

    pub(crate) fn poll_signal(&self, cx: &mut Context<'_>) -> Poll<Signal> {
        self.to_run.register(cx.waker());
        let mut state = self.state();
        if std::mem::take(&mut state.overflow) {
            return Poll::Ready(Signal::Lost(ControlLoss::OutputFailed));
        }
        state.signals.pop_front().map_or(Poll::Pending, Poll::Ready)
    }

    pub(crate) fn started(&self, started: control::Started) {
        let mut state = self.state();
        state.identity = Some(started.clone());
        state.start = Some(Ok(started));
        drop(state);
        self.to_owner.wake();
    }

    pub(crate) fn identity(&self) -> Option<control::Started> {
        self.state().identity.clone()
    }

    /// The first console or power signal this run was given, if any.
    pub(crate) fn console_signal(&self) -> Option<ConsoleSignal> {
        self.state().console
    }

    pub(crate) fn rejected(&self, error: CliError, message: String) {
        self.state().start = Some(Err((error, message)));
        self.to_owner.wake();
    }

    pub(crate) fn finished(&self, finished: control::Finished) {
        let mut state = self.state();
        state.debug.close();
        // No asking outlives its run: its end goes before `run.finished` (FX-ASK2).
        let run = state.identity.as_ref().map(|started| started.run.clone());
        state.person.ended(run.as_deref());
        // The simulator's last line that no line feed ended is still a line it wrote.
        if let Some(monitor) = &mut state.monitor
            && let Some((now, clock)) = monitor.partial_at.take()
        {
            let tail = std::mem::take(&mut monitor.partial);
            project(&mut state, clock, |monitor| {
                monitor.diagnostic(None, &tail, now).map(Some)
            });
        }
        state.finished = Some(finished);
        drop(state);
        self.complete();
        self.to_owner.wake();
    }

    pub(crate) fn complete(&self) {
        self.state().completed = true;
        self.done.notify_all();
    }

    pub(crate) fn wait_complete(&self, limit: Duration) {
        let _completed_or_expired = self
            .done
            .wait_timeout_while(self.state(), limit, |state| !state.completed);
    }

    /// The bridge of a simulated start that asked for real speed (FX-START).
    pub(crate) fn with_real_time(mut self) -> Self {
        self.real_time = true;
        self
    }

    /// Whether the run's virtual time keeps behind the wall clock (FX-START).
    pub(crate) fn real_time(&self) -> bool {
        self.real_time
    }

    /// The bridge of a run of the engine mode, whose client the person lines are asked of
    /// (FX-ASK2).
    pub(crate) fn with_person_channel(mut self) -> Self {
        self.person_channel = true;
        self
    }

    /// Whether a person is asked through this bridge (FX-ASK2): only a run of the engine mode.
    pub(crate) fn person_channel(&self) -> bool {
        self.person_channel
    }

    /// The bridge of a start that said who started the run (`requested_by`, contract 59, 8):
    /// the value as received, a spelling this version does not know kept as its text.
    pub(crate) fn with_started_by(
        mut self,
        requested_by: Option<hbs_wire::Known<hbs_wire::control::StartedBy>>,
    ) -> Self {
        use hbs_record::started_by::StartedByRecord;
        self.started_by = requested_by.map(|by| match by {
            hbs_wire::Known::Known(by) => StartedByRecord::Read(by),
            hbs_wire::Known::Unrecognized(text) => StartedByRecord::Unrecognized(text),
        });
        self
    }

    /// Writes who started the run into its header, when the start said so (contract 59, 8):
    /// the engine copies the value and does not check it.
    pub(crate) fn mark_started_by(&self, header: &mut hbs_record::Header) {
        header.started_by.clone_from(&self.started_by);
    }

    /// The bridge of a simulated start that asked for its run's monitor (FX-SIMMON).
    pub(crate) fn with_monitor(mut self) -> Self {
        self.state
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .monitor = Some(RunMonitor::default());
        self
    }

    /// A line the record accepted, at the host's time `now` of the run's clock `clock`, for
    /// the run's monitor when its start asked for one: the same projection as a bench
    /// connection's, with the source `simulated` (the host runs the simulator). It never
    /// schedules a read and never touches the record.
    pub(crate) fn monitored(&self, body: &EventBody, now: Nanos, clock: hbs_schema::ClockName) {
        let mut state = self.state();
        if project(&mut state, clock, |monitor| monitor.record(body, now, true)) {
            drop(state);
            self.to_owner.wake();
        }
    }

    /// What the simulator's connection wrote besides its messages (its stderr, its `log`
    /// lines, what the link said of them), for the run's monitor console: a simulation has one
    /// connection and names no device. The bytes come in pieces; a batch carries the lines
    /// they ended, each whole, and a piece that ends no line makes no batch.
    pub(crate) fn monitored_lines(&self, bytes: &[u8], now: Nanos, clock: hbs_schema::ClockName) {
        let mut state = self.state();
        if state.identity.is_none() {
            return;
        }
        let Some(monitor) = &mut state.monitor else {
            return;
        };
        monitor.partial.extend_from_slice(bytes);
        let lines = match monitor.partial.iter().rposition(|byte| *byte == b'\n') {
            Some(end) => monitor.partial.drain(..=end).collect(),
            None if monitor.partial.len() >= CONSOLE_LINE_BYTES_MAX => {
                std::mem::take(&mut monitor.partial)
            }
            None => Vec::new(),
        };
        monitor.partial_at = (!monitor.partial.is_empty()).then_some((now, clock));
        if lines.is_empty() {
            return;
        }
        if project(&mut state, clock, |monitor| {
            monitor.diagnostic(None, &lines, now).map(Some)
        }) {
            drop(state);
            self.to_owner.wake();
        }
    }

    /// The consumer's credit of a batch of the run's monitor; another run's or sequence's has
    /// no effect.
    pub(crate) fn monitor_credit(&self, credit: &control::MonitorCredit) {
        let mut state = self.state();
        if let Some(monitor) = &mut state.monitor
            && monitor.queue.credit(credit)
        {
            drop(state);
            self.to_owner.wake();
        }
    }

    /// Called only after the record accepted a line. Stack depth has the engine/record bound.
    pub(crate) fn recorded(&self, body: &EventBody) {
        let mut state = self.state();
        // The person line of the asking open now (FX-ASK3): the engine ended it by itself.
        state.person.recorded(body);
        match body {
            EventBody::Enter(enter) => state.scopes.push(enter.clone()),
            EventBody::Leave(leave) => {
                if state
                    .scopes
                    .last()
                    .is_some_and(|enter| enter.step == leave.step && enter.scope == leave.scope)
                {
                    state.scopes.pop();
                }
            }
            _ => return,
        }
        let mut iteration = Vec::new();
        let mut frames = Vec::new();
        for scope in &state.scopes {
            if let Some(iter) = &scope.iter {
                iteration.push(iter.index);
            }
            let kind = match scope.scope {
                ScopeKind::Test => Some(FrameKind::Test),
                ScopeKind::Call => Some(FrameKind::Group),
                ScopeKind::Step => Some(FrameKind::Step),
                _ => None,
            };
            if let (Some(kind), Some(title)) = (kind, &scope.title) {
                frames.push(Frame {
                    kind: Known::Known(kind),
                    title: title.clone(),
                    step: scope.step.clone(),
                    iteration: iteration.clone(),
                });
            }
        }
        // An empty stack is not a new position; finished conveys the end.
        if frames.is_empty() {
            state.last_frames.clear();
            return;
        }
        if frames == state.last_frames {
            return;
        }
        state.last_frames = frames.clone();
        if !state.has_first {
            if !matches!(body, EventBody::Enter(enter) if enter.scope == ScopeKind::Test) {
                return;
            }
            state.first = Some(frames);
            state.has_first = true;
        } else {
            state.latest = Some(frames);
        }
        drop(state);
        self.to_owner.wake();
    }

    /// The next update for the owner. The diagnostics the run wrote come first: a run that is
    /// refused before its folder writes its diagnostic lines and then its start answer, and the
    /// owner lets the bridge go once it has the answer, so a diagnostic given after it would be
    /// lost (FX-CLI3 request 2).
    pub(crate) fn poll_output(&self, credit: bool, cx: &mut Context<'_>) -> Poll<Update> {
        self.to_owner.register(cx.waker());
        let mut state = self.state();
        if std::mem::take(&mut state.diagnostic_failed) {
            return Poll::Ready(Update::DiagnosticFailed);
        }
        if !state.diagnostics.is_empty() {
            return Poll::Ready(Update::Diagnostic(std::mem::take(&mut state.diagnostics)));
        }
        if let Some(start) = state.start.take() {
            return Poll::Ready(match start {
                Ok(started) => Update::Started(started),
                Err((error, message)) => Update::Rejected { error, message },
            });
        }
        if let Some(debug) = state.debug.next() {
            return Poll::Ready(debug);
        }
        // The askings of a person line and the replies to the answers, in the run's order
        // (FX-ASK2): each before `run.finished`.
        if let Some(person) = state.person.next() {
            return Poll::Ready(person);
        }
        // The run's monitor (FX-SIMMON): one batch unconfirmed while it runs; once it ended,
        // what the queue kept goes out before `run.finished` without waiting for credits.
        let ended = state.finished.is_some();
        if let Some(monitor) = &mut state.monitor {
            let batch = if ended {
                monitor.queue.flush()
            } else {
                monitor.queue.next()
            };
            if let Some(batch) = batch {
                return Poll::Ready(Update::Monitor(Box::new(batch)));
            }
        }
        if credit {
            if let Some(frames) = state.first.take() {
                return Poll::Ready(Update::Progress(frames));
            }
            if state.finished.is_none()
                && let Some(frames) = state.latest.take()
            {
                return Poll::Ready(Update::Progress(frames));
            }
        }
        if let Some(finished) = state.finished.take() {
            state.latest = None;
            return Poll::Ready(Update::Finished(finished));
        }
        Poll::Pending
    }
}

/// One batch of the run's monitor made by `make` with the run's projection, queued; `true` when
/// the owner has something new (a batch, or the diagnostic line of a monitor that ended).
fn project(
    state: &mut State,
    clock: hbs_schema::ClockName,
    make: impl FnOnce(&mut crate::monitor::Monitor) -> Result<Option<control::MonitorUpdate>, CliError>,
) -> bool {
    let Some(run) = state.identity.as_ref().map(|started| started.run.clone()) else {
        return false;
    };
    let Some(monitor) = &mut state.monitor else {
        return false;
    };
    let projection = monitor.projection.get_or_insert_with(|| {
        crate::monitor::Monitor::new(
            control::MonitorSession::Run(run),
            hbs_schema::Source::Simulated,
            clock,
        )
    });
    match make(projection) {
        Ok(Some(batch)) => monitor.queue.push(batch),
        Ok(None) => return false,
        // The monitor ends; the run and its record go on. Its reason is the engine's
        // diagnostic line.
        Err(error) => {
            state.monitor = None;
            let line = format!("{}\n", crate::text::bench_error(&error));
            state.diagnostics.extend_from_slice(line.as_bytes());
        }
    }
    true
}

pub(crate) struct Diagnostics(pub Arc<RunBridge>);
impl io::Write for Diagnostics {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.0.state();
        if state.diagnostics.len().saturating_add(bytes.len()) > hbs_rpc::MAX_CAPTURE_BYTES {
            state.diagnostic_failed = true;
            drop(state);
            self.0.to_owner.wake();
            return Err(io::Error::other("engine diagnostic queue is full"));
        }
        state.diagnostics.extend_from_slice(bytes);
        drop(state);
        self.0.to_owner.wake();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

mod debug;
pub(crate) use debug::debugger_holds;
mod person;

#[cfg(test)]
mod started_by_tests {
    use super::RunBridge;
    use hbs_record::EventBody;
    use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
    use hbs_wire::Known;

    /// The header of the hand record `fixtures/s1/runs/pass.run.jsonl`, as read.
    fn header() -> hbs_record::Header {
        const PASS: &str = include_str!("../../../fixtures/s1/runs/pass.run.jsonl");
        let first = PASS.lines().next().unwrap_or_default();
        match hbs_wire::record::decode_line(first, &hbs_schema::UnitTable::product()) {
            Ok(read) => match read.value.body {
                EventBody::Header(header) => header,
                other => panic!("a record starts with its header: {other:?}"),
            },
            Err(error) => panic!("{error:?}: {first}"),
        }
    }

    /// Contract 59, 8: the header says who started the run as the start said it, a value this
    /// version reads or one kept as its text, and nothing for a start that said nothing. The
    /// slips: the engine that checks or changes the value, drops a text it does not read, or
    /// writes someone for a start without the member.
    #[test]
    fn the_header_says_who_started_the_run_as_the_start_said_it() {
        let by = StartedBy::Agent {
            agent: AgentName::Copilot,
            approval: AgentApproval::WithoutApproval,
        };
        for (requested, written) in [
            (None, None),
            (Some(Known::Known(by)), Some(StartedByRecord::Read(by))),
            (
                Some(Known::Unrecognized("the member as received".to_owned())),
                Some(StartedByRecord::Unrecognized(
                    "the member as received".to_owned(),
                )),
            ),
        ] {
            let mut marked = header();
            RunBridge::default()
                .with_started_by(requested.clone())
                .mark_started_by(&mut marked);
            assert_eq!(
                marked,
                hbs_record::Header {
                    started_by: written,
                    ..header()
                },
                "{requested:?}"
            );
        }
    }
}
