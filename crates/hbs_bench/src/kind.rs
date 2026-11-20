//! The fixed names of the findings the two decoders report, with the severity and the layer
//! of each (contract 16, section 6).

use hbs_schema::{Layer, Severity};

/// A kind of finding of the DUT-profile and simulation-model decoders.
/// [`BenchKind::as_str`] is the fixed name that a [`Diagnostic`](hbs_schema::Diagnostic) of
/// this crate carries in its `kind`. Severity, layer and range of each kind are in the
/// description document.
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
    /// A key of the design that the stage-1 subset does not hold. The contracts that widen
    /// the subset remove it.
    NotSupportedYet,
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
        }
    }

    /// Every kind is an error but the missing model, which is a warning: a profile without a
    /// model still decodes, and the pre-check warns about it (design 7).
    pub(crate) fn severity(self) -> Severity {
        match self {
            BenchKind::SimModelMissing => Severity::Warning,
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
            | BenchKind::NotSupportedYet => Severity::Error,
        }
    }

    /// `syntax` when the text of one value is not the form of a name, a quantity or a
    /// condition; `binding` when a value is held against something outside it (another table,
    /// the file name); `structure` when the schema does not take the key or the value there.
    pub(crate) fn layer(self) -> Layer {
        match self {
            BenchKind::NameInvalid
            | BenchKind::UnitMissing
            | BenchKind::UnitUnknown
            | BenchKind::ConditionInvalid => Layer::Syntax,
            BenchKind::NameMismatch | BenchKind::RailUnknown => Layer::Binding,
            BenchKind::KeyUnknown
            | BenchKind::KeyMissing
            | BenchKind::ValueType
            | BenchKind::SchemaUnknown
            | BenchKind::DimensionMismatch
            | BenchKind::RailOrder
            | BenchKind::OperandNotAllowed
            | BenchKind::EffectMissing
            | BenchKind::SimModelMissing
            | BenchKind::NotSupportedYet => Layer::Structure,
        }
    }

    /// The sentence a person reads. It is not part of the contract: nothing depends on it.
    pub(crate) fn message(self) -> &'static str {
        match self {
            BenchKind::KeyUnknown => "이 자리의 스키마가 모르는 키다",
            BenchKind::KeyMissing => "필수 키가 없다",
            BenchKind::ValueType => "이 키가 받는 종류의 값이 아니다",
            BenchKind::SchemaUnknown => "이 판이 모르는 스키마 번호다. 아는 번호는 1이다",
            BenchKind::NameInvalid => "이름의 꼴이 아니다",
            BenchKind::NameMismatch => "프로필의 이름이 파일 이름과 다르다",
            BenchKind::UnitMissing => "양에 단위가 없다",
            BenchKind::UnitUnknown => "단위 표에 없는 단위다",
            BenchKind::DimensionMismatch => "이 키가 받는 차원의 양이 아니다",
            BenchKind::RailUnknown => "이 프로필에 그 이름의 레일이 없다",
            BenchKind::RailOrder => "레일의 전압이 `min <= nominal <= max`가 아니다",
            BenchKind::ConditionInvalid => "조건 문법에 맞지 않는다",
            BenchKind::OperandNotAllowed => {
                "시뮬레이션 모델의 조건은 왼쪽에 `역할.읽기[.필드]`만 받는다"
            }
            BenchKind::EffectMissing => "효과가 없다",
            BenchKind::SimModelMissing => "DUT 모델 없음: 프로필에 `sim`이 없다",
            BenchKind::NotSupportedYet => "설계에 있는 꼴이지만 1단계가 읽는 부분집합 밖이다",
        }
    }
}
