//! The std pack's `supply@1` type file, its tree and its typed model, written by hand.
//!
//! The tree declares every key and value of the file in file order; the builder checks each
//! against the text and takes its byte range. The model is a struct literal written from
//! plan 1.2 and the description document; nothing is read from the text.

use hbs_schema::fixtures::{TreeBuilder, TreeItem, amps, name, type_id, unit, volts};
use hbs_schema::{Digest, Dimension, EffectClass, Nanos, Origin, Tree, Value, ValueType};
use hbs_script::fixtures::{compare, condition, word};
use hbs_script::{CompareOp, Condition};

use crate::{
    DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl, SafeState, Twin,
    TwinExpr, TwinReading, TwinVar, TwinVerb, Verb,
};

/// The stage-1 type file `supply.type.toml`, embedded from its frozen copy under
/// `fixtures/s1/types/` (S2-C plan L-8): the bytes `packs/std/types/supply.type.toml` had in
/// stage 1.
pub const TEXT_SUPPLY_V1: &str = include_str!("../../../../fixtures/s1/types/supply.type.toml");

/// The digest file of the type files: `fixtures/s1/digests/types.txt`.
pub const TEXT_DIGESTS_TYPES: &str = include_str!("../../../../fixtures/s1/digests/types.txt");

/// The poll period of every reading of the file: `100 ms`.
const POLL_PERIOD: Nanos = Nanos(100_000_000);

/// The tree that reading [`TEXT_SUPPLY_V1`] gives, with the byte range of every key and
/// value.
pub fn tree_supply_v1() -> Tree {
    let text = TreeItem::text;
    TreeBuilder::new("tree_supply_v1", TEXT_SUPPLY_V1)
        .pair("type", text("supply@1"))
        .pair("per_channel", TreeItem::boolean(true))
        .pair(
            "safe",
            TreeItem::inline(vec![
                ("verb", text("off")),
                ("confirm", text("output == off")),
            ]),
        )
        .pair(
            "limit_kinds",
            TreeItem::array(vec![text("voltage"), text("current")]),
        )
        // Verbs.
        .header(&["verb", "set"])
        .pair("effect", text("setpoint"))
        .header(&["verb", "set", "param", "voltage"])
        .pair("type", text("voltage"))
        .pair("limit", text("voltage"))
        .header(&["verb", "set", "param", "limit"])
        .pair("type", text("current"))
        .pair("limit", text("current"))
        .header(&["verb", "on"])
        .pair("effect", text("energize"))
        .pair("requires_fresh", TreeItem::array(vec![text("setpoint")]))
        .header(&["verb", "off"])
        .pair("effect", text("de_energize"))
        // Readings.
        .header(&["reading", "voltage"])
        .pair("class", text("level"))
        .pair("unit", text("V"))
        .pair("origin", text("measured"))
        .pair("poll_period", text("100 ms"))
        .header(&["reading", "current"])
        .pair("class", text("level"))
        .pair("unit", text("A"))
        .pair("origin", text("measured"))
        .pair("poll_period", text("100 ms"))
        .header(&["reading", "setpoint"])
        .pair("class", text("level"))
        .pair("origin", text("setpoint_readback"))
        .pair("poll_period", text("100 ms"))
        .header(&["reading", "setpoint", "field", "voltage"])
        .pair("unit", text("V"))
        .pair("limit", text("voltage"))
        .header(&["reading", "setpoint", "field", "limit"])
        .pair("unit", text("A"))
        .pair("limit", text("current"))
        .header(&["reading", "output"])
        .pair("class", text("level"))
        .pair(
            "values",
            TreeItem::array(vec![
                text("on"),
                text("off"),
                text("tripped"),
                text("unknown"),
            ]),
        )
        .pair("origin", text("setpoint_readback"))
        .pair("poll_period", text("100 ms"))
        // The twin.
        .header(&["twin"])
        .pair(
            "state",
            TreeItem::inline(vec![
                ("voltage", text("0 V")),
                ("limit", text("0 A")),
                ("output", text("off")),
            ]),
        )
        .pair("input", TreeItem::inline(vec![("current", text("0 A"))]))
        .header(&["twin", "verb", "set"])
        .pair(
            "set",
            TreeItem::inline(vec![
                ("voltage", text("{voltage}")),
                ("limit", text("{limit}")),
            ]),
        )
        .header(&["twin", "verb", "on"])
        .pair("set", TreeItem::inline(vec![("output", text("on"))]))
        .header(&["twin", "verb", "off"])
        .pair("set", TreeItem::inline(vec![("output", text("off"))]))
        .header(&["twin", "reading", "voltage"])
        .pair("when", TreeItem::array(vec![text("output == on")]))
        .pair("value", text("voltage"))
        .pair("otherwise", text("0 V"))
        .header(&["twin", "reading", "current"])
        .pair("when", TreeItem::array(vec![text("output == on")]))
        .pair("value", text("current"))
        .pair("otherwise", text("0 A"))
        .header(&["twin", "reading", "setpoint"])
        .pair(
            "fields",
            TreeItem::inline(vec![("voltage", text("voltage")), ("limit", text("limit"))]),
        )
        .header(&["twin", "reading", "output"])
        .pair("value", text("output"))
        .finish()
}

