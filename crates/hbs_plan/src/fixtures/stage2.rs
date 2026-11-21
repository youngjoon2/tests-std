//! The plans of the stage-2 scenarios (S2-C plan 1.3) as the binding of contract 25 must give
//! them, and the plan texts of `fixtures/s2/plans/`.
//!
//! The example scenarios bind against the stage-2 std pack (`hbs_catalog::fixtures::
//! std_registry()`) and the profile `ecu_a` (`ex_boot` also `ecu_b`) of
//! `hbs_bench::fixtures`; the demo scenarios against `registry_demo()` and `rig_a`. Lines are
//! the 1-based physical lines of the files; the text after a line number is the line as
//! written after its indentation (a trailing comment is not part of it).

use hbs_schema::fixtures::{decimal, limit_note, type_name};
use hbs_schema::{Dimension, EffectClass, Quantity, ScopeSeg, SkipReason, Unit, Value, ValueType};
use hbs_script::fixtures::{
    digest_boot, digest_demo_fan, digest_demo_fan_limit, digest_demo_spin_up, digest_pair_a,
    digest_pair_b, digest_power, digest_s1_boot, digest_s2_flash, digest_s3_cycle,
    digest_stream_faults, digest_suite, document_boot, document_demo_fan, document_demo_fan_limit,
    document_demo_spin_up, document_pair_a, document_pair_b, document_power, document_s1_boot,
    document_s2_flash, document_s3_cycle, document_stream_faults, document_suite,
};
use hbs_script::{CompareOp, OnFail};

use crate::fixtures::parts::binding;
use crate::fixtures::parts::{
    File, a, body, check, fixed_role, inside, lit, ms, s, setup, supply_role, teardown, v, word,
};
use crate::fixtures::shapes::{
    Called, Head, NO_DATA, ONE, Scope, Within, after_action, between, call, compare, contains, dut,
    entry, event, idle_role, invoke, is, judge, let_entry, level, node, observation, pack_command,
    plain, plan_of, positioned_role, reading, slot, start, step_block, tagged, test_with, text,
    within,
};
use crate::{
    CallOrigin, ObserveMode, Plan, PlanKind, PlanNode, PlanNodeKind, PlanRole, PlanTestExpr,
    PlanValue, RunnablePlan, SlotId, SlotKind, WindowAnchor,
};

/// The plan text of `s1_boot` (`fixtures/s2/plans/s1_boot.plan`).
pub const TEXT_PLAN_S1_BOOT: &str = include_str!("../../../../fixtures/s2/plans/s1_boot.plan");
/// The plan text of `s2_flash`.
pub const TEXT_PLAN_S2_FLASH: &str = include_str!("../../../../fixtures/s2/plans/s2_flash.plan");
/// The plan text of `s3_cycle`.
pub const TEXT_PLAN_S3_CYCLE: &str = include_str!("../../../../fixtures/s2/plans/s3_cycle.plan");
/// The plan text of `suite`.
pub const TEXT_PLAN_SUITE: &str = include_str!("../../../../fixtures/s2/plans/suite.plan");
/// The plan text of `stream_faults`.
pub const TEXT_PLAN_STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/plans/stream_faults.plan");
/// The plan text of `pair`.
pub const TEXT_PLAN_PAIR: &str = include_str!("../../../../fixtures/s2/plans/pair.plan");
/// The plan text of `ex_boot` with `ecu_a`.
pub const TEXT_PLAN_EX_BOOT_ECU_A: &str =
    include_str!("../../../../fixtures/s2/plans/ex_boot_ecu_a.plan");
/// The plan text of `ex_boot` with `ecu_b`.
pub const TEXT_PLAN_EX_BOOT_ECU_B: &str =
    include_str!("../../../../fixtures/s2/plans/ex_boot_ecu_b.plan");
/// The plan text of `demo_fan`.
pub const TEXT_PLAN_DEMO_FAN: &str = include_str!("../../../../fixtures/s2/plans/demo_fan.plan");
/// The plan text of `demo_fan_limit`.
pub const TEXT_PLAN_DEMO_FAN_LIMIT: &str =
    include_str!("../../../../fixtures/s2/plans/demo_fan_limit.plan");

/// The plan as a runnable plan, without asking `into_runnable`.
fn runnable(plan: Plan) -> RunnablePlan {
    RunnablePlan::assemble(plan)
}

/// A role of the example profiles `ecu_a` and `ecu_b` (the same roles, `ecu_b` inherits them).
fn ecu_role(role: &str) -> PlanRole {
    match role {
        "main" => supply_role("main"),
        "ign" => positioned_role(
            "ign",
            "relay",
            "open",
            "open",
            EffectClass::DeEnergize,
            "state",
            "open",
        ),
        "uart" => fixed_role(
            "uart",
            "console",
            "close",
            EffectClass::DeEnergize,
            "state",
            "closed",
        ),
        "bus" => fixed_role(
            "bus",
            "can",
            "bus_off",
            EffectClass::DeEnergize,
            "state",
            "off",
        ),
        "probe" => idle_role("probe", "debugger", "leave"),
        other => panic!("ecu_role: the example profiles have no role `{other}`"),
    }
}

fn ecu_roles(roles: &[&str]) -> Vec<PlanRole> {
    roles.iter().map(|role| ecu_role(role)).collect()
}

/// `main.set voltage=$dut.rail.vbat.nominal limit=<limit>` at line `line`.
fn set_nominal(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    nominal: Value,
    limit: Value,
) -> PlanNode {
    invoke(
        file,
        line,
        path,
        written,
        ("main", "set"),
        vec![
            (
                "voltage",
                crate::fixtures::shapes::dut("rail.vbat.nominal", nominal),
            ),
            ("limit", lit(limit)),
        ],
        Vec::new(),
    )
}

