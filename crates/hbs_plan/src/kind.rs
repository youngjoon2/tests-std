//! The fixed names of the findings of the binding layer, their severities, and the findings the
//! binding of one file collects.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, LimitNote, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the binding layer. [`PlanKind::as_str`] is the fixed name that a
/// [`Diagnostic`] of this crate carries in its `kind`. Severity, layer and range of each kind
/// are in the description document (section 4.12). Diagnostics of the script keep their own
/// kinds; a spelling both crates use is told apart by its layer (section 4.12).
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
    /// A `needs` group the type does not have, the DUT role does not need, or a member of such
    /// a group used on the role.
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
    /// `==` or `!=` on a quantity without a tolerance.
    EqNeedsTolerance,
    /// Warning: an `always` or a `never` in a window without a delay under an action judges
    /// from the send instant.
    WindowFromSend,
    /// A duration that is not a whole number of nanoseconds.
    DurationNotWholeNs,
    /// Valid HBT 1 that this plan does not hold: a code command (stage 5, contract 39), which is
    /// the source `call ...` of a condition or a `let`.
    NotSupportedYet,
    /// An event read outside a window (`expect`, `let`).
    NeedsWindow,
    /// A condition without a test ("it occurs") on a level.
    OccursNeedsEvent,
    /// `wait until` on an event.
    WaitUntilEvent,
    /// `for D` on an event.
    HoldOnEvent,
    /// `always` on an event, in a window or as `watch always`: an event is an instant, so
    /// whether it holds through the whole span cannot be judged.
    AlwaysOnEvent,
    /// Warning: a level compared by a range or an order in a window without `for`.
    NeedsHold,
    /// An ordered comparison or a range on a word, a text or a `bool`.
    OrderOnWord,
    /// A second `let` of one name in one scope.
    LetDuplicate,
    /// A `$name` that names no `param`, loop variable or `let`.
    RefUnknown,
    /// A `$name` whose value's type does not fit the place.
    RefType,
    /// A value outside the declared range of a parameter.
    RangeExceeded,
    /// A path written as a `"..."` string.
    PathNeedsRaw,
    /// A `$dut.<path>` that a profile of the run or of a `duts` line does not hold. Carries the
    /// profile.
    DutValueMissing,
    /// A `duts` name for which the caller supplied no profile.
    DutProfileUnknown,
    /// A `duts` name whose profile the loader could not read or resolve.
    DutProfileUnreadable,
    /// A `needs` feature no profile of the test declares.
    FeatureMissing,
    /// An `import` whose file is missing or is not text.
    ImportMissing,
    /// An `import` whose path differs from the name on disk in letter case.
    ImportCase,
    /// An `import` whose written path is not a relative path with `/`.
    ImportPath,
    /// An `import` whose file could not be read.
    ImportUnreadable,
    /// Files that import each other.
    ImportCycle,
    /// Two visible groups of one name.
    GroupDuplicate,
    /// A group that calls itself through its calls.
    GroupRecursion,
    /// Group calls deeper than `hbs_catalog::MAX_CALL_DEPTH`, or more nodes than
    /// `MAX_PLAN_NODES`.
    ExpansionLimit,
    /// A `call` whose expanded lines have an error or an unresolved name.
    CallHasErrors,
    /// A group with a `step` called inside a `step`.
    StepInStep,
    /// A `repeat` count above `MAX_REPEAT`, loops deeper than `MAX_LOOP_DEPTH`, or more `for
    /// each` values than `MAX_EACH_VALUES`.
    RepeatLimit,
    /// One role bound to two types or two safe positions by two test files of one run.
    RoleConflict,
    /// Warning: a line that energizes without an earlier setting of the role.
    EnergizeUnset,
    /// Warning: a window shorter than the declared latency or the effective poll period.
    WindowTooShort,
    /// Warning: a holding or a handle left at the end of its scope; the engine releases it.
    LeftHeld,
    /// `stop` or `attach` of a handle no `start` holds.
    StopWithoutStart,
    /// A `start` of a handle that is held already.
    StartDuplicate,
    /// An `unguarded` verb the profile's `allow_unguarded` does not list.
    UnguardedNotAllowed,
    /// Hint: a vendor action.
    VendorAction,
    /// Warning: a `never` after a stimulus the declarations cannot confirm.
    StimulusUnconfirmed,
    /// The role's `safe` word is no position of its type.
    SafeWordUnknown,
    /// The role names no `safe` word where its type has positions and no default.
    SafeWordMissing,
    /// The profile's `safe_order` names a role the profile does not have.
    SafeOrderUnknown,
    /// Warning: the profile's `safe_order` leaves out a role of the run.
    SafeOrderIncomplete,
    /// The script's line ids are not of the given document.
    SourceMismatch,
    /// Two temperatures of different scales meet (a value and a limit).
    TemperatureScales,
    /// A ratio tolerance on a temperature.
    RatioOfTemperature,
    /// A tolerance below zero.
    ToleranceBelowZero,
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
            PlanKind::DurationNotWholeNs => "duration-not-whole-ns",
            PlanKind::NotSupportedYet => "not-supported-yet",
            PlanKind::NeedsWindow => "needs-window",
            PlanKind::OccursNeedsEvent => "occurs-needs-event",
            PlanKind::WaitUntilEvent => "wait-until-event",
            PlanKind::HoldOnEvent => "hold-on-event",
            PlanKind::AlwaysOnEvent => "always-on-event",
            PlanKind::NeedsHold => "needs-hold",
            PlanKind::OrderOnWord => "order-on-word",
            PlanKind::LetDuplicate => "let-duplicate",
            PlanKind::RefUnknown => "ref-unknown",
            PlanKind::RefType => "ref-type",
            PlanKind::RangeExceeded => "range-exceeded",
            PlanKind::PathNeedsRaw => "path-needs-raw",
            PlanKind::DutValueMissing => "dut-value-missing",
            PlanKind::DutProfileUnknown => "dut-profile-unknown",
            PlanKind::DutProfileUnreadable => "dut-profile-unreadable",
            PlanKind::FeatureMissing => "feature-missing",
            PlanKind::ImportMissing => "import-missing",
            PlanKind::ImportCase => "import-case",
            PlanKind::ImportPath => "import-path",
            PlanKind::ImportUnreadable => "import-unreadable",
            PlanKind::ImportCycle => "import-cycle",
            PlanKind::GroupDuplicate => "group-duplicate",
            PlanKind::GroupRecursion => "group-recursion",
            PlanKind::ExpansionLimit => "expansion-limit",
            PlanKind::CallHasErrors => "call-has-errors",
            PlanKind::StepInStep => "step-in-step",
            PlanKind::RepeatLimit => "repeat-limit",
            PlanKind::RoleConflict => "role-conflict",
            PlanKind::EnergizeUnset => "energize-unset",
            PlanKind::WindowTooShort => "window-too-short",
            PlanKind::LeftHeld => "left-held",
            PlanKind::StopWithoutStart => "stop-without-start",
            PlanKind::StartDuplicate => "start-duplicate",
            PlanKind::UnguardedNotAllowed => "unguarded-not-allowed",
            PlanKind::VendorAction => "vendor-action",
            PlanKind::StimulusUnconfirmed => "stimulus-unconfirmed",
            PlanKind::SafeWordUnknown => "safe-word-unknown",
            PlanKind::SafeWordMissing => "safe-word-missing",
            PlanKind::SafeOrderUnknown => "safe-order-unknown",
            PlanKind::SafeOrderIncomplete => "safe-order-incomplete",
            PlanKind::SourceMismatch => "source-mismatch",
            PlanKind::TemperatureScales => "temperature-scales",
            PlanKind::RatioOfTemperature => "ratio-of-temperature",
            PlanKind::ToleranceBelowZero => "tolerance-below-zero",
        }
    }

    /// The severity of the kind (description document, section 4.12): a name the registry or
    /// the type does not resolve is unresolved; the send-instant window, a level without a
    /// hold, an unset energize, a short window, a holding left, an unconfirmed stimulus and an
    /// incomplete safe order are warnings; a vendor action is a hint; the rest are errors.
    pub fn severity(self) -> Severity {
        match self {
            PlanKind::Unresolved | PlanKind::TypeAmbiguous => Severity::Unresolved,
            PlanKind::WindowFromSend
            | PlanKind::NeedsHold
            | PlanKind::EnergizeUnset
            | PlanKind::WindowTooShort
            | PlanKind::LeftHeld
            | PlanKind::StimulusUnconfirmed
            | PlanKind::SafeOrderIncomplete => Severity::Warning,
            PlanKind::VendorAction => Severity::Hint,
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
            | PlanKind::DurationNotWholeNs
            | PlanKind::NotSupportedYet
            | PlanKind::NeedsWindow
            | PlanKind::OccursNeedsEvent
            | PlanKind::WaitUntilEvent
            | PlanKind::HoldOnEvent
            | PlanKind::AlwaysOnEvent
            | PlanKind::OrderOnWord
            | PlanKind::LetDuplicate
            | PlanKind::RefUnknown
            | PlanKind::RefType
            | PlanKind::RangeExceeded
            | PlanKind::PathNeedsRaw
            | PlanKind::DutValueMissing
            | PlanKind::DutProfileUnknown
            | PlanKind::DutProfileUnreadable
            | PlanKind::FeatureMissing
            | PlanKind::ImportMissing
            | PlanKind::ImportCase
            | PlanKind::ImportPath
            | PlanKind::ImportUnreadable
            | PlanKind::ImportCycle
            | PlanKind::GroupDuplicate
            | PlanKind::GroupRecursion
            | PlanKind::ExpansionLimit
            | PlanKind::CallHasErrors
            | PlanKind::StepInStep
            | PlanKind::RepeatLimit
            | PlanKind::RoleConflict
            | PlanKind::StopWithoutStart
            | PlanKind::StartDuplicate
            | PlanKind::UnguardedNotAllowed
            | PlanKind::SafeWordUnknown
            | PlanKind::SafeWordMissing
            | PlanKind::SafeOrderUnknown
            | PlanKind::SourceMismatch
            | PlanKind::TemperatureScales
            | PlanKind::RatioOfTemperature
            | PlanKind::ToleranceBelowZero => Severity::Error,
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
            PlanKind::GroupMissing => "타입이나 DUT 역할에 이 그룹이 없다",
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
            PlanKind::WindowFromSend => {
                "지연 없는 창의 `always`와 `never`는 요청을 보낸 순간부터 판정한다"
            }
            PlanKind::DurationNotWholeNs => "시간이 ns의 정수배가 아니다",
            PlanKind::NotSupportedYet => {
                "HBT 1의 꼴이지만 이 단계의 계획이 담지 않는다: 코드 명령은 5단계에 온다"
            }
            PlanKind::NeedsWindow => "사건이다. 원인이 된 명령 아래의 `within`에 써라",
            PlanKind::OccursNeedsEvent => "레벨은 일어나지 않는다. 비교나 범위를 써라",
            PlanKind::WaitUntilEvent => {
                "`wait until`은 레벨에만 쓴다. 사건은 원인이 된 명령 아래의 `within`에 써라"
            }
            PlanKind::HoldOnEvent => "사건에는 `for`로 머무름을 보지 않는다",
            PlanKind::AlwaysOnEvent => {
                "`always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다"
            }
            PlanKind::NeedsHold => {
                "레벨이다. 범위를 한 번 스치기만 해도 통과한다. `expect … for`나 `always`를 써라"
            }
            PlanKind::OrderOnWord => "낱말, 글, 참거짓에는 순서 비교와 범위를 쓰지 않는다",
            PlanKind::LetDuplicate => "이 범위에 같은 이름의 `let`이 앞에 이미 있다",
            PlanKind::RefUnknown => "`param`, 반복 변수, `let` 가운데 이 이름이 없다",
            PlanKind::RefType => "이 이름의 값의 타입이 이 자리에 맞지 않는다",
            PlanKind::RangeExceeded => "선언한 범위 밖의 값이다",
            PlanKind::PathNeedsRaw => "경로는 작은따옴표로 쓴다",
            PlanKind::DutValueMissing => "이 DUT 프로필에 이 값이 없다",
            PlanKind::DutProfileUnknown => "이 이름의 DUT 프로필을 받지 못했다",
            PlanKind::DutProfileUnreadable => "이 DUT 프로필을 읽지 못했다",
            PlanKind::FeatureMissing => "이 테스트의 어느 프로필도 이 기능을 선언하지 않았다",
            PlanKind::ImportMissing => "들여올 파일이 없거나 글이 아니다",
            PlanKind::ImportCase => "경로의 대소문자가 디스크의 이름과 다르다",
            PlanKind::ImportPath => "경로는 `/`로 나눈 상대 경로로 쓴다",
            PlanKind::ImportUnreadable => "들여올 파일을 읽지 못했다",
            PlanKind::ImportCycle => "파일들이 서로 들여온다",
            PlanKind::GroupDuplicate => "같은 이름의 그룹이 둘 보인다",
            PlanKind::GroupRecursion => "그룹이 자기를 부른다",
            PlanKind::ExpansionLimit => "그룹 호출이 너무 깊거나 펼친 계획이 너무 크다",
            PlanKind::CallHasErrors => "부른 그룹의 줄에 오류가 있다",
            PlanKind::StepInStep => "`step`이 든 그룹은 `step` 밖에서만 부른다",
            PlanKind::RepeatLimit => "반복의 횟수, 깊이, 값의 수가 상한을 넘는다",
            PlanKind::RoleConflict => "두 테스트 파일이 이 역할을 서로 다르게 묶는다",
            PlanKind::EnergizeUnset => "설정 없이 전원을 넣는다",
            PlanKind::WindowTooShort => "창이 선언한 지연이나 실제 폴 주기보다 짧다",
            PlanKind::LeftHeld => "범위 끝에 잡힌 채 남는다. 엔진이 놓고 경고로 기록한다",
            PlanKind::StopWithoutStart => "이 핸들을 잡은 `start`가 없다",
            PlanKind::StartDuplicate => "이 핸들은 이미 잡혀 있다",
            PlanKind::UnguardedNotAllowed => "DUT 프로필의 `allow_unguarded`에 없는 동작이다",
            PlanKind::VendorAction => "벤더 동작이다",
            PlanKind::StimulusUnconfirmed => {
                "확인되지 않는 자극 뒤의 `never`다. 통과하면 자극 미확인이 붙는다"
            }
            PlanKind::SafeWordUnknown => "역할의 안전 위치가 타입에 없다",
            PlanKind::SafeWordMissing => "역할이 안전 위치를 고르지 않았고 타입에 기본값이 없다",
            PlanKind::SafeOrderUnknown => "`safe_order`가 프로필에 없는 역할을 든다",
            PlanKind::SafeOrderIncomplete => "`safe_order`가 실행의 역할을 빠뜨렸다",
            PlanKind::SourceMismatch => "스크립트가 이 문서에서 오지 않았다",
            PlanKind::TemperatureScales => "눈금이 다른 두 온도는 견주지 않는다",
            PlanKind::RatioOfTemperature => "온도에는 비율 허용 오차를 쓰지 않는다",
            PlanKind::ToleranceBelowZero => "허용 오차가 0보다 작다",
        }
    }
}

