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
//! quick fixes, the standard form, the token classes and the outline. [`block_of`] and
//! [`edit`] plan structure edits, [`quick_fix`] fixes one finding and [`format`] writes the
//! standard form; each returns patches for the snapshot it was given and applies nothing.
//!
//! A CSV draft's `unconverted` line (ADR 0056) is a typed node of its own
//! ([`NodeKind::Unconverted`]); its head word [`UNCONVERTED`] is no [`Keyword`].
//!
//! This crate asks nothing about what a verb, a reading or a type declares. A typed node says
//! what a line is by its text alone; whether it can run is the plan's question.

mod condition;
mod edit;
mod fix;
mod form;
mod kind;
mod lines;
mod node;
mod parse;
mod scan;
// The session forms of a test (contract change P3-C1, ADR 0061 and 0062): words and the update
// line's value.
pub mod session;
// The slot forms of a step (contract change SLOT-C, ADR 0067): words and the head line's value.
pub mod slot;
mod standard;
mod value;
mod view;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use condition::{CompareOp, Condition, ConditionTest, Operand, parse_condition};
pub use edit::{
    Block, ChildPlace, EditOp, EditPlan, EditRefusal, InsertionRules, WritePlace, block_of, edit,
    insert_at, insertion_rules, move_sibling, review_blocks,
};
pub use fix::{FixRefusal, quick_fix};
pub use kind::ScriptKind;
pub use node::{
    Action, Argument, Call, Judge, Keyword, MAX_DEPTH, Node, NodeKind, OnFail, Param, ParamType,
    Radix, Reference, Script, Start, UNCONVERTED, Unconverted, UnconvertedReason, Uses, ValueExpr,
    WatchMode, Within,
};
pub use parse::parse;
pub use standard::{FormatRefusal, format};
pub use view::{OutlineItem, OutlineKind, Token, TokenClass, outline, tokens};
