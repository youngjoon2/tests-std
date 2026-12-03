//! The session forms of a test (contract change P3-C1, ADR 0061 and ADR 0062;
//! `hbs_script.md` 33): the head line `update HANDLE ARGS`, the handle read `h.state` and
//! `h.<field>` and the secret reference `$secret.<name>`.
//!
//! A handle read needs no new form: `h.state` is the source `ROLE.READING` of every condition,
//! and whether the first name is a role or a handle is the plan's question (`hbs_plan.md`,
//! "P3-C1"). The words and the line's value are real. The parser does not read the new forms
//! yet: an `update` line is `unknown-keyword`, and `$secret.<name>` is the reference
//! `Reference::Name { name: secret, field: Some(<name>) }`, which the plan does not bind,
//! until package P3-N1 adds `Keyword::Update` (after `Start`), `NodeKind::Update`,
//! `Reference::Secret` and their findings (`hbs_script.md` 33.3).

use hbs_schema::{Name, Spanned};

use crate::node::{Argument, ValueExpr};

/// The head word of a session's update line (design 6.2). A keyword a person writes; package
/// P3-N1 adds it to [`Keyword`](crate::Keyword) after `start`: 34 keywords.
pub const UPDATE: &str = "update";

/// The first name of a secret reference `$secret.<name>` (design 6.3). Like `dut`, it is a root
/// of a reference: `$secret` alone, and a secret reference with more than one name after it, is
/// no value (`line-invalid`).
pub const SECRET: &str = "secret";

/// `update HANDLE [value] [NAME=value ..]`: the handle of a session and the arguments it changes.
/// Argument lines under it are children, as under an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub handle: Spanned<Name>,
    /// The one unnamed value before the named ones, when the line has one.
    pub primary: Option<Spanned<ValueExpr>>,
    pub args: Vec<Argument>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words are the contract's (design 6.2 and 6.3): catches a word spelled otherwise,
    /// which the hand fixtures of `fixtures/s15/session/` would not match.
    #[test]
    fn the_session_words_are_the_contracts() {
        assert_eq!([UPDATE, SECRET], ["update", "secret"]);
    }
}
