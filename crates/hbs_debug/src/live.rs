use std::{
    collections::{BTreeSet, VecDeque},
    sync::Arc,
};

use hbs_plan::{Plan, SlotKey};

use crate::*;

#[derive(Debug)]
enum Activity {
    Started(Arc<LiveEvent>),
    Between {
        started: Arc<LiveEvent>,
        finished: Arc<LiveEvent>,
    },
    Unlocated(Arc<LiveEvent>),
}

/// State owned only by Session<Live>. No clocks, IO, editor revisions or row breakpoints.
#[derive(Debug)]
pub struct Live {
    job_id: String,
    known_slots: BTreeSet<SlotKey>,
    snapshot: Option<LiveSnapshot>,
    terminal: Option<TerminalObservation>,
    sent_breakpoints: SlotBreakpoints,
    events: VecDeque<Arc<LiveEvent>>,
    after_seq: Number,
    dropped_events: u64,
    activity: Option<Activity>,
    last_control: Option<ControlRecord>,
    last_progress_pause: Option<Number>,
    pause_request: Option<ControlRequest>,
    request_counter: u64,
}

impl Session {
    /// Caller provides the plan made from the CSV execution copy, the started job ID,
    /// and the exact initial breakpoint set it sent. Capability gating belongs to D6/IO.
    pub fn start_live(
        plan: Arc<Plan>,
        job_id: String,
        initial_breakpoints: &SlotBreakpoints,
    ) -> Result<Session<Live>, LiveError> {
        if job_id.is_empty() {
            return Err(LiveError::EmptyJobId);
        }
        crate::index::Index::build(&plan).map_err(LiveError::InvalidPlan)?;
        let known_slots = plan.order.known_slots.iter().copied().collect();
        Ok(Session {
            plan,
            backend: Live {
                job_id,
                known_slots,
                snapshot: None,
                terminal: None,
                sent_breakpoints: initial_breakpoints.clone(),
                events: VecDeque::new(),
                // HC-235: a new job's event stream starts after cursor 0, at event 1.
                after_seq: Number::new(0),
                dropped_events: 0,
                activity: None,
                last_control: None,
                last_progress_pause: None,
                pause_request: None,
                request_counter: 0,
            },
        })
    }
}

impl Session<Live> {
    pub fn mode(&self) -> Mode {
        Mode::Live
    }
    pub fn progress_unit(&self) -> ProgressUnit {
        ProgressUnit::SlotBoundary
    }
    pub fn job_id(&self) -> &str {
        &self.backend.job_id
    }
    pub fn snapshot(&self) -> Option<&LiveSnapshot> {
        self.backend.snapshot.as_ref()
    }
    pub fn terminal(&self) -> Option<&TerminalObservation> {
        self.backend.terminal.as_ref()
    }
    pub fn last_control(&self) -> Option<&ControlRecord> {
        self.backend.last_control.as_ref()
    }
    pub fn after_seq(&self) -> &Number {
        &self.backend.after_seq
    }
    pub fn dropped_events(&self) -> u64 {
        self.backend.dropped_events
    }
    pub fn events(&self) -> impl ExactSizeIterator<Item = &LiveEvent> {
        self.backend.events.iter().map(Arc::as_ref)
    }

    pub fn state(&self) -> SessionState {
        if self.terminal().is_some() {
            return SessionState::Stopped;
        }
        match self.snapshot().and_then(|snapshot| snapshot.state.as_ref()) {
            Some(LiveState::Running) => SessionState::Running,
            Some(LiveState::Paused) => SessionState::Paused,
            _ => SessionState::Unknown,
        }
    }

    fn slot_location(&self, slot: &ObservedSlot, phase: LivePhase) -> Location {
        match slot
            .key()
            .filter(|key| self.backend.known_slots.contains(key))
        {
            Some(key) => match phase {
                LivePhase::Paused => Location::SlotBoundary(key),
                LivePhase::Running => Location::RunningSlot(key),
            },
            None => Location::SlotOutsidePlan { phase },
        }
    }

