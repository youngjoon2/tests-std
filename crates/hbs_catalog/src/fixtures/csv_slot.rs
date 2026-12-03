//! The CSV maps of the slot fixtures (SLOT-C, ADR 0067, `fixtures/s13/slot/csv/`): the version 4
//! map `slot-map.toml` of std `can@1` and `supply@1`, its ranged tree and the commands its
//! decoding must give, the two maps the decoder refuses, and the std registry with the map, all
//! by hand.

use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_id, type_name};
use hbs_schema::{Tree, UnitTable};

use crate::registry::Content;
use crate::{
    CsvCommand, CsvCommands, CsvKind, CsvOrigin, CsvRole, CsvTarget, PackEntry, PackPlace,
    PackState, Registry,
};

/// `fixtures/s13/slot/csv/slot-map.toml`: the version 4 map of the slot fixtures.
pub const TEXT_CSV_SLOT_MAP: &str = include_str!("../../../../fixtures/s13/slot/csv/slot-map.toml");

/// `fixtures/s13/slot/csv/absent-expected-map.toml`: a version 4 map whose `absent` entry maps
/// `expected` (`absent / expected`).
pub const TEXT_CSV_ABSENT_EXPECTED_MAP: &str =
    include_str!("../../../../fixtures/s13/slot/csv/absent-expected-map.toml");

/// `fixtures/s13/slot/csv/absent-v3-map.toml`: a version 3 map with an `absent` entry
/// (`kind / observe`).
pub const TEXT_CSV_ABSENT_V3_MAP: &str =
    include_str!("../../../../fixtures/s13/slot/csv/absent-v3-map.toml");

/// The items of one `[[command]]` of the slot maps, in the order written.
type Items = Vec<(&'static str, TreeItem)>;

fn items(
    alias: &str,
    kind: &str,
    ty: Option<&str>,
    member: &str,
    role: &str,
    observe: Option<&str>,
    params: Vec<(&'static str, &'static str)>,
) -> Items {
    let text = TreeItem::text;
    let mut items = vec![
        ("names", TreeItem::array(vec![text(alias)])),
        ("kind", text(kind)),
    ];
    if let Some(ty) = ty {
        items.push(("type", text(ty)));
    }
    items.push(("member", text(member)));
    items.push(("role", text(role)));
    if let Some(observe) = observe {
        items.push(("observe", text(observe)));
    }
    items.push((
        "params",
        TreeItem::inline(params.into_iter().map(|(k, v)| (k, text(v))).collect()),
    ));
    items
}

/// The tree of a map text of `version` whose commands are `commands`.
fn tree(fixture: &'static str, source: &'static str, version: i128, commands: Vec<Items>) -> Tree {
    let mut tree = TreeBuilder::new(fixture, source).pair("version", TreeItem::integer(version));
    for command in commands {
        tree = tree.array_header(&["command"]);
        for (key, item) in command {
            tree = tree.pair(key, item);
        }
    }
    tree.finish()
}

/// The `ExpectNotRxCan` entry of the refusing maps, with `params`.
fn not_rx(params: Vec<(&'static str, &'static str)>) -> Items {
    items(
        "ExpectNotRxCan",
        "expect",
        Some("can@1"),
        "frame",
        "param:network",
        Some("absent"),
        params,
    )
}

/// The tree that reading [`TEXT_CSV_SLOT_MAP`] gives, with the byte range of every key and value.
pub fn tree_csv_slot_map() -> Tree {
    let wait = {
        let text = TreeItem::text;
        vec![
            (
                "names",
                TreeItem::array(vec![text("Wait"), text("WaitTime")]),
            ),
            ("kind", text("wait")),
            ("member", text("wait")),
            ("role", text("none")),
            (
                "params",
                TreeItem::inline(vec![("waitTime", text("duration_ms"))]),
            ),
        ]
    };
    let can = |alias, kind, member, observe, params| {
        items(
            alias,
            kind,
            Some("can@1"),
            member,
            "param:network",
            observe,
            params,
        )
    };
    let supply = |alias, kind, member, observe, params| {
        items(
            alias,
            kind,
            Some("supply@1"),
            member,
            "fixed:main",
            observe,
            params,
        )
    };
    tree(
        "tree_csv_slot_map",
        TEXT_CSV_SLOT_MAP,
        4,
        vec![
            wait,
            can(
                "SendCanMsgOnce",
                "action",
                "send",
                None,
                vec![("id", "id"), ("data", "data")],
            ),
            can(
                "ExpectCanRx",
                "expect",
                "frame",
                Some("event"),
                vec![("id", "id"), ("data", "expected")],
            ),
            can(
                "ExpectNotRxCan",
                "expect",
                "frame",
                Some("absent"),
                vec![("id", "id")],
            ),
            supply("PsuOn", "action", "on", None, vec![]),
            supply("PsuOff", "action", "off", None, vec![]),
            supply(
                "ExpectPsuOutput",
                "expect",
                "output",
                Some("level-end"),
                vec![("state", "expected")],
            ),
        ],
    )
}

/// The tree of [`TEXT_CSV_ABSENT_EXPECTED_MAP`].
pub fn tree_csv_absent_expected_map() -> Tree {
    tree(
        "tree_csv_absent_expected_map",
        TEXT_CSV_ABSENT_EXPECTED_MAP,
        4,
        vec![not_rx(vec![("id", "id"), ("data", "expected")])],
    )
}

/// The tree of [`TEXT_CSV_ABSENT_V3_MAP`].
pub fn tree_csv_absent_v3_map() -> Tree {
    tree(
        "tree_csv_absent_v3_map",
        TEXT_CSV_ABSENT_V3_MAP,
        3,
        vec![not_rx(vec![("id", "id")])],
    )
}

fn key(csv: &str, hbt: &str) -> (String, CsvTarget) {
    (csv.to_owned(), CsvTarget::cell(name(hbt)))
}

/// A command of `slot-map.toml` with its type, member, role and keys; the range is set by
/// [`csv_slot_commands`].
fn command(
    alias: &str,
    kind: CsvKind,
    ty: &str,
    member: &str,
    role: CsvRole,
    params: Vec<(String, CsvTarget)>,
) -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec![alias.to_owned()],
        kind,
        device: Some(type_id(ty, 1)),
        member: name(member),
        role,
        omit: Default::default(),
        params,
    }
}

