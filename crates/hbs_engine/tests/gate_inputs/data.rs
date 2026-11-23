//! Independent hand declarations of row h's input files; no expected run results.

use hbs_schema::Tree;
use hbs_schema::fixtures::{TreeBuilder, TreeItem as Item};

pub const POWER: &str = include_str!("../../../../fixtures/s3/gate/power.hbt");
pub const PARALLEL: &str = include_str!("../../../../fixtures/s3/gate/parallel.hbt");
pub const LIMIT: &str = include_str!("../../../../fixtures/s3/gate/limit.hbt");
pub const PROFILE: &str = include_str!("../../../../fixtures/s3/gate/gate.dut.toml");
pub const MODEL: &str = include_str!("../../../../fixtures/s3/gate/gate.sim.toml");
pub const BENCH: &str = include_str!("../../../../fixtures/s3/gate/gate.bench.toml");

/// The last optional field of one hand fault row, as declared by contract 24/44.
#[derive(Clone, Copy, Debug)]
pub enum FaultValue {
    None,
    Detail(&'static str),
    Exit(i128),
    Reading {
        field: &'static str,
        value: &'static str,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct FaultInput {
    pub file: &'static str,
    pub text: &'static str,
    pub member: &'static str,
    pub occurrence: i128,
    pub kind: &'static str,
    pub extra: FaultValue,
}

pub const EMPTY_FAULTS: &str = include_str!("../../../../fixtures/s3/gate/empty.faults.toml");
pub const FAULTS: &[FaultInput] = &[
    FaultInput {
        file: "reject.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/reject.faults.toml"),
        member: "on",
        occurrence: 1,
        kind: "reject",
        extra: FaultValue::Detail("example device rejected the command"),
    },
    FaultInput {
        file: "no_reply.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/no_reply.faults.toml"),
        member: "on",
        occurrence: 1,
        kind: "no_reply",
        extra: FaultValue::None,
    },
    FaultInput {
        file: "late_reply.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/late_reply.faults.toml"),
        member: "on",
        occurrence: 1,
        kind: "late_reply",
        extra: FaultValue::None,
    },
    FaultInput {
        file: "exit.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/exit.faults.toml"),
        member: "on",
        occurrence: 1,
        kind: "exit",
        extra: FaultValue::Exit(70),
    },
    FaultInput {
        file: "out_of_limit.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/out_of_limit.faults.toml"),
        member: "voltage",
        occurrence: 1,
        kind: "out_of_limit",
        extra: FaultValue::Reading {
            field: "voltage",
            value: "20 V",
        },
    },
    FaultInput {
        file: "foreign_setpoint.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/foreign_setpoint.faults.toml"),
        member: "setpoint",
        occurrence: 1,
        kind: "out_of_limit",
        extra: FaultValue::Reading {
            field: "voltage",
            value: "20 V",
        },
    },
    FaultInput {
        file: "safe_exit.faults.toml",
        text: include_str!("../../../../fixtures/s3/gate/safe_exit.faults.toml"),
        member: "off",
        occurrence: 2,
        kind: "exit",
        extra: FaultValue::Exit(71),
    },
];

pub const SCRIPTS: &[(&str, &str)] = &[
    (
        "stalled.script",
        include_str!("../../../../fixtures/s3/gate/stalled.script"),
    ),
    (
        "safe_ok.script",
        include_str!("../../../../fixtures/s3/gate/safe_ok.script"),
    ),
    (
        "safe_failure.script",
        include_str!("../../../../fixtures/s3/gate/safe_failure.script"),
    ),
    (
        "orphan_file.script",
        include_str!("../../../../fixtures/s3/gate/orphan_file.script"),
    ),
    (
        "orphan_port.script",
        include_str!("../../../../fixtures/s3/gate/orphan_port.script"),
    ),
];

pub fn profile_tree() -> Tree {
    let mut tree = TreeBuilder::new("gate.dut.toml", PROFILE)
        .pair("schema", Item::integer(1))
        .pair("name", Item::text("gate"))
        .pair("sim", Item::text("gate.sim.toml"))
        .pair(
            "safe_order",
            Item::array(vec![Item::text("main"), Item::text("aux")]),
        )
        .pair("pause_limit", Item::text("10 s"))
        .pair("idle_limit", Item::text("20 s"));
    for (rail, current) in [("vbat", "3 A"), ("vaux", "2 A")] {
        tree = tree
            .header(&["rail", rail])
            .pair("nominal", Item::text("12 V"))
            .pair("min", Item::text("6 V"))
            .pair("max", Item::text("16 V"))
            .pair("max_current", Item::text(current));
    }
    for (role, rail) in [("main", "vbat"), ("aux", "vaux")] {
        tree = tree
            .header(&["role", role])
            .pair("type", Item::text("supply"))
            .pair(
                "needs",
                Item::array(vec![Item::text("protection"), Item::text("watchdog")]),
            )
            .pair("feeds", Item::text(rail));
    }
    tree.finish()
}

pub fn model_tree() -> Tree {
    let mut tree = TreeBuilder::new("gate.sim.toml", MODEL).pair("schema", Item::integer(1));
    for (role, condition, current) in [
        ("main", "main.output == on", "250 mA"),
        ("aux", "aux.output == on", "100 mA"),
    ] {
        tree = tree
            .array_header(&["rule"])
            .pair("when", Item::array(vec![Item::text(condition)]))
            .pair("after", Item::text("0 s"))
            .pair(
                "draw",
                Item::inline(vec![
                    ("role", Item::text(role)),
                    ("current", Item::text(current)),
                ]),
            );
    }
    tree.finish()
}

pub fn bench_tree() -> Tree {
    TreeBuilder::new("gate.bench.toml", BENCH)
        .pair("schema", Item::integer(1))
        .pair("name", Item::text("gate"))
        .header(&["device", "psu1"])
        .pair("driver", Item::text("example.supply"))
        .pair("address", Item::text("tcp:192.0.2.1:1234"))
        .pair(
            "expect",
            Item::inline(vec![("serial", Item::text("EXAMPLE0001"))]),
        )
        .header(&["device", "psu2"])
        .pair("driver", Item::text("example.supply"))
        .pair("address", Item::text("serial:COM99"))
        .pair("unit", Item::integer(2))
        .pair(
            "expect",
            Item::inline(vec![("serial", Item::text("EXAMPLE0002"))]),
        )
        .header(&["wiring"])
        .pair("main", Item::text("psu1.twin.1"))
        .pair("aux", Item::text("psu2.twin.1"))
        .finish()
}

/// The builder checks every written token against a separate hand declaration. It is not
/// the fault decoder, which belongs to simhost and is implemented by S3-F1.
pub fn fault_tree(fault: FaultInput) -> Tree {
    let mut tree = TreeBuilder::new(fault.file, fault.text)
        .pair("schema", Item::integer(1))
        .array_header(&["fault"])
        .pair("role", Item::text("main"))
        .pair("member", Item::text(fault.member))
        .pair("occurrence", Item::integer(fault.occurrence))
        .pair("kind", Item::text(fault.kind));
    tree = match fault.extra {
        FaultValue::None => tree,
        FaultValue::Detail(detail) => tree.pair("detail", Item::text(detail)),
        FaultValue::Exit(code) => tree.pair("code", Item::integer(code)),
        FaultValue::Reading { field, value } => tree
            .pair("field", Item::text(field))
            .pair("value", Item::text(value)),
    };
    tree.finish()
}
