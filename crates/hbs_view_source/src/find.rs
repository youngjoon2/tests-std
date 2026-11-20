//! The matching rule of the find bar (`hbs_view_source.md` 3.4 item 2), a [starting value]:
//! the query as written, compared Unicode scalar by Unicode scalar (WU-7), left to right, the
//! matches not overlapping, the byte order mark never searched.
//!
//! The search runs on the background executor (PF-3). It reads every scalar of the text once
//! (Knuth, Morris and Pratt over the scalars), so its cost is the size of the text plus the
//! size of the query, whatever the two hold.

use std::ops::Range;

use hbs_text::TextDocument;

/// The scalar `c` compares as when case does not matter: its lower case when that is one
/// scalar, else `c` itself (`İ` U+0130 lower-cases to the two scalars `i̇` and compares as
/// itself). So a query and its matches have the same number of scalars.
fn fold(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(single), None) => single,
        _ => c,
    }
}

/// The matches of `query` in `text`, as byte ranges of `text`, in order. `None` for `text` is
/// a view that shows no text of its document: there is nothing to search.
pub(crate) fn matches<'a>(
    text: Option<&'a TextDocument>,
    query: &str,
    case_sensitive: bool,
) -> Matches<'a> {
    let (haystack, from) = match text {
        // The search starts after the byte order mark: it is not a caret place (46.5).
        Some(text) => (text.as_str(), text.bom().map_or(0, |bom| bom.end)),
        None => ("", 0),
    };
    let pattern: Vec<char> = query
        .chars()
        .map(|c| if case_sensitive { c } else { fold(c) })
        .collect();
    let failure = failure(&pattern);
    Matches {
        text: haystack,
        at: from,
        ring: vec![0; pattern.len()],
        pattern,
        failure,
        case_sensitive,
        read: 0,
        matched: 0,
    }
}

/// For each prefix of `pattern`, the length of its longest proper prefix that is also its
/// suffix (the failure table of Knuth, Morris and Pratt).
fn failure(pattern: &[char]) -> Vec<usize> {
    let mut table = vec![0; pattern.len()];
    let mut length = 0;
    for index in 1..pattern.len() {
        // `length < index`, so both indexes are inside `pattern` and `table`.
        while length > 0 && pattern[index] != pattern[length] {
            length = table[length - 1];
        }
        if pattern[index] == pattern[length] {
            length += 1;
        }
        table[index] = length;
    }
    table
}

/// The matches of one query in one text, found as they are asked for.
pub(crate) struct Matches<'a> {
    text: &'a str,
    /// The byte offset of the next scalar to read; always a scalar boundary.
    at: usize,
    /// The query's scalars, folded when case does not matter.
    pattern: Vec<char>,
    failure: Vec<usize>,
    case_sensitive: bool,
    /// The byte offsets of the last `pattern.len()` scalars read: scalar `n` at `n % len`.
    ring: Vec<usize>,
    /// The number of scalars read.
    read: usize,
    /// The number of the query's scalars that the last scalars read match; below the query's
    /// length between two calls.
    matched: usize,
}

impl Iterator for Matches<'_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Range<usize>> {
        let length = self.pattern.len();
        if length == 0 {
            // The widget sends no empty query (46.11); an empty one matches nothing.
            return None;
        }
        while let Some(scalar) = self.text[self.at..].chars().next() {
            let offset = self.at;
            self.at += scalar.len_utf8();
            let c = if self.case_sensitive {
                scalar
            } else {
                fold(scalar)
            };
            self.ring[self.read % length] = offset;
            self.read += 1;
            while self.matched > 0 && self.pattern[self.matched] != c {
                self.matched = self.failure[self.matched - 1];
            }
            if self.pattern[self.matched] == c {
                self.matched += 1;
            }
            if self.matched == length {
                // Matches do not overlap: the next one starts after this one's end. The match
                // is the last `length` scalars read, so `read >= length`.
                self.matched = 0;
                let start = self.ring[(self.read - length) % length];
                return Some(start..self.at);
            }
        }
        None
    }
}
