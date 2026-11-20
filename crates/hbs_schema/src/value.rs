//! Values and the types they are declared with.

use crate::name::{Name, TypeName};
use crate::unit::{Dimension, Quantity, Unit};

/// The declared type of an argument, a reading field or a twin variable. A duration is
/// `Quantity(Dimension::Duration)`.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueType {
    Quantity(Dimension),
    Int,
    Bool,
    Text,
    /// The words of an enumeration, in declared order.
    Enum(Vec<Name>),
    /// A run of bytes.
    Bytes,
    /// A memory address.
    Address,
    /// A file path, written raw and relative to the file that holds it.
    Path,
    /// A file path that names an image to load. Its value is a [`Value::Path`]; the type says
    /// that it is an image.
    Image,
    /// A role of the run whose device type has this name.
    Role(TypeName),
    /// A unit symbol (the `unit` argument of a reading the engine derives from a line). Its
    /// value is a [`Value::Unit`].
    Unit,
}

/// One value. A value alone does not carry its [`ValueType`]: it is checked against a
/// declared type by the one who holds the declaration.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Quantity(Quantity),
    Int(i128),
    Bool(bool),
    Text(String),
    /// An enumeration word. The product reads no meaning from the word.
    Word(Name),
    Bytes(Vec<u8>),
    Address(u64),
    /// A path as written. An image value is a path too.
    Path(String),
    /// The name of a role.
    Role(Name),
    /// A unit of the table the value was read with: the value of a [`ValueType::Unit`]
    /// (contract 14 widened by contract 24, S2-C decisions 23 item 4).
    Unit(Unit),
}
