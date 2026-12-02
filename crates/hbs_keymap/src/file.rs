//! The rows of the user key file `keymap.toml` (`hbs_keymap.md` 7), decoded from the TOML tree
//! that `hbs_files::parse_toml` builds. This module keeps what the file says, as written; whether
//! a row applies is decided against the catalog in [`crate::table`].

use hbs_schema::Tree;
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
    /// Skeleton: package KEY-N1 fills [`decode_keymap`] and removes this variant.
    NotInThisStage,
}

impl KeymapFileError {
    /// The fixed spelling of the kind (`hbs_keymap.md` 7.4).
    pub fn as_str(&self) -> &'static str {
        match self {
            KeymapFileError::VersionMissing => "version-missing",
            KeymapFileError::VersionUnknown { .. } => "version-unknown",
            KeymapFileError::NotRows { .. } => "not-rows",
            KeymapFileError::TooManyRows { .. } => "too-many-rows",
            KeymapFileError::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// Decodes the tree of a key file. `source` is the text the tree was built from; the raw values
/// are its bytes. Skeleton: `Err(KeymapFileError::NotInThisStage)` until package KEY-N1.
pub fn decode_keymap(tree: &Tree, source: &str) -> Result<UserKeymap, KeymapFileError> {
    let _ = (tree, source);
    Err(KeymapFileError::NotInThisStage)
}
