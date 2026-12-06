//! The fixed names of the findings of the binding layer, their severities, and the findings the
//! binding of one file collects.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, LimitNote, Severity};
use hbs_text::ByteRange;

/// Declares the kinds: the enum with its variants in order, `ALL` with every kind in that order,
/// and `as_str` with each kind's fixed name. A kind is added in this one place, so the list of
/// every kind cannot leave it out (package BB3-FIX-PROP).
macro_rules! kinds {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident => $spelling:literal, )+
        }
    ) => {
        $(#[$meta])*
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every kind of the crate, each once, in declaration order. A list of the kinds
            /// kept elsewhere (a test's own list) is checked against this one.
            pub const ALL: &[$name] = &[$($name::$variant,)+];

            /// The fixed name of the kind.
            pub fn as_str(&self) -> &'static str {
                match self {
                    $($name::$variant => $spelling,)+
                }
            }
        }
    };
}

kinds! {
    /// A kind of finding of the binding layer. [`PlanKind::as_str`] is the fixed name that a
    /// [`Diagnostic`] of this crate carries in its `kind`. Severity, layer and range of each kind
    /// are in the description document (section 4.12). Diagnostics of the script keep their own
    /// kinds; a spelling both crates use is told apart by its layer (section 4.12).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PlanKind {
        /// A `uses` line names a role the DUT profile does not declare.
        RoleUndeclared => "role-undeclared",
        /// The DUT profile gives the role another type than the `uses` line.
        RoleTypeMismatch => "role-type-mismatch",
        /// A second `uses` line for a role of the file.
        RoleDuplicate => "role-duplicate",
        /// An action or a condition names a role no `uses` line of the file declares.
        RoleUnknown => "role-unknown",
        /// A type, verb or reading the registry or the type does not have.
        Unresolved => "unresolved",
        /// A bare type name that two majors of the registry have.
        TypeAmbiguous => "type-ambiguous",
        /// A `needs` group the type does not have, the DUT role does not need, or a member of such
        /// a group used on the role.
        GroupMissing => "group-missing",
        /// A primary (unnamed) value where the verb declares no primary parameter.
        PrimaryUndeclared => "primary-undeclared",
        /// A named argument the verb does not declare.
        ArgUnknown => "arg-unknown",
        /// A required argument the line does not give.
        ArgMissing => "arg-missing",
        /// An argument the line gives twice.
        ArgDuplicate => "arg-duplicate",
        /// A number without a unit where a quantity is declared.
        UnitMissing => "unit-missing",
        /// A unit word the unit table does not have.
        UnitUnknown => "unit-unknown",
        /// A quantity of another dimension than the declared one.
        DimensionMismatch => "dimension-mismatch",
        /// A value that does not fit the declared value type.
        ValueType => "value-type",
        /// A limit-bound value outside the role's binding. Carries its limit note.
        LimitExceeded => "limit-exceeded",
        /// A limit-bound value below zero.
        LimitNegative => "limit-negative",
        /// A limit kind the role has no binding for.
        LimitUnbound => "limit-unbound",
        /// A field the reading does not have.
        FieldUnknown => "field-unknown",
        /// A left operand of a form the `.hbt` context does not take (a bare name).
        OperandNotAllowed => "operand-not-allowed",
        /// `==` or `!=` on a quantity without a tolerance.
        EqNeedsTolerance => "eq-needs-tolerance",
        /// Warning: an `always` or a `never` in a window without a delay under an action judges
        /// from the send instant.
        WindowFromSend => "window-from-send",
        /// A duration that is not a whole number of nanoseconds.
        DurationNotWholeNs => "duration-not-whole-ns",
        /// No single declared value can be bound at this call site.
        CallOutputUnavailable => "call-output-unavailable",
        /// An event read outside a window (`expect`, `let`).
        NeedsWindow => "needs-window",
        /// A condition without a test ("it occurs") on a level.
        OccursNeedsEvent => "occurs-needs-event",
        /// `wait until` on an event.
        WaitUntilEvent => "wait-until-event",
        /// `for D` on an event.
        HoldOnEvent => "hold-on-event",
        /// `always` on an event, in a window or as `watch always`: an event is an instant, so
        /// whether it holds through the whole span cannot be judged.
        AlwaysOnEvent => "always-on-event",
        /// Warning: a level compared by a range or an order in a window without `for`.
        NeedsHold => "needs-hold",
        /// An ordered comparison or a range on a value that has no order: anything but a quantity,
        /// an integer or an address (a word, a text, a `bool`, bytes, a path, a role, a unit).
        OrderOnWord => "order-on-word",
        /// A second `let` of one name in one scope.
        LetDuplicate => "let-duplicate",
        /// A `$name` that names no `param`, loop variable or `let`.
        RefUnknown => "ref-unknown",
        /// A `$name` whose value's type does not fit the place.
        RefType => "ref-type",
        /// A value outside the declared range of a parameter.
        RangeExceeded => "range-exceeded",
        /// A path written as a `"..."` string.
        PathNeedsRaw => "path-needs-raw",
        /// A `$dut.<path>` that a profile of the run or of a `duts` line does not hold. Carries the
        /// profile.
        DutValueMissing => "dut-value-missing",
        /// A `duts` name for which the caller supplied no profile: no profile of that name is
        /// there (judgment D-21: a warning; the test runs on the other profiles).
        DutProfileUnknown => "dut-profile-unknown",
        /// A `duts` name whose profile the loader could not read or resolve (judgment D-21: a
        /// warning with the loader's reason).
        DutProfileUnreadable => "dut-profile-unreadable",
        /// A `needs` feature no profile of the test declares.
        FeatureMissing => "feature-missing",
        /// An `import` whose file is missing or is not text.
        ImportMissing => "import-missing",
        /// An `import` whose path differs from the name on disk in letter case.
        ImportCase => "import-case",
        /// An `import` whose written path is not a relative path with `/`.
        ImportPath => "import-path",
        /// An `import` whose file could not be read.
        ImportUnreadable => "import-unreadable",
        /// Files that import each other.
        ImportCycle => "import-cycle",
        /// Two visible groups of one name.
        GroupDuplicate => "group-duplicate",
        /// A group that calls itself through its calls.
        GroupRecursion => "group-recursion",
        /// Group calls deeper than `hbs_catalog::MAX_CALL_DEPTH`, or more nodes than
        /// `MAX_PLAN_NODES`.
        ExpansionLimit => "expansion-limit",
        /// A `call` whose expanded lines have an error or an unresolved name.
        CallHasErrors => "call-has-errors",
        /// A group with a `step` called inside a `step`.
        StepInStep => "step-in-step",
        /// A `repeat` count above `MAX_REPEAT`, loops deeper than `MAX_LOOP_DEPTH`, or more `for
        /// each` values than `MAX_EACH_VALUES`.
        RepeatLimit => "repeat-limit",
        /// One role bound to two types or two safe positions by two test files of one run.
        RoleConflict => "role-conflict",
        /// Warning: a line that energizes without an earlier setting of the role.
        EnergizeUnset => "energize-unset",
        /// Warning: a window shorter than the declared latency or the effective poll period.
        WindowTooShort => "window-too-short",
        /// Warning: a holding or a handle left at the end of its scope; the engine releases it.
        LeftHeld => "left-held",
        /// `stop` or `attach` of a handle no `start` holds.
        StopWithoutStart => "stop-without-start",
        /// A `start` of a handle that is held already.
        StartDuplicate => "start-duplicate",
        /// An `unguarded` verb the profile's `allow_unguarded` does not list.
        UnguardedNotAllowed => "unguarded-not-allowed",
        /// Hint: a vendor action.
        VendorAction => "vendor-action",
        /// Warning: a `never` after a stimulus the declarations cannot confirm.
        StimulusUnconfirmed => "stimulus-unconfirmed",
        /// The role's `safe` word is no position of its type.
        SafeWordUnknown => "safe-word-unknown",
        /// The role names no `safe` word where its type has positions and no default.
        SafeWordMissing => "safe-word-missing",
        /// The profile's `safe_order` names a role the profile does not have.
        SafeOrderUnknown => "safe-order-unknown",
        /// Warning: the profile's `safe_order` leaves out a role of the run.
        SafeOrderIncomplete => "safe-order-incomplete",
        /// The script's line ids are not of the given document.
        SourceMismatch => "source-mismatch",
        /// Two temperatures of different scales meet (a value and a limit).
        TemperatureScales => "temperature-scales",
        /// A ratio tolerance on a temperature.
        RatioOfTemperature => "ratio-of-temperature",
        /// A tolerance below zero.
        ToleranceBelowZero => "tolerance-below-zero",
        /// The title of a test is the `id` of another test of the file: `--test` with that name
        /// would not tell the two apart (D-16).
        TestNameAmbiguous => "test-name-ambiguous",
        /// A window `within D .. T` whose start `D` is later than its end `T`.
        WindowReversed => "window-reversed",
        /// GEN-R-19: a test whose run writes more record lines than a record holds, counted from
        /// its plan as a lower bound ([`warn_record_lines`](crate::warn_record_lines)).
        RecordLinesExceeded => "record-lines-exceeded",
        /// FR judgment D-4: a `$name` or a `call` as the source of a line that reads its source
        /// over time (a line of a window, a `wait until`, a `watch`). A name holds one value for
        /// the run and a code command's output has no sample instants; design 6.4 to 6.6 give such
        /// a line no meaning, so the plan refuses it rather than the engine.
        SourceNotSampled => "source-not-sampled",
        /// The `pattern` input of a derived reading the extractor `number` reads is not a pattern
        /// (`{}` exactly once, `hbs_catalog::extract`), or is not known when the plan is made (a
        /// `$name`). The engine takes values out of the reading's items by that pattern (FX-ENG3).
        PatternInvalid => "pattern-invalid",
        /// Package FX-ASK1: an `ask` line in the body of a test with a `watch` line, or a `call` of
        /// a group whose first person line is an `ask` there. A watch is armed through the body
        /// (design 6.6) and a person's answer may take until the pause limit.
        AskWhileWatching => "ask-while-watching",
        /// The same for an `operator` line.
        OperatorWhileWatching => "operator-while-watching",
        /// ADR 0056: an `unconverted` line of a CSV draft, anywhere in the test file. Its row
        /// did not convert; while one is left no plan of the file runs, on any target.
        UnconvertedLine => "unconverted-line",
        /// ADR 0058: a `test` line of a run suite's scope file, which holds `uses`, `import`,
        /// groups and the file-level `setup` and `teardown` only. On the line's keyword `test`;
        /// of the structure layer.
        SuiteScopeTest => "suite-scope-test",
        /// ADR 0058: an entry of a run suite whose selection chooses no test of its file. On the
        /// entry's `file` value in the suite file; the file's setup and teardown do not run.
        SuiteEntryEmpty => "suite-entry-empty",
        /// ADR 0067: a `slot` whose known length is zero. On the length value.
        SlotLength => "slot-length",
        /// ADR 0067: the known durations of the `wait` lines at the top of a slot step add up to
        /// its known length or more: on a real clock the slot always overruns. On the length.
        SlotOverrun => "slot-overrun",
        /// ADR 0067: a `then` line whose key (role, reading, filter values) is not the key of its
        /// head line. On the `then` line's source.
        ThenOtherSource => "then-other-source",
        /// ADR 0067: an ordered expectation of a level reading. On the `then` line's source.
        ThenNeedsEvent => "then-needs-event",
        /// ADR 0067: an end read (`expect C at end`) of an event. On the line's source.
        AtEndNeedsLevel => "at-end-needs-level",
        /// ADR 0067: an `ask` line in a slot step, or a `call` there of a group whose first
        /// person line is an `ask`: a person's answer cannot keep the slot's time.
        AskInSlot => "ask-in-slot",
        /// The same for an `operator` line.
        OperatorInSlot => "operator-in-slot",
        /// ADR 0061: a handle name that is a role name of the file (in a group, a role parameter's
        /// name). On the handle name; the line holds no handle.
        HandleIsRole => "handle-is-role",
        /// ADR 0061: an `update` or a read of a stream's handle. On the handle name.
        HandleNotSession => "handle-not-session",
        /// ADR 0061: an `update` argument the session does not declare in `update`, or an update
        /// without an argument. On the argument name, else the handle name.
        UpdateNotAllowed => "update-not-allowed",
        /// ADR 0061: `h.state == finished` of a session that ends only by a stop. On the word.
        SessionNeverFinishes => "session-never-finishes",
        /// ADR 0061: a `start` that would hold more handles of one session declaration on one role
        /// than its `max_live`. On the handle name; the line holds no handle.
        SessionMaxLive => "session-max-live",
        /// ADR 0061, warning: an `attach` of a session that declares no artifact. On the handle.
        AttachNoArtifact => "attach-no-artifact",
        /// ADR 0061, warning: the estimate of a capture's items (its stream's `max_rate` times the
        /// sure time it is held) is above the line limit of an attachment. On the `start`'s handle.
        CaptureLinesExceeded => "capture-lines-exceeded",
        /// ADR 0062: a `secret` argument whose value is no secret. On the value.
        SecretLiteral => "secret-literal",
        /// ADR 0062: a secret or a sensitive value where a `secret` argument does not stand. On
        /// the value.
        SecretFlow => "secret-flow",
        /// ADR 0061: the table file of a `table` argument is not among the run's inputs. On the
        /// path value.
        TableFileMissing => "table-file-missing",
        /// ADR 0061: a table file whose header row, cells or row count do not fit the declared
        /// columns. On the path value.
        TableFileInvalid => "table-file-invalid",
        /// Contract change P3-C1, the stage refusal: a line that binds a session's `start`, an
        /// `update`, a handle read, an aggregate read, a secret or a table argument, which the
        /// engine (P3-N2) and the hosts (P3-N4, P3-N6) do not run yet. On the line; no plan with
        /// one starts. The package that runs it removes the kind.
        NotInThisStage => "not-in-this-stage",
    }
}

