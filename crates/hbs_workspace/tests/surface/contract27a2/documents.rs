//! The documents surface of row a2 (`hbs_workspace.md` 27.17 to 27.19): the line-length limit
//! with its copy and evidence tests (decision GD-21 of S2-CG decisions 20), the two new open
//! errors, and the call of the line move. That the move is a stage stub is the business of
//! `tests/lines` (S2-CG decisions 9).

use std::ops::Range;
use std::sync::Arc;

use gpui::Context;
use hbs_text::{EditError, Revision};
use hbs_workspace::{
    DOCUMENT_MAX_BYTES, DocumentId, DocumentSnapshot, Documents, EditFailure, LINE_MAX_BYTES,
    OpenError,
};

const QUALITY_RULES: &str = include_str!("../../../../../docs/architecture/quality-rules.md");
const UX: &str = include_str!("../../../../../docs/spec/ux.md");
const ADR: &str = include_str!("../../../../../docs/adr/0029-line-length-limit.md");

/// GD-21: 64 KiB, written here by hand.
#[test]
fn the_line_limit_is_sixty_four_kibibytes() {
    assert_eq!(LINE_MAX_BYTES, 65_536);
    const { assert!(LINE_MAX_BYTES < DOCUMENT_MAX_BYTES) };
}

/// The rule, the screen standard and the decision record name the same limit and the same
/// constant: ER-6 lists the line as the third reason an open fails by size, `ux.md` 4.7 gives
/// the number, and ADR 0029 records the decision.
#[test]
fn the_documents_name_the_line_limit() {
    let er6 = line_of(QUALITY_RULES, "| ER-6 |");
    assert!(er6.contains("hbs_workspace::LINE_MAX_BYTES"), "{er6}");
    assert!(er6.contains("64 KiB"), "{er6}");
    assert!(er6.contains("OpenError::LineTooLong"), "{er6}");
    let limits = section(UX, "### 4.7 ");
    assert!(limits.contains("64 KiB"), "{limits}");
    assert!(limits.contains("줄 길이의 한도"), "{limits}");
    assert!(ADR.contains("`LINE_MAX_BYTES = 64 KiB`"));
    assert!(ADR.contains("GD-21"));
}

/// The two open errors row a2 adds, built with the fields the contract lists.
#[test]
fn the_new_open_errors_carry_their_fields() {
    let too_long = OpenError::LineTooLong {
        line: 3,
        bytes: LINE_MAX_BYTES + 1,
        limit: LINE_MAX_BYTES,
    };
    let refused = OpenError::Buffer(EditError::Exhausted);
    assert_ne!(too_long, refused);
    match too_long {
        OpenError::LineTooLong { line, bytes, limit } => {
            assert_eq!((line, bytes, limit), (3, 65_537, 65_536));
        }
        other => panic!("not a long line: {other:?}"),
    }
    assert_eq!(refused, OpenError::Buffer(EditError::Exhausted));
}

/// `move_lines` as a function pointer: the kit's row numbers (`u32`) and steps (`i32`), the
/// answer of `edit`.
type MoveCall = fn(
    &mut Documents,
    DocumentId,
    Revision,
    Range<u32>,
    i32,
    &mut Context<Documents>,
) -> Result<Arc<DocumentSnapshot>, EditFailure>;

#[test]
fn the_line_move_has_its_listed_signature() {
    let _: MoveCall = Documents::move_lines;
}

/// The line of `text` that starts with `head`.
fn line_of<'a>(text: &'a str, head: &str) -> &'a str {
    match text.lines().find(|line| line.starts_with(head)) {
        Some(line) => line,
        None => panic!("no line starts with {head:?}"),
    }
}

/// The section of `text` from the heading line that starts with `head` to the next heading of
/// the same or a higher level.
fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let Some(start) = text.find(&format!("\n{head}")) else {
        panic!("no heading {head:?}");
    };
    let level = head.chars().take_while(|&c| c == '#').count();
    let body = &text[start + 1..];
    let end = body
        .match_indices("\n#")
        .find(|(at, _)| {
            let hashes = body[at + 1..].chars().take_while(|&c| c == '#').count();
            hashes <= level
        })
        .map_or(body.len(), |(at, _)| at);
    &body[..end]
}
