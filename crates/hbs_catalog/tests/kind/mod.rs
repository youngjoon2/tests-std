//! `CatalogKind::as_str`: the fixed names of the findings, against a list written by hand
//! from the description document (`docs/interfaces/hbs_catalog.md`, section 5.2 and, for the
//! kinds contract 24 adds after them, section 16.11, and the kind stage 3 adds, section 26.1),
//! in the order of those tables, with the layer they give each kind.

use hbs_catalog::CatalogKind;
use hbs_schema::Layer;

/// Every kind with its fixed name and its layer. A failure that the DUT decoder or the planner
/// also reports has their name. The subset marker `not-supported-yet` is gone: the decoder
/// reads the whole type file (`hbs_catalog.md` 16.11, plan C-7).
pub const NAMES: [(CatalogKind, &str, Layer); 37] = [
    (CatalogKind::KeyUnknown, "key-unknown", Layer::Structure),
    (CatalogKind::KeyMissing, "key-missing", Layer::Structure),
    (CatalogKind::KeyConflict, "key-conflict", Layer::Structure),
    (CatalogKind::ValueType, "value-type", Layer::Structure),
    (
        CatalogKind::SchemaUnknown,
        "schema-unknown",
        Layer::Structure,
    ),
    (
        CatalogKind::DimensionMismatch,
        "dimension-mismatch",
        Layer::Structure,
    ),
    (
        CatalogKind::OperandNotAllowed,
        "operand-not-allowed",
        Layer::Structure,
    ),
    (CatalogKind::NameInvalid, "name-invalid", Layer::Syntax),
    (CatalogKind::TypeIdInvalid, "type-id-invalid", Layer::Syntax),
    (
        CatalogKind::ConditionInvalid,
        "condition-invalid",
        Layer::Syntax,
    ),
    (CatalogKind::EffectUnknown, "effect-unknown", Layer::Syntax),
    (CatalogKind::OriginUnknown, "origin-unknown", Layer::Syntax),
    (CatalogKind::UnitMissing, "unit-missing", Layer::Syntax),
    (CatalogKind::UnitUnknown, "unit-unknown", Layer::Syntax),
    (
        CatalogKind::MemberDuplicate,
        "member-duplicate",
        Layer::Binding,
    ),
    (CatalogKind::MemberUnknown, "member-unknown", Layer::Binding),
    (
        CatalogKind::LimitKindUndeclared,
        "limit-kind-undeclared",
        Layer::Binding,
    ),
    (CatalogKind::FreshUnknown, "fresh-unknown", Layer::Binding),
    (
        CatalogKind::TwinNameUnknown,
        "twin-name-unknown",
        Layer::Binding,
    ),
    // Contract 24 (section 16.11).
    (CatalogKind::FieldUnknown, "field-unknown", Layer::Binding),
    (CatalogKind::ParamUnknown, "param-unknown", Layer::Binding),
    (
        CatalogKind::SafeWordUnknown,
        "safe-word-unknown",
        Layer::Binding,
    ),
    (CatalogKind::WordUnknown, "word-unknown", Layer::Binding),
    (
        CatalogKind::ExtractUnknown,
        "extract-unknown",
        Layer::Syntax,
    ),
    (CatalogKind::UnitForeign, "unit-foreign", Layer::Binding),
    (
        CatalogKind::PrimaryConflict,
        "primary-conflict",
        Layer::Binding,
    ),
    (CatalogKind::RangeInvalid, "range-invalid", Layer::Syntax),
    (CatalogKind::RangeOrder, "range-order", Layer::Structure),
    (
        CatalogKind::PairIncomplete,
        "pair-incomplete",
        Layer::Binding,
    ),
    (
        CatalogKind::EffectSideUnknown,
        "effect-side-unknown",
        Layer::Binding,
    ),
    (
        CatalogKind::TwinIncomplete,
        "twin-incomplete",
        Layer::Binding,
    ),
    // Stage 3's safety gate (section 26.1).
    (
        CatalogKind::SafeVerbInvalid,
        "safe-verb-invalid",
        Layer::Binding,
    ),
    // Contract change P2-C (ADR 0059, "넓힌 코드 명령"): a code command declaration's.
    (CatalogKind::LikeUnknown, "like-unknown", Layer::Binding),
    (CatalogKind::ComputedMixed, "computed-mixed", Layer::Binding),
    (
        CatalogKind::ComputedReachesDevice,
        "computed-reaches-device",
        Layer::Binding,
    ),
    // Contract change P3-C1 (`hbs_catalog.md`, "P3-C1", the table of findings).
    (
        CatalogKind::SessionStopUnfit,
        "session-stop-unfit",
        Layer::Binding,
    ),
    (
        CatalogKind::AggregateInvalid,
        "aggregate-invalid",
        Layer::Binding,
    ),
];

