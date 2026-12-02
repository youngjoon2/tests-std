//! Range patches of TOML documents: an edit is one replaced byte range of the document, so
//! no byte outside it changes (ACC-2.3, edit locality; O4: `toml_edit` reads, never writes).
//!
//! The tree must be the tree of the source (`parse_toml(source)`); the patches find their
//! place from its ranges. The line break a patch writes is that of the line it goes after, or
//! the document's: the line break of the first line that has one, LF when no line has one
//! (`hbs_files.md` 21, rules (a) to (d)). Where an edit would need another construct rewritten
//! (an inline table, a table made by dotted keys or only named in headers, an array of tables)
//! the answer is an error and nothing is reformatted.
//!
//! The rows of a root array of tables (`[[bind]]` of the key file, `hbs_files.md` 42) have their
//! own three patches: append a row at the end of the file, remove a row's lines, set a value of
//! a row. They answer with the same five errors.

use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::{ByteRange, Patch};

use crate::codec::parse_toml;

/// A scalar value a patch writes: a basic string with the escapes TOML requires, an integer
/// in decimal, a boolean as `true` or `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TomlScalar {
    Text(String),
    Integer(i128),
    Bool(bool),
}

/// Why no patch was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatchError {
    /// The path names no key of the tree.
    NoSuchPath,
    /// The key's value is not a scalar, or the edit would need another construct rewritten
    /// (inserting into an inline table): "cannot be edited here".
    NotAScalar,
    /// The key to insert is already there.
    KeyExists,
    /// The path names no table, or a table that cannot take the edit here.
    NotATable,
    /// The tree does not belong to the source (a range outside the bytes, or other bytes at a
    /// key's range).
    StaleTree,
}

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The patch that sets the scalar at `path` to `value`: the value token, quotes included,
/// and nothing else of its line. The scalar may be a string, an integer, a boolean, a float or
/// a date, written anywhere (a header table, a dotted key, an inline table); an array or a
/// table is [`PatchError::NotAScalar`].
pub fn patch_set_value(
    source: &[u8],
    tree: &Tree,
    path: &[&str],
    value: &TomlScalar,
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    let (_, entry) = document.entry(path)?;
    set_scalar(entry, value)
}

/// The patch that replaces the scalar token of `entry` by `value`; an array or a table is
/// [`PatchError::NotAScalar`].
fn set_scalar(entry: &TreeEntry, value: &TomlScalar) -> Result<Patch, PatchError> {
    match entry.value.kind {
        TreeKind::Text(_) | TreeKind::Integer(_) | TreeKind::Bool(_) | TreeKind::Other { .. } => {
            Ok(Patch {
                range: entry.value.range,
                text: scalar_text(value),
            })
        }
        TreeKind::Array(_) | TreeKind::Table(_) => Err(PatchError::NotAScalar),
    }
}

/// The patch that inserts `key = value` into the table at `table` (the root when `table` is
/// empty): an empty range at the end of the last line of the table's body, replaced by one line
/// break of the file's kind and the entry.
///
/// The last line of a body is the line on which its last key/value pair ends (a comment on that
/// line included); comments, blank lines and the next table header below it stay below the new
/// line. A header table without a pair takes the new line after its header line. A root
/// without a pair takes it right before the first table header, or at the end of a document
/// without one (rules (a), (b) and (d)). Only the root and a table with its own header take an
/// insertion: any other table is [`PatchError::NotATable`].
pub fn patch_insert_key(
    source: &[u8],
    tree: &Tree,
    table: &[&str],
    key: &str,
    value: &TomlScalar,
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    let (target, header) = if table.is_empty() {
        (&tree.root, None)
    } else {
        let (_, entry) = document.entry(table)?;
        let TreeKind::Table(target) = &entry.value.kind else {
            return Err(PatchError::NotATable);
        };
        if document.byte(target.range.start) != Some(b'[') {
            return Err(PatchError::NotATable);
        }
        (target, Some(target.range))
    };
    if target.entries.iter().any(|entry| entry.key == key) {
        return Err(PatchError::KeyExists);
    }
    let line = format!("{} = {}", key_text(key), scalar_text(value));
    let headers = header_starts(&document);
    let from = header.map_or(0, |header| header.end);
    let body_end = headers
        .iter()
        .copied()
        .find(|start| *start >= from)
        .unwrap_or(source.len());
    if let Some(end) = written_end(&target.entries, from, body_end) {
        return Ok(document.after_line(end, &line));
    }
    match header {
        Some(header) => Ok(document.after_line(header.end, &line)),
        None if body_end < source.len() => {
            let at = document.line_start(body_end);
            Ok(Patch {
                range: ByteRange { start: at, end: at },
                text: format!("{line}{}", document.line_break()),
            })
        }
        None => Ok(document.at_end(&[line], false)),
    }
}

