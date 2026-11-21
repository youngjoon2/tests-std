//! Property tests of 10.6 with a fixed seed: every run draws the same cases, so a failure is
//! seen again on the next run and on every machine.
//!
//! - A text compared with itself, or with the same bytes under other ids (number 8, I1).
//! - A text and the text that edits make of it in a buffer: inserts, cuts and line moves
//!   (numbers 1 to 5, the count of number 6, 7, 9 for a second call, and 11).
//! - Small texts whose lines repeat, written with different endings, byte order marks and
//!   ids, against the independent reading of 10.4 in `reading` (numbers 6 and 9).

use std::collections::HashSet;
use std::sync::Arc;

use hbs_text::{LineId, LineLink, TextBuffer, TextDocument, compare_lines};
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, RngSeed};

use super::reading::{longest, read_links};
use super::{contents, links, with_fresh_ids};
use crate::support::{ids, parsed, patch, range_in, text, valid_call};

/// The seed of every property test in this module. The algorithm is named too, so that no
/// setting outside the test chooses another stream.
const SEED: u64 = 0x5333_4e38_7400_0001;

/// One edit of the edited texts: a text put in at a character boundary, the range between
/// two boundaries cut out, or a run of lines moved (all chosen by numbers, as in `support`).
#[derive(Clone, Debug)]
enum Edit {
    Put(usize, String),
    Cut(usize, usize),
    Move(usize, usize, usize),
}

fn edit() -> impl Strategy<Value = Edit> {
    prop_oneof![
        (any::<usize>(), text(6)).prop_map(|(at, put)| Edit::Put(at, put)),
        (any::<usize>(), any::<usize>()).prop_map(|(a, b)| Edit::Cut(a, b)),
        (any::<usize>(), any::<usize>(), any::<usize>()).prop_map(|(a, b, c)| Edit::Move(a, b, c)),
    ]
}

/// Makes the edit on the buffer. Each edit is one the buffer accepts.
fn make(buffer: &mut TextBuffer, edit: &Edit) {
    let current = buffer.snapshot();
    let done = match edit {
        Edit::Put(at, put) => {
            let at = range_in(current.as_str(), *at, *at).start;
            buffer.apply(&[patch(at, at, put)])
        }
        Edit::Cut(a, b) => {
            let cut = range_in(current.as_str(), *a, *b);
            buffer.apply(&[patch(cut.start, cut.end, "")])
        }
        Edit::Move(a, b, c) => {
            let (lines, by) = valid_call(current.lines().len(), *a, *b, *c);
            buffer.move_lines(lines, by)
        }
    };
    assert!(done.is_ok(), "{edit:?} on {:?}: {done:?}", current.as_str());
}

/// The contents of the lines of the small texts: few, so that lines repeat, and with the
/// bytes the unit of 10.4 sees: an empty content, a trailing space, a lone carriage return and
/// a U+FEFF that is not at the start. None ends with a carriage return or starts with U+FEFF,
/// so every ending and byte order mark that `written` puts around them keeps them as they are.
const CONTENTS: [&str; 6] = ["a", "b", "", "a ", "a\rb", "a\u{feff}"];

/// Up to seven lines, each one of `CONTENTS`, mostly `a` and `b`.
fn small_lines() -> impl Strategy<Value = Vec<&'static str>> {
    proptest::collection::vec(
        prop_oneof![
            4 => Just(CONTENTS[0]),
            3 => Just(CONTENTS[1]),
            1 => Just(CONTENTS[2]),
            1 => Just(CONTENTS[3]),
            1 => Just(CONTENTS[4]),
            1 => Just(CONTENTS[5]),
        ],
        0..=7,
    )
}

/// How one text is written: whether it starts with a byte order mark, and one number per line
/// for its ending (LF, CR LF, or none on the last line when it has content).
fn writing() -> impl Strategy<Value = (bool, Vec<u8>)> {
    (any::<bool>(), proptest::collection::vec(any::<u8>(), 7))
}

