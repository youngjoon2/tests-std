//! The fixed names of the findings this crate reports.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;

/// A kind of finding of the syntax layer. [`ScriptKind::as_str`] is the fixed name that a
/// [`Diagnostic`] of this crate carries in its `kind`.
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
    /// Valid HBT 1 that the stage-1 subset does not hold. The contracts that widen the subset
    /// remove it.
    NotSupportedYet,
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
        }
    }

    /// The layer of the kind (contract 15, section 7): `syntax` when the text of the line
    /// alone decides it, `structure` when the relation to other lines does.
    fn layer(self) -> Layer {
        match self {
            ScriptKind::TitleDuplicate
            | ScriptKind::SectionOrder
            | ScriptKind::IndentNotMultiple
            | ScriptKind::IndentJump
            | ScriptKind::OrphanIndent
            | ScriptKind::ChildNotAllowed => Layer::Structure,
            ScriptKind::VersionUnknown
            | ScriptKind::UnknownKeyword
            | ScriptKind::NumberInvalid
            | ScriptKind::LineInvalid
            | ScriptKind::TabInIndent
            | ScriptKind::TabInLine
            | ScriptKind::SpaceNotAscii
            | ScriptKind::QuoteNotAscii
            | ScriptKind::ConflictMarker
            | ScriptKind::NotSupportedYet => Layer::Syntax,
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
        }
    }
}

/// A finding of this crate. Every finding of this crate is an error and carries no data.
pub(crate) fn diagnostic(kind: ScriptKind, range: ByteRange) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: kind.layer(),
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.message().to_owned(),
        data: DiagnosticData::None,
    }
}
