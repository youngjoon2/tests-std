//! A plan with every form of the plan text: each node kind, window anchor and entry, test of
//! an observation, kind of value and value type, safe state of a role and kind of diagnostic
//! data, for the test of `render` (the description document, section 5).
//!
//! Its parts are values only: the plan was built from no file, so its step references cite
//! two placeholder digests and its sources all point at the first line of `pass.hbt`. The plan
//! text does not show sources, and nothing else reads this plan.

use hbs_catalog::{CommandId, ReadingClass};
use hbs_schema::fixtures::{celsius, decimal, digest, limit_note, name, type_id, type_name, unit};
use hbs_schema::{
    Diagnostic, DiagnosticData, Dimension, EffectClass, Quantity, ScopeSeg, Severity, SkipReason,
    StepRef, Unit, Value, ValueType,
};
use hbs_script::fixtures::{document_pass, line_id};
use hbs_script::{CompareOp, OnFail};
use hbs_text::ByteRange;

use crate::fixtures::parts::{a, binding, lit, ms, s, v, word};
use crate::fixtures::shapes::{event, level, observation};
use crate::plan::PlanParts;
use crate::{
    CallOrigin, FileScope, Invoke, ObserveMode, Observer, Plan, PlanCall, PlanKind, PlanLet,
    PlanNode, PlanNodeKind, PlanRole, PlanSafe, PlanSlot, PlanStart, PlanStep, PlanTest,
    PlanTestExpr, PlanValue, PlanWindow, RoleSafe, SlotId, SlotKind, SourceMap, WindowAnchor,
    WindowEntry,
};

/// The placeholder source of every part.
fn nowhere(file: u32) -> SourceMap {
    SourceMap {
        file,
        line: line_id("plan_every_form", &document_pass(), 1),
        range: ByteRange { start: 0, end: 0 },
    }
}

/// The step of line `line` of the placeholder file `file` (0 or 1) inside `path`.
fn at(file: u32, line: u32, path: &[ScopeSeg]) -> StepRef {
    let fill = if file == 0 { 'a' } else { 'b' };
    StepRef {
        input: digest(fill),
        line,
        path: path.to_vec(),
    }
}

fn node(file: u32, line: u32, path: &[ScopeSeg], kind: PlanNodeKind) -> PlanNode {
    PlanNode {
        step: at(file, line, path),
        source: nowhere(file),
        kind,
    }
}

fn observer(
    line: u32,
    path: &[ScopeSeg],
    mode: ObserveMode,
    test: (crate::ObservedSource, PlanTestExpr),
    hold: Option<PlanValue>,
    stimulus_unconfirmed: bool,
) -> Observer {
    let (source, expr) = test;
    Observer {
        step: at(0, line, path),
        source: nowhere(0),
        mode,
        observation: observation(source, expr),
        hold,
        stimulus_unconfirmed,
    }
}

fn slot(id: u32, slot_name: &str, kind: SlotKind, value_type: Option<ValueType>) -> PlanSlot {
    PlanSlot {
        id: SlotId(id),
        name: name(slot_name),
        kind,
        value_type,
        step: at(0, 2, &[ScopeSeg::File, ScopeSeg::Test(1)]),
        source: nowhere(0),
        sensitive: false,
    }
}

/// `<value> rpm` of the pack dimension `acme.speed`.
fn speed(value: i128) -> Quantity {
    Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: Dimension::Pack(type_name("acme.speed")),
            factor: decimal(1, 0),
        },
    }
}

