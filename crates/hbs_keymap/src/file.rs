//! The rows of the user key file `keymap.toml` (`hbs_keymap.md` 7), decoded from the TOML tree
//! that `hbs_files::parse_toml` builds. This module keeps what the file says, as written; whether
//! a row applies is decided against the catalog in [`crate::table`].

use hbs_schema::{Tree, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

/// The file's name in the roaming app folder, beside `settings.toml` (`hbs_keymap.md` 7.1).
pub const KEYMAP_FILE: &str = "keymap.toml";

/// The one version of the file this build reads (`version = 1`).
pub const KEYMAP_VERSION: i128 = 1;

/// The largest file read, in bytes: 1 MiB. A code constant (ST-3).
pub const KEYMAP_MAX_BYTES: u64 = 1_048_576;

/// The most rows (`bind` and `unbind` together) read. A code constant (ST-3).
pub const KEYMAP_ROWS_MAX: usize = 2_048;

/// The two kinds of row: the arrays of tables `[[bind]]` and `[[unbind]]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RowKind {
    Bind,
    Unbind,
}

impl RowKind {
    /// The table name as written (`bind`, `unbind`).
    pub fn as_str(self) -> &'static str {
        match self {
            RowKind::Bind => "bind",
            RowKind::Unbind => "unbind",
        }
    }

    /// The kind spelled `text`. `None` for any other word.
    pub fn from_spelling(text: &str) -> Option<RowKind> {
        [RowKind::Bind, RowKind::Unbind]
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

/// One field of a row as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawField {
    /// The bytes of the value as written, quotes included.
    pub raw: String,
    /// The text the value stands for when it is a TOML string; `None` for any other kind.
    pub text: Option<String>,
    /// Where the value is written.
    pub range: ByteRange,
}

/// A key the version does not know, kept with its value as written (`hbs_keymap.md` 7.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownEntry {
    pub key: String,
    pub raw: String,
    pub range: ByteRange,
}

/// One table of `[[bind]]` or `[[unbind]]`, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: RowKind,
    /// The place of the row in its array, from 0.
    pub index: usize,
    /// The range of the row's table (its header).
    pub range: ByteRange,
    pub key: Option<RawField>,
    pub action: Option<RawField>,
    pub context: Option<RawField>,
    /// Fields of the row the version does not know, in file order. A row with one is not
    /// applied (the field may be a condition).
    pub unknown: Vec<UnknownEntry>,
}

/// The file as written: its rows in file order of each array (`bind` first, then `unbind`) and
/// the root keys the version does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserKeymap {
    pub rows: Vec<Row>,
    pub unknown: Vec<UnknownEntry>,
}

/// Why the file's user layer is not applied at all (`hbs_keymap.md` 7.4). The file is never
/// written back by the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapFileError {
    /// The root has no `version`.
    VersionMissing,
    /// `version` is not the integer [`KEYMAP_VERSION`]; `raw` as written (`2`, `"1"`).
    VersionUnknown { raw: String, range: ByteRange },
    /// `bind` or `unbind` is not an array of tables.
    NotRows {
        kind: RowKind,
        raw: String,
        range: ByteRange,
    },
    /// More rows than [`KEYMAP_ROWS_MAX`].
    TooManyRows { count: usize, limit: usize },
}

impl KeymapFileError {
    /// The fixed spelling of the kind (`hbs_keymap.md` 7.4).
    pub fn as_str(&self) -> &'static str {
        match self {
            KeymapFileError::VersionMissing => "version-missing",
            KeymapFileError::VersionUnknown { .. } => "version-unknown",
            KeymapFileError::NotRows { .. } => "not-rows",
            KeymapFileError::TooManyRows { .. } => "too-many-rows",
        }
    }
}

/// The root key of the file's version.
const VERSION_KEY: &str = "version";

