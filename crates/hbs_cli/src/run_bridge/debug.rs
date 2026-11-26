use super::*;
use control::{DebugChanged, DebugInspection, DebugOperation as Op, DebugState as D};
use hbs_engine::{DebugAction, DebugPhase, Effect, Engine, EngineError};
use hbs_rpc::Id;
use hbs_schema::StepRef;

// F4 of the FX-LIVE review: the engine bounds each list of an inspection by the bound the wire
// refuses past; the two may not part.
const _: () = assert!(hbs_engine::INSPECTION_ENTRIES_MAX == control::INSPECTION_ENTRIES_MAX);

/// Whether a debugger holds the run: at a breakpoint, paused or at a failure (FX-ASK3 F5). The one
/// judgment of the simulation session (its idle loop, the end of a person's asking) and the bench
/// drive (the end of a person's asking): a halt state either holds the run or does not, and the
/// match names each, so a new one is decided here for both.
pub(crate) fn debugger_holds(engine: &Engine) -> bool {
    engine.debug_position().is_some_and(|p| match p.state {
        DebugPhase::AtBreakpoint | DebugPhase::Paused | DebugPhase::AtFailure => true,
        DebugPhase::Running | DebugPhase::StopRequested | DebugPhase::Ended => false,
    })
}

#[derive(Default)]
pub(super) struct State {
    latest: Option<Box<DebugChanged>>,
    token: Option<u64>,
    /// The inspection the client was last given for the halt at `token` (FX-LIVE fix round 1):
    /// `None` when the token is not a halt or the start did not ask for it.
    shown: Option<control::Inspection>,
    /// The halt's inspection again, not yet sent: what the engine holds changed at the halt.
    again: Option<Box<DebugInspection>>,
    pending: Option<(Id, u64, DebugAction)>,
    reply: Option<(Id, super::DebugReply)>,
}
impl State {
    pub(super) fn next(&mut self) -> Option<Update> {
        if let Some((id, result)) = self.reply.take() {
            return Some(Update::DebugReply(id, result));
        }
        if let Some(latest) = self.latest.take() {
            return Some(Update::Debug(latest));
        }
        self.again.take().map(Update::Inspection)
    }
    pub(super) fn close(&mut self) {
        if let Some((id, _, _)) = self.pending.take() {
            self.reply = Some((
                id,
                Err((control::ErrorKind::InvalidRequest, "debug_run_ended".into())),
            ));
        }
    }
}

impl RunBridge {
    pub(crate) fn configured(config: Option<(Vec<StepRef>, bool)>) -> Self {
        Self {
            debug_config: config,
            ..Self::default()
        }
    }
    pub(crate) fn mark_debug(&self, header: &mut hbs_record::Header) {
        if self.debug_config.is_some() {
            header
                .flags
                .push(hbs_record::RunFlag::Debug.as_str().to_owned());
        }
    }
    pub(crate) fn check_debug(&self, plan: &hbs_plan::RunnablePlan) -> Result<(), EngineError> {
        if let Some((values, _)) = &self.debug_config {
            Engine::check_debug_plan(plan, values)?;
        }
        Ok(())
    }
    pub(crate) fn configure_debug(&self, engine: &mut Engine) -> Result<(), EngineError> {
        if let Some((values, on_failure)) = &self.debug_config {
            engine.configure_debug(values.clone(), *on_failure)?;
        }
        Ok(())
    }
    pub(crate) fn request_debug(
        &self,
        id: Id,
        request: control::DebugControl,
    ) -> Result<(), (control::ErrorKind, String)> {
        use control::ErrorKind::{Busy, InvalidRequest};
        let mut s = self.state();
        if self.debug_config.is_none()
            || s.completed
            || s.identity
                .as_ref()
                .is_none_or(|started| started.run != request.run)
        {
            return Err((InvalidRequest, "no_debug_run".into()));
        }
        if s.debug.token != Some(request.token) {
            return Err((InvalidRequest, "stale_debug_token".into()));
        }
        if s.debug.pending.is_some() || s.debug.reply.is_some() || s.signals.len() >= SIGNALS_MAX {
            return Err((Busy, "debug_control_pending".into()));
        }
        let action = match request.operation {
            Known::Known(op) => match op {
                Op::Continue => DebugAction::Continue,
                Op::StepIn => DebugAction::StepIn,
                Op::StepOut => DebugAction::StepOut,
                Op::StepOver => DebugAction::StepOver,
                Op::Stop => DebugAction::Stop,
                Op::Pause => DebugAction::Pause,
                Op::KeepPaused => DebugAction::KeepPaused,
                Op::ReplaceBreakpoints => DebugAction::ReplaceBreakpoints(
                    request
                        .breakpoints
                        .ok_or_else(|| (InvalidRequest, "missing_breakpoints".into()))?,
                ),
            },
            Known::Unrecognized(raw) => return Err((control::ErrorKind::Unsupported, raw)),
        };
        s.debug.pending = Some((id, request.token, action));
        s.signals.push_back(Signal::Debug);
        drop(s);
        self.to_run.wake();
        Ok(())
    }
    pub(super) fn apply_debug(
        &self,
        now: Nanos,
        engine: &mut Engine,
    ) -> Result<Vec<Effect>, EngineError> {
        let Some((id, token, action)) = self.state().debug.pending.take() else {
            return Ok(Vec::new());
        };
        let (reply, effects) = match engine.handle(Input::Debug {
            now,
            token,
            action: Box::new(action),
        }) {
            Ok(effects) => (Ok(()), Ok(effects)),
            Err(EngineError::DebugRejected { detail }) => (
                Err((control::ErrorKind::InvalidRequest, detail)),
                Ok(Vec::new()),
            ),
            Err(error) => (
                Err((control::ErrorKind::OutcomeUnknown, "engine_error".into())),
                Err(error),
            ),
        };
        self.state().debug.reply = Some((id, reply));
        self.to_owner.wake();
        effects
    }
    /// The engine's debug position, sent once per token. A start that asked for it
    /// (`"inspect":true`, FX-LIVE) gets with each halt what the engine holds there
    /// ([`Engine::inspection`]); the engine reads nothing for it. While the run is held at that
    /// token, what the engine holds can change (a person's manual call or read at the halt): the
    /// changed inspection goes again at the same token (`run.debug_inspection`, fix round 1), or
    /// replaces the halt's own when its observation is not sent yet.
    pub(crate) fn observed(&self, engine: &Engine) -> Result<(), EngineError> {
        let Some(p) = engine.debug_position() else {
            return Ok(());
        };
        let mut s = self.state();
        let Some(identity) = s.identity.as_ref() else {
            return Ok(());
        };
        if s.debug.token == Some(p.token) {
            if s.debug.shown.is_none() {
                return Ok(());
            }
            let Some(now) = engine.inspection()?.map(inspected) else {
                return Ok(());
            };
            if s.debug.shown.as_ref() == Some(&now) {
                return Ok(());
            }
            s.debug.shown = Some(now.clone());
            if let Some(latest) = &mut s.debug.latest {
                latest.inspection = Some(now);
                return Ok(());
            }
            let Some(run) = s.identity.as_ref().map(|started| started.run.clone()) else {
                return Ok(());
            };
            s.debug.again = Some(Box::new(DebugInspection {
                run,
                token: p.token,
                inspection: now,
            }));
            drop(s);
            self.to_owner.wake();
            return Ok(());
        }
        let phase = match p.state {
            DebugPhase::Running => D::Running,
            DebugPhase::AtBreakpoint => D::AtBreakpoint,
            DebugPhase::Paused => D::Paused,
            DebugPhase::AtFailure => D::AtFailure,
            DebugPhase::StopRequested => D::StopRequested,
            DebugPhase::Ended => D::Ended,
        };
        let inspection = if self.inspect && phase.is_halt() {
            engine.inspection()?.map(inspected)
        } else {
            None
        };
        let changed = DebugChanged {
            run: identity.run.clone(),
            target: identity.target.clone(),
            token: p.token,
            state: Known::Known(phase),
            frames: s.last_frames.clone(),
            step: p.step,
            at: Some((Known::Known(p.clock), p.at)),
            until: p.until,
            inspection,
        };
        s.debug.token = Some(changed.token);
        // A new position: what was shown of the halt before it, and its inspection not yet sent
        // again, are of a token that is no longer the run's.
        s.debug.shown.clone_from(&changed.inspection);
        s.debug.again = None;
        s.debug.latest = Some(Box::new(changed));
        drop(s);
        self.to_owner.wake();
        Ok(())
    }