/// The layer section 5.2 gives `kind`.
pub fn layer_of(kind: CatalogKind) -> Layer {
    match NAMES.iter().find(|(named, _, _)| *named == kind) {
        Some((_, _, layer)) => *layer,
        None => panic!("{kind:?} is not in the table of kinds"),
    }
}

/// The match has no wildcard arm: a kind added to the enumeration stops the compilation
/// here, so the table above cannot fall behind unnoticed.
fn listed(kind: CatalogKind) -> bool {
    match kind {
        CatalogKind::KeyUnknown
        | CatalogKind::KeyMissing
        | CatalogKind::KeyConflict
        | CatalogKind::ValueType
        | CatalogKind::SchemaUnknown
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
        | CatalogKind::FieldUnknown
        | CatalogKind::ParamUnknown
        | CatalogKind::SafeWordUnknown
        | CatalogKind::WordUnknown
        | CatalogKind::ExtractUnknown
        | CatalogKind::UnitForeign
        | CatalogKind::PrimaryConflict
        | CatalogKind::RangeInvalid
        | CatalogKind::RangeOrder
        | CatalogKind::PairIncomplete
        | CatalogKind::EffectSideUnknown
        | CatalogKind::TwinIncomplete
        | CatalogKind::SafeVerbInvalid
        | CatalogKind::LikeUnknown
        | CatalogKind::ComputedMixed
        | CatalogKind::ComputedReachesDevice
        | CatalogKind::SessionStopUnfit
        | CatalogKind::AggregateInvalid => NAMES.iter().any(|(named, _, _)| *named == kind),
    }
}

#[test]
fn every_kind_has_its_fixed_name() {
    for (kind, name, _) in NAMES {
        assert_eq!(kind.as_str(), name, "{kind:?}");
        assert!(listed(kind), "{kind:?}");
    }
}

#[test]
fn no_two_kinds_share_a_name() {
    for (index, (kind, name, _)) in NAMES.iter().enumerate() {
        for (other, other_name, _) in &NAMES[index + 1..] {
            assert_ne!(kind, other);
            assert_ne!(name, other_name, "{kind:?} and {other:?}");
        }
    }
}

#[test]
fn a_name_is_lowercase_words_joined_by_hyphens() {
    for (kind, _, _) in NAMES {
        let name = kind.as_str();
        let words_only = name
            .split('-')
            .all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()));
        assert!(words_only, "{name}");
    }
}

/// The kind contract 24 names (S2-C plan, contract 24: `twin-incomplete`) has that spelling.
#[test]
fn the_kind_contract_24_names_keeps_its_spelling() {
    assert_eq!(CatalogKind::TwinIncomplete.as_str(), "twin-incomplete");
}

/// The kinds plan contract 17 lists keep the plan's spelling; its subset marker
/// `not-supported-yet` is no kind any more (plan C-7, `hbs_catalog.md` 16.11).
#[test]
fn the_kinds_of_the_plan_keep_their_spelling() {
    assert!(
        NAMES
            .iter()
            .all(|(kind, _, _)| kind.as_str() != "not-supported-yet")
    );
    let plan = "key-unknown key-missing value-type type-id-invalid \
                effect-unknown origin-unknown member-duplicate limit-kind-undeclared \
                fresh-unknown unit-unknown twin-name-unknown condition-invalid";
    for word in plan.split_whitespace() {
        assert!(
            NAMES.iter().any(|(kind, _, _)| kind.as_str() == word),
            "{word}"
        );
    }
}
