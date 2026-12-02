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
    /// A required key is absent (also the verb key of an `on`).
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
    /// A `when` or `check` entry that is not a condition of the shared grammar, or a model
    /// condition whose test or value is a form a model does not read.
    ConditionInvalid,
    /// A condition whose left operand is a kind the context does not take. The same name as
    /// in the other contexts of the grammar.
    OperandNotAllowed,
    /// A rule without an effect (an answer rule without `emit` or `put`), a `draw` without an
    /// input, an `emit` without its reading, or an empty table of event fields.
    EffectMissing,
    /// Warning: the profile names no simulation model.
    SimModelMissing,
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
    /// A hint: the `features` a layer writes leave out features of the layer it replaces
    /// (judgment D-27). The profile still decodes.
    FeaturesDropped,
    /// A version or a version requirement that the reading rule does not take.
    VersionInvalid,
    /// Two keys of which exactly one may be written (`descriptor` and `run`, `file` and
    /// `run`, `on` and `draw` of a rule), a second reading key of an `emit`, or a second verb
    /// key of an `on`.
    KeyConflict,
    /// `[[unit]]` in a manifest: pack units are declared in type files in stage 2.
    UnitInManifest,
    /// A word that the key's closed list does not hold (an effect class, an origin).
    WordUnknown,
    /// A key of a bench's local layer that the shared layer owns: `name`, `wiring`, `dut` at
    /// the root, `driver` in a device (contract change P2-C, ADR 0057).
    LocalKeyNotAllowed,
    /// A device of a bench's local layer that the shared layer does not declare (P2-C).
    LocalDeviceUnknown,
    /// The answer of a decoder of contract change P2-C before its package fills it (the suite
    /// file, `hbs_bench.md` 34.1; package LB-N filled the local layer's). Its range is `0..0`.
    /// Package SUITE-N1 removes it with the last skeleton.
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
            BenchKind::FeaturesDropped => "features-dropped",
            BenchKind::VersionInvalid => "version-invalid",
            BenchKind::KeyConflict => "key-conflict",
            BenchKind::UnitInManifest => "unit-in-manifest",
            BenchKind::WordUnknown => "word-unknown",
            BenchKind::LocalKeyNotAllowed => "local-key-not-allowed",
            BenchKind::LocalDeviceUnknown => "local-device-unknown",
            BenchKind::NotInThisStage => "not-in-this-stage",
        }
    }

    /// Every kind is an error but the missing model, which is a warning: a profile without a
    /// model still decodes, and the pre-check warns about it (design 7).
    pub(crate) fn severity(self) -> Severity {
        match self {
            BenchKind::SimModelMissing => Severity::Warning,
            BenchKind::FeaturesDropped => Severity::Hint,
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
            | BenchKind::IdNamespace
            | BenchKind::FeaturesDropped
            | BenchKind::LocalDeviceUnknown => Layer::Binding,
            BenchKind::KeyUnknown
            | BenchKind::KeyMissing
            | BenchKind::ValueType
            | BenchKind::SchemaUnknown
            | BenchKind::DimensionMismatch
            | BenchKind::RailOrder
            | BenchKind::OperandNotAllowed
            | BenchKind::EffectMissing
            | BenchKind::SimModelMissing
            | BenchKind::MemberDuplicate
            | BenchKind::SafeOrderEmpty
            | BenchKind::ChainEmpty
            | BenchKind::LimitOrder
            | BenchKind::ValueOutOfRange
            | BenchKind::AddressRangeOrder
            | BenchKind::KeyConflict
            | BenchKind::UnitInManifest
            | BenchKind::WordUnknown
            | BenchKind::LocalKeyNotAllowed
            | BenchKind::NotInThisStage => Layer::Structure,
        }
    }

    /// The sentence a person reads. It is not part of the contract: nothing depends on it.
    pub(crate) fn phrase(self) -> hbs_schema::language::Phrase {
        use hbs_schema::language::Phrase;
        match self {
            BenchKind::KeyUnknown => Phrase::new(
                "Unknown key at this location.",
                "이 자리의 스키마가 모르는 키다",
            ),
            BenchKind::KeyMissing => Phrase::new("Missing required key.", "필수 키가 없다"),
            BenchKind::ValueType => Phrase::new(
                "Invalid value type for this key.",
                "이 키가 받는 종류의 값이 아니다",
            ),
            BenchKind::SchemaUnknown => Phrase::new(
                "Unknown schema version. Supported version: 1.",
                "이 판이 모르는 스키마 번호다. 아는 번호는 1이다",
            ),
            BenchKind::NameInvalid => Phrase::new("Invalid name.", "이름의 꼴이 아니다"),
            BenchKind::NameMismatch => Phrase::new(
                "The name differs from the file or folder name.",
                "이름이 파일이나 폴더의 이름과 다르다",
            ),
            BenchKind::UnitMissing => {
                Phrase::new("The quantity requires a unit.", "양에 단위가 없다")
            }
            BenchKind::UnitUnknown => Phrase::new("Unknown unit.", "단위 표에 없는 단위다"),
            BenchKind::DimensionMismatch => Phrase::new(
                "The quantity has the wrong dimension for this key.",
                "이 키가 받는 차원의 양이 아니다",
            ),
            BenchKind::RailUnknown => Phrase::new(
                "The profile does not declare this rail.",
                "이 프로필에 그 이름의 레일이 없다",
            ),
            BenchKind::RailOrder => Phrase::new(
                "Rail voltage must satisfy min <= nominal <= max.",
                "레일의 전압이 `min <= nominal <= max`가 아니다",
            ),
            BenchKind::ConditionInvalid => {
                Phrase::new("Invalid condition syntax.", "조건 문법에 맞지 않는다")
            }
            BenchKind::OperandNotAllowed => Phrase::new(
                "The left operand must be role.reading or role.reading.field.",
                "이 자리의 조건은 왼쪽에 `역할.읽기[.필드]`만 받는다",
            ),
            BenchKind::EffectMissing => Phrase::new("Missing effect.", "효과가 없다"),
            BenchKind::SimModelMissing => Phrase::new(
                "DUT model missing. The profile does not declare sim.",
                "DUT 모델 없음: 프로필에 `sim`이 없다",
            ),
            BenchKind::MemberDuplicate => Phrase::new(
                "This name must occur only once.",
                "한 번만 적어야 하는 이름이 두 번 있다",
            ),
            BenchKind::RoleUnknown => Phrase::new(
                "The profile does not declare this role.",
                "프로필에 그 이름의 역할이 없다",
            ),
            BenchKind::SafeOrderEmpty => Phrase::new(
                "The safe_order list is empty. Omit the key for an unspecified order.",
                "`safe_order`가 비어 있다. 순서를 정하지 않으려면 키를 쓰지 않는다",
            ),
            BenchKind::LimitUnknown => Phrase::new(
                "The profile does not declare this limit.",
                "프로필에 그 이름의 한계가 없다",
            ),
            BenchKind::LimitBindingConflict => Phrase::new(
                "Two bindings select the same type of limit.",
                "한계 종류 하나를 두 곳에서 묶는다",
            ),
            BenchKind::LimitOrder => Phrase::new(
                "The minimum exceeds the maximum.",
                "한계의 `min`이 `max`보다 크다",
            ),
            BenchKind::ExtendsInvalid => Phrase::new(
                "An inherited profile key is incompatible with this profile.",
                "물려받은 프로필의 키가 이 프로필에서 맞지 않는다",
            ),
            BenchKind::ExtendsNeedsChain => Phrase::new(
                "Read a profile with extends together with its inheritance chain.",
                "`extends`가 있는 프로필은 물려받는 사슬과 함께 읽어야 한다",
            ),
            BenchKind::ChainEmpty => Phrase::new(
                "The profile chain contains no layers.",
                "풀 프로필 사슬이 비어 있다: 층이 하나도 없다",
            ),
            BenchKind::ValueOutOfRange => Phrase::new(
                "The value is outside the range for this key.",
                "이 키가 받는 범위 밖의 값이다",
            ),
            BenchKind::DigestInvalid => Phrase::new(
                "Expected sha256: followed by 64 lowercase hexadecimal digits.",
                "다이제스트의 꼴(`sha256:`과 소문자 16진수 64자)이 아니다",
            ),
            BenchKind::AddressRangeInvalid => Phrase::new(
                "Expected an address range of the form 0x<hex> .. 0x<hex>.",
                "주소 범위의 꼴(`0x<16진수> .. 0x<16진수>`)이 아니다",
            ),
            BenchKind::AddressRangeOrder => Phrase::new(
                "The start of the address range exceeds its end.",
                "주소 범위의 처음이 끝보다 크다",
            ),
            BenchKind::AddressInvalid => Phrase::new(
                "Expected an address of the form <transport>:<address>.",
                "주소의 꼴(`<전송>:<나머지>`)이 아니다",
            ),
            BenchKind::WireInvalid => Phrase::new(
                "Expected instance[.endpoint][.channel].",
                "배선의 꼴(`인스턴스[.끝점][.채널]`)이 아니다",
            ),
            BenchKind::PathForm => Phrase::new(
                "Expected a relative path inside the pack using forward slashes.",
                "팩 폴더 안에서 `/`로 나눈 상대 경로가 아니다",
            ),
            BenchKind::FileNotListed => Phrase::new(
                "The file is absent from files.",
                "`files`에 나열되지 않은 파일이다",
            ),
            BenchKind::IdNamespace => Phrase::new(
                "The ID must start with the pack ID's first component.",
                "팩 id의 첫 마디로 시작하지 않는 id다",
            ),
            BenchKind::FeaturesDropped => Phrase::new(
                "This layer's features leave out inherited features.",
                "이 층의 features가 물려받은 기능을 뺀다",
            ),
            BenchKind::VersionInvalid => Phrase::new(
                "Unsupported version or version range syntax.",
                "이 판이 읽는 버전이나 버전 범위의 꼴이 아니다",
            ),
            BenchKind::KeyConflict => Phrase::new(
                "These keys are mutually exclusive.",
                "둘 가운데 하나만 쓸 수 있는 키가 둘 다 있다",
            ),
            BenchKind::UnitInManifest => Phrase::new(
                "Declare pack units in the type file. The manifest does not accept [[unit]].",
                "2단계에는 팩 단위를 타입 파일에 선언한다. 매니페스트의 `[[unit]]`은 받지 않는다",
            ),
            BenchKind::WordUnknown => Phrase::new(
                "This value is not a recognized word for the key.",
                "이 키가 받는 낱말이 아니다",
            ),
            BenchKind::LocalKeyNotAllowed => Phrase::new(
                "The local layer cannot set this key. The shared bench file owns it.",
                "로컬 층은 이 키를 쓸 수 없다. 공용 벤치 파일의 키다",
            ),
            BenchKind::LocalDeviceUnknown => Phrase::new(
                "The shared bench file declares no device of this name.",
                "공용 벤치 파일에 그 이름의 장비가 없다",
            ),
            BenchKind::NotInThisStage => Phrase::new(
                "Not in this stage: the contract is merged and its package has not filled it.",
                "이 단계에 없음: 계약은 병합되었고 구현 꾸러미가 아직 채우지 않았다",
            ),
        }
    }
}