/// The bytes of lines with these contents, written as `how` says.
fn written(lines: &[&str], how: &(bool, Vec<u8>)) -> String {
    let (mark, endings) = how;
    let mut bytes = String::new();
    if *mark && !lines.is_empty() {
        bytes.push('\u{feff}');
    }
    for (at, content) in lines.iter().enumerate() {
        bytes.push_str(content);
        let last = at + 1 == lines.len();
        bytes.push_str(match endings[at % endings.len()] % 3 {
            1 => "\r\n",
            2 if last && !content.is_empty() => "",
            _ => "\n",
        });
    }
    bytes
}

/// The parsed document of lines with these contents, written as `how` says.
fn document_of(lines: &[&str], how: &(bool, Vec<u8>)) -> TextDocument {
    let document = parsed(written(lines, how).as_bytes());
    assert_eq!(contents(&document), lines, "{:?}", document.as_str());
    document
}

/// Guarantees 1 to 5 and 7 of 10.6 for one answer, read from the two documents.
fn check_guarantees(old: &TextDocument, new: &TextDocument, links: &[LineLink]) {
    let (old_contents, new_contents) = (contents(old), contents(new));
    assert_eq!(links.len(), old.lines().len(), "1: one answer per old line");
    let mut linked: Vec<(usize, usize)> = Vec::new();
    for (at_old, link) in links.iter().enumerate() {
        let (LineLink::Same(id) | LineLink::Moved(id)) = *link else {
            continue;
        };
        let holding: Vec<usize> = (0..new.lines().len())
            .filter(|&at| new.lines()[at].id == id)
            .collect();
        let [at_new] = holding[..] else {
            panic!("2: old line {} links to {holding:?} new lines", at_old + 1);
        };
        assert_eq!(
            old_contents[at_old],
            new_contents[at_new],
            "2: old line {} and new line {} differ",
            at_old + 1,
            at_new + 1
        );
        let numbered_alike = old.lines()[at_old].number == new.lines()[at_new].number;
        assert_eq!(
            matches!(link, LineLink::Same(_)),
            numbered_alike,
            "3: old line {}",
            at_old + 1
        );
        linked.push((at_old, at_new));
    }
    let targets: HashSet<usize> = linked.iter().map(|&(_, at_new)| at_new).collect();
    assert_eq!(
        targets.len(),
        linked.len(),
        "4: two old lines on one new line"
    );
    assert!(
        linked.windows(2).all(|two| two[0].1 < two[1].1),
        "5: the linked lines are not in the same order: {linked:?}"
    );
    for (at_old, content) in old_contents.iter().enumerate() {
        if !new_contents.contains(content) {
            assert_eq!(links[at_old], LineLink::Gone, "7: old line {}", at_old + 1);
        }
    }
    for (at_new, content) in new_contents.iter().enumerate() {
        if !old_contents.contains(content) {
            assert!(!targets.contains(&at_new), "7: new line {}", at_new + 1);
        }
    }
}

/// The length of the longest common subsequence of two lists, by the textbook table (for
/// texts too long to list every common subsequence of).
fn longest_by_table(old: &[&str], new: &[&str]) -> usize {
    let mut table = vec![vec![0usize; new.len() + 1]; old.len() + 1];
    for (at_old, a) in old.iter().enumerate() {
        for (at_new, b) in new.iter().enumerate() {
            table[at_old + 1][at_new + 1] = if a == b {
                table[at_old][at_new] + 1
            } else {
                table[at_old][at_new + 1].max(table[at_old + 1][at_new])
            };
        }
    }
    table[old.len()][new.len()]
}

fn same_everywhere(document: &TextDocument) -> Vec<LineLink> {
    ids(document).into_iter().map(LineLink::Same).collect()
}

