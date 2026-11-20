//! The plans of the scenario test files (plan 1.3), as `build` must give them for the
//! registry `registry_std()` and the DUT profile of the scenario.
//!
//! Lines are the 1-based physical lines of the test files. The texts after the line numbers
//! are the lines as written, after their indentation: a fixture stops with a `panic!` when a
//! line is not that text.

use hbs_schema::fixtures::{limit_note, volts};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_limit_static,
    digest_no_verdict, digest_pass, digest_peer_faults, document_fail_current,
    document_fail_teardown, document_foreign_setpoint, document_limit_static, document_no_verdict,
    document_pass, document_peer_faults,
};

use hbs_script::fixtures::digest_nothing;

use crate::fixtures::parts::{
    Action, File, a, action, bare, body, check, equals, in_range, limit_exceeded, lit, ms, observe,
    observer, s, set_12_2, setup, single, supply_role, teardown, test, v, wait, window,
    window_from_send, word,
};
use crate::{ObserveMode, Plan, PlanNode, PlanTest, RunnablePlan};

/// The plan as a runnable plan, without asking `into_runnable`: the fixtures of the runnable
/// scenarios. A test checks that `into_runnable` agrees.
fn runnable(plan: Plan) -> RunnablePlan {
    RunnablePlan::assemble(plan)
}

/// The test of `pass.hbt` whose `test` line is `first`, test number `k`: fourteen lines from
/// the `test` line, with `low` the lower end of the `expect` range as written (`0.1 A` or
/// `0.4 A`, `low_text` its spelling).
fn power_on_test(file: &File, first: u32, k: u32, title: &str, low: (i128, &str)) -> PlanTest {
    let (low_tenths, low_text) = low;
    let expect_text = format!("expect main.current in {low_text} .. 0.5 A");
    test(
        file,
        first,
        k,
        title,
        [
            vec![set_12_2(file, first + 3, setup(k))],
            vec![
                action(
                    file,
                    Action {
                        line: first + 4,
                        path: body(k),
                        text: "main.on",
                        role: "main",
                        verb: "on",
                        args: Vec::new(),
                        below_min: Vec::new(),
                        windows: vec![window(
                            file,
                            first + 5,
                            &body(k),
                            "within 1 s",
                            s(1, 0),
                            vec![
                                observer(
                                    file,
                                    first + 6,
                                    &body(k),
                                    &expect_text,
                                    ObserveMode::Expect,
                                    observe("main", "current", in_range(a(low_tenths, 1), a(5, 1))),
                                ),
                                observer(
                                    file,
                                    first + 7,
                                    &body(k),
                                    "always main.voltage in 11 V .. 13 V",
                                    ObserveMode::Always,
                                    observe("main", "voltage", in_range(v(11, 0), v(13, 0))),
                                ),
                            ],
                        )],
                    },
                ),
                wait(file, first + 8, body(k), "wait 100 ms", lit(ms(100, 0))),
                check(
                    file,
                    first + 9,
                    body(k),
                    "expect main.output == on",
                    observe("main", "output", equals(word("on"))),
                ),
            ],
            vec![bare(file, first + 11, teardown(k), "main", "off")],
        ],
    )
}

/// `pass.hbt`: one test; the `always` line carries the warning `window-from-send`.
pub fn plan_pass() -> Plan {
    let file = File::new("plan_pass", document_pass(), digest_pass());
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        vec![power_on_test(
            &file,
            3,
            1,
            "Power on draws nominal current",
            (1, "0.1 A"),
        )],
        vec![window_from_send(&file, 10)],
    )
}

pub fn runnable_pass() -> RunnablePlan {
    runnable(plan_pass())
}

/// `fail_current.hbt`: the test of `pass` with another title and the range `0.4 A .. 0.5 A`.
pub fn plan_fail_current() -> Plan {
    let file = File::new(
        "plan_fail_current",
        document_fail_current(),
        digest_fail_current(),
    );
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        vec![power_on_test(
            &file,
            3,
            1,
            "Power on draws high current",
            (4, "0.4 A"),
        )],
        vec![window_from_send(&file, 10)],
    )
}

