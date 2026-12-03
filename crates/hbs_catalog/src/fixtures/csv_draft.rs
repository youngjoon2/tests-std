//! The registry of the CSV draft fixtures (ADR 0056, `fixtures/s7/csv/draft/`): the pack
//! `example` with the type `example.bench@1`, the group `example.cycle@1`, and the version 2 map
//! `bench-map.toml`, its ranged tree and the commands its decoding must give, all by hand.

use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_id, type_name};
use hbs_schema::{Dimension, EffectClass, Origin, Tree, UnitTable, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};

use super::builders::{param, reading, reading_field, safe_state, verb};
use crate::registry::Content;
use crate::{
    CommandDef, CommandId, CommandKind, CommandOrigin, CsvCommand, CsvCommands, CsvKind, CsvOrigin,
    CsvRole, CsvSource, CsvTarget, DeviceType, Effects, PackEntry, PackPlace, PackState,
    ReadingClass, Registry, SafeDecl, Verb,
};

/// `fixtures/s7/csv/draft/bench-map.toml`: the map of version 2 of the draft fixtures.
pub const TEXT_CSV_DRAFT_MAP: &str =
    include_str!("../../../../fixtures/s7/csv/draft/bench-map.toml");

/// The tree that reading [`TEXT_CSV_DRAFT_MAP`] gives, with the byte range of every key and
/// value.
pub fn tree_csv_draft_map() -> Tree {
    let text = TreeItem::text;
    let empty = || TreeItem::inline(Vec::new());
    let mut tree = TreeBuilder::new("tree_csv_draft_map", TEXT_CSV_DRAFT_MAP)
        .pair("version", TreeItem::integer(2))
        .array_header(&["command"])
        .pair(
            "names",
            TreeItem::array(vec![text("Wait"), text("WaitTime")]),
        )
        .pair("kind", text("wait"))
        .pair("member", text("wait"))
        .pair("role", text("none"))
        .pair(
            "params",
            TreeItem::inline(vec![("waitTime", text("duration_ms"))]),
        );
    let action = |tree: TreeBuilder<'static>, alias: &str, member: &str| {
        tree.array_header(&["command"])
            .pair("names", TreeItem::array(vec![text(alias)]))
            .pair("kind", text("action"))
            .pair("type", text("example.bench@1"))
            .pair("member", text(member))
            .pair("role", text("fixed:main"))
    };
    tree = action(tree, "On", "on").pair("params", empty());
    tree = action(tree, "Off", "off").pair("params", empty());
    tree = action(tree, "Mode", "set")
        .pair(
            "params",
            TreeItem::inline(vec![("level", text("level")), ("speed", text("mode"))]),
        )
        .pair(
            "words",
            TreeItem::inline(vec![(
                "speed",
                TreeItem::inline(vec![("FAST", text("fast")), ("SLOW", text("slow"))]),
            )]),
        );
    tree = action(tree, "Ramp", "ramp")
        .pair("params", TreeItem::inline(vec![("to", text("to"))]))
        .pair("unit", TreeItem::inline(vec![("to", text("V"))]));
    tree = action(tree, "PulseShort", "pulse")
        .pair("params", empty())
        .pair("const", TreeItem::inline(vec![("width", text("10ms"))]));
    tree = action(tree, "PulseLong", "pulse")
        .pair("params", empty())
        .pair("const", TreeItem::inline(vec![("width", text("100ms"))]));
    tree = tree
        .array_header(&["command"])
        .pair("names", TreeItem::array(vec![text("Edge")]))
        .pair("kind", text("expect"))
        .pair("observe", text("event"))
        .pair("type", text("example.bench@1"))
        .pair("member", text("edge"))
        .pair("role", text("fixed:main"))
        .pair(
            "params",
            TreeItem::inline(vec![
                ("lo", text("expected_min")),
                ("hi", text("expected_max")),
            ]),
        )
        .pair(
            "unit",
            TreeItem::inline(vec![("lo", text("V")), ("hi", text("V"))]),
        )
        .array_header(&["command"])
        .pair("names", TreeItem::array(vec![text("Cycle")]))
        .pair("kind", text("call"))
        .pair("member", text("example.cycle@1"))
        .pair("role", text("none"))
        .pair(
            "params",
            TreeItem::inline(vec![("count", text("count")), ("off", text("off_time"))]),
        )
        .pair("unit", TreeItem::inline(vec![("off", text("ms"))]));
    tree = action(tree, "Boost", "boost").pair("params", empty());
    tree = action(tree, "Broken", "idle")
        .pair("params", TreeItem::inline(vec![("x", text("nothing"))]));
    tree = action(tree, "Twice", "reset").pair("params", empty());
    tree = action(tree, "Twice", "reset").pair("params", empty());
    tree.finish()
}

