//! The workspace state of design 2: the chosen DUT profile, bench and target (contract 27;
//! S2-CG plan 4.2 "context", 4.3 item 28).

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter};

/// Where a run would go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    Simulation,
    Bench,
}

/// The chosen DUT profile, bench and target. Each is optional: "not chosen" is a value, not a
/// default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextSnapshot {
    /// Rises by one on every `WorkspaceContext::set`; 0 before the first.
    pub generation: u64,
    pub dut: Option<Arc<Path>>,
    pub bench: Option<Arc<Path>>,
    pub target: Option<Target>,
}

/// What the context service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextEvent {
    /// `set` was called; this is the new snapshot.
    Changed(Arc<ContextSnapshot>),
}

/// The workspace state as a gpui entity. Stage 2 has no screen that sets it (the pickers are
/// stage 4); tests set it.
pub struct WorkspaceContext {
    snapshot: Arc<ContextSnapshot>,
}

impl EventEmitter<ContextEvent> for WorkspaceContext {}

impl WorkspaceContext {
    /// Nothing chosen, generation 0.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        WorkspaceContext {
            snapshot: Arc::new(ContextSnapshot {
                generation: 0,
                dut: None,
                bench: None,
                target: None,
            }),
        }
    }

    /// The current snapshot; the same `Arc` until the next `set`.
    pub fn snapshot(&self) -> Arc<ContextSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// Replaces all three choices, raises the generation by one (also when the values are the
    /// ones already held) and emits `ContextEvent::Changed` with the new snapshot.
    pub fn set(
        &mut self,
        dut: Option<Arc<Path>>,
        bench: Option<Arc<Path>>,
        target: Option<Target>,
        cx: &mut Context<Self>,
    ) {
        self.snapshot = Arc::new(ContextSnapshot {
            generation: self.snapshot.generation + 1,
            dut,
            bench,
            target,
        });
        cx.emit(ContextEvent::Changed(Arc::clone(&self.snapshot)));
    }
}