pub fn runnable_fail_current() -> RunnablePlan {
    runnable(plan_fail_current())
}

/// `fail_teardown.hbt`: a test whose window holds one `always`, then the test of `pass`.
pub fn plan_fail_teardown() -> Plan {
    let file = File::new(
        "plan_fail_teardown",
        document_fail_teardown(),
        digest_fail_teardown(),
    );
    let first = test(
        &file,
        3,
        1,
        "Current is in range from the first sample",
        [
            vec![set_12_2(&file, 5, setup(1))],
            vec![action(
                &file,
                Action {
                    line: 6,
                    path: body(1),
                    text: "main.on",
                    role: "main",
                    verb: "on",
                    args: Vec::new(),
                    below_min: Vec::new(),
                    windows: vec![window(
                        &file,
                        7,
                        &body(1),
                        "within 1 s",
                        s(1, 0),
                        vec![observer(
                            &file,
                            8,
                            &body(1),
                            "always main.current in 0.1 A .. 0.5 A",
                            ObserveMode::Always,
                            observe("main", "current", in_range(a(1, 1), a(5, 1))),
                        )],
                    )],
                },
            )],
            vec![bare(&file, 10, teardown(1), "main", "off")],
        ],
    );
    let second = power_on_test(
        &file,
        12,
        2,
        "Power on draws nominal current after a failed test",
        (1, "0.1 A"),
    );
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        vec![first, second],
        vec![window_from_send(&file, 8), window_from_send(&file, 19)],
    )
}

pub fn runnable_fail_teardown() -> RunnablePlan {
    runnable(plan_fail_teardown())
}

/// `limit_static.hbt`: the `set` of the setup is bound, and `20V` is above the rail maximum.
/// The plan is not runnable; there is no `runnable_limit_static()`.
pub fn plan_limit_static() -> Plan {
    let file = File::new(
        "plan_limit_static",
        document_limit_static(),
        digest_limit_static(),
    );
    let planned = test(
        &file,
        3,
        1,
        "Setpoint above the rail maximum is refused",
        [
            vec![action(
                &file,
                Action {
                    line: 5,
                    path: setup(1),
                    text: "main.set voltage=20V limit=2A",
                    role: "main",
                    verb: "set",
                    args: vec![("voltage", lit(v(20, 0))), ("limit", lit(a(2, 0)))],
                    below_min: Vec::new(),
                    windows: Vec::new(),
                },
            )],
            Vec::new(),
            Vec::new(),
        ],
    );
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        vec![planned],
        vec![limit_exceeded(
            &file,
            5,
            "20V",
            limit_note(
                "rail.vbat.max",
                "voltage",
                volts(16, 0),
                volts(20, 0),
                "arg:voltage",
            ),
        )],
    )
}

/// `foreign_setpoint.hbt`: `main.on` without a setting; the teardown checks the output.
pub fn plan_foreign_setpoint() -> Plan {
    let file = File::new(
        "plan_foreign_setpoint",
        document_foreign_setpoint(),
        digest_foreign_setpoint(),
    );
    let planned = test(
        &file,
        3,
        1,
        "Output stays off when the setpoint is foreign",
        [
            Vec::new(),
            vec![bare(&file, 4, body(1), "main", "on")],
            vec![
                check(
                    &file,
                    6,
                    teardown(1),
                    "expect main.output == off",
                    observe("main", "output", equals(word("off"))),
                ),
                bare(&file, 7, teardown(1), "main", "off"),
            ],
        ],
    );
    single(
        file.digest(),
        "board_a_foreign",
        vec![supply_role("main")],
        vec![planned],
        Vec::new(),
    )
}

pub fn runnable_foreign_setpoint() -> RunnablePlan {
    runnable(plan_foreign_setpoint())
}

/// `nothing.hbt`: the role is bound; there is no test.
pub fn plan_nothing() -> Plan {
    single(
        digest_nothing(),
        "board_a",
        vec![supply_role("main")],
        Vec::new(),
        Vec::new(),
    )
}

