//! The fixed names of the findings this crate reports, and the sentences they say.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the syntax and structure layers. [`ScriptKind::as_str`] is the fixed
/// name that a [`Diagnostic`] of this crate carries in its `kind`.
///
/// The enumeration is not `#[non_exhaustive]`: contract 22 lists every kind of this crate
/// (`hbs_script.md` 20). The kinds are declared in the order of that table, which orders two
/// findings that start at the same byte ([`ScriptKind::order`]).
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
    /// An `ask` line under a `within` line: a window does not wait for a person (design 6.6,
    /// package FX-ASK1).
    AskInWindow,
    /// An `operator` line under a `within` line, as [`ScriptKind::AskInWindow`].
    OperatorInWindow,
    /// A `slot` line that is not the first line of a `step` (ADR 0067, `hbs_script.md` 32.3).
    SlotNotFirst,
    /// A `then` line that is not under an `expect` line of a window without a hold and
    /// without an end read.
    ThenNeedsExpect,
    /// `expect C at end` that is not a line of a `slot`.
    AtEndNeedsSlot,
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
            ScriptKind::AskInWindow => "ask-in-window",
            ScriptKind::OperatorInWindow => "operator-in-window",
            ScriptKind::SlotNotFirst => "slot-not-first",
            ScriptKind::ThenNeedsExpect => "then-needs-expect",
            ScriptKind::AtEndNeedsSlot => "at-end-needs-slot",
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
            | ScriptKind::DepthLimit
            | ScriptKind::AskInWindow
            | ScriptKind::OperatorInWindow
            | ScriptKind::SlotNotFirst
            | ScriptKind::ThenNeedsExpect
            | ScriptKind::AtEndNeedsSlot => Layer::Structure,
            ScriptKind::VersionUnknown
            | ScriptKind::UnknownKeyword
            | ScriptKind::NumberInvalid
            | ScriptKind::LineInvalid
            | ScriptKind::TabInIndent
            | ScriptKind::TabInLine
            | ScriptKind::SpaceNotAscii
            | ScriptKind::QuoteNotAscii
            | ScriptKind::ConflictMarker
            | ScriptKind::UnitNotAscii
            | ScriptKind::UnitOnRadix
            | ScriptKind::EscapeInvalid
            | ScriptKind::ThenReserved => Layer::Syntax,
        }
    }

    /// The place of the kind in the table of `hbs_script.md` 20: of two findings that start at
    /// the same byte, the one of the smaller place comes first.
    pub(crate) fn order(self) -> u8 {
        self as u8
    }

    /// The severity of the kind: `window-not-attached` is a warning, every other kind an
    /// error (`hbs_script.md` 20).
    pub(crate) fn severity(self) -> Severity {
        match self {
            ScriptKind::WindowNotAttached => Severity::Warning,
            _ => Severity::Error,
        }
    }
}

/// A kind whose sentence is plain: the same words for every finding of the kind. The plain
/// kinds are the kinds of [`ScriptKind`] of the same names, in its order, but
/// `window-not-attached`: the one sentence of that kind names the line above the window, and
/// [`window_not_attached`] alone builds it.
///
/// The parser reports every other finding by its plain kind, and [`diagnostic`] takes nothing
/// else. So no path asks for a sentence of `window-not-attached` without the line above: none
/// panics for the want of one (ER-5), and no second sentence of that kind stands in for it
/// (the stage-wide review's arch-8, S2-C decisions 55 item 3). A kind added to the table is
/// reported through a plain kind of its own, whose sentence [`PlainKind::message`] asks for,
/// or through a builder of its own as `window-not-attached` is.
///
/// One kind has a second plain kind: `line-invalid` of an `import` line whose path is a
/// `"..."` text says what is wrong, that a path is written in single quotes
/// ([`PlainKind::ImportText`], `hbs_script.md` 20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlainKind {
    VersionUnknown,
    TitleDuplicate,
    SectionOrder,
    UnknownKeyword,
    NumberInvalid,
    LineInvalid,
    TabInIndent,
    TabInLine,
    SpaceNotAscii,
    QuoteNotAscii,
    ConflictMarker,
    IndentNotMultiple,
    IndentJump,
    OrphanIndent,
    ChildNotAllowed,
    AlwaysNeedsWindow,
    EmptyWindow,
    UnitNotAscii,
    UnitOnRadix,
    EscapeInvalid,
    ThenReserved,
    NeverNeedsWindow,
    HoldNeedsWindow,
    HoldNotAllowed,
    EmptyBlock,
    StepInStep,
    IdDuplicate,
    DepthLimit,
    AskInWindow,
    OperatorInWindow,
    SlotNotFirst,
    ThenNeedsExpect,
    AtEndNeedsSlot,
    /// `line-invalid` of `import "..."`: the path is a `"..."` text (design 6.3).
    ImportText,
}

