//! The fixed names of the findings this crate reports.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the syntax and structure layers. [`ScriptKind::as_str`] is the fixed
/// name that a [`Diagnostic`] of this crate carries in its `kind`.
///
/// The enumeration is not `#[non_exhaustive]`: contract 22 lists every kind of this crate,
/// also those the stage-1 parser does not give yet (`hbs_script.md` 20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptKind {
    /// `hbt N` with a number other than 1.
    VersionUnknown,
    /// A `test` line whose title an earlier `test` line of the file already has.
    TitleDuplicate,
    /// A line that stands after a section it must stand before.
    SectionOrder,
    /// The first token is neither a keyword nor `ROLE.VERB`.
    UnknownKeyword,
    /// A number the format refuses.
    NumberInvalid,
    /// A line that starts as a known form and whose rest does not fit that form.
    LineInvalid,
    /// A tab in the indentation. Reported once per file.
    TabInIndent,
    /// A tab between tokens.
    TabInLine,
    /// A space that is not the ASCII space, outside quotes and titles.
    SpaceNotAscii,
    /// A quote that is not an ASCII quote, outside quotes and titles.
    QuoteNotAscii,
    /// A merge conflict marker.
    ConflictMarker,
    /// An indentation that is not a multiple of the unit of the file.
    IndentNotMultiple,
    /// A line more than one level deeper than the line it would belong to.
    IndentJump,
    /// A line whose parent line became a comment.
    OrphanIndent,
    /// A line in a place that does not take it.
    ChildNotAllowed,
    /// Valid HBT 1 that the stage-1 subset does not hold. The package that reads the whole
    /// grammar (S2-N4a) removes it.
    NotSupportedYet,
    /// `always` that is not a line of a window.
    AlwaysNeedsWindow,
    /// A `within` line without a line under it.
    EmptyWindow,
    /// A unit that holds a character outside ASCII (`µA`, `kΩ`, `℃`).
    UnitNotAscii,
    /// A unit after a number written with `0x` or `0b`.
    UnitOnRadix,
    /// An escape of a `"..."` text that the format does not have.
    EscapeInvalid,
    /// The word `then` after a condition: reserved for ordered expectations (design 6.5).
    ThenReserved,
    /// A `within` at block position right after an action, `call` or `start` line: it opens
    /// after that line has ended. A warning.
    WindowNotAttached,
    /// `never` that is not a line of a window.
    NeverNeedsWindow,
    /// `expect .. for D` that is not a line of a window.
    HoldNeedsWindow,
    /// `always .. for D` or `never .. for D`.
    HoldNotAllowed,
    /// A `step`, `repeat` or `for each` line without a line of its body under it.
    EmptyBlock,
    /// A `step` line inside a `step`.
    StepInStep,
    /// An `id` line whose name an earlier `id` line of the file already has.
    IdDuplicate,
    /// A line nested at [`MAX_DEPTH`](crate::MAX_DEPTH) or deeper.
    DepthLimit,
}