/// `<value> rpm` of the demo pack's dimension `demo.rotation`.
fn rpm(value: i128) -> Value {
    Value::Quantity(Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: Dimension::Pack(type_name("demo.rotation")),
            factor: decimal(1, 0),
        },
    })
}

/// The `BOOT OK` banner of the example profiles (`var.boot_banner`).
fn banner() -> PlanValue {
    dut("var.boot_banner", text("BOOT OK"))
}

/// `expect main.current in 0.1 A .. 0.5 A for 200 ms` at line `line`, in a window.
fn current_held(file: &File, line: u32, path: &[ScopeSeg]) -> crate::WindowEntry {
    entry(judge(
        file,
        line,
        path,
        "expect main.current in 0.1 A .. 0.5 A for 200 ms",
        ObserveMode::Expect,
        observation(
            level("main", "current", ONE),
            between(lit(a(1, 1)), lit(a(5, 1))),
        ),
        Some(ms(200, 0)),
        false,
    ))
}

/// `expect uart.line contains <value>` at line `line`, in a window.
fn line_contains(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    value: PlanValue,
) -> crate::WindowEntry {
    entry(judge(
        file,
        line,
        path,
        written,
        ObserveMode::Expect,
        observation(event("uart", "line", "text", Vec::new()), contains(value)),
        None,
        false,
    ))
}

/// `wait until probe.var name="boot_state" == 3 timeout 5 s` at line `line`.
fn boot_state(file: &File, line: u32, path: &[ScopeSeg]) -> PlanNode {
    node(
        file,
        line,
        path,
        "wait until probe.var name=\"boot_state\" == 3 timeout 5 s",
        PlanNodeKind::WaitUntil {
            observation: observation(
                reading(
                    "probe",
                    "var",
                    "var",
                    vec![("name", lit(text("boot_state")))],
                    hbs_catalog::ReadingClass::Level,
                    ONE,
                ),
                compare(CompareOp::Eq, lit(Value::Int(3))),
            ),
            timeout: lit(s(5, 0)),
        },
    )
}

/// `expect probe.read32 addr=0x20000000 == 0xCAFE0001` at line `line`: the mask is the type's
/// default (S2-C decisions 23 item 7).
fn marker(file: &File, line: u32, path: Vec<ScopeSeg>) -> PlanNode {
    check(
        file,
        line,
        path,
        "expect probe.read32 addr=0x20000000 == 0xCAFE0001",
        observation(
            reading(
                "probe",
                "read32",
                "read32",
                vec![
                    ("addr", lit(Value::Address(0x2000_0000))),
                    ("mask", PlanValue::Default(Value::Int(0xFFFF_FFFF))),
                ],
                hbs_catalog::ReadingClass::Level,
                None,
            ),
            compare(CompareOp::Eq, lit(Value::Int(0xCAFE_0001))),
        ),
    )
}

/// `probe.load image=$dut.image.app` at line `line`, with the image path of the profile; the
/// `verify` the line does not write is the type's default.
fn load(file: &File, line: u32, path: &[ScopeSeg], image: &str) -> PlanNode {
    invoke(
        file,
        line,
        path,
        "probe.load image=$dut.image.app",
        ("probe", "load"),
        vec![
            ("image", dut("image.app", Value::Path(image.to_owned()))),
            ("verify", PlanValue::Default(Value::Bool(true))),
        ],
        Vec::new(),
    )
}

/// `s1_boot` with `ecu_a`: two steps; the ignition's window holds the banner and the current.
pub fn plan_s1_boot() -> Plan {
    let file = File::new("plan_s1_boot", document_s1_boot(), digest_s1_boot());
    let in_test = body(1);
    let first = inside(&in_test, ScopeSeg::Step(1));
    let second = inside(&in_test, ScopeSeg::Step(2));
    let down = teardown(1);
    let test = test_with(
        &file,
        6,
        1,
        "Power-on boot check",
        tagged(vec!["smoke", "power"]),
        [
            Vec::new(),
            vec![
                step_block(
                    &file,
                    10,
                    &first,
                    "Apply power",
                    vec![
                        set_nominal(
                            &file,
                            11,
                            &first,
                            "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                            v(12, 0),
                            a(2, 0),
                        ),
                        plain(&file, 12, &first, "main", "on"),
                    ],
                ),
                step_block(
                    &file,
                    14,
                    &second,
                    "Ignition on, DUT boots",
                    vec![invoke(
                        &file,
                        15,
                        &second,
                        "ign.close",
                        ("ign", "close"),
                        Vec::new(),
                        vec![within(
                            &file,
                            16,
                            &second,
                            "within 3 s",
                            after_action(s(3, 0)),
                            vec![
                                line_contains(
                                    &file,
                                    17,
                                    &second,
                                    "expect uart.line contains $dut.var.boot_banner",
                                    banner(),
                                ),
                                current_held(&file, 18, &second),
                            ],
                        )],
                    )],
                ),
            ],
            vec![
                plain(&file, 21, &down, "ign", "open"),
                plain(&file, 22, &down, "main", "off"),
            ],
        ],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        ecu_roles(&["main", "ign", "uart"]),
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        Vec::new(),
    )
}

pub fn runnable_s1_boot() -> RunnablePlan {
    runnable(plan_s1_boot())
}

