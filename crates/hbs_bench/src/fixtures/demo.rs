//! The files of the demo project that this crate's decoders read (`fixtures/s2/demo/`,
//! contract 30, `docs/interfaces/demo-pack.md`), embedded, with their digests and the values
//! the decoders of contracts 23 and 24 must give for them: the project file, the manifest of
//! the pack `demo`, the profile `rig_a` and its simulation model.
//!
//! Every range is written by hand, counted in the embedded text; the tests of this crate check
//! each one against the text. The pack unit `rpm` (dimension `demo.rotation`, factor 1) is
//! declared by the pack's type file; the values here that hold it build the unit as a struct
//! literal, because this crate does not see the registry that declares it.

use hbs_schema::fixtures::{amps, decimal, name, type_name, volts};
use hbs_schema::{Digest, Dimension, Nanos, Quantity, Spanned, Unit};
use hbs_script::fixtures::{compare, condition, quantity, word};
use hbs_script::{CompareOp, Condition};
use hbs_text::ByteRange;

use super::builders::{dut_profile, role};
use crate::{
    CommandEntry, DutProfile, Limit, PackManifest, PackPin, Project, Rail, Role, RoleLimit, Rule,
    RuleEffect, SimModel, TypePin, Version, VersionReq,
};

/// `fixtures/s2/demo/hbstudio.toml`: the project file that pins the pack and its type.
pub const TEXT_PROJECT_DEMO: &str = include_str!("../../../../fixtures/s2/demo/hbstudio.toml");
/// `fixtures/s2/demo/.hbstudio/packs/demo/pack.toml`: the manifest of the pack `demo`.
pub const TEXT_MANIFEST_DEMO: &str =
    include_str!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/pack.toml");
/// `fixtures/s2/demo/duts/rig_a.dut.toml`: a pack role beside a std role.
pub const TEXT_DUT_RIG_A: &str = include_str!("../../../../fixtures/s2/demo/duts/rig_a.dut.toml");
/// `fixtures/s2/demo/duts/rig_a.sim.toml`: the rule that raises the fan's alarm.
pub const TEXT_SIM_RIG_A: &str = include_str!("../../../../fixtures/s2/demo/duts/rig_a.sim.toml");

/// The digest of `hbstudio.toml` of the demo project, as `fixtures/s2/digests/demo.txt` lists
/// it.
pub fn digest_project_demo() -> Digest {
    known("4ea573e9acb1c62b2c535eb92ebecd85b2dc69f65c1add12f8ed6af3f680fec8")
}

/// The digest of the manifest `demo/pack.toml`.
pub fn digest_manifest_demo() -> Digest {
    known("0aa968704d6dca57153db43010eee243bf5ef279999e1f727d5497f6a606f78c")
}

/// The digest of `rig_a.dut.toml`.
pub fn digest_dut_rig_a() -> Digest {
    known("405f9cfddf7cc428213d234641b4896e9878226cda75b8036705c206f2c597f1")
}

/// The digest of `rig_a.sim.toml`.
pub fn digest_sim_rig_a() -> Digest {
    known("1341610dd544030fe3d7f72270901a28fae821faea677426eaf8f2d15d578176")
}

/// The project file: the pack `demo` pinned to exactly `0.1.0` and its type `demo.fan` to
/// major 1. The std pack and its types are not pinned.
pub fn project_demo() -> Project {
    Project {
        packs: vec![PackPin {
            id: type_name("demo"),
            version: Spanned {
                value: VersionReq::Exact(Version {
                    major: 0,
                    minor: 1,
                    patch: 0,
                }),
                range: at(26, 34),
            },
        }],
        types: vec![TypePin {
            name: type_name("demo.fan"),
            major: 1,
        }],
    }
}

