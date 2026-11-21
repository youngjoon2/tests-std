//! The fixed names of the findings this crate reports.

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

    /// The sentence a person reads. It is not part of the contract, but for the lines of design
    /// 6.9 that `fixtures/s2/errors/boot.messages` fixes (`tab-in-line`, `orphan-indent`, and
    /// `window-not-attached` as [`window_not_attached`] says it; S2-C decisions 31 item 3).
    ///
    /// Every kind has one sentence. That of `window-not-attached` names the line above the
    /// window, so it is not here: [`window_not_attached`] builds it, and the parser makes that
    /// kind through it alone (`Finding::NotAttached`). The match is exhaustive so that a kind
    /// added to the table gets its sentence here; its arm for `window-not-attached` is a
    /// broken invariant of the parser (ER-5), not a second sentence (the stage-wide review's
    /// arch-8).
    fn message(self) -> &'static str {
        match self {
            ScriptKind::VersionUnknown => "이 판이 모르는 HBT 판 번호다. 아는 판은 1이다",
            ScriptKind::TitleDuplicate => "파일의 앞선 테스트와 제목이 같다",
            ScriptKind::SectionOrder => "이 줄은 형제 줄 사이에서 놓일 순서가 아니다",
            ScriptKind::UnknownKeyword => "줄 머리가 키워드도 `역할.동작`도 아니다",
            ScriptKind::NumberInvalid => "형식이 받지 않는 수다",
            ScriptKind::LineInvalid => "줄이 그 머리의 꼴에 맞지 않는다",
            ScriptKind::TabInIndent => "들여쓰기에 탭이 있다. 들여쓰기는 공백으로만 쓴다",
            ScriptKind::TabInLine => "토큰 사이에 탭이 있다. 공백으로 바꿔라. (빠른 수정)",
            ScriptKind::SpaceNotAscii => "ASCII가 아닌 공백이 따옴표 밖에 있다",
            ScriptKind::QuoteNotAscii => "ASCII가 아닌 따옴표가 따옴표 밖에 있다",
            ScriptKind::ConflictMarker => "병합 충돌 표식이 남아 있다",
            ScriptKind::IndentNotMultiple => "들여쓰기가 파일의 들여쓰기 단위의 배수가 아니다",
            ScriptKind::IndentJump => "들여쓰기가 윗줄보다 두 단계 이상 깊다",
            ScriptKind::OrphanIndent => {
                "이 줄이 속할 윗줄이 없다(윗줄이 주석이거나 오류다). 다른 블록에 붙이지 않았다."
            }
            ScriptKind::ChildNotAllowed => "이 자리는 이 줄을 받지 않는다",
            ScriptKind::AlwaysNeedsWindow => "`always`는 창 안에만 쓴다",
            ScriptKind::EmptyWindow => "창 아래에 줄이 없다",
            ScriptKind::UnitNotAscii => "단위에 ASCII가 아닌 글자가 있다",
            ScriptKind::UnitOnRadix => "`0x`나 `0b`로 쓴 수에는 단위를 붙이지 않는다",
            ScriptKind::EscapeInvalid => "글의 탈출이 형식에 없다",
            ScriptKind::ThenReserved => "`then`은 순서 있는 기대를 위해 예약된 낱말이다",
            // Its one sentence names the line above: `window_not_attached` builds it.
            ScriptKind::WindowNotAttached => unreachable!(
                "window-not-attached is made by window_not_attached, whose sentence names the line above"
            ),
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

/// A finding of this crate of any kind but `window-not-attached` ([`window_not_attached`]). It
/// carries no data.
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

/// `window-not-attached` with the sentence of design 6.9, which names the line above the
/// window by `above`, its head as written (`ign.close`): the line that
/// `fixtures/s2/errors/boot.messages` fixes (S2-C decisions 31 item 3, 42). It carries no data.
pub(crate) fn window_not_attached(range: ByteRange, above: &str) -> Diagnostic {
    let kind = ScriptKind::WindowNotAttached;
    Diagnostic {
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

    use super::{ScriptKind, diagnostic, window_not_attached};

    const SYNTAX: Layer = Layer::Syntax;
    const STRUCTURE: Layer = Layer::Structure;
    const ERROR: Severity = Severity::Error;

    /// The table of `hbs_script.md` 20, copied by hand in its order: name, layer, severity.
    const TABLE: [(ScriptKind, &str, Layer, Severity); 29] = [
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
    ];

    #[test]
    fn every_kind_has_the_layer_and_severity_of_the_table_of_section_20() {
        // Twenty-nine distinct kinds: every kind, since `tests/kind` pins the enumeration to
        // its twenty-nine names with an exhaustive match.
        let names: HashSet<&str> = TABLE.iter().map(|(kind, ..)| kind.as_str()).collect();
        assert_eq!(names.len(), TABLE.len());
        let range = ByteRange { start: 3, end: 9 };
        for (kind, name, layer, severity) in TABLE {
            assert_eq!(kind.as_str(), name);
            assert_eq!((kind.layer(), kind.severity()), (layer, severity), "{name}");
            let found = match kind {
                ScriptKind::WindowNotAttached => window_not_attached(range, "ign.close"),
                _ => diagnostic(kind, range),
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
    /// (design 6.9, `boot.messages`): no sentence without that line stands in for it. Catches a
    /// second sentence of the kind, without the line above, coming back into `message`
    /// (the stage-wide review's arch-8).
    #[test]
    #[should_panic(expected = "window-not-attached is made by window_not_attached")]
    fn window_not_attached_has_no_sentence_without_the_line_above() {
        let _ = diagnostic(
            ScriptKind::WindowNotAttached,
            ByteRange { start: 0, end: 1 },
        );
    }

    /// The order of two findings that start at the same byte is the order of the table.
    #[test]
    fn the_order_of_the_kinds_is_the_order_of_the_table() {
        for (place, (kind, ..)) in TABLE.iter().enumerate() {
            assert_eq!(usize::from(kind.order()), place, "{}", kind.as_str());
        }
    }
}