/// The plan with every form of the plan text.
pub fn plan_every_form() -> Plan {
    let file_up = [ScopeSeg::File, ScopeSeg::Setup];
    let file_down = [ScopeSeg::File, ScopeSeg::Teardown];
    let first = [ScopeSeg::File, ScopeSeg::Test(1)];
    let in_step = [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)];
    let called = [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(9)];
    let roles = vec![
        PlanRole {
            role: name("main"),
            type_id: type_id("supply", 1),
            position: None,
            safe: RoleSafe::Reach(PlanSafe {
                verb: name("off"),
                effect: EffectClass::DeEnergize,
                confirm: observation(
                    level("main", "output", None),
                    PlanTestExpr::Compare {
                        op: CompareOp::Eq,
                        value: lit(word("off")),
                    },
                ),
            }),
        },
        PlanRole {
            role: name("link"),
            type_id: type_id("raw", 1),
            position: None,
            safe: RoleSafe::NoneDeclared,
        },
        PlanRole {
            role: name("probe"),
            type_id: type_id("debugger", 1),
            position: None,
            safe: RoleSafe::Nothing,
        },
    ];
    let slots = vec![
        slot(0, "seen", SlotKind::Let, Some(ValueType::Bool)),
        slot(
            1,
            "mode",
            SlotKind::LoopVariable,
            Some(ValueType::Enum(vec![name("fast"), name("slow")])),
        ),
        slot(2, "log", SlotKind::Handle, None),
        slot(3, "count", SlotKind::Let, Some(ValueType::Int)),
        slot(4, "frame", SlotKind::Let, Some(ValueType::Bytes)),
        slot(5, "pc", SlotKind::Let, Some(ValueType::Address)),
        slot(6, "file", SlotKind::Let, Some(ValueType::Path)),
        slot(7, "image", SlotKind::Let, Some(ValueType::Image)),
        slot(
            8,
            "who",
            SlotKind::Let,
            Some(ValueType::Role(type_name("supply"))),
        ),
        slot(9, "symbol", SlotKind::Let, Some(ValueType::Unit)),
        slot(
            10,
            "size",
            SlotKind::Let,
            Some(ValueType::Quantity(Dimension::Data)),
        ),
        slot(
            11,
            "rate",
            SlotKind::Let,
            Some(ValueType::Quantity(Dimension::DataRate)),
        ),
        slot(
            12,
            "spin",
            SlotKind::Let,
            Some(ValueType::Quantity(Dimension::Pack(type_name(
                "acme.speed",
            )))),
        ),
        slot(
            13,
            "heat",
            SlotKind::Let,
            Some(ValueType::Quantity(Dimension::Temperature)),
        ),
        slot(14, "said", SlotKind::Let, Some(ValueType::Text)),
    ];
    let vendor = node(
        0,
        3,
        &first,
        PlanNodeKind::Invoke(Invoke {
            role: name("main"),
            vendor: Some(name("acme")),
            verb: name("ramp"),
            args: vec![
                (name("to"), lit(v(5, 0))),
                (name("shape"), PlanValue::Default(word("linear"))),
            ],
            below_min: vec![limit_note(
                "rail.vbat.min",
                "voltage",
                hbs_schema::fixtures::volts(6, 0),
                hbs_schema::fixtures::volts(5, 0),
                "arg:to",
            )],
            windows: vec![PlanWindow {
                step: at(0, 4, &first),
                source: nowhere(0),
                anchor: WindowAnchor::Action,
                delay: Some(lit(ms(10, 0))),
                length: lit(s(2, 0)),
                full: true,
                entries: vec![
                    WindowEntry::Observer(observer(
                        5,
                        &first,
                        ObserveMode::Always,
                        (
                            level("main", "voltage", Some(hbs_schema::Nanos(200_000_000))),
                            PlanTestExpr::Near {
                                op: CompareOp::Eq,
                                center: lit(v(5, 0)),
                                tolerance: lit(Value::Quantity(Quantity {
                                    value: decimal(5, 0),
                                    unit: unit("%"),
                                })),
                            },
                        ),
                        None,
                        false,
                    )),
                    WindowEntry::Observer(observer(
                        6,
                        &first,
                        ObserveMode::Never,
                        (
                            event("main", "trip", "cause", Vec::new()),
                            PlanTestExpr::Compare {
                                op: CompareOp::Ne,
                                value: lit(word("ocp")),
                            },
                        ),
                        None,
                        true,
                    )),
                    WindowEntry::Let(PlanLet {
                        step: at(0, 7, &first),
                        source: nowhere(0),
                        slot: SlotId(14),
                        reading: crate::fixtures::shapes::reading(
                            "probe",
                            "reg",
                            "reg",
                            vec![("name", lit(Value::Text("tab\t\"q\"\\".to_owned())))],
                            ReadingClass::Level,
                            None,
                        ),
                    }),
                ],
            }],
        }),
    );
    let procedure = node(
        0,
        9,
        &called,
        PlanNodeKind::Call(PlanCall {
            name: type_name("dut.reset"),
            origin: CallOrigin::Procedure { file: 1 },
            args: Vec::new(),
            roles: Vec::new(),
            nodes: vec![node(
                1,
                2,
                &called,
                PlanNodeKind::Wait {
                    duration: lit(ms(20, 0)),
                },
            )],
            windows: vec![PlanWindow {
                step: at(0, 10, &first),
                source: nowhere(0),
                anchor: WindowAnchor::Call,
                delay: None,
                length: lit(s(1, 0)),
                full: false,
                entries: vec![WindowEntry::Observer(observer(
                    11,
                    &first,
                    ObserveMode::Expect,
                    (
                        event("link", "reply", "text", Vec::new()),
                        PlanTestExpr::Matches(lit(Value::Text("OK*".to_owned()))),
                    ),
                    None,
                    false,
                ))],
            }],
        }),
    );
    let pack_call = node(
        0,
        12,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(12)],
        PlanNodeKind::Call(PlanCall {
            name: type_name("acme.spin"),
            origin: CallOrigin::Pack {
                id: CommandId {
                    name: type_name("acme.spin"),
                    major: Some(2),
                },
            },
            args: vec![(name("speed"), lit(Value::Quantity(speed(1200))))],
            roles: vec![(name("fan"), name("main"))],
            nodes: Vec::new(),
            windows: Vec::new(),
        }),
    );
    let body = vec![
        vendor,
        node(
            0,
            8,
            &first,
            PlanNodeKind::Check(observation(
                level("main", "output", None),
                PlanTestExpr::Compare {
                    op: CompareOp::Ne,
                    value: PlanValue::Slot(SlotId(1)),
                },
            )),
        ),
        procedure,
        pack_call,
        node(
            0,
            13,
            &in_step,
            PlanNodeKind::Step(PlanStep {
                title: None,
                slot: None,
                nodes: vec![
                    node(
                        0,
                        14,
                        &in_step,
                        PlanNodeKind::Let {
                            slot: SlotId(0),
                            reading: crate::ObservedSource::Slot(SlotId(3)),
                        },
                    ),
                    node(
                        0,
                        15,
                        &in_step,
                        PlanNodeKind::WaitUntil {
                            observation: observation(
                                level("main", "current", Some(hbs_schema::Nanos(100_000_000))),
                                PlanTestExpr::Compare {
                                    op: CompareOp::Le,
                                    value: lit(a(25, 2)),
                                },
                            ),
                            timeout: PlanValue::Dut {
                                path: "var.patience".to_owned(),
                                value: Value::Quantity(hbs_schema::fixtures::seconds(3, 0)),
                            },
                        },
                    ),
                ],
            }),
        ),
        node(
            0,
            16,
            &first,
            PlanNodeKind::Window(PlanWindow {
                step: at(0, 16, &first),
                source: nowhere(0),
                anchor: WindowAnchor::Block,
                delay: None,
                length: lit(ms(500, 0)),
                full: false,
                entries: vec![WindowEntry::Observer(observer(
                    17,
                    &first,
                    ObserveMode::Expect,
                    (
                        event("probe", "halted", "reason", Vec::new()),
                        PlanTestExpr::Occurs,
                    ),
                    Some(lit(ms(50, 0))),
                    false,
                ))],
            }),
        ),
        node(
            0,
            18,
            &first,
            PlanNodeKind::Start(PlanStart {
                role: name("link"),
                stream: name("capture"),
                args: vec![(name("as_unit"), lit(Value::Unit(unit("ms"))))],
                slot: SlotId(2),
                windows: vec![PlanWindow {
                    step: at(0, 19, &first),
                    source: nowhere(0),
                    anchor: WindowAnchor::Action,
                    delay: None,
                    length: lit(s(1, 0)),
                    full: false,
                    entries: vec![WindowEntry::Observer(observer(
                        20,
                        &first,
                        ObserveMode::Expect,
                        (
                            event("link", "reply", "text", Vec::new()),
                            PlanTestExpr::Contains(lit(Value::Text("\u{1}".to_owned()))),
                        ),
                        None,
                        false,
                    ))],
                }],
            }),
        ),
        node(
            0,
            21,
            &first,
            PlanNodeKind::Repeat {
                count: PlanValue::Slot(SlotId(3)),
                nodes: vec![node(
                    0,
                    22,
                    &first,
                    PlanNodeKind::Invoke(Invoke {
                        role: name("link"),
                        vendor: None,
                        verb: name("send"),
                        args: vec![
                            (name("data"), lit(Value::Bytes(vec![0x0a, 0xff]))),
                            (name("empty"), lit(Value::Bytes(Vec::new()))),
                            (name("at"), lit(Value::Address(0x0800_00ff))),
                            (name("path"), lit(Value::Path("it's.bin".to_owned()))),
                            (name("who"), lit(Value::Role(name("main")))),
                            (name("on"), lit(Value::Bool(false))),
                            (name("count"), lit(Value::Int(-3))),
                            (name("heat"), lit(Value::Quantity(celsius(-5, 1)))),
                        ],
                        below_min: Vec::new(),
                        windows: Vec::new(),
                    }),
                )],
            },
        ),
        node(
            0,
            23,
            &first,
            PlanNodeKind::ForEach {
                slot: SlotId(1),
                values: vec![lit(word("fast")), lit(word("slow"))],
                nodes: vec![node(0, 24, &first, PlanNodeKind::Stop { slot: SlotId(2) })],
            },
        ),
        node(0, 25, &first, PlanNodeKind::Attach { slot: SlotId(2) }),
    ];
    let full_head = PlanTest {
        step: at(0, 2, &first),
        source: nowhere(0),
        title: "Every \"form\"".to_owned(),
        id: Some(name("every")),
        tags: vec![name("a"), name("b")],
        duts: vec![name("ecu_a")],
        needs: vec![name("sleep_mode")],
        on_fail: OnFail::Continue,
        watches: vec![observer(
            26,
            &first,
            ObserveMode::Always,
            (
                level("main", "voltage", Some(hbs_schema::Nanos(1_500))),
                PlanTestExpr::InRange {
                    low: lit(v(11, 0)),
                    high: lit(v(13, 0)),
                },
            ),
            None,
            false,
        )],
        skip: None,
        setup: vec![node(
            0,
            27,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup],
            PlanNodeKind::Wait {
                duration: lit(ms(1, 0)),
            },
        )],
        body,
        teardown: vec![node(
            0,
            28,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown],
            PlanNodeKind::Wait {
                duration: lit(ms(2, 0)),
            },
        )],
    };
    let skipped = PlanTest {
        step: at(1, 3, &first),
        source: nowhere(1),
        title: "Skipped".to_owned(),
        id: None,
        tags: Vec::new(),
        duts: Vec::new(),
        needs: vec![name("turbo")],
        on_fail: OnFail::Stop,
        watches: Vec::new(),
        skip: Some(SkipReason::FeatureMissing),
        setup: Vec::new(),
        body: Vec::new(),
        teardown: Vec::new(),
    };
    let profile_note = Diagnostic {
        translation: None,
        severity: Severity::Error,
        data: DiagnosticData::Profile {
            profile: name("ecu_b"),
            limit: Some(limit_note(
                "rail.vbat.max",
                "voltage",
                hbs_schema::fixtures::volts(32, 0),
                hbs_schema::fixtures::volts(40, 0),
                "arg:voltage",
            )),
        },
        ..binding(
            PlanKind::LimitExceeded,
            ByteRange { start: 4, end: 9 },
            DiagnosticData::None,
        )
    };
    Plan::assemble(PlanParts {
        files: vec![digest('a'), digest('b')],
        profile: None,
        roles,
        scopes: vec![
            FileScope {
                file: 0,
                setup: vec![node(
                    0,
                    29,
                    &file_up,
                    PlanNodeKind::Wait {
                        duration: lit(ms(3, 0)),
                    },
                )],
                teardown: vec![node(
                    0,
                    30,
                    &file_down,
                    PlanNodeKind::Wait {
                        duration: lit(ms(4, 0)),
                    },
                )],
                tests: 0..1,
            },
            FileScope {
                file: 1,
                setup: Vec::new(),
                teardown: Vec::new(),
                tests: 1..2,
            },
        ],
        tests: vec![full_head, skipped],
        slots,
        diagnostics: vec![
            binding(
                PlanKind::SafeOrderUnknown,
                ByteRange { start: 0, end: 0 },
                DiagnosticData::SafeOrder {
                    profile: name("check_order"),
                    role: name("fan"),
                },
            ),
            profile_note,
            binding(
                PlanKind::DutValueMissing,
                ByteRange { start: 10, end: 20 },
                DiagnosticData::Profile {
                    profile: name("ecu_b"),
                    limit: None,
                },
            ),
            binding(
                PlanKind::VendorAction,
                ByteRange { start: 21, end: 35 },
                DiagnosticData::None,
            ),
        ],
        foreign: vec![
            (
                1,
                binding(
                    PlanKind::Unresolved,
                    ByteRange { start: 0, end: 3 },
                    DiagnosticData::None,
                ),
            ),
            (
                1,
                binding(
                    PlanKind::RoleConflict,
                    ByteRange { start: 4, end: 8 },
                    DiagnosticData::File { input: digest('a') },
                ),
            ),
        ],
        suite: None,
        captures: Vec::new(),
    })
}
