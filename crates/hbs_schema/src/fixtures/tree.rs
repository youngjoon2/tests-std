//! `TreeBuilder`: builds a [`Tree`] by hand over a source text.
//!
//! The builder is not a reader of TOML. It cannot find a key or a value by itself: the
//! fixture author declares every header, key and value of the file in file order, and the
//! builder walks the text once, checks that the declared token stands at its place and takes
//! its byte range. It applies the eight range rules of contract 14 (`hbs_schema.md`, tree
//! section) and nothing else. What it knows of the notation is the punctuation between
//! tokens (`=`, `.`, `,`, the brackets and braces) and what may stand between tokens: spaces,
//! tabs, line endings, `#` comments and a byte order mark at the start.
//!
//! A text that holds more than was declared is refused, so a tree built here accounts for
//! every key and value of its text.

use hbs_text::ByteRange;

use crate::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};

/// What may follow a key as written: a space or tab, `=`, the dot of a dotted key, the end of
/// a header.
const AFTER_KEY: &[u8] = b" \t=.]";

/// What may follow a value as written: a space or tab, a line ending, a comma, the end of an
/// array or an inline table, a comment.
const AFTER_VALUE: &[u8] = b" \t\r\n,]}#";

/// A declared value: what the fixture author says stands in the file at this place.
#[derive(Clone, Debug)]
pub struct TreeItem(Shape);

#[derive(Clone, Debug)]
enum Shape {
    /// One token as written and the value it stands for.
    Scalar {
        written: String,
        kind: TreeKind,
    },
    Array(Vec<TreeItem>),
    /// Members of an inline table: the key segments as written, and the value.
    Inline(Vec<(Vec<String>, TreeItem)>),
}

impl TreeItem {
    /// A string written between double quotes without an escape: `"12 V"` for `12 V`.
    pub fn text(value: &str) -> TreeItem {
        if value.contains(['"', '\\']) || value.chars().any(char::is_control) {
            panic!(
                "hbs_schema::fixtures::TreeItem::text: `{value}` is not written as it reads between double quotes; give the token with `text_as`"
            );
        }
        TreeItem::scalar(format!("\"{value}\""), TreeKind::Text(value.to_owned()))
    }

    /// A string written as `written` (quotes included) that reads as `value`: a literal
    /// string, or a string with escapes. The builder does not read the escapes; the author
    /// states both.
    pub fn text_as(written: &str, value: &str) -> TreeItem {
        TreeItem::scalar(written.to_owned(), TreeKind::Text(value.to_owned()))
    }

    /// An integer written in plain decimal digits: `1`, `-40`.
    pub fn integer(value: i128) -> TreeItem {
        TreeItem::scalar(value.to_string(), TreeKind::Integer(value))
    }

    /// An integer written another way (`+1`, `1_000`, `0x10`).
    pub fn integer_as(written: &str, value: i128) -> TreeItem {
        TreeItem::scalar(written.to_owned(), TreeKind::Integer(value))
    }

    /// `true` or `false`.
    pub fn boolean(value: bool) -> TreeItem {
        let written = if value { "true" } else { "false" };
        TreeItem::scalar(written.to_owned(), TreeKind::Bool(value))
    }

    /// A scalar of another kind (a float, a date): the token as written is the value.
    pub fn other(raw: &str) -> TreeItem {
        TreeItem::scalar(
            raw.to_owned(),
            TreeKind::Other {
                raw: raw.to_owned(),
            },
        )
    }

    /// An array written with `[` and `]`.
    pub fn array(items: Vec<TreeItem>) -> TreeItem {
        TreeItem(Shape::Array(items))
    }

    /// An inline table written with `{` and `}`. Each member is a key as written and its
    /// value.
    pub fn inline(members: Vec<(&str, TreeItem)>) -> TreeItem {
        let members = members
            .into_iter()
            .map(|(key, item)| (vec![key.to_owned()], item))
            .collect();
        TreeItem(Shape::Inline(members))
    }

