//! The traits the contract lists for each type, and the plain-data reading of the model. This
//! module fails to compile when a listed trait is taken away.

use std::fmt::Debug;

use hbs_catalog::fixtures::{registry_std, supply_v1};
use hbs_catalog::{
    CatalogKind, DeviceType, Param, Reading, ReadingClass, ReadingField, Registry, RegistryError,
    SafeState, Twin, TwinExpr, TwinReading, TwinVar, TwinVerb, TypeLookup, Verb,
};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Decoded, Value};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_type_is_a_comparable_value() {
    value::<DeviceType>();
    value::<SafeState>();
    value::<Verb>();
    value::<Param>();
    value::<ReadingClass>();
    value::<Reading>();
    value::<ReadingField>();
    value::<Twin>();
    value::<TwinVar>();
    value::<TwinVerb>();
    value::<TwinReading>();
    value::<TwinExpr>();
    value::<CatalogKind>();
    value::<Registry>();
    value::<RegistryError>();
    value::<TypeLookup<'static>>();
    value::<Decoded<DeviceType>>();
}

#[test]
fn the_two_plain_enumerations_are_copied() {
    copied::<ReadingClass>();
    copied::<CatalogKind>();
}

#[test]
fn a_type_and_a_registry_can_be_handed_to_another_thread() {
    shared_between_threads::<DeviceType>();
    shared_between_threads::<Registry>();
}

/// A registry is a value: a clone is equal, and the fixtures give equal registries each time.
#[test]
fn a_registry_compares_by_its_content() {
    assert_eq!(registry_std(), registry_std().clone());
    assert_eq!(registry_std().types(), [supply_v1()]);
}

/// The three expression forms of the twin are told apart: a parameter, a variable and a word
/// with one spelling are three expressions.
#[test]
fn the_expression_forms_of_the_twin_are_told_apart() {
    let param = TwinExpr::Param(name("output"));
    let var = TwinExpr::Var(name("output"));
    let word = TwinExpr::Literal(Value::Word(name("output")));
    assert_ne!(param, var);
    assert_ne!(var, word);
    assert_ne!(param, word);
    // A literal compares by spelling, like the quantity it holds.
    assert_ne!(
        TwinExpr::Literal(Value::Quantity(volts(0, 0))),
        TwinExpr::Literal(Value::Quantity(amps(0, 0)))
    );
}

#[test]
fn a_level_is_not_an_event() {
    assert_ne!(ReadingClass::Level, ReadingClass::Event);
}
