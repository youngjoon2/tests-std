//! The frozen std pack (`fixtures/s4/frozen-product/packs/std/`, contract 24, S2-C plan W-5; version 0.3.0 since the contract
//! change S3-CS): the manifest and the six type files, embedded, their digests, and the types
//! the decoder gives for the six files, written by hand from `hbs_catalog.md` 16, 17 and 26.
//!
//! The values are struct literals; nothing is read from the text. No tree is declared here
//! (annex B OD-D-16 (a)): the wave package declares the trees it needs in its tests.

use hbs_schema::fixtures::{amps, name, seconds, type_id, unit, volts};
use hbs_schema::{Digest, Dimension, EffectClass, Name, Nanos, Origin, Rating, Value, ValueType};
use hbs_script::fixtures::{compare, condition, reference, word};
use hbs_script::{CompareOp, Condition};

use crate::{
    Derived, DeviceType, EffectDecl, GroupProtection, Param, Protects, Reading, ReadingClass,
    ReadingField, SafeDecl, SafePosition, SafeState, Stream, Timing, Twin, TwinCase, TwinEmit,
    TwinExpr, TwinLater, TwinReading, TwinRule, TwinTable, TwinVar, TwinVerb, Verb, WatchdogArmed,
    WriteSpan,
};

/// `packs/std/pack.toml`: the manifest of the std pack.
pub const TEXT_STD_MANIFEST: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/pack.toml");
/// `packs/std/types/supply.type.toml`.
pub const TEXT_STD_SUPPLY: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/supply.type.toml");
/// `packs/std/types/relay.type.toml`.
pub const TEXT_STD_RELAY: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/relay.type.toml");
/// `packs/std/types/debugger.type.toml`.
pub const TEXT_STD_DEBUGGER: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/debugger.type.toml");
/// `packs/std/types/console.type.toml`.
pub const TEXT_STD_CONSOLE: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/console.type.toml");
/// `packs/std/types/can.type.toml`.
pub const TEXT_STD_CAN: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/can.type.toml");
/// `packs/std/types/raw.type.toml`.
pub const TEXT_STD_RAW: &str =
    include_str!("../../../../fixtures/s4/frozen-product/packs/std/types/raw.type.toml");
/// `fixtures/s2/digests/std.txt`: the digests of the seven files.
pub const TEXT_DIGESTS_STD: &str = include_str!("../../../../fixtures/s2/digests/std.txt");

/// The poll period of every level of the std files: `100 ms`.
const POLL_PERIOD: Nanos = Nanos(100_000_000);

/// The digest of [`TEXT_STD_MANIFEST`], as `std.txt` lists it.
pub fn digest_std_manifest() -> Digest {
    known(
        "digest_std_manifest",
        "sha256:71b2e2e915c2a3f94692e15c7da0fb5688e50fdd3c9876af87e8d0a49af09e01",
    )
}

/// The digest of [`TEXT_STD_SUPPLY`].
pub fn digest_std_supply() -> Digest {
    known(
        "digest_std_supply",
        "sha256:7bab472fe7684813d5b2d46039ce1b77cc6c780e1f5214ad511666eb5528cc37",
    )
}

/// The digest of [`TEXT_STD_RELAY`].
pub fn digest_std_relay() -> Digest {
    known(
        "digest_std_relay",
        "sha256:eed369b81a8d1b210115a3fb7a1178d867195c8fa9fb177c58d3a37314c8d8be",
    )
}

/// The digest of [`TEXT_STD_DEBUGGER`].
pub fn digest_std_debugger() -> Digest {
    known(
        "digest_std_debugger",
        "sha256:18129ff230e233531de59cc8fb45dcdbbafc013988f218e0008c3185556f4c83",
    )
}

/// The digest of [`TEXT_STD_CONSOLE`].
pub fn digest_std_console() -> Digest {
    known(
        "digest_std_console",
        "sha256:8c4788717b07bcda3b3705a581f2376938a3a637f119635016414e19e64c1931",
    )
}

/// The digest of [`TEXT_STD_CAN`].
pub fn digest_std_can() -> Digest {
    known(
        "digest_std_can",
        "sha256:b018203fc994b3510f395db05c1da7060b2c09219e6c3d50e834be0741d95345",
    )
}

/// The digest of [`TEXT_STD_RAW`].
pub fn digest_std_raw() -> Digest {
    known(
        "digest_std_raw",
        "sha256:7f114c55eb7f3ee2795ff49bff651bdcf4b6f9cd8d08aac7af5c7dd4dfd0d37d",
    )
}

/// `packs/std/types/supply.type.toml`: the supply type file of the std pack this build ships
/// (std 0.7.1, whose revision changed the manifest's version and license only, so the file is
/// the one of 0.7.0). It is the frozen file [`TEXT_STD_SUPPLY`] with five lines more (0.6.0,
/// judgment D-26): the tables `[group.protection]` (`protects = "hardware"`) and
/// `[group.watchdog]` (`protects = "watchdog"` and its `armed`), each right before the first
/// table of its group; and with the current limit of its twin (0.7.0, FX-STD7, GEN-V-12): the
/// condition `current <= $limit` added to the `when` of the twin readings `voltage` and
/// `current`, one `case` line after the `value` of each, and the condition `limit > $ocp` added
/// to the trip rule's `when`.
pub const TEXT_PRODUCT_SUPPLY: &str = include_str!("../../../../packs/std/types/supply.type.toml");