/// The findings of a binding, each with the input file whose document its range is of, in the
/// order they were made.
#[derive(Default)]
pub(crate) struct Findings {
    found: Vec<(usize, Diagnostic)>,
}

impl Findings {
    /// A finding of `kind` on `range` of file `file`, without data.
    pub(crate) fn report(&mut self, file: usize, kind: PlanKind, range: ByteRange) {
        self.found
            .push((file, finding(kind, range, DiagnosticData::None)));
    }

    /// A finding of `kind` on `range` of file `file`, with `data`.
    pub(crate) fn report_with(
        &mut self,
        file: usize,
        kind: PlanKind,
        range: ByteRange,
        data: DiagnosticData,
    ) {
        self.found.push((file, finding(kind, range, data)));
    }

    /// The error `limit-exceeded` on the value at `range` of file `file`, with its note.
    pub(crate) fn limit_exceeded(&mut self, file: usize, range: ByteRange, note: LimitNote) {
        self.found.push((
            file,
            finding(PlanKind::LimitExceeded, range, DiagnosticData::Limit(note)),
        ));
    }

    /// A finding of `kind` on `range` of file `file`, with `data` and the sentence `message`
    /// in place of the kind's own.
    pub(crate) fn report_message(
        &mut self,
        file: usize,
        kind: PlanKind,
        range: ByteRange,
        data: DiagnosticData,
        message: String,
    ) {
        let mut diagnostic = finding(kind, range, data);
        diagnostic.message = message;
        self.found.push((file, diagnostic));
    }

