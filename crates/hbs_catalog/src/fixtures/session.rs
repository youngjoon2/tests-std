//! The hand type of the stage-3 declarations (contract change P3-C1, package P3-N1):
//! `fixtures/s15/session/pack/types/bus.type.toml` ([`TEXT_RIG_BUS`]), the declarations the
//! decoder must give for it ([`rig_bus_resources`]), the whole type ([`rig_bus_v1`]) and a
//! registry of that one type with the product units ([`registry_rig_bus`]). Struct literals
//! written from the file; nothing is read from the text.

use hbs_schema::fixtures::{decimal, millis, name, seconds, type_id, unit};
use hbs_schema::{Dimension, EffectClass, Nanos, Origin, Quantity, UnitTable, Value, ValueType};

use super::std_pack::{
    event, from_param, from_var, is, level, literal_word, names, param, quantity_field, stream,
    twin_reading, twin_verb, typed_field, var, verb, word_field, word_value,
};
use crate::registry::Content;
use crate::session::{
    Aggregate, ArtifactDecl, Ends, ResourceDecls, Resides, Session, SessionField, TableColumn,
    TableParam, TwinAggregate, TwinSession, TwinSessionValue,
};
use crate::{
    DeviceType, Param, Reading, Registry, SafeDecl, SafeState, Twin, TwinEmit, Verb,
};

/// `fixtures/s15/session/pack/types/bus.type.toml`: the type `rig.bus@1` with every key of the
/// stage-3 declarations.
pub const TEXT_RIG_BUS: &str =
    include_str!("../../../../fixtures/s15/session/pack/types/bus.type.toml");

/// `100 ms`, the poll period of the file's levels and of `periodic`.
const POLL: Nanos = Nanos(100_000_000);

/// A duration parameter in the range `1 ms .. 10 s`.
fn period(limit: Option<&str>) -> Param {
    Param {
        range: Some((
            Value::Quantity(millis(1, 0)),
            Value::Quantity(seconds(10, 0)),
        )),
        limit: limit.map(name),
        ..param("period", ValueType::Quantity(Dimension::Duration))
    }
}

/// A filter parameter `id` of an event's field `id`.
fn id_filter() -> Param {
    Param {
        required: false,
        filter: Some(name("id")),
        ..param("id", ValueType::Int)
    }
}

/// The `frame` the twin emits: `id` and, when `data`, `data` from the parameters.
fn frame(data: bool) -> TwinEmit {
    let mut fields = vec![(name("id"), from_param("id"))];
    if data {
        fields.push((name("data"), from_param("data")));
    }
    TwinEmit {
        reading: name("frame"),
        fields,
    }
}

/// The sessions of the file: `periodic` and `burst` of the group `cyclic`, `profile` of the group
/// `replay`.
fn sessions() -> Vec<Session> {
    let duration = ValueType::Quantity(Dimension::Duration);
    let none = |session: &str, group: &str| Session {
        name: name(session),
        group: Some(name(group)),
        effect: EffectClass::Stimulate,
        resides: Resides::Adapter,
        ends: Ends::UntilStop,
        max_live: 1,
        params: Vec::new(),
        update: Vec::new(),
        fields: Vec::new(),
        poll_period: None,
        stopped_by: None,
        tables: Vec::new(),
        artifacts: Vec::new(),
        title: None,
        help: None,
    };
    vec![
        Session {
            max_live: 8,
            params: vec![
                param("id", ValueType::Int),
                param("data", ValueType::Bytes),
                period(Some("period")),
            ],
            update: names(&["data", "period"]),
            fields: vec![SessionField {
                field: typed_field("sent", ValueType::Int),
                origin: Origin::Commanded,
            }],
            poll_period: Some(POLL),
            ..none("periodic", "cyclic")
        },
        Session {
            ends: Ends::ByItself,
            max_live: 2,
            params: vec![
                param("id", ValueType::Int),
                period(None),
                param("length", duration.clone()),
            ],
            ..none("burst", "cyclic")
        },
        Session {
            effect: EffectClass::Energize,
            resides: Resides::Device,
            ends: Ends::ByItself,
            params: vec![param("file", ValueType::Path)],
            fields: vec![SessionField {
                field: typed_field("row", ValueType::Int),
                origin: Origin::Acknowledged,
            }],
            poll_period: Some(Nanos(200_000_000)),
            stopped_by: Some(name("replay_abort")),
            tables: vec![TableParam {
                param: name("file"),
                columns: vec![
                    TableColumn {
                        name: name("at"),
                        value_type: duration,
                    },
                    TableColumn {
                        name: name("level"),
                        value_type: ValueType::Int,
                    },
                ],
            }],
            artifacts: vec![ArtifactDecl {
                name: name("trace"),
                media: "text/csv".to_owned(),
                max_bytes: 4_194_304,
            }],
            ..none("profile", "replay")
        },
    ]
}

