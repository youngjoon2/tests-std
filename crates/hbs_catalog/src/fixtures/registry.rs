//! Registries for the fixtures of the plan and the engine, built from parts (contract 17), and
//! the hand-made registry values of contract 26 (`hbs_catalog.md` 23.10).
//!
//! The registries are assembled from their parts, not through `Registry::new` or
//! `Registry::build`. Each one is a registry that `new` accepts: no two of its types have one
//! id. The member commands of an assembled registry are made from its types by the
//! registry itself (`member_commands`), as for every registry: they are derived data, not a
//! fixture value. The rules that make them are checked against the tables of
//! `hbs_catalog.md` 23.5.

use std::sync::Arc;

use hbs_schema::fixtures::{
    TreeBuilder, TreeItem, decimal, digest as fake, name, type_id, type_name,
};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, Dimension, EffectClass, Layer, Nanos,
    Origin, Severity, Tree, TreeKind, TreeTable, TypeId, Unit, UnitDecl, UnitProblem, UnitTable,
    ValueType,
};
use hbs_text::ByteRange;

use crate::fixtures::std_pack::{
    product_supply_v1, std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1,
    std_supply_v1,
};
use crate::fixtures::supply::supply_v1;
use crate::registry::Content;
use crate::{
    DeviceType, EffectDecl, Generation, ManifestPart, PackEntry, PackPart, PackPlace, PackState,
    Param, PartProblem, PinFit, Reading, ReadingClass, ReadingField, Registry, RegistryParts,
    RegistryProblem, RegistrySnapshot, SafeDecl, Twin, TypeFilePart, Verb,
};

/// `fixtures/s2/digests/registry.txt`: the hand-hashed pack digests, registry content digests
/// and run input digest of contract 26, each with the text that was hashed.
pub const TEXT_DIGESTS_REGISTRY: &str =
    include_str!("../../../../fixtures/s2/digests/registry.txt");

/// The std pack of stage 1: `supply@1` and the product unit table.
pub fn registry_std() -> Registry {
    Registry::assemble(vec![supply_v1()], UnitTable::product())
}

/// A hand-made `supply@2` and `supply@1`, in this order, so that the bare name `supply` is
/// ambiguous. `supply@2` is `supply@1` with the major 2 and nothing else changed. The higher
/// major comes first, so that an answer in list order and an answer by major differ.
pub fn registry_two_majors() -> Registry {
    let supply_v2 = DeviceType {
        id: type_id("supply", 2),
        ..supply_v1()
    };
    Registry::assemble(vec![supply_v2, supply_v1()], UnitTable::product())
}

/// One type `supply@1` that has, after the verbs of the std type, the verb `erase` of the
/// effect class `destructive`, without parameters and without a twin entry. For the
/// process-free case `effect_refused`: the guard refuses a call of `erase`.
pub fn registry_with_destructive() -> Registry {
    let mut supply = supply_v1();
    supply.verbs.push(Verb {
        name: name("erase"),
        group: None,
        effect: EffectDecl::Always(EffectClass::Destructive),
        params: Vec::new(),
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
    });
    Registry::assemble(vec![supply], UnitTable::product())
}

/// The types of [`registry_two_majors`] with the project pin `supply = 1`: the bare name
/// `supply` answers `supply@1` only, and the member commands of `supply@2` answer to no
/// qualified name lookup.
pub fn registry_pinned() -> Registry {
    let supply_v2 = DeviceType {
        id: type_id("supply", 2),
        ..supply_v1()
    };
    Registry::assemble_with(Content {
        pins: vec![(type_name("supply"), 1)],
        ..Content::plain(vec![supply_v2, supply_v1()], UnitTable::product())
    })
}

/// The pack digest of the std pack: the line `file <path> <digest>` of each of the seven
/// listed files with the digests of `std.txt`, sorted (`registry.txt`, `pack std 0.3.0`).
pub fn digest_std_pack() -> Digest {
    known(
        "digest_std_pack",
        "sha256:6f939e5a06bfba8cd2b2597e22902e12956425634f41dd7569624faa3c83624a",
    )
}

