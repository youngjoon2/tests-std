//! The traits the contract lists for each type, and the few facts about the plain data that
//! are not a spelling table. This module fails to compile when a listed trait is taken away.
//! That `Decimal` has no order is checked by the `compile_fail` example on the type.

use std::fmt::Debug;
use std::hash::Hash;

use hbs_schema::fixtures::{amps, decimal, name, type_name, unit, volts};
use hbs_schema::{
    AddressRange, ClockName, Decimal, DecimalError, Decoded, Detail, Diagnostic, DiagnosticData,
    DiagnosticKind, Digest, Dimension, EffectClass, InconclusiveReason, Layer, LimitNote, Name,
    Nanos, NotEvaluatedReason, Origin, Quantity, QuantityError, QuantityParseError, Rating,
    ScopeSeg, Severity, SkipReason, Source, Spanned, StepRef, TimeInterval, TimeSpan, Tolerance,
    Tree, TreeEntry, TreeKind, TreeTable, TreeValue, TypeId, TypeName, Unit, UnitDecl, UnitProblem,
    UnitTable, Value, ValueType, Verdict, VerdictKind,
};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn ordered<T: Ord>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_type_is_a_comparable_value() {
    value::<Decimal>();
    value::<DecimalError>();
    value::<Dimension>();
    value::<Unit>();
    value::<UnitTable>();
    value::<Quantity>();
    value::<QuantityError>();
    value::<QuantityParseError>();
    value::<Name>();
    value::<TypeName>();
    value::<TypeId>();
    value::<ValueType>();
    value::<Value>();
    value::<EffectClass>();
    value::<Origin>();
    value::<Source>();
    value::<ClockName>();
    value::<InconclusiveReason>();
    value::<NotEvaluatedReason>();
    value::<SkipReason>();
    value::<Verdict>();
    value::<VerdictKind>();
    value::<Nanos>();
    value::<TimeSpan>();
    value::<TimeInterval>();
    value::<Digest>();
    value::<StepRef>();
    value::<ScopeSeg>();
    value::<LimitNote>();
    value::<Detail>();
    value::<Severity>();
    value::<Layer>();
    value::<DiagnosticKind>();
    value::<DiagnosticData>();
    value::<Diagnostic>();
    value::<Decoded<Name>>();
    value::<Spanned<Name>>();
    value::<Tree>();
    value::<TreeTable>();
    value::<TreeEntry>();
    value::<TreeValue>();
    value::<TreeKind>();
}

#[test]
fn the_listed_types_are_copied_hashed_and_ordered() {
    copied::<Decimal>();
    hashed::<Decimal>();
    // A dimension is not copied since a pack dimension carries its name (contract 14 widened).
    hashed::<Dimension>();
    hashed::<Name>();
    ordered::<Name>();
    hashed::<TypeName>();
    ordered::<TypeName>();
    hashed::<TypeId>();
    ordered::<TypeId>();
    // The fieldless labels, and the verdict, whose reasons are all copied.
    copied::<EffectClass>();
    hashed::<EffectClass>();
    copied::<Origin>();
    hashed::<Origin>();
    copied::<Source>();
    hashed::<Source>();
    copied::<ClockName>();
    hashed::<ClockName>();
    copied::<InconclusiveReason>();
    hashed::<InconclusiveReason>();
    copied::<NotEvaluatedReason>();
    hashed::<NotEvaluatedReason>();
    copied::<SkipReason>();
    hashed::<SkipReason>();
    copied::<Verdict>();
    hashed::<Verdict>();
    copied::<VerdictKind>();
    copied::<Nanos>();
    hashed::<Nanos>();
    ordered::<Nanos>();
    copied::<TimeSpan>();
    copied::<TimeInterval>();
    hashed::<Digest>();
    hashed::<StepRef>();
    copied::<ScopeSeg>();
    hashed::<ScopeSeg>();
    copied::<Severity>();
    copied::<Layer>();
    copied::<DiagnosticKind>();
}

#[test]
fn the_shared_vocabulary_can_be_handed_to_another_thread() {
    shared_between_threads::<Value>();
    shared_between_threads::<StepRef>();
    shared_between_threads::<Diagnostic>();
    shared_between_threads::<Tree>();
    shared_between_threads::<UnitTable>();
    shared_between_threads::<Verdict>();
}

#[test]
fn times_are_ordered_by_their_number() {
    assert!(Nanos(2) < Nanos(10));
    assert!(Nanos(u64::MAX) > Nanos(0));
    assert_eq!(Nanos(100_000_000).0, 100_000_000);
}

#[test]
fn an_unknown_earlier_bound_is_not_zero_and_not_the_later_bound() {
    let unknown = TimeInterval {
        earliest: None,
        latest: Nanos(5),
    };
    let from_zero = TimeInterval {
        earliest: Some(Nanos(0)),
        latest: Nanos(5),
    };
    let point = TimeInterval {
        earliest: Some(Nanos(5)),
        latest: Nanos(5),
    };
    assert_ne!(unknown, from_zero);
    assert_ne!(unknown, point);
    assert_eq!(unknown.earliest, None);
}