impl PlainKind {
    /// The kind of the table that this plain kind is.
    pub(crate) fn kind(self) -> ScriptKind {
        match self {
            PlainKind::VersionUnknown => ScriptKind::VersionUnknown,
            PlainKind::TitleDuplicate => ScriptKind::TitleDuplicate,
            PlainKind::SectionOrder => ScriptKind::SectionOrder,
            PlainKind::UnknownKeyword => ScriptKind::UnknownKeyword,
            PlainKind::NumberInvalid => ScriptKind::NumberInvalid,
            PlainKind::LineInvalid => ScriptKind::LineInvalid,
            PlainKind::TabInIndent => ScriptKind::TabInIndent,
            PlainKind::TabInLine => ScriptKind::TabInLine,
            PlainKind::SpaceNotAscii => ScriptKind::SpaceNotAscii,
            PlainKind::QuoteNotAscii => ScriptKind::QuoteNotAscii,
            PlainKind::ConflictMarker => ScriptKind::ConflictMarker,
            PlainKind::IndentNotMultiple => ScriptKind::IndentNotMultiple,
            PlainKind::IndentJump => ScriptKind::IndentJump,
            PlainKind::OrphanIndent => ScriptKind::OrphanIndent,
            PlainKind::ChildNotAllowed => ScriptKind::ChildNotAllowed,
            PlainKind::AlwaysNeedsWindow => ScriptKind::AlwaysNeedsWindow,
            PlainKind::EmptyWindow => ScriptKind::EmptyWindow,
            PlainKind::UnitNotAscii => ScriptKind::UnitNotAscii,
            PlainKind::UnitOnRadix => ScriptKind::UnitOnRadix,
            PlainKind::EscapeInvalid => ScriptKind::EscapeInvalid,
            PlainKind::ThenReserved => ScriptKind::ThenReserved,
            PlainKind::NeverNeedsWindow => ScriptKind::NeverNeedsWindow,
            PlainKind::HoldNeedsWindow => ScriptKind::HoldNeedsWindow,
            PlainKind::HoldNotAllowed => ScriptKind::HoldNotAllowed,
            PlainKind::EmptyBlock => ScriptKind::EmptyBlock,
            PlainKind::StepInStep => ScriptKind::StepInStep,
            PlainKind::IdDuplicate => ScriptKind::IdDuplicate,
            PlainKind::DepthLimit => ScriptKind::DepthLimit,
            PlainKind::AskInWindow => ScriptKind::AskInWindow,
            PlainKind::OperatorInWindow => ScriptKind::OperatorInWindow,
            PlainKind::SlotNotFirst => ScriptKind::SlotNotFirst,
            PlainKind::ThenNeedsExpect => ScriptKind::ThenNeedsExpect,
            PlainKind::AtEndNeedsSlot => ScriptKind::AtEndNeedsSlot,
            PlainKind::ImportText => ScriptKind::LineInvalid,
        }
    }