fn key(csv: &str, hbt: &str) -> (String, CsvTarget) {
    (csv.to_owned(), CsvTarget::cell(name(hbt)))
}

fn cell(csv: &str, hbt: &str, unit: Option<&str>, words: &[(&str, &str)]) -> (String, CsvTarget) {
    (
        csv.to_owned(),
        CsvTarget {
            name: name(hbt),
            source: CsvSource::Cell {
                unit: unit.map(str::to_owned),
                words: words
                    .iter()
                    .map(|(spelling, word)| ((*spelling).to_owned(), name(word)))
                    .collect(),
            },
        },
    )
}

fn constant(hbt: &str, value: &str) -> (String, CsvTarget) {
    (
        hbt.to_owned(),
        CsvTarget {
            name: name(hbt),
            source: CsvSource::Constant(value.to_owned()),
        },
    )
}

/// The command of `bench-map.toml` for `alias`: an action of `example.bench@1` with the role
/// `main`, without parameters. The range is left empty: [`csv_draft_commands`] sets each one.
fn bench_command(alias: &str, kind: CsvKind, member: &str) -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec![alias.to_owned()],
        kind,
        device: Some(type_id("example.bench", 1)),
        member: name(member),
        role: CsvRole::Fixed(name("main")),
        omit: Default::default(),
        params: Vec::new(),
    }
}

/// The commands decoding [`tree_csv_draft_map`] gives, in file order. The range of each is the
/// range of its element of the array of tables: its `[[command]]` header (rule 6 of the tree
/// ranges, `hbs_schema.md`), found here by the header's place in the text.
pub fn csv_draft_commands() -> Vec<CsvCommand> {
    let unit = |csv: &str, hbt: &str, unit: &str| cell(csv, hbt, Some(unit), &[]);
    let mut commands = vec![
        CsvCommand {
            names: vec!["Wait".to_owned(), "WaitTime".to_owned()],
            kind: CsvKind::Wait,
            device: None,
            member: name("wait"),
            role: CsvRole::None,
            params: vec![key("waitTime", "duration_ms")],
            ..bench_command("Wait", CsvKind::Wait, "wait")
        },
        bench_command("On", CsvKind::Action, "on"),
        bench_command("Off", CsvKind::Action, "off"),
        CsvCommand {
            params: vec![
                key("level", "level"),
                cell("speed", "mode", None, &[("FAST", "fast"), ("SLOW", "slow")]),
            ],
            ..bench_command("Mode", CsvKind::Action, "set")
        },
        CsvCommand {
            params: vec![unit("to", "to", "V")],
            ..bench_command("Ramp", CsvKind::Action, "ramp")
        },
        CsvCommand {
            params: vec![constant("width", "10ms")],
            ..bench_command("PulseShort", CsvKind::Action, "pulse")
        },
        CsvCommand {
            params: vec![constant("width", "100ms")],
            ..bench_command("PulseLong", CsvKind::Action, "pulse")
        },
        CsvCommand {
            params: vec![
                unit("lo", "expected_min", "V"),
                unit("hi", "expected_max", "V"),
            ],
            ..bench_command("Edge", CsvKind::Event, "edge")
        },
        CsvCommand {
            kind: CsvKind::Call(CommandId {
                name: type_name("example.cycle"),
                major: Some(1),
            }),
            device: None,
            member: name("cycle"),
            role: CsvRole::None,
            params: vec![key("count", "count"), unit("off", "off_time", "ms")],
            ..bench_command("Cycle", CsvKind::Wait, "cycle")
        },
        bench_command("Boost", CsvKind::Action, "boost"),
        CsvCommand {
            params: vec![key("x", "nothing")],
            ..bench_command("Broken", CsvKind::Action, "idle")
        },
        bench_command("Twice", CsvKind::Action, "reset"),
        bench_command("Twice", CsvKind::Action, "reset"),
    ];
    const HEADER: &str = "[[command]]";
    let starts: Vec<usize> = TEXT_CSV_DRAFT_MAP
        .match_indices(HEADER)
        .map(|(at, _)| at)
        .collect();
    if starts.len() != commands.len() {
        panic!(
            "csv_draft_commands: bench-map.toml has {} commands, the fixture {}",
            starts.len(),
            commands.len()
        );
    }
    for (command, start) in commands.iter_mut().zip(starts) {
        command.range = hbs_text::ByteRange {
            start,
            end: start + HEADER.len(),
        };
    }
    commands
}

