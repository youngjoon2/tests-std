//! Identifiers: names, type names and type ids.

use std::fmt;

/// An identifier: `[A-Za-z_][A-Za-z0-9_]*`. Letter case counts (`KL30` and `kl30` are two
/// names). Roles, groups, arguments, rails, readings and fields are named this way.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(String);

impl Name {
    /// The name with exactly this text. `None` when the text is not an identifier.
    pub fn new(text: &str) -> Option<Name> {
        is_identifier(text).then(|| Name(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of a device type: one or more identifiers joined by single dots (`supply`,
/// `acme.chamber`). The part before the last dot is the namespace of a pack.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeName(String);

impl TypeName {
    /// The type name with exactly this text. `None` when a part between dots is not an
    /// identifier.
    pub fn new(text: &str) -> Option<TypeName> {
        text.split('.')
            .all(is_identifier)
            .then(|| TypeName(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A device type with its major version. The text form is `name@major` (`supply@1`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId {
    pub name: TypeName,
    pub major: u32,
}

impl TypeId {
    /// Reads the text form. The only accepted spelling of an id is the one made of its type
    /// name, `@`, and the major as a decimal number without sign and without a leading zero.
    pub fn parse(text: &str) -> Option<TypeId> {
        let (name, major) = text.split_once('@')?;
        Some(TypeId {
            name: TypeName::new(name)?,
            major: plain_u32(major)?,
        })
    }
}

/// The text form `name@major`, the one spelling [`TypeId::parse`] accepts.
impl fmt::Display for TypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name.as_str(), self.major)
    }
}

/// `[A-Za-z_][A-Za-z0-9_]*`: the shape of a name, of each part of a type name and of a unit
/// symbol a pack declares.
pub(crate) fn is_identifier(text: &str) -> bool {
    let mut bytes = text.bytes();
    let starts = bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_');
    starts && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// The number a text spells in the one plain way: ASCII digits only, no sign, no leading
/// zero (zero is `0`), inside the range of `u32`.
pub(crate) fn plain_u32(text: &str) -> Option<u32> {
    let digits_only = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits_only || leading_zero {
        return None;
    }
    text.parse().ok()
}
