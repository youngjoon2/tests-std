//! An explicit debug start subscribes one run to position reports.
use super::{Frame, Start, Target};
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugStart {
    pub start: Start,
    pub breakpoints: Vec<StepRef>,
    pub pause_on_failure: bool,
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
}
