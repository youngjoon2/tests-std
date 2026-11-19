//! Exact decimals, units and dimensions, values and value types, labels, step references,
//! diagnostics and the ranged data tree (contract 14).
//!
//! The description document is `docs/interfaces/hbs_schema.md`. This is the contract skeleton:
//! the types, the constructors, the accessors, the product unit table and the closed spelling
//! tables are real. The bodies that read a number, calculate or convert answer with the stage
//! error of their error type until the stage-1 implementation package fills them.
//!
//! No floating-point type appears in this crate.

mod decimal;
mod diagnostic;
mod label;
mod name;
mod note;
mod step;
mod time;
mod tree;
mod unit;
mod value;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decimal::{Decimal, DecimalError};
pub use diagnostic::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Spanned,
};
pub use label::{
    ClockName, EffectClass, InconclusiveReason, NotEvaluatedReason, Origin, SkipReason, Source,
    Verdict, VerdictKind,
};
pub use name::{Name, TypeId, TypeName};
pub use note::{Detail, LimitNote};
pub use step::{Digest, ScopeSeg, StepRef};
pub use time::{Nanos, TimeInterval, TimeSpan};
pub use tree::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
pub use unit::{Dimension, Quantity, QuantityError, QuantityParseError, Unit, UnitTable};
pub use value::{Value, ValueType};
