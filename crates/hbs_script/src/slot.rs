//! The slot forms of a step (contract change SLOT-C, ADR 0067; `hbs_script.md` 32): the head
//! line `slot W`, the ordered expectation's child line `then C` and the end read
//! `expect C at end`.
//!
//! The words and the value of the head line are real. The parser does not read the forms yet:
//! a `slot` or `then` line is `unknown-keyword` and the words `at end` stay what the line's
//! form makes of them, until package SLOT-N1 adds the nodes (`NodeKind::Slot`,
//! `NodeKind::Then`, `Judge::at_end`), the keywords and the findings `slot-not-first`,
//! `then-needs-expect` and `at-end-needs-slot` (`hbs_script.md` 32.3).

use hbs_schema::Spanned;

use crate::node::ValueExpr;

/// The head word of a step's slot line (design 6.2). A keyword a person writes; package
/// SLOT-N1 adds it to [`Keyword`](crate::Keyword) with [`THEN`].
pub const SLOT: &str = "slot";

/// The head word of an ordered expectation's child line (design 6.5). After a condition the
/// word stays reserved (`then-reserved`).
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
