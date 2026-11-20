//! Helpers of the tests: building values, reading results back, the generated texts and an
//! independent reading of the line rules (section 3 of the description document). Nothing
//! here is the code under test.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

use hbs_text::{ByteRange, LineEnding, LineId, Patch, TextDocument};
use proptest::prelude::*;

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

pub fn patch(start: usize, end: usize, text: &str) -> Patch {
    Patch {
        range: range(start, end),
        text: text.to_owned(),
    }
}

/// The document of bytes the test knows to be UTF-8.
pub fn parsed(bytes: &[u8]) -> TextDocument {
    TextDocument::parse(bytes)
        .unwrap_or_else(|error| panic!("the test bytes {bytes:?} are not a document: {error:?}"))
}

pub fn ids(document: &TextDocument) -> Vec<LineId> {
    document.lines().iter().map(|line| line.id).collect()
}

/// Number, range, content and ending of every line, in line order: a line without its id.
pub type Shape = (usize, ByteRange, ByteRange, LineEnding);

pub fn shape(document: &TextDocument) -> Vec<Shape> {
    document
        .lines()
        .iter()
        .map(|line| (line.number, line.range, line.content, line.ending))
        .collect()
}

/// The lines of section 3, read from the bytes one at a time: a line ends after each line
/// feed; CR LF is one ending; a byte order mark at the start is in the range of line 1 and
/// not in its content.
pub fn expected_shape(bytes: &[u8]) -> Vec<Shape> {
    let mark = usize::from(bytes.starts_with(b"\xEF\xBB\xBF")) * 3;
    let mut shapes = Vec::new();
    let mut start = 0;
    for (at, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' {
            let crlf = at > start && bytes[at - 1] == b'\r';
            let content_end = if crlf { at - 1 } else { at };
            let ending = if crlf {
                LineEnding::CrLf
            } else {
                LineEnding::Lf
            };
            let content_start = if start == 0 { mark } else { start };
            shapes.push((
                shapes.len() + 1,
                range(start, at + 1),
                range(content_start, content_end),
                ending,
            ));
            start = at + 1;
        }
    }
    if start < bytes.len() {
        let content_start = if start == 0 { mark } else { start };
        shapes.push((
            shapes.len() + 1,
            range(start, bytes.len()),
            range(content_start, bytes.len()),
            LineEnding::None,
        ));
    }
    shapes
}

/// Where the id of a line of a result comes from: the line at this index of the document
/// before, or none of its lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    Old(usize),
    New,
}

/// For each line of `after`, which line of `before` had its id. Also checks that the ids of
/// `after` differ from each other.
pub fn kept(before: &TextDocument, after: &TextDocument) -> Vec<Kept> {
    let index: HashMap<LineId, usize> = before
        .lines()
        .iter()
        .enumerate()
        .map(|(at, line)| (line.id, at))
        .collect();
    let all = ids(after);
    for (at, id) in all.iter().enumerate() {
        assert!(
            !all[..at].contains(id),
            "line {} repeats an id of an earlier line",
            at + 1
        );
    }
    all.iter()
        .map(|id| index.get(id).map_or(Kept::New, |&at| Kept::Old(at)))
        .collect()
}

/// The character boundaries of a text, its end included.
pub fn boundaries(text: &str) -> Vec<usize> {
    text.char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect()
}

/// A range between two character boundaries of `text`, chosen by two numbers.
pub fn range_in(text: &str, a: usize, b: usize) -> ByteRange {
    let points = boundaries(text);
    let (a, b) = (points[a % points.len()], points[b % points.len()]);
    range(a.min(b), a.max(b))
}

/// A line move that 4.8 number 1 allows on a document of `count` lines, chosen by three
/// numbers: the run of lines (it may be empty), then the place it starts at after the move (it
/// may be its own place).
pub fn valid_call(count: usize, a: usize, b: usize, c: usize) -> (Range<usize>, isize) {
    let (x, y) = (a % (count + 1), b % (count + 1));
    let lines = x.min(y)..x.max(y);
    let to = c % (count - lines.len() + 1);
    let by = to as isize - lines.start as isize;
    (lines, by)
}

/// Text made of what matters to lines: line feeds, CR LF, lone carriage returns, byte order
/// marks (also at the start), Hangul, a character outside the basic plane, ASCII and any
/// scalar value.
pub fn text(pieces: usize) -> impl Strategy<Value = String> {
    (
        any::<bool>(),
        proptest::collection::vec(
            prop_oneof![
                4 => Just("\n".to_owned()),
                2 => Just("\r\n".to_owned()),
                1 => Just("\r".to_owned()),
                1 => Just("\u{feff}".to_owned()),
                1 => Just("전원".to_owned()),
                1 => Just("\u{1f600}".to_owned()),
                4 => Just("ab".to_owned()),
                2 => any::<char>().prop_map(String::from),
            ],
            0..pieces,
        ),
    )
        .prop_map(|(mark, parts)| {
            let mark = if mark { "\u{feff}" } else { "" };
            format!("{mark}{}", parts.concat())
        })
}

/// Tests with texts of many MiB hold this lock while they run, so that the test threads do
/// not hold several such texts at once.
pub fn one_large_test_at_a_time() -> MutexGuard<'static, ()> {
    static LARGE: Mutex<()> = Mutex::new(());
    LARGE.lock().unwrap_or_else(PoisonError::into_inner)
}