/// `s2_flash` with `ecu_a`: the debugger loads the image of the profile, waits for the boot
/// state and checks the marker. The debugger's position `leave` sends nothing.
pub fn plan_s2_flash() -> Plan {
    let file = File::new("plan_s2_flash", document_s2_flash(), digest_s2_flash());
    let in_test = body(1);
    let first = inside(&in_test, ScopeSeg::Step(1));
    let second = inside(&in_test, ScopeSeg::Step(2));
    let up = setup(1);
    let down = teardown(1);
    let test = test_with(
        &file,
        4,
        1,
        "Flash and run",
        tagged(vec!["flash", "debugger"]),
        [
            vec![
                set_nominal(
                    &file,
                    9,
                    &up,
                    "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                    v(12, 0),
                    a(2, 0),
                ),
                plain(&file, 10, &up, "main", "on"),
                plain(&file, 11, &up, "probe", "connect"),
            ],
            vec![
                step_block(
                    &file,
                    13,
                    &first,
                    "Download and start",
                    vec![
                        load(&file, 14, &first, "../build/ecu_a/app.elf"),
                        plain(&file, 15, &first, "probe", "go"),
                        boot_state(&file, 16, &first),
                    ],
                ),
                step_block(
                    &file,
                    18,
                    &second,
                    "Check the marker",
                    vec![marker(&file, 19, second.clone())],
                ),
            ],
            vec![
                plain(&file, 22, &down, "probe", "halt"),
                plain(&file, 23, &down, "main", "off"),
            ],
        ],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        ecu_roles(&["main", "probe"]),
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        Vec::new(),
    )
}

pub fn runnable_s2_flash() -> RunnablePlan {
    runnable(plan_s2_flash())
}

/// `s3_cycle` with `ecu_a` (`ecu_b` listed): the loop over three off times holds a step whose
/// call expands the file's group `power_cycle` with `psu` bound to `main` and `off_time` to the
/// loop variable; the call's window counts from the end of the call.
pub fn plan_s3_cycle() -> Plan {
    let file = File::new("plan_s3_cycle", document_s3_cycle(), digest_s3_cycle());
    let in_test = body(1);
    let first = inside(&in_test, ScopeSeg::Step(1));
    let called = inside(&first, ScopeSeg::Call(24));
    let up = setup(1);
    let down = teardown(1);
    let slots = vec![
        slot(
            &file,
            (20, &up, "start bus.log as trace"),
            0,
            "trace",
            SlotKind::Handle,
            None,
        ),
        slot(
            &file,
            (22, &in_test, "for each off_time in 100 ms, 1 s, 5 s"),
            1,
            "off_time",
            SlotKind::LoopVariable,
            Some(ValueType::Quantity(Dimension::Duration)),
        ),
    ];
    let cycle = call(
        &file,
        24,
        &called,
        "call power_cycle psu=main off_time=$off_time",
        Called {
            name: "power_cycle",
            origin: CallOrigin::File { file: 0 },
            args: vec![("off_time", PlanValue::Slot(SlotId(1)))],
            roles: vec![("psu", "main")],
            nodes: vec![
                invoke(
                    &file,
                    8,
                    &called,
                    "psu.off",
                    ("main", "off"),
                    Vec::new(),
                    Vec::new(),
                ),
                node(
                    &file,
                    9,
                    &called,
                    "wait $off_time",
                    PlanNodeKind::Wait {
                        duration: PlanValue::Slot(SlotId(1)),
                    },
                ),
                invoke(
                    &file,
                    10,
                    &called,
                    "psu.on",
                    ("main", "on"),
                    Vec::new(),
                    Vec::new(),
                ),
            ],
            windows: vec![within(
                &file,
                25,
                &first,
                "within 500 ms",
                Within {
                    anchor: WindowAnchor::Call,
                    delay: None,
                    length: ms(500, 0),
                    full: false,
                },
                vec![entry(judge(
                    &file,
                    26,
                    &first,
                    "expect bus.frame id=0x123",
                    ObserveMode::Expect,
                    observation(
                        event("bus", "frame", "data", vec![("id", lit(Value::Int(0x123)))]),
                        PlanTestExpr::Occurs,
                    ),
                    None,
                    false,
                ))],
            )],
        },
    );
    let test = test_with(
        &file,
        12,
        1,
        "Power-cycle regression",
        Head {
            duts: vec!["ecu_a", "ecu_b"],
            ..tagged(vec!["regression", "can"])
        },
        [
            vec![
                set_nominal(
                    &file,
                    18,
                    &up,
                    "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                    v(12, 0),
                    a(2, 0),
                ),
                plain(&file, 19, &up, "main", "on"),
                start(&file, 20, &up, "start bus.log as trace", ("bus", "log"), 0),
            ],
            vec![node(
                &file,
                22,
                &in_test,
                "for each off_time in 100 ms, 1 s, 5 s",
                PlanNodeKind::ForEach {
                    slot: SlotId(1),
                    values: vec![lit(ms(100, 0)), lit(s(1, 0)), lit(s(5, 0))],
                    nodes: vec![step_block(
                        &file,
                        23,
                        &first,
                        "Power cycle and bus recovery",
                        vec![cycle],
                    )],
                },
            )],
            vec![
                node(
                    &file,
                    29,
                    &down,
                    "stop trace",
                    PlanNodeKind::Stop { slot: SlotId(0) },
                ),
                node(
                    &file,
                    30,
                    &down,
                    "attach trace",
                    PlanNodeKind::Attach { slot: SlotId(0) },
                ),
                plain(&file, 31, &down, "main", "off"),
            ],
        ],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        ecu_roles(&["main", "bus"]),
        slots,
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        Vec::new(),
    )
}