    /// An inline table whose members may have dotted keys. Each member is the key segments
    /// as written and its value.
    pub fn inline_dotted(members: Vec<(&[&str], TreeItem)>) -> TreeItem {
        let members = members
            .into_iter()
            .map(|(keys, item)| (owned(keys), item))
            .collect();
        TreeItem(Shape::Inline(members))
    }

    fn scalar(written: String, kind: TreeKind) -> TreeItem {
        if written.is_empty() {
            panic!("hbs_schema::fixtures::TreeItem: a value as written cannot be empty");
        }
        TreeItem(Shape::Scalar { written, kind })
    }
}

/// Builds a [`Tree`] whose ranges are taken from `text`.
///
/// The calls follow the file from top to bottom: [`pair`](TreeBuilder::pair) and
/// [`dotted`](TreeBuilder::dotted) for a `key = value` line of the table the file is in,
/// [`header`](TreeBuilder::header) for `[a.b]`, [`array_header`](TreeBuilder::array_header)
/// for `[[a.b]]`, and [`finish`](TreeBuilder::finish) at the end. Keys are given as written:
/// a bare key, or a quoted key with its quotes.
///
/// Every mismatch between the calls and the text is a `panic!` that starts with the fixture
/// name given to [`new`](TreeBuilder::new) and names the token and the byte offset.
#[derive(Debug)]
pub struct TreeBuilder<'a> {
    fixture: &'a str,
    text: &'a str,
    at: usize,
    root: Table,
    /// Entry indexes from the root to the table that takes the next pair.
    current: Vec<usize>,
}

/// A table that is still open: a later header may add to it.
#[derive(Debug)]
struct Table {
    range: ByteRange,
    /// Whether a header of its own gave the range (rule 4). Otherwise the table exists only
    /// as a parent and its range is its key segment (rule 5).
    by_header: bool,
    entries: Vec<Entry>,
}

#[derive(Debug)]
struct Entry {
    key: String,
    key_range: ByteRange,
    node: Node,
}

#[derive(Debug)]
enum Node {
    /// A scalar, an array or an inline table: complete where it is written.
    Value(TreeValue),
    Table(Table),
    /// An array of tables: the range of its first header, and one table per header (rule 6).
    Tables {
        range: ByteRange,
        items: Vec<Table>,
    },
}

/// One key segment: the key it stands for and where it is written.
type Segment = (String, ByteRange);

