//! The models the decoders must give for the DUT files of the slice, and the profiles of the
//! process-free cases. All are struct literals. And the simulation model of the example
//! project (contract 24): its text, its digest and digest file, and the model the decoder of
//! contract 24 must give for it.
//!
//! The range of a profile's `sim` is the range of the value in its file, quotes included
//! (contract 14, range rule 2). It is written here by hand; the tests of this crate check it
//! against the text and against the tree fixture. The ranges of the texts of `emit` and `put`
//! in `sim_ecu_a()` are the ranges of those values in `ecu_a.sim.toml`, quotes included,
//! written by hand and checked by the tests against the text.

use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Digest, Nanos, Quantity, Spanned, TypeName, Value};
use hbs_script::fixtures::{compare, condition, quantity, word};
use hbs_script::{CompareOp, Condition};
use hbs_text::ByteRange;

use super::builders::{self, dut_profile, rule};
use crate::{DutProfile, InitialState, Rail, Role, Rule, RuleEffect, SimModel};

/// `fixtures/s2/example/duts/ecu_a.sim.toml`: the rule of design 14 and the rules the
/// scenarios S1 to S3 and the second test of design 14 need (contract 24).
pub const TEXT_SIM_ECU_A: &str =
    include_str!("../../../../fixtures/s2/example/duts/ecu_a.sim.toml");
/// `fixtures/s2/digests/model.txt`: the digest of `ecu_a.sim.toml`.
pub const TEXT_DIGESTS_MODEL: &str = include_str!("../../../../fixtures/s2/digests/model.txt");

/// The digest of `ecu_a.sim.toml`.
pub fn digest_sim_ecu_a() -> Digest {
    let text = "sha256:26dd6dc39341bae4f97e129c6359737ee8d4af7d1bc9b4c0295fc55a6041e345";
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_bench::fixtures::digest_sim_ecu_a: `{text}` is not a digest"),
    }
}

/// One text of `ecu_a.sim.toml`: as written, and its range, quotes included.
type Text<'a> = (&'a str, usize, usize);

/// The model of `ecu_a.sim.toml`, as the decoder of contract 24 (S2-N7) must give it: no
/// start state and eight rules in file order.
///
/// 1. The rule of design 14: with `main` on at 9 V or more, `ign` closed and the target
///    running, 300 ms later `uart` gives the line `BOOT OK` and `main` draws 250 mA.
/// 2. The same with no debugger attached (`probe.state == disconnected`, scenario S1).
/// 3. From the start, the memory word at `0x1FFF0000` that `[identify]` reads is `0xEC0A0001`.
/// 4. From the start, the symbol `boot_state` is 0.
/// 5. With `main` on and the loaded image running, 400 ms later the memory word at
///    `0x20000000` is `0xCAFE0001`.
/// 6. The same, 500 ms later, the symbol `boot_state` is 3.
/// 7. With `main` on, at once, `bus` gives the frame `0x700` (one byte `01`).
/// 8. The same, 100 ms later, the frame `0x123` (two bytes `01 02`).
pub fn sim_ecu_a() -> SimModel {
    SimModel {
        initial: Vec::new(),
        rules: vec![
            // Line 5: the rule of design 14.
            rule(
                boots("running"),
                Nanos(300_000_000),
                vec![banner(411, 420), draw_250_milliamps()],
            ),
            // Line 12.
            rule(
                boots("disconnected"),
                Nanos(300_000_000),
                vec![banner(735, 744), draw_250_milliamps()],
            ),
            // Line 19.
            rule(
                Vec::new(),
                Nanos(0),
                vec![probe_put(
                    "memory",
                    ("0x1FFF0000", 944, 956),
                    ("0xEC0A0001", 966, 978),
                )],
            ),
            // Line 25.
            rule(
                Vec::new(),
                Nanos(0),
                vec![probe_put(
                    "symbol",
                    ("boot_state", 1107, 1119),
                    ("0", 1129, 1132),
                )],
            ),
            // Line 31.
            rule(
                image_runs(),
                Nanos(400_000_000),
                vec![probe_put(
                    "memory",
                    ("0x20000000", 1443, 1455),
                    ("0xCAFE0001", 1465, 1477),
                )],
            ),
            // Line 36.
            rule(
                image_runs(),
                Nanos(500_000_000),
                vec![probe_put(
                    "symbol",
                    ("boot_state", 1661, 1673),
                    ("3", 1683, 1686),
                )],
            ),
            // Line 42.
            rule(
                powered(),
                Nanos(0),
                vec![frame(
                    ("0x700", 1920, 1927),
                    ("hex\"01\"", 1936, 1945),
                    ("1", 1953, 1956),
                )],
            ),
            // Line 47.
            rule(
                powered(),
                Nanos(100_000_000),
                vec![frame(
                    ("0x123", 2080, 2087),
                    ("hex\"0102\"", 2096, 2107),
                    ("2", 2115, 2118),
                )],
            ),
        ],
    }
}