/// The manifest of the pack `demo`: three listed files, one type file, one group command, no
/// driver and no code.
pub fn manifest_demo() -> PackManifest {
    PackManifest {
        id: type_name("demo"),
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
        },
        host_api: VersionReq::Caret {
            major: 1,
            minor: None,
            patch: None,
        },
        license: "MIT".to_owned(),
        files: vec![
            written("pack.toml", 71, 82),
            written("types/fan.type.toml", 84, 105),
            written("commands/fan.hbt", 107, 125),
        ],
        drivers: Vec::new(),
        types: vec![written("types/fan.type.toml", 144, 165)],
        commands: vec![CommandEntry::Group {
            id: written("demo.spin_up@1", 184, 200),
            file: written("commands/fan.hbt", 208, 226),
        }],
        command_vectors: None,
        command_set: None,
    }
}

/// The profile `rig_a`: the rail `vbat`, the named limit `fan_speed` (at most 3000 rpm), the
/// pack role `cooler` of type `demo.fan` whose limit kind `speed` is bound to `fan_speed`, the
/// std role `main` that feeds `vbat`, the model `rig_a.sim.toml` and the safe order `cooler`,
/// `main`.
pub fn dut_rig_a() -> DutProfile {
    DutProfile {
        sim: Some(written("rig_a.sim.toml", 32, 48)),
        safe_order: Some(vec![name("cooler"), name("main")]),
        limits: vec![Limit {
            name: name("fan_speed"),
            min: None,
            max: rpm(3000),
        }],
        ..dut_profile(
            name("rig_a"),
            vec![Rail {
                name: name("vbat"),
                nominal: volts(12, 0),
                min: volts(11, 0),
                max: volts(13, 0),
                max_current: amps(2, 0),
            }],
            roles_rig_a(),
        )
    }
}

/// The model of `rig_a.sim.toml`, as the decoder of contract 24 (S2-N7) must give it with a
/// unit table that holds `rpm`: no start state and one rule. When the fan runs at 2800 rpm or
/// more, 200 ms later `cooler` gives the event `alarm` with the code 7 and the text
/// `overspeed`.
pub fn sim_rig_a() -> SimModel {
    SimModel {
        initial: Vec::new(),
        rules: vec![Rule {
            when: vec![
                condition(
                    "cooler.state == running",
                    &["cooler", "state"],
                    compare(CompareOp::Eq, word("running")),
                ),
                overspeed(),
            ],
            after: Nanos(200_000_000),
            effects: vec![RuleEffect::Emit {
                role: name("cooler"),
                reading: name("alarm"),
                fields: vec![
                    (Some(name("code")), written("7", 144, 147)),
                    (Some(name("text")), written("overspeed", 156, 167)),
                ],
            }],
        }],
    }
}

/// `cooler.speed >= 2800 rpm`, with ranges into its own text.
fn overspeed() -> Condition {
    condition(
        "cooler.speed >= 2800 rpm",
        &["cooler", "speed"],
        compare(CompareOp::Ge, quantity("2800 rpm", 2800, 0, "rpm")),
    )
}

/// The two roles of `rig_a`, in file order.
fn roles_rig_a() -> Vec<Role> {
    vec![
        Role {
            limits: vec![RoleLimit {
                kind: name("speed"),
                limit: name("fan_speed"),
            }],
            ..role(name("cooler"), type_name("demo.fan"), Vec::new())
        },
        Role {
            feeds: Some(name("vbat")),
            ..role(name("main"), type_name("supply"), Vec::new())
        },
    ]
}

/// `<value> rpm`: the pack unit of the dimension `demo.rotation`, factor 1.
fn rpm(value: i128) -> Quantity {
    Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: Dimension::Pack(type_name("demo.rotation")),
            factor: decimal(1, 0),
        },
    }
}

fn written(text: &str, start: usize, end: usize) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: at(start, end),
    }
}

fn at(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn known(hex: &str) -> Digest {
    let text = format!("sha256:{hex}");
    match Digest::new(&text) {
        Some(digest) => digest,
        None => panic!("hbs_bench::fixtures: `{text}` is not a digest"),
    }
}
