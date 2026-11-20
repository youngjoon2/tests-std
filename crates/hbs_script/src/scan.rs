//! The tokens of a line (contract 15, section 3.2), the pieces of an action line (5.3), and
//! the letters a line may not hold outside quotes (5.2).
//!
//! Every offset here is an offset of the whole source text the scan was made on, so the
//! ranges are document ranges for a line and text ranges for a condition string.

use hbs_schema::{Name, Spanned};
use hbs_text::ByteRange;

use crate::kind::ScriptKind;

/// The quote that opens a quoted stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Double,
    Single,
}

/// A quoted stretch: from its opening quote to the byte after its closing quote. A stretch
/// that no quote closes runs to the end of the scanned text and is not `closed`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Quoted {
    pub(crate) range: ByteRange,
    pub(crate) mark: Mark,
    pub(crate) closed: bool,
}

/// The tokens of a stretch of text, and the quoted stretches inside them, both in text order.
pub(crate) struct Scan {
    pub(crate) tokens: Vec<ByteRange>,
    pub(crate) quoted: Vec<Quoted>,
}

impl Scan {
    /// Reads `source[start..end]`. A token is a run of bytes other than U+0020; a U+0020 inside
    /// a quoted stretch does not end it. With `comments`, a `#` that is the first byte of a
    /// token starts a comment, which runs to `end` and holds no token.
    ///
    /// `start` and `end` lie on character boundaries of `source`.
    pub(crate) fn read(source: &str, start: usize, end: usize, comments: bool) -> Scan {
        let bytes = source.as_bytes();
        let mut tokens = Vec::new();
        let mut quoted = Vec::new();
        let mut at = start;
        while at < end {
            if bytes[at] == b' ' {
                at += 1;
                continue;
            }
            if comments && bytes[at] == b'#' {
                break;
            }
            let token_start = at;
            while at < end && bytes[at] != b' ' {
                let stretch = match bytes[at] {
                    b'"' => double_quoted(bytes, at, end),
                    b'\'' => single_quoted(bytes, at, end),
                    _ => {
                        at += 1;
                        continue;
                    }
                };
                at = stretch.range.end;
                quoted.push(stretch);
            }
            tokens.push(ByteRange {
                start: token_start,
                end: at,
            });
        }
        Scan { tokens, quoted }
    }

    /// The code: from the start of the first token to the end of the last one. `None` when
    /// there is no token.
    pub(crate) fn code(&self) -> Option<ByteRange> {
        match (self.tokens.first(), self.tokens.last()) {
            (Some(first), Some(last)) => Some(ByteRange {
                start: first.start,
                end: last.end,
            }),
            _ => None,
        }
    }

    /// The quoted stretches that start inside `range`. A stretch never crosses the edge of a
    /// token or of a piece, so these are the stretches of that token or piece.
    pub(crate) fn quoted_in(&self, range: ByteRange) -> &[Quoted] {
        let from = self
            .quoted
            .partition_point(|stretch| stretch.range.start < range.start);
        let to = self
            .quoted
            .partition_point(|stretch| stretch.range.start < range.end);
        &self.quoted[from..to]
    }

    /// The pieces of an action line: the tokens, where every `=` outside a quoted stretch is
    /// a piece of its own and cuts its token (`voltage=12V` is `voltage`, `=`, `12V`).
    pub(crate) fn split_at_equals(&self, source: &str) -> Vec<ByteRange> {
        let bytes = source.as_bytes();
        let mut pieces = Vec::new();
        for token in &self.tokens {
            let mut stretches = self.quoted_in(*token).iter().peekable();
            let mut piece_start = token.start;
            let mut at = token.start;
            while at < token.end {
                if let Some(stretch) = stretches.next_if(|stretch| stretch.range.start == at) {
                    at = stretch.range.end;
                    continue;
                }
                if bytes[at] == b'=' {
                    if piece_start < at {
                        pieces.push(ByteRange {
                            start: piece_start,
                            end: at,
                        });
                    }
                    pieces.push(ByteRange {
                        start: at,
                        end: at + 1,
                    });
                    piece_start = at + 1;
                }
                at += 1;
            }
            if piece_start < token.end {
                pieces.push(ByteRange {
                    start: piece_start,
                    end: token.end,
                });
            }
        }
        pieces
    }