/// The registry content digest of [`std_registry`]: the one line `pack std 0.3.0 <pack
/// digest>` (`registry.txt`, `registry std`).
pub fn digest_std_registry() -> Digest {
    known(
        "digest_std_registry",
        "sha256:3ae433b51efabb30cb6c602f2eeead83ba81ba83721e5ab1fba316b59e0d5779",
    )
}

/// The registry content digest of the example project of design 14: the std pack and the
/// project pack `acme.relay8`, both selected, and the five `[type]` pins of its
/// `hbstudio.toml` (`registry.txt`, `registry example`).
pub fn digest_example_registry() -> Digest {
    known(
        "digest_example_registry",
        "sha256:e4e0192f7e8175625f42a9ecdaac7780a71bc9af95810ec669d98513918961d3",
    )
}

/// The std pack as the registry lists it when it is found in the product place with the bytes
/// of the expected product pack table of `hbs_files` (`Product`, S3-C plan OD-36 (a),
/// `hbs_files.md` 33).
pub fn std_pack_entry() -> PackEntry {
    PackEntry {
        id: type_name("std"),
        version: "0.3.0".to_owned(),
        places: vec![PackPlace::Product],
        state: PackState::Product,
        digest: digest_std_pack(),
        license: "LicenseRef-hbstudio".to_owned(),
        selected: true,
        drivers: Vec::new(),
        types: std_types().iter().map(|kind| kind.id.clone()).collect(),
    }
}

/// The registry `build` makes from the std pack in the product place, without a project file
/// and without a user place given to the loader:
/// the pack `std` (`Product`), its six types in type id order, the product units (the std files
/// declare none), no pin, and the one problem that says the user place was not read.
pub fn std_registry() -> Registry {
    Registry::assemble_with(Content {
        packs: vec![std_pack_entry()],
        problems: vec![RegistryProblem::PlaceNotRead {
            place: PackPlace::User,
        }],
        ..Content::plain(std_types(), UnitTable::product())
    })
}

/// [`std_registry`] with the supply type of the std pack this build ships
/// ([`product_supply_v1`]), whose groups `protection` and `watchdog` declare what they protect
/// (judgment D-26) and whose twin holds its load at its current limit (FX-STD7). The frozen
/// supply declares nothing, so in [`std_registry`] those are ordinary groups and arming writes
/// none of them. The pack entry and the five other types stay [`std_registry`]'s: the supply is
/// the one std type with a protecting group. It is the registry the tests of arming with the
/// std supply use.
pub fn std_registry_declared() -> Registry {
    std_registry_with_supply(product_supply_v1())
}

/// [`std_registry`] with `supply` in place of its type `supply@1`, in the std pack (`Product`):
/// what a test of arming gives a supply type of its own declarations (judgment D-26: another
/// group name, another declaration, none). `supply` keeps the id `supply@1`, so that the pack
/// owns it; another id is a type no pack owns.
pub fn std_registry_with_supply(supply: DeviceType) -> Registry {
    let id = std_supply_v1().id;
    let types = std_types()
        .into_iter()
        .map(|kind| if kind.id == id { supply.clone() } else { kind })
        .collect();
    Registry::assemble_with(Content {
        packs: vec![std_pack_entry()],
        problems: vec![RegistryProblem::PlaceNotRead {
            place: PackPlace::User,
        }],
        ..Content::plain(types, UnitTable::product())
    })
}

/// [`std_registry`] as the first snapshot of a supplier: generation 1 and the content digest
/// [`digest_std_registry`].
pub fn std_snapshot() -> RegistrySnapshot {
    RegistrySnapshot {
        generation: Generation(1),
        content: digest_std_registry(),
        registry: Arc::new(std_registry()),
    }
}

/// The six std types in type id order: `can`, `console`, `debugger`, `raw`, `relay`, `supply`.
pub(super) fn std_types() -> Vec<DeviceType> {
    vec![
        std_can_v1(),
        std_console_v1(),
        std_debugger_v1(),
        std_raw_v1(),
        std_relay_v1(),
        std_supply_v1(),
    ]
}

/// The type file of the hand-made pack `alpha`: a pack dimension `alpha.speed` with its base
/// unit `rpm`, a verb whose parameter has that dimension and a level in that unit. Not a file
/// of the repository.
pub const TEXT_ALPHA_FAN: &str = "type = \"alpha.fan@1\"
per_channel = false
safe = \"none\"