    /// The sentence a person reads. It is not part of the contract, but for the lines of design
    /// 6.9 that `fixtures/s2/errors/boot.messages` fixes (`tab-in-line` and `orphan-indent`
    /// here, `window-not-attached` as [`window_not_attached`] says it; S2-C decisions 31
    /// item 3).
    ///
    /// Every plain kind has one sentence. The match is exhaustive, so a plain kind added to the
    /// type gets its sentence here.
    fn phrase(self) -> hbs_schema::language::Phrase {
        use hbs_schema::language::Phrase;
        match self {
            PlainKind::VersionUnknown => Phrase::new(
                "Unknown HBT version. Supported version: 1.",
                "이 판이 모르는 HBT 판 번호다. 아는 판은 1이다",
            ),
            PlainKind::TitleDuplicate => Phrase::new(
                "A previous test in this file has the same title.",
                "파일의 앞선 테스트와 제목이 같다",
            ),
            PlainKind::SectionOrder => Phrase::new(
                "This line is out of order among its siblings.",
                "이 줄은 형제 줄 사이에서 놓일 순서가 아니다",
            ),
            PlainKind::UnknownKeyword => Phrase::new(
                "Expected a keyword or role.action at the start of the line.",
                "줄 머리가 키워드도 `역할.동작`도 아니다",
            ),
            PlainKind::NumberInvalid => Phrase::new("Invalid number.", "형식이 받지 않는 수다"),
            PlainKind::LineInvalid => Phrase::new(
                "The line does not match the syntax of its keyword.",
                "줄이 그 머리의 꼴에 맞지 않는다",
            ),
            PlainKind::TabInIndent => Phrase::new(
                "Use spaces for indentation.",
                "들여쓰기에 탭이 있다. 들여쓰기는 공백으로만 쓴다",
            ),
            PlainKind::TabInLine => Phrase::new(
                "Replace the tab between tokens with a space. (Quick fix)",
                "토큰 사이에 탭이 있다. 공백으로 바꿔라. (빠른 수정)",
            ),
            PlainKind::SpaceNotAscii => Phrase::new(
                "Non-ASCII whitespace outside a quoted string.",
                "ASCII가 아닌 공백이 따옴표 밖에 있다",
            ),
            PlainKind::QuoteNotAscii => Phrase::new(
                "Non-ASCII quotation mark outside a quoted string.",
                "ASCII가 아닌 따옴표가 따옴표 밖에 있다",
            ),
            PlainKind::ConflictMarker => Phrase::new(
                "An unresolved merge marker remains.",
                "병합 충돌 표식이 남아 있다",
            ),
            PlainKind::IndentNotMultiple => Phrase::new(
                "Indentation must be a multiple of the file's indentation width.",
                "들여쓰기가 파일의 들여쓰기 단위의 배수가 아니다",
            ),
            PlainKind::IndentJump => Phrase::new(
                "Indentation increases by more than one level.",
                "들여쓰기가 윗줄보다 두 단계 이상 깊다",
            ),
            PlainKind::OrphanIndent => Phrase::new(
                "The parent line is a comment or has an error. This line has no parent.",
                "이 줄이 속할 윗줄이 없다(윗줄이 주석이거나 오류다). 다른 블록에 붙이지 않았다.",
            ),
            PlainKind::ChildNotAllowed => Phrase::new(
                "This line is not allowed here.",
                "이 자리는 이 줄을 받지 않는다",
            ),
            PlainKind::AlwaysNeedsWindow => {
                Phrase::new("Use always inside a window.", "`always`는 창 안에만 쓴다")
            }
            PlainKind::EmptyWindow => {
                Phrase::new("The window has no child lines.", "창 아래에 줄이 없다")
            }
            PlainKind::UnitNotAscii => Phrase::new(
                "A unit contains a non-ASCII character.",
                "단위에 ASCII가 아닌 글자가 있다",
            ),
            PlainKind::UnitOnRadix => Phrase::new(
                "Hexadecimal and binary numbers cannot carry units.",
                "`0x`나 `0b`로 쓴 수에는 단위를 붙이지 않는다",
            ),
            PlainKind::EscapeInvalid => {
                Phrase::new("Unknown string escape.", "글의 탈출이 형식에 없다")
            }
            PlainKind::ThenReserved => Phrase::new(
                "The word then is reserved for ordered expectations.",
                "`then`은 순서 있는 기대를 위해 예약된 낱말이다",
            ),
            PlainKind::NeverNeedsWindow => {
                Phrase::new("Use never inside a window.", "`never`는 창 안에만 쓴다")
            }
            PlainKind::HoldNeedsWindow => Phrase::new(
                "An expect with a hold duration requires a window.",
                "`for`로 머무름을 보는 `expect`는 창 안에만 쓴다",
            ),
            PlainKind::HoldNotAllowed => Phrase::new(
                "A for duration is not supported on always or never.",
                "`always`와 `never`에는 `for`를 쓰지 않는다",
            ),
            PlainKind::EmptyBlock => Phrase::new("The block has no body.", "본문이 비었다"),
            PlainKind::StepInStep => Phrase::new(
                "A step cannot contain another step.",
                "`step` 안에 `step`을 쓰지 않는다",
            ),
            PlainKind::IdDuplicate => Phrase::new(
                "A previous test in this file has the same id.",
                "파일의 앞선 테스트와 `id`가 같다",
            ),
            PlainKind::DepthLimit => Phrase::new(
                "Nesting limit exceeded. This line and its children could not be read.",
                "줄이 너무 깊다. 이 줄과 그 아래의 줄은 읽지 않았다",
            ),
            PlainKind::AskInWindow => Phrase::new(
                "An ask cannot stand in a within window: the window's time runs while a person answers. Write it outside the window.",
                "`ask`는 `within` 창 안에 쓰지 않는다. 사람이 답하는 동안에도 창의 시간이 흐른다. 창 밖에 써라",
            ),
            PlainKind::OperatorInWindow => Phrase::new(
                "An operator step cannot stand in a within window: the window's time runs while a person confirms. Write it outside the window.",
                "`operator`는 `within` 창 안에 쓰지 않는다. 사람이 확인하는 동안에도 창의 시간이 흐른다. 창 밖에 써라",
            ),
            PlainKind::SlotNotFirst => Phrase::new(
                "A slot line must be the first line of a step (only comments may stand before it), once per step.",
                "`slot` 줄은 `step`의 첫 줄에 한 번만 쓴다(앞에는 주석만 올 수 있다)",
            ),
            PlainKind::ThenNeedsExpect => Phrase::new(
                "A then line stands under an expect line of a within or slot window that has no for and no at end.",
                "`then` 줄은 `within`이나 `slot` 창 안의, `for`와 `at end`가 없는 `expect` 줄 아래에 쓴다",
            ),
            PlainKind::AtEndNeedsSlot => Phrase::new(
                "An end read (expect ... at end) stands under a slot line only.",
                "끝 읽기(`expect … at end`)는 `slot` 줄 아래에만 쓴다",
            ),
            PlainKind::ImportText => Phrase::new(
                "Write the import path in single quotes ('...'): in \"...\" a backslash is read as an escape.",
                "import의 경로는 작은따옴표로 쓴다('...'). \"...\" 안의 `\\`는 탈출로 읽힌다",
            ),
        }
    }
}