/// Decodes the tree of a key file (`hbs_keymap.md` 7). `source` is the text the tree was built
/// from (`hbs_files::parse_toml`); every `raw` is its bytes at the value's range.
///
/// The file errors are checked in this order, the first that holds being the error: no
/// `version`; `version` not the integer [`KEYMAP_VERSION`]; `bind`, then `unbind`, not rows;
/// more than [`KEYMAP_ROWS_MAX`] rows of both together. Rows are the elements of an array of
/// tables written with headers (`[[bind]]`), which a tree shows by range rule 6: the array's
/// range is its first element's header. Anything else under `bind` or `unbind` is `not-rows`
/// with the value as written: a string, a table (`[bind]`), an inline array (`bind = []`,
/// `bind = [{ .. }]`), which the key editor could not change row by row (`hbs_files.md` 42).
///
/// A row keeps `key`, `action` and `context` as written, whatever their kind, and every other
/// field of its table in file order as unknown. A field written twice in one table (which no
/// tree of `parse_toml` holds) keeps its first value and the later ones as unknown, so the row
/// is not applied. The root keys other than `version`, `bind` and `unbind` are kept in file
/// order as unknown.
///
/// A range outside `source` (a tree of another text, a defect of the caller) gives an empty
/// `raw`; the decoding itself reads only the tree.
pub fn decode_keymap(tree: &Tree, source: &str) -> Result<UserKeymap, KeymapFileError> {
    let root = &tree.root;
    let Some(version) = root.get(VERSION_KEY) else {
        return Err(KeymapFileError::VersionMissing);
    };
    if !matches!(version.value.kind, TreeKind::Integer(KEYMAP_VERSION)) {
        return Err(KeymapFileError::VersionUnknown {
            raw: written(source, version.value.range),
            range: version.value.range,
        });
    }
    let binds = row_tables(root, RowKind::Bind, source)?;
    let unbinds = row_tables(root, RowKind::Unbind, source)?;
    let count = binds.len() + unbinds.len();
    if count > KEYMAP_ROWS_MAX {
        return Err(KeymapFileError::TooManyRows {
            count,
            limit: KEYMAP_ROWS_MAX,
        });
    }
    let rows = [(RowKind::Bind, binds), (RowKind::Unbind, unbinds)]
        .into_iter()
        .flat_map(|(kind, tables)| {
            tables
                .into_iter()
                .enumerate()
                .map(move |(index, (range, table))| row(kind, index, range, table, source))
        })
        .collect();
    let unknown = root
        .entries
        .iter()
        .filter(|entry| {
            entry.key != VERSION_KEY
                && entry.key != RowKind::Bind.as_str()
                && entry.key != RowKind::Unbind.as_str()
        })
        .map(|entry| unknown_entry(&entry.key, &entry.value, source))
        .collect();
    Ok(UserKeymap { rows, unknown })
}

/// The tables of the rows of `kind`, each with its header's range: none when the root has no
/// such key, `not-rows` when its value is not an array of tables written with headers.
fn row_tables<'t>(
    root: &'t TreeTable,
    kind: RowKind,
    source: &str,
) -> Result<Vec<(ByteRange, &'t TreeTable)>, KeymapFileError> {
    let Some(entry) = root.get(kind.as_str()) else {
        return Ok(Vec::new());
    };
    let value = &entry.value;
    let not_rows = || KeymapFileError::NotRows {
        kind,
        raw: written(source, value.range),
        range: value.range,
    };
    let TreeKind::Array(items) = &value.kind else {
        return Err(not_rows());
    };
    // Range rule 6: an array of tables written with headers has the range of its first
    // header, which is also its first element's range. An inline array has its brackets.
    if items.first().map(|first| first.range) != Some(value.range) {
        return Err(not_rows());
    }
    items
        .iter()
        .map(|item| match &item.kind {
            TreeKind::Table(table) => Ok((item.range, table)),
            _ => Err(not_rows()),
        })
        .collect()
}

/// One row as written.
fn row(kind: RowKind, index: usize, range: ByteRange, table: &TreeTable, source: &str) -> Row {
    let mut row = Row {
        kind,
        index,
        range,
        key: None,
        action: None,
        context: None,
        unknown: Vec::new(),
    };
    for entry in &table.entries {
        let slot = match entry.key.as_str() {
            "key" => &mut row.key,
            "action" => &mut row.action,
            "context" => &mut row.context,
            _ => {
                row.unknown
                    .push(unknown_entry(&entry.key, &entry.value, source));
                continue;
            }
        };
        if slot.is_some() {
            row.unknown
                .push(unknown_entry(&entry.key, &entry.value, source));
            continue;
        }
        *slot = Some(RawField {
            raw: written(source, entry.value.range),
            text: match &entry.value.kind {
                TreeKind::Text(text) => Some(text.clone()),
                _ => None,
            },
            range: entry.value.range,
        });
    }
    row
}

fn unknown_entry(key: &str, value: &TreeValue, source: &str) -> UnknownEntry {
    UnknownEntry {
        key: key.to_owned(),
        raw: written(source, value.range),
        range: value.range,
    }
}

/// The bytes of `source` at `range`, or the empty text when the range is not a part of it.
fn written(source: &str, range: ByteRange) -> String {
    source
        .get(range.start..range.end)
        .map(str::to_owned)
        .unwrap_or_default()
}