impl PlanKind {
    /// The severity of the kind (description document, section 4.12): a name the registry or
    /// the type does not resolve is unresolved; the send-instant window, a level without a
    /// hold, an unset energize, a short window, a holding left, an unconfirmed stimulus and an
    /// incomplete safe order are warnings; a vendor action is a hint; the rest are errors.
    pub fn severity(self) -> Severity {
        match self {
            PlanKind::Unresolved | PlanKind::TypeAmbiguous | PlanKind::UnconvertedLine => {
                Severity::Unresolved
            }
            PlanKind::WindowFromSend
            | PlanKind::NeedsHold
            | PlanKind::EnergizeUnset
            | PlanKind::WindowTooShort
            | PlanKind::LeftHeld
            | PlanKind::StimulusUnconfirmed
            | PlanKind::SafeOrderIncomplete
            | PlanKind::DutProfileUnknown
            | PlanKind::DutProfileUnreadable
            | PlanKind::RecordLinesExceeded
            | PlanKind::SuiteEntryEmpty
            | PlanKind::AttachNoArtifact
            | PlanKind::CaptureLinesExceeded => Severity::Warning,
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
            | PlanKind::CallOutputUnavailable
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
            | PlanKind::ToleranceBelowZero
            | PlanKind::TestNameAmbiguous
            | PlanKind::WindowReversed
            | PlanKind::SourceNotSampled
            | PlanKind::PatternInvalid
            | PlanKind::AskWhileWatching
            | PlanKind::OperatorWhileWatching
            | PlanKind::SuiteScopeTest
            | PlanKind::SlotLength
            | PlanKind::SlotOverrun
            | PlanKind::ThenOtherSource
            | PlanKind::ThenNeedsEvent
            | PlanKind::AtEndNeedsLevel
            | PlanKind::AskInSlot
            | PlanKind::OperatorInSlot
            | PlanKind::HandleIsRole
            | PlanKind::HandleNotSession
            | PlanKind::UpdateNotAllowed
            | PlanKind::SessionNeverFinishes
            | PlanKind::SessionMaxLive
            | PlanKind::SecretLiteral
            | PlanKind::SecretFlow
            | PlanKind::TableFileMissing
            | PlanKind::TableFileInvalid
            | PlanKind::NotInThisStage => Severity::Error,
        }
    }

