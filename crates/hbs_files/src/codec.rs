//! Reading a TOML document into a ranged tree.
//!
//! The parser is `toml_edit` with the feature `parse` only (TOML 1.0). It decides what is
//! TOML: every refusal is its refusal and every value is its reading. The tree takes the keys
//! and the values from it, and the ranges follow the eight range rules of contract 14
//! (`hbs_schema.md`, tree section). Where the parser's own data differ from a rule
//! (`hbs_files.md` 3.3) the range is found again in the text:
//!
//! 1. A header table spans its header, `[` to `]`, not the lines below it (rule 4).
//! 2. A table that exists only as a parent spans its key segment where it is first written
//!    (rule 5).
//! 3. An array of tables spans its first header and each element its own header (rule 6).
//! 4. The root spans the whole document, a byte order mark included (rule 7).
//! 5. A table that was a parent before it got its own header keeps the key written first, and
//!    the entries of every table are in the order their keys are first written (rule 8).
//!
//! The key of a table that a header names (2, 3 and 5) is the key segment, at its depth, of
//! the header written first among the headers of that table and of every table below it:
//! such a table is first named in a header, and every header that names it lies in that part
//! of the tree.

use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;
use toml_edit::{ImDocument, InlineTable, Item, Key, Table, Value};

use crate::excerpt::{Excerpt, excerpt};

/// Why a document could not be read into a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TomlError {
    /// The bytes are not UTF-8. `valid_up_to` is the length of the longest valid prefix.
    InvalidUtf8 { valid_up_to: usize },
    /// The TOML parser refused the document: a syntax error, a key written twice in one
    /// table, a table defined twice, a value out of range. `range` is where the parser says
    /// the fault is, when it says; `detail` is the parser's own message, kept as written;
    /// `excerpt` is the excerpt of the document at the start of `range`, `None` when the
    /// parser gave no range or the range starts at no place of the text. It is boxed so that
    /// the error stays small inside the error enums of its callers.
    Syntax {
        range: Option<ByteRange>,
        detail: String,
        excerpt: Option<Box<Excerpt>>,
    },
}

/// Reads a TOML 1.0 document into a [`Tree`] with the byte range of every key and value
/// (the range rules of contract 14). A document with a repeated key is refused, never read
/// with one of the values.
///
/// A byte order mark at the start is taken and counted in every range; line endings stay as
/// written. Floats and dates are kept as written ([`TreeKind::Other`]).
pub fn parse_toml(bytes: &[u8]) -> Result<Tree, TomlError> {
    let text = std::str::from_utf8(bytes).map_err(|error| TomlError::InvalidUtf8 {
        valid_up_to: error.valid_up_to(),
    })?;
    let document = ImDocument::parse(text).map_err(|error| {
        let range = error.span().map(|span| ByteRange {
            start: span.start,
            end: span.end,
        });
        TomlError::Syntax {
            range,
            detail: error.message().to_owned(),
            excerpt: range.and_then(|range| excerpt(bytes, range)).map(Box::new),
        }
    })?;
    let reader = Reader { text };
    let Read { entries, .. } = reader.table(document.as_table(), 0);
    Ok(Tree {
        root: TreeTable {
            range: ByteRange {
                start: 0,
                end: text.len(),
            },
            entries,
        },
    })
}

/// The document text the parser read. Every span of the parsed document points into it.
struct Reader<'t> {
    text: &'t str,
}

/// The entries of one table, and the header written first among the headers of the tables
/// below it (the table's own header is the caller's to add).
struct Read {
    entries: Vec<TreeEntry>,
    first_header: Option<Header>,
}

/// A table header as written: `[` to `]`, or `[[` to `]]`, and the range of each key segment.
struct Header {
    range: ByteRange,
    segments: Vec<ByteRange>,
}

