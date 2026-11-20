//! Range patches of TOML documents: an edit is one replaced byte range of the document, so
//! no byte outside it changes (ACC-2.3, edit locality; O4: `toml_edit` reads, never writes).

use hbs_schema::Tree;
use hbs_text::Patch;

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
    /// Not in this stage's skeleton. The wave package of `hbs_files` removes it.
    NotInThisStage,
}

/// The patch that sets the scalar at `path` to `value`: the value token, quotes included,
/// and nothing else of its line.
///
/// Stage stub: `Err(PatchError::NotInThisStage)`.
pub fn patch_set_value(
    source: &[u8],
    tree: &Tree,
    path: &[&str],
    value: &TomlScalar,
) -> Result<Patch, PatchError> {
    let _ = (source, tree, path, value);
    Err(PatchError::NotInThisStage)
}

/// The patch that inserts `key = value` into the table at `table`: an empty range at the end
/// of the last line of the table's body, replaced by one line break of the file's kind and
/// the entry.
///
/// Stage stub: `Err(PatchError::NotInThisStage)`.
pub fn patch_insert_key(
    source: &[u8],
    tree: &Tree,
    table: &[&str],
    key: &str,
    value: &TomlScalar,
) -> Result<Patch, PatchError> {
    let _ = (source, tree, table, key, value);
    Err(PatchError::NotInThisStage)
}

/// The patch that removes the entry at `path`: its whole line or lines with one line break.
///
/// Stage stub: `Err(PatchError::NotInThisStage)`.
pub fn patch_remove_key(source: &[u8], tree: &Tree, path: &[&str]) -> Result<Patch, PatchError> {
    let _ = (source, tree, path);
    Err(PatchError::NotInThisStage)
}

/// The patch that appends the table `[<header>]` with `entries`: an empty range at the end
/// of the file.
///
/// Stage stub: `Err(PatchError::NotInThisStage)`.
pub fn patch_append_table(
    source: &[u8],
    tree: &Tree,
    header: &[&str],
    entries: &[(String, TomlScalar)],
) -> Result<Patch, PatchError> {
    let _ = (source, tree, header, entries);
    Err(PatchError::NotInThisStage)
}