/// The digest of [`TEXT_PRODUCT_SUPPLY`], computed by hand with Git Bash `sha256sum` and
/// `Get-FileHash -Algorithm SHA256` (`fixtures/s7/csv/std.digests`, FX-STD7).
pub fn digest_product_supply() -> Digest {
    known(
        "digest_product_supply",
        "sha256:6cd9b849d8b34877902b516c74f2687b621d0622a2d48587c25efb5ebd2ebc14",
    )
}

/// The type of [`TEXT_PRODUCT_SUPPLY`]: [`std_supply_v1`] with what its two protecting groups
/// declare (judgment D-26): `protection` protects the hardware, and `watchdog` is a watchdog
/// that is armed when the field `state` of the reading `watchdog_state` is `armed`; and with
/// the twin of [`product_supply_twin`], which holds its load at its current limit. Written by
/// hand; nothing is read from the text.
pub fn product_supply_v1() -> DeviceType {
    DeviceType {
        twin: Some(product_supply_twin()),
        protections: vec![
            GroupProtection {
                group: name("protection"),
                protects: Protects::Hardware,
            },
            GroupProtection {
                group: name("watchdog"),
                protects: Protects::Watchdog {
                    armed: Some(WatchdogArmed {
                        reading: name("watchdog_state"),
                        field: name("state"),
                        word: name("armed"),
                    }),
                },
            },
        ],
        ..std_supply_v1()
    }
}

/// The twin of the shipped supply (std 0.7.0, FX-STD7, GEN-V-12, `hbs_catalog.md` 17.6): the
/// frozen supply's twin whose readings `voltage` and `current` hold while the output is on and
/// the drawn current is within the setting `limit`, with one more case while the output is on
/// (above the limit): the voltage without a value, since the twin does not know it while the
/// supply limits its current, and the current at `limit`. Its trip rule holds while the output
/// is on and the current that flows, the smaller of the drawn current and `limit`, is above
/// `ocp`: both are (`current > $ocp`, `limit > $ocp`). The other entries are the frozen ones.
fn product_supply_twin() -> Twin {
    let powered = || is("output == on", "output", "on");
    let above_ocp = |text: &str, left: &str| {
        condition(
            text,
            &[left],
            compare(CompareOp::Gt, reference("$ocp", "ocp", None)),
        )
    };
    let limited = |entry: TwinReading, value: Option<TwinExpr>| TwinReading {
        when: vec![
            powered(),
            condition(
                "current <= $limit",
                &["current"],
                compare(CompareOp::Le, reference("$limit", "limit", None)),
            ),
        ],
        cases: vec![TwinCase {
            when: vec![powered()],
            value,
        }],
        ..entry
    };
    let Some(frozen) = std_supply_v1().twin else {
        panic!("product_supply_twin: the frozen supply has no twin");
    };
    Twin {
        readings: frozen
            .readings
            .into_iter()
            .map(|entry| match entry.reading.as_str() {
                "voltage" => limited(entry, None),
                "current" => limited(entry, Some(from_var("limit"))),
                _ => entry,
            })
            .collect(),
        rules: vec![TwinRule {
            when: vec![
                powered(),
                above_ocp("current > $ocp", "current"),
                above_ocp("limit > $ocp", "limit"),
            ],
            set: assignments(vec![("output", literal_word("tripped"))]),
            emit: vec![TwinEmit {
                reading: name("trip"),
                fields: assignments(vec![("cause", literal_word("ocp"))]),
            }],
        }],
        ..frozen
    }
}