/// The patch that removes the entry at `path`: its whole line or lines with one line break.
/// The last line of a document that has no line break is removed with the line break before
/// it, so the document still ends without one; the only line of a document leaves it empty (a
/// byte order mark stays) (rule (c)).
///
/// Only a key/value pair of the root or of a table with its own header is removed: a pair in
/// an inline table or under a dotted key is [`PatchError::NotATable`], and a table (with a
/// header, made by dotted keys or only a parent) or an array of tables is
/// [`PatchError::NotAScalar`].
pub fn patch_remove_key(source: &[u8], tree: &Tree, path: &[&str]) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    let (parent, entry) = document.entry(path)?;
    let parent_takes = path.len() == 1 || document.byte(parent.range.start) == Some(b'[');
    if !parent_takes {
        return Err(PatchError::NotATable);
    }
    if !document.is_pair(entry) {
        return Err(PatchError::NotAScalar);
    }
    let start = document.line_start(entry.key_range.start);
    let content_end = document.content_end(entry.value.range.end);
    let range = match document.break_at(content_end) {
        Some(line_break) => ByteRange {
            start,
            end: content_end + line_break.len(),
        },
        None => ByteRange {
            start: document.break_before(start).unwrap_or(start),
            end: source.len(),
        },
    };
    Ok(Patch {
        range,
        text: String::new(),
    })
}

/// The patch that appends the table `[<header>]` with `entries`: an empty range at the end
/// of the file. The new lines take the document's line break; a document that ends without one
/// gets the line break first and the last new line without one, an empty document gets
/// `[<header>]` and each entry each with a line break (as rules (a) and (b)).
///
/// The table must be new ([`PatchError::KeyExists`], also for a table only named as a parent
/// in another header), and each table above it, when it is there, a table with its own header
/// or only named in headers ([`PatchError::NotATable`] for an inline table, a table made by
/// dotted keys, an array of tables or another value). An empty header is
/// [`PatchError::NotATable`]; a key given twice in `entries` is [`PatchError::KeyExists`].
pub fn patch_append_table(
    source: &[u8],
    tree: &Tree,
    header: &[&str],
    entries: &[(String, TomlScalar)],
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    if header.is_empty() {
        return Err(PatchError::NotATable);
    }
    let mut table = &tree.root;
    for (depth, segment) in header.iter().enumerate() {
        let Some(entry) = table.entries.iter().find(|entry| entry.key == *segment) else {
            break;
        };
        if depth + 1 == header.len() {
            return Err(PatchError::KeyExists);
        }
        let TreeKind::Table(inner) = &entry.value.kind else {
            return Err(PatchError::NotATable);
        };
        let own_header = document.byte(inner.range.start) == Some(b'[');
        let named_in_header = inner.range == entry.key_range
            && document.byte(document.first_of_line(entry.key_range.start)) == Some(b'[');
        if !(own_header || named_in_header) {
            return Err(PatchError::NotATable);
        }
        table = inner;
    }
    if has_twice(entries) {
        return Err(PatchError::KeyExists);
    }
    let mut lines = vec![format!(
        "[{}]",
        header
            .iter()
            .map(|segment| key_text(segment))
            .collect::<Vec<_>>()
            .join(".")
    )];
    lines.extend(entry_lines(entries));
    Ok(document.at_end(&lines, false))
}