    /// The bridge of a debug start that asked for the inspection of each halt (FX-LIVE).
    pub(crate) fn with_inspection(mut self) -> Self {
        self.inspect = true;
        self
    }
}

/// The engine's inspection as the control channel carries it (`hbs_wire.md`, FX-LIVE): each
/// holding's kind and members, the target's last `state` read as a monitor reading of the run's
/// source, the observers' modes; the counts past the bound as they are.
fn inspected(i: hbs_engine::Inspection) -> control::Inspection {
    use hbs_engine::{HeldBy, HeldWhat};
    let text = |name: &hbs_schema::Name| name.as_str().to_owned();
    let held = i
        .held
        .entries
        .iter()
        .map(|entry| {
            use control::HeldKind as K;
            let (kind, role, pair, stream, handle, release) = match &entry.what {
                HeldWhat::Pair {
                    role,
                    pair,
                    release,
                } => (K::Pair, role, Some(pair), None, None, Some(release)),
                HeldWhat::Release { role, release } => {
                    (K::Release, role, None, None, None, Some(release))
                }
                HeldWhat::Handle {
                    handle,
                    role,
                    stream,
                } => (K::Handle, role, None, Some(stream), Some(handle), None),
            };
            control::HeldEntry {
                kind: Known::Known(kind),
                role: text(role),
                pair: pair.map(text),
                stream: stream.map(text),
                handle: handle.map(text),
                release: release.map(text),
                by: Known::Known(match entry.by {
                    HeldBy::Test => control::HeldBy::Test,
                    HeldBy::File => control::HeldBy::File,
                    HeldBy::Manual => control::HeldBy::Manual,
                }),
                step: entry.step.clone(),
            }
        })
        .collect();
    let targets = i
        .targets
        .entries
        .iter()
        .map(|target| control::TargetEntry {
            role: text(&target.role),
            outcome: target.last.as_ref().map(|last| {
                let word = last.outcome.as_str();
                control::ManualCompletion::parse(word)
                    .map_or_else(|| Known::Unrecognized(word.to_owned()), Known::Known)
            }),
            state: target.last.as_ref().and_then(|last| {
                last.state.as_ref().map(|value| {
                    crate::monitor::observed(&target.role, &last.reading, value, i.source)
                })
            }),
        })
        .collect();
    let observers = i
        .observers
        .entries
        .iter()
        .map(|o| control::ObserverEntry {
            mode: Known::Known(o.mode),
            role: text(&o.role),
            reading: text(&o.reading),
            step: o.step.clone(),
            from: o.from,
        })
        .collect();
    control::Inspection {
        held,
        held_omitted: i.held.omitted,
        targets,
        targets_omitted: i.targets.omitted,
        observers,
        observers_omitted: i.observers.omitted,
    }
}
