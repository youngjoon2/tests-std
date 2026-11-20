//! What calls and the clock change in a world, and how values are found in it: the value of a
//! variable (section 3), a reading (section 5.4), a verb (section 5.3), the state of the rules
//! and how a time is settled (sections 6.1 and 6.2), and the next activation (section 6.3).
//!
//! Every function that changes the live state works on a copy that the caller keeps only when
//! the whole call succeeds, so a failed call leaves the world as it was (section 8).

use hbs_catalog::ReadingField;
use hbs_schema::{Name, Nanos, Value, ValueType};

use crate::error::SimError;
use crate::event::TwinEvent;
use crate::reply::TwinValue;
use crate::setup::{Expr, FieldTest, ReadingSetup, RuleSetup, Setup, TwinSetup, VerbSetup};
use crate::setup::{mismatch, unknown};

/// The part of a world that calls and the clock change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Live {
    pub(crate) now: Nanos,
    /// One entry per twin, in the order of the setup's twins.
    pub(crate) state: Vec<RoleState>,
    /// One entry per rule, in the order of the setup's rules.
    pub(crate) phases: Vec<Phase>,
    /// The events produced and not taken yet, oldest first (contract 24, section 3.1). No
    /// form this world runs produces one yet, so it stays empty until the wave package of
    /// this crate runs `emit`.
    pub(crate) events: Vec<TwinEvent>,
}

/// The current values of the state variables of one role's twin, in type-file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RoleState {
    pub(crate) role: Name,
    pub(crate) values: Vec<(Name, Value)>,
}

/// The state of one rule (section 6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Its conditions do not hold.
    Resting,
    /// Its conditions hold since this time; it becomes active at that time plus its delay.
    Waiting { since: Nanos },
    /// Its draws are part of the inputs they name.
    Active,
}

impl Phase {
    /// The next state of a rule in this state, whose conditions hold or not at `at`.
    fn next(self, holds: bool, after: Nanos, at: Nanos) -> Phase {
        match (self, holds) {
            (_, false) => Phase::Resting,
            (Phase::Resting, true) if after == Nanos(0) => Phase::Active,
            (Phase::Resting, true) => Phase::Waiting { since: at },
            (Phase::Waiting { since }, true) => match due(since, after) {
                Some(due) if due <= at => Phase::Active,
                _ => Phase::Waiting { since },
            },
            (Phase::Active, true) => Phase::Active,
        }
    }
}

/// The activation time `since + after`. `None` beyond `u64`: that time is never reached.
fn due(since: Nanos, after: Nanos) -> Option<Nanos> {
    since.0.checked_add(after.0).map(Nanos)
}

/// The most rounds at one instant that may change the state of a rule (section 6.2). The round
/// after them must change nothing; if it changes a state, the instant is not settled and the
/// answer is `Unsettled { at }`, as for a list of states that comes again. It also bounds what
/// settling keeps to find a list that comes again: one list of rule states per changing round.
///
/// Why a bound: within one instant the state variables do not change and the inputs are the
/// draws of the active rules, so the rounds go through lists of rule states, and a rule has at
/// most four states there (resting, waiting since before the instant, waiting since it,
/// active). A list that comes again therefore always ends the rounds, but only after up to 4^n
/// lists for n rules: rules that act as the bits of a counter take 2^bits rounds and keep as
/// many lists.
///
/// Why 1024: the models of stage 1 change the states in at most two rounds at one instant (the
/// board models have one rule, which changes at most once; row 24 of table 13.5 changes twice
/// before its list comes again), and the worlds of the property tests have at most three rules.
/// A model of at most five rules never reaches the bound: it has at most 4^5 = 1024 different
/// lists, so at most 1023 changing rounds before a list comes again. A chain of rules in which
/// each change makes the next rule hold changes once per rule, so chains of hundreds of rules
/// still settle. At the bound, settling evaluates at most 1025 rounds and keeps at most 1024
/// lists of one state per rule.
const MAX_CHANGING_ROUNDS: usize = 1024;

/// What settling keeps at one instant: the lists of rule states before the current one, one per
/// round that changed a state, so never more than [`MAX_CHANGING_ROUNDS`].
#[derive(Default)]
struct Trail {
    before: Vec<Vec<Phase>>,
}

/// What the list of states that a round gives means for the settling.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// It is the current list: the round changed nothing and the instant is settled.
    Settled,
    /// It is a new list, and now the current one.
    Changed,
    /// It came before at this instant, or it would be a change after the bound.
    Unsettled,
}

impl Trail {
    /// Takes the list `next` that a round gave after the list `current` (section 6.2, items 2
    /// and 3). A new list becomes `current`, and the list it replaces is kept; otherwise nothing
    /// changes.
    fn step(&mut self, current: &mut Vec<Phase>, next: Vec<Phase>) -> Step {
        if next == *current {
            return Step::Settled;
        }
        if self.before.len() >= MAX_CHANGING_ROUNDS || self.before.contains(&next) {
            return Step::Unsettled;
        }
        self.before.push(std::mem::replace(current, next));
        Step::Changed
    }
}

