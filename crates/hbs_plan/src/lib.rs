//! Binding and planning: arguments bound to schemas, byte-range diagnostics and the plan IR
//! (contract 43).
//!
//! The description document is `docs/interfaces/hbs_plan.md`. This is the contract skeleton:
//! the plan types, their accessors, [`Plan::into_runnable`] and the spelling table of the
//! binding kinds are real. [`build`] answers with a plan whose one diagnostic has the stage
//! kind until the stage-1 implementation package fills it.
//!
//! A plan is a name for what will run, not a permission: the engine's guard reads the
//! declarations of the registry and the DUT profile for every call.

mod build;
mod kind;
mod plan;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use build::build;
pub use kind::PlanKind;
pub use plan::{
    Invoke, Observation, ObserveMode, Observer, Plan, PlanInput, PlanNode, PlanNodeKind, PlanRole,
    PlanSafe, PlanTest, PlanTestExpr, PlanWindow, RunnablePlan, SourceMap,
};
