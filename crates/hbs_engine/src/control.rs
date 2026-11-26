//! Explicit control at command boundaries. No independent host timer grants authority.

use crate::run::{Context, Pending, Run, Stage, unexpected};
use crate::session::{after, duration_deadline, reason};
use crate::{Effect, EngineError, SafetyEffect, SessionControl};
use hbs_record::{
    ArmEvent, ArmState, EventBody, Flow, NotRunReason, PauseAction, PauseEvent, RevocationReason,
    RunEndEvent, StopEvent, StopKind,
};
use hbs_schema::{Nanos, StepRef};

#[derive(Clone, Debug, Default)]
pub(crate) struct Control {
    pub(crate) stops: u8,
    pub(crate) pause_requested: bool,
    pub(crate) paused: bool,
    pub(crate) simulator_safety: bool,
    pub(crate) cancel_at: Option<Nanos>,
    /// The last of a person's stops the engine accepted and recorded (record version 2).
    pub(crate) person: Option<StopKind>,
    /// The end of the run that came first, while the walk had selected tests to go (record
    /// version 2, FX-ENG4): each selected test the walk does not enter is a `not_run` line with
    /// it. `None` while the run goes on to the end of its plan.
    pub(crate) unrun: Option<NotRunReason>,
    /// When the engine accepted that end, on its clock (FX-END): the time of its `run_end` line.
    pub(crate) ended_at: Option<Nanos>,
    /// The `run_end` line of that end was written (FX-END): it is written once.
    pub(crate) end_said: bool,
    /// The ends accepted after the run's end, each once, with the time the engine accepted it,
    /// till [`say_end`] weighs them (FX-ENG5).
    later: Vec<(NotRunReason, Nanos)>,
    /// The later ends [`say_end`] weighed: said, or found nothing left to skip. The same end is
    /// weighed once.
    weighed: Vec<NotRunReason>,
    /// The end whose cut leaves the judging lines of the part the walk stands in unrun (FX-ENG5):
    /// the run's end, or a later end that came while the walk went on (it cut what the first end
    /// left running, a person's first stop the cleanup). `None` while the run goes on.
    pub(crate) cutting: Option<NotRunReason>,
}

impl Control {
    /// The run ends for `reason`, accepted at `now`. The first end is the run's end: the tests it
    /// leaves unrun are said unrun because of that one. A later end is kept, once, for
    /// [`say_end`] to weigh (FX-ENG5): it has its `run_end` line when it skips what the walk had
    /// left to do. Gives the run's end.
    pub(crate) fn end(&mut self, reason: NotRunReason, now: Nanos) -> NotRunReason {
        match self.unrun {
            None => {
                self.unrun = Some(reason);
                self.ended_at = Some(now);
                self.cutting = Some(reason);
                reason
            }
            Some(first) => {
                let known = first == reason
                    || self.weighed.contains(&reason)
                    || self.later.iter().any(|(later, _)| *later == reason);
                if !known {
                    self.later.push((reason, now));
                }
                first
            }
        }
    }
}

/// The `run_end` line of the run's end (record version 3, FX-END, FR judgment 96 on the FX-ENG4
/// request 1), once, for an end without a line of its own (a person's stop, a lost control side
/// and a lost port have theirs): its reason, where the walk stands (the place a person's stop
/// is said at, [`crate::walk::stop_step`]; none outside the walk), the time the engine accepted
/// it, and the record's clock. It is written before the walk leaves the scopes the end cut, so
/// the fold finds the test it cut open.
///
/// Then the later ends (FR judgment 96 on the FX-END request 3a, FX-ENG5), each weighed once:
/// one that came while the walk `goes_on` (the run's end let it go on: a person's first stop and
/// a control loss in a cleanup run the cleanup) skips what the walk had left, so it cuts the walk
/// ([`Control::cutting`]) and, without a line of its own, has its `run_end` line in the same
/// shape. One that came after the walk was cut or over (the safety sequence of an earlier end
/// under way) skips nothing and has no line.
pub(crate) fn say_end(
    control: &mut Control,
    walk: Option<&crate::walk::Walk>,
    goes_on: bool,
    cx: &Context,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let place = |walk: Option<&crate::walk::Walk>| match walk {
        Some(walk) => crate::walk::stop_step(walk, cx),
        None => Ok(None),
    };
    if let (Some(reason), Some(at)) = (control.unrun, control.ended_at)
        && !control.end_said
        && !reason.has_own_line()
    {
        control.end_said = true;
        out.push(run_end(reason, place(walk)?, at, cx));
    }
    for (reason, at) in std::mem::take(&mut control.later) {
        control.weighed.push(reason);
        if !goes_on {
            continue;
        }
        control.cutting = Some(reason);
        if !reason.has_own_line() {
            out.push(run_end(reason, place(walk)?, at, cx));
        }
    }
    Ok(())
}