impl Setup {
    pub(crate) fn twin(&self, role: &Name) -> Option<&TwinSetup> {
        self.twins.iter().find(|twin| twin.role == *role)
    }

    /// The current value of the variable `var` of a twin: a state variable as it stands, an
    /// input as its base value plus the draws of the active rules that name it, in rule order
    /// and, within a rule, effect order, in the unit of the base value.
    fn value(&self, live: &Live, twin: &TwinSetup, var: &Name) -> Result<Value, SimError> {
        let Some(state) = live.state.iter().find(|state| state.role == twin.role) else {
            return Err(SimError::UnknownRole(twin.role.clone()));
        };
        if let Some((_, value)) = state.values.iter().find(|(name, _)| name == var) {
            return Ok(value.clone());
        }
        let Some(input) = twin.data.inputs.iter().find(|input| input.name == *var) else {
            return Err(unknown(&twin.role, var));
        };
        let mut value = input.initial.clone();
        for (rule, phase) in self.rules.iter().zip(&live.phases) {
            if *phase != Phase::Active {
                continue;
            }
            for draw in &rule.draws {
                if draw.role != twin.role || draw.input != *var {
                    continue;
                }
                let Value::Quantity(base) = &value else {
                    return Err(mismatch(&twin.role, var));
                };
                value = Value::Quantity(base.checked_add(&draw.value).map_err(SimError::Value)?);
            }
        }
        Ok(value)
    }

    fn evaluate(
        &self,
        live: &Live,
        twin: &TwinSetup,
        expr: &Expr,
        args: &[(Name, Value)],
    ) -> Result<Value, SimError> {
        match expr {
            Expr::Param(param) => args
                .iter()
                .find(|(name, _)| name == param)
                .map(|(_, value)| value.clone())
                .ok_or_else(|| unknown(&twin.role, param)),
            Expr::Var(var) => self.value(live, twin, var),
            Expr::Literal(value) => Ok(value.clone()),
        }
    }

    /// The answer of a reading entry (section 5.4): the fields of `values` while every
    /// condition of `when` holds, otherwise the first field with the value `otherwise`; each in
    /// the type of its field, in the order the type declares the fields, with the origin the
    /// type declares. Every condition is evaluated, so an error of one is never hidden by
    /// another that does not hold.
    pub(crate) fn read(
        &self,
        live: &Live,
        twin: &TwinSetup,
        entry: &ReadingSetup,
    ) -> Result<Vec<TwinValue>, SimError> {
        let mut holds = true;
        for condition in &entry.when {
            let left = self.value(live, twin, &condition.var)?;
            holds &= condition.test.holds(&left, &twin.role, &condition.var)?;
        }
        let given: Vec<(&Name, Value)> = if holds {
            entry
                .values
                .iter()
                .map(|(field, expr)| Ok((field, self.evaluate(live, twin, expr, &[])?)))
                .collect::<Result<_, SimError>>()?
        } else {
            match (entry.values.first(), &entry.otherwise) {
                (Some((field, _)), Some(otherwise)) => vec![(field, otherwise.clone())],
                _ => return Err(mismatch(&twin.role, &entry.declared.name)),
            }
        };
        let mut placed = Vec::with_capacity(given.len());
        for (field, value) in given {
            let Some((at, declared)) = entry
                .declared
                .fields
                .iter()
                .enumerate()
                .find(|(_, known)| known.name == *field)
            else {
                return Err(unknown(&twin.role, field));
            };
            placed.push((at, declared, value));
        }
        placed.sort_by_key(|(at, _, _)| *at);
        placed
            .into_iter()
            .map(|(_, declared, value)| {
                Ok(TwinValue {
                    name: declared.name.clone(),
                    value: in_field(&twin.role, declared, value)?,
                    origin: entry.declared.origin,
                })
            })
            .collect()
    }

    /// The value of the field a rule condition reads: the reading of that role read as a call
    /// reads it (section 7.2).
    fn field(&self, live: &Live, test: &FieldTest) -> Result<Value, SimError> {
        let Some(twin) = self.twin(&test.role) else {
            return Err(SimError::UnknownRole(test.role.clone()));
        };
        let Some(entry) = twin
            .readings
            .iter()
            .find(|entry| entry.declared.name == test.reading)
        else {
            return Err(unknown(&test.role, &test.reading));
        };
        self.read(live, twin, entry)?
            .into_iter()
            .find(|value| value.name == test.field)
            .map(|value| value.value)
            .ok_or_else(|| unknown(&test.role, &test.field))
    }

    /// Whether every condition of a rule holds. All of them are evaluated, so the answer and
    /// its errors do not depend on the order of the conditions.
    fn holds(&self, live: &Live, rule: &RuleSetup) -> Result<bool, SimError> {
        let mut holds = true;
        for test in &rule.when {
            let left = self.field(live, test)?;
            holds &= test.test.holds(&left, &test.role, &test.field)?;
        }
        Ok(holds)
    }

