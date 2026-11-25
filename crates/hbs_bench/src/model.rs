//! A simulation model (`*.sim.toml`): start states of twins and rules that join them. The
//! effects `emit` and `put` are contract 24's (`hbs_bench.md` 5.1); a rule that answers the
//! calls of a twin's verb (`on`) is package FX-TWIN's (`hbs_bench.md` 5.5).

use hbs_schema::{Name, Nanos, Quantity, Spanned, Value};
use hbs_script::Condition;

/// One simulation model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimModel {
    /// In file order.
    pub initial: Vec<InitialState>,
    /// In file order.
    pub rules: Vec<Rule>,
}

/// The start state of one role's twin: the state values that replace the type's defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitialState {
    pub role: Name,
    /// Twin state names with their values, in file order.
    pub values: Vec<(Name, Value)>,
}

/// One rule: when every condition holds, after the delay, the effects apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Conditions of the shared grammar. Their ranges are offsets into the condition's own
    /// text, not into the file.
    pub when: Vec<Condition>,
    pub after: Nanos,
    /// In file order.
    pub effects: Vec<RuleEffect>,
}

/// What an active rule does.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleEffect {
    /// The role's twin input `input` is driven by `value` while the rule is active.
    Draw {
        role: Name,
        input: Name,
        value: Quantity,
    },
    /// The role's twin produces one event of its event reading `reading` at the instant the
    /// rule becomes active (contract 24). Each field is the text as written, with its range in
    /// the file; `None` is the bare string form, which gives the reading's default field. The
    /// twin world reads each text by the type of its field.
    Emit {
        role: Name,
        reading: Name,
        fields: Vec<(Option<Name>, Spanned<String>)>,
    },
    /// At the instant the rule becomes active, the entry `key` of the role's twin table
    /// `table` gets `value` (contract 24); it stays when the rule goes idle. Key and value are
    /// the texts as written, with their ranges in the file; the twin world reads them by the
    /// table's key and value types.
    Put {
        role: Name,
        table: Name,
        key: Spanned<String>,
        value: Spanned<String>,
    },
    /// No effect of its own: it makes the rule an answer rule (package FX-TWIN, `hbs_bench.md`
    /// 5.5). The rule answers each call of the verb `verb` of the role `role`'s twin that the
    /// twin carries out with each argument written here equal to the call's: its other effects
    /// (`emit`, `put`) apply once per such call, the rule's delay after it, while its
    /// conditions hold from the call to then. A rule holds at most one, and no `Draw`. Each
    /// argument is the text as written, with its range in the file, in file order; the twin
    /// world reads it by the parameter's type. No argument answers every call of the verb.
    ///
    /// It stands among the effects, at the place of its key, because a rule's other parts are
    /// fields that other crates build by name, and this enumeration is the open part of a rule
    /// (`#[non_exhaustive]`, W-3).
    On {
        role: Name,
        verb: Name,
        args: Vec<(Name, Spanned<String>)>,
    },
}
