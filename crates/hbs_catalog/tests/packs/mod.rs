//! The registry of contract 26 (`hbs_catalog.md` 23): what it holds, its lookups, the pins,
//! `build` of the hand-made parts, the snapshot, and what a registry from `new` holds.

use std::sync::Arc;

use hbs_catalog::fixtures::{
    digest_std_registry, parts_two_dimensions, parts_unit_conflict, registry_pinned, registry_std,
    registry_two_dimensions, registry_two_majors, registry_unit_conflict, std_pack_entry,
    std_registry, std_relay_v1, std_snapshot, std_supply_v1, supply_v1,
};
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, Generation, PackPlace, Registry,
    RegistryProblem, TypeLookup, member_commands,
};
use hbs_schema::fixtures::{type_id, type_name};
use hbs_schema::{Dimension, TypeId, UnitTable};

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
        Some("supply.voltage@1")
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
