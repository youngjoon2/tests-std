//! Positions retained from a record. An incomplete record has no invented tail frame.
use crate::Frame;
use crate::{FrameKind, Known};
use hbs_record::{Enter, Event, EventBody, ScopeKind};
use hbs_schema::{ClockName, Nanos, Source, StepRef};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedPosition {
    Frames(Arc<[Frame]>),
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedPlace {
    ScopeStart,
    Line,
    Boundary,
    End,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedPoint {
    pub place: RecordedPlace,
    pub number: u64,
    pub position: RecordedPosition,
    pub step: Option<StepRef>,
    pub time: Option<Nanos>,
    pub clock: Option<ClockName>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedWalk {
    pub source: Source,
    pub clock: ClockName,
    points: Arc<[RecordedPoint]>,
    index: usize,
}
impl RecordedWalk {
    pub fn new(source: Source, clock: ClockName, points: Arc<[RecordedPoint]>) -> Option<Self> {
        if points.iter().any(|p| p.time.is_some() != p.clock.is_some())
            || points.windows(2).any(|p| {
                p[0].number >= p[1].number || matches!(p[0].position, RecordedPosition::End)
            })
        {
            return None;
        }
        Some(Self {
            source,
            clock,
            points,
            index: 0,
        })
    }
    pub fn current(&self) -> Option<&RecordedPoint> {
        self.points.get(self.index)
    }
    /// The number of the current point among [`Self::points`]: 0 is the record's start.
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.points.len() {
            return false;
        }
        self.index = index;
        true
    }
    pub fn points(&self) -> &[RecordedPoint] {
        &self.points
    }
    /// The index among [`Self::points`] of the point of the record's event `number` (package
    /// UXR-W3K: a verdict row's verdict event is where `여기서 기록 걷기` opens the walk); `None`
    /// when no point is that event's (an event the walk does not stop at, or none of this record).
    /// The points are in the record's order, so the search halves.
    pub fn index_of_event(&self, number: u64) -> Option<usize> {
        self.points
            .binary_search_by_key(&number, |point| point.number)
            .ok()
    }
    /// The index of the first point at the line `step` that is no boundary (package UXR-W3K: a
    /// row without its verdict event, such as a test's row, opens the walk where its line
    /// begins); `None` when no point is at that line. The step is compared whole, with its
    /// iterations: a line of a loop is that iteration's.
    pub fn index_at_step(&self, step: &StepRef) -> Option<usize> {
        self.points.iter().position(|point| {
            point.place != RecordedPlace::Boundary && point.step.as_ref() == Some(step)
        })
    }
}

/// Built while the background reader folds the record once. Consecutive points
/// within a scope share the same stack. Only a genuine tail gives an end point.
#[derive(Default)]
pub(crate) struct Recorder {
    scopes: Vec<Enter>,
    frames: Arc<[Frame]>,
    points: Vec<RecordedPoint>,
}
impl Recorder {
    fn stack_changed(&mut self) {
        let mut iterations = Vec::new();
        let mut frames = Vec::new();
        for scope in &self.scopes {
            if let Some(iteration) = &scope.iter {
                iterations.push(iteration.index);
            }
            let kind = match scope.scope {
                ScopeKind::Test => FrameKind::Test,
                ScopeKind::Call => FrameKind::Group,
                ScopeKind::Step => FrameKind::Step,
                _ => continue,
            };
            if let Some(title) = &scope.title {
                frames.push(Frame {
                    kind: Known::Known(kind),
                    title: title.clone(),
                    step: scope.step.clone(),
                    iteration: iterations.clone(),
                });
            }
        }
        self.frames = frames.into();
    }

    pub(crate) fn observe(&mut self, event: &Event) {
        let (step, timed) = match &event.body {
            EventBody::Enter(e) => {
                self.scopes.push(e.clone());
                self.stack_changed();
                (Some(&e.step), Some((e.clock, e.at)))
            }
            EventBody::Leave(e) => (Some(&e.step), Some((e.clock, e.at))),
            EventBody::Action(e) => (Some(&e.step), e.clock.zip(e.t.map(|t| t.end))),
            EventBody::Read(e) if e.step.is_some() => {
                (e.step.as_ref(), e.clock.zip(e.t.map(|t| t.end)))
            }
            EventBody::Mark(e) => (Some(&e.step), e.clock.zip(e.t.map(|t| t.end))),
            EventBody::Wait(e) => (Some(&e.step), Some((e.clock, e.t.end))),
            EventBody::Verdict(e) => (
                Some(&e.step),
                e.clock.zip(
                    e.window
                        .map(|t| t.end)
                        .or_else(|| e.evidence.map(|t| t.latest)),
                ),
            ),
            EventBody::Let(e) => (Some(&e.step), e.clock.zip(e.evidence.map(|t| t.latest))),
            EventBody::Resource(e) if e.step.is_some() => (e.step.as_ref(), None),
            EventBody::NodeError(e) => (Some(&e.step), None),
            EventBody::CommandValue(e) => (Some(&e.step), Some((e.clock, e.at))),
            EventBody::Manual(e) => (None, Some((e.clock, e.at))),
            EventBody::Pause(e) => (None, Some((e.clock, e.at))),
            EventBody::Tail => (None, None),
            _ => return,
        };
        let position = if matches!(event.body, EventBody::Tail) {
            RecordedPosition::End
        } else {
            RecordedPosition::Frames(self.frames.clone())
        };
        let place = match &event.body {
            EventBody::Enter(e)
                if matches!(e.scope, ScopeKind::Test | ScopeKind::Call | ScopeKind::Step) =>
            {
                RecordedPlace::ScopeStart
            }
            EventBody::Enter(_) | EventBody::Leave(_) | EventBody::Pause(_) => {
                RecordedPlace::Boundary
            }
            EventBody::Tail => RecordedPlace::End,
            _ => RecordedPlace::Line,
        };
        self.points.push(RecordedPoint {
            place,
            number: event.n,
            position,
            step: step.cloned(),
            time: timed.map(|(_, t)| t),
            clock: timed.map(|(c, _)| c),
        });
        if matches!(&event.body, EventBody::Leave(e) if self.scopes.last().is_some_and(|s| s.step==e.step && s.scope==e.scope))
        {
            self.scopes.pop();
            self.stack_changed();
        }
    }
    pub(crate) fn finish(self, source: Source, clock: ClockName) -> RecordedWalk {
        // fold_run_to_torn has already verified the source, record order and terminal tail; a
        // torn last line was not folded, so a walk of a torn record has no end point.
        RecordedWalk {
            source,
            clock,
            points: self.points.into(),
            index: 0,
        }
    }
}

use crate::{DebugOperation, DebugState, Phase, RunView};
/// The plan replay of contract 54 (`hbs_debug.md` 4.2, 4.4, 5.3, 5.4), passed on for the run
/// panel and the assembly (FX-REPLAY), which do not depend on `hbs_debug`. The replay's rules
/// are that crate's; nothing here works out a place.
pub use hbs_debug::{
    Basis, BasisChange, Freshness, Location, Position, Replay, ReplayOutcome, ReplayRow,
};
use hbs_debug::{LiveCell, LiveState, Request};
pub use hbs_debug::{Operation as DebugCommand, Unavailable as DebugUnavailable};

impl RunView {
    /// Answers from the engine observation the caller is displaying. A stop
    /// while stopping is forwarded to the engine's existing second-stop path. Once the engine
    /// accepted that second stop (`stops` is `SkippingCleanup`) nothing more is offered, whatever
    /// the engine still reports (S3-C decisions 93.3).
    pub fn debug_action(&self, command: DebugCommand) -> Result<DebugOperation, DebugUnavailable> {
        let state = match (self.phase, self.debug.as_deref().map(|d| &d.state)) {
            (Phase::Ended, _) => LiveState::Ended,
            _ if self.stops == crate::AcceptedStops::SkippingCleanup => LiveState::SkippingCleanup,
            (_, Some(Known::Known(DebugState::Running))) => LiveState::Running,
            (_, Some(Known::Known(DebugState::Paused))) => LiveState::Paused,
            (_, Some(Known::Known(DebugState::AtBreakpoint))) => LiveState::AtBreakpoint,
            (_, Some(Known::Known(DebugState::AtFailure))) => LiveState::AtFailure,
            (_, Some(Known::Known(DebugState::StopRequested))) => LiveState::StopRequested,
            (_, Some(Known::Known(DebugState::Ended))) => LiveState::Ended,
            _ => LiveState::Unknown,
        };
        match hbs_debug::live_cell(state, command) {
            LiveCell::Unavailable(reason) => Err(reason),
            LiveCell::Send(request) => Ok(match request {
                Request::Continue => DebugOperation::Continue,
                Request::StepIn => DebugOperation::StepIn,
                Request::StepOver => DebugOperation::StepOver,
                Request::StepOut => DebugOperation::StepOut,
                Request::Pause => DebugOperation::Pause,
                Request::Stop | Request::StopSkippingCleanup => DebugOperation::Stop,
            }),
        }
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;
    use crate::{DebugChanged, RunId, RunInputFile, RunRequest, RunScope, RunTarget};
    #[test]
    fn unavailable_and_new_states_keep_their_reasons_and_second_stop_remains_available() {
        use hbs_debug::Operation::*;
        use hbs_schema::Digest;
        let file = RunInputFile {
            path: std::path::Path::new("example.hbt").into(),
            digest: Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap(),
        };
        let request = Arc::new(RunRequest {
            target: RunTarget::Simulated,
            file: file.clone(),
            scope: RunScope::File,
            profile_chain: Arc::from([]),
            inputs: Arc::from([]),
            input_digest: file.digest,
            out: std::path::Path::new("runs").into(),
        });
        let mut view = RunView {
            id: RunId(1),
            generation: 1,
            engine_run: Some("example-run".into()),
            monitor_from: 1,
            request,
            choices: Arc::default(),
            in_series: false,
            phase: Phase::Running,
            stops: crate::AcceptedStops::None,
            stop_pending: false,
            debug: None,
            debug_received: None,
            frames: Arc::from([]),
            folder: None,
            outcome: None,
            person: None,
            person_end: None,
        };
        assert_eq!(view.debug_action(Stop), Ok(DebugOperation::Stop));
        assert_eq!(
            view.debug_action(StepIn),
            Err(DebugUnavailable::StateUnknown)
        );
        view.debug = Some(Arc::new(DebugChanged {
            run: "example-run".into(),
            target: Known::Known(hbs_engine_client::Target::Simulated),
            token: 1,
            state: Known::Known(DebugState::AtBreakpoint),
            frames: vec![],
            step: None,
            at: None,
            until: None,
            inspection: None,
        }));
        assert_eq!(view.debug_action(StepIn), Ok(DebugOperation::StepIn));
        assert_eq!(
            view.debug_action(Pause),
            Err(DebugUnavailable::AlreadyHalted)
        );
        let d = Arc::make_mut(view.debug.as_mut().unwrap());
        d.state = Known::Known(DebugState::StopRequested);
        assert_eq!(
            view.debug_action(Continue),
            Err(DebugUnavailable::StopRequested)
        );
        assert_eq!(view.debug_action(Stop), Ok(DebugOperation::Stop));
        Arc::make_mut(view.debug.as_mut().unwrap()).state =
            Known::Unrecognized("future phase".into());
        assert_eq!(
            view.debug_action(StepOut),
            Err(DebugUnavailable::StateUnknown)
        );
        // Once the engine accepted the second stop, nothing is offered, whatever it reports.
        view.stops = crate::AcceptedStops::SkippingCleanup;
        for state in [
            Known::Unrecognized("future phase".into()),
            Known::Known(DebugState::StopRequested),
            Known::Known(DebugState::Paused),
        ] {
            Arc::make_mut(view.debug.as_mut().unwrap()).state = state;
            assert_eq!(
                view.debug_action(Stop),
                Err(DebugUnavailable::StopAlreadyRequested)
            );
            assert_eq!(
                view.debug_action(Continue),
                Err(DebugUnavailable::StopRequested)
            );
        }
        view.phase = Phase::Ended;
        assert_eq!(view.debug_action(Stop), Err(DebugUnavailable::AlreadyEnded));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedLimit {
    NothingRunning,
    End,
    Incomplete,
    /// The walk stands at the record's first point: there is nothing before it (FX-RES).
    Start,
}
impl RecordedPoint {
    fn frames(&self) -> &[Frame] {
        match &self.position {
            RecordedPosition::Frames(f) => f,
            RecordedPosition::End => &[],
        }
    }
}

/// Each cursor is private to its viewer. Moving through a large recording can
/// scan the rest of it, so the viewer moves a cheap clone on its executor.
impl RecordedWalk {
    pub fn advance(
        &mut self,
        command: hbs_debug::Operation,
        breakpoints: &std::collections::HashSet<StepRef>,
    ) -> Result<&RecordedPoint, RecordedLimit> {
        use hbs_debug::Operation;
        if command == Operation::Pause {
            return Err(RecordedLimit::NothingRunning);
        }
        let Some(from) = self.current() else {
            return Err(RecordedLimit::Incomplete);
        };
        if from.place == RecordedPlace::End {
            return Err(RecordedLimit::End);
        }
        let frames = from.frames();
        let container = match command {
            Operation::StepOver if from.place == RecordedPlace::ScopeStart => frames.last(),
            Operation::StepOut if from.place == RecordedPlace::ScopeStart => {
                frames.iter().rev().nth(1)
            }
            Operation::StepOut => frames.last(),
            _ => None,
        };
        let next = self
            .points
            .iter()
            .enumerate()
            .skip(self.index + 1)
            .find(|(_, point)| {
                if point.place == RecordedPlace::End {
                    return true;
                }
                if command == Operation::Stop
                    || point.place == RecordedPlace::Boundary
                    || point.step == from.step
                {
                    return false;
                }
                if !breakpoints.is_empty()
                    && let Some(step) = &point.step
                {
                    let mut plain = step.clone();
                    plain
                        .path
                        .retain(|part| !matches!(part, hbs_schema::ScopeSeg::Iter(_)));
                    if breakpoints.contains(&plain) {
                        return true;
                    }
                }
                match command {
                    Operation::Continue => false,
                    Operation::StepIn => true,
                    Operation::StepOver | Operation::StepOut => {
                        container.is_none_or(|frame| !point.frames().contains(frame))
                    }
                    _ => false,
                }
            })
            .map(|(index, _)| index);
        let Some(index) = next else {
            return Err(RecordedLimit::Incomplete);
        };
        self.index = index;
        Ok(&self.points[index])
    }

    /// Back to the record's first point (FX-RES, FR-UXB-35: 「처음으로」). A walk reads the
    /// record, so nothing is sent anywhere; the point is the one the walk started at.
    pub fn to_start(&mut self) -> Result<&RecordedPoint, RecordedLimit> {
        if self.index == 0 || self.points.is_empty() {
            return Err(RecordedLimit::Start);
        }
        self.index = 0;
        Ok(&self.points[0])
    }

    /// One step back (FX-RES, FR-UXB-35: 「한 걸음 뒤로」, Zed's `StepBack`): to the stop before
    /// the current point among the stops Step In makes from the record's start. Step In stops at
    /// the first point after the current one that is no boundary and is on another line (or is
    /// the end); so a Step In and then a step back come back to the same point, and the point is
    /// the same value it was (positions are read from the record, never worked out again). From
    /// inside a line's points the step back goes to where that line began. At the first point
    /// there is nothing before: `Start`. The work is one pass over the points before the current
    /// one; the viewer moves a clone on its executor.
    pub fn step_back(&mut self) -> Result<&RecordedPoint, RecordedLimit> {
        if self.index == 0 || self.index >= self.points.len() {
            return Err(RecordedLimit::Start);
        }
        // The Step In stops from the start, up to the current point: `stop` ends as the last
        // one before it.
        let mut stop = 0;
        for (index, point) in self.points.iter().enumerate().take(self.index).skip(1) {
            let line =
                point.place != RecordedPlace::Boundary && point.step != self.points[stop].step;
            if point.place == RecordedPlace::End || line {
                stop = index;
            }
        }
        self.index = stop;
        Ok(&self.points[stop])
    }
}