    /// The first letter of the code, outside quoted stretches, that a line may not hold: a
    /// tab, a space that is not ASCII, or a curly quote. Its kind and its range.
    pub(crate) fn foreign_letter(&self, source: &str) -> Option<(ScriptKind, ByteRange)> {
        let code = self.code()?;
        let mut stretches = self.quoted.iter().peekable();
        for (offset, letter) in source[code.start..code.end].char_indices() {
            let at = code.start + offset;
            while stretches
                .next_if(|stretch| stretch.range.end <= at)
                .is_some()
            {}
            if stretches
                .peek()
                .is_some_and(|stretch| stretch.range.start <= at)
            {
                continue;
            }
            let kind = match letter {
                '\t' => ScriptKind::TabInLine,
                '\u{a0}' | '\u{3000}' => ScriptKind::SpaceNotAscii,
                '\u{2018}' | '\u{2019}' | '\u{201c}' | '\u{201d}' => ScriptKind::QuoteNotAscii,
                _ => continue,
            };
            return Some((
                kind,
                ByteRange {
                    start: at,
                    end: at + letter.len_utf8(),
                },
            ));
        }
        None
    }
}

/// From a `"` to the next `"` that no `\` escapes. A `\` makes the next byte part of the
/// stretch: skipping one byte skips the whole next character as far as quotes go, because the
/// later bytes of a character are never `"` or `\`.
fn double_quoted(bytes: &[u8], open: usize, end: usize) -> Quoted {
    let mut at = open + 1;
    while at < end {
        match bytes[at] {
            b'\\' => at += 2,
            b'"' => return closed(open, at + 1, Mark::Double),
            _ => at += 1,
        }
    }
    unclosed(open, end, Mark::Double)
}

/// From a `'` to the next `'`. Two quotes in a row inside the stretch are one quote and do
/// not end it.
fn single_quoted(bytes: &[u8], open: usize, end: usize) -> Quoted {
    let mut at = open + 1;
    while at < end {
        if bytes[at] == b'\'' {
            if at + 1 < end && bytes[at + 1] == b'\'' {
                at += 2;
                continue;
            }
            return closed(open, at + 1, Mark::Single);
        }
        at += 1;
    }
    unclosed(open, end, Mark::Single)
}

fn closed(start: usize, end: usize, mark: Mark) -> Quoted {
    Quoted {
        range: ByteRange { start, end },
        mark,
        closed: true,
    }
}

fn unclosed(start: usize, end: usize, mark: Mark) -> Quoted {
    Quoted {
        range: ByteRange { start, end },
        mark,
        closed: false,
    }
}

/// A run of pieces to read values and conditions from: the tokens of a line, the pieces of an
/// action line, or the tokens of a condition. Indexing past the end gives nothing.
pub(crate) struct Pieces<'a> {
    pub(crate) source: &'a str,
    pub(crate) ranges: &'a [ByteRange],
    pub(crate) scan: &'a Scan,
}

impl<'a> Pieces<'a> {
    pub(crate) fn len(&self) -> usize {
        self.ranges.len()
    }

    pub(crate) fn range(&self, at: usize) -> Option<ByteRange> {
        self.ranges.get(at).copied()
    }

    pub(crate) fn text(&self, at: usize) -> Option<&'a str> {
        self.range(at)
            .map(|range| &self.source[range.start..range.end])
    }

    /// Whether piece `at` is exactly `word`.
    pub(crate) fn is(&self, at: usize, word: &str) -> bool {
        self.text(at) == Some(word)
    }

    /// Piece `at` as a name, when it is one.
    pub(crate) fn name(&self, at: usize) -> Option<Spanned<Name>> {
        let range = self.range(at)?;
        let value = Name::new(self.text(at)?)?;
        Some(Spanned { value, range })
    }

    pub(crate) fn quoted_in(&self, range: ByteRange) -> &'a [Quoted] {
        self.scan.quoted_in(range)
    }
}

/// Whether `token` starts with a name followed by `=` (`voltage=12V`, `id=`).
pub(crate) fn starts_with_name_and_equals(token: &str) -> bool {
    token
        .split_once('=')
        .is_some_and(|(name, _)| Name::new(name).is_some())
}

/// The names of a token made of names joined by single dots, with the range of each.
/// `None` when a part between dots is not a name.
pub(crate) fn dotted_names(token: &str, range: ByteRange) -> Option<Vec<Spanned<Name>>> {
    let mut names = Vec::new();
    let mut start = range.start;
    for part in token.split('.') {
        let value = Name::new(part)?;
        let end = start + part.len();
        names.push(Spanned {
            value,
            range: ByteRange { start, end },
        });
        start = end + 1;
    }
    Some(names)
}
