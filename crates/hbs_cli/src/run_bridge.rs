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
    Rejected { error: CliError, message: String },
    Progress(Vec<Frame>),
    Finished(control::Finished),
    Diagnostic(Vec<u8>),
    DiagnosticFailed,
    Debug(Box<control::DebugChanged>),
    DebugReply(hbs_rpc::Id, DebugReply),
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

    /// Called only after the record accepted a line. Stack depth has the engine/record bound.
    pub(crate) fn recorded(&self, body: &EventBody) {
        let mut state = self.state();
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
