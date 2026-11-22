//! The registry of contract 26 (`hbs_catalog.md` 23): what it holds, its lookups, the pins,
//! `build` of the hand-made parts, the snapshot, and what a registry from `new` holds.

use std::sync::Arc;

use hbs_catalog::fixtures::{
    digest_std_registry, parts_two_dimensions, parts_unit_conflict, registry_demo, registry_pinned,
    registry_std, registry_two_dimensions, registry_two_majors, registry_unit_conflict,
    std_pack_entry, std_registry, std_relay_v1, std_snapshot, std_supply_v1, supply_v1,
};
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, Generation, PackPlace, Registry,
    RegistryProblem, TypeLookup, member_commands,
};
use hbs_schema::fixtures::{decimal, type_id, type_name};
use hbs_schema::{Dimension, TypeId, TypeName, UnitDecl, UnitTable};

fn ids(text: &[&str]) -> Vec<TypeId> {
    text.iter()
        .map(|text| TypeId::parse(text).unwrap_or_else(|| panic!("`{text}` is not an id")))
        .collect()
}

#[test]
fn the_std_registry_holds_the_std_pack_its_six_types_in_id_order_and_one_problem() {
    let registry = std_registry();
    assert_eq!(registry.packs(), [std_pack_entry()]);
    let types: Vec<TypeId> = registry
        .types()
        .iter()
        .map(|kind| kind.id.clone())
        .collect();
    assert_eq!(
        types,
        ids(&[
            "can@1",
            "console@1",
            "debugger@1",
            "raw@1",
            "relay@1",
            "supply@1"
        ])
    );
    assert_eq!(registry.units(), &UnitTable::product());
    assert!(registry.pins().is_empty());
    assert_eq!(
        registry.problems(),
        [RegistryProblem::PlaceNotRead {
            place: PackPlace::User
        }]
    );
}

/// Every member command of every type, nothing else, in id order: name bytes, then major.
#[test]
fn the_commands_are_the_members_of_every_type_in_id_order() {
    let registry = std_registry();
    let mut expected: Vec<CommandId> = registry
        .types()
        .iter()
        .flat_map(member_commands)
        .map(|command| command.id)
        .collect();
    expected.sort();
    let found: Vec<CommandId> = registry
        .commands()
        .iter()
        .map(|command| command.id.clone())
        .collect();
    assert_eq!(found, expected);
    assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        found.first().map(CommandId::as_text).as_deref(),
        Some("can.bus_off@1")
    );
    assert_eq!(
        found.last().map(CommandId::as_text).as_deref(),
        Some("supply.watchdog_state@1")
    );
}

#[test]
fn members_of_gives_the_commands_of_one_type() {
    let registry = std_registry();
    for kind in registry.types() {
        let members = registry.members_of(&kind.id);
        assert_eq!(
            members.len(),
            kind.verbs.len() + kind.readings.len(),
            "{}",
            kind.id
        );
        for command in members {
            assert!(
                matches!(&command.kind, CommandKind::Member { type_id, .. } if *type_id == kind.id)
            );
        }
    }
    assert!(registry.members_of(&type_id("supply", 9)).is_empty());
}

#[test]
fn a_command_is_found_by_its_qualified_name() {
    let registry = std_registry();
    let CommandLookup::Found(on) = registry.command(&type_name("supply.on")) else {
        panic!("supply.on is not found");
    };
    assert_eq!(on.id.as_text(), "supply.on@1");
    for missing in ["supply.nope", "supply", "on", "Supply.on", "acme.supply.on"] {
        assert_eq!(
            registry.command(&type_name(missing)),
            CommandLookup::Missing,
            "{missing}"
        );
    }
}

/// Two majors of one type: a member's qualified name is ambiguous and names both ids. A pin
/// keeps the pinned major only.
#[test]
fn two_majors_make_a_command_ambiguous_unless_a_pin_chooses() {
    let on = type_name("supply.on");
    let both = |major: u32| CommandId {
        name: on.clone(),
        major: Some(major),
    };
    assert_eq!(
        registry_two_majors().command(&on),
        CommandLookup::Ambiguous(vec![both(1), both(2)])
    );
    let pinned = registry_pinned();
    let CommandLookup::Found(found) = pinned.command(&on) else {
        panic!("the pin does not choose: {:?}", pinned.command(&on));
    };
    assert_eq!(found.id, both(1));
}

/// A pinned bare name answers its pinned major; the same types without the pin are ambiguous
/// (the stage-1 answer of `registry_two_majors`).
#[test]
fn a_pinned_type_name_answers_its_pinned_major() {
    let supply = type_name("supply");
    let pinned = registry_pinned();
    assert_eq!(pinned.pins(), [(supply.clone(), 1)]);
    assert_eq!(pinned.lookup(&supply), TypeLookup::Found(&supply_v1()));
    assert_eq!(
        registry_two_majors().lookup(&supply),
        TypeLookup::Ambiguous(ids(&["supply@1", "supply@2"]))
    );
    assert_eq!(pinned.lookup(&type_name("relay")), TypeLookup::Missing);
}

#[test]
fn a_type_and_its_pack_are_found_by_id() {
    let registry = std_registry();
    let supply = type_id("supply", 1);
    assert_eq!(registry.type_by_id(&supply), Some(&std_supply_v1()));
    assert_eq!(registry.type_by_id(&type_id("supply", 2)), None);
    for kind in registry.types() {
        assert_eq!(
            registry.pack_of_type(&kind.id),
            Some(&std_pack_entry()),
            "{}",
            kind.id
        );
    }
    assert_eq!(registry.pack_of_type(&type_id("acme.load", 1)), None);
    assert_eq!(registry_std().pack_of_type(&supply), None);
}