impl<'a> TreeBuilder<'a> {
    /// Starts at the beginning of `text`. `fixture` is the name of the fixture that is being
    /// built; every panic message starts with it.
    pub fn new(fixture: &'a str, text: &'a str) -> TreeBuilder<'a> {
        TreeBuilder {
            fixture,
            text,
            at: 0,
            root: Table::parent(ByteRange {
                start: 0,
                end: text.len(),
            }),
            current: Vec::new(),
        }
    }

    /// The next thing in the text is `key = value` in the table the file is in.
    pub fn pair(self, key: &str, item: TreeItem) -> TreeBuilder<'a> {
        self.dotted(&[key], item)
    }

    /// The next thing in the text is `a.b = value`: one entry per key segment, and the tables
    /// in between exist only as parents.
    pub fn dotted(mut self, keys: &[&str], item: TreeItem) -> TreeBuilder<'a> {
        self.skip_any();
        let segments = self.key_path(&owned(keys));
        let value = self.assigned(&item);
        let fixture = self.fixture;
        let table = table_at(&mut self.root, &self.current, fixture);
        insert_value(table, segments, value, fixture);
        self
    }

    /// The next thing in the text is the table header `[a.b]`. The pairs that follow belong
    /// to that table.
    pub fn header(mut self, path: &[&str]) -> TreeBuilder<'a> {
        self.skip_any();
        let open = self.take("[", "the start of a table header");
        let segments = self.key_path(&owned(path));
        self.skip_inline();
        let close = self.take("]", "the end of a table header");
        let header = ByteRange {
            start: open.start,
            end: close.end,
        };
        self.current = define(&mut self.root, segments, header, false, self.fixture);
        self
    }

    /// The next thing in the text is the array-of-tables header `[[a.b]]`. It starts a new
    /// element, and the pairs that follow belong to that element.
    pub fn array_header(mut self, path: &[&str]) -> TreeBuilder<'a> {
        self.skip_any();
        let open = self.take("[[", "the start of an array-of-tables header");
        let segments = self.key_path(&owned(path));
        self.skip_inline();
        let close = self.take("]]", "the end of an array-of-tables header");
        let header = ByteRange {
            start: open.start,
            end: close.end,
        };
        self.current = define(&mut self.root, segments, header, true, self.fixture);
        self
    }

    /// The tree. The text must hold nothing more than what was declared.
    pub fn finish(mut self) -> Tree {
        self.skip_any();
        if self.at != self.text.len() {
            panic!(
                "{}: TreeBuilder: the text holds more than was declared, from byte {}: `{}`",
                self.fixture,
                self.at,
                self.excerpt()
            );
        }
        Tree {
            root: self.root.into_tree(),
        }
    }

    /// Reads `= value` after a key.
    fn assigned(&mut self, item: &TreeItem) -> TreeValue {
        self.skip_inline();
        self.take("=", "the `=` after a key");
        self.skip_inline();
        self.item(item)
    }

    /// Reads the key segments of a key or header, as written, with dots in between.
    fn key_path(&mut self, keys: &[String]) -> Vec<Segment> {
        if keys.is_empty() {
            panic!(
                "{}: TreeBuilder: a key or header needs at least one key segment",
                self.fixture
            );
        }
        let mut segments = Vec::with_capacity(keys.len());
        for (index, written) in keys.iter().enumerate() {
            if index > 0 {
                self.skip_inline();
                self.take(".", "the dot of a dotted key");
            }
            self.skip_inline();
            let key = key_of(self.fixture, written);
            let range = self.take_word(written, "the key", AFTER_KEY);
            segments.push((key, range));
        }
        segments
    }

    /// Reads one declared value at the cursor.
    fn item(&mut self, item: &TreeItem) -> TreeValue {
        match &item.0 {
            Shape::Scalar { written, kind } => TreeValue {
                range: self.take_word(written, "the value", AFTER_VALUE),
                kind: kind.clone(),
            },
            Shape::Array(items) => {
                let open = self.take("[", "the start of an array");
                let mut values = Vec::with_capacity(items.len());
                for (index, item) in items.iter().enumerate() {
                    self.skip_any();
                    if index > 0 {
                        self.take(",", "the comma between two array values");
                        self.skip_any();
                    }
                    values.push(self.item(item));
                }
                self.skip_any();
                if !items.is_empty() && self.rest().starts_with(',') {
                    // A comma after the last value is part of the notation, not a value.
                    self.at += 1;
                    self.skip_any();
                }
                let close = self.take("]", "the end of an array");
                TreeValue {
                    range: ByteRange {
                        start: open.start,
                        end: close.end,
                    },
                    kind: TreeKind::Array(values),
                }
            }
            Shape::Inline(members) => {
                let open = self.take("{", "the start of an inline table");
                let mut table = Table::parent(open);
                for (index, (keys, item)) in members.iter().enumerate() {
                    self.skip_inline();
                    if index > 0 {
                        self.take(",", "the comma between two inline table members");
                    }
                    let segments = self.key_path(keys);
                    let value = self.assigned(item);
                    insert_value(&mut table, segments, value, self.fixture);
                }
                self.skip_inline();
                let close = self.take("}", "the end of an inline table");
                table.range = ByteRange {
                    start: open.start,
                    end: close.end,
                };
                TreeValue {
                    range: table.range,
                    kind: TreeKind::Table(table.into_tree()),
                }
            }
        }
    }

    /// Takes `token` at the cursor, or stops the fixture.
    fn take(&mut self, token: &str, what: &str) -> ByteRange {
        if !self.rest().starts_with(token) {
            panic!(
                "{}: TreeBuilder: expected {what} `{token}` at byte {}, found `{}`",
                self.fixture,
                self.at,
                self.excerpt()
            );
        }
        let range = ByteRange {
            start: self.at,
            end: self.at + token.len(),
        };
        self.at = range.end;
        range
    }

    /// Takes a key or value token at the cursor and checks that the token ends there: what
    /// follows must be the end of the text or one of `followers`. Without this, `max` would
    /// be taken from `max_current`.
    fn take_word(&mut self, token: &str, what: &str, followers: &[u8]) -> ByteRange {
        let range = self.take(token, what);
        if let Some(next) = self.text.as_bytes().get(self.at)
            && !followers.contains(next)
        {
            panic!(
                "{}: TreeBuilder: {what} `{token}` at byte {} does not end there; the text goes on with `{}`",
                self.fixture,
                range.start,
                self.excerpt()
            );
        }
        range
    }

    /// Skips spaces and tabs.
    fn skip_inline(&mut self) {
        while let Some(b' ' | b'\t') = self.text.as_bytes().get(self.at) {
            self.at += 1;
        }
    }

    /// Skips everything that may stand between two declared things: a byte order mark at the
    /// start of the text, spaces, tabs, line endings and comments.
    fn skip_any(&mut self) {
        if self.at == 0 && self.text.starts_with('\u{feff}') {
            self.at = '\u{feff}'.len_utf8();
        }
        loop {
            match self.text.as_bytes().get(self.at) {
                Some(b' ' | b'\t' | b'\r' | b'\n') => self.at += 1,
                Some(b'#') => {
                    self.at = match self.rest().find('\n') {
                        Some(line_feed) => self.at + line_feed,
                        None => self.text.len(),
                    };
                }
                _ => return,
            }
        }
    }

    /// The text from the cursor on.
    fn rest(&self) -> &'a str {
        match self.text.get(self.at..) {
            Some(rest) => rest,
            None => panic!(
                "{}: TreeBuilder: the cursor {} is not a place in the text",
                self.fixture, self.at
            ),
        }
    }

    /// The start of what stands at the cursor, for a panic message.
    fn excerpt(&self) -> String {
        self.rest().chars().take(24).collect()
    }
}