fn run_end(reason: NotRunReason, step: Option<StepRef>, at: Nanos, cx: &Context) -> Effect {
    Effect::Record(EventBody::RunEnd(RunEndEvent {
        reason,
        step,
        at,
        clock: cx.clock(),
    }))
}

/// The end of a run whose session limit expired: the pause limit or the idle limit.
pub(crate) fn expired(why: RevocationReason) -> NotRunReason {
    match why {
        RevocationReason::PauseExpired => NotRunReason::PauseExpired,
        RevocationReason::IdleExpired => NotRunReason::IdleExpired,
        RevocationReason::FingerprintChanged
        | RevocationReason::SafetyRequested
        | RevocationReason::ConnectionLost
        | RevocationReason::AdapterRestarted
        | RevocationReason::Suspended => NotRunReason::RunError,
    }
}

impl Run {
    pub(crate) fn control(
        &mut self,
        cx: &Context,
        request: SessionControl,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if self.expire_session(cx, out) {
            return Ok(());
        }
        match request {
            SessionControl::Stop => {
                if let Some(arming) = self.session.as_mut().and_then(|s| s.arming.as_mut()) {
                    arming.fail(reason("arming_interrupted", "stop requested during arming"));
                }
                self.control.stops = self.control.stops.saturating_add(1);
                self.control.paused = false;
                self.control.pause_requested = false;
                if self.control.stops > 1 {
                    self.emergency = Some(reason("safety_requested", "second stop"));
                    self.emergency_end = Some(NotRunReason::Stopped);
                }
                // The record says the stop the engine accepted, first or second, and where it
                // found the run (record version 2, FR judgment D-1). A stop beyond the second
                // changes nothing more and is not a line of its own.
                let kind = match self.control.stops {
                    1 => Some(StopKind::Stop),
                    2 => Some(StopKind::SecondStop),
                    _ => None,
                };
                if let Some(kind) = kind {
                    let step = match &self.stage {
                        Stage::Walking(walk) => crate::walk::stop_step(walk, cx)?,
                        _ => None,
                    };
                    out.push(Effect::Record(EventBody::Stop(StopEvent {
                        kind,
                        step,
                        at: self.now,
                        clock: cx.clock(),
                    })));
                    self.control.person = Some(kind);
                    self.control.end(NotRunReason::Stopped, self.now);
                }
                // A person line's wait is withdrawn as a wait is (FX-ASK1): a stop does not wait
                // for a person's answer.
                if matches!(self.pending, Pending::Wait { .. } | Pending::Person { .. }) {
                    self.pending = Pending::Nothing;
                }
            }
            SessionControl::Safety => {
                self.control.end(NotRunReason::SafetyRequested, self.now);
                self.emergency = Some(reason("safety_requested", "explicit safety request"));
                self.emergency_end = Some(NotRunReason::SafetyRequested);
            }
            SessionControl::Pause => {
                if self.control.paused || self.control.pause_requested {
                    return Err(unexpected("pause already requested"));
                }
                self.control.pause_requested = true;
                if matches!(self.pending, Pending::Wait { .. } | Pending::Person { .. }) {
                    self.pending = Pending::Nothing;
                }
            }
            SessionControl::Resume => {
                if self.manual.is_some() {
                    return Err(unexpected("a manual request is outstanding"));
                }
                if !self.control.paused {
                    return Err(unexpected("the run is not paused"));
                }
                self.control.paused = false;
                self.control.pause_requested = false;
                if let Some(session) = &mut self.session {
                    session.pause_at = None;
                }
                if matches!(self.pending, Pending::Wait { .. } | Pending::Person { .. }) {
                    self.pending = Pending::Nothing;
                }
                out.push(Effect::Record(EventBody::Pause(PauseEvent {
                    action: PauseAction::Resumed,
                    at: self.now,
                    clock: cx.clock(),
                    until: None,
                })));
            }
            SessionControl::KeepArmed => {
                let now = self.now;
                let session = self.session_mut()?;
                if !session.armed() || session.idle_at.is_some_and(|at| now >= at) {
                    return Err(unexpected("keep cannot revive expired or absent arming"));
                }
                if session.idle_at.is_some() {
                    session.idle_at = Some(duration_deadline(
                        now,
                        cx.dut.idle_limit.as_ref(),
                        crate::IDLE_LIMIT_MS,
                    )?);
                }
                out.push(Effect::Record(EventBody::Arm(ArmEvent {
                    state: ArmState::Kept,
                    reason: None,
                    at: now,
                    clock: cx.clock(),
                })));
                if let Some(at) = [session.idle_at, session.kick_at, session.pause_at]
                    .into_iter()
                    .flatten()
                    .min()
                {
                    out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
                }
            }
            SessionControl::KeepPaused => {
                if !self.control.paused {
                    return Err(unexpected("keep requires an existing pause"));
                }
                let now = self.now;
                let session = self.session_mut()?;
                if session.pause_at.is_none_or(|at| now >= at) {
                    return Err(unexpected("keep cannot revive an expired pause"));
                }
                session.pause_at = Some(duration_deadline(
                    now,
                    cx.dut.pause_limit.as_ref(),
                    crate::PAUSE_LIMIT_MS,
                )?);
                out.push(Effect::Record(EventBody::Pause(PauseEvent {
                    action: PauseAction::Kept,
                    at: now,
                    clock: cx.clock(),
                    until: session.pause_at,
                })));
                if let Some(at) = session.pause_at {
                    out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
                }
            }
        }
        Ok(())
    }