impl Reader<'_> {
    /// The entries of a table that is not inline. `depth` is the index, in a header, of the
    /// key segment of these entries (0 for the root).
    fn table(&self, table: &Table, depth: usize) -> Read {
        let mut entries = Vec::new();
        let mut first_header = None;
        for (key, item) in table.iter() {
            let (key_range, value) = match item {
                Item::Value(value) => (self.key_range(table.key(key), key), self.value(value)),
                // A parent through dotted keys: its key as first written is its range (rule 5).
                Item::Table(inner) if inner.is_dotted() => {
                    let key_range = self.key_range(table.key(key), key);
                    let below = self.table(inner, depth + 1);
                    first_header = earlier(first_header, below.first_header);
                    (key_range, table_value(key_range, below.entries))
                }
                Item::Table(inner) => {
                    let below = self.table(inner, depth + 1);
                    let own = (!inner.is_implicit()).then(|| self.header(inner.span(), false));
                    let own_range = own.as_ref().map(|header| header.range);
                    let first = self.named(earlier(own, below.first_header), key);
                    let key_range = self.segment(&first, depth, key);
                    first_header = earlier(first_header, Some(first));
                    let range = match own_range {
                        // Its own header (rule 4).
                        Some(header) => header,
                        // Only a parent in headers (rule 5).
                        None => key_range,
                    };
                    (key_range, table_value(range, below.entries))
                }
                Item::ArrayOfTables(array) => {
                    let mut first = None;
                    let mut elements = Vec::with_capacity(array.len());
                    for element in array.iter() {
                        let below = self.table(element, depth + 1);
                        let own = self.header(element.span(), true);
                        elements.push(table_value(own.range, below.entries));
                        first = earlier(first, Some(own));
                        first = earlier(first, below.first_header);
                    }
                    // The first header of the array is the first element's header (rule 6).
                    let first = self.named(first, key);
                    let key_range = self.segment(&first, depth, key);
                    let range = first.range;
                    first_header = earlier(first_header, Some(first));
                    let value = TreeValue {
                        range,
                        kind: TreeKind::Array(elements),
                    };
                    (key_range, value)
                }
                // The iterator leaves out empty items: an empty item stands for nothing written
                // in the file.
                Item::None => continue,
            };
            entries.push(TreeEntry {
                key: key.to_owned(),
                key_range,
                value,
            });
        }
        // Rule 8: the order in which the keys are first written.
        entries.sort_by_key(|entry| entry.key_range.start);
        Read {
            entries,
            first_header,
        }
    }

    /// The entries of an inline table, in the order their keys are first written.
    fn inline(&self, table: &InlineTable) -> Vec<TreeEntry> {
        let mut entries: Vec<TreeEntry> = table
            .iter()
            .map(|(key, value)| {
                let key_range = self.key_range(table.key(key), key);
                let value = match value {
                    // A parent through dotted keys inside the braces (rule 5).
                    Value::InlineTable(inner) if inner.is_dotted() => {
                        table_value(key_range, self.inline(inner))
                    }
                    other => self.value(other),
                };
                TreeEntry {
                    key: key.to_owned(),
                    key_range,
                    value,
                }
            })
            .collect();
        entries.sort_by_key(|entry| entry.key_range.start);
        entries
    }

    /// A value as written: the whole token of a scalar (rule 2), the brackets or braces of an
    /// array or an inline table (rule 3).
    fn value(&self, value: &Value) -> TreeValue {
        let range = self.range(value.span(), "a value");
        let kind = match value {
            Value::String(text) => TreeKind::Text(text.value().clone()),
            Value::Integer(number) => TreeKind::Integer(i128::from(*number.value())),
            Value::Boolean(flag) => TreeKind::Bool(*flag.value()),
            // Floats and dates are kept as written and never converted.
            Value::Float(_) | Value::Datetime(_) => TreeKind::Other {
                raw: self.written(range).to_owned(),
            },
            Value::Array(array) => {
                TreeKind::Array(array.iter().map(|item| self.value(item)).collect())
            }
            Value::InlineTable(table) => TreeKind::Table(TreeTable {
                range,
                entries: self.inline(table),
            }),
        };
        TreeValue { range, kind }
    }

    /// Where a key of a key/value line is written, quotes included (rule 1).
    fn key_range(&self, key: Option<&Key>, name: &str) -> ByteRange {
        match key {
            Some(key) => self.range(key.span(), "a key"),
            None => broken(&format!("the table lists `{name}` without its key")),
        }
    }

    /// The header that starts where the parser says a header table starts, read again from
    /// the text.
    fn header(&self, span: Option<std::ops::Range<usize>>, array: bool) -> Header {
        let start = self.range(span, "a header table").start;
        match read_header(self.text.as_bytes(), start, array) {
            Some(header) => header,
            None => broken(&format!("no table header is written at byte {start}")),
        }
    }

    /// The header written first among those that name the table `key`.
    fn named(&self, header: Option<Header>, key: &str) -> Header {
        match header {
            Some(header) => header,
            None => broken(&format!("the table `{key}` is named in no header")),
        }
    }

    /// The key segment of a header at `depth`.
    fn segment(&self, header: &Header, depth: usize, key: &str) -> ByteRange {
        match header.segments.get(depth) {
            Some(&segment) => segment,
            None => broken(&format!(
                "the header at byte {} has no key segment for `{key}`",
                header.range.start
            )),
        }
    }

    fn range(&self, span: Option<std::ops::Range<usize>>, what: &str) -> ByteRange {
        match span {
            Some(span) if span.start <= span.end && span.end <= self.text.len() => ByteRange {
                start: span.start,
                end: span.end,
            },
            _ => broken(&format!("{what} has no range in the text: {span:?}")),
        }
    }

    fn written(&self, range: ByteRange) -> &str {
        match self.text.get(range.start..range.end) {
            Some(written) => written,
            None => broken(&format!(
                "{range:?} does not cut the text between characters"
            )),
        }
    }
}

