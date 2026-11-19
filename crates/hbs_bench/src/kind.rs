//! The fixed names of the findings the two decoders report.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the DUT-profile and simulation-model decoders.
/// [`BenchKind::as_str`] is the fixed name that a [`Diagnostic`] of this crate carries in its
/// `kind`. Severity, layer and range of each kind are in the description document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchKind {
    /// A key that no schema of the design knows.
    KeyUnknown,
    /// A required key is absent.
    KeyMissing,
    /// A value of another TOML kind than the key takes.
    ValueType,
    /// A `schema` other than 1.
    SchemaUnknown,
    /// A text that must be a name and is not.
    NameInvalid,
    /// The profile's `name` differs from the name its file was given under.
    NameMismatch,
    /// A quantity without a unit.
    UnitMissing,
    /// A unit the unit table does not have.
    UnitUnknown,
    /// A quantity of another dimension than the key takes.
    DimensionMismatch,
    /// `feeds` names a rail the profile does not have.
    RailUnknown,
    /// A rail whose voltages are not `min <= nominal <= max`.
    RailOrder,
    /// A `when` entry that is not a condition of the shared grammar.
    ConditionInvalid,
    /// A `when` condition whose left operand is a kind a simulation model does not take (a
    /// bare name). The same name as in the other two contexts of the grammar.
    OperandNotAllowed,
    /// A rule without an effect.
    EffectMissing,
    /// Warning: the profile names no simulation model.
    SimModelMissing,
    /// A key of the design that the stage-1 subset does not hold. It is not the stage stub:
    /// the contracts that widen the subset remove it.
    NotSupportedYet,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

impl BenchKind {
    /// The fixed name of the kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            BenchKind::KeyUnknown => "key-unknown",
            BenchKind::KeyMissing => "key-missing",
            BenchKind::ValueType => "value-type",
            BenchKind::SchemaUnknown => "schema-unknown",
            BenchKind::NameInvalid => "name-invalid",
            BenchKind::NameMismatch => "name-mismatch",
            BenchKind::UnitMissing => "unit-missing",
            BenchKind::UnitUnknown => "unit-unknown",
            BenchKind::DimensionMismatch => "dimension-mismatch",
            BenchKind::RailUnknown => "rail-unknown",
            BenchKind::RailOrder => "rail-order",
            BenchKind::ConditionInvalid => "condition-invalid",
            BenchKind::OperandNotAllowed => "operand-not-allowed",
            BenchKind::EffectMissing => "effect-missing",
            BenchKind::SimModelMissing => "sim-model-missing",
            BenchKind::NotSupportedYet => "not-supported-yet",
            BenchKind::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// The one diagnostic a body of the skeleton answers with. `body` is the path of the function
/// that is not written yet.
pub(crate) fn stage_stub(body: &str) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Structure,
        kind: DiagnosticKind(BenchKind::NotInThisStage.as_str()),
        range: ByteRange { start: 0, end: 0 },
        message: format!("{body} is not written in this stage"),
        data: DiagnosticData::None,
    }
}
