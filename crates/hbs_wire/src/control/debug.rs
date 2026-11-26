//! An explicit debug start subscribes one run to position reports.
use super::{Frame, ManualCompletion, MonitorReading, Start, Target};
use crate::Known;
use hbs_schema::{ClockName, Nanos, StepRef};

pub const BREAKPOINTS_MAX: usize = 4096;
spelling_table!(DebugOperation, 8, {
    Continue => "continue", StepOver => "step-over", StepIn => "step-in", StepOut => "step-out",
    Pause => "pause", Stop => "stop", KeepPaused => "keep-paused", ReplaceBreakpoints => "replace-breakpoints",
});
spelling_table!(DebugState, 6, {
    Running => "running", AtBreakpoint => "at-breakpoint", Paused => "paused", AtFailure => "at-failure",
    StopRequested => "stop-requested", Ended => "ended",
});

impl DebugState {
    /// The states of a run held for a person (FX-LIVE): only these carry an inspection.
    pub fn is_halt(self) -> bool {
        matches!(self, Self::AtBreakpoint | Self::Paused | Self::AtFailure)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugStart {
    pub start: Start,
    pub breakpoints: Vec<StepRef>,
    pub pause_on_failure: bool,
    /// FX-LIVE: the client asks for the inspection of each halt (`"inspect":true`). `None`
    /// writes no member: the start's bytes are those of before.
    pub inspect: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugControl {
    pub run: String,
    pub token: u64,
    pub operation: Known<DebugOperation>,
    pub breakpoints: Option<Vec<StepRef>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugChanged {
    pub run: String,
    pub target: Known<Target>,
    pub token: u64,
    pub state: Known<DebugState>,
    pub frames: Vec<Frame>,
    pub step: Option<StepRef>,
    pub at: Option<(Known<ClockName>, Nanos)>,
    pub until: Option<Nanos>,
    /// FX-LIVE: what the halt shows of the run, for a start that asked for it, at a halt only.
    pub inspection: Option<Inspection>,
}

/// FX-LIVE fix round 1 (`run.debug_inspection`): the halt of `token` holds something else now (a
/// person's manual call or read at it changed what the engine holds), and this is its inspection
/// now. It goes only to a start that asked for the inspection, only while the run is held at that
/// token; the halt's other members (its state, frames, line, instant and deadline) are those of
/// its `run.debug_changed`, whose clock an observer's `from` is on. The token is the halt's: it is
/// not a new position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugInspection {
    pub run: String,
    pub token: u64,
    pub inspection: Inspection,
}

/// FX-LIVE: the most entries of each list of an inspection, as the engine bounds them
/// (`hbs_engine::INSPECTION_ENTRIES_MAX`); the entries past it are counted in `*_omitted`.
pub const INSPECTION_ENTRIES_MAX: usize = 64;

spelling_table!(HeldKind, 3, {Pair => "pair", Release => "release", Handle => "handle"});
spelling_table!(HeldBy, 3, {Test => "test", File => "file", Manual => "manual"});

/// The mode of an armed observer: the record's spelling of a judging line (`watch_always`,
/// `watch_never`, a window's `expect`, `always`, `never`, `let`, and `wait_until`).
pub use hbs_record::Mode as ObserverMode;

/// What a debug halt shows of its run (FX-LIVE, design 8 "실시간 들여다보기"): what the scopes
/// hold, the debugger targets and the observers armed. The engine's own state; it read nothing
/// for it. Each list holds at most [`INSPECTION_ENTRIES_MAX`] entries and counts the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inspection {
    pub held: Vec<HeldEntry>,
    pub held_omitted: u64,
    /// The run's opened roles of the debugger type. Empty: the run has no target.
    pub targets: Vec<TargetEntry>,
    pub targets_omitted: u64,
    pub observers: Vec<ObserverEntry>,
    pub observers_omitted: u64,
}

/// One thing a scope holds, and the line that took it (`None`: a manual call's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldEntry {
    pub kind: Known<HeldKind>,
    pub role: String,
    /// The state pair of a `pair`.
    pub pair: Option<String>,
    /// The stream a `handle` started.
    pub stream: Option<String>,
    /// The name of a `handle`.
    pub handle: Option<String>,
    /// The verb that releases a `pair` (the role's safe verb) or a `release`.
    pub release: Option<String>,
    pub by: Known<HeldBy>,
    pub step: Option<StepRef>,
}

/// A target and the last read of its `state` the run made. No `outcome`: the run did not read
/// it. `outcome` has the record's meaning (the words of a manual result); `state` is the field
/// `state` of a `done` answer that gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetEntry {
    pub role: String,
    pub outcome: Option<Known<ManualCompletion>>,
    pub state: Option<MonitorReading>,
}

/// An armed observer that is not judged: its mode, what it reads, its line, and the start of its
/// judging interval on the observation's clock once its window is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObserverEntry {
    pub mode: Known<ObserverMode>,
    pub role: String,
    pub reading: String,
    pub step: StepRef,
    pub from: Option<Nanos>,
}