[unit.rpm]
dimension = \"alpha.speed\"
factor = \"1\"

[verb.set_speed]
effect = \"setpoint\"

[verb.set_speed.param.speed]
type = \"alpha.speed\"

[reading.speed]
class = \"level\"
unit = \"rpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// The type file of the hand-made pack `beta`: [`TEXT_ALPHA_FAN`] with the pack dimension
/// `beta.rate`, its base unit `bpm`, the verb `set_rate` and the level `rate`.
pub const TEXT_BETA_PUMP: &str = "type = \"beta.pump@1\"
per_channel = false
safe = \"none\"

[unit.bpm]
dimension = \"beta.rate\"
factor = \"1\"

[verb.set_rate]
effect = \"setpoint\"

[verb.set_rate.param.rate]
type = \"beta.rate\"

[reading.rate]
class = \"level\"
unit = \"bpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// The type file of `alpha` in the unit conflict: the symbol `rpm` of the dimension
/// `alpha.speed`, and one level in it.
pub const TEXT_ALPHA_FAN_RPM: &str = "type = \"alpha.fan@1\"
per_channel = false
safe = \"none\"

[unit.rpm]
dimension = \"alpha.speed\"
factor = \"1\"

[reading.speed]
class = \"level\"
unit = \"rpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// The type file of `beta` in the unit conflict: the same symbol `rpm`, of its own dimension
/// `beta.speed`, and one level in it.
pub const TEXT_BETA_PUMP_RPM: &str = "type = \"beta.pump@1\"
per_channel = false
safe = \"none\"

[unit.rpm]
dimension = \"beta.speed\"
factor = \"1\"

[reading.speed]
class = \"level\"
unit = \"rpm\"
origin = \"measured\"
poll_period = \"100 ms\"

[twin]
";

/// The tree of [`TEXT_ALPHA_FAN`].
pub fn tree_alpha_fan() -> Tree {
    unit_type_tree(
        "tree_alpha_fan",
        TEXT_ALPHA_FAN,
        &Shape {
            type_id: "alpha.fan@1",
            symbol: "rpm",
            dimension: "alpha.speed",
            verb: Some(("set_speed", "speed")),
            reading: "speed",
        },
    )
}

/// The tree of [`TEXT_BETA_PUMP`].
pub fn tree_beta_pump() -> Tree {
    unit_type_tree(
        "tree_beta_pump",
        TEXT_BETA_PUMP,
        &Shape {
            type_id: "beta.pump@1",
            symbol: "bpm",
            dimension: "beta.rate",
            verb: Some(("set_rate", "rate")),
            reading: "rate",
        },
    )
}

/// The tree of [`TEXT_ALPHA_FAN_RPM`].
pub fn tree_alpha_fan_rpm() -> Tree {
    unit_type_tree(
        "tree_alpha_fan_rpm",
        TEXT_ALPHA_FAN_RPM,
        &Shape {
            type_id: "alpha.fan@1",
            symbol: "rpm",
            dimension: "alpha.speed",
            verb: None,
            reading: "speed",
        },
    )
}

/// The tree of [`TEXT_BETA_PUMP_RPM`].
pub fn tree_beta_pump_rpm() -> Tree {
    unit_type_tree(
        "tree_beta_pump_rpm",
        TEXT_BETA_PUMP_RPM,
        &Shape {
            type_id: "beta.pump@1",
            symbol: "rpm",
            dimension: "beta.speed",
            verb: None,
            reading: "speed",
        },
    )
}

/// The type `alpha.fan@1` that [`TEXT_ALPHA_FAN`] decodes to with a table that holds `rpm`.
pub fn alpha_fan_v1() -> DeviceType {
    unit_type(
        "alpha",
        "fan",
        ("rpm", "speed"),
        Some(("set_speed", "speed")),
        "speed",
    )
}

/// The type `beta.pump@1` that [`TEXT_BETA_PUMP`] decodes to with a table that holds `bpm`.
pub fn beta_pump_v1() -> DeviceType {
    unit_type(
        "beta",
        "pump",
        ("bpm", "rate"),
        Some(("set_rate", "rate")),
        "rate",
    )
}

