//! Live debugger decisions belong to the run that will dispatch the next call.
use crate::run::{Context, Run, Stage, unexpected};
use crate::walk::Owner;
use crate::{Effect, EngineError, SessionControl};
use hbs_schema::{ClockName, Nanos, StepRef};
use std::{collections::HashSet, sync::Arc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebugAction {
    Continue,
    StepIn,
    StepOver,
    StepOut,
    Pause,
    Stop,
    KeepPaused,
    ReplaceBreakpoints(Vec<StepRef>),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugPhase {
    Running,
    AtBreakpoint,
    Paused,
    AtFailure,
    StopRequested,
    Ended,
}

impl DebugPhase {
    /// Phase admission precedes the token, session and outstanding-call checks.
    pub fn allows(self, action: &DebugAction) -> bool {
        use DebugAction as A;
        match self {
            Self::Ended => false,
            Self::StopRequested => matches!(action, A::Stop),
            Self::Running => matches!(action, A::Pause | A::Stop | A::ReplaceBreakpoints(_)),
            Self::AtBreakpoint | Self::AtFailure | Self::Paused => !matches!(action, A::Pause),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugPosition {
    pub token: u64,
    pub state: DebugPhase,
    pub step: Option<StepRef>,
    pub at: Nanos,
    pub clock: ClockName,
    pub until: Option<Nanos>,
}

#[derive(Clone, Debug)]
pub(crate) struct Site {
    pub(crate) owner: Owner,
    /// Only actual step/group frames, with their round-specific references.
    pub(crate) parents: Vec<StepRef>,
    pub(crate) step: StepRef,
}

#[derive(Clone, Debug)]
enum Goal {
    Continue,
    Inside,
    Over(Site),
    Out(Site),
}
impl Goal {
    fn reached(&self, next: &Site) -> bool {
        match self {
            Self::Continue => false,
            Self::Inside => true,
            Self::Over(from) => from.owner != next.owner || !next.parents.contains(&from.step),
            Self::Out(from) => {
                from.owner != next.owner
                    || from
                        .parents
                        .last()
                        .is_some_and(|frame| !next.parents.contains(frame))
            }
        }
    }
}

/// UXR-C4: what stopped a halt at a failure, as the walk knew it when it halted: the cause, the
/// line that stopped it when the walk knew one, and the verdict lines that noted the stop.
#[derive(Clone, Debug)]
pub(crate) struct FailureStop {
    pub(crate) cause: crate::StopCause,
    pub(crate) step: Option<StepRef>,
    pub(crate) lines: Vec<StepRef>,
}

#[derive(Clone, Debug)]
pub(crate) struct Debugger {
    places: Arc<HashSet<StepRef>>,
    breaks: Arc<HashSet<StepRef>>,
    goal: Goal,
    pub(crate) pause_on_failure: bool,
    pub(crate) site: Option<Site>,
    pub(crate) phase: DebugPhase,
    pub(crate) token: u64,
    pub(crate) instant: Nanos,
    skip_once: bool,
    pub(crate) before: bool,
    /// What stopped the halt at a failure the debugger holds now (UXR-C4); `None` at any other
    /// position.
    pub(crate) failure: Option<FailureStop>,
}

fn reject(detail: &str) -> EngineError {
    EngineError::DebugRejected {
        detail: detail.to_owned(),
    }
}

impl Debugger {
    pub(crate) fn new(
        places: HashSet<StepRef>,
        breaks: Vec<StepRef>,
        on_failure: bool,
    ) -> Result<Self, EngineError> {
        let mut debugger = Self {
            places: Arc::new(places),
            breaks: Arc::default(),
            goal: Goal::Continue,
            pause_on_failure: on_failure,
            site: None,
            phase: DebugPhase::Running,
            token: 1,
            instant: Nanos(0),
            skip_once: false,
            before: false,
            failure: None,
        };
        debugger.set_breaks(breaks)?;
        Ok(debugger)
    }
    fn set_breaks(&mut self, breaks: Vec<StepRef>) -> Result<(), EngineError> {
        if breaks.len() > 4096 {
            return Err(reject("breakpoint_limit"));
        }
        let mut valid = HashSet::new();
        for step in breaks {
            if !self.places.contains(&step) || !valid.insert(step) {
                return Err(reject("breakpoint_unresolved"));
            }
        }
        self.breaks = Arc::new(valid);
        Ok(())
    }
    pub(crate) fn change(&mut self, phase: DebugPhase, now: Nanos) -> Result<(), EngineError> {
        self.token = self
            .token
            .checked_add(1)
            .ok_or_else(|| unexpected("debug token exhausted"))?;
        self.phase = phase;
        self.instant = now;
        // A new position: the cause of the halt before it is not its own (the walk sets the cause
        // of a halt at a failure after this change).
        self.failure = None;
        Ok(())
    }
    pub(crate) fn visit(
        &mut self,
        plan: &StepRef,
        site: Site,
        now: Nanos,
    ) -> Result<bool, EngineError> {
        self.before = false;
        if std::mem::take(&mut self.skip_once)
            && self
                .site
                .as_ref()
                .is_some_and(|s| s.step == site.step && s.owner == site.owner)
        {
            return Ok(false);
        }
        let reached = self.goal.reached(&site);
        self.site = Some(site);
        let phase = if self.breaks.contains(plan) {
            DebugPhase::AtBreakpoint
        } else if reached {
            DebugPhase::Paused
        } else {
            return Ok(false);
        };
        self.before = true;
        self.goal = Goal::Continue;
        self.change(phase, now)?;
        Ok(true)
    }
}

impl Run {
    pub(crate) fn debug_request(
        &mut self,
        cx: &Context,
        now: Nanos,
        token: u64,
        action: DebugAction,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if (self.safety.is_some()
            || self.emergency.is_some()
            || matches!(&self.stage, Stage::Safing(_)))
            && action != DebugAction::Stop
        {
            return Err(reject("safety_in_progress"));
        }
        let d = self.debug.as_mut().ok_or_else(|| reject("no_debug_run"))?;
        if token != d.token {
            return Err(reject("stale_debug_token"));
        }
        if now < self.now {
            return Err(unexpected("debug control time moved backwards"));
        }
        if matches!(self.stage, Stage::Unstarted | Stage::Finished) {
            return Err(reject("debug_run_ended"));
        }
        let held = self.control.paused;
        let phase = d.phase;
        if !phase.allows(&action) {
            return Err(reject("invalid_debug_state"));
        }
        let control = match action {
            DebugAction::ReplaceBreakpoints(breaks) => {
                d.set_breaks(breaks)?;
                None
            }
            DebugAction::Stop => Some(SessionControl::Stop),
            DebugAction::Pause if !held && !self.control.pause_requested => {
                Some(SessionControl::Pause)
            }
            DebugAction::KeepPaused
                if held && self.session.as_ref().is_some_and(|s| s.pause_at.is_some()) =>
            {
                Some(SessionControl::KeepPaused)
            }
            DebugAction::Continue
            | DebugAction::StepIn
            | DebugAction::StepOver
            | DebugAction::StepOut
                if held =>
            {
                if self.manual.is_some() {
                    return Err(reject("manual_pending"));
                }
                let goal = match (&action, d.site.as_ref()) {
                    (DebugAction::Continue, _) => Goal::Continue,
                    (DebugAction::StepOver, Some(site)) => Goal::Over(site.clone()),
                    (DebugAction::StepOut, Some(site)) => Goal::Out(site.clone()),
                    _ => Goal::Inside,
                };
                d.goal = goal;
                d.skip_once = d.before;
                Some(SessionControl::Resume)
            }
            _ => return Err(reject("invalid_debug_state")),
        };
        let next = match control {
            Some(SessionControl::Stop) => DebugPhase::StopRequested,
            Some(SessionControl::Resume) => DebugPhase::Running,
            _ => phase,
        };
        self.now = now;
        d.change(next, now)?;
        if let Some(control) = control {
            self.control(cx, control, out)?;
        }
        self.advance(cx, out)
    }
    pub(crate) fn observe_debug(&mut self, previous_paused: bool) -> Result<(), EngineError> {
        let Some(d) = &mut self.debug else {
            return Ok(());
        };
        let phase = if matches!(self.stage, Stage::Finished) {
            DebugPhase::Ended
        } else if self.control.stops != 0 || self.safety.is_some() || self.control.simulator_safety
        {
            DebugPhase::StopRequested
        } else if self.control.paused && d.phase == DebugPhase::Running {
            DebugPhase::Paused
        } else if !self.control.paused
            && previous_paused
            && matches!(
                d.phase,
                DebugPhase::Paused | DebugPhase::AtBreakpoint | DebugPhase::AtFailure
            )
        {
            DebugPhase::Running
        } else {
            return Ok(());
        };
        if phase != d.phase {
            d.change(phase, self.now)?;
        }
        Ok(())
    }
}