/// The patch that appends the row `[[<array>]]` with `entries` (in the order given) to the
/// array of tables `array` of the root, or starts that array: an empty range at the end of the
/// file (`hbs_files.md` 42 and 42.1, ruling J139). The new lines take the document's line break,
/// and exactly one blank line comes right before the new header: after a last line break, one
/// more line break first unless the last line is already blank (only spaces and tabs), and each
/// new line ends with the line break; after a last line without one, the line break first, one
/// more unless that line is blank, and the last new line has none (rule (b)). An empty document
/// (a byte order mark alone included) gets the lines each with LF and no blank line. So removing
/// the last row and appending it again gives the bytes back in a document that ends with a line
/// break.
///
/// A root key `array` that is there must be an array of tables: any other value (a scalar, an
/// inline array, an array of inline tables, a table) is [`PatchError::NotATable`]. A key given
/// twice in `entries` is [`PatchError::KeyExists`].
pub fn patch_append_row(
    source: &[u8],
    tree: &Tree,
    array: &str,
    entries: &[(String, TomlScalar)],
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    if let Some(entry) = find(&tree.root, array)
        && !document.is_array_of_tables(&entry.value)
    {
        return Err(PatchError::NotATable);
    }
    if has_twice(entries) {
        return Err(PatchError::KeyExists);
    }
    let mut lines = vec![format!("[[{}]]", key_text(array))];
    lines.extend(entry_lines(entries));
    Ok(document.at_end(&lines, true))
}

/// The patch that removes the row `index` of the array of tables `array` of the root: from the
/// start of its header line to the line break of its last key/value line (the line on which
/// the value that ends last ends, a comment on it included; the header line when the row has no
/// pair), with the comment lines and blank lines in between. The blank lines, comments and the
/// next header after it stay. When that line is the last of a document without a last line
/// break, the line break before the header goes too (rule (c)).
///
/// One gap of blank lines stays where the row was (ruling J144): when a blank line follows the
/// removed lines, the blank lines right above the header line go too, so the blank lines after
/// the row are the gap. When none follows (the next line is a comment or a header, or the row
/// ends the document), the blank lines above stay; so the last row removed and appended again
/// gives the bytes back. A blank line holds nothing but spaces and tabs. Only blank lines are
/// taken beyond the row's own lines: no key/value and no comment outside it.
///
/// No such root key, a value that is not an array of tables or no row `index` is
/// [`PatchError::NoSuchPath`]; a row that is an inline table (`bind = [{ … }]`) is
/// [`PatchError::NotATable`]. So is a row with a part written under a later header (`[bind.x]`,
/// `[[bind.x]]`, or a header naming a table below one of its dotted keys): removing its lines
/// would leave that part behind, and nothing is reformatted.
pub fn patch_remove_row(
    source: &[u8],
    tree: &Tree,
    array: &str,
    index: usize,
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    let row = document.row(array, index)?;
    let header = row.range;
    let body_end = header_starts(&document)
        .into_iter()
        .find(|start| *start > header.start)
        .unwrap_or(source.len());
    if !written_within(&row.entries, header.end, body_end) {
        return Err(PatchError::NotATable);
    }
    let start = document.line_start(header.start);
    let last = written_end(&row.entries, header.end, body_end).unwrap_or(header.end);
    let content_end = document.content_end(last);
    let range = match document.break_at(content_end) {
        Some(line_break) => {
            let end = content_end + line_break.len();
            let start = if document.is_blank_line(end) {
                document.blank_lines_above(start)
            } else {
                start
            };
            ByteRange { start, end }
        }
        None => ByteRange {
            start: document.break_before(start).unwrap_or(start),
            end: source.len(),
        },
    };
    Ok(Patch {
        range,
        text: String::new(),
    })
}

/// The patch that sets the scalar `key` of the row `index` of the array of tables `array` of the
/// root to `value`: the value token, quotes included, as [`patch_set_value`].
///
/// No such root key, a value that is not an array of tables, no row `index` or no `key` in the
/// row is [`PatchError::NoSuchPath`]; a row that is an inline table is
/// [`PatchError::NotATable`]; a value that is an array or a table is [`PatchError::NotAScalar`].
pub fn patch_set_row_value(
    source: &[u8],
    tree: &Tree,
    array: &str,
    index: usize,
    key: &str,
    value: &TomlScalar,
) -> Result<Patch, PatchError> {
    let document = Document::of(source, tree)?;
    let row = document.row(array, index)?;
    let entry = find(row, key).ok_or(PatchError::NoSuchPath)?;
    set_scalar(entry, value)
}

/// A source with its own tree.
struct Document<'s> {
    source: &'s [u8],
    tree: &'s Tree,
}