/// Two selected packs in the project place, `alpha` and `beta`, each with one type file that
/// declares a pack dimension and its base unit (plan contract 26: hand-made parts, no file).
/// No project file, no place left unread.
pub fn parts_two_dimensions() -> RegistryParts {
    RegistryParts {
        packs: vec![
            unit_pack_part("alpha", 'a', 'c', tree_alpha_fan(), TEXT_ALPHA_FAN),
            unit_pack_part("beta", 'b', 'd', tree_beta_pump(), TEXT_BETA_PUMP),
        ],
        vendor: Vec::new(),
        type_pins: Vec::new(),
        unmatched_pins: Vec::new(),
        not_read: Vec::new(),
        problems: Vec::new(),
    }
}

/// What `build` makes of [`parts_two_dimensions`] with the product units: both packs, both
/// types, the product table with `rpm` (`alpha.speed`) and then `bpm` (`beta.rate`) appended,
/// and the two declarations with their packs as the pack unit declarations (`hbs_catalog.md`
/// 23.13). No problem.
///
/// The table is the one `UnitTable::with_units` gives for the two declarations (`hbs_schema.md`
/// 4.6, the first row of its table): the only constructor of a table with pack units. A
/// problem of the declarations is a `panic!` that names it.
pub fn registry_two_dimensions() -> Registry {
    let alpha = type_name("alpha");
    let beta = type_name("beta");
    let (units, problems) = UnitTable::product().with_units(&[
        (&alpha, &[declaration("rpm", "alpha.speed")][..]),
        (&beta, &[declaration("bpm", "beta.rate")][..]),
    ]);
    if !problems.is_empty() {
        panic!("registry_two_dimensions: `with_units` refused a declaration: {problems:?}");
    }
    Registry::assemble_with(Content {
        pack_units: vec![
            (alpha, declaration("rpm", "alpha.speed")),
            (beta, declaration("bpm", "beta.rate")),
        ],
        packs: vec![
            unit_pack_entry("alpha", 'a', vec![type_id("alpha.fan", 1)]),
            unit_pack_entry("beta", 'b', vec![type_id("beta.pump", 1)]),
        ],
        ..Content::plain(vec![alpha_fan_v1(), beta_pump_v1()], units)
    })
}

/// The packs `alpha` and `beta` declare the one symbol `rpm`, each for its own dimension
/// (plan contract 26: hand-made parts, no file).
pub fn parts_unit_conflict() -> RegistryParts {
    RegistryParts {
        packs: vec![
            unit_pack_part("alpha", 'a', 'c', tree_alpha_fan_rpm(), TEXT_ALPHA_FAN_RPM),
            unit_pack_part("beta", 'b', 'd', tree_beta_pump_rpm(), TEXT_BETA_PUMP_RPM),
        ],
        vendor: Vec::new(),
        type_pins: Vec::new(),
        unmatched_pins: Vec::new(),
        not_read: Vec::new(),
        problems: Vec::new(),
    }
}

/// What `build` makes of [`parts_unit_conflict`]: neither declaration of `rpm` is in the table
/// (one problem names both packs), so neither type decodes: each type file has the one finding
/// `unit-unknown` on the value of its reading's `unit`. Both packs stay selected and
/// contribute no type. The table is the product table. The pack unit declarations are the two
/// refused ones, with their packs (`hbs_catalog.md` 23.13: a declaration `with_units` did not
/// take is in the list too).
pub fn registry_unit_conflict() -> Registry {
    let finding = |folder: &str, tree: &Tree, text: &str| RegistryProblem::Pack {
        place: PackPlace::Project,
        folder: folder.to_owned(),
        problem: PartProblem::Findings {
            file: TYPE_FILE.to_owned(),
            diagnostics: vec![Diagnostic {
                translation: None,
                severity: Severity::Error,
                layer: Layer::Syntax,
                kind: DiagnosticKind("unit-unknown"),
                range: value_range(tree, &["reading", "speed", "unit"]),
                message: String::new(),
                data: DiagnosticData::None,
            }],
            text: text.to_owned(),
        },
    };
    Registry::assemble_with(Content {
        pack_units: vec![
            (type_name("alpha"), declaration("rpm", "alpha.speed")),
            (type_name("beta"), declaration("rpm", "beta.speed")),
        ],
        packs: vec![
            unit_pack_entry("alpha", 'a', Vec::new()),
            unit_pack_entry("beta", 'b', Vec::new()),
        ],
        problems: vec![
            RegistryProblem::Unit(UnitProblem::SymbolTaken {
                symbol: "rpm".to_owned(),
                packs: vec![type_name("alpha"), type_name("beta")],
            }),
            finding("alpha", &tree_alpha_fan_rpm(), TEXT_ALPHA_FAN_RPM),
            finding("beta", &tree_beta_pump_rpm(), TEXT_BETA_PUMP_RPM),
        ],
        ..Content::plain(Vec::new(), UnitTable::product())
    })
}