/// A table as a value: the value and the table have the same range.
fn table_value(range: ByteRange, entries: Vec<TreeEntry>) -> TreeValue {
    TreeValue {
        range,
        kind: TreeKind::Table(TreeTable { range, entries }),
    }
}

/// Of two headers, the one written first.
fn earlier(a: Option<Header>, b: Option<Header>) -> Option<Header> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if b.range.start < a.range.start { b } else { a }),
        (a, None) => a,
        (None, b) => b,
    }
}

/// Reads the header `[a.b]` (or `[[a.b]]` when `array` is set) that starts at `start`: the key
/// segments with the blanks around them, the dots in between and the closing bracket. A key
/// segment is a bare key, a basic string or a literal string (TOML 1.0).
fn read_header(bytes: &[u8], start: usize, array: bool) -> Option<Header> {
    let (open, close): (&[u8], &[u8]) = if array { (b"[[", b"]]") } else { (b"[", b"]") };
    if !bytes.get(start..)?.starts_with(open) {
        return None;
    }
    let mut at = start + open.len();
    let mut segments = Vec::new();
    loop {
        at = skip_blanks(bytes, at);
        let end = key_end(bytes, at)?;
        segments.push(ByteRange { start: at, end });
        at = skip_blanks(bytes, end);
        if bytes.get(at) == Some(&b'.') {
            at += 1;
        } else {
            break;
        }
    }
    if !bytes.get(at..)?.starts_with(close) {
        return None;
    }
    Some(Header {
        range: ByteRange {
            start,
            end: at + close.len(),
        },
        segments,
    })
}

/// Skips the blanks TOML allows around a key segment: spaces and tabs.
fn skip_blanks(bytes: &[u8], mut at: usize) -> usize {
    while let Some(b' ' | b'\t') = bytes.get(at) {
        at += 1;
    }
    at
}

/// The end of the key segment that starts at `start`.
fn key_end(bytes: &[u8], start: usize) -> Option<usize> {
    match bytes.get(start)? {
        b'"' => {
            let mut at = start + 1;
            loop {
                match bytes.get(at)? {
                    // Every escape of a basic string is a backslash and one ASCII character;
                    // the hex digits of `\u` and `\U` are passed over like other characters.
                    b'\\' => at += 2,
                    b'"' => return Some(at + 1),
                    _ => at += 1,
                }
            }
        }
        b'\'' => {
            let length = bytes
                .get(start + 1..)?
                .iter()
                .position(|&byte| byte == b'\'')?;
            Some(start + 1 + length + 1)
        }
        _ => {
            let length = bytes
                .get(start..)?
                .iter()
                .take_while(|&&byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
                .count();
            (length > 0).then_some(start + length)
        }
    }
}

/// A parsed document disagrees with its own text. The parser accepted the document, so this
/// is a broken internal invariant, never a fault of the input (`quality-rules.md` ER-5).
fn broken(what: &str) -> ! {
    unreachable!("hbs_files::parse_toml: {what}")
}

impl TomlError {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::InvalidUtf8 { valid_up_to } => hbs_schema::human_format!(
                lang,
                "Invalid UTF-8 at byte {valid_up_to}",
                "잘못된 UTF-8 바이트 위치 {valid_up_to}"
            ),
            Self::Syntax { range, detail, .. } => {
                let loc = range
                    .map(|r| format!(" {}..{}", r.start, r.end))
                    .unwrap_or_default();
                hbs_schema::human_format!(
                    lang,
                    "TOML syntax{loc} · {}",
                    "TOML 문법 오류{loc} · {}",
                    hbs_schema::language::RawSource::Parser.marked_in(lang, detail)
                )
            }
        }
    }
}
