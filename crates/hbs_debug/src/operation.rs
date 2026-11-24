//! The six manipulations and the reasons a manipulation cannot be done (sections 5.1 and 5.2
//! of the description document).

spelled! {
    /// One of the six manipulations of a debug session (design 8, ux 7.1).
    pub enum Operation {
        /// Run on: to the next breakpoint in a replay, out of a halt in a run (F5).
        Continue => "continue",
        /// One line with its windows, the whole group of a `call`, the whole of a `step` (F10).
        StepOver => "step-over",
        /// One action on, into groups and steps (F11).
        StepIn => "step-in",
        /// Out of the frame: the group, the step or the test (Shift-F11).
        StepOut => "step-out",
        /// Halt a running run between commands (F6).
        Pause => "pause",
        /// End: through cleanup in a run, the end of a replay (Shift-F5).
        Stop => "stop",
    }
}

spelled! {
    /// Why a manipulation cannot be done. A code spelling, never a screen word: the screen
    /// shows it in the fixed form `쓸 수 없음(이유)` with words its own contract adds to
    /// `ux.md` (stage 5).
    pub enum Unavailable {
        /// A replay does not move by itself between manipulations: there is nothing to halt.
        NothingRunning => "nothing-running",
        /// The replay is at the end of the plan: there is no place further on.
        PlanEnd => "plan-end",
        /// The replay is stale (section 4.3).
        Stale => "stale",
        /// The arrival needs the number of rounds of a loop that the plan does not know
        /// (section 4.2). Not a cell of the replay table: an answer of an arrival rule.
        RoundsUnknown => "rounds-unknown",
        /// Already ended: a stopped replay, an ended run.
        AlreadyEnded => "already-ended",
        /// The run is not halted: it is running.
        NotHalted => "not-halted",
        /// The run is halted already.
        AlreadyHalted => "already-halted",
        /// A stop was requested: the run goes to its end, through cleanup after the first
        /// stop and skipping it after the second.
        StopRequested => "stop-requested",
        /// The state of the run is not known.
        StateUnknown => "state-unknown",
        /// Both stops were requested and the engine accepted the second: there is no further
        /// stop to send (S3-C decisions 93.3).
        StopAlreadyRequested => "stop-already-requested",
    }
}
