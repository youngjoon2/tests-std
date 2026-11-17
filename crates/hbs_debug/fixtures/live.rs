//! Handwritten, memory-only inputs for D6/UI contract tests. No IO-client dependency.
#![allow(dead_code)]

use hbs_debug::*;
use hbs_doc::Document;
use hbs_plan::{Plan, SlotKey};
use std::sync::Arc;

pub const JOB: &str = "fake-debug-job";
pub const CSV: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeAction,,0,fake first\n1,2,FakeAction,,0,fake second\n2,1,FakeAction,,0,fake next TC\n";

pub fn key(tc: u64, sequence: u64) -> SlotKey {
    SlotKey { tc, sequence }
}

pub fn plan() -> Arc<Plan> {
    // No catalog: unknown command order must not prevent live slot resolution.
    Arc::new(hbs_plan::calculate(&Document::from_text(CSV), None))
}

pub fn paused(seq: u64, reason: PauseReason, slot: SlotKey) -> LiveSnapshot {
    LiveSnapshot {
        schema: Some(Number::new(1)),
        state: Some(LiveState::Paused),
        pause_seq: Number::new(seq),
        reason: Some(reason),
        next_slot: Some(slot.into()),
        paused_ms: Some(Number::new(4200)),
        max_pause_ms: Some(Number::new(600000)),
        pending_stop: Some(PendingStop::None),
        breakpoints: Some(Vec::new()),
        last_event_seq: Some(Number::new(57)),
        raw: "fake paused snapshot original".into(),
    }
}

pub fn running(seq: u64) -> LiveSnapshot {
    LiveSnapshot {
        schema: None,
        state: Some(LiveState::Running),
        pause_seq: Number::new(seq),
        reason: None,
        next_slot: None,
        paused_ms: None,
        max_pause_ms: None,
        pending_stop: Some(PendingStop::None),
        breakpoints: None,
        last_event_seq: None,
        raw: "fake running snapshot original".into(),
    }
}

pub fn event(seq: u64, kind: EventKind, slot: Option<SlotKey>) -> LiveEvent {
    LiveEvent {
        seq: Number::new(seq),
        t_ms: Number::new(12030),
        kind,
        slot: slot.map(Into::into),
        fields: Vec::new(),
        source_line: None,
        raw: "fake event original".into(),
    }
}

pub struct Scenario {
    pub plan: Arc<Plan>,
    pub initial_breakpoints: SlotBreakpoints,
    pub entry: LiveSnapshot,
    pub breakpoint: LiveSnapshot,
    pub events: Vec<LiveEvent>,
}

pub fn scenario() -> Scenario {
    Scenario {
        plan: plan(),
        initial_breakpoints: SlotBreakpoints::new([key(1, 2), key(9, 9)]),
        entry: paused(1, PauseReason::Entry, key(1, 1)),
        breakpoint: paused(2, PauseReason::Breakpoint, key(1, 2)),
        events: vec![
            event(1, EventKind::SlotStarted, Some(key(1, 1))),
            event(2, EventKind::SlotFinished, Some(key(1, 1))),
        ],
    }
}
