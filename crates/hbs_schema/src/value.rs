//! Values and the types they are declared with.

use crate::name::Name;
use crate::unit::{Dimension, Quantity};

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
}
