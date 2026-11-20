//! The fixed names of the findings of the binding layer, their severities, and the findings the
//! binding of one file collects.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, LimitNote, Severity};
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
    /// Valid HBT 1 that the stage-1 plan does not hold. The contracts that widen the subset
    /// remove it.
    NotSupportedYet,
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
        }
    }

    /// The severity of the kind (description document, section 6): a name the registry or
    /// the type does not resolve is unresolved, the send-instant window a warning, the rest
    /// errors.
    fn severity(self) -> Severity {
        match self {
            PlanKind::Unresolved | PlanKind::TypeAmbiguous => Severity::Unresolved,
            PlanKind::WindowFromSend => Severity::Warning,
            PlanKind::RoleUndeclared
            | PlanKind::RoleTypeMismatch
            | PlanKind::RoleDuplicate
            | PlanKind::RoleUnknown
            | PlanKind::GroupMissing
            | PlanKind::PrimaryUndeclared
            | PlanKind::ArgUnknown
            | PlanKind::ArgMissing
            | PlanKind::ArgDuplicate
            | PlanKind::UnitMissing
            | PlanKind::UnitUnknown
            | PlanKind::DimensionMismatch
            | PlanKind::ValueType
            | PlanKind::LimitExceeded
            | PlanKind::LimitNegative
            | PlanKind::LimitUnbound
            | PlanKind::FieldUnknown
            | PlanKind::OperandNotAllowed
            | PlanKind::EqNeedsTolerance
            | PlanKind::AlwaysNeedsWindow
            | PlanKind::EmptyWindow
            | PlanKind::DurationNotWholeNs
            | PlanKind::NotSupportedYet => Severity::Error,
        }
    }

    /// The sentence a person reads. It is not part of the contract: nothing depends on it.
    fn message(self) -> &'static str {
        match self {
            PlanKind::RoleUndeclared => "DUT 프로필에 이 역할이 없다",
            PlanKind::RoleTypeMismatch => "DUT 프로필이 이 역할에 준 타입이 이 줄의 타입과 다르다",
            PlanKind::RoleDuplicate => "이 역할의 `uses` 줄이 앞에 이미 있다",
            PlanKind::RoleUnknown => "이 파일의 `uses` 줄이 이 역할을 선언하지 않았다",
            PlanKind::Unresolved => {
                "풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다"
            }
            PlanKind::TypeAmbiguous => {
                "풀리지 않음: 이 타입 이름의 major가 레지스트리에 둘 이상이다. 하나를 고르지 않았다"
            }
            PlanKind::GroupMissing => "타입에 이 그룹이 없다",
            PlanKind::PrimaryUndeclared => "이 동작은 이름 없는 맨 앞 인자를 선언하지 않았다",
            PlanKind::ArgUnknown => "이 동작은 이 인자를 선언하지 않았다",
            PlanKind::ArgMissing => "필수 인자가 없다. 아무것도 가정하지 않았다",
            PlanKind::ArgDuplicate => "같은 인자를 두 번 썼다",
            PlanKind::UnitMissing => {
                "양이 들어갈 자리에 단위 없는 수를 썼다. 아무것도 가정하지 않았다"
            }
            PlanKind::UnitUnknown => "단위 표에 없는 단위다",
            PlanKind::DimensionMismatch => "선언과 다른 차원의 양이다",
            PlanKind::ValueType => "선언한 값 타입에 맞지 않거나 한계와 견줄 수 없는 값이다",
            PlanKind::LimitExceeded => "역할의 한계 최대를 넘는 값이다. 깎아서 보내지 않는다",
            PlanKind::LimitNegative => "한계에 묶인 값이 0보다 작다",
            PlanKind::LimitUnbound => {
                "DUT 프로필이 이 역할에 이 한계 종류를 묶지 않았다. 기본값은 없다"
            }
            PlanKind::FieldUnknown => {
                "읽기에 이 필드가 없거나, 필드가 여럿인 읽기를 필드 없이 썼다"
            }
            PlanKind::OperandNotAllowed => "`.hbt` 조건의 왼쪽은 `역할.읽기[.필드]`다",
            PlanKind::EqNeedsTolerance => "양을 `==`나 `!=`로 견주려면 허용 오차가 있어야 한다",
            PlanKind::WindowFromSend => "지연 없는 창의 `always`는 요청을 보낸 순간부터 판정한다",
            PlanKind::AlwaysNeedsWindow => "`always`는 창 안에서만 쓴다",
            PlanKind::EmptyWindow => "이 `within` 아래에 판정 줄이 없다",
            PlanKind::DurationNotWholeNs => "시간이 ns의 정수배가 아니다",
            PlanKind::NotSupportedYet => "HBT 1의 꼴이지만 1단계 계획이 담는 부분집합 밖이다",
        }
    }
}

/// The findings of the binding of one file, in the order they were made.
#[derive(Default)]
pub(crate) struct Findings {
    found: Vec<Diagnostic>,
}

impl Findings {
    /// A finding of `kind` on `range`, without data.
    pub(crate) fn report(&mut self, kind: PlanKind, range: ByteRange) {
        self.found.push(finding(kind, range, DiagnosticData::None));
    }

    /// The error `limit-exceeded` on the value at `range`, with its note.
    pub(crate) fn limit_exceeded(&mut self, range: ByteRange, note: LimitNote) {
        self.found.push(finding(
            PlanKind::LimitExceeded,
            range,
            DiagnosticData::Limit(note),
        ));
    }

    /// The findings, in the order they were made.
    pub(crate) fn into_vec(self) -> Vec<Diagnostic> {
        self.found
    }
}

/// A diagnostic of the binding layer: its kind's severity, no data but a limit note.
fn finding(kind: PlanKind, range: ByteRange, data: DiagnosticData) -> Diagnostic {
    Diagnostic {
        severity: kind.severity(),
        layer: Layer::Binding,
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.message().to_owned(),
        data,
    }
}