/// A finding of this crate of a plain kind: of any kind but `window-not-attached`
/// ([`window_not_attached`]). It carries no data.
pub(crate) fn diagnostic(plain: PlainKind, range: ByteRange) -> Diagnostic {
    let kind = plain.kind();
    Diagnostic {
        translation: Some((
            hbs_schema::language::Language::English,
            plain.phrase().english.into(),
        )),
        severity: kind.severity(),
        layer: kind.layer(),
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: plain.phrase().korean.to_owned(),
        data: DiagnosticData::None,
    }
}

/// `window-not-attached` with the sentence of design 6.9, which names the line above the
/// window by `above`, its head as written (`ign.close`): the line that
/// `fixtures/s2/errors/boot.messages` fixes (S2-C decisions 31 item 3, 42). It carries no data.
pub(crate) fn window_not_attached(range: ByteRange, above: &str) -> Diagnostic {
    let kind = ScriptKind::WindowNotAttached;
    Diagnostic {
        translation: Some((hbs_schema::language::Language::English, format!("This within opens after `{above}` finishes. Intervening events are excluded. Indent the window to observe from `{above}`. (Quick fix)").into())),
        severity: kind.severity(),
        layer: kind.layer(),
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: format!(
            "이 `within`은 윗줄 `{above}`가 끝난 뒤에 열린다. 그 사이에 온 줄은 세지 않는다. `{above}`에서 세려면 한 단계 들여 써라. (빠른 수정)"
        ),
        data: DiagnosticData::None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use hbs_schema::{DiagnosticData, Layer, Severity};
    use hbs_text::ByteRange;

    use super::{PlainKind, ScriptKind, diagnostic, window_not_attached};

    const SYNTAX: Layer = Layer::Syntax;
    const STRUCTURE: Layer = Layer::Structure;
    const ERROR: Severity = Severity::Error;

    /// The table of `hbs_script.md` 20, copied by hand in its order: name, layer, severity.
    const TABLE: [(ScriptKind, &str, Layer, Severity); 34] = [
        (ScriptKind::VersionUnknown, "version-unknown", SYNTAX, ERROR),
        (
            ScriptKind::TitleDuplicate,
            "title-duplicate",
            STRUCTURE,
            ERROR,
        ),
        (ScriptKind::SectionOrder, "section-order", STRUCTURE, ERROR),
        (ScriptKind::UnknownKeyword, "unknown-keyword", SYNTAX, ERROR),
        (ScriptKind::NumberInvalid, "number-invalid", SYNTAX, ERROR),
        (ScriptKind::LineInvalid, "line-invalid", SYNTAX, ERROR),
        (ScriptKind::TabInIndent, "tab-in-indent", SYNTAX, ERROR),
        (ScriptKind::TabInLine, "tab-in-line", SYNTAX, ERROR),
        (ScriptKind::SpaceNotAscii, "space-not-ascii", SYNTAX, ERROR),
        (ScriptKind::QuoteNotAscii, "quote-not-ascii", SYNTAX, ERROR),
        (ScriptKind::ConflictMarker, "conflict-marker", SYNTAX, ERROR),
        (
            ScriptKind::IndentNotMultiple,
            "indent-not-multiple",
            STRUCTURE,
            ERROR,
        ),
        (ScriptKind::IndentJump, "indent-jump", STRUCTURE, ERROR),
        (ScriptKind::OrphanIndent, "orphan-indent", STRUCTURE, ERROR),
        (
            ScriptKind::ChildNotAllowed,
            "child-not-allowed",
            STRUCTURE,
            ERROR,
        ),
        (
            ScriptKind::AlwaysNeedsWindow,
            "always-needs-window",
            STRUCTURE,
            ERROR,
        ),
        (ScriptKind::EmptyWindow, "empty-window", STRUCTURE, ERROR),
        (ScriptKind::UnitNotAscii, "unit-not-ascii", SYNTAX, ERROR),
        (ScriptKind::UnitOnRadix, "unit-on-radix", SYNTAX, ERROR),
        (ScriptKind::EscapeInvalid, "escape-invalid", SYNTAX, ERROR),
        (ScriptKind::ThenReserved, "then-reserved", SYNTAX, ERROR),
        (
            ScriptKind::WindowNotAttached,
            "window-not-attached",
            STRUCTURE,
            Severity::Warning,
        ),
        (
            ScriptKind::NeverNeedsWindow,
            "never-needs-window",
            STRUCTURE,
            ERROR,
        ),
        (
            ScriptKind::HoldNeedsWindow,
            "hold-needs-window",
            STRUCTURE,
            ERROR,
        ),
        (
            ScriptKind::HoldNotAllowed,
            "hold-not-allowed",
            STRUCTURE,
            ERROR,
        ),
        (ScriptKind::EmptyBlock, "empty-block", STRUCTURE, ERROR),
        (ScriptKind::StepInStep, "step-in-step", STRUCTURE, ERROR),
        (ScriptKind::IdDuplicate, "id-duplicate", STRUCTURE, ERROR),
        (ScriptKind::DepthLimit, "depth-limit", STRUCTURE, ERROR),
        (ScriptKind::AskInWindow, "ask-in-window", STRUCTURE, ERROR),
        (
            ScriptKind::OperatorInWindow,
            "operator-in-window",
            STRUCTURE,
            ERROR,
        ),
        (ScriptKind::SlotNotFirst, "slot-not-first", STRUCTURE, ERROR),
        (
            ScriptKind::ThenNeedsExpect,
            "then-needs-expect",
            STRUCTURE,
            ERROR,
        ),
        (
            ScriptKind::AtEndNeedsSlot,
            "at-end-needs-slot",
            STRUCTURE,
            ERROR,
        ),
    ];

    /// Every plain kind with the kind of the table it is, written by hand in the order of the
    /// table of `hbs_script.md` 20: every kind but `window-not-attached`.
    const PLAIN: [(PlainKind, ScriptKind); 33] = [
        (PlainKind::VersionUnknown, ScriptKind::VersionUnknown),
        (PlainKind::TitleDuplicate, ScriptKind::TitleDuplicate),
        (PlainKind::SectionOrder, ScriptKind::SectionOrder),
        (PlainKind::UnknownKeyword, ScriptKind::UnknownKeyword),
        (PlainKind::NumberInvalid, ScriptKind::NumberInvalid),
        (PlainKind::LineInvalid, ScriptKind::LineInvalid),
        (PlainKind::TabInIndent, ScriptKind::TabInIndent),
        (PlainKind::TabInLine, ScriptKind::TabInLine),
        (PlainKind::SpaceNotAscii, ScriptKind::SpaceNotAscii),
        (PlainKind::QuoteNotAscii, ScriptKind::QuoteNotAscii),
        (PlainKind::ConflictMarker, ScriptKind::ConflictMarker),
        (PlainKind::IndentNotMultiple, ScriptKind::IndentNotMultiple),
        (PlainKind::IndentJump, ScriptKind::IndentJump),
        (PlainKind::OrphanIndent, ScriptKind::OrphanIndent),
        (PlainKind::ChildNotAllowed, ScriptKind::ChildNotAllowed),
        (PlainKind::AlwaysNeedsWindow, ScriptKind::AlwaysNeedsWindow),
        (PlainKind::EmptyWindow, ScriptKind::EmptyWindow),
        (PlainKind::UnitNotAscii, ScriptKind::UnitNotAscii),
        (PlainKind::UnitOnRadix, ScriptKind::UnitOnRadix),
        (PlainKind::EscapeInvalid, ScriptKind::EscapeInvalid),
        (PlainKind::ThenReserved, ScriptKind::ThenReserved),
        (PlainKind::NeverNeedsWindow, ScriptKind::NeverNeedsWindow),
        (PlainKind::HoldNeedsWindow, ScriptKind::HoldNeedsWindow),
        (PlainKind::HoldNotAllowed, ScriptKind::HoldNotAllowed),
        (PlainKind::EmptyBlock, ScriptKind::EmptyBlock),
        (PlainKind::StepInStep, ScriptKind::StepInStep),
        (PlainKind::IdDuplicate, ScriptKind::IdDuplicate),
        (PlainKind::DepthLimit, ScriptKind::DepthLimit),
        (PlainKind::AskInWindow, ScriptKind::AskInWindow),
        (PlainKind::OperatorInWindow, ScriptKind::OperatorInWindow),
        (PlainKind::SlotNotFirst, ScriptKind::SlotNotFirst),
        (PlainKind::ThenNeedsExpect, ScriptKind::ThenNeedsExpect),
        (PlainKind::AtEndNeedsSlot, ScriptKind::AtEndNeedsSlot),
    ];

    /// The match has no wildcard arm: a plain kind added to the type stops the compilation
    /// here, so `PLAIN` cannot fall behind unnoticed.
    fn listed(plain: PlainKind) -> bool {
        match plain {
            PlainKind::VersionUnknown
            | PlainKind::TitleDuplicate
            | PlainKind::SectionOrder
            | PlainKind::UnknownKeyword
            | PlainKind::NumberInvalid
            | PlainKind::LineInvalid
            | PlainKind::TabInIndent
            | PlainKind::TabInLine
            | PlainKind::SpaceNotAscii
            | PlainKind::QuoteNotAscii
            | PlainKind::ConflictMarker
            | PlainKind::IndentNotMultiple
            | PlainKind::IndentJump
            | PlainKind::OrphanIndent
            | PlainKind::ChildNotAllowed
            | PlainKind::AlwaysNeedsWindow
            | PlainKind::EmptyWindow
            | PlainKind::UnitNotAscii
            | PlainKind::UnitOnRadix
            | PlainKind::EscapeInvalid
            | PlainKind::ThenReserved
            | PlainKind::NeverNeedsWindow
            | PlainKind::HoldNeedsWindow
            | PlainKind::HoldNotAllowed
            | PlainKind::EmptyBlock
            | PlainKind::StepInStep
            | PlainKind::IdDuplicate
            | PlainKind::DepthLimit
            | PlainKind::AskInWindow
            | PlainKind::OperatorInWindow
            | PlainKind::SlotNotFirst
            | PlainKind::ThenNeedsExpect
            | PlainKind::AtEndNeedsSlot => PLAIN.iter().any(|(listed, _)| *listed == plain),
            // The second sentence of `line-invalid` (`hbs_script.md` 20), not in `PLAIN`.
            PlainKind::ImportText => false,
        }
    }

    /// The second sentence of `line-invalid` is a finding of that kind, layer and severity,
    /// with words of its own that name the cause: the import path written as `"..."`.
    #[test]
    fn the_import_text_is_line_invalid_with_its_own_sentence() {
        assert!(!listed(PlainKind::ImportText));
        let range = ByteRange { start: 0, end: 16 };
        let found = diagnostic(PlainKind::ImportText, range);
        let plain = diagnostic(PlainKind::LineInvalid, range);
        assert_eq!(
            (found.layer, found.severity, found.kind.0, found.range),
            (plain.layer, plain.severity, "line-invalid", range)
        );
        assert_ne!(found.message, plain.message);
        assert!(found.message.contains("작은따옴표"), "{}", found.message);
        let english = found.translation.map(|(_, text)| text.to_string());
        assert!(
            english.is_some_and(|text| text.contains("single quotes")),
            "{:?}",
            found.message
        );
    }

    #[test]
    fn every_kind_has_the_layer_and_severity_of_the_table_of_section_20() {
        // Thirty-four distinct kinds: every kind, since `tests/kind` pins the enumeration to
        // its thirty-four names with an exhaustive match.
        let names: HashSet<&str> = TABLE.iter().map(|(kind, ..)| kind.as_str()).collect();
        assert_eq!(names.len(), TABLE.len());
        let range = ByteRange { start: 3, end: 9 };
        for (kind, name, layer, severity) in TABLE {
            assert_eq!(kind.as_str(), name);
            assert_eq!((kind.layer(), kind.severity()), (layer, severity), "{name}");
            // `window-not-attached` alone is no plain kind
            // (`window_not_attached_has_no_sentence_without_the_line_above`).
            let found = match PLAIN.iter().find(|(_, of)| *of == kind) {
                Some(&(plain, _)) => diagnostic(plain, range),
                None => window_not_attached(range, "ign.close"),
            };
            assert_eq!(
                (found.layer, found.severity, found.kind.0, found.range),
                (layer, severity, name, range),
                "{name}"
            );
            assert!(matches!(found.data, DiagnosticData::None), "{name}");
        }
    }

    /// `window-not-attached` has one sentence, the one that names the line above the window
    /// (design 6.9, `boot.messages`): no sentence without that line stands in for it.
    /// `diagnostic` takes a plain kind, and the plain kinds are every kind of the table but
    /// `window-not-attached`, each once, so `diagnostic` cannot build that kind and nothing
    /// panics for it. Catches a second sentence of the kind, without the line above, coming
    /// back (the stage-wide review's arch-8): as a plain kind of its own, `listed` stops
    /// compiling; as a plain kind that is that kind, the kinds differ.
    #[test]
    fn window_not_attached_has_no_sentence_without_the_line_above() {
        let mut kinds = HashSet::new();
        for (plain, kind) in PLAIN {
            assert!(listed(plain), "{plain:?}");
            assert_eq!(plain.kind(), kind, "{plain:?}");
            assert_ne!(plain.kind(), ScriptKind::WindowNotAttached, "{plain:?}");
            assert!(kinds.insert(kind.as_str()), "{plain:?}");
        }
        assert!(kinds.insert(ScriptKind::WindowNotAttached.as_str()));
        let table: HashSet<&str> = TABLE.iter().map(|(kind, ..)| kind.as_str()).collect();
        assert_eq!(kinds, table);
    }

    /// The order of two findings that start at the same byte is the order of the table.
    #[test]
    fn the_order_of_the_kinds_is_the_order_of_the_table() {
        for (place, (kind, ..)) in TABLE.iter().enumerate() {
            assert_eq!(usize::from(kind.order()), place, "{}", kind.as_str());
        }
    }
}
