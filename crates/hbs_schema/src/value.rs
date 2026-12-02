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
    /// A quantity of any dimension (ADR 0059, package CALC-N1): a parameter of a code command
    /// declared `quantity`. The dimension of the value a call gives is the parameter's in that
    /// call. Only a code command declares it; no value is checked against it without the call.
    AnyQuantity,
    /// A quantity of the dimension the parameter of this name gets in the same call (ADR 0059):
    /// a code command's parameter declared `like:<name>`, or its output declared `like = "<name>"`.
    /// Only a code command declares it, and only the call gives it a dimension.
    Like(Name),
    /// A quantity in the unit the `unit` parameter of this name gets in the same call (ADR 0059):
    /// a code command's output declared `like_unit = "<name>"`. Only the call gives it a unit.
    LikeUnit(Name),
}

impl ValueType {
    /// The declared parameter type as shown alongside its input.
    pub fn declaration(&self, units: &crate::UnitTable) -> String {
        match self {
            Self::AnyQuantity => "quantity".into(),
            Self::Like(n) => format!("like:{}", n.as_str()),
            Self::LikeUnit(n) => format!("like_unit:{}", n.as_str()),
            Self::Quantity(d) => units
                .dimension_name(d)
                .map(str::to_owned)
                .unwrap_or_else(|| match d {
                    Dimension::Pack(n) => n.as_str().into(),
                    Dimension::Data => "data".into(),
                    Dimension::DataRate => "data-rate".into(),
                    _ => "차원 알 수 없음".into(),
                }),
            Self::Int => "int".into(),
            Self::Bool => "bool".into(),
            Self::Text => "text".into(),
            Self::Bytes => "bytes".into(),
            Self::Address => "address".into(),
            Self::Path => "path".into(),
            Self::Image => "image".into(),
            Self::Unit => "unit".into(),
            Self::Role(n) => format!("role {}", n.as_str()),
            Self::Enum(ns) => ns.iter().map(Name::as_str).collect::<Vec<_>>().join(" | "),
        }
    }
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
