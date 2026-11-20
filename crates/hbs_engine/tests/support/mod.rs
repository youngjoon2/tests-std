//! Helpers of the tests: the scenarios of plan 1.3 as a table of the hand-made fixtures of
//! contracts 16, 19 and 43. Nothing here is the code under test.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_board_a, dut_board_a_foreign};
use hbs_plan::fixtures::{
    plan_fail_current, plan_fail_teardown, plan_foreign_setpoint, plan_limit_static,
    plan_no_verdict, plan_nothing, plan_pass, plan_peer_faults, plan_sim_lost,
    runnable_fail_current, runnable_fail_teardown, runnable_foreign_setpoint, runnable_no_verdict,
    runnable_nothing, runnable_pass, runnable_peer_faults, runnable_sim_lost,
};
use hbs_plan::{Plan, RunnablePlan};
use hbs_record::Event;
use hbs_record::fixtures::{
    events_fail_current, events_fail_teardown, events_foreign_setpoint, events_limit_static,
    events_no_verdict, events_nothing, events_pass, events_peer_faults, events_sim_lost,
};

/// One scenario: its record as typed events, its plan, and the DUT profile it ran with.
pub struct Scenario {
    pub id: &'static str,
    pub events: fn() -> Vec<Event>,
    pub plan: fn() -> Plan,
    /// `None` for the one scenario whose plan is not runnable (`limit_static`).
    pub runnable: Option<fn() -> RunnablePlan>,
    pub dut: fn() -> DutProfile,
}

pub fn scenarios() -> Vec<Scenario> {
    let scenario = |id, events, plan, runnable, dut| Scenario {
        id,
        events,
        plan,
        runnable,
        dut,
    };
    vec![
        scenario(
            "pass",
            events_pass,
            plan_pass,
            Some(runnable_pass),
            dut_board_a,
        ),
        scenario(
            "fail_current",
            events_fail_current,
            plan_fail_current,
            Some(runnable_fail_current),
            dut_board_a,
        ),
        scenario(
            "fail_teardown",
            events_fail_teardown,
            plan_fail_teardown,
            Some(runnable_fail_teardown),
            dut_board_a,
        ),
        scenario(
            "limit_static",
            events_limit_static,
            plan_limit_static,
            None,
            dut_board_a,
        ),
        scenario(
            "foreign_setpoint",
            events_foreign_setpoint,
            plan_foreign_setpoint,
            Some(runnable_foreign_setpoint),
            dut_board_a_foreign,
        ),
        scenario(
            "nothing",
            events_nothing,
            plan_nothing,
            Some(runnable_nothing),
            dut_board_a,
        ),
        scenario(
            "no_verdict",
            events_no_verdict,
            plan_no_verdict,
            Some(runnable_no_verdict),
            dut_board_a,
        ),
        scenario(
            "peer_faults",
            events_peer_faults,
            plan_peer_faults,
            Some(runnable_peer_faults),
            dut_board_a,
        ),
        scenario(
            "sim_lost",
            events_sim_lost,
            plan_sim_lost,
            Some(runnable_sim_lost),
            dut_board_a,
        ),
    ]
}