/// The commands decoding [`tree_csv_slot_map`] gives, in file order. The range of each is the
/// range of its `[[command]]` header (rule 6 of the tree ranges, `hbs_schema.md`).
pub fn csv_slot_commands() -> Vec<CsvCommand> {
    let network = || CsvRole::Parameter(name("network"));
    let main = || CsvRole::Fixed(name("main"));
    let mut commands = vec![
        CsvCommand {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            names: vec!["Wait".to_owned(), "WaitTime".to_owned()],
            kind: CsvKind::Wait,
            device: None,
            member: name("wait"),
            role: CsvRole::None,
            omit: Default::default(),
            params: vec![key("waitTime", "duration_ms")],
        },
        command(
            "SendCanMsgOnce",
            CsvKind::Action,
            "can",
            "send",
            network(),
            vec![key("id", "id"), key("data", "data")],
        ),
        command(
            "ExpectCanRx",
            CsvKind::Event,
            "can",
            "frame",
            network(),
            vec![key("id", "id"), key("data", "expected")],
        ),
        command(
            "ExpectNotRxCan",
            CsvKind::Absent,
            "can",
            "frame",
            network(),
            vec![key("id", "id")],
        ),
        command("PsuOn", CsvKind::Action, "supply", "on", main(), vec![]),
        command("PsuOff", CsvKind::Action, "supply", "off", main(), vec![]),
        command(
            "ExpectPsuOutput",
            CsvKind::LevelEnd,
            "supply",
            "output",
            main(),
            vec![key("state", "expected")],
        ),
    ];
    const HEADER: &str = "[[command]]";
    let starts: Vec<usize> = TEXT_CSV_SLOT_MAP
        .match_indices(HEADER)
        .map(|(at, _)| at)
        .collect();
    if starts.len() != commands.len() {
        panic!(
            "csv_slot_commands: slot-map.toml has {} commands, the fixture {}",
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

/// The pack `slots` that has the map and no type (its entries name std types), in the project
/// place.
fn slots_pack_entry() -> PackEntry {
    PackEntry {
        id: type_name("slots"),
        version: "0.1.0".to_owned(),
        places: vec![PackPlace::Project],
        state: PackState::NotEnabled,
        digest: hbs_schema::fixtures::digest('d'),
        license: "MIT".to_owned(),
        selected: true,
        drivers: Vec::new(),
        types: Vec::new(),
    }
}

/// The registry of the slot fixtures: the std pack in the product place with its six types (as
/// [`std_registry`](super::std_registry)), the pack `slots`, the product units, and the map
/// [`csv_slot_commands`] of `slots`.
pub fn registry_csv_slot() -> Registry {
    registry_csv_slot_with(Vec::new())
}

/// [`registry_csv_slot`] with `extra` after the commands of the map.
pub fn registry_csv_slot_with(extra: Vec<CsvCommand>) -> Registry {
    let mut commands = csv_slot_commands();
    commands.extend(extra);
    Registry::assemble_with(Content {
        packs: vec![super::std_pack_entry(), slots_pack_entry()],
        ..Content::plain(super::registry::std_types(), UnitTable::product())
    })
    .with_csv(CsvCommands::from_entries(
        CsvOrigin {
            pack: type_name("slots"),
            version: "0.1.0".to_owned(),
            place: PackPlace::Project,
        },
        commands,
    ))
}
