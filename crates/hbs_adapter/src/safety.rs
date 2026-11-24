//! A safety execution may acquire an earlier EOF bound while a callback is in progress.
use crate::{AdapterError, SafeItemOutcome};
use hbs_wire::device::SafePlanEntry;
use std::{
    sync::{Arc, Condvar, Mutex},
    time::Instant,
};

pub(crate) struct SafetyRun {
    deadline: Mutex<Instant>,
    changed: Condvar,
}
impl SafetyRun {
    pub(crate) fn new(deadline: Instant) -> Arc<Self> {
        Arc::new(Self {
            deadline: Mutex::new(deadline),
            changed: Condvar::new(),
        })
    }
    pub(crate) fn shorten(&self, deadline: Instant) {
        match self.deadline.lock() {
            Ok(mut current) => *current = (*current).min(deadline),
            Err(poison) => {
                *poison.into_inner() = Instant::now();
                self.deadline.clear_poison();
            }
        }
        self.changed.notify_all();
    }
    pub(crate) fn wait(&self, due: Instant) -> Result<Instant, AdapterError> {
        let fail = || AdapterError::Io {
            detail: "safety deadline lock was poisoned".into(),
        };
        let mut deadline = self.deadline.lock().map_err(|_| fail())?;
        loop {
            let now = Instant::now();
            let until = due.min(*deadline);
            if now >= until {
                return Ok(*deadline);
            }
            deadline = self
                .changed
                .wait_timeout(deadline, until.duration_since(now))
                .map_err(|_| fail())?
                .0;
        }
    }
}

#[derive(Clone)]
pub(crate) struct Trace {
    pub(crate) device: String,
    pub(crate) index: usize,
    pub(crate) item: SafePlanEntry,
    pub(crate) outcome: SafeItemOutcome,
}

pub(crate) fn line(trace: &Trace) -> String {
    let prefix = format!(
        "hbs-adapter: eof-safe {} {} {}",
        crate::codec::clean(&trace.device),
        trace.index + 1,
        crate::codec::clean(&trace.item.target)
    );
    match &trace.outcome {
        SafeItemOutcome::AlreadyAtTarget => format!("{prefix} not commanded (already_at_target)"),
        SafeItemOutcome::Commanded => format!("{prefix} commanded"),
        SafeItemOutcome::CommandedWithReason(reason) | SafeItemOutcome::NotCommanded(reason) => {
            let sent = if matches!(trace.outcome, SafeItemOutcome::CommandedWithReason(_)) {
                "commanded"
            } else {
                "not commanded"
            };
            let kind = match &reason.kind {
                hbs_wire::Known::Known(kind) => kind.as_str(),
                hbs_wire::Known::Unrecognized(text) => text,
            };
            format!(
                "{prefix} {sent} ({}): {}",
                crate::codec::clean(kind),
                crate::codec::clean(reason.detail.as_deref().unwrap_or("no detail reported"))
            )
        }
    }
}