impl<'s> Document<'s> {
    /// The document, when `tree` is the tree of `source`; else the tree is stale.
    fn of(source: &'s [u8], tree: &'s Tree) -> Result<Document<'s>, PatchError> {
        match parse_toml(source) {
            Ok(own) if own == *tree => Ok(Document { source, tree }),
            _ => Err(PatchError::StaleTree),
        }
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.source.get(at).copied()
    }

    /// The entry at `path` and the table it lies in.
    fn entry(&self, path: &[&str]) -> Result<(&'s TreeTable, &'s TreeEntry), PatchError> {
        let Some((last, above)) = path.split_last() else {
            return Err(PatchError::NoSuchPath);
        };
        let mut table = &self.tree.root;
        for segment in above {
            let entry = find(table, segment).ok_or(PatchError::NoSuchPath)?;
            let TreeKind::Table(inner) = &entry.value.kind else {
                return Err(PatchError::NoSuchPath);
            };
            table = inner;
        }
        let entry = find(table, last).ok_or(PatchError::NoSuchPath)?;
        Ok((table, entry))
    }

    /// Whether `value` is an array of tables: an array whose elements are tables with their own
    /// `[[...]]` header (an inline array, also an empty one or one of inline tables, is not).
    fn is_array_of_tables(&self, value: &TreeValue) -> bool {
        match &value.kind {
            TreeKind::Array(items) => {
                !items.is_empty() && items.iter().all(|item| self.is_row(item))
            }
            _ => false,
        }
    }

    /// Whether `item`, an element of an array, is a table with its own header.
    fn is_row(&self, item: &TreeValue) -> bool {
        matches!(&item.kind, TreeKind::Table(table) if self.byte(table.range.start) == Some(b'['))
    }

    /// The row `index` of the array of tables `array` of the root.
    fn row(&self, array: &str, index: usize) -> Result<&'s TreeTable, PatchError> {
        let entry = find(&self.tree.root, array).ok_or(PatchError::NoSuchPath)?;
        let TreeKind::Array(items) = &entry.value.kind else {
            return Err(PatchError::NoSuchPath);
        };
        let item = items.get(index).ok_or(PatchError::NoSuchPath)?;
        let TreeKind::Table(row) = &item.kind else {
            return Err(PatchError::NoSuchPath);
        };
        if self.is_row(item) {
            Ok(row)
        } else {
            // An inline table in an inline array: its row would have to be rewritten.
            Err(PatchError::NotATable)
        }
    }

    /// Whether `entry` is written as one key/value pair: its key, `=`, its value.
    fn is_pair(&self, entry: &TreeEntry) -> bool {
        let between = self
            .source
            .get(entry.key_range.end..entry.value.range.start);
        between.is_some_and(|between| {
            let mut bytes = between.iter().filter(|byte| !matches!(byte, b' ' | b'\t'));
            bytes.next() == Some(&b'=') && bytes.next().is_none()
        })
    }

    /// The start of the document's content: after the byte order mark.
    fn content_start(&self) -> usize {
        if self.source.starts_with(BOM) {
            BOM.len()
        } else {
            0
        }
    }

    /// The start of the line that holds `at`.
    fn line_start(&self, at: usize) -> usize {
        let before = self.source.get(..at).unwrap_or(self.source);
        before
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(self.content_start(), |feed| feed + 1)
    }

    /// The first byte of the line that holds `at` that is not a space or a tab.
    fn first_of_line(&self, at: usize) -> usize {
        let mut first = self.line_start(at);
        while matches!(self.byte(first), Some(b' ' | b'\t')) {
            first += 1;
        }
        first
    }

    /// The end of the content of the line that holds `at` (or ends at it): where its line
    /// break starts, or the end of the document.
    fn content_end(&self, at: usize) -> usize {
        let rest = self.source.get(at..).unwrap_or_default();
        match rest.iter().position(|byte| *byte == b'\n') {
            Some(feed) if feed > 0 && rest[feed - 1] == b'\r' => at + feed - 1,
            Some(feed) => at + feed,
            None => self.source.len(),
        }
    }

    /// The line break that starts at `at`, if one does.
    fn break_at(&self, at: usize) -> Option<&'static str> {
        match self.source.get(at..) {
            Some([b'\r', b'\n', ..]) => Some("\r\n"),
            Some([b'\n', ..]) => Some("\n"),
            _ => None,
        }
    }

    /// The start of the line break that ends right before `at` (the start of a line), if the
    /// line has one before it.
    fn break_before(&self, at: usize) -> Option<usize> {
        if at <= self.content_start() || self.byte(at - 1) != Some(b'\n') {
            return None;
        }
        Some(if at >= 2 && self.byte(at - 2) == Some(b'\r') {
            at - 2
        } else {
            at - 1
        })
    }

    /// The document's line break: that of the first line that has one, LF when none has.
    fn line_break(&self) -> &'static str {
        match self.source.iter().position(|byte| *byte == b'\n') {
            Some(feed) if feed > 0 && self.source[feed - 1] == b'\r' => "\r\n",
            _ => "\n",
        }
    }

    /// Whether a line starts at `at` and holds nothing but spaces and tabs (with or without a
    /// line break after them).
    fn is_blank_line(&self, at: usize) -> bool {
        at < self.source.len()
            && self
                .source
                .get(at..self.content_end(at))
                .is_some_and(|line| line.iter().all(|byte| matches!(byte, b' ' | b'\t')))
    }

    /// The start of the blank lines right above the line that starts at `start` (`start` itself
    /// when the line above is not blank or there is none).
    fn blank_lines_above(&self, mut start: usize) -> usize {
        while let Some(line_break) = self.break_before(start) {
            let above = self.line_start(line_break);
            let blank = self
                .source
                .get(above..line_break)
                .is_some_and(|line| line.iter().all(|byte| matches!(byte, b' ' | b'\t')));
            if !blank {
                break;
            }
            start = above;
        }
        start
    }

    /// Whether the last line of the document holds nothing but spaces and tabs: the line its
    /// last line break ends, or, without a line break at its end, the line after its last one.
    fn ends_with_blank_line(&self) -> bool {
        let content = self.source.get(self.content_start()..).unwrap_or_default();
        let body = match content.strip_suffix(b"\n") {
            Some(body) => body.strip_suffix(b"\r").unwrap_or(body),
            None => content,
        };
        let last = match body.iter().rposition(|byte| *byte == b'\n') {
            Some(feed) => &body[feed + 1..],
            None => body,
        };
        last.iter().all(|byte| matches!(byte, b' ' | b'\t'))
    }

    /// The patch that puts `line` on a new line after the line on which `at` ends: its own line
    /// break and the line, or, after a last line without a line break, the document's line
    /// break and the line without one.
    fn after_line(&self, at: usize, line: &str) -> Patch {
        let end = self.content_end(at);
        let line_break = self.break_at(end).unwrap_or_else(|| self.line_break());
        Patch {
            range: ByteRange { start: end, end },
            text: format!("{line_break}{line}"),
        }
    }

    /// The patch that puts `lines` at the end of the document: each with the document's line
    /// break; after a last line without one, the line break first and the last line without.
    /// With `blank`, exactly one blank line comes before the new lines in a document that is not
    /// empty: one more line break first, unless the last line is already blank.
    fn at_end(&self, lines: &[String], blank: bool) -> Patch {
        let line_break = self.line_break();
        let end = self.source.len();
        let empty = end <= self.content_start();
        let open_line = !empty && self.byte(end - 1) != Some(b'\n');
        let lead = if blank && !empty && !self.ends_with_blank_line() {
            line_break
        } else {
            ""
        };
        let text = if open_line {
            format!("{line_break}{lead}{}", lines.join(line_break))
        } else {
            let mut text = lead.to_owned();
            for line in lines {
                text.push_str(line);
                text.push_str(line_break);
            }
            text
        };
        Patch {
            range: ByteRange { start: end, end },
            text,
        }
    }
}

