//! IO-free execution core: the guard, the judging rules, the scopes and their releases, safing
//! and the record lines of a run, as a state machine the host drives (contracts 21 and 29d,
//! engine part).
//!
//! The description document is `docs/interfaces/hbs_engine.md`. [`Engine::new`] fits a runnable
//! plan of contract 25 to the declarations it is given (the registry and the DUT profile);
//! [`Engine::handle`] takes one [`Input`] at a time and answers with the [`Effect`]s the host
//! performs next.
//!
//! The engine has no IO, no clock and no thread. The host feeds [`Input`]s with their time
//! stamps and performs the [`Effect`]s in order. Every device call passes the guard, which reads
//! the declarations of the registry and the DUT profile and what the opened endpoints reported,
//! not the plan; only the guard makes a [`CheckedCall`], and a refused call makes none.
//!
//! Contract 32a's address-free rehearsal constructor is confined to `fixtures` when the
//! development feature is enabled. Product code cannot construct a rehearsal session.

mod arming;
mod call;
pub mod command;
mod control;
mod debug;
pub use debug::{DebugAction, DebugPhase, DebugPosition};
mod engine;
mod fit;
mod guard;
mod inspect;
pub use inspect::{
    BindingEntry, BindingKind, BindingState, Bounded, HeldBy, HeldEntry, HeldWhat,
    INSPECTION_ENTRIES_MAX, Inspection, MissingWhy, ObserverEntry, StopCause, StoppedBy,
    TargetEntry, TargetRead,
};
mod journal;
mod judge;
mod ladder;
mod live;
pub mod manual;
mod port;
pub mod program;
mod run;
// Sessions and aggregate readings (contract change P3-C2, ADR 0061).
pub mod resources;
mod safe_order;
mod safety;
mod session;
mod session_run;
mod sim_safety;
// The time rules of a step's slot (contract change SLOT-C, ADR 0067): skeletons.
pub mod slot;
mod stream;
mod target;
mod value;
mod walk;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use call::{CallCause, CallKind, CallParts, CallSerial};
pub use engine::{Engine, EngineError, UnsupportedCause, roles_to_open};
pub use guard::CheckedCall;
pub use guard::{RecoveryConfirmation, RecoverySession};
pub use port::{
    CallReply, Effect, ExchangeOutcome, Input, ItemIn, Observed, OpenedRole, Outstanding,
    PersonLine, PersonRequest, RunEnd, SafeChannelResult, SessionOutcome, StreamBatch, StreamItem,
    UnknownCause,
};
pub use safe_order::{SafeOrderBinding, validate_safe_order, validate_session_order};
pub use safety::*;
pub use target::{RunConfig, RunTarget, SessionShape};

// The record holds every scope a run opens (S2-C decisions 31 item 9 and 35 item 7): the file
// scope part or the test, then a `call` per call level and a round per loop level (each counted
// across calls), and nothing deeper. So no run meets the fold's depth bound.
const _: () = assert!(
    hbs_record::MAX_SCOPE_DEPTH >= 2 + hbs_catalog::MAX_CALL_DEPTH + hbs_plan::MAX_LOOP_DEPTH
);