    /// Ends a pause, or a pause still to take effect, without a person's Resume: the control
    /// side is gone (a control loss in a cleanup). A pause that took effect gets its `resumed`
    /// line, so that the record does not show the cleanup going on inside a pause.
    pub(crate) fn end_pause(&mut self, cx: &Context, out: &mut Vec<Effect>) {
        let was_paused = self.control.paused;
        self.control.paused = false;
        self.control.pause_requested = false;
        if let Some(session) = &mut self.session {
            session.pause_at = None;
        }
        // An outstanding wait (a teardown `wait`, or a watch sample asked while paused) stays
        // outstanding: its answer continues the walk.
        if was_paused {
            out.push(Effect::Record(EventBody::Pause(PauseEvent {
                action: PauseAction::Resumed,
                at: self.now,
                clock: cx.clock(),
                until: None,
            })));
        }
    }

    pub(crate) fn expire_session(&mut self, cx: &Context, out: &mut Vec<Effect>) -> bool {
        let Some(session) = &mut self.session else {
            return false;
        };
        let why = if session.pause_at.is_some_and(|at| self.now >= at) {
            Some(hbs_record::RevocationReason::PauseExpired)
        } else if session.idle_at.is_some_and(|at| self.now >= at) {
            Some(hbs_record::RevocationReason::IdleExpired)
        } else {
            None
        };
        if let Some(why) = why {
            session.revoke(cx, self.now, why, out);
            self.control.end(expired(why), self.now);
            self.emergency = Some(reason(
                why.as_str(),
                "session duration expired before the next action",
            ));
            self.emergency_end = Some(expired(why));
            true
        } else {
            false
        }
    }

