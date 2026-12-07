//! An explicit debug start subscribes one run to position reports.
use super::{Frame, ManualCompletion, MonitorReading, Start, Target};
use crate::Known;
use crate::device::ArgValue;
use hbs_record::version5::ComputedInput;
use hbs_schema::{ClockName, Nanos, Origin, StepRef, TimeInterval, VerdictKind};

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
    /// UXR-C4: the client asks for the names at each halt and the stopping verdict of a halt at
    /// a failure (`"values":true`), only with `"inspect":true`. `None` writes no member: the
    /// start's bytes and those of its observations are those of before.
    pub values: Option<bool>,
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
    /// UXR-C4: the names of the halt's place and the count past the bound, for a start that
    /// asked for the values (`"values":true`); `None` for one that did not (no member written).
    pub bindings: Option<(Vec<BindingEntry>, u64)>,
    /// UXR-C4: what stopped a halt at a failure, for a start that asked for the values. `None`
    /// at any other halt, and at a failure the engine gave no cause for (the receiver shows
    /// `알 수 없음`).
    pub stopped_by: Option<StoppedBy>,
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

// UXR-C4 (`hbs_wire.md` "UXR-C4"): the names of a halt's place and what stopped a halt at a
// failure. The engine's own state; it read nothing and computed nothing for it.
spelling_table!(BindingKind, 2, {Let => "let", Loop => "loop"});
spelling_table!(BindingState, 4, {
    Value => "value", Empty => "empty", Missing => "missing", Sensitive => "sensitive",
});
spelling_table!(MissingWhy, 2, {Failed => "failed", Errored => "errored"});
spelling_table!(StopCause, 2, {Failure => "failure", Error => "error"});

/// One name of the halt's place: a `let` or a `for each` variable, the line that names it, and
/// what it holds now. A known state carries only its own members: `value` a value (with a `let`'s
/// origin, a computed value's inputs, the "not known" mark), `missing` its `why`, `empty` and
/// `sensitive` nothing. No value is filled in for a state without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingEntry {
    pub kind: Known<BindingKind>,
    /// The name without `$`.
    pub name: String,
    /// The line that names it (the plan's form, no `iter:` segment).
    pub step: StepRef,
    pub state: Known<BindingState>,
    /// The value in the record line's spelling (`hbs_wire.md` 4.1).
    pub value: Option<ArgValue>,
    /// A `let` value's origin; a loop variable has none (the plan wrote it).
    pub origin: Option<Known<Origin>>,
    /// The inputs of a computed value, exactly when its origin is `computed`.
    pub computed_from: Option<Vec<ComputedInput>>,
    /// The value is a word its field declares "not known" (written only when true).
    pub not_known: bool,
    pub why: Option<Known<MissingWhy>>,
}

/// What stopped a halt at a failure: its cause, the line that stopped it when the engine knows
/// it, and copies of the verdict lines that made the stop as the engine wrote them to the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedBy {
    pub cause: Known<StopCause>,
    pub step: Option<StepRef>,
    pub verdicts: Vec<StoppedVerdict>,
    pub verdicts_omitted: u64,
}

/// A copy of a record `verdict` line's members of the same names (`hbs_record.md` 4.2, 5.2): what
/// the engine wrote, nothing recomputed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedVerdict {
    pub step: StepRef,
    pub mode: Known<ObserverMode>,
    pub verdict: Known<VerdictKind>,
    pub reason: Option<String>,
    pub value: Option<ArgValue>,
    pub origin: Option<Known<Origin>>,
    pub evidence: Option<TimeInterval>,
    pub clock: Option<Known<ClockName>>,
}