fn find<'t>(table: &'t TreeTable, key: &str) -> Option<&'t TreeEntry> {
    table.entries.iter().find(|entry| entry.key == key)
}

/// The start of every table header of the document (`[...]` and `[[...]]`), sorted: the
/// tables of the tree whose range starts with `[` (an inline table's starts with `{`, a table
/// made by a dotted key or only named in headers spans a key).
fn header_starts(document: &Document<'_>) -> Vec<usize> {
    fn visit(document: &Document<'_>, value: &TreeValue, starts: &mut Vec<usize>) {
        match &value.kind {
            TreeKind::Table(table) => {
                if document.byte(table.range.start) == Some(b'[') {
                    starts.push(table.range.start);
                }
                for entry in &table.entries {
                    visit(document, &entry.value, starts);
                }
            }
            TreeKind::Array(items) => {
                for item in items {
                    visit(document, item, starts);
                }
            }
            TreeKind::Text(_)
            | TreeKind::Integer(_)
            | TreeKind::Bool(_)
            | TreeKind::Other { .. } => {}
        }
    }
    let mut starts = Vec::new();
    for entry in &document.tree.root.entries {
        visit(document, &entry.value, &mut starts);
    }
    starts.sort_unstable();
    starts.dedup();
    starts
}

/// The end of the last key/value pair written in `from..to` among `entries` and the tables made
/// by their dotted keys: the largest end of a key or value of such an entry.
fn written_end(entries: &[TreeEntry], from: usize, to: usize) -> Option<usize> {
    entries
        .iter()
        .filter(|entry| from <= entry.key_range.start && entry.key_range.start < to)
        .map(|entry| {
            let own = entry.key_range.end.max(entry.value.range.end);
            match &entry.value.kind {
                // A table made by a dotted key spans its key; its pairs follow on the line.
                TreeKind::Table(inner) if inner.range == entry.key_range => {
                    written_end(&inner.entries, from, to).map_or(own, |inner| own.max(inner))
                }
                _ => own,
            }
        })
        .max()
}