#[test]
fn units_of_gives_the_units_of_one_dimension_in_table_order() {
    let registry = std_registry();
    let symbols: Vec<&str> = registry
        .units_of(&Dimension::Voltage)
        .iter()
        .map(|unit| unit.symbol.as_str())
        .collect();
    assert_eq!(symbols, ["uV", "mV", "V", "kV"]);
    assert!(
        registry
            .units_of(&Dimension::Pack(type_name("demo.speed")))
            .is_empty()
    );
}

/// `build` of the two hand-made packs of contract 26 is the registry the contract writes
/// (`hbs_catalog.md` 23.11): both packs, both types decoded with the units of both, and the
/// product table with `rpm` and `bpm` appended; and of the two packs that declare one symbol,
/// no type and the problems of 23.10.
#[test]
fn build_of_the_two_hand_made_parts_is_the_registry_of_the_contract() {
    assert_eq!(
        Registry::build(parts_two_dimensions(), UnitTable::product()),
        registry_two_dimensions()
    );
    assert_eq!(
        Registry::build(parts_unit_conflict(), UnitTable::product()),
        registry_unit_conflict()
    );
}

/// The pack unit declarations (`hbs_catalog.md` 23.13, package S2-C3m): each fixture registry
/// carries the declarations its parts give `with_units`, each with its pack, the refused ones
/// too, and none for the std pack; and the product table with that list, given to `with_units`
/// one entry per pack in the order the list first names it (as `pack_unit_table` of
/// `hbs_wire::record` does, which this crate does not know), is the registry's table with the
/// registry's unit problems.
/// Catches: a fixture without its list, one that drops the refused declarations, loses a
/// declaration's pack or sorts the list, and a list that does not give the registry's own
/// table; with the `==` of `build` above, a `build` that does any of these.
#[test]
fn the_pack_units_are_the_declarations_given_to_with_units() {
    let declared = |pack: &str, symbol: &str, dimension: &str| {
        (
            type_name(pack),
            UnitDecl {
                symbol: symbol.to_owned(),
                dimension: dimension.to_owned(),
                factor: decimal(1, 0),
            },
        )
    };
    let cases = [
        (
            "two_dimensions",
            registry_two_dimensions(),
            vec![
                declared("alpha", "rpm", "alpha.speed"),
                declared("beta", "bpm", "beta.rate"),
            ],
        ),
        (
            "unit_conflict",
            registry_unit_conflict(),
            vec![
                declared("alpha", "rpm", "alpha.speed"),
                declared("beta", "rpm", "beta.speed"),
            ],
        ),
        (
            "demo",
            registry_demo(),
            vec![declared("demo", "rpm", "demo.rotation")],
        ),
        ("std", std_registry(), Vec::new()),
    ];
    for (case, registry, expected) in cases {
        assert_eq!(registry.pack_units(), expected.as_slice(), "{case}");
        let mut packs: Vec<(&TypeName, Vec<UnitDecl>)> = Vec::new();
        for (pack, unit) in registry.pack_units() {
            match packs.iter_mut().find(|(seen, _)| *seen == pack) {
                Some((_, units)) => units.push(unit.clone()),
                None => packs.push((pack, vec![unit.clone()])),
            }
        }
        let given: Vec<(&TypeName, &[UnitDecl])> = packs
            .iter()
            .map(|(pack, units)| (*pack, units.as_slice()))
            .collect();
        let (table, problems) = UnitTable::product().with_units(&given);
        assert_eq!(&table, registry.units(), "{case}");
        let from_list: Vec<RegistryProblem> =
            problems.into_iter().map(RegistryProblem::Unit).collect();
        let in_registry: Vec<RegistryProblem> = registry
            .problems()
            .iter()
            .filter(|problem| matches!(problem, RegistryProblem::Unit(_)))
            .cloned()
            .collect();
        assert_eq!(from_list, in_registry, "{case}");
    }
    assert!(
        registry_unit_conflict()
            .problems()
            .iter()
            .any(|problem| matches!(problem, RegistryProblem::Unit(_))),
        "the conflict case has a unit problem to compare"
    );
}

/// A registry from `new` keeps its stage-1 answers (the types in the order given) and holds
/// the member commands of its types, in id order; it has no pack, no pin and no problem.
#[test]
fn a_registry_from_new_holds_the_member_commands_and_nothing_of_packs() {
    let registry = match Registry::new(vec![std_supply_v1(), std_relay_v1()], UnitTable::product())
    {
        Ok(registry) => registry,
        Err(error) => panic!("refused: {error:?}"),
    };
    assert_eq!(registry.types(), [std_supply_v1(), std_relay_v1()]);
    let mut expected: Vec<CommandDef> = member_commands(&std_supply_v1());
    expected.extend(member_commands(&std_relay_v1()));
    expected.sort_by(|left, right| left.id.cmp(&right.id));
    assert_eq!(registry.commands(), expected);
    assert!(registry.packs().is_empty());
    assert!(registry.pins().is_empty());
    assert!(registry.problems().is_empty());
    assert_eq!(
        registry_std().commands().len(),
        member_commands(&supply_v1()).len()
    );
}

/// The snapshot of the std registry: generation 1, the content digest of `registry.txt`, and
/// a clone that shares the registry.
#[test]
fn the_std_snapshot_is_generation_one_with_the_hand_hashed_content() {
    let snapshot = std_snapshot();
    assert_eq!(snapshot.generation, Generation(1));
    assert_eq!(snapshot.content, digest_std_registry());
    assert_eq!(*snapshot.registry, std_registry());
    let copy = snapshot.clone();
    assert!(Arc::ptr_eq(&copy.registry, &snapshot.registry));
    assert!(Generation(1) < Generation(2));
}