    /// Settles the rules at `at` (section 6.2): rounds that evaluate every rule on the values of
    /// the round before and move every rule at once, until a round changes nothing. A round
    /// that gives a list of states seen before at this time would repeat forever, and a round
    /// that would change the states after [`MAX_CHANGING_ROUNDS`] rounds that did is not taken:
    /// either way the time cannot be settled.
    pub(crate) fn settle(&self, live: &mut Live, at: Nanos) -> Result<(), SimError> {
        let mut trail = Trail::default();
        loop {
            let next = self.round(live, at)?;
            match trail.step(&mut live.phases, next) {
                Step::Settled => return Ok(()),
                Step::Changed => {}
                Step::Unsettled => return Err(SimError::Unsettled { at }),
            }
        }
    }

    /// One round at `at` (section 6.2, item 1): the conditions of every rule on the current
    /// values, then the next state of every rule at once, so no rule sees the change of another
    /// in the same round.
    fn round(&self, live: &Live, at: Nanos) -> Result<Vec<Phase>, SimError> {
        let holds = self
            .rules
            .iter()
            .map(|rule| self.holds(live, rule))
            .collect::<Result<Vec<bool>, SimError>>()?;
        Ok(self
            .rules
            .iter()
            .zip(&live.phases)
            .zip(holds)
            .map(|((rule, phase), holds)| phase.next(holds, rule.after, at))
            .collect())
    }

    /// The earliest activation time of a waiting rule that is not after `to` (section 6.3).
    pub(crate) fn next_activation(&self, live: &Live, to: Nanos) -> Option<Nanos> {
        self.rules
            .iter()
            .zip(&live.phases)
            .filter_map(|(rule, phase)| match phase {
                Phase::Waiting { since } => due(*since, rule.after),
                Phase::Resting | Phase::Active => None,
            })
            .filter(|due| *due <= to)
            .min()
    }

    /// Carries out a verb (section 5.3): every expression on the state before the verb, then
    /// every state variable at once. The rules are settled by the caller.
    pub(crate) fn apply(
        &self,
        live: &mut Live,
        twin: &TwinSetup,
        entry: &VerbSetup,
        args: &[(Name, Value)],
    ) -> Result<(), SimError> {
        let values = entry
            .set
            .iter()
            .map(|(var, expr)| Ok((var, self.evaluate(live, twin, expr, args)?)))
            .collect::<Result<Vec<_>, SimError>>()?;
        let Some(state) = live.state.iter_mut().find(|state| state.role == twin.role) else {
            return Err(SimError::UnknownRole(twin.role.clone()));
        };
        for (var, value) in values {
            let Some((_, slot)) = state.values.iter_mut().find(|(name, _)| name == var) else {
                return Err(unknown(&twin.role, var));
            };
            *slot = value;
        }
        Ok(())
    }
}

/// A value in the type of its field (section 5.4, item 3): a quantity converted exactly to the
/// field's unit, or a word of the field's list. A word outside the list is not answered.
fn in_field(role: &Name, field: &ReadingField, value: Value) -> Result<Value, SimError> {
    match (&field.value_type, &field.unit, value) {
        (ValueType::Quantity(_), Some(unit), Value::Quantity(quantity)) => quantity
            .convert(unit)
            .map(Value::Quantity)
            .map_err(SimError::Value),
        (ValueType::Enum(words), _, Value::Word(word)) if words.contains(&word) => {
            Ok(Value::Word(word))
        }
        _ => Err(mismatch(role, &field.name)),
    }
}

#[cfg(test)]
mod tests {
    use hbs_schema::Nanos;

    use super::{MAX_CHANGING_ROUNDS, Phase, Step, Trail};

    /// A list of one rule state, a different one for each `n`.
    fn list(n: usize) -> Vec<Phase> {
        vec![Phase::Waiting {
            since: Nanos(n as u64),
        }]
    }

    /// The bound and what settling keeps: rounds that each give a new list change the states
    /// [`MAX_CHANGING_ROUNDS`] times, the next new list is not taken, and the kept lists are
    /// never more than the bound, also after the refusal. A trail that kept every list, or
    /// counted the bound one off, fails here.
    #[test]
    fn a_trail_takes_as_many_changes_as_the_bound_and_keeps_no_more_lists() {
        let mut trail = Trail::default();
        let mut current = list(0);
        for n in 1..=MAX_CHANGING_ROUNDS {
            assert_eq!(
                trail.step(&mut current, list(n)),
                Step::Changed,
                "change {n}"
            );
            assert_eq!(current, list(n));
            assert_eq!(trail.before.len(), n, "the lists kept after change {n}");
        }
        assert_eq!(
            trail.step(&mut current, list(MAX_CHANGING_ROUNDS + 1)),
            Step::Unsettled
        );
        assert_eq!(trail.before.len(), MAX_CHANGING_ROUNDS);
        assert_eq!(current, list(MAX_CHANGING_ROUNDS));
        assert_eq!(
            trail.step(&mut current, list(MAX_CHANGING_ROUNDS)),
            Step::Settled,
            "the round after the last change may still change nothing"
        );
        assert_eq!(trail.before.len(), MAX_CHANGING_ROUNDS);
    }
}