/// The profile of `board_a.dut.toml`.
pub fn dut_board_a() -> DutProfile {
    DutProfile {
        // Line 3, `sim = "board_a.sim.toml"`, starts at byte 28.
        sim: Some(written("board_a.sim.toml", 34, 52)),
        ..dut_profile(
            name("board_a"),
            vec![rail_vbat()],
            vec![supply_role("main", Some("vbat"))],
        )
    }
}

/// The profile of `board_a_foreign.dut.toml`: `board_a` under another name, pointing at the
/// other model.
pub fn dut_board_a_foreign() -> DutProfile {
    DutProfile {
        // Line 3, `sim = "board_a_foreign.sim.toml"`, starts at byte 36.
        sim: Some(written("board_a_foreign.sim.toml", 42, 68)),
        ..dut_profile(
            name("board_a_foreign"),
            vec![rail_vbat()],
            vec![supply_role("main", Some("vbat"))],
        )
    }
}

/// The model of `board_a.sim.toml`: no start state, one rule.
pub fn sim_board_a() -> SimModel {
    SimModel {
        initial: Vec::new(),
        rules: vec![rule_board_a()],
    }
}

/// The model of `board_a_foreign.sim.toml`: the twin of `main` starts at 30 V and 5 A ("어제
/// 남은 30 V", design 3), and the same rule.
pub fn sim_board_a_foreign() -> SimModel {
    SimModel {
        initial: vec![InitialState {
            role: name("main"),
            values: vec![
                (name("voltage"), Value::Quantity(volts(30, 0))),
                (name("limit"), Value::Quantity(amps(5, 0))),
            ],
        }],
        rules: vec![rule_board_a()],
    }
}

/// Process-free case `unbound_runtime` (plan 1.4): the rail of `board_a`, and a role `main`
/// that no rail feeds, so it has no limit of any kind. The profile exists only as this value.
pub fn dut_no_feeds() -> DutProfile {
    dut_profile(
        name("board_no_feeds"),
        vec![rail_vbat()],
        vec![supply_role("main", None)],
    )
}

/// Process-free case `two_roles` (plan 1.4): two supply roles, each fed by its own rail.
/// `main` on `vbat` as in `board_a`, and `aux` on `vaux` (5 V nominal, 4.5 V to 5.5 V, at
/// most 1 A). The profile exists only as this value.
pub fn dut_two_roles() -> DutProfile {
    dut_profile(
        name("board_two_roles"),
        vec![
            rail_vbat(),
            Rail {
                name: name("vaux"),
                nominal: volts(5, 0),
                min: volts(45, 1),
                max: volts(55, 1),
                max_current: amps(1, 0),
            },
        ],
        vec![
            supply_role("main", Some("vbat")),
            supply_role("aux", Some("vaux")),
        ],
    )
}

/// `[rail.vbat]` of `board_a`: 12 V nominal, 6 V to 16 V, at most 3 A.
fn rail_vbat() -> Rail {
    Rail {
        name: name("vbat"),
        nominal: volts(12, 0),
        min: volts(6, 0),
        max: volts(16, 0),
        max_current: amps(3, 0),
    }
}

