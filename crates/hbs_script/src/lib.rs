//! The `.hbt` syntax without command knowledge, and the condition grammar (contract 15).
//!
//! The description document is `docs/interfaces/hbs_script.md`. [`parse`] reads a document
//! line by line into nodes: every line that is neither blank nor a comment is one node, typed
//! when it is a form of the stage-1 subset, and kept as it is with its one diagnostic when it
//! is not. [`parse_condition`] reads one condition; the `.hbt` lines `expect` and `always`
//! are read by the same grammar.
//!
//! This crate asks nothing about what a verb, a reading or a type declares. A typed node says
//! what a line is by its text alone; whether it can run is the plan's question.

mod condition;
mod kind;
mod node;
mod parse;
mod scan;
mod value;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use condition::{CompareOp, Condition, ConditionTest, Operand, parse_condition};
pub use kind::ScriptKind;
pub use node::{
    Action, Argument, Keyword, Node, NodeKind, Script, UnsupportedKind, Uses, ValueExpr, Within,
};
pub use parse::parse;
