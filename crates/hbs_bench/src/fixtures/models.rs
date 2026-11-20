//! The models the decoders must give for the DUT files of the slice, and the profiles of the
//! process-free cases. All are struct literals.
//!
//! The range of a profile's `sim` is the range of the value in its file, quotes included
//! (contract 14, range rule 2). It is written here by hand; the tests of this crate check it
//! against the text and against the tree fixture.

use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Nanos, Quantity, Spanned, TypeName, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, quantity, word};
use hbs_text::ByteRange;

use super::builders::{self, dut_profile};
use crate::{DutProfile, InitialState, Rail, Role, Rule, RuleEffect, SimModel};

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

fn written(text: &str, start: usize, end: usize) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: ByteRange { start, end },
    }
}
