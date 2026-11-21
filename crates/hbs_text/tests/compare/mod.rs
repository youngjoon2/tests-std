//! `compare_lines` (section 10): the case table of 10.8 row by row with I1 and I2, the rows
//! at and over the limit, moved lines in a buffer, a comparison that changes nothing, and
//! property tests with a fixed seed: texts compared with themselves (10.6 number 8), texts and
//! their edits (numbers 1 to 5, 6 for the count, 7 and 11), and small texts against an
//! independent reading of 10.4 that lists every common subsequence (numbers 6 and 9).

mod cases;
mod properties;
mod reading;

use hbs_text::{LineId, LineLink, TextBuffer, TextDocument, compare_lines};

use crate::support::{parsed, patch};

/// One answer of the case table, written as the table writes it: `Same(k)` and `Moved(k)`
/// link to new line `k` (from 1).
#[derive(Clone, Copy, Debug)]
pub enum Want {
    Same(usize),
    Moved(usize),
    Gone,
}

/// The links a row of the table wants, with the ids of the lines of `new`.
pub fn wanted(new: &TextDocument, answers: &[Want]) -> Vec<LineLink> {
    let id = |number: usize| -> LineId {
        new.lines()
            .get(number - 1)
            .map(|line| line.id)
            .unwrap_or_else(|| panic!("the new text has no line {number}"))
    };
    answers
        .iter()
        .map(|answer| match *answer {
            Want::Same(number) => LineLink::Same(id(number)),
            Want::Moved(number) => LineLink::Moved(id(number)),
            Want::Gone => LineLink::Gone,
        })
        .collect()
}

/// The answer for two documents that the test knows to be within the limit.
pub fn links(old: &TextDocument, new: &TextDocument) -> Vec<LineLink> {
    compare_lines(old, new).unwrap_or_else(|error| {
        panic!(
            "{} old lines and {} new lines: {error:?}",
            old.lines().len(),
            new.lines().len()
        )
    })
}

/// The content of every line, in line order: its text without ending and byte order mark.
pub fn contents(document: &TextDocument) -> Vec<&str> {
    document
        .lines()
        .iter()
        .map(|line| {
            document
                .text(line.content)
                .unwrap_or_else(|| panic!("line {} has no content text", line.number))
        })
        .collect()
}

/// A document of these bytes whose line ids are none of those `parse` gives them: the text
/// is written into a buffer, all of it is cut, and it is written in again, so every line has a
/// new id (4.3 numbers 4 to 6).
pub fn with_fresh_ids(text: &str) -> TextDocument {
    let first = parsed(text.as_bytes());
    let mut buffer = TextBuffer::new(first.clone());
    for edit in [patch(0, text.len(), ""), patch(0, 0, text)] {
        let done = buffer.apply(&[edit]);
        assert!(done.is_ok(), "{text:?}: {done:?}");
    }
    let fresh = (*buffer.snapshot()).clone();
    assert_eq!(fresh.as_str(), text);
    for line in fresh.lines() {
        assert!(
            first.lines().iter().all(|other| other.id != line.id),
            "{text:?}: line {} kept a parsed id",
            line.number
        );
    }
    fresh
}