/// `supply@1` of the std file: the stage-1 type with confirming readings and the state pair
/// `output` (`on`, `off` and `clear_trip`, both energizing verbs reading `setpoint` fresh first,
/// gate item I11), the not-known word of `output`, the five groups, and a twin with the
/// protection, watchdog and sense state, ratings and the trip rule. The frozen file declares
/// no protection (judgment D-26): its groups `protection` and `watchdog` are ordinary groups,
/// and the declarations are [`product_supply_v1`]'s.
pub fn std_supply_v1() -> DeviceType {
    let set_confirmed = |verb: Verb, confirmed_by: &str, pair: Option<&str>| Verb {
        confirmed_by: Some(name(confirmed_by)),
        pair: pair.map(name),
        ..verb
    };
    DeviceType {
        id: type_id("supply", 1),
        title: None,
        help: None,
        per_channel: true,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("off"),
            confirm: is("output == off", "output", "off"),
        }),
        limit_kinds: vec![name("voltage"), name("current")],
        groups: names(&[
            "protection",
            "watchdog",
            "remote_sense",
            "ramp",
            "telemetry",
        ]),
        protections: Vec::new(),
        verbs: vec![
            set_confirmed(
                verb(
                    None,
                    "set",
                    EffectClass::Setpoint,
                    vec![
                        limited("voltage", Dimension::Voltage, "voltage"),
                        limited("limit", Dimension::Current, "current"),
                    ],
                ),
                "setpoint",
                None,
            ),
            Verb {
                requires_fresh: vec![name("setpoint")],
                ..set_confirmed(
                    verb(None, "on", EffectClass::Energize, Vec::new()),
                    "output",
                    Some("output"),
                )
            },
            set_confirmed(
                verb(None, "off", EffectClass::DeEnergize, Vec::new()),
                "output",
                Some("output"),
            ),
            set_confirmed(
                verb(
                    Some("protection"),
                    "set_ovp",
                    EffectClass::Setpoint,
                    vec![limited("voltage", Dimension::Voltage, "voltage")],
                ),
                "protection_state",
                None,
            ),
            set_confirmed(
                verb(
                    Some("protection"),
                    "set_ocp",
                    EffectClass::Setpoint,
                    vec![limited("current", Dimension::Current, "current")],
                ),
                "protection_state",
                None,
            ),
            Verb {
                requires_fresh: vec![name("setpoint")],
                ..set_confirmed(
                    verb(
                        Some("protection"),
                        "clear_trip",
                        EffectClass::Energize,
                        Vec::new(),
                    ),
                    "output",
                    Some("output"),
                )
            },
            set_confirmed(
                verb(
                    Some("watchdog"),
                    "arm",
                    EffectClass::Setpoint,
                    vec![param("period", quantity(Dimension::Duration))],
                ),
                "watchdog_state",
                None,
            ),
            verb(Some("watchdog"), "kick", EffectClass::Stimulate, Vec::new()),
            verb(
                Some("remote_sense"),
                "sense",
                EffectClass::Setpoint,
                vec![param("mode", words(&["local", "remote"]))],
            ),
            Verb {
                timing: Some(Timing::DeviceTimed {
                    by: Some(name("time")),
                }),
                ..verb(
                    Some("ramp"),
                    "ramp",
                    EffectClass::Setpoint,
                    vec![
                        limited("voltage", Dimension::Voltage, "voltage"),
                        param("time", quantity(Dimension::Duration)),
                    ],
                )
            },
        ],
        readings: vec![
            level(
                None,
                "voltage",
                Origin::Measured,
                vec![quantity_field("voltage", Dimension::Voltage, "V", None)],
            ),
            level(
                None,
                "current",
                Origin::Measured,
                vec![quantity_field("current", Dimension::Current, "A", None)],
            ),
            level(
                None,
                "setpoint",
                Origin::SetpointReadback,
                vec![
                    quantity_field("voltage", Dimension::Voltage, "V", Some("voltage")),
                    quantity_field("limit", Dimension::Current, "A", Some("current")),
                ],
            ),
            level(
                None,
                "output",
                Origin::SetpointReadback,
                vec![word_field(
                    "output",
                    &["on", "off", "tripped", "unknown"],
                    &["unknown"],
                )],
            ),
            event(
                Some("protection"),
                "trip",
                vec![word_field(
                    "cause",
                    &["ovp", "ocp", "unknown"],
                    &["unknown"],
                )],
            ),
            level(
                Some("protection"),
                "protection_state",
                Origin::SetpointReadback,
                vec![
                    quantity_field("voltage", Dimension::Voltage, "V", Some("voltage")),
                    quantity_field("current", Dimension::Current, "A", Some("current")),
                ],
            ),
            level(
                Some("watchdog"),
                "watchdog_state",
                Origin::SetpointReadback,
                vec![
                    word_field("state", &["armed", "disarmed", "unknown"], &["unknown"]),
                    quantity_field("period", Dimension::Duration, "s", None),
                ],
            ),
        ],
        streams: vec![stream(Some("telemetry"), "telemetry", None)],
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![
                var("voltage", Value::Quantity(volts(0, 0))),
                var("limit", Value::Quantity(amps(0, 0))),
                var("output", word_value("off")),
                var("ovp", Value::Quantity(volts(30, 0))),
                var("ocp", Value::Quantity(amps(5, 0))),
                var("sense", word_value("local")),
                var("watchdog", word_value("disarmed")),
                var("period", Value::Quantity(seconds(0, 0))),
            ],
            inputs: vec![var("current", Value::Quantity(amps(0, 0)))],
            tables: Vec::new(),
            groups: names(&["protection", "watchdog", "remote_sense"]),
            streams: Vec::new(),
            rating: vec![
                Rating {
                    kind: name("voltage"),
                    min: None,
                    max: volts(30, 0),
                },
                Rating {
                    kind: name("current"),
                    min: None,
                    max: amps(5, 0),
                },
            ],
            verbs: vec![
                twin_verb(
                    "set",
                    vec![
                        ("voltage", from_param("voltage")),
                        ("limit", from_param("limit")),
                    ],
                ),
                twin_verb("on", vec![("output", literal_word("on"))]),
                twin_verb("off", vec![("output", literal_word("off"))]),
                twin_verb("set_ovp", vec![("ovp", from_param("voltage"))]),
                twin_verb("set_ocp", vec![("ocp", from_param("current"))]),
                twin_verb("clear_trip", vec![("output", literal_word("on"))]),
                twin_verb(
                    "arm",
                    vec![
                        ("watchdog", literal_word("armed")),
                        ("period", from_param("period")),
                    ],
                ),
                twin_verb("kick", vec![("watchdog", literal_word("armed"))]),
                twin_verb("sense", vec![("sense", from_param("mode"))]),
            ],
            readings: vec![
                TwinReading {
                    reading: name("voltage"),
                    when: vec![is("output == on", "output", "on")],
                    values: vec![(name("voltage"), from_var("voltage"))],
                    cases: Vec::new(),
                    otherwise: Some(Value::Quantity(volts(0, 0))),
                },
                TwinReading {
                    reading: name("current"),
                    when: vec![is("output == on", "output", "on")],
                    values: vec![(name("current"), from_var("current"))],
                    cases: Vec::new(),
                    otherwise: Some(Value::Quantity(amps(0, 0))),
                },
                twin_reading(
                    "setpoint",
                    vec![
                        ("voltage", from_var("voltage")),
                        ("limit", from_var("limit")),
                    ],
                ),
                twin_reading("output", vec![("output", from_var("output"))]),
                twin_reading(
                    "protection_state",
                    vec![("voltage", from_var("ovp")), ("current", from_var("ocp"))],
                ),
                twin_reading(
                    "watchdog_state",
                    vec![
                        ("state", from_var("watchdog")),
                        ("period", from_var("period")),
                    ],
                ),
            ],
            rules: vec![TwinRule {
                when: vec![
                    is("output == on", "output", "on"),
                    condition(
                        "current > $ocp",
                        &["current"],
                        compare(CompareOp::Gt, reference("$ocp", "ocp", None)),
                    ),
                ],
                set: assignments(vec![("output", literal_word("tripped"))]),
                emit: vec![TwinEmit {
                    reading: name("trip"),
                    fields: assignments(vec![("cause", literal_word("ocp"))]),
                }],
            }],
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// `relay@1`: `close` and `open` with an effect by safe side and the state pair `contact`
/// (with `pulse`), safe positions `open` and `closed` without a default, the groups
/// `readback`, `pulse` and `metering`, and a twin of `state` with a pulse that opens again
/// after its width.
pub fn std_relay_v1() -> DeviceType {
    let by_side = |verb_name: &str| Verb {
        effect: EffectDecl::BySafeSide {
            toward_safe: EffectClass::DeEnergize,
            otherwise: EffectClass::Energize,
        },
        confirmed_by: Some(name("state")),
        pair: Some(name("contact")),
        ..verb(None, verb_name, EffectClass::Energize, Vec::new())
    };
    DeviceType {
        id: type_id("relay", 1),
        title: None,
        help: None,
        per_channel: true,
        safe: SafeDecl::ByRole {
            positions: vec![
                position("open", Some(("open", "state == open", "open"))),
                position("closed", Some(("close", "state == closed", "closed"))),
            ],
            default: None,
        },
        limit_kinds: Vec::new(),
        groups: names(&["readback", "pulse", "metering"]),
        protections: Vec::new(),
        verbs: vec![
            by_side("close"),
            by_side("open"),
            Verb {
                pair: Some(name("contact")),
                timing: Some(Timing::DeviceTimed {
                    by: Some(name("width")),
                }),
                ..verb(
                    Some("pulse"),
                    "pulse",
                    EffectClass::Energize,
                    vec![param("width", quantity(Dimension::Duration))],
                )
            },
        ],
        readings: vec![
            level(
                None,
                "state",
                Origin::SetpointReadback,
                vec![word_field(
                    "state",
                    &["closed", "open", "unknown"],
                    &["unknown"],
                )],
            ),
            level(
                Some("metering"),
                "current",
                Origin::Measured,
                vec![quantity_field("current", Dimension::Current, "A", None)],
            ),
        ],
        streams: Vec::new(),
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![var("state", word_value("open"))],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: names(&["readback", "pulse"]),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: vec![
                twin_verb("close", vec![("state", literal_word("closed"))]),
                twin_verb("open", vec![("state", literal_word("open"))]),
                TwinVerb {
                    later: vec![TwinLater {
                        after: from_param("width"),
                        set: assignments(vec![("state", literal_word("open"))]),
                        emit: Vec::new(),
                    }],
                    ..twin_verb("pulse", vec![("state", literal_word("closed"))])
                },
            ],
            readings: vec![twin_reading("state", vec![("state", from_var("state"))])],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// `debugger@1`: the base verbs and readings of design 3 with the event `halted`, the groups
/// `flash`, `symbols`, `script`, `trace` and `target_power` (whose `power_on` takes the
/// voltage held against the limit kind `voltage`, which the role's `feeds` rail binds, and is
/// released by `power_off`, gate item I1), safe positions `leave` (the default, nothing sent),
/// `halt` and `disconnect` (their verbs `de_energize` toward the safe side, else `stimulate`,
/// gate item I3), the write widths of `write8` to `write64` (1, 2, 4, 8 bytes, I9), and a twin
/// with the state machine of `state` (`reset` keeps its mode in `reset_mode`, and one rule per
/// mode turns it into the state at that instant), the memory and symbol tables, and the image
/// state.
pub fn std_debugger_v1() -> DeviceType {
    let confirmed = |verb: Verb| Verb {
        confirmed_by: Some(name("state")),
        ..verb
    };
    let stimulate =
        |verb_name: &str, params: Vec<Param>| verb(None, verb_name, EffectClass::Stimulate, params);
    let write = |verb_name: &str, first: Param| {
        verb(
            None,
            verb_name,
            EffectClass::Destructive,
            vec![first, param("value", ValueType::Int)],
        )
    };
    // The write width of `addr` (`span`, `hbs_catalog.md` 26.3): bytes, not bits.
    let write_wide = |verb_name: &str, bytes: u64| Verb {
        spans: vec![WriteSpan {
            param: name("addr"),
            bytes,
        }],
        ..write(verb_name, param("addr", ValueType::Address))
    };
    // A safe position's verb: `de_energize` toward the safe side, else `stimulate` (26.1).
    let toward_safe = |verb_name: &str| Verb {
        effect: EffectDecl::BySafeSide {
            toward_safe: EffectClass::DeEnergize,
            otherwise: EffectClass::Stimulate,
        },
        ..confirmed(stimulate(verb_name, Vec::new()))
    };
    let memory_read = |reading_name: &str, all_ones: i128| Reading {
        params: vec![
            param("addr", ValueType::Address),
            defaulted("mask", ValueType::Int, Value::Int(all_ones)),
        ],
        ..level(
            None,
            reading_name,
            Origin::Measured,
            vec![typed_field(reading_name, ValueType::Int)],
        )
    };
    let masked_memory = || TwinExpr::Masked {
        value: Box::new(TwinExpr::Lookup {
            table: name("memory"),
            key: Box::new(from_param("addr")),
        }),
        mask: Box::new(from_param("mask")),
    };
    DeviceType {
        id: type_id("debugger", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::ByRole {
            positions: vec![
                position("leave", None),
                position("halt", Some(("halt", "state == halted", "halted"))),
                position(
                    "disconnect",
                    Some(("disconnect", "state == disconnected", "disconnected")),
                ),
            ],
            default: Some(name("leave")),
        },
        limit_kinds: vec![name("voltage")],
        groups: names(&["flash", "symbols", "script", "trace", "target_power"]),
        protections: Vec::new(),
        verbs: vec![
            confirmed(stimulate("connect", Vec::new())),
            toward_safe("disconnect"),
            confirmed(stimulate(
                "reset",
                vec![param("mode", words(&["halt", "run"]))],
            )),
            toward_safe("halt"),
            confirmed(stimulate("go", Vec::new())),
            stimulate("step", Vec::new()),
            Verb {
                timing: Some(Timing::Blocks {
                    by: name("timeout"),
                }),
                ..stimulate(
                    "wait_halt",
                    vec![param("timeout", quantity(Dimension::Duration))],
                )
            },
            write_wide("write8", 1),
            write_wide("write16", 2),
            write_wide("write32", 4),
            write_wide("write64", 8),
            write("write_reg", param("name", ValueType::Text)),
            stimulate("break_set", vec![param("addr", ValueType::Address)]),
            stimulate("break_clear", vec![param("addr", ValueType::Address)]),
            Verb {
                timing: Some(Timing::Uninterruptible),
                ..verb(
                    Some("flash"),
                    "load",
                    EffectClass::Destructive,
                    vec![
                        param("image", ValueType::Image),
                        defaulted("verify", ValueType::Bool, Value::Bool(true)),
                    ],
                )
            },
            verb(
                Some("script"),
                "run",
                EffectClass::Unguarded,
                vec![param("text", ValueType::Text)],
            ),
            Verb {
                released_by: Some(name("power_off")),
                ..verb(
                    Some("target_power"),
                    "power_on",
                    EffectClass::Energize,
                    vec![limited("voltage", Dimension::Voltage, "voltage")],
                )
            },
            verb(
                Some("target_power"),
                "power_off",
                EffectClass::DeEnergize,
                Vec::new(),
            ),
        ],
        readings: vec![
            level(
                None,
                "state",
                Origin::Measured,
                vec![word_field(
                    "state",
                    &["running", "halted", "disconnected", "unknown"],
                    &["unknown"],
                )],
            ),
            memory_read("read8", 0xFF),
            memory_read("read16", 0xFFFF),
            memory_read("read32", 0xFFFF_FFFF),
            memory_read("read64", 0xFFFF_FFFF_FFFF_FFFF),
            Reading {
                params: vec![
                    param("name", ValueType::Text),
                    defaulted("mask", ValueType::Int, Value::Int(0xFFFF_FFFF_FFFF_FFFF)),
                ],
                ..level(
                    None,
                    "reg",
                    Origin::Measured,
                    vec![typed_field("reg", ValueType::Int)],
                )
            },
            Reading {
                default_field: Some(name("reason")),
                ..event(
                    None,
                    "halted",
                    vec![
                        word_field(
                            "reason",
                            &["request", "breakpoint", "step", "fault", "unknown"],
                            &["unknown"],
                        ),
                        typed_field("pc", ValueType::Address),
                    ],
                )
            },
            level(
                Some("flash"),
                "image",
                Origin::Commanded,
                vec![word_field(
                    "image",
                    &["none", "loaded", "unknown"],
                    &["unknown"],
                )],
            ),
            Reading {
                params: vec![param("name", ValueType::Text)],
                ..level(
                    Some("symbols"),
                    "var",
                    Origin::Measured,
                    vec![typed_field("var", ValueType::Int)],
                )
            },
        ],
        streams: vec![stream(Some("trace"), "trace", None)],
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![
                var("state", word_value("disconnected")),
                var("image", word_value("none")),
                var("reset_mode", word_value("none")),
            ],
            inputs: Vec::new(),
            tables: vec![
                TwinTable {
                    name: name("memory"),
                    key: ValueType::Address,
                    value: ValueType::Int,
                },
                TwinTable {
                    name: name("symbol"),
                    key: ValueType::Text,
                    value: ValueType::Int,
                },
            ],
            groups: names(&["flash", "symbols"]),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: vec![
                twin_verb("connect", vec![("state", literal_word("halted"))]),
                twin_verb("disconnect", vec![("state", literal_word("disconnected"))]),
                twin_verb("reset", vec![("reset_mode", from_param("mode"))]),
                TwinVerb {
                    emit: vec![TwinEmit {
                        reading: name("halted"),
                        fields: assignments(vec![("reason", literal_word("request"))]),
                    }],
                    ..twin_verb("halt", vec![("state", literal_word("halted"))])
                },
                twin_verb("go", vec![("state", literal_word("running"))]),
                twin_verb("load", vec![("image", literal_word("loaded"))]),
            ],
            readings: vec![
                twin_reading("state", vec![("state", from_var("state"))]),
                twin_reading("read8", vec![("read8", masked_memory())]),
                twin_reading("read16", vec![("read16", masked_memory())]),
                twin_reading("read32", vec![("read32", masked_memory())]),
                twin_reading("read64", vec![("read64", masked_memory())]),
                twin_reading("image", vec![("image", from_var("image"))]),
                twin_reading(
                    "var",
                    vec![(
                        "var",
                        TwinExpr::Lookup {
                            table: name("symbol"),
                            key: Box::new(from_param("name")),
                        },
                    )],
                ),
            ],
            rules: vec![reset_rule("halt", "halted"), reset_rule("run", "running")],
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// A rule of the debugger twin that applies the mode `reset` asked for (`hbs_catalog.md` 17.2):
/// when `reset_mode` is `mode`, the state becomes `state` and `reset_mode` is `none` again.
fn reset_rule(mode: &str, state: &str) -> TwinRule {
    let text = format!("reset_mode == {mode}");
    TwinRule {
        when: vec![is(&text, "reset_mode", mode)],
        set: assignments(vec![
            ("state", literal_word(state)),
            ("reset_mode", literal_word("none")),
        ]),
        emit: Vec::new(),
    }
}

/// `console@1`: the three sends, the safe verb `close` confirmed by the level `state`, the
/// event `line`, the derived `number`, the stream `capture` of `line`, the group
/// `control_lines`, and a twin whose sends change nothing.
pub fn std_console_v1() -> DeviceType {
    let send = |verb_name: &str, param_name: &str, value_type: ValueType| {
        verb(
            None,
            verb_name,
            EffectClass::Stimulate,
            vec![param(param_name, value_type)],
        )
    };
    DeviceType {
        id: type_id("console", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("close"),
            confirm: is("state == closed", "state", "closed"),
        }),
        limit_kinds: Vec::new(),
        groups: names(&["control_lines"]),
        protections: Vec::new(),
        verbs: vec![
            send("send", "text", ValueType::Text),
            send("send_line", "text", ValueType::Text),
            send("send_bytes", "data", ValueType::Bytes),
            Verb {
                confirmed_by: Some(name("state")),
                ..verb(None, "close", EffectClass::DeEnergize, Vec::new())
            },
            verb(
                Some("control_lines"),
                "set_dtr",
                EffectClass::Stimulate,
                vec![param("level", ValueType::Bool)],
            ),
            verb(
                Some("control_lines"),
                "set_rts",
                EffectClass::Stimulate,
                vec![param("level", ValueType::Bool)],
            ),
            verb(
                Some("control_lines"),
                "send_break",
                EffectClass::Stimulate,
                Vec::new(),
            ),
        ],
        readings: vec![
            level(
                None,
                "state",
                Origin::SetpointReadback,
                vec![word_field("state", &["open", "closed"], &[])],
            ),
            event(None, "line", vec![typed_field("text", ValueType::Text)]),
            Reading {
                params: vec![
                    param("pattern", ValueType::Text),
                    param("unit", ValueType::Unit),
                ],
                derived: Some(Derived {
                    from: name("line"),
                    extract: name("number"),
                }),
                ..event(None, "number", Vec::new())
            },
        ],
        streams: vec![stream(None, "capture", Some("line"))],
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![var("state", word_value("open"))],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: Vec::new(),
            streams: names(&["capture"]),
            rating: Vec::new(),
            verbs: vec![
                twin_verb("send", Vec::new()),
                twin_verb("send_line", Vec::new()),
                twin_verb("send_bytes", Vec::new()),
                twin_verb("close", vec![("state", literal_word("closed"))]),
            ],
            readings: vec![twin_reading("state", vec![("state", from_var("state"))])],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// `can@1`: `send`, the safe verb `bus_off` confirmed by the level `state`, the event `frame`
/// with the filter `id` and the default field `data`, the stream `log` of `frame`, the groups
/// `fd` and `error_frames`, and a twin whose sends change nothing.
pub fn std_can_v1() -> DeviceType {
    DeviceType {
        id: type_id("can", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("bus_off"),
            confirm: is("state == off", "state", "off"),
        }),
        limit_kinds: Vec::new(),
        groups: names(&["fd", "error_frames"]),
        protections: Vec::new(),
        verbs: vec![
            verb(
                None,
                "send",
                EffectClass::Stimulate,
                vec![param("id", ValueType::Int), param("data", ValueType::Bytes)],
            ),
            Verb {
                confirmed_by: Some(name("state")),
                ..verb(None, "bus_off", EffectClass::DeEnergize, Vec::new())
            },
        ],
        readings: vec![
            level(
                None,
                "state",
                Origin::SetpointReadback,
                vec![word_field("state", &["on", "off"], &[])],
            ),
            Reading {
                default_field: Some(name("data")),
                params: vec![Param {
                    required: false,
                    filter: Some(name("id")),
                    ..param("id", ValueType::Int)
                }],
                ..event(
                    None,
                    "frame",
                    vec![
                        typed_field("id", ValueType::Int),
                        typed_field("data", ValueType::Bytes),
                        typed_field("dlc", ValueType::Int),
                    ],
                )
            },
            event(
                Some("error_frames"),
                "error_frame",
                vec![typed_field("kind", ValueType::Text)],
            ),
        ],
        streams: vec![stream(None, "log", Some("frame"))],
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![var("state", word_value("on"))],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: Vec::new(),
            streams: names(&["log"]),
            rating: Vec::new(),
            verbs: vec![
                twin_verb("send", Vec::new()),
                twin_verb("bus_off", vec![("state", literal_word("off"))]),
            ],
            readings: vec![twin_reading("state", vec![("state", from_var("state"))])],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// `raw@1`, the endpoint: two unguarded verbs, `query` with the output `reply`, no reading,
/// `safe = "none"` and `twin = "none"`.
pub fn std_raw_v1() -> DeviceType {
    DeviceType {
        id: type_id("raw", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::None,
        limit_kinds: Vec::new(),
        groups: Vec::new(),
        protections: Vec::new(),
        verbs: vec![
            verb(
                None,
                "send",
                EffectClass::Unguarded,
                vec![param("data", ValueType::Bytes)],
            ),
            Verb {
                outputs: vec![typed_field("reply", ValueType::Bytes)],
                ..verb(
                    None,
                    "query",
                    EffectClass::Unguarded,
                    vec![param("data", ValueType::Bytes)],
                )
            },
        ],
        readings: Vec::new(),
        streams: Vec::new(),
        units: Vec::new(),
        twin: None,
        resources: crate::session::ResourceDecls::none(),
    }
}

pub(super) fn known(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("{fixture}: `{text}` is not a digest"),
    }
}

pub(super) fn names(texts: &[&str]) -> Vec<Name> {
    texts.iter().map(|text| name(text)).collect()
}

/// `<text>` as a condition on the bare name `left` compared for equality with the word
/// `value`, with ranges into `text`.
pub(super) fn is(text: &str, left: &str, value: &str) -> Condition {
    condition(text, &[left], compare(CompareOp::Eq, word(value)))
}

/// A safe position: its word, and the verb, the confirm text and the word it confirms.
fn position(position_word: &str, reach: Option<(&str, &str, &str)>) -> SafePosition {
    SafePosition {
        word: name(position_word),
        reach: reach.map(|(verb_name, confirm, confirmed)| SafeState {
            verb: name(verb_name),
            confirm: is(confirm, "state", confirmed),
        }),
    }
}

/// A verb of one effect class, in a group or not, with every other key not declared.
pub(super) fn verb(
    group: Option<&str>,
    verb_name: &str,
    effect: EffectClass,
    params: Vec<Param>,
) -> Verb {
    Verb {
        name: name(verb_name),
        group: group.map(name),
        effect: EffectDecl::Always(effect),
        params,
        outputs: Vec::new(),
        requires_fresh: Vec::new(),
        confirmed_by: None,
        pair: None,
        released_by: None,
        spans: Vec::new(),
        timing: None,
        typical: None,
        title: None,
        help: None,
    }
}

/// A required parameter without a limit kind.
pub(super) fn param(param_name: &str, value_type: ValueType) -> Param {
    Param {
        name: name(param_name),
        value_type,
        limit: None,
        required: true,
        default: None,
        primary: false,
        range: None,
        filter: None,
        help: None,
    }
}

/// A required quantity parameter held against a limit kind.
pub(super) fn limited(param_name: &str, dimension: Dimension, limit: &str) -> Param {
    Param {
        limit: Some(name(limit)),
        ..param(param_name, ValueType::Quantity(dimension))
    }
}

/// A parameter with a default, so not required.
fn defaulted(param_name: &str, value_type: ValueType, default: Value) -> Param {
    Param {
        required: false,
        default: Some(default),
        ..param(param_name, value_type)
    }
}

fn quantity(dimension: Dimension) -> ValueType {
    ValueType::Quantity(dimension)
}

pub(super) fn words(texts: &[&str]) -> ValueType {
    ValueType::Enum(names(texts))
}

/// A level reading sampled every 100 ms.
pub(super) fn level(
    group: Option<&str>,
    reading_name: &str,
    origin: Origin,
    fields: Vec<ReadingField>,
) -> Reading {
    Reading {
        name: name(reading_name),
        group: group.map(name),
        class: ReadingClass::Level,
        origin,
        fields,
        default_field: None,
        params: Vec::new(),
        poll_period: Some(POLL_PERIOD),
        derived: None,
        title: None,
        help: None,
    }
}

/// An event reading of the origin `measured`.
pub(super) fn event(group: Option<&str>, reading_name: &str, fields: Vec<ReadingField>) -> Reading {
    Reading {
        class: ReadingClass::Event,
        poll_period: None,
        ..level(group, reading_name, Origin::Measured, fields)
    }
}

/// A field that reports a quantity in `symbol`.
pub(super) fn quantity_field(
    field_name: &str,
    dimension: Dimension,
    symbol: &str,
    limit: Option<&str>,
) -> ReadingField {
    ReadingField {
        name: name(field_name),
        value_type: ValueType::Quantity(dimension),
        unit: Some(unit(symbol)),
        limit: limit.map(name),
        not_known: Vec::new(),
    }
}

/// A field of the enumeration `values` whose words `not_known` mean "not known".
pub(super) fn word_field(field_name: &str, values: &[&str], not_known: &[&str]) -> ReadingField {
    ReadingField {
        not_known: names(not_known),
        ..typed_field(field_name, words(values))
    }
}

/// A field of a type that is neither a quantity nor an enumeration (`type = "<word>"`).
pub(super) fn typed_field(field_name: &str, value_type: ValueType) -> ReadingField {
    ReadingField {
        name: name(field_name),
        value_type,
        unit: None,
        limit: None,
        not_known: Vec::new(),
    }
}

pub(super) fn stream(group: Option<&str>, stream_name: &str, records: Option<&str>) -> Stream {
    Stream {
        name: name(stream_name),
        group: group.map(name),
        records: records.map(name),
        params: Vec::new(),
        title: None,
        help: None,
    }
}

pub(super) fn var(var_name: &str, initial: Value) -> TwinVar {
    TwinVar {
        name: name(var_name),
        initial,
    }
}

pub(super) fn word_value(text: &str) -> Value {
    Value::Word(name(text))
}

pub(super) fn literal_word(text: &str) -> TwinExpr {
    TwinExpr::Literal(word_value(text))
}

pub(super) fn from_param(param_name: &str) -> TwinExpr {
    TwinExpr::Param(name(param_name))
}

pub(super) fn from_var(var_name: &str) -> TwinExpr {
    TwinExpr::Var(name(var_name))
}

pub(super) fn assignments(pairs: Vec<(&str, TwinExpr)>) -> Vec<(Name, TwinExpr)> {
    pairs
        .into_iter()
        .map(|(target, expr)| (name(target), expr))
        .collect()
}

/// A twin verb entry with its `set` only.
pub(super) fn twin_verb(verb_name: &str, set: Vec<(&str, TwinExpr)>) -> TwinVerb {
    TwinVerb {
        verb: name(verb_name),
        set: assignments(set),
        put: Vec::new(),
        emit: Vec::new(),
        later: Vec::new(),
    }
}

/// A twin reading entry without `when`.
pub(super) fn twin_reading(reading_name: &str, values: Vec<(&str, TwinExpr)>) -> TwinReading {
    TwinReading {
        reading: name(reading_name),
        when: Vec::new(),
        values: assignments(values),
        cases: Vec::new(),
        otherwise: None,
    }
}