pub fn runnable_s3_cycle() -> RunnablePlan {
    runnable(plan_s3_cycle())
}

/// `suite` with `ecu_a`: the file setup and teardown, three tests. The first holds two `let`
/// lines, two windows on one action, a `wait until`, a block window, a check against a `let`
/// and a `repeat`, and leaves the ignition closed (`left-held`); its `never` follows
/// `ign.close`, which the declarations do not confirm, because `ign` does not need
/// `readback` (`stimulus-unconfirmed`, S2-C decisions 39 item 1). The second watches the
/// banner and continues after a failure; the third applies to `ecu_b` only and is skipped.
pub fn plan_suite() -> Plan {
    let file = File::new("plan_suite", document_suite(), digest_suite());
    let first = body(1);
    let second = body(2);
    let file_up = vec![ScopeSeg::File, ScopeSeg::Setup];
    let file_down = vec![ScopeSeg::File, ScopeSeg::Teardown];
    let slots = vec![
        slot(
            &file,
            (16, &first, "let idle = main.current"),
            0,
            "idle",
            SlotKind::Let,
            Some(ValueType::Quantity(Dimension::Current)),
        ),
        slot(
            &file,
            (20, &first, "let banner = uart.line"),
            1,
            "banner",
            SlotKind::Let,
            Some(ValueType::Text),
        ),
    ];
    let boot = test_with(
        &file,
        13,
        1,
        "Boot windows",
        tagged(vec!["suite"]),
        [
            Vec::new(),
            vec![
                node(
                    &file,
                    16,
                    &first,
                    "let idle = main.current",
                    PlanNodeKind::Let {
                        slot: SlotId(0),
                        reading: level("main", "current", None),
                    },
                ),
                invoke(
                    &file,
                    17,
                    &first,
                    "ign.close",
                    ("ign", "close"),
                    Vec::new(),
                    vec![
                        within(
                            &file,
                            18,
                            &first,
                            "within 3 s",
                            after_action(s(3, 0)),
                            vec![
                                line_contains(
                                    &file,
                                    19,
                                    &first,
                                    "expect uart.line contains \"BOOT OK\"",
                                    lit(text("BOOT OK")),
                                ),
                                let_entry(
                                    &file,
                                    20,
                                    &first,
                                    "let banner = uart.line",
                                    1,
                                    event("uart", "line", "text", Vec::new()),
                                ),
                            ],
                        ),
                        within(
                            &file,
                            21,
                            &first,
                            "within 200 ms .. 1 s full",
                            Within {
                                anchor: WindowAnchor::Action,
                                delay: Some(ms(200, 0)),
                                length: s(1, 0),
                                full: true,
                            },
                            vec![
                                current_held(&file, 22, &first),
                                entry(judge(
                                    &file,
                                    23,
                                    &first,
                                    "never bus.frame id=0x7FF",
                                    ObserveMode::Never,
                                    observation(
                                        event(
                                            "bus",
                                            "frame",
                                            "data",
                                            vec![("id", lit(Value::Int(0x7FF)))],
                                        ),
                                        PlanTestExpr::Occurs,
                                    ),
                                    None,
                                    // `ign.close` is confirmed by `state`, whose origin rests
                                    // on `readback`, which `ecu_a`'s `ign` does not need.
                                    true,
                                )),
                            ],
                        ),
                    ],
                ),
                node(
                    &file,
                    24,
                    &first,
                    "wait until main.current > 0.1 A timeout 2 s",
                    PlanNodeKind::WaitUntil {
                        observation: observation(
                            level("main", "current", ONE),
                            compare(CompareOp::Gt, lit(a(1, 1))),
                        ),
                        timeout: lit(s(2, 0)),
                    },
                ),
                node(
                    &file,
                    25,
                    &first,
                    "within 500 ms",
                    PlanNodeKind::Window(within(
                        &file,
                        25,
                        &first,
                        "within 500 ms",
                        Within {
                            anchor: WindowAnchor::Block,
                            delay: None,
                            length: ms(500, 0),
                            full: false,
                        },
                        vec![entry(judge(
                            &file,
                            26,
                            &first,
                            "always main.voltage in 11 V .. 13 V",
                            ObserveMode::Always,
                            observation(
                                level("main", "voltage", ONE),
                                between(lit(v(11, 0)), lit(v(13, 0))),
                            ),
                            None,
                            false,
                        ))],
                    )),
                ),
                check(
                    &file,
                    27,
                    first.clone(),
                    "expect main.current > $idle",
                    observation(
                        level("main", "current", None),
                        compare(CompareOp::Gt, PlanValue::Slot(SlotId(0))),
                    ),
                ),
                node(
                    &file,
                    28,
                    &first,
                    "repeat 3",
                    PlanNodeKind::Repeat {
                        count: lit(Value::Int(3)),
                        nodes: vec![
                            invoke(
                                &file,
                                29,
                                &first,
                                "uart.send_line text=\"status\"",
                                ("uart", "send_line"),
                                vec![("text", lit(text("status")))],
                                Vec::new(),
                            ),
                            check(
                                &file,
                                30,
                                first.clone(),
                                "expect uart.state == open",
                                observation(level("uart", "state", None), is(word("open"))),
                            ),
                        ],
                    },
                ),
            ],
            Vec::new(),
        ],
    );
    let glitch_first = inside(&second, ScopeSeg::Step(1));
    let glitch_second = inside(&second, ScopeSeg::Step(2));
    let glitch = test_with(
        &file,
        32,
        2,
        "Ignition glitch",
        Head {
            on_fail: OnFail::Continue,
            watches: vec![judge(
                &file,
                36,
                &second,
                "watch never uart.line contains \"BOOT OK\"",
                ObserveMode::Never,
                observation(
                    event("uart", "line", "text", Vec::new()),
                    contains(lit(text("BOOT OK"))),
                ),
                None,
                false,
            )],
            ..tagged(vec!["suite"])
        },
        [
            Vec::new(),
            vec![
                step_block(
                    &file,
                    38,
                    &glitch_first,
                    "Current that never comes",
                    vec![node(
                        &file,
                        39,
                        &glitch_first,
                        "wait until main.current > 1 A timeout 500 ms",
                        PlanNodeKind::WaitUntil {
                            observation: observation(
                                level("main", "current", ONE),
                                compare(CompareOp::Gt, lit(a(1, 0))),
                            ),
                            timeout: lit(ms(500, 0)),
                        },
                    )],
                ),
                step_block(
                    &file,
                    41,
                    &glitch_second,
                    "Glitch",
                    vec![
                        plain(&file, 42, &glitch_second, "ign", "close"),
                        node(
                            &file,
                            43,
                            &glitch_second,
                            "wait 1 s",
                            PlanNodeKind::Wait {
                                duration: lit(s(1, 0)),
                            },
                        ),
                        check(
                            &file,
                            44,
                            glitch_second.clone(),
                            "expect main.current < 0.1 A",
                            observation(
                                level("main", "current", None),
                                compare(CompareOp::Lt, lit(a(1, 1))),
                            ),
                        ),
                    ],
                ),
            ],
            vec![plain(&file, 47, &teardown(2), "ign", "open")],
        ],
    );
    let other_profile = test_with(
        &file,
        49,
        3,
        "Second profile only",
        Head {
            duts: vec!["ecu_b"],
            skip: Some(SkipReason::NotApplicable),
            ..tagged(vec!["suite"])
        },
        [Vec::new(), Vec::new(), Vec::new()],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        ecu_roles(&["main", "ign", "uart", "bus"]),
        slots,
        vec![Scope {
            file: 0,
            setup: vec![
                set_nominal(
                    &file,
                    7,
                    &file_up,
                    "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                    v(12, 0),
                    a(2, 0),
                ),
                plain(&file, 8, &file_up, "main", "on"),
            ],
            teardown: vec![plain(&file, 11, &file_down, "main", "off")],
            tests: vec![boot, glitch, other_profile],
        }],
        vec![
            binding(PlanKind::LeftHeld, file.token(17, "ign.close", 1), NO_DATA),
            binding(
                PlanKind::StimulusUnconfirmed,
                file.token(23, "never", 1),
                NO_DATA,
            ),
        ],
    )
}

