//! Hand-made fixtures of contract 19 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - The reference records `fixtures/s1/runs/<id>.run.jsonl` of the seven simulator scenarios
//!   and the two replay-peer scenarios of plan 1.3, `variants.lines` and the digest file
//!   `fixtures/s1/digests/runs.txt`, embedded.
//! - `events_<id>()`: the typed form of a reference record, line for line;
//!   [`line_variants`] the typed form of `variants.lines`; [`events_truncated`] the record of
//!   `pass` cut before its tail.
//! - `result_<id>()` and `exit_<id>()`: what `fold` and `exit_code` must give for them.
//! - [`registry_digest`] and `run_input_digest_<id>()`: the digests the headers cite.
//! - One builder per plain struct a stage-2 contract widens ([`header`], [`tool`],
//!   [`dut_ref`], [`input_ref`], [`role_ref`], [`refused`], [`refused_diagnostic`],
//!   [`fault_event`], [`safe_plan_line`], [`safe_plan_event`], [`enter`], [`leave`],
//!   [`unbound_note`], [`action_event`], [`read_value`], [`read_event`], [`wait_event`],
//!   [`verdict_event`], [`safe_channel_line`], [`safe_event`], [`end_state_event`], [`event`],
//!   [`line_result`], [`test_result`], [`end_state_result`], [`run_result`]): the value with
//!   every member a later contract adds "nothing declared" (S2-C plan W-3).
//!
//! - Stage 2 (S2-C3 row j1, `docs/interfaces/hbs_record.md` 16.5): the record of
//!   `demo_fan_limit` (`fixtures/s2/demo/runs/`) with [`events_demo_fan_limit`],
//!   [`result_demo_fan_limit`], [`exit_demo_fan_limit`] and the run input digest it cites, and
//!   the variants of record part B (`fixtures/s2/runs/variants.lines`, [`line_variants_b`]).
//! - Stage 2, the other seven reference records of contract 29 (`hbs_record.md` 16.5):
//!   `events_<id>()`, `result_<id>()`, `exit_<id>()` and `run_input_digest_<id>()` for
//!   `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair` and `demo_fan`, the
//!   attachment of `s3_cycle` ([`trace_s3_cycle`]) and the two digests of the example project
//!   the headers cite that no dependency of this crate holds ([`digest_pack_acme_relay8`],
//!   [`digest_image_ecu_a`]).
//! - FX-PORT: the reference records of record version 3 of the runs a lost port cut
//!   (`fixtures/s7/ports/`), with [`events_sim_lost_cut`], [`result_sim_lost_cut`],
//!   [`events_stream_faults_cut`] and [`result_stream_faults_cut`]: the records of `sim_lost` and
//!   `stream_faults` with the lines the loss cut, `not_evaluated(port_lost)`.
//! - FX-MEAS: the line report (`export_lines`) of `suite`, `sim_lost` of version 3 and
//!   `fixtures/s9/measurements/rails.run.jsonl`, written by hand ([`LINES_SUITE`],
//!   [`LINES_SIM_LOST_CUT`], [`LINES_RAILS`], and [`LINES_NONE`], the header row alone).
//! - FX-MEAS2: the report of export version 2 of a test whose deciding line is in a pack's group
//!   file (`fixtures/s9/measurements/group_fail.run.jsonl`, [`TEXT_RUN_GROUP_FAIL`]), written by
//!   hand ([`GROUP_FAIL_CSV`], [`GROUP_FAIL_JUNIT`]).
//! - SLOT-N2: the reports of those hand references as export version 3 and line report version
//!   2 write them ([`export_v3_of_v2`], [`line_export_v2_of_v1`]): the later version adds its
//!   column to the hand bytes of the version before and changes nothing else.
//!
//! Nothing here calls [`fold`](crate::fold) or [`exit_code`](crate::exit_code), and nothing
//! reads the embedded records: the typed and the byte forms were each written by hand, and
//! the codec's tests compare them. A helper that is given something it cannot build stops
//! with a `panic!` that names the fixture.

/// The record version of the reference records of the stages (`fixtures/s1`, `s2`, `s3`, and
/// `s7/export/bench-end.run.jsonl`) and of the typed fixtures built here from them: they are of
/// version 1, and the fold still reads them as they are. The writers now write
/// [`RECORD_VERSION`](crate::RECORD_VERSION) (FX-STOP). Later contract changes wrote hand
/// references of later versions beside them, which carry their own version: 3
/// (`fixtures/s7/ends`, `s7/paths`, `s7/ports`, `s8/procedure_layers`, `s9/measurements`) and 4
/// (`fixtures/s9/operator`).
pub const REFERENCE_RECORD: u32 = 1;

