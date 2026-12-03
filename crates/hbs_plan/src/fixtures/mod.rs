//! Hand-made fixtures of contracts 43 and 25 (plan C-2): values built by hand, behind the
//! feature `fixtures`. No product path calls them.
//!
//! - `plan_<id>()` and `runnable_<id>()` of the stage-1 scenarios: the plan `build` gives for
//!   the test file of a scenario of S1-C plan 1.3, with `hbs_catalog::fixtures::registry_std()`
//!   and the scenario's DUT profile (`board_a`, `board_a_foreign` for `foreign_setpoint`),
//!   written in the widened IR of contract 25 with the content of contract 43. `sim_lost` runs
//!   `pass.hbt`.
//! - `plan_<id>()` and `runnable_<id>()` of the stage-2 scenarios (S2-C plan 1.3): the plan the
//!   binding of contract 25 must give (`description document`, section 10), and
//!   `TEXT_PLAN_<ID>`, the hand-written plan text of `fixtures/s2/plans/<id>.plan`.
//! - [`completion_cases`]: the one hand table of completion.
//! - [`csv_action_event_registry`]: the registry that maps the hand pair of an action and an
//!   event in both test formats (`TEXT_CSV_ACTION_EVENT_HBT`, `TEXT_CSV_ACTION_EVENT_CSV`).
//! - [`plan_every_form`]: a plan with every form of the plan text, for the test of `render`.
//! - [`check_cases`], [`error_corpus`]: the static checks of contract 25 as files with their
//!   findings, and the error corpus of design 6.9 with every finding it gives and its ten
//!   messages; `plan_<id>_s2()` and `runnable_<id>_s2()`: the stage-2 twins of the stage-1
//!   plans that those checks change (S2-C OD-20 (b)).
//! - The hand values of the contract 25 widening (description document 18.8): the form values
//!   `form_<case>()` of command lines, the projections [`projection_suite`] and
//!   [`projection_s3_cycle`], and [`plan_many_cycles`], a loop of a million cycles.
//!
//! Nothing here calls [`build`](crate::build), [`build_run`](crate::build_run),
//! [`into_runnable`](crate::Plan::into_runnable), [`render`](crate::render) or
//! [`complete`](crate::complete). Ranges and line ids come from the embedded test files
//! through `hbs_script::fixtures::token` and `line_id`; step references cite the digests of
//! `hbs_script::fixtures`.

mod checks;

/// A runnable plan from `plan` whatever its findings, as the hand plans of this module are made:
/// for the tests of an engine's own answer to a plan the planner refuses (judgment J177: a plan
/// with a slot is `not-in-this-stage`, and the engine refuses it too). No product path has a
/// runnable plan the planner refused.
pub fn runnable_despite_findings(plan: crate::Plan) -> crate::RunnablePlan {
    crate::RunnablePlan::assemble(plan)
}
mod completion;
mod csv;
mod forms;
mod parts;
mod scenarios;
mod shapes;
mod stage2;
mod stage3;

pub use checks::{
    At, CheckCase, CheckProfile, CorpusFile, Expected, TEXT_DUT_CHECK_ORDER, TEXT_DUT_CHECK_ROLES,
    TEXT_ERRORS_BOOT_DIAG, TEXT_ERRORS_BOOT_MESSAGES, TEXT_ERRORS_CYCLE_DIAG, check_cases,
    dut_check_order, dut_check_roles, error_corpus, plan_fail_current_s2, plan_fail_teardown_s2,
    plan_foreign_setpoint_s2, plan_pass_s2, plan_sim_lost_s2, runnable_fail_current_s2,
    runnable_fail_teardown_s2, runnable_foreign_setpoint_s2, runnable_pass_s2,
    runnable_sim_lost_s2,
};
pub use completion::{CaseProfile, CaseRegistry, CompletionCase, completion_cases};
pub use csv::{
    TEXT_CSV_ACTION_EVENT_CSV, TEXT_CSV_ACTION_EVENT_HBT, csv_action_event_registry, csv_key,
    csv_map, csv_wait_map,
};
pub use forms::plan_every_form;
pub use scenarios::{
    plan_fail_current, plan_fail_teardown, plan_foreign_setpoint, plan_limit_static,
    plan_no_verdict, plan_nothing, plan_pass, plan_peer_faults, plan_sim_lost,
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass, runnable_peer_faults, runnable_sim_lost,
};
pub use stage2::{
    TEXT_PLAN_DEMO_FAN, TEXT_PLAN_DEMO_FAN_LIMIT, TEXT_PLAN_EX_BOOT_ECU_A, TEXT_PLAN_EX_BOOT_ECU_B,
    TEXT_PLAN_PAIR, TEXT_PLAN_S1_BOOT, TEXT_PLAN_S2_FLASH, TEXT_PLAN_S3_CYCLE,
    TEXT_PLAN_STREAM_FAULTS, TEXT_PLAN_SUITE, plan_demo_fan, plan_demo_fan_limit,
    plan_ex_boot_ecu_a, plan_ex_boot_ecu_b, plan_pair, plan_s1_boot, plan_s2_flash, plan_s3_cycle,
    plan_stream_faults, plan_suite, runnable_demo_fan, runnable_ex_boot_ecu_a,
    runnable_ex_boot_ecu_b, runnable_pair, runnable_s1_boot, runnable_s2_flash, runnable_s3_cycle,
    runnable_stream_faults, runnable_suite,
};
pub use stage3::{
    TEXT_FORM_VENDOR, TEXT_MANY_CYCLES, digest_many_cycles, document_form_vendor,
    document_many_cycles, form_boot_reset, form_cycle_call, form_cycle_start, form_flash_load,
    form_suite_set, form_suite_set_without_profile, form_unbound_set, form_unknown_argument,
    form_unresolved_verb, form_vendor_action, plan_many_cycles, projection_s3_cycle,
    projection_suite, runnable_many_cycles,
};