pub fn runnable_suite() -> RunnablePlan {
    runnable(plan_suite())
}

/// One step of `stream_faults`: an action line and one window under it.
struct FaultStep<'a> {
    title: &'a str,
    action: PlanNode,
}

/// `stream_faults` with `ecu_a`: seven steps, each an action with one window; the test
/// continues after a failure. The `never` after `uart.send_line`, which no reading confirms,
/// carries the mark and the warning `stimulus-unconfirmed`.
pub fn plan_stream_faults() -> Plan {
    let file = File::new(
        "plan_stream_faults",
        document_stream_faults(),
        digest_stream_faults(),
    );
    let in_test = body(1);
    let step = |k: u32| inside(&in_test, ScopeSeg::Step(k));
    let one_second = |line: u32, k: u32, entries| {
        within(
            &file,
            line,
            &step(k),
            "within 1 s",
            after_action(s(1, 0)),
            entries,
        )
    };
    let delayed = |line: u32, k: u32, entries| {
        within(
            &file,
            line,
            &step(k),
            "within 0 s .. 500 ms",
            Within {
                anchor: WindowAnchor::Action,
                delay: Some(s(0, 0)),
                length: ms(500, 0),
                full: false,
            },
            entries,
        )
    };
    let send_line = |line: u32, k: u32, said: &str, windows| {
        invoke(
            &file,
            line,
            &step(k),
            &format!("uart.send_line text=\"{said}\""),
            ("uart", "send_line"),
            vec![("text", lit(text(said)))],
            windows,
        )
    };
    let banner_line = |line: u32, k: u32, expected: &str| {
        line_contains(
            &file,
            line,
            &step(k),
            &format!("expect uart.line contains \"{expected}\""),
            lit(text(expected)),
        )
    };
    let steps = vec![
        FaultStep {
            title: "Item before the barrier",
            action: invoke(
                &file,
                11,
                &step(1),
                "ign.close",
                ("ign", "close"),
                Vec::new(),
                vec![one_second(12, 1, vec![banner_line(13, 1, "BOOT OK")])],
            ),
        },
        FaultStep {
            title: "Gap in the sequence",
            action: send_line(
                16,
                2,
                "status",
                vec![one_second(17, 2, vec![banner_line(18, 2, "OK")])],
            ),
        },
        FaultStep {
            title: "Foreign clock and items not understood",
            action: invoke(
                &file,
                21,
                &step(3),
                "bus.send id=0x100 data=hex\"01\"",
                ("bus", "send"),
                vec![
                    ("id", lit(Value::Int(0x100))),
                    ("data", lit(Value::Bytes(vec![0x01]))),
                ],
                vec![one_second(
                    22,
                    3,
                    vec![entry(judge(
                        &file,
                        23,
                        &step(3),
                        "expect bus.frame id=0x123",
                        ObserveMode::Expect,
                        observation(
                            event("bus", "frame", "data", vec![("id", lit(Value::Int(0x123)))]),
                            PlanTestExpr::Occurs,
                        ),
                        None,
                        false,
                    ))],
                )],
            ),
        },
        FaultStep {
            title: "Subscribe refused",
            action: invoke(
                &file,
                26,
                &step(4),
                "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                ("main", "set"),
                vec![
                    ("voltage", dut("rail.vbat.nominal", v(12, 0))),
                    ("limit", lit(a(2, 0))),
                ],
                vec![delayed(
                    27,
                    4,
                    vec![entry(judge(
                        &file,
                        28,
                        &step(4),
                        "never main.trip",
                        ObserveMode::Never,
                        observation(
                            event("main", "trip", "cause", Vec::new()),
                            PlanTestExpr::Occurs,
                        ),
                        None,
                        false,
                    ))],
                )],
            ),
        },
        FaultStep {
            title: "Mark refused",
            action: send_line(
                31,
                5,
                "again",
                vec![one_second(32, 5, vec![banner_line(33, 5, "AGAIN")])],
            ),
        },
        FaultStep {
            title: "Matching item of a weak origin",
            action: send_line(
                36,
                6,
                "quiet",
                vec![delayed(
                    37,
                    6,
                    vec![
                        entry(judge(
                            &file,
                            38,
                            &step(6),
                            "never uart.line contains \"PANIC\"",
                            ObserveMode::Never,
                            observation(
                                event("uart", "line", "text", Vec::new()),
                                contains(lit(text("PANIC"))),
                            ),
                            None,
                            true,
                        )),
                        banner_line(39, 6, "QUIET"),
                    ],
                )],
            ),
        },
        FaultStep {
            title: "Unknown subscription",
            action: invoke(
                &file,
                42,
                &step(7),
                "ign.open",
                ("ign", "open"),
                Vec::new(),
                vec![one_second(43, 7, vec![banner_line(44, 7, "BYE")])],
            ),
        },
    ];
    let lines = [10, 15, 20, 25, 30, 35, 41];
    let body_nodes = steps
        .into_iter()
        .zip(lines)
        .zip(1..)
        .map(|((fault, line), k)| {
            step_block(&file, line, &step(k), fault.title, vec![fault.action])
        })
        .collect();
    let test = test_with(
        &file,
        6,
        1,
        "Stream faults",
        Head {
            on_fail: OnFail::Continue,
            ..tagged(Vec::new())
        },
        [Vec::new(), body_nodes, Vec::new()],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        ecu_roles(&["main", "ign", "uart", "bus"]),
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        vec![binding(
            PlanKind::StimulusUnconfirmed,
            file.token(38, "never", 1),
            NO_DATA,
        )],
    )
}