fn linked_count(links: &[LineLink]) -> usize {
    links.iter().filter(|link| **link != LineLink::Gone).count()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Fixed(SEED),
        ..ProptestConfig::default()
    })]

    /// 10.6 number 8 and I1: a text compared with itself, with a copy of itself, or with the
    /// same bytes under other ids links old line `k` to new line `k` as `Same`.
    #[test]
    fn a_text_compared_with_itself_links_each_line_to_its_own_place(written in text(40)) {
        let document = parsed(written.as_bytes());
        let fresh = with_fresh_ids(&written);
        prop_assert_eq!(compare_lines(&document, &document), Ok(same_everywhere(&document)));
        prop_assert_eq!(compare_lines(&document, &document.clone()), Ok(same_everywhere(&document)));
        prop_assert_eq!(compare_lines(&document, &fresh), Ok(same_everywhere(&fresh)));
        prop_assert_eq!(compare_lines(&fresh, &document), Ok(same_everywhere(&document)));
    }

    /// A text and what inserts, cuts and line moves in its buffer make of it. The answer keeps
    /// guarantees 1 to 5 and 7, links as many lines as the longest common subsequence has
    /// (number 6), is the same on a second call (number 9), and leaves both texts and the
    /// buffer as they were (number 11).
    #[test]
    fn a_text_and_its_edits_link_only_lines_of_the_same_content_in_order(
        first in text(40),
        edits in proptest::collection::vec(edit(), 1..8),
    ) {
        let old = parsed(first.as_bytes());
        let mut buffer = TextBuffer::new(old.clone());
        for edit in &edits {
            make(&mut buffer, edit);
        }
        let new = buffer.snapshot();
        let (old_before, buffer_before) = (old.clone(), buffer.clone());

        let answer = links(&old, &new);
        check_guarantees(&old, &new, &answer);
        prop_assert_eq!(
            linked_count(&answer),
            longest_by_table(&contents(&old), &contents(&new))
        );
        prop_assert_eq!(compare_lines(&old, &new), Ok(answer));
        prop_assert_eq!(&old, &old_before);
        prop_assert_eq!(&buffer, &buffer_before);
        prop_assert!(Arc::ptr_eq(&buffer.snapshot(), &new));
    }

    /// Small texts whose lines repeat. Each text is written twice, with other endings and byte
    /// order marks, and the second writing has fresh ids. Every pairing of the old and new
    /// writings gives the answer of the independent reading with the ids of its new text, also
    /// when called again (number 9); that answer links as many lines as the longest common
    /// subsequence of all has (number 6) and keeps guarantees 1 to 5 and 7. The two writings
    /// of one text are each other's same lines (number 8).
    #[test]
    fn small_texts_link_as_the_independent_reading_chooses(
        old_lines in small_lines(),
        new_lines in small_lines(),
        old_writings in (writing(), writing()),
        new_writings in (writing(), writing()),
    ) {
        let olds = [
            document_of(&old_lines, &old_writings.0),
            with_fresh_ids(&written(&old_lines, &old_writings.1)),
        ];
        let news = [
            document_of(&new_lines, &new_writings.0),
            with_fresh_ids(&written(&new_lines, &new_writings.1)),
        ];
        prop_assert_eq!(contents(&olds[1]), old_lines.clone());
        prop_assert_eq!(contents(&news[1]), new_lines.clone());
        let most = longest(&old_lines, &new_lines);
        for old in &olds {
            for new in &news {
                let new_ids: Vec<LineId> = ids(new);
                let expected = read_links(&old_lines, &new_lines, &new_ids);
                let answer = links(old, new);
                prop_assert_eq!(&answer, &expected, "{:?} against {:?}", old.as_str(), new.as_str());
                prop_assert_eq!(linked_count(&answer), most);
                check_guarantees(old, new, &answer);
            }
        }
        prop_assert_eq!(links(&olds[0], &news[0]), links(&olds[0], &news[0]));
        prop_assert_eq!(compare_lines(&olds[0], &olds[1]), Ok(same_everywhere(&olds[1])));
        prop_assert_eq!(compare_lines(&news[1], &news[0]), Ok(same_everywhere(&news[0])));
    }
}
