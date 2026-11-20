//! Binding and planning: arguments bound to schemas, byte-range diagnostics and the plan IR
//! (contract 43).
//!
//! The description document is `docs/interfaces/hbs_plan.md`. [`build`] binds the script of
//! one `.hbt` file to the types of the registry and to the roles and limits of the DUT
//! profile, and gives the deterministic plan of the file with every diagnostic of the script
//! and of the binding. A line that does not bind has no node, and a diagnostic of the plan
//! says why; nothing missing is filled in. [`Plan::into_runnable`] lets only a plan without
//! errors and unresolved names run.
//!
//! A plan is a name for what will run, not a permission: the engine's guard reads the
//! declarations of the registry and the DUT profile for every call.

mod action;
mod build;
mod kind;
mod observe;
mod plan;
mod roles;
mod value;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use build::build;
pub use kind::PlanKind;
pub use plan::{
    Invoke, Observation, ObserveMode, Observer, Plan, PlanInput, PlanNode, PlanNodeKind, PlanRole,
    PlanSafe, PlanTest, PlanTestExpr, PlanWindow, RunnablePlan, SourceMap,
};
