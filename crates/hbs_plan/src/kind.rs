//! The fixed names of the findings of the binding layer.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the binding layer. [`PlanKind::as_str`] is the fixed name that a
/// [`Diagnostic`] of this crate carries in its `kind`. Severity and layer of each kind are in
/// the description document (section 6). Diagnostics of the script keep their own kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanKind {
    /// A `uses` line names a role the DUT profile does not declare.
    RoleUndeclared,
    /// The DUT profile gives the role another type than the `uses` line.
    RoleTypeMismatch,
    /// A second `uses` line for a role of the file.
    RoleDuplicate,
    /// An action or a condition names a role no `uses` line of the file declares.
    RoleUnknown,
    /// A type, verb or reading the registry or the type does not have.
    Unresolved,
    /// A bare type name that two majors of the registry have.
    TypeAmbiguous,
    /// A `needs` group the type does not have.
    GroupMissing,
    /// A primary (unnamed) value where the verb declares no primary parameter.
    PrimaryUndeclared,
    /// A named argument the verb does not declare.
    ArgUnknown,
    /// A required argument the line does not give.
    ArgMissing,
    /// An argument the line gives twice.
    ArgDuplicate,
    /// A number without a unit where a quantity is declared.
    UnitMissing,
    /// A unit word the unit table does not have.
    UnitUnknown,
    /// A quantity of another dimension than the declared one.
    DimensionMismatch,
    /// A value that does not fit the declared value type.
    ValueType,
    /// A limit-bound value outside the role's binding. Carries its limit note.
    LimitExceeded,
    /// A limit-bound value below zero.
    LimitNegative,
    /// A limit kind the role has no binding for.
    LimitUnbound,
    /// A field the reading does not have.
    FieldUnknown,
    /// A left operand of a form the `.hbt` context does not take (a bare name).
    OperandNotAllowed,
    /// `==` or `!=` on a quantity.
    EqNeedsTolerance,
    /// Warning: an `always` in a window without a delay judges from the send instant.
    WindowFromSend,
    /// An `always` outside a window.
    AlwaysNeedsWindow,
    /// A `within` without a judging line.
    EmptyWindow,
    /// A duration that is not a whole number of nanoseconds.
    DurationNotWholeNs,
    /// Valid HBT 1 that the stage-1 plan does not hold. It is not the stage stub: the
    /// contracts that widen the subset remove it.
    NotSupportedYet,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

impl PlanKind {
    /// The fixed name of the kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            PlanKind::RoleUndeclared => "role-undeclared",
            PlanKind::RoleTypeMismatch => "role-type-mismatch",
            PlanKind::RoleDuplicate => "role-duplicate",
            PlanKind::RoleUnknown => "role-unknown",
            PlanKind::Unresolved => "unresolved",
            PlanKind::TypeAmbiguous => "type-ambiguous",
            PlanKind::GroupMissing => "group-missing",
            PlanKind::PrimaryUndeclared => "primary-undeclared",
            PlanKind::ArgUnknown => "arg-unknown",
            PlanKind::ArgMissing => "arg-missing",
            PlanKind::ArgDuplicate => "arg-duplicate",
            PlanKind::UnitMissing => "unit-missing",
            PlanKind::UnitUnknown => "unit-unknown",
            PlanKind::DimensionMismatch => "dimension-mismatch",
            PlanKind::ValueType => "value-type",
            PlanKind::LimitExceeded => "limit-exceeded",
            PlanKind::LimitNegative => "limit-negative",
            PlanKind::LimitUnbound => "limit-unbound",
            PlanKind::FieldUnknown => "field-unknown",
            PlanKind::OperandNotAllowed => "operand-not-allowed",
            PlanKind::EqNeedsTolerance => "eq-needs-tolerance",
            PlanKind::WindowFromSend => "window-from-send",
            PlanKind::AlwaysNeedsWindow => "always-needs-window",
            PlanKind::EmptyWindow => "empty-window",
            PlanKind::DurationNotWholeNs => "duration-not-whole-ns",
            PlanKind::NotSupportedYet => "not-supported-yet",
            PlanKind::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// The one diagnostic the skeleton's [`build`](crate::build) answers with.
pub(crate) fn stage_stub(body: &str) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind(PlanKind::NotInThisStage.as_str()),
        range: ByteRange { start: 0, end: 0 },
        message: format!("{body} is not written in this stage"),
        data: DiagnosticData::None,
    }
}