/// The path of the one type file of each hand-made pack, as its manifest would list it.
const TYPE_FILE: &str = "types/main.type.toml";

/// What differs between the four small type files.
struct Shape<'a> {
    type_id: &'a str,
    symbol: &'a str,
    dimension: &'a str,
    /// The verb and its one parameter, when the file has one.
    verb: Option<(&'a str, &'a str)>,
    reading: &'a str,
}

fn unit_type_tree(fixture: &str, text: &str, shape: &Shape<'_>) -> Tree {
    let text_item = TreeItem::text;
    let mut builder = TreeBuilder::new(fixture, text)
        .pair("type", text_item(shape.type_id))
        .pair("per_channel", TreeItem::boolean(false))
        .pair("safe", text_item("none"))
        .header(&["unit", shape.symbol])
        .pair("dimension", text_item(shape.dimension))
        .pair("factor", text_item("1"));
    if let Some((verb, param)) = shape.verb {
        builder = builder
            .header(&["verb", verb])
            .pair("effect", text_item("setpoint"))
            .header(&["verb", verb, "param", param])
            .pair("type", text_item(shape.dimension));
    }
    builder
        .header(&["reading", shape.reading])
        .pair("class", text_item("level"))
        .pair("unit", text_item(shape.symbol))
        .pair("origin", text_item("measured"))
        .pair("poll_period", text_item("100 ms"))
        .header(&["twin"])
        .finish()
}

