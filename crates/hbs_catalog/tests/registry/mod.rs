//! The registry's accessors and its lookup by bare name (delivered working), and the three
//! fixture registries against the description document.

use hbs_catalog::fixtures::{
    registry_std, registry_two_majors, registry_with_destructive, supply_v1,
};
use hbs_catalog::{DeviceType, TypeLookup};
use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{EffectClass, TypeName, UnitTable};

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
    assert_eq!(erase.effect, EffectClass::Destructive);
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
        supply
            .twin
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
