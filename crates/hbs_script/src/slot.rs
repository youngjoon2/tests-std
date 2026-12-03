//! The slot forms of a step (contract change SLOT-C, ADR 0067; `hbs_script.md` 32): the head
//! line `slot W`, the ordered expectation's child line `then C` and the end read
//! `expect C at end`.
//!
//! The parser reads them (package SLOT-N1): a `slot` line is [`NodeKind::Slot`], a `then`
//! line [`NodeKind::Then`], and the words `at end` of an `expect` line are
//! [`Judge::at_end`](crate::Judge::at_end). A line in a place that does not take it is
//! `slot-not-first`, `then-needs-expect` or `at-end-needs-slot` (`hbs_script.md` 32.3 and
//! 32.4). What the time means is the plan's and the engine's.
//!
//! [`NodeKind::Slot`]: crate::NodeKind::Slot
//! [`NodeKind::Then`]: crate::NodeKind::Then

use hbs_schema::Spanned;

use crate::node::ValueExpr;

/// The head word of a step's slot line (design 6.2): [`Keyword::Slot`](crate::Keyword::Slot).
pub const SLOT: &str = "slot";

/// The head word of an ordered expectation's child line (design 6.5):
/// [`Keyword::Then`](crate::Keyword::Then). After a condition the word stays reserved
/// (`then-reserved`).
pub const THEN: &str = "then";

/// The two words after the condition of an end read, as the line's last two tokens.
pub const AT_END: [&str; 2] = ["at", "end"];

/// `slot W`: the length of a step's slot as written (a duration, or a reference to one).
/// Whether it is a duration and above zero is the plan's question (`slot-length`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub length: Spanned<ValueExpr>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words are the contract's (design 6.2): catches a word spelled otherwise, which the
    /// hand fixtures of `fixtures/s13/slot/` would not match.
    #[test]
    fn the_slot_words_are_the_contracts() {
        assert_eq!([SLOT, THEN], ["slot", "then"]);
        assert_eq!(AT_END, ["at", "end"]);
    }
}
