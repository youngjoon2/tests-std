//! Exact decimals, units and dimensions, values and value types, labels, step references,
//! diagnostics and the ranged data tree (contract 14, widened for stage 2), and the words of a
//! pack refusal's next step that the command line and the pack manager share ([`next_step`],
//! package PKG-HINT-G).
//!
//! The description document is `docs/interfaces/hbs_schema.md`. Numbers are kept as written
//! and calculated exactly: a calculation gives the exact result or an error, never a rounded
//! value.
//!
//! No floating-point type appears in this crate.

mod decimal;
mod diagnostic;
mod label;
pub mod language;
mod name;
pub mod next_step;
mod note;
mod rating;
mod size_words;
mod step;
mod time;
mod tolerance;
mod tree;
mod unit;
mod utc;
mod value;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decimal::{Decimal, DecimalError};
pub use diagnostic::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Spanned,
};
pub use label::{
    BenchLayer, ClockName, EffectClass, InconclusiveReason, NotEvaluatedReason, Origin, SkipReason,
    Source, StopOn, Verdict, VerdictKind,
};
pub use name::{Name, TypeId, TypeName};
pub use note::{Detail, LimitNote};
pub use rating::{AddressRange, Rating};
pub use size_words::byte_size;
pub use step::{Digest, ScopeSeg, StepRef};
pub use time::{Nanos, TimeInterval, TimeSpan};
pub use tolerance::Tolerance;
pub use tree::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
pub use unit::{
    Dimension, Quantity, QuantityError, QuantityParseError, Unit, UnitDecl, UnitProblem, UnitTable,
};
pub use utc::UtcTime;
pub use value::{Value, ValueType};
