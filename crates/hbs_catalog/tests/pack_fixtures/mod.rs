//! The hand-made values of contract 26 (`hbs_catalog.md` 23.10) against the document and
//! against each other: the std registry and its digests, the two packs with their own units as
//! parts and as the registries `build` makes of them, and the surface of the contract (listed
//! traits, signatures, spellings, the call depth).

use std::fmt::Debug;
use std::hash::Hash;

use hbs_catalog::fixtures::{
    TEXT_ALPHA_FAN, TEXT_ALPHA_FAN_RPM, TEXT_BETA_PUMP, TEXT_BETA_PUMP_RPM, TEXT_DIGESTS_REGISTRY,
    alpha_fan_v1, beta_pump_v1, digest_example_registry, digest_std_pack, digest_std_registry,
    parts_two_dimensions, parts_unit_conflict, registry_two_dimensions, registry_unit_conflict,
    std_pack_entry, tree_alpha_fan, tree_alpha_fan_rpm, tree_beta_pump, tree_beta_pump_rpm,
};
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, DeviceType, DriverSummary,
    Effects, Generation, GroupCommandError, GroupFilePart, Hit, HitField, MAX_CALL_DEPTH,
    ManifestPart, Output, PackEntry, PackPart, PackPlace, PackState, PartProblem, PinFit,
    PlaceProblem, Registry, RegistryParts, RegistryProblem, RegistrySnapshot, TypeFilePart,
    group_command, member_commands,
};
use hbs_schema::fixtures::{decimal, type_id, type_name};
use hbs_schema::{
    Dimension, Layer, Severity, Tree, TreeKind, TypeId, TypeName, Unit, UnitProblem, UnitTable,
};
use hbs_script::Node;
use hbs_text::TextDocument;

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy + Ord + Hash>() {}

#[test]
fn every_type_of_contract_26_is_a_comparable_value() {
    value::<RegistrySnapshot>();
    value::<PackEntry>();
    value::<DriverSummary>();
    value::<RegistryParts>();
    value::<PackPart>();
    value::<ManifestPart>();
    value::<PinFit>();
    value::<TypeFilePart>();
    value::<GroupFilePart>();
    value::<PartProblem>();
    value::<PlaceProblem>();
    value::<RegistryProblem>();
    value::<CommandId>();
    value::<CommandKind>();
    value::<CommandOrigin>();
    value::<Effects>();
    value::<Output>();
    value::<CommandDef>();
    value::<CommandLookup<'static>>();
    value::<GroupCommandError>();
    value::<Hit<'static>>();
    copied::<Generation>();
    copied::<PackPlace>();
    copied::<HitField>();
    let _: fn(PackState) -> PackState = |state| state;
    let _: fn(&PackState) -> PackState = |state| *state;
}

/// 23.1 and 23.4: the problem of a type without a twin outside the product place names the
/// type, its pack and its file; the problem of a group command file without exactly one
/// `group` line of the command's name names the command, its pack, its file and those lines.
/// A field the surface of 23.1 lists that is renamed or dropped does not compile here.
#[test]
fn the_twin_and_group_line_problems_carry_what_their_rule_names() {
    let twin = RegistryProblem::TwinNoneOutsideProduct {
        id: type_id("acme.probe", 1),
        pack: type_name("acme"),
        file: "types/probe.type.toml".to_owned(),
    };
    let RegistryProblem::TwinNoneOutsideProduct { id, pack, file } = &twin else {
        panic!("{twin:?}");
    };
    assert_eq!(
        (id, pack, file.as_str()),
        (
            &type_id("acme.probe", 1),
            &type_name("acme"),
            "types/probe.type.toml"
        )
    );
    let group = |lines: Vec<u32>| RegistryProblem::GroupNotDefinedOnce {
        id: CommandId {
            name: type_name("acme.power_up"),
            major: Some(1),
        },
        pack: type_name("acme"),
        file: "commands/power.hbt".to_owned(),
        lines,
    };
    let none = group(Vec::new());
    let twice = group(vec![3, 9]);
    assert_ne!(none, twice);
    let RegistryProblem::GroupNotDefinedOnce { lines, .. } = &twice else {
        panic!("{twice:?}");
    };
    assert_eq!(lines, &[3, 9]);
}

