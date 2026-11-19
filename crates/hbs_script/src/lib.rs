//! The `.hbt` syntax without command knowledge, and the condition grammar (contract 15).
//!
//! The description document is `docs/interfaces/hbs_script.md`. This is the contract skeleton:
//! the node types, the condition types and the spelling table of the diagnostic kinds are
//! real. The two bodies that read text, [`parse`] and [`parse_condition`], answer with one
//! diagnostic of the stage kind until the stage-1 implementation package fills them.
//!
//! This crate asks nothing about what a verb, a reading or a type declares. A typed node says
//! what a line is by its text alone; whether it can run is the plan's question.

mod condition;
mod kind;
mod node;
mod parse;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use condition::{CompareOp, Condition, ConditionTest, Operand, parse_condition};
pub use kind::ScriptKind;
pub use node::{
    Action, Argument, Keyword, Node, NodeKind, Script, UnsupportedKind, Uses, ValueExpr, Within,
};
pub use parse::parse;
