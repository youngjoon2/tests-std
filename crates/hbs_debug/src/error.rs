//! The one error enum of the crate.

use hbs_schema::StepRef;
use hbs_text::LineId;

/// Why a call of this crate has no answer. Like the other error enums of the pure layer it
/// has no `Display`: the layer that shows it holds the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DebugError {
    /// A document or a basis names a file number that `Plan::files` of the plan does not have.
    NoSuchFile { file: u32 },
    /// Two documents, or two entries of a basis, name the same file number.
    FileTwice { file: u32 },
    /// A line mapping names the same old line twice. No breakpoint is moved by a first match
    /// (`quality-rules.md` FB-8).
    LineTwice { line: LineId },
    /// The plan holds a node of a kind this version does not know (`PlanNodeKind` is
    /// non-exhaustive). The node is named by its step reference; nothing is guessed about its
    /// places.
    UnknownNode { node: StepRef },
    /// Skeleton only: the body of this call is not in this stage yet. The implementation
    /// package S3-N7 removes this variant together with the stubs (section 9).
    NotInThisStage,
}