impl ScriptKind {
    /// The fixed name of the kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            ScriptKind::VersionUnknown => "version-unknown",
            ScriptKind::TitleDuplicate => "title-duplicate",
            ScriptKind::SectionOrder => "section-order",
            ScriptKind::UnknownKeyword => "unknown-keyword",
            ScriptKind::NumberInvalid => "number-invalid",
            ScriptKind::LineInvalid => "line-invalid",
            ScriptKind::TabInIndent => "tab-in-indent",
            ScriptKind::TabInLine => "tab-in-line",
            ScriptKind::SpaceNotAscii => "space-not-ascii",
            ScriptKind::QuoteNotAscii => "quote-not-ascii",
            ScriptKind::ConflictMarker => "conflict-marker",
            ScriptKind::IndentNotMultiple => "indent-not-multiple",
            ScriptKind::IndentJump => "indent-jump",
            ScriptKind::OrphanIndent => "orphan-indent",
            ScriptKind::ChildNotAllowed => "child-not-allowed",
            ScriptKind::NotSupportedYet => "not-supported-yet",
            ScriptKind::AlwaysNeedsWindow => "always-needs-window",
            ScriptKind::EmptyWindow => "empty-window",
            ScriptKind::UnitNotAscii => "unit-not-ascii",
            ScriptKind::UnitOnRadix => "unit-on-radix",
            ScriptKind::EscapeInvalid => "escape-invalid",
            ScriptKind::ThenReserved => "then-reserved",
            ScriptKind::WindowNotAttached => "window-not-attached",
            ScriptKind::NeverNeedsWindow => "never-needs-window",
            ScriptKind::HoldNeedsWindow => "hold-needs-window",
            ScriptKind::HoldNotAllowed => "hold-not-allowed",
            ScriptKind::EmptyBlock => "empty-block",
            ScriptKind::StepInStep => "step-in-step",
            ScriptKind::IdDuplicate => "id-duplicate",
            ScriptKind::DepthLimit => "depth-limit",
        }
    }

    /// The layer of the kind (`hbs_script.md` 7 and 20): `syntax` when the text of the line
    /// alone decides it, `structure` when the relation to other lines does.
    pub(crate) fn layer(self) -> Layer {
        match self {
            ScriptKind::TitleDuplicate
            | ScriptKind::SectionOrder
            | ScriptKind::IndentNotMultiple
            | ScriptKind::IndentJump
            | ScriptKind::OrphanIndent
            | ScriptKind::ChildNotAllowed
            | ScriptKind::AlwaysNeedsWindow
            | ScriptKind::EmptyWindow
            | ScriptKind::WindowNotAttached
            | ScriptKind::NeverNeedsWindow
            | ScriptKind::HoldNeedsWindow
            | ScriptKind::HoldNotAllowed
            | ScriptKind::EmptyBlock
            | ScriptKind::StepInStep
            | ScriptKind::IdDuplicate
            | ScriptKind::DepthLimit => Layer::Structure,
            ScriptKind::VersionUnknown
            | ScriptKind::UnknownKeyword
            | ScriptKind::NumberInvalid
            | ScriptKind::LineInvalid
            | ScriptKind::TabInIndent
            | ScriptKind::TabInLine
            | ScriptKind::SpaceNotAscii
            | ScriptKind::QuoteNotAscii
            | ScriptKind::ConflictMarker
            | ScriptKind::NotSupportedYet
            | ScriptKind::UnitNotAscii
            | ScriptKind::UnitOnRadix
            | ScriptKind::EscapeInvalid
            | ScriptKind::ThenReserved => Layer::Syntax,
        }
    }

    /// The severity of the kind: `window-not-attached` is a warning, every other kind an
    /// error (`hbs_script.md` 20).
    pub(crate) fn severity(self) -> Severity {
        match self {
            ScriptKind::WindowNotAttached => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// The sentence a person reads. It is not part of the contract: nothing depends on it.
    fn message(self) -> &'static str {
        match self {
            ScriptKind::VersionUnknown => "이 판이 모르는 HBT 판 번호다. 아는 판은 1이다",
            ScriptKind::TitleDuplicate => "파일의 앞선 테스트와 제목이 같다",
            ScriptKind::SectionOrder => "이 줄은 형제 줄 사이에서 놓일 순서가 아니다",
            ScriptKind::UnknownKeyword => "줄 머리가 키워드도 `역할.동작`도 아니다",
            ScriptKind::NumberInvalid => "형식이 받지 않는 수다",
            ScriptKind::LineInvalid => "줄이 그 머리의 꼴에 맞지 않는다",
            ScriptKind::TabInIndent => "들여쓰기에 탭이 있다. 들여쓰기는 공백으로만 쓴다",
            ScriptKind::TabInLine => "토큰 사이에 탭이 있다. 토큰은 공백으로만 나눈다",
            ScriptKind::SpaceNotAscii => "ASCII가 아닌 공백이 따옴표 밖에 있다",
            ScriptKind::QuoteNotAscii => "ASCII가 아닌 따옴표가 따옴표 밖에 있다",
            ScriptKind::ConflictMarker => "병합 충돌 표식이 남아 있다",
            ScriptKind::IndentNotMultiple => "들여쓰기가 파일의 들여쓰기 단위의 배수가 아니다",
            ScriptKind::IndentJump => "들여쓰기가 윗줄보다 두 단계 이상 깊다",
            ScriptKind::OrphanIndent => "부모가 될 줄이 주석이 되어 이 줄이 부모를 잃었다",
            ScriptKind::ChildNotAllowed => "이 자리는 이 줄을 받지 않는다",
            ScriptKind::NotSupportedYet => "HBT 1의 꼴이지만 1단계가 읽는 부분집합 밖이다",
            ScriptKind::AlwaysNeedsWindow => "`always`는 창 안에만 쓴다",
            ScriptKind::EmptyWindow => "창 아래에 줄이 없다",
            ScriptKind::UnitNotAscii => "단위에 ASCII가 아닌 글자가 있다",
            ScriptKind::UnitOnRadix => "`0x`나 `0b`로 쓴 수에는 단위를 붙이지 않는다",
            ScriptKind::EscapeInvalid => "글의 탈출이 형식에 없다",
            ScriptKind::ThenReserved => "`then`은 순서 있는 기대를 위해 예약된 낱말이다",
            ScriptKind::WindowNotAttached => {
                "이 창은 윗줄이 끝난 뒤에 열린다. 윗줄에서 세려면 한 단계 들여 써라"
            }
            ScriptKind::NeverNeedsWindow => "`never`는 창 안에만 쓴다",
            ScriptKind::HoldNeedsWindow => "`for`로 머무름을 보는 `expect`는 창 안에만 쓴다",
            ScriptKind::HoldNotAllowed => "`always`와 `never`에는 `for`를 쓰지 않는다",
            ScriptKind::EmptyBlock => "본문이 비었다",
            ScriptKind::StepInStep => "`step` 안에 `step`을 쓰지 않는다",
            ScriptKind::IdDuplicate => "파일의 앞선 테스트와 `id`가 같다",
            ScriptKind::DepthLimit => "줄이 너무 깊다. 이 줄과 그 아래의 줄은 읽지 않았다",
        }
    }
}

/// A finding of this crate. It carries no data.
pub(crate) fn diagnostic(kind: ScriptKind, range: ByteRange) -> Diagnostic {
    Diagnostic {
        severity: kind.severity(),
        layer: kind.layer(),
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.message().to_owned(),
        data: DiagnosticData::None,
    }
}
