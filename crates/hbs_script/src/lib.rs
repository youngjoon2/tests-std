//! The `.hbt` syntax without command knowledge, and the condition grammar (contracts 15 and
//! 22).
//!
//! The description document is `docs/interfaces/hbs_script.md`. [`parse`] reads a document
//! line by line into nodes: every line that is neither blank nor a comment is one node, typed
//! when it is a form of HBT 1 in a place that takes it, and kept as it is with its one
//! diagnostic when it is not. [`parse_condition`] reads one condition; the `.hbt` judging
//! lines are read by the same grammar.
//!
//! Contract 22 widens the tree to the whole of HBT 1 and adds the place rules of design 6.6
//! that need only the text, the comment ownership and structure edits of design 6.10, the
//! quick fixes, the standard form, the token classes and the outline. [`tokens`] and
//! [`outline`] are real bodies; the edit functions are the stage stub until the package
//! S2-N4b.
//!
//! This crate asks nothing about what a verb, a reading or a type declares. A typed node says
//! what a line is by its text alone; whether it can run is the plan's question.

mod condition;
mod edit;
mod form;
mod kind;
mod node;
mod parse;
mod scan;
mod value;
mod view;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use condition::{CompareOp, Condition, ConditionTest, Operand, parse_condition};
pub use edit::{
    Block, ChildPlace, EditOp, EditPlan, EditRefusal, FixRefusal, FormatRefusal, block_of, edit,
    format, quick_fix,
};
pub use kind::ScriptKind;
pub use node::{
    Action, Argument, Call, Judge, Keyword, MAX_DEPTH, Node, NodeKind, OnFail, Param, ParamType,
    Radix, Reference, Script, Start, Uses, ValueExpr, WatchMode, Within,
};
pub use parse::parse;
pub use view::{OutlineItem, OutlineKind, Token, TokenClass, outline, tokens};
