//! The stage-1 subset of a simulation model (`*.sim.toml`): start states of twins and rules
//! that join them.

use hbs_schema::{Name, Nanos, Quantity, Value};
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
}
