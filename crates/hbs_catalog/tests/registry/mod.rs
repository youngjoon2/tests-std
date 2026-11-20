//! `Registry::new`, the registry's accessors and its lookup by bare name, and the three
//! fixture registries against the description document.

use hbs_catalog::fixtures::{
    registry_std, registry_two_majors, registry_with_destructive, supply_v1,
};
use hbs_catalog::{DeviceType, Registry, RegistryError, TypeLookup};
use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{EffectClass, TypeName, UnitTable};

use crate::support::{fixed_effect, twin_of};

fn type_name(text: &str) -> TypeName {
    TypeName::new(text).unwrap_or_else(|| panic!("`{text}` is not a type name"))
}

#[test]
fn the_std_registry_holds_the_supply_type_and_the_product_units() {
    let registry = registry_std();
    assert_eq!(registry.types(), [supply_v1()]);
    assert_eq!(registry.units(), &UnitTable::product());
}

#[test]
fn a_bare_name_held_by_one_type_is_found() {
    let registry = registry_std();
    assert_eq!(
        registry.lookup(&type_name("supply")),
        TypeLookup::Found(&supply_v1())
    );
}

/// A name no type has is missing. Names are compared as written: another letter case, a
/// prefix, or a pack namespace is another name.
#[test]
fn a_name_no_type_holds_is_missing() {
    let registry = registry_std();
    for missing in ["relay", "Supply", "supp", "supplyx", "acme.supply"] {
        assert_eq!(
            registry.lookup(&type_name(missing)),
            TypeLookup::Missing,
            "{missing}"
        );
    }
}

/// Two majors of one bare name: the answer names both ids, majors ascending, and gives no
/// type. The fixture lists `supply@2` first, so an answer in list order would fail here, and
/// so would the first match.
#[test]
fn a_bare_name_held_by_two_majors_is_ambiguous_and_names_both() {
    let registry = registry_two_majors();
    assert_eq!(
        registry.lookup(&type_name("supply")),
        TypeLookup::Ambiguous(vec![type_id("supply", 1), type_id("supply", 2)])
    );
    assert_eq!(registry.lookup(&type_name("relay")), TypeLookup::Missing);
}

#[test]
fn the_two_majors_differ_in_the_major_alone_and_the_higher_comes_first() {
    let types = registry_two_majors().types().to_vec();
    assert_eq!(types.len(), 2);
    assert_eq!(types[0].id, type_id("supply", 2));
    assert_eq!(types[1], supply_v1());
    assert_eq!(
        types[0],
        DeviceType {
            id: type_id("supply", 2),
            ..supply_v1()
        }
    );
    assert_eq!(registry_two_majors().units(), &UnitTable::product());
}

/// The type of the process-free case `effect_refused`: the std type with one more verb,
/// `erase`, of the effect class `destructive`, after the three verbs of the file. Nothing
/// else differs; the twin has no entry for it.
#[test]
fn the_destructive_registry_adds_the_verb_erase_to_the_std_type() {
    let registry = registry_with_destructive();
    let types = registry.types();
    assert_eq!(types.len(), 1);
    let supply = &types[0];
    let erase = supply
        .verb(&name("erase"))
        .unwrap_or_else(|| panic!("no verb erase"));
    assert_eq!(fixed_effect(erase), EffectClass::Destructive);
    assert!(erase.params.is_empty());
    assert!(erase.requires_fresh.is_empty());
    let mut without = supply.clone();
    let last = without.verbs.pop();
    assert_eq!(last.as_ref(), Some(erase));
    assert_eq!(without, supply_v1());
    // The name space of verbs and readings stays one (no reading is called `erase`), and the
    // twin cannot answer the verb: a call that reached it would not be carried out.
    assert!(supply.reading(&name("erase")).is_none());
    assert!(
        twin_of(supply)
            .verbs
            .iter()
            .all(|twin_verb| twin_verb.verb != name("erase"))
    );
    assert_eq!(
        registry.lookup(&type_name("supply")),
        TypeLookup::Found(supply)
    );
}

/// Each fixture registry is one that `Registry::new` accepts: no two types share an id.
#[test]
fn no_fixture_registry_holds_one_id_twice() {
    for registry in [
        registry_std(),
        registry_two_majors(),
        registry_with_destructive(),
    ] {
        let types = registry.types();
        for (index, kind) in types.iter().enumerate() {
            for other in &types[index + 1..] {
                assert_ne!(kind.id, other.id);
            }
        }
    }
}

