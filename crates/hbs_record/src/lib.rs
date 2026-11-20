//! Event model of a run, the verdict fold and the exit code (contract 19, pure part).
//!
//! The description document is `docs/interfaces/hbs_record.md`: the line types with their
//! closed spelling tables, [`fold`], which folds a record into its result, and [`exit_code`].
//!
//! The record is the source of truth of a run: the result and the exit code are folded from
//! its lines and stored nowhere else. This crate does not depend on the planner: a step
//! reference is a name from `hbs_schema`, so a record is read and folded without a plan.

mod event;
mod fold;
mod spelling;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use event::{
    ActionEvent, ActionOutcome, DutRef, EndState, EndStateEvent, Enter, Event, EventBody,
    FaultEvent, FaultKind, Flow, Header, InputKind, InputRef, Leave, LimitRefusal, LimitRule,
    LineOutcome, Mode, PreconditionCause, RECORD_VERSION, ReadCause, ReadEvent, ReadValue,
    RefusalError, RefusalStage, Refused, RefusedDiagnostic, RoleRef, SafeChannelLine, SafeEvent,
    SafePlanEvent, SafePlanLine, ScopeKind, Tool, UnboundNote, VerdictEvent, WaitEvent,
};
pub use fold::{
    EndStateResult, ExitCode, FoldError, LineResult, RunResult, TestResult, exit_code, fold,
};
