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
    /// Valid HBT 1 that the stage-1 subset does not hold. It is not the stage stub: the
    /// contracts that widen the subset remove it.
    NotSupportedYet,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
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
            ScriptKind::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// The one diagnostic a body of the skeleton answers with. `body` is the path of the function
/// that is not written yet.
pub(crate) fn stage_stub(body: &str) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Syntax,
        kind: DiagnosticKind(ScriptKind::NotInThisStage.as_str()),
        range: ByteRange { start: 0, end: 0 },
        message: format!("{body} is not written in this stage"),
        data: DiagnosticData::None,
    }
}