    pub(crate) fn control_boundary(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if self.control.simulator_safety {
            self.cut_walk(cx, Flow::StoppedOnError, self.now, out)?;
            self.stage = Stage::Safing(self.safing(cx));
            self.control.simulator_safety = false;
            self.control.cancel_at = None;
        }
        if self.control.pause_requested && !self.control.paused {
            self.control.paused = true;
            if let Stage::Walking(walk) = &mut self.stage {
                crate::walk::pause_windows(cx, walk, &mut self.slots, self.now, out)?;
            }
            let until = match &mut self.session {
                Some(session) => {
                    session.pause_at = Some(duration_deadline(
                        self.now,
                        cx.dut.pause_limit.as_ref(),
                        crate::PAUSE_LIMIT_MS,
                    )?);
                    session.pause_at
                }
                None => None,
            };
            out.push(Effect::Record(EventBody::Pause(PauseEvent {
                action: PauseAction::Paused,
                at: self.now,
                clock: cx.clock(),
                until,
            })));
            if let Some(at) = until {
                out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
            }
        }
        Ok(())
    }

    /// The run ends before its plan does (FR judgment D-1, widened by FX-ENG4): the walk leaves
    /// every scope it has open with `flow`, then each selected test it did not enter is a
    /// `not_run` line with the end that came first. Before the walk began (while the simulator
    /// stores the first safe plans) that is every selected test. After the walk, nothing. The
    /// judging lines of the part the walk stands in that do not run are not evaluated for the end
    /// that cuts it (FX-ENG5, [`crate::walk::leave_all`]).
    pub(crate) fn cut_walk(
        &mut self,
        cx: &Context,
        flow: Flow,
        now: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        // The end's own line first, where the walk stands, before the scopes it cut are left.
        self.say_end(cx, out)?;
        let before;
        let unentered = match &self.stage {
            Stage::Walking(walk) => {
                crate::walk::leave_all(
                    walk,
                    cx,
                    flow,
                    self.control.unrun,
                    self.control.cutting,
                    now,
                    out,
                )?;
                walk
            }
            Stage::SafePlans { .. } => {
                before = crate::walk::Walk::new();
                &before
            }
            _ => return Ok(()),
        };
        match self.control.unrun {
            Some(reason) => crate::walk::unrun(unentered, cx, now, reason, out),
            None => Ok(()),
        }
    }

    /// The `run_end` line of the run's end, if it has none yet, and of the later ends ([`say_end`]):
    /// where the walk stands. Not before the run started (it has no record yet) and not after it
    /// finished. The walk goes on while it walks and no safety sequence is under way to cut it
    /// (the session's ladder, the simulator's cut at the next boundary).
    pub(crate) fn say_end(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let walk = match &self.stage {
            Stage::Walking(walk) => Some(walk),
            Stage::SafePlans { .. } | Stage::Safing(_) => None,
            Stage::Unstarted | Stage::Finished => return Ok(()),
        };
        let goes_on = walk.is_some() && self.safety.is_none() && !self.control.simulator_safety;
        say_end(&mut self.control, walk, goes_on, cx, out)
    }

    pub(crate) fn simulator_safety(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        self.control.stops = 2;
        self.control.paused = false;
        self.control.pause_requested = false;
        if matches!(self.stage, Stage::Safing(_)) {
            return Ok(());
        }
        self.control.simulator_safety = true;
        if let Some(deferred) = self.sim_deferred.take() {
            out.push(Effect::Record(deferred.line.lost(
                self.now,
                None,
                cx.clock(),
                hbs_record::LineOutcome::NotSent,
                reason(
                    "interrupted",
                    "safety interrupted release-plan authorization",
                ),
            )));
        }
        if let Pending::Call { serial, sent, .. } = &self.pending {
            let at = after(*sent, cx.config.call_deadline_ms)?;
            self.control.cancel_at = Some(at);
            out.push(Effect::Safety(SafetyEffect::CancelSimulator {
                serial: *serial,
            }));
            out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
        } else if let Pending::Subscribe { sent, .. } | Pending::Mark { sent, .. } = &self.pending {
            let at = after(*sent, cx.config.call_deadline_ms)?;
            self.control.cancel_at = Some(at);
            out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
        } else if matches!(self.pending, Pending::SafePlan { .. }) {
            let at = after(self.now, cx.config.call_deadline_ms)?;
            self.control.cancel_at = Some(at);
            out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
        } else if matches!(self.pending, Pending::Wait { .. } | Pending::Person { .. }) {
            self.pending = Pending::Nothing;
        }
        Ok(())
    }
}