/// Whether every key below `entries`, at any depth of their tables and arrays, is written in
/// `from..to`: nothing of them lies under a later header.
fn written_within(entries: &[TreeEntry], from: usize, to: usize) -> bool {
    fn value_within(value: &TreeValue, from: usize, to: usize) -> bool {
        match &value.kind {
            TreeKind::Table(table) => written_within(&table.entries, from, to),
            TreeKind::Array(items) => items.iter().all(|item| value_within(item, from, to)),
            TreeKind::Text(_)
            | TreeKind::Integer(_)
            | TreeKind::Bool(_)
            | TreeKind::Other { .. } => true,
        }
    }
    entries.iter().all(|entry| {
        (from..to).contains(&entry.key_range.start) && value_within(&entry.value, from, to)
    })
}

/// Whether a key is given twice among `entries`.
fn has_twice(entries: &[(String, TomlScalar)]) -> bool {
    entries
        .iter()
        .enumerate()
        .any(|(index, (key, _))| entries[..index].iter().any(|(other, _)| other == key))
}

/// The lines `key = value` of `entries`, in their order.
fn entry_lines(entries: &[(String, TomlScalar)]) -> impl Iterator<Item = String> + '_ {
    entries
        .iter()
        .map(|(key, value)| format!("{} = {}", key_text(key), scalar_text(value)))
}

/// A key as TOML writes it: bare when it is made of ASCII letters, digits, `_` and `-` only,
/// else a basic string.
fn key_text(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if bare {
        key.to_owned()
    } else {
        basic_string(key)
    }
}

/// A scalar as TOML writes it.
fn scalar_text(value: &TomlScalar) -> String {
    match value {
        TomlScalar::Text(text) => basic_string(text),
        TomlScalar::Integer(number) => number.to_string(),
        TomlScalar::Bool(flag) => flag.to_string(),
    }
}

/// A basic string with the escapes TOML 1.0 requires: the quotation mark, the backslash and
/// the control characters (the five with a short escape written short, the others as `\uXXXX`).
pub fn basic_string(text: &str) -> String {
    let mut written = String::with_capacity(text.len() + 2);
    written.push('"');
    for character in text.chars() {
        match character {
            '"' => written.push_str("\\\""),
            '\\' => written.push_str("\\\\"),
            '\u{8}' => written.push_str("\\b"),
            '\t' => written.push_str("\\t"),
            '\n' => written.push_str("\\n"),
            '\u{c}' => written.push_str("\\f"),
            '\r' => written.push_str("\\r"),
            control if control < ' ' || control == '\u{7f}' => {
                written.push_str(&format!("\\u{:04X}", u32::from(control)));
            }
            other => written.push(other),
        }
    }
    written.push('"');
    written
}