/// The stage-3 declarations of [`TEXT_RIG_BUS`], in file order.
pub fn rig_bus_resources() -> ResourceDecls {
    ResourceDecls {
        sessions: sessions(),
        aggregates: vec![(
            name("rate"),
            Aggregate {
                of: name("frame"),
                over: name("window"),
            },
        )],
        sensitive: names(&["seed"]),
        verb_artifacts: vec![(
            name("dump"),
            vec![ArtifactDecl {
                name: name("dump"),
                media: "application/octet-stream".to_owned(),
                max_bytes: 1_048_576,
            }],
        )],
        max_rates: vec![(
            name("log"),
            Quantity {
                value: decimal(1, 0),
                unit: unit("kHz"),
            },
        )],
        twin_sessions: vec![
            TwinSession {
                session: name("periodic"),
                every: Some(from_param("period")),
                lasts: None,
                set: Vec::new(),
                emit: vec![frame(true)],
                fields: vec![(name("sent"), TwinSessionValue::Ticks)],
            },
            TwinSession {
                session: name("burst"),
                every: Some(from_param("period")),
                lasts: Some(from_param("length")),
                set: Vec::new(),
                emit: vec![frame(false)],
                fields: Vec::new(),
            },
        ],
        twin_aggregates: vec![(
            name("rate"),
            vec![
                (name("count"), TwinAggregate::Count),
                (name("max_gap"), TwinAggregate::MaxGap),
                (
                    name("max_dlc"),
                    TwinAggregate::Max { field: name("dlc") },
                ),
            ],
        )],
    }
}

/// The readings of the file: `state`, `frame`, `seed`, and the aggregate level `rate` of the
/// group `stats`.
fn readings() -> Vec<Reading> {
    vec![
        level(
            None,
            "state",
            Origin::SetpointReadback,
            vec![word_field("state", &["on", "off"], &[])],
        ),
        Reading {
            default_field: Some(name("data")),
            params: vec![id_filter()],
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
        level(
            None,
            "seed",
            Origin::Measured,
            vec![typed_field("seed", ValueType::Bytes)],
        ),
        Reading {
            params: vec![
                id_filter(),
                Param {
                    range: Some((
                        Value::Quantity(millis(10, 0)),
                        Value::Quantity(seconds(60, 0)),
                    )),
                    ..param("window", ValueType::Quantity(Dimension::Duration))
                },
            ],
            ..level(
                Some("stats"),
                "rate",
                Origin::Measured,
                vec![
                    typed_field("count", ValueType::Int),
                    quantity_field("max_gap", Dimension::Duration, "ms", None),
                    typed_field("max_dlc", ValueType::Int),
                ],
            )
        },
    ]
}

/// `rig.bus@1` as the decoder must give it for [`TEXT_RIG_BUS`].
pub fn rig_bus_v1() -> DeviceType {
    DeviceType {
        id: type_id("rig.bus", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("bus_off"),
            confirm: is("state == off", "state", "off"),
        }),
        limit_kinds: names(&["period"]),
        groups: names(&["cyclic", "replay", "stats"]),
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
            verb(
                None,
                "unlock",
                EffectClass::Setpoint,
                vec![param("key", ValueType::Secret)],
            ),
            verb(None, "dump", EffectClass::Observe, Vec::new()),
            verb(
                Some("replay"),
                "replay_abort",
                EffectClass::DeEnergize,
                Vec::new(),
            ),
        ],
        readings: readings(),
        streams: vec![stream(None, "log", Some("frame"))],
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![var("state", word_value("on"))],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: names(&["cyclic", "stats"]),
            streams: names(&["log"]),
            rating: Vec::new(),
            verbs: vec![
                crate::TwinVerb {
                    emit: vec![frame(true)],
                    ..twin_verb("send", Vec::new())
                },
                twin_verb("bus_off", vec![("state", literal_word("off"))]),
            ],
            readings: vec![twin_reading("state", vec![("state", from_var("state"))])],
            rules: Vec::new(),
        }),
        resources: rig_bus_resources(),
    }
}

/// A registry of [`rig_bus_v1`] alone, with the product units: what the plan of the hand test
/// files of `fixtures/s15/session/syntax/` binds `uses rig.bus bus` with.
pub fn registry_rig_bus() -> Registry {
    Registry::assemble_with(Content::plain(vec![rig_bus_v1()], UnitTable::product()))
}
