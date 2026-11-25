//! The fixed names of the decode kinds (the description document, decode kinds). The stage
//! markers `not-supported-yet` and `not-in-this-stage` left with the wave package of the crate
//! (S2-N7); the exhaustive match below would not compile with either.

use hbs_bench::BenchKind;

/// Every kind with its name, written by hand from the description document.
const KINDS: [(BenchKind, &str); 38] = [
    (BenchKind::KeyUnknown, "key-unknown"),
    (BenchKind::KeyMissing, "key-missing"),
    (BenchKind::ValueType, "value-type"),
    (BenchKind::SchemaUnknown, "schema-unknown"),
    (BenchKind::NameInvalid, "name-invalid"),
    (BenchKind::NameMismatch, "name-mismatch"),
    (BenchKind::UnitMissing, "unit-missing"),
    (BenchKind::UnitUnknown, "unit-unknown"),
    (BenchKind::DimensionMismatch, "dimension-mismatch"),
    (BenchKind::RailUnknown, "rail-unknown"),
    (BenchKind::RailOrder, "rail-order"),
    (BenchKind::ConditionInvalid, "condition-invalid"),
    (BenchKind::OperandNotAllowed, "operand-not-allowed"),
    (BenchKind::EffectMissing, "effect-missing"),
    (BenchKind::SimModelMissing, "sim-model-missing"),
    (BenchKind::MemberDuplicate, "member-duplicate"),
    (BenchKind::RoleUnknown, "role-unknown"),
    (BenchKind::SafeOrderEmpty, "safe-order-empty"),
    (BenchKind::LimitUnknown, "limit-unknown"),
    (BenchKind::LimitBindingConflict, "limit-binding-conflict"),
    (BenchKind::LimitOrder, "limit-order"),
    (BenchKind::ExtendsInvalid, "extends-invalid"),
    (BenchKind::ExtendsNeedsChain, "extends-needs-chain"),
    (BenchKind::ChainEmpty, "chain-empty"),
    (BenchKind::ValueOutOfRange, "value-out-of-range"),
    (BenchKind::DigestInvalid, "digest-invalid"),
    (BenchKind::AddressRangeInvalid, "address-range-invalid"),
    (BenchKind::AddressRangeOrder, "address-range-order"),
    (BenchKind::AddressInvalid, "address-invalid"),
    (BenchKind::WireInvalid, "wire-invalid"),
    (BenchKind::PathForm, "path-form"),
    (BenchKind::FileNotListed, "file-not-listed"),
    (BenchKind::IdNamespace, "id-namespace"),
    (BenchKind::FeaturesDropped, "features-dropped"),
    (BenchKind::VersionInvalid, "version-invalid"),
    (BenchKind::KeyConflict, "key-conflict"),
    (BenchKind::UnitInManifest, "unit-in-manifest"),
    (BenchKind::WordUnknown, "word-unknown"),
];

#[test]
fn every_kind_has_its_fixed_name() {
    for (kind, spelled) in KINDS {
        assert_eq!(kind.as_str(), spelled, "{kind:?}");
    }
}

#[test]
fn no_two_kinds_share_a_name() {
    for (index, (kind, _)) in KINDS.iter().enumerate() {
        for (other, _) in &KINDS[index + 1..] {
            assert_ne!(kind, other);
            assert_ne!(kind.as_str(), other.as_str(), "{kind:?} and {other:?}");
        }
    }
}

/// The table above is every kind: a kind added without a row stops this match from
/// compiling.
#[test]
fn the_table_holds_every_kind() {
    for (kind, _) in KINDS {
        match kind {
            BenchKind::KeyUnknown
            | BenchKind::KeyMissing
            | BenchKind::ValueType
            | BenchKind::SchemaUnknown
            | BenchKind::NameInvalid
            | BenchKind::NameMismatch
            | BenchKind::UnitMissing
            | BenchKind::UnitUnknown
            | BenchKind::DimensionMismatch
            | BenchKind::RailUnknown
            | BenchKind::RailOrder
            | BenchKind::ConditionInvalid
            | BenchKind::OperandNotAllowed
            | BenchKind::EffectMissing
            | BenchKind::SimModelMissing
            | BenchKind::MemberDuplicate
            | BenchKind::RoleUnknown
            | BenchKind::SafeOrderEmpty
            | BenchKind::LimitUnknown
            | BenchKind::LimitBindingConflict
            | BenchKind::LimitOrder
            | BenchKind::ExtendsInvalid
            | BenchKind::ExtendsNeedsChain
            | BenchKind::ChainEmpty
            | BenchKind::ValueOutOfRange
            | BenchKind::DigestInvalid
            | BenchKind::AddressRangeInvalid
            | BenchKind::AddressRangeOrder
            | BenchKind::AddressInvalid
            | BenchKind::WireInvalid
            | BenchKind::PathForm
            | BenchKind::FileNotListed
            | BenchKind::IdNamespace
            | BenchKind::FeaturesDropped
            | BenchKind::VersionInvalid
            | BenchKind::KeyConflict
            | BenchKind::UnitInManifest
            | BenchKind::WordUnknown => {}
        }
    }
}