#[test]
fn the_functions_of_contract_26_have_their_listed_signatures() {
    let _: fn(RegistryParts, UnitTable) -> Registry = Registry::build;
    let _: for<'r> fn(&'r Registry) -> &'r [PackEntry] = Registry::packs;
    let _: for<'r> fn(&'r Registry) -> &'r [RegistryProblem] = Registry::problems;
    let _: for<'r> fn(&'r Registry) -> &'r [(TypeName, u32)] = Registry::pins;
    let _: for<'r> fn(&'r Registry, &TypeId) -> Option<&'r DeviceType> = Registry::type_by_id;
    let _: for<'r> fn(&'r Registry, &TypeId) -> Option<&'r PackEntry> = Registry::pack_of_type;
    let _: for<'r> fn(&'r Registry) -> &'r [CommandDef] = Registry::commands;
    let _: for<'r> fn(&'r Registry, &TypeName) -> CommandLookup<'r> = Registry::command;
    let _: for<'r> fn(&'r Registry, &TypeId) -> Vec<&'r CommandDef> = Registry::members_of;
    let _: for<'r> fn(&'r Registry, &Dimension) -> Vec<&'r hbs_schema::Unit> = Registry::units_of;
    let _: for<'r> fn(&'r Registry, &str, usize) -> Vec<Hit<'r>> = Registry::search;
    let _: fn(&DeviceType) -> Vec<CommandDef> = member_commands;
    let _: fn(
        CommandId,
        &Node,
        &TextDocument,
        CommandOrigin,
        &Registry,
    ) -> Result<CommandDef, GroupCommandError> = group_command;
    let _: fn(&CommandId) -> String = CommandId::as_text;
}

/// The words of `hbs_catalog.md` 23.3. The places are the words of the record header
/// (`hbs_record.md` 4.3).
#[test]
fn places_and_states_have_their_spellings() {
    let places = [
        (PackPlace::Product, "product"),
        (PackPlace::User, "user"),
        (PackPlace::Project, "project"),
    ];
    for (place, word) in places {
        assert_eq!(place.as_str(), word);
    }
    let states = [
        (PackState::Product, "product"),
        (PackState::ProductUnverified, "product_unverified"),
        (PackState::Enabled, "enabled"),
        (PackState::NotEnabled, "not_enabled"),
        (PackState::Changed, "changed"),
        (PackState::Development, "development"),
    ];
    for (state, word) in states {
        assert_eq!(state.as_str(), word);
    }
    assert!(PackPlace::Product < PackPlace::User && PackPlace::User < PackPlace::Project);
}

#[test]
fn group_calls_nest_eight_deep_at_most() {
    assert_eq!(MAX_CALL_DEPTH, 8);
}

/// The std pack entry: the hand-hashed pack digest, the product place, verified (`Product`,
/// contract change S3-CS), every std type.
#[test]
fn the_std_pack_entry_is_the_document_s() {
    let entry = std_pack_entry();
    assert_eq!(entry.id, type_name("std"));
    assert_eq!(entry.version, "0.3.0");
    assert_eq!(entry.places, [PackPlace::Product]);
    assert_eq!(entry.state, PackState::Product);
    assert_eq!(entry.digest, digest_std_pack());
    assert_eq!(entry.license, "LicenseRef-hbstudio");
    assert!(entry.selected);
    assert!(entry.drivers.is_empty());
    let types: Vec<String> = entry.types.iter().map(ToString::to_string).collect();
    assert_eq!(
        types,
        [
            "can@1",
            "console@1",
            "debugger@1",
            "raw@1",
            "relay@1",
            "supply@1"
        ]
    );
}