    /// Replaces the sentence of the finding made at `mark` (a [`Findings::mark`] taken just
    /// before it was made).
    pub(crate) fn reword(&mut self, mark: usize, message: String) {
        if let Some((_, diagnostic)) = self.found.get_mut(mark) {
            diagnostic.message = message;
        }
    }

    /// A diagnostic made elsewhere, as it is.
    pub(crate) fn push(&mut self, file: usize, diagnostic: Diagnostic) {
        self.found.push((file, diagnostic));
    }

    /// How many findings were made so far: a mark to look back from.
    pub(crate) fn mark(&self) -> usize {
        self.found.len()
    }

    /// Whether a finding made since `mark` stops a plan (an error or an unresolved name).
    pub(crate) fn refusing_since(&self, mark: usize) -> bool {
        self.found.get(mark..).is_some_and(|made| {
            made.iter().any(|(_, diagnostic)| {
                matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
            })
        })
    }

    /// The findings made since `mark`, taken out.
    pub(crate) fn split_off(&mut self, mark: usize) -> Vec<(usize, Diagnostic)> {
        if mark >= self.found.len() {
            return Vec::new();
        }
        self.found.split_off(mark)
    }

    /// Puts back findings taken out with [`Findings::split_off`].
    pub(crate) fn extend(&mut self, made: Vec<(usize, Diagnostic)>) {
        self.found.extend(made);
    }

    /// The findings, in the order they were made.
    pub(crate) fn into_vec(self) -> Vec<(usize, Diagnostic)> {
        self.found
    }
}

/// A diagnostic of the binding layer: its kind's severity, with this data.
pub(crate) fn finding(kind: PlanKind, range: ByteRange, data: DiagnosticData) -> Diagnostic {
    Diagnostic {
        severity: kind.severity(),
        layer: Layer::Binding,
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.message().to_owned(),
        data,
    }
}
