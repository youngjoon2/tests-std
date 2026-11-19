//! The traits the contract lists for each type, and the few facts about the plain data that
//! are not a spelling table. This module fails to compile when a listed trait is taken away.
//! That `Decimal` has no order is checked by the `compile_fail` example on the type.

use std::fmt::Debug;
use std::hash::Hash;

use hbs_schema::fixtures::{name, volts};
use hbs_schema::{
    ClockName, Decimal, DecimalError, Decoded, Detail, Diagnostic, DiagnosticData, DiagnosticKind,
    Digest, Dimension, EffectClass, InconclusiveReason, Layer, LimitNote, Name, Nanos,
    NotEvaluatedReason, Origin, Quantity, QuantityError, QuantityParseError, ScopeSeg, Severity,
    SkipReason, Source, Spanned, StepRef, TimeInterval, TimeSpan, Tree, TreeEntry, TreeKind,
    TreeTable, TreeValue, TypeId, TypeName, Unit, UnitTable, Value, ValueType, Verdict,
    VerdictKind,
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
    copied::<Dimension>();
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
