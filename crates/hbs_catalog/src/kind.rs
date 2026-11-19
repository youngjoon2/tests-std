//! The fixed names of the findings the type decoder reports.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the type decoder. [`CatalogKind::as_str`] is the fixed name that a
/// [`Diagnostic`] of this crate carries in its `kind`. The layer and the range of each kind,
/// and the order of the variants (the order of findings on one range), are in the description
/// document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogKind {
    /// A key that no table of the type file takes.
    KeyUnknown,
    /// A required key is absent.
    KeyMissing,
    /// Two keys that exclude each other stand in one table.
    KeyConflict,
    /// A value of the wrong TOML kind, or a string that does not have the form its key takes.
    ValueType,
    /// `schema` is not a format version this build knows.
    SchemaUnknown,
    /// A form of the design that the stage-1 subset does not hold. It is not the stage stub:
    /// the contracts that widen the subset remove it.
    NotSupportedYet,
    /// A quantity of another dimension than its key takes.
    DimensionMismatch,
    /// A condition whose left operand is a kind this place does not take.
    OperandNotAllowed,
    /// A key or a string that must be a name is not one.
    NameInvalid,
    /// `type` is not `<name>@<major>`.
    TypeIdInvalid,
    /// A string that must be a condition is not one of the grammar.
    ConditionInvalid,
    /// An effect class spelling the product does not have.
    EffectUnknown,
    /// An origin spelling the product does not have.
    OriginUnknown,
    /// A quantity written without a unit.
    UnitMissing,
    /// A unit symbol the unit table does not have.
    UnitUnknown,
    /// A name declared twice where names must be unique.
    MemberDuplicate,
    /// `safe` names a verb or a reading the type does not have.
    MemberUnknown,
    /// A limit kind that `limit_kinds` does not declare.
    LimitKindUndeclared,
    /// A `requires_fresh` entry that names no reading of the type.
    FreshUnknown,
    /// A twin entry names a verb, reading, field, parameter, state variable or input that
    /// is not declared.
    TwinNameUnknown,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

impl CatalogKind {
    /// The fixed name of the kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            CatalogKind::KeyUnknown => "key-unknown",
            CatalogKind::KeyMissing => "key-missing",
            CatalogKind::KeyConflict => "key-conflict",
            CatalogKind::ValueType => "value-type",
            CatalogKind::SchemaUnknown => "schema-unknown",
            CatalogKind::NotSupportedYet => "not-supported-yet",
            CatalogKind::DimensionMismatch => "dimension-mismatch",
            CatalogKind::OperandNotAllowed => "operand-not-allowed",
            CatalogKind::NameInvalid => "name-invalid",
            CatalogKind::TypeIdInvalid => "type-id-invalid",
            CatalogKind::ConditionInvalid => "condition-invalid",
            CatalogKind::EffectUnknown => "effect-unknown",
            CatalogKind::OriginUnknown => "origin-unknown",
            CatalogKind::UnitMissing => "unit-missing",
            CatalogKind::UnitUnknown => "unit-unknown",
            CatalogKind::MemberDuplicate => "member-duplicate",
            CatalogKind::MemberUnknown => "member-unknown",
            CatalogKind::LimitKindUndeclared => "limit-kind-undeclared",
            CatalogKind::FreshUnknown => "fresh-unknown",
            CatalogKind::TwinNameUnknown => "twin-name-unknown",
            CatalogKind::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// The one diagnostic a body of the skeleton answers with. `body` is the path of the function
/// that is not written yet.
pub(crate) fn stage_stub(body: &str) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Structure,
        kind: DiagnosticKind(CatalogKind::NotInThisStage.as_str()),
        range: ByteRange { start: 0, end: 0 },
        message: format!("{body} is not written in this stage"),
        data: DiagnosticData::None,
    }
}