/// `example.bench@1`: a type of the draft fixtures. `on` and `off` are a state pair whose safe
/// verb is `off`, so `on` holds until `off`. `set` takes an integer and a mode word, `ramp` a
/// voltage, `pulse` a width; `idle` and `reset` take nothing; `boost` is a verb of the group
/// `extra`; the event `edge` has one voltage field. Its twin is left out: the draft fixtures
/// convert and plan, and nothing runs.
pub fn bench_v1() -> DeviceType {
    let base = |verb_name: &str, effect: EffectClass, params| -> Verb {
        verb(name(verb_name), effect, params, Vec::new())
    };
    let paired = |verb: Verb| Verb {
        pair: Some(name("output")),
        ..verb
    };
    let mode = crate::Param {
        default: Some(Value::Word(name("fast"))),
        ..param(
            name("mode"),
            ValueType::Enum(vec![name("fast"), name("slow")]),
            false,
        )
    };
    DeviceType {
        id: type_id("example.bench", 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::Fixed(safe_state(
            name("off"),
            condition(
                "output == off",
                &["output"],
                compare(CompareOp::Eq, word("off")),
            ),
        )),
        limit_kinds: Vec::new(),
        groups: vec![name("extra")],
        protections: Vec::new(),
        verbs: vec![
            paired(base("on", EffectClass::Energize, Vec::new())),
            paired(base("off", EffectClass::DeEnergize, Vec::new())),
            base(
                "set",
                EffectClass::Setpoint,
                vec![param(name("level"), ValueType::Int, true), mode],
            ),
            base(
                "ramp",
                EffectClass::Setpoint,
                vec![param(
                    name("to"),
                    ValueType::Quantity(Dimension::Voltage),
                    true,
                )],
            ),
            base(
                "pulse",
                EffectClass::Stimulate,
                vec![param(
                    name("width"),
                    ValueType::Quantity(Dimension::Duration),
                    true,
                )],
            ),
            base("idle", EffectClass::Stimulate, Vec::new()),
            base("reset", EffectClass::Stimulate, Vec::new()),
            Verb {
                group: Some(name("extra")),
                ..base("boost", EffectClass::Stimulate, Vec::new())
            },
        ],
        readings: vec![
            reading(
                name("output"),
                ReadingClass::Level,
                Origin::SetpointReadback,
                vec![reading_field(
                    name("output"),
                    ValueType::Enum(vec![name("on"), name("off")]),
                )],
            ),
            reading(
                name("edge"),
                ReadingClass::Event,
                Origin::Measured,
                vec![reading_field(
                    name("value"),
                    ValueType::Quantity(Dimension::Voltage),
                )],
            ),
        ],
        streams: Vec::new(),
        units: Vec::new(),
        twin: None,
        resources: crate::session::ResourceDecls::none(),
    }
}

/// `example.cycle@1`: a group of the pack `example` that takes no role: a count and an off time.
pub fn bench_cycle() -> CommandDef {
    CommandDef {
        id: CommandId {
            name: type_name("example.cycle"),
            major: Some(1),
        },
        kind: CommandKind::Group,
        origin: CommandOrigin::Pack(type_name("example")),
        title: None,
        help: None,
        params: vec![
            param(name("count"), ValueType::Int, true),
            param(
                name("off_time"),
                ValueType::Quantity(Dimension::Duration),
                true,
            ),
        ],
        needs_groups: Vec::new(),
        timing: None,
        typical: None,
        poll_period: None,
        effects: Effects::Derived(Vec::new()),
        pair: None,
        outputs: Vec::new(),
    }
}

/// The pack `example` of the draft fixtures, in the project place.
fn example_pack_entry() -> PackEntry {
    PackEntry {
        id: type_name("example"),
        version: "0.1.0".to_owned(),
        places: vec![PackPlace::Project],
        state: PackState::NotEnabled,
        digest: hbs_schema::fixtures::digest('e'),
        license: "MIT".to_owned(),
        selected: true,
        drivers: Vec::new(),
        types: vec![type_id("example.bench", 1)],
    }
}

/// The registry of the draft fixtures: the pack `example`, [`bench_v1`], [`bench_cycle`], the
/// product units, and the map [`csv_draft_commands`].
pub fn registry_csv_draft() -> Registry {
    registry_csv_draft_with(Vec::new())
}

/// [`registry_csv_draft`] with `extra` after the commands of the map: what a pack that maps
/// more gives (the conversion of an unconverted line again).
pub fn registry_csv_draft_with(extra: Vec<CsvCommand>) -> Registry {
    let mut commands = csv_draft_commands();
    commands.extend(extra);
    Registry::assemble_with(Content {
        packs: vec![example_pack_entry()],
        groups: vec![bench_cycle()],
        ..Content::plain(vec![bench_v1()], UnitTable::product())
    })
    .with_csv(CsvCommands::from_entries(
        CsvOrigin {
            pack: type_name("example"),
            version: "0.1.0".to_owned(),
            place: PackPlace::Project,
        },
        commands,
    ))
}