impl Table {
    /// A table without a header of its own. `range` is its key segment; for the root and for
    /// an inline table under construction it is replaced before the table is used.
    fn parent(range: ByteRange) -> Table {
        Table {
            range,
            by_header: false,
            entries: Vec::new(),
        }
    }

    fn headed(header: ByteRange) -> Table {
        Table {
            range: header,
            by_header: true,
            entries: Vec::new(),
        }
    }

    fn into_tree(self) -> TreeTable {
        TreeTable {
            range: self.range,
            entries: self.entries.into_iter().map(Entry::into_tree).collect(),
        }
    }

    /// The table as a value: the value and the table have the same range.
    fn into_value(self) -> TreeValue {
        TreeValue {
            range: self.range,
            kind: TreeKind::Table(self.into_tree()),
        }
    }
}

impl Entry {
    fn into_tree(self) -> TreeEntry {
        let value = match self.node {
            Node::Value(value) => value,
            Node::Table(table) => table.into_value(),
            Node::Tables { range, items } => TreeValue {
                range,
                kind: TreeKind::Array(items.into_iter().map(Table::into_value).collect()),
            },
        };
        TreeEntry {
            key: self.key,
            key_range: self.key_range,
            value,
        }
    }
}

fn owned(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|&key| key.to_owned()).collect()
}

/// The key a written key segment stands for: a bare key is itself, a quoted key is the text
/// between its quotes. A quoted key with an escape is outside this builder.
fn key_of(fixture: &str, written: &str) -> String {
    let between = |quote: char| {
        written
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
    };
    if let Some(inner) = between('"') {
        if inner.contains(['"', '\\']) {
            panic!(
                "{fixture}: TreeBuilder: the quoted key {written} holds an escape or a quote; this builder does not read escapes"
            );
        }
        return inner.to_owned();
    }
    if let Some(inner) = between('\'') {
        if inner.contains('\'') {
            panic!("{fixture}: TreeBuilder: the quoted key {written} holds a quote");
        }
        return inner.to_owned();
    }
    let bare = !written.is_empty()
        && written
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if !bare {
        panic!(
            "{fixture}: TreeBuilder: `{written}` is not a key as written (a bare key, or a quoted key with its quotes)"
        );
    }
    written.to_owned()
}