pub fn runnable_stream_faults() -> RunnablePlan {
    runnable(plan_stream_faults())
}

/// `pair`: one run of `pair_a.hbt` and `pair_b.hbt` with `ecu_a` (plan OD-66 (a)): the roles of
/// both files, one file scope per file in argument order. The selection of `--tag pair` is
/// preflight's: the plan holds every test of both files.
pub fn plan_pair() -> Plan {
    let first = File::new("plan_pair", document_pair_a(), digest_pair_a());
    let second = File::at("plan_pair", document_pair_b(), digest_pair_b(), 1);
    let file_up = vec![ScopeSeg::File, ScopeSeg::Setup];
    let file_down = vec![ScopeSeg::File, ScopeSeg::Teardown];
    let supply_on = test_with(
        &first,
        10,
        1,
        "Supply on",
        tagged(vec!["pair"]),
        [
            Vec::new(),
            vec![check(
                &first,
                13,
                body(1),
                "expect main.voltage in 11 V .. 13 V",
                observation(
                    level("main", "voltage", None),
                    between(lit(v(11, 0)), lit(v(13, 0))),
                ),
            )],
            Vec::new(),
        ],
    );
    let still_open = test_with(
        &second,
        10,
        1,
        "Ignition still open",
        tagged(vec!["pair"]),
        [
            Vec::new(),
            vec![check(
                &second,
                13,
                body(1),
                "expect ign.state == open",
                observation(level("ign", "state", None), is(word("open"))),
            )],
            Vec::new(),
        ],
    );
    let console_open = test_with(
        &second,
        15,
        2,
        "Console open",
        tagged(vec!["manual"]),
        [
            Vec::new(),
            vec![check(
                &second,
                18,
                body(2),
                "expect uart.state == open",
                observation(level("uart", "state", None), is(word("open"))),
            )],
            Vec::new(),
        ],
    );
    plan_of(
        vec![first.digest(), second.digest()],
        "ecu_a",
        ecu_roles(&["main", "ign", "uart"]),
        Vec::new(),
        vec![
            Scope {
                file: 0,
                setup: vec![
                    set_nominal(
                        &first,
                        4,
                        &file_up,
                        "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                        v(12, 0),
                        a(2, 0),
                    ),
                    plain(&first, 5, &file_up, "main", "on"),
                ],
                teardown: vec![plain(&first, 8, &file_down, "main", "off")],
                tests: vec![supply_on],
            },
            Scope {
                file: 1,
                setup: vec![plain(&second, 5, &file_up, "ign", "close")],
                teardown: vec![plain(&second, 8, &file_down, "ign", "open")],
                tests: vec![still_open, console_open],
            },
        ],
        Vec::new(),
    )
}

pub fn runnable_pair() -> RunnablePlan {
    runnable(plan_pair())
}

