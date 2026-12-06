//! The pack `demo` of contract 30 (`fixtures/s2/demo/.hbstudio/packs/demo/`,
//! `docs/interfaces/demo-pack.md`): the type file, embedded, its digest, the digest file of
//! the demo project, the type the full decoder must give for the file, the group command the
//! registry must make of the pack's command file, and the registry `build` must make of the
//! demo project with the std pack: written by hand from `hbs_catalog.md` 16, 23 and the
//! description document of contract 30.
//!
//! The values are struct literals; nothing is read from the text. No tree is declared here
//! (annex B OD-D-16 (a), as for the std pack): the wave package declares the trees it needs.
//! The pack's unit `rpm` (dimension `demo.rotation`, factor 1) is a struct literal; the table
//! of the registry is the one `UnitTable::with_units` gives for the declaration, and a
//! declaration it refuses stops the fixture.

use std::sync::Arc;

use hbs_schema::fixtures::{decimal, name, type_id, type_name};
use hbs_schema::{
    Digest, Dimension, EffectClass, Origin, Quantity, Rating, Unit, UnitDecl, UnitTable, Value,
    ValueType,
};

use crate::fixtures::registry::std_pack_entry;
use crate::fixtures::std_pack::{
    event, from_param, from_var, is, known, level, limited, literal_word, std_can_v1,
    std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1, twin_reading,
    twin_verb, typed_field, var, verb, word_value, words,
};
use crate::registry::Content;
use crate::{
    CommandDef, CommandId, CommandKind, CommandOrigin, DeviceType, Effects, Generation, PackEntry,
    PackPlace, PackState, Param, Reading, ReadingField, Registry, RegistryProblem,
    RegistrySnapshot, SafeDecl, SafeState, Twin, TwinReading, Verb,
};

/// `fixtures/s2/demo/.hbstudio/packs/demo/types/fan.type.toml`: the type `demo.fan@1`.
pub const TEXT_DEMO_FAN_TYPE: &str =
    include_str!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/types/fan.type.toml");
/// `fixtures/s2/digests/demo.txt`: the digests of the eight files of the demo project, the
/// pack digest of `demo` and the registry content digest of the demo project, each with the
/// text that was hashed.
pub const TEXT_DIGESTS_DEMO: &str = include_str!("../../../../fixtures/s2/digests/demo.txt");

/// The digest of [`TEXT_DEMO_FAN_TYPE`], as `demo.txt` lists it.
pub fn digest_demo_fan_type() -> Digest {
    known(
        "digest_demo_fan_type",
        "sha256:c952313b7dd84449afa374ab05d74245d3c0bb9c3ef84d504613ade544d683da",
    )
}

/// The pack digest of `demo`: the lines `file <path> <digest>` of its three listed files,
/// sorted (`demo.txt`, `pack demo 0.1.0`).
pub fn digest_demo_pack() -> Digest {
    known(
        "digest_demo_pack",
        "sha256:bb9672f60ff1c97c36b7ae7bb7d6835a048615d862b34261346b5448fa97d024",
    )
}

/// The registry content digest of the demo project: the packs `demo` and `std`, both
/// selected, and the pin `demo.fan 1` of its `hbstudio.toml` (`demo.txt`, `registry demo`).
pub fn digest_demo_registry() -> Digest {
    known(
        "digest_demo_registry",
        "sha256:c385be2e275956c9531ca70567026fd07ccf96ecb0600ddfa7aceb6c8a327461",
    )
}

/// The one unit the pack declares, as its type file writes it.
fn rpm_declaration() -> UnitDecl {
    UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "demo.rotation".to_owned(),
        factor: decimal(1, 0),
    }
}

/// The pack dimension `demo.rotation`.
fn rotation() -> Dimension {
    Dimension::Pack(type_name("demo.rotation"))
}

/// `<value> rpm`.
fn rpm(value: i128) -> Quantity {
    Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: rotation(),
            factor: decimal(1, 0),
        },
    }
}

/// The unit table of a run with the pack `demo`: the product table and `rpm`, as
/// `UnitTable::with_units` gives it for the pack's one declaration (`hbs_schema.md` 4.6). A
/// problem of that declaration is a `panic!` that names it: the table is never the product
/// table alone without a word.
pub fn units_demo() -> UnitTable {
    let demo = type_name("demo");
    let (units, problems) = UnitTable::product().with_units(&[(&demo, &[rpm_declaration()][..])]);
    if !problems.is_empty() {
        panic!("units_demo: `with_units` refused the declaration of `rpm`: {problems:?}");
    }
    units
}

