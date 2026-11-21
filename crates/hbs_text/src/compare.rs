//! The line comparison: links each line of an old text to a line of a new text by its content
//! (contract 13 widened in stage 3, section 10 of the description document).
//!
//! The comparison reads two snapshots and changes nothing. It sees the content of each line
//! (without the line ending and, on line 1, without the byte order mark) and no line id. Its
//! links are a longest common subsequence of the two lists of contents, chosen by the rule of
//! section 10.4; its cost is bounded by [`COMPARE_CELLS`] (section 10.5).

use crate::document::{LineId, TextDocument};

/// The most cells one comparison works through: the lines of the old middle times the lines
/// of the new middle, the middle being what is left of each text once the lines that are the
/// same at the start and at the end of both are set aside (section 10.5 of the description
/// document). When there are more, the comparison answers [`CompareError::OverLimit`] and
/// links no line. A code constant, not a setting.
pub const COMPARE_CELLS: usize = 2048 * 2048;

/// What became of one line of the old text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineLink {
    /// Linked to the line of the new text with this id. The two lines have the same content
    /// and the same number (`같음`).
    Same(LineId),
    /// Linked to the line of the new text with this id. The two lines have the same content
    /// and different numbers (`옮겨짐`).
    Moved(LineId),
    /// Linked to no line of the new text (`사라짐`).
    Gone,
}

/// Why a comparison has no answer for each line. Like the other error enums of this crate it
/// has no `Display`: the layer that shows it holds the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareError {
    /// The middle of the two texts has more cells than [`COMPARE_CELLS`]: `old_lines` lines of
    /// the old text times `new_lines` lines of the new one (section 10.5). No line has an
    /// answer, so no line is gone; the screen text is `쓸 수 없음(비교 한도를 넘음)`.
    OverLimit { old_lines: usize, new_lines: usize },
    /// Skeleton only: [`compare_lines`] has no body in this stage yet. The implementation
    /// package S3-N8t removes this variant together with the stub (section 10.9).
    NotInThisStage,
}

/// Compares the lines of `old` with the lines of `new`. On success the answer has one
/// [`LineLink`] per line of `old`, in the order of [`TextDocument::lines`] of `old`; a new line
/// that no old line links to does not appear in it. Neither text, nor any buffer, its revision
/// or its history, changes (section 10.6 of the description document).
///
/// Skeleton: every call answers [`CompareError::NotInThisStage`] until the implementation
/// package S3-N8t fills the body.
pub fn compare_lines(
    old: &TextDocument,
    new: &TextDocument,
) -> Result<Vec<LineLink>, CompareError> {
    let _ = (old, new);
    Err(CompareError::NotInThisStage)
}
