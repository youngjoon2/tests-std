//! The stage-3 skeleton of the line comparison (`hbs_text.md` 10.9). The contract row
//! (package S3-C4, row t) adds `compare_lines` without a body: every call answers
//! `CompareError::NotInThisStage`. The implementation package S3-N8t removes this module
//! together with the stub and tests section 10 in its place.

use hbs_text::{CompareError, TextDocument, compare_lines};

use crate::support::parsed;

/// `count` lines, each holding `content`, each ended by a line feed.
fn repeated(content: &str, count: usize) -> TextDocument {
    parsed(format!("{content}\n").repeat(count).as_bytes())
}

/// Pairs of the case table of 10.8, empty sides, and the two pairs around the limit of 10.5:
/// a middle of exactly `COMPARE_CELLS` cells and one of more. A stub that answers anything
/// else for any of them (a list of links, an over-limit answer) or panics fails here.
#[test]
fn every_comparison_answers_the_stage_error() {
    let pairs: Vec<(TextDocument, TextDocument)> = vec![
        (parsed(b"a\nb\nc\n"), parsed(b"a\nb\nc\n")),
        (parsed(b"a\nb\nc\n"), parsed(b"a\nx\nb\nc\n")),
        (parsed(b"a\nb\nc\n"), parsed(b"a\nc\n")),
        (parsed(b"a\nb\nc\n"), parsed(b"a\nB\nc\n")),
        (parsed(b"a\nb\nc\n"), parsed(b"c\na\nb\n")),
        (parsed(b"a\na\n"), parsed(b"a\n")),
        (parsed(b"a\r\nb\r\n"), parsed(b"a\nb\n")),
        (parsed(b"\xEF\xBB\xBFa\nb\n"), parsed(b"a\nb\n")),
        (parsed(b""), parsed(b"a\n")),
        (parsed(b"a\n"), parsed(b"")),
        (parsed(b""), parsed(b"")),
        (repeated("a", 2048), repeated("b", 2048)),
        (repeated("a", 2049), repeated("b", 2048)),
    ];
    for (old, new) in &pairs {
        assert_eq!(
            compare_lines(old, new),
            Err(CompareError::NotInThisStage),
            "old {} lines, new {} lines, old starting {:?}",
            old.lines().len(),
            new.lines().len(),
            old.as_bytes().get(..8)
        );
    }
}
