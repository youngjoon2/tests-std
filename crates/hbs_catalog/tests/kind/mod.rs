//! `CatalogKind::as_str`: the fixed names of the findings, against a list written by hand
//! from the description document (`docs/interfaces/hbs_catalog.md`, section 5.2), in the order of
//! that table.

use hbs_catalog::CatalogKind;

/// Every kind with its fixed name. `not-supported-yet` is the one name of the subset boundary
/// (plan C-7); a failure that the DUT decoder or the planner also reports has their name.
pub const NAMES: [(CatalogKind, &str); 21] = [
    (CatalogKind::KeyUnknown, "key-unknown"),
    (CatalogKind::KeyMissing, "key-missing"),
    (CatalogKind::KeyConflict, "key-conflict"),
    (CatalogKind::ValueType, "value-type"),
    (CatalogKind::SchemaUnknown, "schema-unknown"),
    (CatalogKind::NotSupportedYet, "not-supported-yet"),
    (CatalogKind::DimensionMismatch, "dimension-mismatch"),
    (CatalogKind::OperandNotAllowed, "operand-not-allowed"),
    (CatalogKind::NameInvalid, "name-invalid"),
    (CatalogKind::TypeIdInvalid, "type-id-invalid"),
    (CatalogKind::ConditionInvalid, "condition-invalid"),
    (CatalogKind::EffectUnknown, "effect-unknown"),
    (CatalogKind::OriginUnknown, "origin-unknown"),
    (CatalogKind::UnitMissing, "unit-missing"),
    (CatalogKind::UnitUnknown, "unit-unknown"),
    (CatalogKind::MemberDuplicate, "member-duplicate"),
    (CatalogKind::MemberUnknown, "member-unknown"),
    (CatalogKind::LimitKindUndeclared, "limit-kind-undeclared"),
    (CatalogKind::FreshUnknown, "fresh-unknown"),
    (CatalogKind::TwinNameUnknown, "twin-name-unknown"),
    (CatalogKind::NotInThisStage, "not-in-this-stage"),
];

/// The match has no wildcard arm: a kind added to the enumeration stops the compilation
/// here, so the table above cannot fall behind unnoticed.
fn listed(kind: CatalogKind) -> bool {
    match kind {
        CatalogKind::KeyUnknown
        | CatalogKind::KeyMissing
        | CatalogKind::KeyConflict
        | CatalogKind::ValueType
        | CatalogKind::SchemaUnknown
        | CatalogKind::NotSupportedYet
        | CatalogKind::DimensionMismatch
        | CatalogKind::OperandNotAllowed
        | CatalogKind::NameInvalid
        | CatalogKind::TypeIdInvalid
        | CatalogKind::ConditionInvalid
        | CatalogKind::EffectUnknown
        | CatalogKind::OriginUnknown
        | CatalogKind::UnitMissing
        | CatalogKind::UnitUnknown
        | CatalogKind::MemberDuplicate
        | CatalogKind::MemberUnknown
        | CatalogKind::LimitKindUndeclared
        | CatalogKind::FreshUnknown
        | CatalogKind::TwinNameUnknown
        | CatalogKind::NotInThisStage => NAMES.iter().any(|(named, _)| *named == kind),
    }
}

#[test]
fn every_kind_has_its_fixed_name() {
    for (kind, name) in NAMES {
        assert_eq!(kind.as_str(), name, "{kind:?}");
        assert!(listed(kind), "{kind:?}");
    }
}

#[test]
fn no_two_kinds_share_a_name() {
    for (index, (kind, name)) in NAMES.iter().enumerate() {
        for (other, other_name) in &NAMES[index + 1..] {
            assert_ne!(kind, other);
            assert_ne!(name, other_name, "{kind:?} and {other:?}");
        }
    }
}

#[test]
fn a_name_is_lowercase_words_joined_by_hyphens() {
    for (kind, _) in NAMES {
        let name = kind.as_str();
        let words_only = name
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
        assert!(words_only, "{name}");
    }
}

/// The kinds plan contract 17 lists keep the plan's spelling.
#[test]
fn the_kinds_of_the_plan_keep_their_spelling() {
    let plan = "key-unknown not-supported-yet key-missing value-type type-id-invalid \
                effect-unknown origin-unknown member-duplicate limit-kind-undeclared \
                fresh-unknown unit-unknown twin-name-unknown condition-invalid";
    for word in plan.split_whitespace() {
        assert!(
            NAMES.iter().any(|(kind, _)| kind.as_str() == word),
            "{word}"
        );
    }
}