/// `demo.fan@1`, the type the full decoder must give for [`TEXT_DEMO_FAN_TYPE`] with a unit
/// table that holds `rpm`: a title and a help text, the limit kind `speed`, the unit `rpm`,
/// `set_speed` held against `speed`, `start` and `stop` in the state pair `running`, the levels
/// `speed` and `state`, the event `alarm` with its default field `code`, the fixed safe state
/// `stop` confirmed by `state == stopped`, and a twin of `target` and `state` rated to
/// 5000 rpm.
pub fn demo_fan_v1() -> DeviceType {
    let paired = |verb_name: &str, effect: EffectClass| Verb {
        confirmed_by: Some(name("state")),
        pair: Some(name("running")),
        ..verb(None, verb_name, effect, Vec::new())
    };
    DeviceType {
        id: type_id("demo.fan", 1),
        title: Some("데모 팬".to_owned()),
        help: Some("제품이 모르는 팩의 타입이다. 속도를 정하고, 돌리고, 멈춘다".to_owned()),
        per_channel: false,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("stop"),
            confirm: is("state == stopped", "state", "stopped"),
        }),
        limit_kinds: vec![name("speed")],
        groups: Vec::new(),
        protections: Vec::new(),
        verbs: vec![
            Verb {
                help: Some("목표 속도를 정한다. 돌고 있으면 바로 그 속도로 돈다".to_owned()),
                ..verb(
                    None,
                    "set_speed",
                    EffectClass::Setpoint,
                    vec![limited("speed", rotation(), "speed")],
                )
            },
            paired("start", EffectClass::Energize),
            paired("stop", EffectClass::DeEnergize),
        ],
        readings: vec![
            level(
                None,
                "speed",
                Origin::Measured,
                vec![ReadingField {
                    name: name("speed"),
                    value_type: ValueType::Quantity(rotation()),
                    unit: Some(rpm(0).unit),
                    limit: None,
                    not_known: Vec::new(),
                }],
            ),
            level(
                None,
                "state",
                Origin::SetpointReadback,
                vec![typed_field("state", words(&["stopped", "running"]))],
            ),
            Reading {
                default_field: Some(name("code")),
                ..event(
                    None,
                    "alarm",
                    vec![
                        typed_field("code", ValueType::Int),
                        typed_field("text", ValueType::Text),
                    ],
                )
            },
        ],
        streams: Vec::new(),
        units: vec![rpm_declaration()],
        twin: Some(Twin {
            state: vec![
                var("target", Value::Quantity(rpm(0))),
                var("state", word_value("stopped")),
            ],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: vec![Rating {
                kind: name("speed"),
                min: None,
                max: rpm(5000),
            }],
            verbs: vec![
                twin_verb("set_speed", vec![("target", from_param("speed"))]),
                twin_verb("start", vec![("state", literal_word("running"))]),
                twin_verb("stop", vec![("state", literal_word("stopped"))]),
            ],
            readings: vec![
                TwinReading {
                    reading: name("speed"),
                    when: vec![is("state == running", "state", "running")],
                    values: vec![(name("speed"), from_var("target"))],
                    cases: Vec::new(),
                    otherwise: Some(Value::Quantity(rpm(0))),
                },
                twin_reading("state", vec![("state", from_var("state"))]),
            ],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// The group command `demo.spin_up@1` that `build` makes of the pack's command file
/// (`hbs_script::fixtures::TEXT_DEMO_SPIN_UP`, `hbs_catalog.md` 23.6): the help is the `about`
/// line, the role parameter `fan` of type `demo.fan`, the parameter `speed` of the pack
/// dimension with its range and default, and the effects of its two lines in line order.
pub fn demo_spin_up() -> CommandDef {
    CommandDef {
        id: CommandId {
            name: type_name("demo.spin_up"),
            major: Some(1),
        },
        kind: CommandKind::Group,
        origin: CommandOrigin::Pack(type_name("demo")),
        title: None,
        help: Some("팬을 정한 속도로 돌린다".to_owned()),
        params: vec![
            Param {
                name: name("fan"),
                value_type: ValueType::Role(type_name("demo.fan")),
                limit: None,
                required: true,
                default: None,
                primary: false,
                range: None,
                filter: None,
                help: None,
            },
            Param {
                name: name("speed"),
                value_type: ValueType::Quantity(rotation()),
                limit: None,
                required: false,
                default: Some(Value::Quantity(rpm(1000))),
                primary: false,
                range: Some((Value::Quantity(rpm(0)), Value::Quantity(rpm(5000)))),
                filter: None,
                help: None,
            },
        ],
        needs_groups: Vec::new(),
        timing: None,
        typical: None,
        poll_period: None,
        effects: Effects::Derived(vec![EffectClass::Setpoint, EffectClass::Energize]),
        pair: None,
        outputs: Vec::new(),
    }
}

/// The pack `demo` as the registry lists it when it is found in the project place, pinned to
/// its version and not enabled on this machine (`hbs_catalog.md` 23.3).
pub fn demo_pack_entry() -> PackEntry {
    PackEntry {
        id: type_name("demo"),
        version: "0.1.0".to_owned(),
        places: vec![PackPlace::Project],
        state: PackState::NotEnabled,
        digest: digest_demo_pack(),
        license: "MIT".to_owned(),
        selected: true,
        drivers: Vec::new(),
        types: vec![type_id("demo.fan", 1)],
    }
}

/// The registry `build` makes of the demo project: the std pack in the product place and the
/// pack `demo` in the project place, both selected; the six std types and `demo.fan@1` in type
/// id order; the unit table [`units_demo`] and its one declaration `rpm` with the pack `demo`
/// as the pack unit declarations (`hbs_catalog.md` 23.13: the std files declare none); the pin
/// `demo.fan = 1`; the group command [`demo_spin_up`] beside the member commands; and the one
/// problem that says the user place was not read (no user place given to the loader).
pub fn registry_demo() -> Registry {
    Registry::assemble_with(Content {
        pack_units: vec![(type_name("demo"), rpm_declaration())],
        packs: vec![demo_pack_entry(), std_pack_entry()],
        pins: vec![(type_name("demo.fan"), 1)],
        groups: vec![demo_spin_up()],
        problems: vec![RegistryProblem::PlaceNotRead {
            place: PackPlace::User,
        }],
        ..Content::plain(
            vec![
                std_can_v1(),
                std_console_v1(),
                std_debugger_v1(),
                demo_fan_v1(),
                std_raw_v1(),
                std_relay_v1(),
                std_supply_v1(),
            ],
            units_demo(),
        )
    })
}

/// [`registry_demo`] as the first snapshot of a supplier: generation 1 and the content digest
/// [`digest_demo_registry`].
pub fn demo_snapshot() -> RegistrySnapshot {
    RegistrySnapshot {
        generation: Generation(1),
        content: digest_demo_registry(),
        registry: Arc::new(registry_demo()),
    }
}
