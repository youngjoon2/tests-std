//! The hand-written copy of the part-1 values of the source view, each with the sentence that
//! states it (S2-CG plan 5.3, G-3; written by contract row c1).
//!
//! Written by hand from design 6.2, `ux.md` 4.2 and 4.8, and `hbs_view_source.md` 4, not
//! copied from the product constants. A wave package can change the product constants but
//! not these copies, so a silent change of a value or a text fails the copy test; the
//! evidence test reads each quoted document and fails when the sentence is no longer under
//! its heading or no longer states the value.
//!
//! The stage-stub text is not here: a stub leaves with the package that writes its body
//! (S2-CG decisions 9).

use hbs_ui::editor::LineBreak;

/// The part-1 values the view gives the widget, and the texts it gives a showing place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part1Values {
    /// `SOURCE_INDENT_DEFAULT`.
    pub indent_default: u8,
    /// `SOURCE_COMMENT_PREFIX`.
    pub comment_prefix: &'static str,
    /// `SOURCE_DEFAULT_LINE_BREAK`.
    pub line_break: LineBreak,
    /// `NOTICE_TARGET_GONE`, the text of `SourceNotice::TargetGone`.
    pub notice_target_gone: &'static str,
    /// `ERROR_UNKNOWN_DOCUMENT`, the text of `SourceViewError::UnknownDocument`.
    pub error_unknown_document: &'static str,
}

/// The document a quotation is taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// `docs/design/06-script-format.md`.
    Design6,
    /// `docs/spec/ux.md`.
    Ux,
}

/// What a quotation is evidence of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    IndentDefault,
    CommentPrefix,
    LineBreak,
}

/// A sentence of a document, found under the heading line `heading` (written exactly, `#`
/// marks included) and before the next heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quote {
    pub fact: Fact,
    pub source: Source,
    pub heading: &'static str,
    pub sentence: &'static str,
}

/// The values, by hand.
pub fn expected_part1_values() -> Part1Values {
    Part1Values {
        indent_default: 2,
        comment_prefix: "#",
        line_break: LineBreak::Lf,
        notice_target_gone: "가려는 자리가 글에 없습니다",
        error_unknown_document: "문서가 열려 있지 않습니다",
    }
}

/// The sentences that state the three editor options. The two texts have their evidence in
/// the message table of `hbs_view_source.md` 4, which the evidence test reads by constant
/// name.
pub fn part1_quotes() -> Vec<Quote> {
    const DESIGN_6_2: &str = "## 6.2 줄, 들여쓰기, 이름";
    const UX_4_2: &str = "### 4.2 Tab, 줄바꿈, 클립보드, 되돌리기 [요구]";
    const UX_4_8: &str = "### 4.8 완성, 진단, outline (2단계)";
    vec![
        Quote {
            fact: Fact::IndentDefault,
            source: Source::Design6,
            heading: DESIGN_6_2,
            sentence: "도구는 2칸을 쓴다.",
        },
        Quote {
            fact: Fact::IndentDefault,
            source: Source::Ux,
            heading: UX_4_8,
            sentence: "원문 뷰는 2칸으로 시작한다",
        },
        Quote {
            fact: Fact::IndentDefault,
            source: Source::Ux,
            heading: UX_4_8,
            sentence: "TOML 파일은 2칸이다.",
        },
        Quote {
            fact: Fact::CommentPrefix,
            source: Source::Design6,
            heading: DESIGN_6_2,
            sentence: "`#`은 줄 머리 또는 공백 뒤에서 주석을 시작한다",
        },
        Quote {
            fact: Fact::LineBreak,
            source: Source::Ux,
            heading: UX_4_2,
            sentence: "원문 뷰(계약 28)가 주는 그 값은 LF다.",
        },
    ]
}

/// The rows of the message table of `hbs_view_source.md` 4 that name a constant: the
/// constant's name and its text.
pub fn expected_message_rows() -> [(&'static str, &'static str); 2] {
    [
        ("NOTICE_TARGET_GONE", "가려는 자리가 글에 없습니다"),
        ("ERROR_UNKNOWN_DOCUMENT", "문서가 열려 있지 않습니다"),
    ]
}