/// The type that decoding [`tree_supply_v1`] gives. Every member contract 24 added is
/// "nothing declared": the stage-1 file declares none of them.
pub fn supply_v1() -> DeviceType {
    DeviceType {
        id: type_id("supply", 1),
        title: None,
        help: None,
        per_channel: true,
        safe: SafeDecl::Fixed(SafeState {
            verb: name("off"),
            confirm: output_is("output == off", "off"),
        }),
        limit_kinds: vec![name("voltage"), name("current")],
        groups: Vec::new(),
        protections: Vec::new(),
        verbs: vec![
            stage_one_verb(
                "set",
                EffectClass::Setpoint,
                vec![
                    param("voltage", Dimension::Voltage, "voltage"),
                    param("limit", Dimension::Current, "current"),
                ],
                Vec::new(),
            ),
            stage_one_verb(
                "on",
                EffectClass::Energize,
                Vec::new(),
                vec![name("setpoint")],
            ),
            stage_one_verb("off", EffectClass::DeEnergize, Vec::new(), Vec::new()),
        ],
        readings: vec![
            level(
                "voltage",
                Origin::Measured,
                vec![quantity_field("voltage", Dimension::Voltage, "V", None)],
            ),
            level(
                "current",
                Origin::Measured,
                vec![quantity_field("current", Dimension::Current, "A", None)],
            ),
            level(
                "setpoint",
                Origin::SetpointReadback,
                vec![
                    quantity_field("voltage", Dimension::Voltage, "V", Some("voltage")),
                    quantity_field("limit", Dimension::Current, "A", Some("current")),
                ],
            ),
            level(
                "output",
                Origin::SetpointReadback,
                vec![ReadingField {
                    name: name("output"),
                    value_type: ValueType::Enum(vec![
                        name("on"),
                        name("off"),
                        name("tripped"),
                        name("unknown"),
                    ]),
                    unit: None,
                    limit: None,
                    not_known: Vec::new(),
                }],
            ),
        ],
        streams: Vec::new(),
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![
                var("voltage", Value::Quantity(volts(0, 0))),
                var("limit", Value::Quantity(amps(0, 0))),
                var("output", Value::Word(name("off"))),
            ],
            inputs: vec![var("current", Value::Quantity(amps(0, 0)))],
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: vec![
                TwinVerb {
                    verb: name("set"),
                    set: vec![
                        (name("voltage"), TwinExpr::Param(name("voltage"))),
                        (name("limit"), TwinExpr::Param(name("limit"))),
                    ],
                    put: Vec::new(),
                    emit: Vec::new(),
                    later: Vec::new(),
                },
                TwinVerb {
                    verb: name("on"),
                    set: vec![(name("output"), TwinExpr::Literal(Value::Word(name("on"))))],
                    put: Vec::new(),
                    emit: Vec::new(),
                    later: Vec::new(),
                },
                TwinVerb {
                    verb: name("off"),
                    set: vec![(name("output"), TwinExpr::Literal(Value::Word(name("off"))))],
                    put: Vec::new(),
                    emit: Vec::new(),
                    later: Vec::new(),
                },
            ],
            readings: vec![
                TwinReading {
                    reading: name("voltage"),
                    when: vec![output_is("output == on", "on")],
                    values: vec![(name("voltage"), TwinExpr::Var(name("voltage")))],
                    cases: Vec::new(),
                    otherwise: Some(Value::Quantity(volts(0, 0))),
                },
                TwinReading {
                    reading: name("current"),
                    when: vec![output_is("output == on", "on")],
                    values: vec![(name("current"), TwinExpr::Var(name("current")))],
                    cases: Vec::new(),
                    otherwise: Some(Value::Quantity(amps(0, 0))),
                },
                TwinReading {
                    reading: name("setpoint"),
                    when: Vec::new(),
                    values: vec![
                        (name("voltage"), TwinExpr::Var(name("voltage"))),
                        (name("limit"), TwinExpr::Var(name("limit"))),
                    ],
                    cases: Vec::new(),
                    otherwise: None,
                },
                TwinReading {
                    reading: name("output"),
                    when: Vec::new(),
                    values: vec![(name("output"), TwinExpr::Var(name("output")))],
                    cases: Vec::new(),
                    otherwise: None,
                },
            ],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// The digest of [`TEXT_SUPPLY_V1`], as `types.txt` lists it.
pub fn digest_supply_v1() -> Digest {
    let text = "sha256:cb7c4bada546b7e703405ff75895a9a0f3d8818925b07523965074bddc08eef7";
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("digest_supply_v1: `{text}` is not a digest"),
    }
}

/// `<text>` as a condition on the bare name `output` compared for equality with a word, with
/// ranges into `text`.
fn output_is(text: &str, value: &str) -> Condition {
    condition(text, &["output"], compare(CompareOp::Eq, word(value)))
}

/// A base verb of the stage-1 file: one effect class, none of the keys contract 24 adds.
fn stage_one_verb(
    verb_name: &str,
    effect: EffectClass,
    params: Vec<Param>,
    requires_fresh: Vec<hbs_schema::Name>,
) -> Verb {
    Verb {
        name: name(verb_name),
        group: None,
        effect: EffectDecl::Always(effect),
        params,
        outputs: Vec::new(),
        requires_fresh,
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

/// A required parameter that holds a quantity and is held against a limit kind.
fn param(param_name: &str, dimension: Dimension, limit: &str) -> Param {
    Param {
        name: name(param_name),
        value_type: ValueType::Quantity(dimension),
        limit: Some(name(limit)),
        required: true,
        default: None,
        primary: false,
        range: None,
        filter: None,
        help: None,
    }
}

/// A level reading sampled every 100 ms.
fn level(reading_name: &str, origin: Origin, fields: Vec<ReadingField>) -> Reading {
    Reading {
        name: name(reading_name),
        group: None,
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

/// A reading field that reports a quantity in `symbol`.
fn quantity_field(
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

fn var(var_name: &str, initial: Value) -> TwinVar {
    TwinVar {
        name: name(var_name),
        initial,
    }
}