/// `ex_boot`: `tests/boot.hbt` of design 14 with its import expanded, for the profile
/// `profile` with the rail nominal `nominal` and the image path `image`.
fn ex_boot(profile: &str, nominal: Value, image: &str) -> Plan {
    let boot = File::new("plan_ex_boot", document_boot(), digest_boot());
    let power = File::at("plan_ex_boot", document_power(), digest_power(), 1);
    let file_up = vec![ScopeSeg::File, ScopeSeg::Setup];
    let file_down = vec![ScopeSeg::File, ScopeSeg::Teardown];
    let called = inside(&file_up, ScopeSeg::Call(8));
    let power_up = call(
        &boot,
        8,
        &called,
        "call power_up psu=main sw=ign limit=2A",
        Called {
            name: "power_up",
            origin: CallOrigin::File { file: 1 },
            args: vec![("limit", lit(a(2, 0)))],
            roles: vec![("psu", "main"), ("sw", "ign")],
            nodes: vec![
                invoke(
                    &power,
                    6,
                    &called,
                    "psu.set voltage=$dut.rail.vbat.nominal limit=$limit",
                    ("main", "set"),
                    vec![
                        ("voltage", dut("rail.vbat.nominal", nominal)),
                        ("limit", lit(a(2, 0))),
                    ],
                    Vec::new(),
                ),
                invoke(
                    &power,
                    7,
                    &called,
                    "psu.on",
                    ("main", "on"),
                    Vec::new(),
                    Vec::new(),
                ),
                invoke(
                    &power,
                    8,
                    &called,
                    "sw.close",
                    ("ign", "close"),
                    Vec::new(),
                    Vec::new(),
                ),
            ],
            windows: Vec::new(),
        },
    );
    let started = inside(&body(1), ScopeSeg::Step(1));
    let banner_and_current = test_with(
        &boot,
        17,
        1,
        "Boot banner and current",
        Head {
            duts: vec!["ecu_a", "ecu_b"],
            ..tagged(Vec::new())
        },
        [
            Vec::new(),
            vec![step_block(
                &boot,
                21,
                &started,
                "Start the target",
                vec![
                    invoke(
                        &boot,
                        22,
                        &started,
                        "probe.reset mode=halt",
                        ("probe", "reset"),
                        vec![("mode", lit(word("halt")))],
                        Vec::new(),
                    ),
                    invoke(
                        &boot,
                        23,
                        &started,
                        "probe.go",
                        ("probe", "go"),
                        Vec::new(),
                        vec![within(
                            &boot,
                            24,
                            &started,
                            "within 3 s",
                            after_action(s(3, 0)),
                            vec![
                                line_contains(
                                    &boot,
                                    25,
                                    &started,
                                    "expect uart.line contains $dut.var.boot_banner",
                                    banner(),
                                ),
                                current_held(&boot, 26, &started),
                            ],
                        )],
                    ),
                ],
            )],
            Vec::new(),
        ],
    );
    let marker_in_ram = test_with(
        &boot,
        28,
        2,
        "Marker in RAM",
        tagged(Vec::new()),
        [
            Vec::new(),
            vec![boot_state(&boot, 30, &body(2)), marker(&boot, 31, body(2))],
            Vec::new(),
        ],
    );
    plan_of(
        vec![boot.digest(), power.digest()],
        profile,
        ecu_roles(&["main", "ign", "probe", "uart"]),
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: vec![
                power_up,
                plain(&boot, 9, &file_up, "probe", "connect"),
                load(&boot, 10, &file_up, image),
            ],
            teardown: vec![
                plain(&boot, 13, &file_down, "probe", "halt"),
                plain(&boot, 14, &file_down, "ign", "open"),
                plain(&boot, 15, &file_down, "main", "off"),
            ],
            tests: vec![banner_and_current, marker_in_ram],
        }],
        Vec::new(),
    )
}

/// `ex_boot` with `ecu_a` (`ecu_b` listed): the rail nominal is 12 V.
pub fn plan_ex_boot_ecu_a() -> Plan {
    ex_boot("ecu_a", v(12, 0), "../build/ecu_a/app.elf")
}

pub fn runnable_ex_boot_ecu_a() -> RunnablePlan {
    runnable(plan_ex_boot_ecu_a())
}

/// `ex_boot` with `ecu_b` (`ecu_a` listed): the rail nominal is 24 V, and `2A` equals the 2 A
/// rail limit of `ecu_b` and passes (design 14).
pub fn plan_ex_boot_ecu_b() -> Plan {
    ex_boot("ecu_b", v(24, 0), "../build/ecu_b/app.elf")
}

pub fn runnable_ex_boot_ecu_b() -> RunnablePlan {
    runnable(plan_ex_boot_ecu_b())
}

/// One call of the pack group `demo.spin_up` at line `line` of test `k` with the speed
/// `speed` (written `written`), and its one window.
fn spin_up(
    fan: &File,
    group: &File,
    line: u32,
    k: u32,
    speed: (i128, &str),
    window: crate::PlanWindow,
) -> PlanNode {
    let (value, written) = speed;
    let called = inside(&body(k), ScopeSeg::Call(line));
    call(
        fan,
        line,
        &called,
        &format!("call demo.spin_up fan=cooler speed={written}"),
        Called {
            name: "demo.spin_up",
            origin: pack_command("demo.spin_up", 1),
            args: vec![("speed", lit(rpm(value)))],
            roles: vec![("fan", "cooler")],
            nodes: vec![
                invoke(
                    group,
                    5,
                    &called,
                    "fan.set_speed speed=$speed",
                    ("cooler", "set_speed"),
                    vec![("speed", lit(rpm(value)))],
                    Vec::new(),
                ),
                invoke(
                    group,
                    6,
                    &called,
                    "fan.start",
                    ("cooler", "start"),
                    Vec::new(),
                    Vec::new(),
                ),
            ],
            windows: vec![window],
        },
    )
}

