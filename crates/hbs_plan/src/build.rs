//! Binding a script to the registry and the DUT profile.

use crate::kind::stage_stub;
use crate::plan::{Plan, PlanInput};

/// Builds the plan of one test file. Never fails: everything that does not bind is a
/// diagnostic of the plan (description document, sections 4 to 6).
///
/// Skeleton: a plan without roles and tests whose one diagnostic has the stage kind, so that
/// no plan built here is runnable.
pub fn build(_input: &PlanInput<'_>) -> Plan {
    Plan::stub(stage_stub("hbs_plan::build"))
}
