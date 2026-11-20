//! Hand-made fixtures of contract 43 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - `plan_<id>()`: the plan `build` must give for the test file of a scenario of plan 1.3,
//!   with the registry `hbs_catalog::fixtures::registry_std()` and the scenario's DUT profile
//!   (`board_a`, `board_a_foreign` for `foreign_setpoint`). `sim_lost` runs `pass.hbt`.
//! - `runnable_<id>()`: the same plan as a [`RunnablePlan`](crate::RunnablePlan), for every
//!   scenario whose plan is runnable (all but `limit_static`).
//!
//! Nothing here calls [`build`](crate::build) or [`into_runnable`](crate::Plan::into_runnable).
//! Ranges and line ids come from the embedded test files through
//! `hbs_script::fixtures::token` and `line_id`; step references cite
//! `hbs_script::fixtures::digest_<id>()`.

mod parts;
mod scenarios;

pub use scenarios::{
    plan_fail_current, plan_fail_teardown, plan_foreign_setpoint, plan_limit_static,
    plan_no_verdict, plan_nothing, plan_pass, plan_peer_faults, plan_sim_lost,
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass, runnable_peer_faults, runnable_sim_lost,
};