/// `supply_v1()` with another id.
fn supply_as(type_name: &str, major: u32) -> DeviceType {
    DeviceType {
        id: type_id(type_name, major),
        ..supply_v1()
    }
}

/// The fixture registries are what `new` gives for their parts.
#[test]
fn new_gives_the_registries_of_the_fixtures() {
    assert_eq!(
        Registry::new(vec![supply_v1()], UnitTable::product()),
        Ok(registry_std())
    );
    assert_eq!(
        Registry::new(registry_two_majors().types().to_vec(), UnitTable::product()),
        Ok(registry_two_majors())
    );
    assert_eq!(
        Registry::new(
            registry_with_destructive().types().to_vec(),
            UnitTable::product()
        ),
        Ok(registry_with_destructive())
    );
}

/// Two types with one id are refused, not merged and not one of them chosen.
#[test]
fn new_refuses_two_types_with_one_id() {
    assert_eq!(
        Registry::new(vec![supply_v1(), supply_v1()], UnitTable::product()),
        Err(RegistryError::DuplicateType(type_id("supply", 1)))
    );
    // Two types that differ but carry one id are refused as well.
    let destructive = registry_with_destructive().types()[0].clone();
    assert_ne!(destructive, supply_v1());
    assert_eq!(
        Registry::new(vec![destructive, supply_v1()], UnitTable::product()),
        Err(RegistryError::DuplicateType(type_id("supply", 1)))
    );
}

/// Looked at from the front, the first type whose id an earlier type has names the error:
/// `b@1` here, though `a@1` is the smaller id and also given twice.
#[test]
fn the_refused_id_is_that_of_the_first_type_an_earlier_one_shares() {
    let types = vec![
        supply_as("b", 1),
        supply_as("a", 1),
        supply_as("b", 1),
        supply_as("a", 1),
    ];
    assert_eq!(
        Registry::new(types, UnitTable::product()),
        Err(RegistryError::DuplicateType(type_id("b", 1)))
    );
}

/// Other majors of one name, and one major of other names, are other ids.
#[test]
fn new_keeps_the_types_in_the_order_given_and_the_unit_table() {
    let types = vec![
        supply_as("supply", 3),
        supply_as("relay", 1),
        supply_as("supply", 1),
    ];
    let registry = Registry::new(types.clone(), UnitTable::product())
        .unwrap_or_else(|refused| panic!("refused: {refused:?}"));
    assert_eq!(registry.types(), types);
    assert_eq!(registry.units(), &UnitTable::product());
    assert_eq!(
        registry.lookup(&type_name("relay")),
        TypeLookup::Found(&types[1])
    );
}

#[test]
fn an_empty_list_is_a_registry_that_finds_nothing() {
    let registry = Registry::new(Vec::new(), UnitTable::product())
        .unwrap_or_else(|refused| panic!("refused: {refused:?}"));
    assert!(registry.types().is_empty());
    assert_eq!(registry.lookup(&type_name("supply")), TypeLookup::Missing);
}

/// A registry made by `new` with two majors of one name answers the bare name with both
/// ids, majors ascending, whatever order they were given in (OD-25, FB-8).
#[test]
fn two_majors_given_to_new_make_the_bare_name_ambiguous() {
    for types in [
        vec![supply_as("supply", 2), supply_v1()],
        vec![supply_v1(), supply_as("supply", 2)],
    ] {
        let registry = Registry::new(types, UnitTable::product())
            .unwrap_or_else(|refused| panic!("refused: {refused:?}"));
        assert_eq!(
            registry.lookup(&type_name("supply")),
            TypeLookup::Ambiguous(vec![type_id("supply", 1), type_id("supply", 2)])
        );
    }
}

/// `new` does not check a type again: a hand-made type that breaks the invariants of a
/// decoded type (its safe verb is not one of its verbs) is held as given.
#[test]
fn new_does_not_check_the_types_again() {
    let mut odd = supply_v1();
    odd.verbs.clear();
    let registry = Registry::new(vec![odd.clone()], UnitTable::product())
        .unwrap_or_else(|refused| panic!("refused: {refused:?}"));
    assert_eq!(registry.types(), [odd]);
}