/// `<pack>.<kind>@1` with the declared unit `symbol` of the dimension `<pack>.<word>`, factor
/// one; the verb with one required parameter of that dimension, when given; one level in
/// that unit, measured, every 100 ms; no safe state and an empty twin.
fn unit_type(
    pack: &str,
    kind: &str,
    (symbol, word): (&str, &str),
    verb: Option<(&str, &str)>,
    reading: &str,
) -> DeviceType {
    let dimension_name = format!("{pack}.{word}");
    let dimension = Dimension::Pack(type_name(&dimension_name));
    let unit = Unit {
        symbol: symbol.to_owned(),
        dimension: dimension.clone(),
        factor: decimal(1, 0),
    };
    DeviceType {
        id: type_id(&format!("{pack}.{kind}"), 1),
        title: None,
        help: None,
        per_channel: false,
        safe: SafeDecl::None,
        limit_kinds: Vec::new(),
        groups: Vec::new(),
        protections: Vec::new(),
        verbs: verb
            .map(|(verb, param)| Verb {
                name: name(verb),
                group: None,
                effect: EffectDecl::Always(EffectClass::Setpoint),
                params: vec![Param {
                    name: name(param),
                    value_type: ValueType::Quantity(dimension.clone()),
                    limit: None,
                    required: true,
                    default: None,
                    primary: false,
                    range: None,
                    filter: None,
                    help: None,
                }],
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
            })
            .into_iter()
            .collect(),
        readings: vec![Reading {
            name: name(reading),
            group: None,
            class: ReadingClass::Level,
            origin: Origin::Measured,
            fields: vec![ReadingField {
                name: name(reading),
                value_type: ValueType::Quantity(dimension),
                unit: Some(unit),
                limit: None,
                not_known: Vec::new(),
            }],
            default_field: None,
            params: Vec::new(),
            poll_period: Some(Nanos(100_000_000)),
            derived: None,
            title: None,
            help: None,
        }],
        streams: Vec::new(),
        units: vec![declaration(symbol, &dimension_name)],
        twin: Some(Twin {
            state: Vec::new(),
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: Vec::new(),
            readings: Vec::new(),
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

fn declaration(symbol: &str, dimension: &str) -> UnitDecl {
    UnitDecl {
        symbol: symbol.to_owned(),
        dimension: dimension.to_owned(),
        factor: decimal(1, 0),
    }
}

/// A pack `<id>` 1.0.0 in the project place, not enabled, with the digest `<pack digit>` 64
/// times and one type file, `text` with its tree, with the digest `<file digit>` 64 times.
fn unit_pack_part(
    id: &str,
    pack_digit: char,
    file_digit: char,
    tree: Tree,
    text: &str,
) -> PackPart {
    PackPart {
        place: PackPlace::Project,
        folder: id.to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name(id),
            version: "1.0.0".to_owned(),
            license: "LicenseRef-example".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        }),
        state: PackState::NotEnabled,
        digest: Some(fake(pack_digit)),
        pin: PinFit::NotPinned,
        types: vec![TypeFilePart {
            file: TYPE_FILE.to_owned(),
            digest: fake(file_digit),
            tree,
            text: text.to_owned(),
        }],
        groups: Vec::new(),
        problems: Vec::new(),
    }
}

fn unit_pack_entry(id: &str, pack_digit: char, types: Vec<TypeId>) -> PackEntry {
    PackEntry {
        id: type_name(id),
        version: "1.0.0".to_owned(),
        places: vec![PackPlace::Project],
        state: PackState::NotEnabled,
        digest: fake(pack_digit),
        license: "LicenseRef-example".to_owned(),
        selected: true,
        drivers: Vec::new(),
        types,
    }
}

/// The range of the value at `path` in a hand-built tree: tables by key, then the value.
fn value_range(tree: &Tree, path: &[&str]) -> ByteRange {
    let mut table: &TreeTable = &tree.root;
    for (at, key) in path.iter().enumerate() {
        let Some(entry) = table.get(key) else {
            panic!("value_range: no `{key}` in the tree");
        };
        if at + 1 == path.len() {
            return entry.value.range;
        }
        match &entry.value.kind {
            TreeKind::Table(inner) => table = inner,
            _ => panic!("value_range: `{key}` is not a table"),
        }
    }
    panic!("value_range: an empty path")
}

fn known(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("{fixture}: `{text}` is not a digest"),
    }
}

/// The pin branch of the lookups (`hbs_catalog.md` 23.2) on a registry whose pinned major no
/// type has. The test sits here because only this
/// folder of the crate may name fixtures (`tools/README.md`, fixture paths).
#[cfg(test)]
mod tests {
    use hbs_schema::UnitTable;
    use hbs_schema::fixtures::{type_id, type_name};

    use crate::fixtures::supply_v1;
    use crate::registry::Content;
    use crate::{CommandLookup, DeviceType, Registry, TypeLookup};

    fn supply(major: u32) -> DeviceType {
        DeviceType {
            id: type_id("supply", major),
            ..supply_v1()
        }
    }

    fn pinned(types: Vec<DeviceType>, major: u32) -> Registry {
        Registry::assemble_with(Content {
            pins: vec![(type_name("supply"), major)],
            ..Content::plain(types, UnitTable::product())
        })
    }

    /// A name pinned to a major no type has is `Missing`, though other majors hold the name:
    /// not the one other major (`Found`), not the unpinned answer (`Ambiguous`). The member
    /// commands of the name answer the same way.
    #[test]
    fn a_name_pinned_to_a_major_no_type_has_is_missing() {
        for (types, major) in [(vec![supply(2)], 1), (vec![supply(2), supply(1)], 3)] {
            let registry = pinned(types, major);
            assert_eq!(
                registry.lookup(&type_name("supply")),
                TypeLookup::Missing,
                "pin {major}"
            );
            assert_eq!(
                registry.command(&type_name("supply.on")),
                CommandLookup::Missing,
                "pin {major}"
            );
        }
    }
}