/// A role of type `supply` that needs no group.
fn supply_role(role: &str, feeds: Option<&str>) -> Role {
    let Some(type_name) = TypeName::new("supply") else {
        panic!("hbs_bench::fixtures: `supply` is not a type name");
    };
    Role {
        feeds: feeds.map(name),
        ..builders::role(name(role), type_name, Vec::new())
    }
}

/// The rule of both models: when `main` is on at 9 V or more, 300 ms later the twin of `main`
/// draws 250 mA.
fn rule_board_a() -> Rule {
    Rule {
        when: vec![
            condition(
                "main.output == on",
                &["main", "output"],
                compare(CompareOp::Eq, word("on")),
            ),
            condition(
                "main.voltage >= 9 V",
                &["main", "voltage"],
                compare(CompareOp::Ge, quantity("9 V", 9, 0, "V")),
            ),
        ],
        after: Nanos(300_000_000),
        effects: vec![RuleEffect::Draw {
            role: name("main"),
            input: name("current"),
            value: Quantity {
                value: decimal(250, 0),
                unit: unit("mA"),
            },
        }],
    }
}

/// `main.output == on` and `main.voltage >= 9 V`.
fn powered() -> Vec<Condition> {
    vec![
        state_is("main", "output", "on"),
        condition(
            "main.voltage >= 9 V",
            &["main", "voltage"],
            compare(CompareOp::Ge, quantity("9 V", 9, 0, "V")),
        ),
    ]
}

/// Powered, `ign.state == closed`, and the debugger in `probe`.
fn boots(probe: &str) -> Vec<Condition> {
    let mut when = powered();
    when.push(state_is("ign", "state", "closed"));
    when.push(state_is("probe", "state", probe));
    when
}

/// Powered, `probe.state == running` and `probe.image == loaded`.
fn image_runs() -> Vec<Condition> {
    let mut when = powered();
    when.push(state_is("probe", "state", "running"));
    when.push(state_is("probe", "image", "loaded"));
    when
}

/// `<role>.<reading> == <word>`.
fn state_is(role: &str, reading: &str, value: &str) -> Condition {
    condition(
        &format!("{role}.{reading} == {value}"),
        &[role, reading],
        compare(CompareOp::Eq, word(value)),
    )
}

/// `emit = { role = "uart", line = "BOOT OK" }`: the bare string, for the default field.
fn banner(start: usize, end: usize) -> RuleEffect {
    RuleEffect::Emit {
        role: name("uart"),
        reading: name("line"),
        fields: vec![(None, written("BOOT OK", start, end))],
    }
}

/// `draw = { role = "main", current = "250 mA" }`.
fn draw_250_milliamps() -> RuleEffect {
    RuleEffect::Draw {
        role: name("main"),
        input: name("current"),
        value: Quantity {
            value: decimal(250, 0),
            unit: unit("mA"),
        },
    }
}

/// `put = { role = "probe", table = .., key = .., value = .. }`.
fn probe_put(table: &str, key: Text<'_>, value: Text<'_>) -> RuleEffect {
    RuleEffect::Put {
        role: name("probe"),
        table: name(table),
        key: written(key.0, key.1, key.2),
        value: written(value.0, value.1, value.2),
    }
}

/// `emit = { role = "bus", frame = { id = .., data = .., dlc = .. } }`.
fn frame(id: Text<'_>, data: Text<'_>, dlc: Text<'_>) -> RuleEffect {
    RuleEffect::Emit {
        role: name("bus"),
        reading: name("frame"),
        fields: vec![
            (Some(name("id")), written(id.0, id.1, id.2)),
            (Some(name("data")), written(data.0, data.1, data.2)),
            (Some(name("dlc")), written(dlc.0, dlc.1, dlc.2)),
        ],
    }
}

fn written(text: &str, start: usize, end: usize) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: ByteRange { start, end },
    }
}