/// The digest fixtures are the values of `registry.txt`, on the line of their label. That
/// each value is the digest of its hashed text is `hbs_files`'s test.
#[test]
fn the_digest_fixtures_are_the_lines_of_registry_txt() {
    let mut lines = TEXT_DIGESTS_REGISTRY.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let labelled: Vec<&str> = lines.filter(|line| line.starts_with("sha256:")).collect();
    for (digest, label) in [
        (digest_std_pack(), "pack std 0.3.0"),
        (digest_std_registry(), "registry std"),
        (digest_example_registry(), "registry example"),
    ] {
        let line = format!("{}  {label}", digest.as_str());
        assert!(labelled.contains(&line.as_str()), "{line}");
    }
}

/// The text of a key of a hand-built tree.
fn text_at<'t>(tree: &'t Tree, path: &[&str]) -> &'t str {
    let mut table = &tree.root;
    for (at, key) in path.iter().enumerate() {
        let entry = table
            .get(key)
            .unwrap_or_else(|| panic!("no `{key}` in the tree"));
        match &entry.value.kind {
            TreeKind::Table(inner) if at + 1 < path.len() => table = inner,
            TreeKind::Text(text) if at + 1 == path.len() => return text,
            other => panic!("`{key}` is not what the path needs: {other:?}"),
        }
    }
    panic!("an empty path")
}

/// The small type files: the tree is the text (the builder checks every key and value), the
/// type declares the unit its file declares, and its reading is in that unit.
#[test]
fn the_small_types_declare_and_use_the_unit_of_their_file() {
    for (kind, tree, symbol) in [
        (alpha_fan_v1(), tree_alpha_fan(), "rpm"),
        (beta_pump_v1(), tree_beta_pump(), "bpm"),
    ] {
        assert_eq!(kind.id.to_string(), text_at(&tree, &["type"]));
        let dimension = text_at(&tree, &["unit", symbol, "dimension"]);
        assert_eq!(kind.units.len(), 1);
        assert_eq!(kind.units[0].symbol, symbol);
        assert_eq!(kind.units[0].dimension, dimension);
        let unit = kind.readings[0].fields[0]
            .unit
            .clone()
            .unwrap_or_else(|| panic!("{}: no unit", kind.id));
        assert_eq!(unit.symbol, symbol);
        assert_eq!(unit.dimension, Dimension::Pack(type_name(dimension)));
        assert_eq!(
            kind.verbs[0].params[0].value_type,
            hbs_schema::ValueType::Quantity(Dimension::Pack(type_name(dimension)))
        );
    }
    for tree in [tree_alpha_fan_rpm(), tree_beta_pump_rpm()] {
        assert_eq!(text_at(&tree, &["unit", "rpm", "factor"]), "1");
        assert_eq!(text_at(&tree, &["reading", "speed", "unit"]), "rpm");
    }
    assert!(TEXT_ALPHA_FAN.ends_with("[twin]\n") && TEXT_BETA_PUMP.ends_with("[twin]\n"));
}