    /// The layer of the kind (description document, section 4.12): the binding layer, but for
    /// `suite-scope-test`, which says what a run suite's scope file may hold (the structure
    /// layer, `hbs_plan.md` 「실행 묶음의 계획」).
    pub fn layer(self) -> Layer {
        match self {
            PlanKind::SuiteScopeTest => Layer::Structure,
            _ => Layer::Binding,
        }
    }

    /// The sentence a person reads. It is not part of the contract: nothing depends on it.
    pub(crate) fn phrase(self) -> hbs_schema::language::Phrase {
        use hbs_schema::language::Phrase;
        match self {
            PlanKind::RoleUndeclared => Phrase::new(
                "The DUT profile does not declare this role.",
                "DUT 프로필에 이 역할이 없다",
            ),
            PlanKind::RoleTypeMismatch => Phrase::new(
                "The role type differs from the DUT profile.",
                "DUT 프로필이 이 역할에 준 타입이 이 줄의 타입과 다르다",
            ),
            PlanKind::RoleDuplicate => Phrase::new(
                "A previous uses line already declares this role.",
                "이 역할의 `uses` 줄이 앞에 이미 있다",
            ),
            PlanKind::RoleUnknown => Phrase::new(
                "No uses line declares this role in this file.",
                "이 파일의 `uses` 줄이 이 역할을 선언하지 않았다",
            ),
            PlanKind::Unresolved => Phrase::new(
                "Unresolved. The registry or type does not declare this name. Execution is unavailable.",
                "풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다",
            ),
            PlanKind::TypeAmbiguous => Phrase::new(
                "Unresolved. The registry has multiple major versions of this type.",
                "풀리지 않음: 이 타입 이름의 major가 레지스트리에 둘 이상이다. 하나를 고르지 않았다",
            ),
            PlanKind::GroupMissing => Phrase::new(
                "The type or DUT role does not provide this group.",
                "타입이나 DUT 역할에 이 그룹이 없다",
            ),
            PlanKind::PrimaryUndeclared => Phrase::new(
                "The action does not declare a positional argument.",
                "이 동작은 이름 없는 맨 앞 인자를 선언하지 않았다",
            ),
            PlanKind::ArgUnknown => Phrase::new(
                "The action does not declare this argument.",
                "이 동작은 이 인자를 선언하지 않았다",
            ),
            PlanKind::ArgMissing => Phrase::new(
                "A required argument is missing.",
                "필수 인자가 없다. 아무것도 가정하지 않았다",
            ),
            PlanKind::ArgDuplicate => {
                Phrase::new("The argument occurs twice.", "같은 인자를 두 번 썼다")
            }
            PlanKind::UnitMissing => Phrase::new(
                "A quantity requires a unit.",
                "양이 들어갈 자리에 단위 없는 수를 썼다. 아무것도 가정하지 않았다",
            ),
            PlanKind::UnitUnknown => Phrase::new("Unknown unit.", "단위 표에 없는 단위다"),
            PlanKind::DimensionMismatch => Phrase::new(
                "The quantity has the wrong dimension.",
                "선언과 다른 차원의 양이다",
            ),
            PlanKind::ValueType => Phrase::new(
                "The value does not match its declared type or cannot be compared to its limit.",
                "선언한 값 타입에 맞지 않거나 한계와 견줄 수 없는 값이다",
            ),
            PlanKind::LimitExceeded => Phrase::new(
                "The value exceeds the role limit. The call is refused.",
                "역할의 한계 최대를 넘는 값이다. 깎아서 보내지 않는다",
            ),
            PlanKind::LimitNegative => Phrase::new(
                "A value subject to a limit is negative.",
                "한계에 묶인 값이 0보다 작다",
            ),
            PlanKind::LimitUnbound => Phrase::new(
                "The DUT profile does not bind this type of limit to this role.",
                "DUT 프로필이 이 역할에 이 한계 종류를 묶지 않았다. 기본값은 없다",
            ),
            PlanKind::FieldUnknown => Phrase::new(
                "The field is missing or the reading requires an explicit field.",
                "읽기에 이 필드가 없거나, 필드가 여럿인 읽기를 필드 없이 썼다",
            ),
            PlanKind::OperandNotAllowed => Phrase::new(
                "The left operand must be role.reading or role.reading.field.",
                "`.hbt` 조건의 왼쪽은 `역할.읽기[.필드]`다",
            ),
            PlanKind::EqNeedsTolerance => Phrase::new(
                "Quantity equality and inequality require a declared tolerance.",
                "양을 `==`나 `!=`로 견주려면 허용 오차가 있어야 한다",
            ),
            PlanKind::WindowFromSend => Phrase::new(
                "Without a delay, always and never observe from the instant the request is sent.",
                "지연 없는 창의 `always`와 `never`는 요청을 보낸 순간부터 판정한다",
            ),
            PlanKind::DurationNotWholeNs => Phrase::new(
                "The duration is not a whole number of nanoseconds.",
                "시간이 ns의 정수배가 아니다",
            ),
            PlanKind::CallOutputUnavailable => Phrase::new(
                "Cannot determine a single output for this call.",
                "이 호출에서 읽을 출력 하나를 결정할 수 없다",
            ),
            PlanKind::NeedsWindow => Phrase::new(
                "Use this event in a within window under the action that caused it.",
                "사건이다. 원인이 된 명령 아래의 `within`에 써라",
            ),
            PlanKind::OccursNeedsEvent => Phrase::new(
                "A level requires a comparison or range.",
                "레벨은 일어나지 않는다. 비교나 범위를 써라",
            ),
            PlanKind::WaitUntilEvent => Phrase::new(
                "Use wait until with a level. An event requires a within window under its cause.",
                "`wait until`은 레벨에만 쓴다. 사건은 원인이 된 명령 아래의 `within`에 써라",
            ),
            PlanKind::HoldOnEvent => Phrase::new(
                "An event cannot have a hold duration.",
                "사건에는 `for`로 머무름을 보지 않는다",
            ),
            PlanKind::AlwaysOnEvent => Phrase::new(
                "Use always with a level. An event has no duration.",
                "`always`는 레벨에만 쓴다. 사건은 순간이라 구간 내내 참인지 판정할 수 없다",
            ),
            PlanKind::NeedsHold => Phrase::new(
                "A single sample in range satisfies this level condition. Use expect with for, or always.",
                "레벨이다. 범위를 한 번 스치기만 해도 통과한다. `expect … for`나 `always`를 써라",
            ),
            PlanKind::OrderOnWord => Phrase::new(
                "Ordering and ranges are available only for quantities, integers and addresses.",
                "순서 비교와 범위는 양, 정수, 주소에만 쓴다",
            ),
            PlanKind::LetDuplicate => Phrase::new(
                "This scope already has a let with the same name.",
                "이 범위에 같은 이름의 `let`이 앞에 이미 있다",
            ),
            PlanKind::RefUnknown => Phrase::new(
                "No parameter, loop variable or let declares this name.",
                "`param`, 반복 변수, `let` 가운데 이 이름이 없다",
            ),
            PlanKind::RefType => Phrase::new(
                "The referenced value has the wrong type here.",
                "이 이름의 값의 타입이 이 자리에 맞지 않는다",
            ),
            PlanKind::RangeExceeded => Phrase::new(
                "The value is outside the declared range.",
                "선언한 범위 밖의 값이다",
            ),
            PlanKind::PathNeedsRaw => {
                Phrase::new("Use single quotes for a path.", "경로는 작은따옴표로 쓴다")
            }
            PlanKind::DutValueMissing => Phrase::new(
                "The DUT profile does not contain this value.",
                "이 DUT 프로필에 이 값이 없다",
            ),
            PlanKind::DutProfileUnknown => Phrase::new(
                "There is no DUT profile of this name.",
                "이 이름의 DUT 프로필이 없다",
            ),
            PlanKind::DutProfileUnreadable => Phrase::new(
                "Could not read this DUT profile.",
                "이 DUT 프로필을 읽지 못했다",
            ),
            PlanKind::FeatureMissing => Phrase::new(
                "None of the test profiles declares this feature.",
                "이 테스트의 어느 프로필도 이 기능을 선언하지 않았다",
            ),
            PlanKind::ImportMissing => Phrase::new(
                "The imported file is missing or is not text.",
                "들여올 파일이 없거나 글이 아니다",
            ),
            PlanKind::ImportCase => Phrase::new(
                "The path casing differs from the name on disk.",
                "경로의 대소문자가 디스크의 이름과 다르다",
            ),
            PlanKind::ImportPath => Phrase::new(
                "Use a relative path with forward slashes.",
                "경로는 `/`로 나눈 상대 경로로 쓴다",
            ),
            PlanKind::ImportUnreadable => Phrase::new(
                "Could not read the imported file.",
                "들여올 파일을 읽지 못했다",
            ),
            PlanKind::ImportCycle => {
                Phrase::new("The imports form a cycle.", "파일들이 서로 들여온다")
            }
            PlanKind::GroupDuplicate => Phrase::new(
                "Two visible groups have the same name.",
                "같은 이름의 그룹이 둘 보인다",
            ),
            PlanKind::GroupRecursion => {
                Phrase::new("A group calls itself.", "그룹이 자기를 부른다")
            }
            PlanKind::ExpansionLimit => Phrase::new(
                "Group call depth or expanded plan size exceeds its limit.",
                "그룹 호출이 너무 깊거나 펼친 계획이 너무 크다",
            ),
            PlanKind::CallHasErrors => Phrase::new(
                "The called group contains errors.",
                "부른 그룹의 줄에 오류가 있다",
            ),
            PlanKind::StepInStep => Phrase::new(
                "Call a group containing a step from outside a step.",
                "`step`이 든 그룹은 `step` 밖에서만 부른다",
            ),
            PlanKind::RepeatLimit => Phrase::new(
                "The repeat count, nesting depth or value count exceeds its limit.",
                "반복의 횟수, 깊이, 값의 수가 상한을 넘는다",
            ),
            PlanKind::RoleConflict => Phrase::new(
                "Two test files bind this role differently.",
                "두 테스트 파일이 이 역할을 서로 다르게 묶는다",
            ),
            PlanKind::EnergizeUnset => Phrase::new(
                "Power is enabled before its settings are specified.",
                "설정 없이 전원을 넣는다",
            ),
            PlanKind::WindowTooShort => Phrase::new(
                "The window is shorter than the declared delay or effective polling period.",
                "창이 선언한 지연이나 실제 폴 주기보다 짧다",
            ),
            PlanKind::LeftHeld => Phrase::new(
                "A handle remains held at the end of the scope. The engine releases it and records a warning.",
                "범위 끝에 잡힌 채 남는다. 엔진이 놓고 경고로 기록한다",
            ),
            PlanKind::StopWithoutStart => Phrase::new(
                "No start owns this handle.",
                "이 핸들을 잡은 `start`가 없다",
            ),
            PlanKind::StartDuplicate => {
                Phrase::new("This handle is already held.", "이 핸들은 이미 잡혀 있다")
            }
            PlanKind::UnguardedNotAllowed => Phrase::new(
                "The DUT profile does not allow this action in allow_unguarded.",
                "DUT 프로필의 `allow_unguarded`에 없는 동작이다",
            ),
            PlanKind::VendorAction => Phrase::new("Vendor action.", "벤더 동작이다"),
            PlanKind::StimulusUnconfirmed => Phrase::new(
                "The stimulus before never is unconfirmed. A passing result records the unconfirmed stimulus.",
                "확인되지 않는 자극 뒤의 `never`다. 통과하면 자극 미확인이 붙는다",
            ),
            PlanKind::SafeWordUnknown => Phrase::new(
                "The type does not declare the safe state selected by the role.",
                "역할의 안전 위치가 타입에 없다",
            ),
            PlanKind::SafeWordMissing => Phrase::new(
                "The role selects no safe state and the type declares no default.",
                "역할이 안전 위치를 고르지 않았고 타입에 기본값이 없다",
            ),
            PlanKind::SafeOrderUnknown => Phrase::new(
                "The safe_order list names a role outside the profile.",
                "`safe_order`가 프로필에 없는 역할을 든다",
            ),
            PlanKind::SafeOrderIncomplete => Phrase::new(
                "The safe_order list omits a role used by this run.",
                "`safe_order`가 실행의 역할을 빠뜨렸다",
            ),
            PlanKind::SourceMismatch => Phrase::new(
                "The script did not come from this document.",
                "스크립트가 이 문서에서 오지 않았다",
            ),
            PlanKind::TemperatureScales => Phrase::new(
                "Cannot compare temperatures on different scales.",
                "눈금이 다른 두 온도는 견주지 않는다",
            ),
            PlanKind::RatioOfTemperature => Phrase::new(
                "Ratio tolerances do not apply to temperatures.",
                "온도에는 비율 허용 오차를 쓰지 않는다",
            ),
            PlanKind::ToleranceBelowZero => {
                Phrase::new("The tolerance is negative.", "허용 오차가 0보다 작다")
            }
            PlanKind::TestNameAmbiguous => Phrase::new(
                "Another test of this file has this name as its title or id. A run that selects tests by name could not tell the two apart.",
                "이 파일의 다른 테스트가 이 이름을 제목이나 `id`로 쓴다. 이름으로 테스트를 고르는 실행은 둘을 가르지 못한다",
            ),
            PlanKind::WindowReversed => Phrase::new(
                "The window starts after it ends: in within D .. T, D must not be later than T.",
                "창이 끝보다 늦게 시작한다. `within D .. T`의 D는 T보다 늦지 않아야 한다",
            ),
            PlanKind::RecordLinesExceeded => Phrase::new(
                "A run of this test writes more record lines than a record holds.",
                "이 테스트의 실행은 기록 하나가 담는 줄보다 많은 줄을 쓴다",
            ),
            PlanKind::SourceNotSampled => Phrase::new(
                "This line reads its source over time, and a $name or a call is not read over time. Read a reading of a role here, or judge the value with expect outside a window.",
                "이 줄은 원천을 시간에 걸쳐 읽는데 `$이름`과 `call`은 시간에 걸쳐 읽지 않는다. 여기에는 역할의 읽기를 쓰거나, 창 밖의 `expect`로 그 값을 판정한다",
            ),
            PlanKind::PatternInvalid => Phrase::new(
                "The pattern is a text with one {} where the number stands, and it is known when the plan is made.",
                "패턴은 수가 설 자리에 `{}` 자리표시를 하나 둔 글이고, 계획을 지을 때 알려진 값이다",
            ),
            PlanKind::AskWhileWatching => Phrase::new(
                "An ask cannot run while a watch of the test is armed (the body of a test with a watch line): a watch does not wait for a person. Write it in the setup or the teardown.",
                "`watch`가 무장된 동안(`watch` 줄이 있는 테스트의 본문)에는 `ask`를 쓰지 않는다. 감시는 사람을 기다리지 않는다. 준비나 정리에 써라",
            ),
            PlanKind::OperatorWhileWatching => Phrase::new(
                "An operator step cannot run while a watch of the test is armed (the body of a test with a watch line): a watch does not wait for a person. Write it in the setup or the teardown.",
                "`watch`가 무장된 동안(`watch` 줄이 있는 테스트의 본문)에는 `operator`를 쓰지 않는다. 감시는 사람을 기다리지 않는다. 준비나 정리에 써라",
            ),
            PlanKind::UnconvertedLine => Phrase::new(
                "Unresolved. A CSV row of the draft did not convert. Convert it again or write it in .hbt. Execution is unavailable.",
                "풀리지 않음: 변환 안 된 CSV 행이다. 다시 변환하거나 .hbt로 고쳐 쓴다. 줄은 그대로 두고 실행은 거부한다",
            ),
            PlanKind::SuiteScopeTest => Phrase::new(
                "A run suite's scope file holds no test: only uses, import, groups and the file setup and teardown.",
                "실행 묶음의 범위 파일에는 테스트가 없다. uses, import, 그룹, 파일 준비와 정리만 둔다",
            ),
            PlanKind::SuiteEntryEmpty => Phrase::new(
                "The entry's selection chooses no test of its file: the file's setup and teardown do not run.",
                "이 항목의 선택이 그 파일의 테스트를 하나도 고르지 않는다. 그 파일의 준비와 정리는 돌지 않는다",
            ),
            PlanKind::SlotLength => Phrase::new(
                "A slot needs a length above zero.",
                "슬롯의 길이는 0보다 커야 한다",
            ),
            PlanKind::SlotOverrun => Phrase::new(
                "The waits at the top of this step add up to the slot's length or more: on a real clock the slot always overruns.",
                "이 step 맨 위의 `wait`를 더하면 슬롯의 길이 이상이다. 실제 시계에서 슬롯은 반드시 넘긴다",
            ),
            PlanKind::ThenOtherSource => Phrase::new(
                "A then line watches the key of its expect line: the same role, reading and filter values.",
                "`then` 줄은 머리 `expect` 줄과 같은 열쇠(역할, 읽기, 거르는 인자의 값)를 본다",
            ),
            PlanKind::ThenNeedsEvent => Phrase::new(
                "An ordered expectation counts events: this reading is a level.",
                "순서 기대는 사건을 차례로 센다. 이 읽기는 레벨이다",
            ),
            PlanKind::AtEndNeedsLevel => Phrase::new(
                "An end read reads a level once at the slot's end: this reading is an event.",
                "끝 읽기는 슬롯의 끝에 레벨을 한 번 읽는다. 이 읽기는 사건이다",
            ),
            PlanKind::AskInSlot => Phrase::new(
                "An ask cannot run in a slot step: waiting for a person cannot keep the slot's time. Write it in another step.",
                "슬롯 step에는 `ask`를 쓰지 않는다. 사람을 기다리면 슬롯의 시간을 지킬 수 없다. 다른 step에 써라",
            ),

            PlanKind::OperatorInSlot => Phrase::new(
                "An operator step cannot run in a slot step: waiting for a person cannot keep the slot's time. Write it in another step.",
                "슬롯 step에는 `operator`를 쓰지 않는다. 사람을 기다리면 슬롯의 시간을 지킬 수 없다. 다른 step에 써라",
            ),
            PlanKind::HandleIsRole => Phrase::new(
                "A handle cannot have the name of a role. Choose another name.",
                "핸들 이름이 역할 이름이다. 다른 이름을 써라",
            ),
            PlanKind::HandleNotSession => Phrase::new(
                "This handle holds a stream, not a session: it has no state or field and takes no update.",
                "이 핸들은 세션이 아니라 스트림을 잡는다. 상태와 필드가 없고 갱신하지 않는다",
            ),
            PlanKind::UpdateNotAllowed => Phrase::new(
                "The session does not declare this argument in update, or the update gives no argument.",
                "세션이 이 인자를 `update`에 선언하지 않았거나 갱신에 인자가 없다",
            ),
            PlanKind::SessionNeverFinishes => Phrase::new(
                "This session ends only by a stop: it is never finished, so the condition is never true.",
                "이 세션은 멈춰야만 끝난다. `finished`가 되지 않으므로 조건은 참이 될 수 없다",
            ),
            PlanKind::SessionMaxLive => Phrase::new(
                "More sessions of this declaration would live at once on the role than its max_live.",
                "이 역할에서 이 세션 선언이 `max_live`보다 많이 동시에 산다",
            ),
            PlanKind::AttachNoArtifact => Phrase::new(
                "The session declares no artifact: there is nothing to attach.",
                "이 세션은 아티팩트를 선언하지 않았다. 붙일 것이 없다",
            ),
            PlanKind::CaptureLinesExceeded => Phrase::new(
                "The capture writes more items than an attachment holds, counted from its highest rate and the sure time it is held.",
                "잡기가 첨부의 줄 상한보다 많은 항목을 쓴다(가장 높은 빈도와 확실히 잡는 시간으로 센 아래쪽 어림)",
            ),
            PlanKind::SecretLiteral => Phrase::new(
                "A secret argument takes $secret.<name>, a sensitive name or a secret parameter, never a written value.",
                "비밀 인자에는 `$secret.<이름>`, 민감한 이름, 비밀 인자만 쓴다. 글자 그대로의 값은 쓰지 않는다",
            ),
            PlanKind::SecretFlow => Phrase::new(
                "A secret or a sensitive value may stand only in a secret argument.",
                "비밀이나 민감한 값은 비밀 인자에만 쓸 수 있다",
            ),
            PlanKind::TableFileMissing => Phrase::new(
                "The table file is not among the run's inputs.",
                "표 파일이 실행 입력에 없다",
            ),
            PlanKind::TableFileInvalid => Phrase::new(
                "The table file does not fit the declared columns: its header row, a cell or its row count.",
                "표 파일이 선언한 열과 맞지 않는다(머리 행, 칸, 행 수)",
            ),
            PlanKind::NotInThisStage => Phrase::new(
                "Unavailable (not in this stage): the engine does not run sessions, aggregates or secrets yet. The plan starts on no target.",
                "쓸 수 없음(이 단계에 없음): 엔진이 세션, 집계, 비밀을 아직 돌리지 않는다. 이 계획은 어느 대상에서도 시작하지 않는다",
            ),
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

    /// A finding of `kind` on `range` of file `file`, with `data`. A finding about a value of a
    /// listed profile (`DiagnosticData::Profile`: `limit-exceeded`, `range-exceeded`,
    /// `limit-negative`, `value-type` and the like) names that profile before the kind's
    /// sentence, in both languages (FX-DOC1 request 6b): the words say whose value it is, not
    /// only the data.
    pub(crate) fn report_with(
        &mut self,
        file: usize,
        kind: PlanKind,
        range: ByteRange,
        data: DiagnosticData,
    ) {
        let mut diagnostic = finding(kind, range, data);
        if let DiagnosticData::Profile { profile, .. } = &diagnostic.data {
            let phrase = kind.phrase();
            let profile = profile.as_str();
            diagnostic.translation = Some((
                hbs_schema::language::Language::English,
                format!("DUT profile {profile}: {}", phrase.english).into(),
            ));
            diagnostic.message = format!("DUT 프로필 `{profile}`: {}", phrase.korean);
        }
        self.found.push((file, diagnostic));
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
        message: crate::message::Wording,
    ) {
        let mut diagnostic = finding(kind, range, data);
        diagnostic.translation = Some((
            hbs_schema::language::Language::English,
            message.english.into(),
        ));
        diagnostic.message = message.korean;
        self.found.push((file, diagnostic));
    }

    /// Replaces the sentence of the finding made at `mark` (a [`Findings::mark`] taken just
    /// before it was made).
    pub(crate) fn reword(&mut self, mark: usize, message: crate::message::Wording) {
        if let Some((_, diagnostic)) = self.found.get_mut(mark) {
            diagnostic.translation = Some((
                hbs_schema::language::Language::English,
                message.english.into(),
            ));
            diagnostic.message = message.korean;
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
        translation: Some((
            hbs_schema::language::Language::English,
            kind.phrase().english.into(),
        )),
        severity: kind.severity(),
        layer: kind.layer(),
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.phrase().korean.to_owned(),
        data,
    }
}
