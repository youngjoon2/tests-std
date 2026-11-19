//! Reading a TOML document into a ranged tree.

use hbs_schema::Tree;
use hbs_text::ByteRange;

/// Why a document could not be read into a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TomlError {
    /// The bytes are not UTF-8. `valid_up_to` is the length of the longest valid prefix.
    InvalidUtf8 { valid_up_to: usize },
    /// The TOML parser refused the document: a syntax error, a key written twice in one
    /// table, a table defined twice, a value out of range. `range` is where the parser says
    /// the fault is, when it says; `detail` is the parser's own message, kept as written.
    Syntax {
        range: Option<ByteRange>,
        detail: String,
    },
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// Reads a TOML 1.0 document into a [`Tree`] with the byte range of every key and value
/// (the range rules of contract 14). A document with a repeated key is refused, never read
/// with one of the values.
///
/// The skeleton reads nothing: it answers [`TomlError::NotInThisStage`].
pub fn parse_toml(_bytes: &[u8]) -> Result<Tree, TomlError> {
    Err(TomlError::NotInThisStage)
}