pub fn runnable_nothing() -> RunnablePlan {
    runnable(plan_nothing())
}

/// `no_verdict.hbt`: no judging line; `5V` is below the rail minimum, which the static check
/// notes on the `set` (the read-back of `on` is a run-time matter).
pub fn plan_no_verdict() -> Plan {
    let file = File::new(
        "plan_no_verdict",
        document_no_verdict(),
        digest_no_verdict(),
    );
    let planned = test(
        &file,
        3,
        1,
        "Output switches without a check",
        [
            vec![action(
                &file,
                Action {
                    line: 5,
                    path: setup(1),
                    text: "main.set voltage=5V limit=2A",
                    role: "main",
                    verb: "set",
                    args: vec![("voltage", lit(v(5, 0))), ("limit", lit(a(2, 0)))],
                    below_min: vec![limit_note(
                        "rail.vbat.min",
                        "voltage",
                        volts(6, 0),
                        volts(5, 0),
                        "arg:voltage",
                    )],
                    windows: Vec::new(),
                },
            )],
            vec![
                bare(&file, 6, body(1), "main", "on"),
                wait(&file, 7, body(1), "wait 100 ms", lit(ms(100, 0))),
            ],
            vec![bare(&file, 9, teardown(1), "main", "off")],
        ],
    );
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        vec![planned],
        Vec::new(),
    )
}

pub fn runnable_no_verdict() -> RunnablePlan {
    runnable(plan_no_verdict())
}

/// `peer_faults.hbt`: ten short tests.
pub fn plan_peer_faults() -> Plan {
    let file = File::new(
        "plan_peer_faults",
        document_peer_faults(),
        digest_peer_faults(),
    );
    let test = |line: u32, k: u32, title: &str, nodes: Vec<PlanNode>| {
        test(&file, line, k, title, [Vec::new(), nodes, Vec::new()])
    };
    let output_on = |line: u32, k: u32| {
        check(
            &file,
            line,
            body(k),
            "expect main.output == on",
            observe("main", "output", equals(word("on"))),
        )
    };
    let first = PlanTest {
        setup: vec![set_12_2(&file, 5, setup(1))],
        ..test(
            3,
            1,
            "Output is switched on and left on",
            vec![bare(&file, 6, body(1), "main", "on")],
        )
    };
    let tests = vec![
        first,
        test(
            8,
            2,
            "Device rejects a setting",
            vec![set_12_2(&file, 9, body(2))],
        ),
        test(
            11,
            3,
            "Device fails a setting",
            vec![set_12_2(&file, 12, body(3))],
        ),
        test(
            14,
            4,
            "Request is not sent",
            vec![set_12_2(&file, 15, body(4))],
        ),
        test(
            17,
            5,
            "Adapter rejects a request",
            vec![set_12_2(&file, 18, body(5))],
        ),
        test(
            20,
            6,
            "Outcome of switching off is not known",
            vec![bare(&file, 21, body(6), "main", "off")],
        ),
        test(
            23,
            7,
            "Connection fails while switching off",
            vec![bare(&file, 24, body(7), "main", "off")],
        ),
        test(
            26,
            8,
            "Reading has an origin this version does not know",
            vec![output_on(27, 8)],
        ),
        test(
            29,
            9,
            "Reading has a value outside its type",
            vec![output_on(30, 9)],
        ),
        test(
            32,
            10,
            "Reading has no earlier time bound",
            vec![output_on(33, 10)],
        ),
    ];
    single(
        file.digest(),
        "board_a",
        vec![supply_role("main")],
        tests,
        Vec::new(),
    )
}

pub fn runnable_peer_faults() -> RunnablePlan {
    runnable(plan_peer_faults())
}

/// `sim_lost` runs `pass.hbt` with `board_a`: the plan of `pass`.
pub fn plan_sim_lost() -> Plan {
    plan_pass()
}

/// `sim_lost` runs `pass.hbt` with `board_a`: the runnable plan of `pass`.
pub fn runnable_sim_lost() -> RunnablePlan {
    runnable_pass()
}