/// The parts and the registry `build` must make of them agree: one entry per part, with the
/// part's manifest, place, state and digest, selected, and the types decoded from its file.
#[test]
fn the_two_dimension_parts_and_their_registry_agree() {
    // The table `with_units` gives for the two declarations: the product table with `rpm`
    // and then `bpm` appended, each the base unit of its pack dimension. The fixture stops
    // when a declaration is refused; this is what it holds when none is.
    let pack_unit = |symbol: &str, dimension: &str| Unit {
        symbol: symbol.to_owned(),
        dimension: Dimension::Pack(type_name(dimension)),
        factor: decimal(1, 0),
    };
    let mut units = UnitTable::product().units().to_vec();
    units.push(pack_unit("rpm", "alpha.speed"));
    units.push(pack_unit("bpm", "beta.rate"));
    assert_eq!(registry_two_dimensions().units().units(), units.as_slice());
    let parts = parts_two_dimensions();
    let registry = registry_two_dimensions();
    assert_eq!(registry.types(), [alpha_fan_v1(), beta_pump_v1()]);
    assert!(registry.problems().is_empty());
    assert_eq!(parts.packs.len(), registry.packs().len());
    for (part, entry) in parts.packs.iter().zip(registry.packs()) {
        let manifest = part
            .manifest
            .clone()
            .unwrap_or_else(|| panic!("{}: no manifest", part.folder));
        assert_eq!(entry.id, manifest.id);
        assert_eq!(entry.version, manifest.version);
        assert_eq!(entry.license, manifest.license);
        assert_eq!(entry.places, [part.place]);
        assert_eq!(entry.state, part.state);
        assert_eq!(Some(entry.digest.clone()), part.digest);
        assert!(entry.selected);
        assert_eq!(part.pin, PinFit::NotPinned);
        assert_eq!(part.types.len(), 1);
        assert!(part.problems.is_empty());
    }
    assert_eq!(parts.packs[0].types[0].tree, tree_alpha_fan());
    assert_eq!(parts.packs[1].types[0].tree, tree_beta_pump());
    assert_eq!(registry.packs()[0].types, [type_id("alpha.fan", 1)]);
    assert_eq!(registry.packs()[1].types, [type_id("beta.pump", 1)]);
    let members: Vec<String> = registry
        .commands()
        .iter()
        .map(|command| command.id.as_text())
        .collect();
    assert_eq!(
        members,
        [
            "alpha.fan.set_speed@1",
            "alpha.fan.speed@1",
            "beta.pump.rate@1",
            "beta.pump.set_rate@1",
        ]
    );
}

/// One symbol in two packs: one unit problem that names both, and each type file the one
/// finding `unit-unknown` on the value `"rpm"` of its reading; no type; both packs selected.
#[test]
fn the_unit_conflict_refuses_the_symbol_for_both_packs() {
    let parts = parts_unit_conflict();
    assert_eq!(parts.packs[0].types[0].tree, tree_alpha_fan_rpm());
    assert_eq!(parts.packs[1].types[0].tree, tree_beta_pump_rpm());
    let registry = registry_unit_conflict();
    assert!(registry.types().is_empty());
    assert!(registry.commands().is_empty());
    assert_eq!(registry.units(), &UnitTable::product());
    assert!(
        registry
            .packs()
            .iter()
            .all(|entry| entry.selected && entry.types.is_empty())
    );
    let problems = registry.problems();
    assert_eq!(problems.len(), 3);
    assert_eq!(
        problems[0],
        RegistryProblem::Unit(UnitProblem::SymbolTaken {
            symbol: "rpm".to_owned(),
            packs: vec![type_name("alpha"), type_name("beta")],
        })
    );
    for (problem, (folder, text)) in problems[1..]
        .iter()
        .zip([("alpha", TEXT_ALPHA_FAN_RPM), ("beta", TEXT_BETA_PUMP_RPM)])
    {
        let RegistryProblem::Pack {
            place: PackPlace::Project,
            folder: found,
            problem:
                PartProblem::Findings {
                    file,
                    diagnostics,
                    text: carried,
                },
        } = problem
        else {
            panic!("not a finding of a project pack: {problem:?}");
        };
        assert_eq!(found, folder);
        assert_eq!(file, "types/main.type.toml");
        assert_eq!(carried, text);
        assert_eq!(diagnostics.len(), 1);
        let finding = &diagnostics[0];
        assert_eq!(finding.kind.0, "unit-unknown");
        assert_eq!(
            (finding.severity, finding.layer),
            (Severity::Error, Layer::Syntax)
        );
        let reading = text
            .find("[reading.speed]")
            .unwrap_or_else(|| panic!("{folder}: no reading"));
        assert!(finding.range.start > reading);
        assert_eq!(&text[finding.range.start..finding.range.end], "\"rpm\"");
    }
}