/// The table the entry indexes of `path` lead to, from the root.
fn table_at<'t>(root: &'t mut Table, path: &[usize], fixture: &str) -> &'t mut Table {
    let mut table = root;
    for &index in path {
        table = enter(table, index, true, fixture);
    }
    table
}

/// The index of the entry `key` of `table`. When the table has none, the key becomes a table
/// that exists only as a parent, with the range of this key segment (rule 5).
fn parent_entry(table: &mut Table, key: &str, key_range: ByteRange) -> usize {
    if let Some(index) = table.entries.iter().position(|entry| entry.key == key) {
        return index;
    }
    table.entries.push(Entry {
        key: key.to_owned(),
        key_range,
        node: Node::Table(Table::parent(key_range)),
    });
    table.entries.len() - 1
}

/// The table behind entry `index`. A header path goes through an array of tables into its
/// last element; a dotted key does not.
fn enter<'t>(
    table: &'t mut Table,
    index: usize,
    through_arrays: bool,
    fixture: &str,
) -> &'t mut Table {
    let Some(Entry { key, node, .. }) = table.entries.get_mut(index) else {
        panic!("{fixture}: TreeBuilder: lost the table that takes the next pair");
    };
    match node {
        Node::Table(inner) => inner,
        Node::Tables { items, .. } if through_arrays => match items.last_mut() {
            Some(last) => last,
            None => panic!("{fixture}: TreeBuilder: the array of tables `{key}` has no element"),
        },
        Node::Tables { .. } | Node::Value(_) => {
            panic!("{fixture}: TreeBuilder: `{key}` is not a table that a key can go into")
        }
    }
}

/// Puts a value at a key path below `table`. The last segment must be new in its table.
fn insert_value(table: &mut Table, segments: Vec<Segment>, value: TreeValue, fixture: &str) {
    let mut segments = segments;
    let Some((key, key_range)) = segments.pop() else {
        panic!("{fixture}: TreeBuilder: a key needs at least one key segment");
    };
    let mut table = table;
    for (parent, parent_range) in segments {
        let index = parent_entry(table, &parent, parent_range);
        table = enter(table, index, false, fixture);
    }
    if table.entries.iter().any(|entry| entry.key == key) {
        panic!(
            "{fixture}: TreeBuilder: the key `{key}` at byte {} is written twice in one table",
            key_range.start
        );
    }
    table.entries.push(Entry {
        key,
        key_range,
        node: Node::Value(value),
    });
}

/// Applies a header: `[a.b]`, or `[[a.b]]` when `array` is set. Returns the entry indexes
/// from the root to the table the header opens.
fn define(
    root: &mut Table,
    segments: Vec<Segment>,
    header: ByteRange,
    array: bool,
    fixture: &str,
) -> Vec<usize> {
    let mut segments = segments;
    let Some((key, key_range)) = segments.pop() else {
        panic!("{fixture}: TreeBuilder: a header needs at least one key segment");
    };
    let mut path = Vec::with_capacity(segments.len() + 1);
    let mut table = root;
    for (parent, parent_range) in segments {
        let index = parent_entry(table, &parent, parent_range);
        path.push(index);
        table = enter(table, index, true, fixture);
    }
    let found = table.entries.iter().position(|entry| entry.key == key);
    let Some(index) = found else {
        let node = if array {
            Node::Tables {
                range: header,
                items: vec![Table::headed(header)],
            }
        } else {
            Node::Table(Table::headed(header))
        };
        path.push(table.entries.len());
        table.entries.push(Entry {
            key,
            key_range,
            node,
        });
        return path;
    };
    match table.entries.get_mut(index).map(|entry| &mut entry.node) {
        // The table existed only as a parent; its own header now gives its range (rule 4).
        // The key keeps the range of where it was first written.
        Some(Node::Table(existing)) if !array && !existing.by_header => {
            existing.range = header;
            existing.by_header = true;
        }
        Some(Node::Tables { items, .. }) if array => items.push(Table::headed(header)),
        _ => panic!(
            "{fixture}: TreeBuilder: the header at byte {} names `{key}`, which the text already holds as something else or as a table with its own header",
            header.start
        ),
    }
    path.push(index);
    path
}