mod arming;
mod build;
mod build_b;
mod builders;
mod files;
mod group_evidence;
mod guard;
mod lines;
mod ports;
mod records_b;
mod results;
mod results_b;
mod scenarios;
mod stage2;
mod stage3;
mod variants;
mod versions;

pub use arming::{TEXT_ARMING_CHECKS, arming_checks};
pub use builders::{
    action_event, dut_ref, end_state_event, end_state_result, enter, event, fault_event, header,
    input_ref, leave, line_result, read_event, read_value, refused, refused_diagnostic, role_ref,
    run_result, safe_channel_line, safe_event, safe_plan_event, safe_plan_line, test_result, tool,
    unbound_note, verdict_event, wait_event,
};
pub use files::{
    TEXT_DIGESTS_RUNS, TEXT_RAW_RESULTS, TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN,
    TEXT_RUN_FOREIGN_SETPOINT, TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING,
    TEXT_RUN_PASS, TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST, TEXT_VARIANTS, registry_digest,
    run_input_digest_fail_current, run_input_digest_fail_teardown,
    run_input_digest_foreign_setpoint, run_input_digest_limit_static, run_input_digest_no_verdict,
    run_input_digest_nothing, run_input_digest_pass, run_input_digest_peer_faults,
    run_input_digest_sim_lost,
};
pub use group_evidence::{
    GROUP_FAIL_CSV, GROUP_FAIL_JUNIT, GROUP_FAIL_TEST_HEX, TEXT_GROUP_FAIL_TEST,
    TEXT_RUN_GROUP_FAIL,
};
pub use guard::{TEXT_GUARD_REFUSALS, guard_refusals};
pub use lines::{LINES_NONE, LINES_RAILS, LINES_SIM_LOST_CUT, LINES_SUITE};
pub use ports::{
    TEXT_RUN_A_SIM_LOST_CUT, TEXT_RUN_SIM_LOST_CUT, TEXT_RUN_STREAM_FAULTS_CUT,
    events_sim_lost_cut, events_stream_faults_cut, result_sim_lost_cut, result_stream_faults_cut,
};
pub use records_b::{
    TEXT_RAW_ITEMS_STREAM_FAULTS, TEXT_RUN_DEMO_FAN, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT,
    TEXT_RUN_S2_FLASH, TEXT_RUN_S3_CYCLE, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE,
    TEXT_TRACE_S3_CYCLE, digest_image_ecu_a, digest_pack_acme_relay8, events_demo_fan, events_pair,
    events_s1_boot, events_s2_flash, events_s3_cycle, events_stream_faults, events_suite,
    run_input_digest_demo_fan, run_input_digest_pair, run_input_digest_s1_boot,
    run_input_digest_s2_flash, run_input_digest_s3_cycle, run_input_digest_stream_faults,
    run_input_digest_suite, trace_s3_cycle,
};
pub use results::{
    exit_fail_current, exit_fail_teardown, exit_foreign_setpoint, exit_limit_static,
    exit_no_verdict, exit_nothing, exit_pass, exit_peer_faults, exit_sim_lost, exit_truncated,
    result_fail_current, result_fail_teardown, result_foreign_setpoint, result_limit_static,
    result_no_verdict, result_nothing, result_pass, result_peer_faults, result_sim_lost,
    result_truncated,
};
pub use results_b::{
    exit_demo_fan, exit_pair, exit_s1_boot, exit_s2_flash, exit_s3_cycle, exit_stream_faults,
    exit_suite, result_demo_fan, result_pair, result_s1_boot, result_s2_flash, result_s3_cycle,
    result_stream_faults, result_suite,
};
pub use scenarios::{
    events_fail_current, events_fail_teardown, events_foreign_setpoint, events_limit_static,
    events_no_verdict, events_nothing, events_pass, events_peer_faults, events_sim_lost,
    events_truncated,
};
pub use stage2::{
    TEXT_RUN_DEMO_FAN_LIMIT, TEXT_VARIANTS_B, events_demo_fan_limit, exit_demo_fan_limit,
    line_variants_b, result_demo_fan_limit, run_input_digest_demo_fan_limit,
};
pub use stage3::{
    TEXT_RUN_S3_DEMO_FAN_LIMIT, TEXT_RUN_S3_LIMIT_STATIC, TEXT_VARIANTS_C,
    events_s3_demo_fan_limit, events_s3_limit_static, exit_s3_demo_fan_limit, exit_s3_limit_static,
    line_variants_c, result_s3_demo_fan_limit, result_s3_limit_static,
};
pub use variants::line_variants;
pub use versions::{export_v3_of_v2, line_export_v2_of_v1};