#[test]
fn a_value_is_equal_only_to_the_same_kind_with_the_same_content() {
    // A word and a text with the same letters are two values.
    assert_ne!(Value::Word(name("on")), Value::Text("on".to_owned()));
    assert_ne!(Value::Int(1), Value::Bool(true));
    assert_ne!(Value::Int(0), Value::Bool(false));
    // A quantity value is equal by spelling, like the quantity.
    assert_eq!(Value::Quantity(volts(12, 0)), Value::Quantity(volts(12, 0)));
    assert_ne!(
        Value::Quantity(volts(12, 0)),
        Value::Quantity(volts(120, 1))
    );
    // The words of an enumeration type are in declared order.
    assert_ne!(
        ValueType::Enum(vec![name("on"), name("off")]),
        ValueType::Enum(vec![name("off"), name("on")])
    );
    assert_ne!(
        ValueType::Quantity(Dimension::Voltage),
        ValueType::Quantity(Dimension::Current)
    );
}

#[test]
fn a_detail_without_text_is_not_a_detail_with_empty_text() {
    let silent = Detail {
        kind: "reply_lost".to_owned(),
        text: None,
    };
    let empty = Detail {
        kind: "reply_lost".to_owned(),
        text: Some(String::new()),
    };
    assert_ne!(silent, empty);
}

#[test]
fn the_types_of_contract_14_widened_are_comparable_values_with_their_listed_traits() {
    value::<Tolerance>();
    value::<Rating>();
    value::<AddressRange>();
    value::<UnitDecl>();
    value::<UnitProblem>();
    copied::<AddressRange>();
    hashed::<AddressRange>();
    shared_between_threads::<Rating>();
    shared_between_threads::<Tolerance>();
}

#[test]
fn a_pack_dimension_is_its_qualified_name_and_nothing_else() {
    // The same name is the same dimension wherever the value was made.
    assert_eq!(
        Dimension::Pack(type_name("demo.speed")),
        Dimension::Pack(type_name("demo.speed"))
    );
    assert_ne!(
        Dimension::Pack(type_name("demo.speed")),
        Dimension::Pack(type_name("acme.speed"))
    );
    // A pack dimension is never a product dimension, also when its last word is one.
    assert_ne!(
        Dimension::Pack(type_name("demo.voltage")),
        Dimension::Voltage
    );
}

#[test]
fn the_new_values_are_equal_only_to_the_same_kind_with_the_same_content() {
    // A path, a text and a role name with the same letters are three values.
    assert_ne!(Value::Path("a".to_owned()), Value::Text("a".to_owned()));
    assert_ne!(Value::Role(name("a")), Value::Word(name("a")));
    assert_ne!(Value::Address(1), Value::Int(1));
    assert_ne!(Value::Bytes(vec![1]), Value::Bytes(vec![1, 0]));
    // An image is declared by its type; its value is a path.
    assert_ne!(ValueType::Image, ValueType::Path);
    assert_ne!(
        ValueType::Role(type_name("supply")),
        ValueType::Role(type_name("relay"))
    );
}

#[test]
fn a_rating_without_a_lower_bound_is_not_a_rating_whose_lower_bound_is_zero() {
    let open = Rating {
        kind: name("voltage"),
        min: None,
        max: volts(30, 0),
    };
    let from_zero = Rating {
        kind: name("voltage"),
        min: Some(volts(0, 0)),
        max: volts(30, 0),
    };
    assert_ne!(open, from_zero);
}

#[test]
fn an_address_range_and_a_tolerance_are_plain_data() {
    let range = AddressRange {
        first: 0x0800_0000,
        last: 0x0807_ffff,
    };
    let copy = range;
    assert_eq!(copy, range);
    assert_ne!(
        range,
        AddressRange {
            first: 0x0800_0000,
            last: 0x0808_0000,
        }
    );
    let tolerance = Tolerance {
        center: volts(12, 0),
        tolerance: volts(5, 1),
    };
    assert_ne!(
        tolerance,
        Tolerance {
            center: volts(12, 0),
            tolerance: amps(5, 1),
        }
    );
    let declared = UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "demo.speed".to_owned(),
        factor: decimal(1, 0),
    };
    assert_eq!(declared.clone(), declared);
}

#[test]
fn a_unit_value_is_equal_only_to_the_same_unit() {
    // The value of a `ValueType::Unit` is a unit of a table (S2-C decisions 23 item 4).
    assert_eq!(Value::Unit(unit("ms")), Value::Unit(unit("ms")));
    assert_ne!(Value::Unit(unit("ms")), Value::Unit(unit("s")));
    // The same symbol in another dimension, or with another factor, is another unit.
    let other_dimension = Unit {
        dimension: Dimension::Pack(type_name("acme.speed")),
        ..unit("ms")
    };
    assert_ne!(Value::Unit(unit("ms")), Value::Unit(other_dimension));
    let other_factor = Unit {
        factor: decimal(1, 0),
        ..unit("ms")
    };
    assert_ne!(Value::Unit(unit("ms")), Value::Unit(other_factor));
    // A unit is not the text or the word of its symbol.
    assert_ne!(Value::Unit(unit("V")), Value::Text("V".to_owned()));
    assert_ne!(Value::Unit(unit("V")), Value::Word(name("V")));
}