/// `demo_fan` with `rig_a`: the pack group `demo.spin_up` expanded twice from the pack's
/// command file, each call with a window that counts from the end of the call. The `never`
/// after the first call carries the mark and the warning `stimulus-unconfirmed`: the group's
/// `set_speed` names no reading that confirms it.
pub fn plan_demo_fan() -> Plan {
    let fan = File::new("plan_demo_fan", document_demo_fan(), digest_demo_fan());
    let group = File::at(
        "plan_demo_fan",
        document_demo_spin_up(),
        digest_demo_spin_up(),
        1,
    );
    let file_up = vec![ScopeSeg::File, ScopeSeg::Setup];
    let file_down = vec![ScopeSeg::File, ScopeSeg::Teardown];
    let call_window = |line: u32, k: u32, entries| {
        within(
            &fan,
            line,
            &body(k),
            "within 1 s",
            Within {
                anchor: WindowAnchor::Call,
                delay: None,
                length: s(1, 0),
                full: false,
            },
            entries,
        )
    };
    let spin = test_with(
        &fan,
        11,
        1,
        "Spin up",
        tagged(Vec::new()),
        [
            Vec::new(),
            vec![spin_up(
                &fan,
                &group,
                13,
                1,
                (1200, "1200rpm"),
                call_window(
                    14,
                    1,
                    vec![
                        entry(judge(
                            &fan,
                            15,
                            &body(1),
                            "expect cooler.speed in 1100 rpm .. 1300 rpm for 200 ms",
                            ObserveMode::Expect,
                            observation(
                                level("cooler", "speed", ONE),
                                between(lit(rpm(1100)), lit(rpm(1300))),
                            ),
                            Some(ms(200, 0)),
                            false,
                        )),
                        entry(judge(
                            &fan,
                            16,
                            &body(1),
                            "never cooler.alarm",
                            ObserveMode::Never,
                            observation(
                                event("cooler", "alarm", "code", Vec::new()),
                                PlanTestExpr::Occurs,
                            ),
                            None,
                            true,
                        )),
                    ],
                ),
            )],
            vec![plain(&fan, 18, &teardown(1), "cooler", "stop")],
        ],
    );
    let alarm = test_with(
        &fan,
        20,
        2,
        "Alarm above 2800 rpm",
        tagged(Vec::new()),
        [
            Vec::new(),
            vec![spin_up(
                &fan,
                &group,
                22,
                2,
                (2900, "2900rpm"),
                call_window(
                    23,
                    2,
                    vec![entry(judge(
                        &fan,
                        24,
                        &body(2),
                        "expect cooler.alarm.code == 7",
                        ObserveMode::Expect,
                        observation(
                            event("cooler", "alarm", "code", Vec::new()),
                            is(Value::Int(7)),
                        ),
                        None,
                        false,
                    ))],
                ),
            )],
            vec![plain(&fan, 26, &teardown(2), "cooler", "stop")],
        ],
    );
    plan_of(
        vec![fan.digest(), group.digest()],
        "rig_a",
        vec![supply_role("main"), demo_cooler()],
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: vec![
                set_nominal(
                    &fan,
                    5,
                    &file_up,
                    "main.set voltage=$dut.rail.vbat.nominal limit=1A",
                    v(12, 0),
                    a(1, 0),
                ),
                plain(&fan, 6, &file_up, "main", "on"),
            ],
            teardown: vec![plain(&fan, 9, &file_down, "main", "off")],
            tests: vec![spin, alarm],
        }],
        vec![binding(
            PlanKind::StimulusUnconfirmed,
            fan.token(16, "never", 1),
            NO_DATA,
        )],
    )
}

pub fn runnable_demo_fan() -> RunnablePlan {
    runnable(plan_demo_fan())
}

/// The role `cooler` of `rig_a`: the demo pack's type, safe by `stop`, confirmed by
/// `state == stopped`.
fn demo_cooler() -> PlanRole {
    fixed_role(
        "cooler",
        "demo.fan",
        "stop",
        EffectClass::DeEnergize,
        "state",
        "stopped",
    )
}

/// `demo_fan_limit` with `rig_a`: `3500rpm` is above the limit `fan_speed` that `rig_a` binds
/// to the pack's limit kind `speed`; the action keeps its node and the plan does not run.
/// There is no `runnable_demo_fan_limit()`.
pub fn plan_demo_fan_limit() -> Plan {
    let file = File::new(
        "plan_demo_fan_limit",
        document_demo_fan_limit(),
        digest_demo_fan_limit(),
    );
    let test = test_with(
        &file,
        3,
        1,
        "Speed above the profile limit",
        tagged(Vec::new()),
        [
            Vec::new(),
            vec![invoke(
                &file,
                5,
                &body(1),
                "cooler.set_speed speed=3500rpm",
                ("cooler", "set_speed"),
                vec![("speed", lit(rpm(3500)))],
                Vec::new(),
            )],
            Vec::new(),
        ],
    );
    let (Value::Quantity(bound), Value::Quantity(got)) = (rpm(3000), rpm(3500)) else {
        panic!("plan_demo_fan_limit: `rpm` gives a quantity");
    };
    plan_of(
        vec![file.digest()],
        "rig_a",
        vec![demo_cooler()],
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        vec![crate::fixtures::parts::limit_exceeded(
            &file,
            5,
            "3500rpm",
            limit_note("limit.fan_speed.max", "speed", bound, got, "arg:speed"),
        )],
    )
}