    pub fn position(&self) -> LivePosition<'_> {
        let (location, evidence) = if let Some(terminal) = self.terminal() {
            (Location::JobEnd, LiveEvidence::Terminal(terminal))
        } else if let Some(snapshot) = self.snapshot() {
            match &snapshot.state {
                Some(LiveState::Paused) => (
                    snapshot
                        .next_slot
                        .as_ref()
                        .map_or(Location::LiveUnknown, |slot| {
                            self.slot_location(slot, LivePhase::Paused)
                        }),
                    LiveEvidence::Snapshot(snapshot),
                ),
                Some(LiveState::Running) => match &self.backend.activity {
                    Some(Activity::Started(event)) => (
                        event.slot.as_ref().map_or(Location::LiveUnknown, |slot| {
                            self.slot_location(slot, LivePhase::Running)
                        }),
                        LiveEvidence::SlotStarted { snapshot, event },
                    ),
                    Some(Activity::Between { started, finished }) => (
                        Location::BetweenSlots,
                        LiveEvidence::SlotFinished {
                            snapshot,
                            started,
                            finished,
                        },
                    ),
                    Some(Activity::Unlocated(event)) => (
                        Location::LiveUnknown,
                        LiveEvidence::UnlocatedEvent { snapshot, event },
                    ),
                    None => (Location::LiveUnknown, LiveEvidence::Snapshot(snapshot)),
                },
                _ => (Location::LiveUnknown, LiveEvidence::Snapshot(snapshot)),
            }
        } else {
            (Location::LiveUnknown, LiveEvidence::AwaitingSnapshot)
        };
        LivePosition {
            source: Source::Live,
            job_id: self.job_id(),
            location,
            evidence,
            contract_notice: LIVE_CONTRACT_NOTICE,
        }
    }

    fn check_job(&self, job_id: &str) -> Result<(), LiveError> {
        if self.job_id() != job_id {
            return Err(LiveError::WrongJob {
                expected: self.job_id().to_owned(),
                received: job_id.to_owned(),
            });
        }
        Ok(())
    }

    /// Apply a full validated observation. Missing fields replace earlier fields with absence.
    /// Events and control acceptance alone never change the observed paused/running state.
    pub fn observe_snapshot(
        &mut self,
        job_id: &str,
        snapshot: LiveSnapshot,
    ) -> Result<(), LiveError> {
        self.check_job(job_id)?;
        if self.terminal().is_some() {
            return Err(LiveError::AlreadyTerminal);
        }
        if let Some(previous) = self.snapshot()
            && snapshot.pause_seq < previous.pause_seq
        {
            return Err(LiveError::PauseSequenceRegressed {
                previous: previous.pause_seq.clone(),
                received: snapshot.pause_seq,
            });
        }
        if let Some(record) = &mut self.backend.last_control {
            let observed = match &record.request.control {
                Control::Continue { pause_seq } | Control::Step { pause_seq, .. } => {
                    snapshot.state == Some(LiveState::Running) || snapshot.pause_seq > *pause_seq
                }
                Control::Pause => {
                    snapshot.state == Some(LiveState::Paused)
                        || (snapshot.state == Some(LiveState::Running)
                            && snapshot.pending_stop.is_some())
                }
                Control::SetBreakpoints(_) => {
                    snapshot.breakpoints.is_some()
                        && matches!(snapshot.state, Some(LiveState::Running | LiveState::Paused))
                }
            };
            record.observed_after_request |= observed;
        }
        if snapshot.state == Some(LiveState::Paused)
            || (snapshot.state == Some(LiveState::Running) && snapshot.pending_stop.is_some())
        {
            self.backend.pause_request = None;
        }
        self.backend.snapshot = Some(snapshot);
        Ok(())
    }

    pub fn observe_terminal(
        &mut self,
        job_id: &str,
        terminal: TerminalObservation,
    ) -> Result<(), LiveError> {
        self.check_job(job_id)?;
        if self.terminal().is_some() {
            return Err(LiveError::AlreadyTerminal);
        }
        self.backend.terminal = Some(terminal);
        Ok(())
    }

    /// Atomic append: a gap/overlap anywhere rejects the batch without cursor/log changes.
    /// The IO client validates within a response; this also protects direct pure callers.
    pub fn observe_events(
        &mut self,
        job_id: &str,
        events: Vec<LiveEvent>,
    ) -> Result<(), LiveError> {
        self.check_job(job_id)?;
        let mut expected = self.after_seq().successor();
        for event in &events {
            if event.seq != expected {
                return Err(LiveError::EventSequence {
                    expected,
                    received: event.seq.clone(),
                });
            }
            expected = event.seq.successor();
        }
        let total = self
            .backend
            .events
            .len()
            .checked_add(events.len())
            .ok_or(LiveError::EventCountOverflow)?;
        let dropped = u64::try_from(total.saturating_sub(LIVE_EVENT_LIMIT))
            .map_err(|_| LiveError::EventCountOverflow)?;
        let dropped_events = self
            .backend
            .dropped_events
            .checked_add(dropped)
            .ok_or(LiveError::EventCountOverflow)?;
        for event in events {
            let event = Arc::new(event);
            match event.kind {
                EventKind::SlotStarted => {
                    self.backend.activity = Some(Activity::Started(event.clone()))
                }
                EventKind::SlotFinished => {
                    self.backend.activity = Some(match &self.backend.activity {
                        Some(Activity::Started(started))
                            if event.slot.is_some() && event.slot == started.slot =>
                        {
                            Activity::Between {
                                started: started.clone(),
                                finished: event.clone(),
                            }
                        }
                        Some(Activity::Started(started)) => Activity::Started(started.clone()),
                        _ => Activity::Unlocated(event.clone()),
                    });
                }
                _ => (),
            }
            self.backend.after_seq = event.seq.clone();
            // Evict before insertion, so retained event count never temporarily exceeds N.
            if self.backend.events.len() == LIVE_EVENT_LIMIT {
                self.backend.events.pop_front();
            }
            self.backend.events.push_back(event);
        }
        self.backend.dropped_events = dropped_events;
        Ok(())
    }

    fn active_snapshot(&self) -> Result<&LiveSnapshot, LiveUnavailable<'_>> {
        if self.terminal().is_some() {
            return Err(LiveUnavailable::Terminal);
        }
        let snapshot = self.snapshot().ok_or(LiveUnavailable::AwaitingSnapshot)?;
        match &snapshot.state {
            Some(LiveState::Paused | LiveState::Running) => Ok(snapshot),
            Some(LiveState::Other(raw)) => Err(LiveUnavailable::UnknownState(raw)),
            None => Err(LiveUnavailable::StateAbsent),
        }
    }

    fn pending_control(&self) -> Result<(), LiveUnavailable<'_>> {
        if let Some(record) = self.last_control()
            && !record.observed_after_request
        {
            match &record.outcome {
                None => return Err(LiveUnavailable::ControlPending(&record.request)),
                Some(ControlOutcome::Unknown { .. }) => {
                    return Err(LiveUnavailable::OutcomeUnknown(record));
                }
                Some(ControlOutcome::Rejected(ControlRejection {
                    kind: RejectionKind::StalePause,
                    ..
                })) => {
                    return Err(LiveUnavailable::StalePause(record));
                }
                _ => (),
            }
        }
        if self.backend.request_counter == u64::MAX {
            return Err(LiveUnavailable::RequestIdsExhausted);
        }
        Ok(())
    }

    fn available(&self, operation: Operation) -> Result<(), LiveUnavailable<'_>> {
        // These two reasons do not depend on state (P1 §2, §5).
        if operation == Operation::StepIn {
            return Err(LiveUnavailable::SlotBoundaryOnly);
        }
        if operation == Operation::Stop {
            return Err(LiveUnavailable::CancelThroughModel);
        }
        let snapshot = self.active_snapshot()?;
        self.pending_control()?;
        if operation == Operation::Pause {
            if snapshot.state != Some(LiveState::Running) {
                return Err(LiveUnavailable::NotRunning);
            }
            match &snapshot.pending_stop {
                Some(PendingStop::None) => (),
                Some(pending) => return Err(LiveUnavailable::PendingStop(pending)),
                None => return Err(LiveUnavailable::PendingStopAbsent),
            }
            if let Some(request) = &self.backend.pause_request {
                return Err(LiveUnavailable::PauseRequested(request));
            }
        } else {
            if snapshot.state != Some(LiveState::Paused) {
                return Err(LiveUnavailable::NotPaused);
            }
            if let Some(used) = &self.backend.last_progress_pause
                && snapshot.pause_seq <= *used
            {
                return Err(LiveUnavailable::PauseAlreadyUsed(used));
            }
        }
        Ok(())
    }

    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable<'_>> {
        self.available(operation).map_err(Unavailable::Live)
    }

    fn issue(&mut self, control: Control) -> ControlRequest {
        // All callers check the counter through pending_control before reaching this method.
        self.backend.request_counter += 1;
        if let Control::Continue { pause_seq } | Control::Step { pause_seq, .. } = &control {
            self.backend.last_progress_pause = Some(pause_seq.clone());
        }
        let request = ControlRequest {
            id: RequestId(self.backend.request_counter),
            job_id: self.job_id().to_owned(),
            control,
        };
        if request.control == Control::Pause {
            self.backend.pause_request = Some(request.clone());
        }
        self.backend.last_control = Some(ControlRecord {
            request: request.clone(),
            outcome: None,
            observed_after_request: false,
        });
        request
    }

    pub fn execute(&mut self, operation: Operation) -> OperationResult<'_, LivePosition<'_>> {
        let outcome = if self.availability(operation).is_err() {
            match self.availability(operation) {
                Err(reason) => OperationOutcome::Unavailable(reason),
                Ok(()) => unreachable!("availability query is pure"),
            }
        } else {
            let control = match operation {
                Operation::Pause => Control::Pause,
                Operation::Continue | Operation::StepOver | Operation::StepOut => {
                    let pause_seq = match self.snapshot() {
                        Some(snapshot) => snapshot.pause_seq.clone(),
                        None => unreachable!("available progress has a snapshot"),
                    };
                    match operation {
                        Operation::Continue => Control::Continue { pause_seq },
                        Operation::StepOver => Control::Step {
                            pause_seq,
                            unit: StepUnit::Slot,
                        },
                        _ => Control::Step {
                            pause_seq,
                            unit: StepUnit::Tc,
                        },
                    }
                }
                _ => unreachable!("step in and stop are never live requests"),
            };
            OperationOutcome::Requested(self.issue(control))
        };
        OperationResult {
            source: Source::Live,
            position: self.position(),
            outcome,
            skipped_slots: Vec::new(),
        }
    }

    /// Results correlate with the last request, and cannot overwrite a newer operation.
    /// A late unknown/rejection cannot undo recovery already established by a snapshot.
    pub fn observe_control(
        &mut self,
        job_id: &str,
        id: RequestId,
        outcome: ControlOutcome,
    ) -> Result<(), LiveError> {
        self.check_job(job_id)?;
        let Some(record) = &mut self.backend.last_control else {
            return Err(LiveError::UnmatchedControlResult(id));
        };
        if record.request.id != id {
            return Err(LiveError::UnmatchedControlResult(id));
        }
        if record.outcome.is_some() {
            return Err(LiveError::DuplicateControlResult(id));
        }
        if record.request.control == Control::Pause
            && matches!(outcome, ControlOutcome::Rejected(_))
        {
            self.backend.pause_request = None;
        }
        record.outcome = Some(outcome);
        Ok(())
    }

    pub fn breakpoints(&self) -> &SlotBreakpoints {
        &self.backend.sent_breakpoints
    }

    pub fn breakpoint_resolutions(&self) -> impl Iterator<Item = LiveBreakpointResolution> + '_ {
        self.breakpoints()
            .keys()
            .map(|slot| LiveBreakpointResolution {
                source: Source::Live,
                slot,
                reason: LiveBreakpointReason::SlotBoundaryOnly,
                target: if self.backend.known_slots.contains(&slot) {
                    LiveBreakpointTarget::SlotBoundary(slot)
                } else {
                    LiveBreakpointTarget::AbsentFromExecutionCopy
                },
            })
    }

    pub fn received_breakpoints(&self) -> Option<&[VerifiedBreakpoint]> {
        self.snapshot()?.breakpoints.as_deref()
    }

    /// Compare as sets, ignoring server order but exposing received duplicates separately.
    /// None means not provided; an empty received list is a real, comparable empty list.
    pub fn breakpoint_difference(&self) -> Option<BreakpointDifference> {
        let mut received = BTreeSet::new();
        let mut duplicates = Vec::new();
        for breakpoint in self.received_breakpoints()? {
            if !received.insert(breakpoint.slot.clone()) {
                duplicates.push(breakpoint.slot.clone());
            }
        }
        let sent: BTreeSet<_> = self.breakpoints().keys().map(ObservedSlot::from).collect();
        Some(BreakpointDifference {
            missing: self
                .breakpoints()
                .keys()
                .filter(|key| !received.contains(&(*key).into()))
                .collect(),
            unexpected: received.difference(&sent).cloned().collect(),
            duplicates,
        })
    }

    pub fn breakpoint_availability(&self) -> Result<(), Unavailable<'_>> {
        self.active_snapshot().map_err(Unavailable::Live)?;
        self.pending_control().map_err(Unavailable::Live)
    }

    pub fn replace_breakpoints(
        &mut self,
        breakpoints: &SlotBreakpoints,
    ) -> Result<ControlRequest, Unavailable<'_>> {
        if self.breakpoint_availability().is_err() {
            return match self.breakpoint_availability() {
                Err(reason) => Err(reason),
                Ok(()) => unreachable!("availability query is pure"),
            };
        }
        self.backend.sent_breakpoints = breakpoints.clone();
        Ok(self.issue(Control::SetBreakpoints(breakpoints.clone())))
    }
}
