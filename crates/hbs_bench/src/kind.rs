//! The fixed names of the findings the decoders of this crate report, with the severity and
//! the layer of each (contracts 16 and 23, the decode kinds of the description document).

use hbs_schema::{Layer, Severity};

/// A kind of finding of the decoders of this crate. [`BenchKind::as_str`] is the fixed name
/// that a [`Diagnostic`](hbs_schema::Diagnostic) of this crate carries in its `kind`.
/// Severity, layer and range of each kind are in the description document.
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
    /// A text that must be a name (or a type name, a dotted name, a type id) and is not.
    NameInvalid,
    /// A name that differs from the name its file or folder was given under.
    NameMismatch,
    /// A quantity without a unit.
    UnitMissing,
    /// A unit the unit table does not have.
    UnitUnknown,
    /// A quantity of another dimension than the key takes.
    DimensionMismatch,
    /// `feeds` or `switches` names a rail the profile does not have.
    RailUnknown,
    /// A rail whose voltages are not `min <= nominal <= max`.
    RailOrder,
    /// A `when` or `check` entry that is not a condition of the shared grammar.
    ConditionInvalid,
    /// A condition whose left operand is a kind the context does not take. The same name as
    /// in the other contexts of the grammar.
    OperandNotAllowed,
    /// A rule without an effect.
    EffectMissing,
    /// Warning: the profile names no simulation model.
    SimModelMissing,
    /// A key of the design that the stage-1 subset does not hold, or a condition of a later
    /// contract. The wave packages of stage 2 remove it.
    NotSupportedYet,
    /// A name listed twice where a list holds each name once (`features`, `safe_order`).
    MemberDuplicate,
    /// A name that names no role of the resolved profile.
    RoleUnknown,
    /// `safe_order = []`: a declared order of nothing, refused so that "declared" and
    /// "absent" never look alike.
    SafeOrderEmpty,
    /// A role binds a limit kind to a limit the profile does not have.
    LimitUnknown,
    /// A role binds one limit kind twice (in `limits` and through `feeds`).
    LimitBindingConflict,
    /// A limit whose `min` is above its `max`.
    LimitOrder,
    /// A binding finding of the resolved profile that only the ancestors' keys cause; it
    /// stands at the leaf's `extends`.
    ExtendsInvalid,
    /// A profile with `extends` given to the decoder of one file without its chain.
    ExtendsNeedsChain,
    /// An empty chain of layers: there is no file to resolve. Its range is `0..0`.
    ChainEmpty,
    /// A number outside the range the key takes (a duration not above zero, a negative
    /// address).
    ValueOutOfRange,
    /// A text that must be a digest (`sha256:` and 64 lowercase hex digits) and is not.
    DigestInvalid,
    /// A flash region that is not `<address> .. <address>` in hexadecimal with `0x`.
    AddressRangeInvalid,
    /// A flash region whose first address is above its last.
    AddressRangeOrder,
    /// A device address that is not `<transport>:<rest>` with a name as the transport.
    AddressInvalid,
    /// A wiring target that is not `<device>` with at most two more segments.
    WireInvalid,
    /// A path of a manifest that is not relative to the pack folder with `/` (`..`, a drive,
    /// a leading `/`, `\`, an empty segment).
    PathForm,
    /// A file a manifest declares and does not list in `files`.
    FileNotListed,
    /// An id a pack declares that does not start with the first segment of the pack id.
    IdNamespace,
    /// A version or a version requirement that the reading rule does not take.
    VersionInvalid,
    /// Two keys of which exactly one may be written (`descriptor` and `run`).
    KeyConflict,
    /// `[[unit]]` in a manifest: pack units are declared in type files in stage 2.
    UnitInManifest,
    /// A word that the key's closed list does not hold (an effect class, an origin).
    WordUnknown,
    /// The decoder of a later wave package: nothing is decoded yet. The wave packages of
    /// stage 2 remove it.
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
            BenchKind::MemberDuplicate => "member-duplicate",
            BenchKind::RoleUnknown => "role-unknown",
            BenchKind::SafeOrderEmpty => "safe-order-empty",
            BenchKind::LimitUnknown => "limit-unknown",
            BenchKind::LimitBindingConflict => "limit-binding-conflict",
            BenchKind::LimitOrder => "limit-order",
            BenchKind::ExtendsInvalid => "extends-invalid",
            BenchKind::ExtendsNeedsChain => "extends-needs-chain",
            BenchKind::ChainEmpty => "chain-empty",
            BenchKind::ValueOutOfRange => "value-out-of-range",
            BenchKind::DigestInvalid => "digest-invalid",
            BenchKind::AddressRangeInvalid => "address-range-invalid",
            BenchKind::AddressRangeOrder => "address-range-order",
            BenchKind::AddressInvalid => "address-invalid",
            BenchKind::WireInvalid => "wire-invalid",
            BenchKind::PathForm => "path-form",
            BenchKind::FileNotListed => "file-not-listed",
            BenchKind::IdNamespace => "id-namespace",
            BenchKind::VersionInvalid => "version-invalid",
            BenchKind::KeyConflict => "key-conflict",
            BenchKind::UnitInManifest => "unit-in-manifest",
            BenchKind::WordUnknown => "word-unknown",
            BenchKind::NotInThisStage => "not-in-this-stage",
        }
    }

    /// Every kind is an error but the missing model, which is a warning: a profile without a
    /// model still decodes, and the pre-check warns about it (design 7).
    pub(crate) fn severity(self) -> Severity {
        match self {
            BenchKind::SimModelMissing => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// `syntax` when the text of one value is not the form it must have (a name, a quantity,
    /// a condition, an address, a path, a version); `binding` when a value is held against
    /// something outside it (another table, the file or folder name, an ancestor);
    /// `structure` when the schema does not take the key or the value there.
    pub(crate) fn layer(self) -> Layer {
        match self {
            BenchKind::NameInvalid
            | BenchKind::UnitMissing
            | BenchKind::UnitUnknown
            | BenchKind::ConditionInvalid
            | BenchKind::DigestInvalid
            | BenchKind::AddressRangeInvalid
            | BenchKind::AddressInvalid
            | BenchKind::WireInvalid
            | BenchKind::PathForm
            | BenchKind::VersionInvalid => Layer::Syntax,
            BenchKind::NameMismatch
            | BenchKind::RailUnknown
            | BenchKind::RoleUnknown
            | BenchKind::LimitUnknown
            | BenchKind::LimitBindingConflict
            | BenchKind::ExtendsInvalid
            | BenchKind::ExtendsNeedsChain
            | BenchKind::FileNotListed
            | BenchKind::IdNamespace => Layer::Binding,
            BenchKind::KeyUnknown
            | BenchKind::KeyMissing
            | BenchKind::ValueType
            | BenchKind::SchemaUnknown
            | BenchKind::DimensionMismatch
            | BenchKind::RailOrder
            | BenchKind::OperandNotAllowed
            | BenchKind::EffectMissing
            | BenchKind::SimModelMissing
            | BenchKind::NotSupportedYet
            | BenchKind::MemberDuplicate
            | BenchKind::SafeOrderEmpty
            | BenchKind::ChainEmpty
            | BenchKind::LimitOrder
            | BenchKind::ValueOutOfRange
            | BenchKind::AddressRangeOrder
            | BenchKind::KeyConflict
            | BenchKind::UnitInManifest
            | BenchKind::WordUnknown
            | BenchKind::NotInThisStage => Layer::Structure,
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
            BenchKind::NameMismatch => "이름이 파일이나 폴더의 이름과 다르다",
            BenchKind::UnitMissing => "양에 단위가 없다",
            BenchKind::UnitUnknown => "단위 표에 없는 단위다",
            BenchKind::DimensionMismatch => "이 키가 받는 차원의 양이 아니다",
            BenchKind::RailUnknown => "이 프로필에 그 이름의 레일이 없다",
            BenchKind::RailOrder => "레일의 전압이 `min <= nominal <= max`가 아니다",
            BenchKind::ConditionInvalid => "조건 문법에 맞지 않는다",
            BenchKind::OperandNotAllowed => "이 자리의 조건은 왼쪽에 `역할.읽기[.필드]`만 받는다",
            BenchKind::EffectMissing => "효과가 없다",
            BenchKind::SimModelMissing => "DUT 모델 없음: 프로필에 `sim`이 없다",
            BenchKind::NotSupportedYet => "설계에 있는 꼴이지만 1단계가 읽는 부분집합 밖이다",
            BenchKind::MemberDuplicate => "한 번만 적어야 하는 이름이 두 번 있다",
            BenchKind::RoleUnknown => "프로필에 그 이름의 역할이 없다",
            BenchKind::SafeOrderEmpty => {
                "`safe_order`가 비어 있다. 순서를 정하지 않으려면 키를 쓰지 않는다"
            }
            BenchKind::LimitUnknown => "프로필에 그 이름의 한계가 없다",
            BenchKind::LimitBindingConflict => "한계 종류 하나를 두 곳에서 묶는다",
            BenchKind::LimitOrder => "한계의 `min`이 `max`보다 크다",
            BenchKind::ExtendsInvalid => "물려받은 프로필의 키가 이 프로필에서 맞지 않는다",
            BenchKind::ExtendsNeedsChain => {
                "`extends`가 있는 프로필은 물려받는 사슬과 함께 읽어야 한다"
            }
            BenchKind::ChainEmpty => "풀 프로필 사슬이 비어 있다: 층이 하나도 없다",
            BenchKind::ValueOutOfRange => "이 키가 받는 범위 밖의 값이다",
            BenchKind::DigestInvalid => "다이제스트의 꼴(`sha256:`과 소문자 16진수 64자)이 아니다",
            BenchKind::AddressRangeInvalid => "주소 범위의 꼴(`0x<16진수> .. 0x<16진수>`)이 아니다",
            BenchKind::AddressRangeOrder => "주소 범위의 처음이 끝보다 크다",
            BenchKind::AddressInvalid => "주소의 꼴(`<전송>:<나머지>`)이 아니다",
            BenchKind::WireInvalid => "배선의 꼴(`인스턴스[.끝점][.채널]`)이 아니다",
            BenchKind::PathForm => "팩 폴더 안에서 `/`로 나눈 상대 경로가 아니다",
            BenchKind::FileNotListed => "`files`에 나열되지 않은 파일이다",
            BenchKind::IdNamespace => "팩 id의 첫 마디로 시작하지 않는 id다",
            BenchKind::VersionInvalid => "이 판이 읽는 버전이나 버전 범위의 꼴이 아니다",
            BenchKind::KeyConflict => "둘 가운데 하나만 쓸 수 있는 키가 둘 다 있다",
            BenchKind::UnitInManifest => {
                "2단계에는 팩 단위를 타입 파일에 선언한다. 매니페스트의 `[[unit]]`은 받지 않는다"
            }
            BenchKind::WordUnknown => "이 키가 받는 낱말이 아니다",
            BenchKind::NotInThisStage => {
                "쓸 수 없음(이 단계에 없음): 이 복호기는 뒤의 꾸러미가 채운다"
            }
        }
    }
}
