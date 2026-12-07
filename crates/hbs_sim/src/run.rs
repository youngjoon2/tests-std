//! What calls and the clock change in a world, and how values are found in it: the value of a
//! variable and of an expression (sections 3 and 5.5), a reading (sections 5.4 and 5.5), a verb
//! (sections 5.3 and 5.5), the state of the rules and how a time is settled (sections 6.1, 6.2
//! and 6.4), the blocks a verb schedules and the next change instant (sections 6.3 and 6.4).
//!
//! Every function that changes the live state works on a copy that the caller keeps only when
//! the whole call succeeds, and the events a failed call produced are taken off the queue
//! again, so a failed call leaves the world as it was (section 8).

use std::cmp::Ordering;
use std::collections::VecDeque;

use hbs_catalog::{Reading, ReadingField};
use hbs_schema::{Name, Nanos, Value, ValueType};

use crate::error::SimError;
use crate::event::{TwinEvent, push_event};
use crate::expr::{Expr, is_of_type, mismatch, unknown};
use crate::reply::{TwinReply, TwinValue};
use crate::session::live::Sessions;
use crate::setup::{
    Effect, EmitSetup, FieldTest, ReadingSetup, RuleBody, RuleSetup, Setup, TwinSetup, VarTest,
    VerbSetup,
};

/// The part of a world that calls and the clock change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Live {
    pub(crate) now: Nanos,
    /// What settling changes.
    pub(crate) standing: Standing,
    /// The `later` blocks that wait, in the order they were scheduled (section 3.1).
    pub(crate) blocks: Vec<Block>,
    /// The answers that wait for their instant, in the order the calls scheduled them (section
    /// 6.5). Never more than `MAX_PENDING_ANSWERS` when a call ends.
    pub(crate) answers: Vec<Waiting>,
    /// The sessions (`hbs_sim.md`, "P3-C1").
    pub(crate) sessions: Sessions,
}

/// An answer of an answer rule that waits for its instant (section 6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Waiting {
    /// The place of the rule among the setup's answer rules.
    pub(crate) answer: usize,
    pub(crate) at: Nanos,
}

/// What settling one instant changes and compares between its rounds (section 6.4): the state
/// of every rule, and the variables and tables of every twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Standing {
    /// One entry per rule, in the order of the setup's rule list.
    pub(crate) phases: Vec<Phase>,
    /// One entry per twin, in the order of the setup's twins.
    pub(crate) roles: Vec<RoleState>,
}

/// The current values of the state variables and the tables of one role's twin, in type-file
/// order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RoleState {
    pub(crate) role: Name,
    pub(crate) values: Vec<(Name, Value)>,
    pub(crate) tables: Vec<TableState>,
}

/// The entries of one table: one value per key, in the order the keys were first written.
/// Nothing removes an entry (section 3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TableState {
    pub(crate) name: Name,
    pub(crate) entries: Vec<(Value, Value)>,
}

/// A `later` block that waits for its instant (section 3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Block {
    pub(crate) role: Name,
    pub(crate) verb: Name,
    /// The place of the block among the verb entry's `later` blocks.
    pub(crate) later: usize,
    pub(crate) at: Nanos,
    /// The arguments of the call that scheduled it: its `{p}` are these.
    pub(crate) args: Vec<(Name, Value)>,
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
pub(crate) fn due(since: Nanos, after: Nanos) -> Option<Nanos> {
    since.0.checked_add(after.0).map(Nanos)
}

/// The most rounds at one instant that may change what settling compares (section 6.2, item 4,
/// and section 6.4): the states of the rules, the variables and the tables. The round after
/// them must change nothing; if it changes something, the instant is not settled and the
/// answer is `Unsettled { at }`, as for a state that comes again. It also bounds what settling
/// keeps to find a state that comes again: one per changing round.
///
/// Why a bound: within one instant the rounds go through states of the rules and of the
/// values, and a rule has at most four states there (resting, waiting since before the
/// instant, waiting since it, active). A state that comes again ends the rounds, but only after
/// up to 4^n states for n rules, and more when twin rules and model effects change values:
/// rules that act as the bits of a counter take 2^bits rounds and keep as many states.
///
/// Why 1024: the models of stage 1 change the states in at most two rounds at one instant (the
/// board models have one rule, which changes at most once; row 24 of table 13.5 changes twice
/// before its states come again), and the worlds of the property tests have at most three
/// rules. The example world of contract 24 changes in at most three rounds (the trip of table
/// 13.11, and a reset of the debugger twin). A model of at most five rules that changes no
/// value never reaches the bound: it has at most 4^5 = 1024 different states of its rules, so
/// at most 1023 changing rounds before a state comes again. A chain of rules in which each
/// change makes the next rule hold changes once per rule, so chains of hundreds of rules still
/// settle. At the bound, settling evaluates at most 1025 rounds and keeps at most 1024 states.
const MAX_CHANGING_ROUNDS: usize = 1024;

/// What settling keeps at one instant: the states before the current one, one per round that
/// changed it, so never more than [`MAX_CHANGING_ROUNDS`].
struct Trail<T> {
    before: Vec<T>,
}

impl<T> Default for Trail<T> {
    fn default() -> Self {
        Trail { before: Vec::new() }
    }
}

/// What the state that a round gives means for the settling.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// It is the current state: the round changed nothing and the instant is settled.
    Settled,
    /// It is a new state, and now the current one.
    Changed,
    /// It came before at this instant, or it would be a change after the bound.
    Unsettled,
}

impl<T: PartialEq> Trail<T> {
    /// Takes the state `next` that a round gave after the state `current` (section 6.2, items 2
    /// and 3). A new state becomes `current`, and the state it replaces is kept; otherwise
    /// nothing changes.
    fn step(&mut self, current: &mut T, next: T) -> Step {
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

/// A change a round makes to the twins, in the order of the rule list (section 6.4).
enum Change<'a> {
    Set {
        twin: &'a TwinSetup,
        values: Vec<(Name, Value)>,
    },
    /// A model rule's `put`, whose key and value the model gave.
    Put {
        twin: &'a TwinSetup,
        table: &'a Name,
        key: &'a Value,
        value: &'a Value,
    },
}

impl Setup {
    pub(crate) fn twin(&self, role: &Name) -> Option<&TwinSetup> {
        self.twins.iter().find(|twin| twin.role == *role)
    }

    pub(crate) fn twin_or_unknown(&self, role: &Name) -> Result<&TwinSetup, SimError> {
        self.twin(role)
            .ok_or_else(|| SimError::UnknownRole(role.clone()))
    }

    /// The current value of the variable `var` of a twin: a state variable as it stands, an
    /// input as its base value plus the draws of the active model rules that name it, in rule
    /// order and, within a rule, effect order, in the unit of the base value.
    fn value(&self, standing: &Standing, twin: &TwinSetup, var: &Name) -> Result<Value, SimError> {
        let state = role_state(&standing.roles, &twin.role)?;
        if let Some((_, value)) = state.values.iter().find(|(name, _)| name == var) {
            return Ok(value.clone());
        }
        let Some(input) = twin.data.inputs.iter().find(|input| input.name == *var) else {
            return Err(unknown(&twin.role, var));
        };
        let mut value = input.initial.clone();
        for (rule, phase) in self.rules.iter().zip(&standing.phases) {
            let RuleBody::Model(model) = &rule.body else {
                continue;
            };
            if *phase != Phase::Active {
                continue;
            }
            for draw in &model.draws {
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

    /// The value of an expression at the place `place` of a twin, with the arguments `args` of
    /// the call (section 5.5): a parameter's argument, a variable's current value, a literal, a
    /// table's entry at the key's value, the bitwise and of two integers. A key the table does
    /// not hold gives no value, and so does a mask with no value on one side. Both sides of a
    /// mask are evaluated.
    pub(crate) fn evaluate(
        &self,
        standing: &Standing,
        twin: &TwinSetup,
        expr: &Expr,
        args: &[(Name, Value)],
        place: &Name,
    ) -> Result<Option<Value>, SimError> {
        match expr {
            Expr::Param(param) => args
                .iter()
                .find(|(name, _)| name == param)
                .map(|(_, value)| Some(value.clone()))
                .ok_or_else(|| unknown(&twin.role, param)),
            Expr::Var(var) => self.value(standing, twin, var).map(Some),
            Expr::Literal(value) => Ok(Some(value.clone())),
            Expr::Lookup { table, key } => {
                let Some(key) = self.evaluate(standing, twin, key, args, place)? else {
                    return Ok(None);
                };
                let state = role_state(&standing.roles, &twin.role)?;
                let Some(table) = state.tables.iter().find(|known| known.name == *table) else {
                    return Err(unknown(&twin.role, table));
                };
                for (known, value) in &table.entries {
                    if same_key(known, &key)? {
                        return Ok(Some(value.clone()));
                    }
                }
                Ok(None)
            }
            Expr::Masked { value, mask } => {
                let value = self.evaluate(standing, twin, value, args, place)?;
                let mask = self.evaluate(standing, twin, mask, args, place)?;
                match (value, mask) {
                    (Some(Value::Int(value)), Some(Value::Int(mask))) => {
                        Ok(Some(Value::Int(value & mask)))
                    }
                    (None, _) | (_, None) => Ok(None),
                    _ => Err(mismatch(&twin.role, place)),
                }
            }
        }
    }

    /// The value of an expression of a place that reads no table (`set`, `put`, `after`): it
    /// always has one.
    pub(crate) fn required(
        &self,
        standing: &Standing,
        twin: &TwinSetup,
        expr: &Expr,
        args: &[(Name, Value)],
        place: &Name,
    ) -> Result<Value, SimError> {
        self.evaluate(standing, twin, expr, args, place)?
            .ok_or_else(|| mismatch(&twin.role, place))
    }

    /// Whether every condition over a twin's variables holds (section 7.2). Every condition is
    /// evaluated, so an error of one is never hidden by another that does not hold.
    fn when_holds(
        &self,
        standing: &Standing,
        twin: &TwinSetup,
        when: &[VarTest],
    ) -> Result<bool, SimError> {
        let vars = |name: &Name| self.value(standing, twin, name);
        let mut holds = true;
        for condition in when {
            let left = self.value(standing, twin, &condition.var)?;
            holds &= condition
                .test
                .holds(&left, &vars, &twin.role, &condition.var)?;
        }
        Ok(holds)
    }

    /// The answer of a reading entry with the arguments `args` (sections 5.4, 5.5 and 5.6): the
    /// fields of `values` while every condition of `when` holds; otherwise the first field with
    /// the value of the first further case whose conditions all hold (no field when that case
    /// gives no value), and with the value `otherwise` when no case holds; each that has a
    /// value, in the type of its field, in the order the type declares the fields, with the
    /// origin the type declares. The conditions of every case are evaluated, so an error of one
    /// is not hidden by the order of the cases.
    pub(crate) fn read(
        &self,
        standing: &Standing,
        twin: &TwinSetup,
        entry: &ReadingSetup,
        args: &[(Name, Value)],
    ) -> Result<Vec<TwinValue>, SimError> {
        let holds = self.when_holds(standing, twin, &entry.when)?;
        let mut case = None;
        for further in &entry.cases {
            if self.when_holds(standing, twin, &further.when)? && case.is_none() {
                case = Some(further);
            }
        }
        let given: Vec<(&Name, Value)> = if holds {
            let mut given = Vec::with_capacity(entry.values.len());
            for (field, expr) in &entry.values {
                if let Some(value) = self.evaluate(standing, twin, expr, args, field)? {
                    given.push((field, value));
                }
            }
            given
        } else {
            match (entry.values.first(), case, &entry.otherwise) {
                (Some((field, _)), Some(case), _) => match &case.value {
                    Some(expr) => self
                        .evaluate(standing, twin, expr, args, field)?
                        .map(|value| (field, value))
                        .into_iter()
                        .collect(),
                    None => Vec::new(),
                },
                (Some((field, _)), None, Some(otherwise)) => vec![(field, otherwise.clone())],
                _ => return Err(mismatch(&twin.role, &entry.declared.name)),
            }
        };
        placed(&twin.role, &entry.declared, given)
    }

    /// The value of the field a model condition reads: the reading of that role read with the
    /// condition's arguments as a call reads it (sections 7.2 and 7.3). `None` when the answer
    /// has no value for the field.
    fn field(&self, standing: &Standing, test: &FieldTest) -> Result<Option<Value>, SimError> {
        let twin = self.twin_or_unknown(&test.role)?;
        let Some(entry) = twin
            .readings
            .iter()
            .find(|entry| entry.declared.name == test.reading)
        else {
            return Err(unknown(&test.role, &test.reading));
        };
        Ok(self
            .read(standing, twin, entry, &test.args)?
            .into_iter()
            .find(|value| value.name == test.field)
            .map(|value| value.value))
    }

    /// Whether every condition of a rule holds (sections 7.2 and 7.3). A model condition whose
    /// field has no value, or holds a word its field declares "not known", does not hold, what
    /// ever its test; a twin rule's conditions read the twin's variables. All of them are
    /// evaluated, so the answer and its errors do not depend on the order of the conditions.
    fn holds(&self, standing: &Standing, rule: &RuleSetup) -> Result<bool, SimError> {
        match &rule.body {
            RuleBody::Model(model) => self.model_holds(standing, &model.when),
            RuleBody::Twin(rule) => {
                let twin = self.twin_or_unknown(&rule.role)?;
                self.when_holds(standing, twin, &rule.when)
            }
        }
    }

    /// Whether every condition of a model rule or an answer rule holds (sections 7.2 and 7.3):
    /// a condition whose field has no value, or holds a word its field declares "not known",
    /// does not hold. All of them are evaluated.
    pub(crate) fn model_holds(
        &self,
        standing: &Standing,
        when: &[FieldTest],
    ) -> Result<bool, SimError> {
        let mut holds = true;
        for test in when {
            // A model condition takes no `$name` (it was checked without variables).
            let no_vars =
                |name: &Name| -> Result<Value, SimError> { Err(unknown(&test.role, name)) };
            holds &= match self.field(standing, test)? {
                None => false,
                Some(Value::Word(word)) if test.not_known.contains(&word) => false,
                Some(left) => test.test.holds(&left, &no_vars, &test.role, &test.field)?,
            };
        }
        Ok(holds)
    }

    /// Settles the rules at `at` (sections 6.2 and 6.4): rounds that evaluate every rule on the
    /// values before the round, move every rule at once, and apply the effects of the rules that
    /// became active, until a round changes nothing. A round that gives a state seen before at
    /// this time would repeat forever, and a round that would change the state after
    /// [`MAX_CHANGING_ROUNDS`] rounds that did is not taken: either way the time cannot be
    /// settled. The events of a round go on the queue when the round is taken.
    pub(crate) fn settle(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        at: Nanos,
    ) -> Result<(), SimError> {
        let mut trail = Trail::default();
        loop {
            let (next, produced) = self.round(&live.standing, at)?;
            match trail.step(&mut live.standing, next) {
                Step::Settled => return Ok(()),
                Step::Changed => {
                    for event in produced {
                        push_event(events, event);
                    }
                }
                Step::Unsettled => return Err(SimError::Unsettled { at }),
            }
        }
    }

    /// One round at `at` (section 6.4): (1) the conditions of every rule on the values before
    /// the round, (2) the next state of every rule at once, (3) the effects of the rules that
    /// become active, computed on the values before the round, (4) the `set` and `put` of those
    /// rules in the order of the rule list, and their events in the same order. So no rule sees
    /// the change of another in the same round.
    fn round(
        &self,
        standing: &Standing,
        at: Nanos,
    ) -> Result<(Standing, Vec<TwinEvent>), SimError> {
        let holds = self
            .rules
            .iter()
            .map(|rule| self.holds(standing, rule))
            .collect::<Result<Vec<bool>, SimError>>()?;
        let phases: Vec<Phase> = self
            .rules
            .iter()
            .zip(&standing.phases)
            .zip(holds)
            .map(|((rule, phase), holds)| phase.next(holds, rule.after, at))
            .collect();
        let mut changes = Vec::new();
        let mut produced = Vec::new();
        for ((rule, before), after) in self.rules.iter().zip(&standing.phases).zip(&phases) {
            if *before != Phase::Active && *after == Phase::Active {
                self.activate(standing, rule, at, &mut changes, &mut produced)?;
            }
        }
        let mut roles = standing.roles.clone();
        for change in changes {
            match change {
                Change::Set { twin, values } => assign(&mut roles, twin, values)?,
                Change::Put {
                    twin,
                    table,
                    key,
                    value,
                } => write(&mut roles, twin, table, key.clone(), value.clone())?,
            }
        }
        Ok((Standing { phases, roles }, produced))
    }

    /// What a rule does at the instant it becomes active (section 6.4): a model rule's `put`
    /// and `emit` in model order, a twin rule's `set` and `emit`; the values are computed on
    /// the values before the round.
    fn activate<'a>(
        &'a self,
        standing: &Standing,
        rule: &'a RuleSetup,
        at: Nanos,
        changes: &mut Vec<Change<'a>>,
        produced: &mut Vec<TwinEvent>,
    ) -> Result<(), SimError> {
        match &rule.body {
            RuleBody::Model(model) => {
                for effect in &model.effects {
                    match effect {
                        Effect::Put {
                            role,
                            table,
                            key,
                            value,
                        } => changes.push(Change::Put {
                            twin: self.twin_or_unknown(role)?,
                            table,
                            key,
                            value,
                        }),
                        Effect::Emit {
                            role,
                            declared,
                            fields,
                        } => {
                            let given = fields
                                .iter()
                                .map(|(field, value)| (field, value.clone()))
                                .collect();
                            produced.push(TwinEvent {
                                role: role.clone(),
                                reading: declared.name.clone(),
                                at,
                                fields: placed(role, declared, given)?,
                            });
                        }
                    }
                }
            }
            RuleBody::Twin(rule) => {
                let twin = self.twin_or_unknown(&rule.role)?;
                let values = rule
                    .set
                    .iter()
                    .map(|(var, expr)| {
                        Ok((var.clone(), self.required(standing, twin, expr, &[], var)?))
                    })
                    .collect::<Result<Vec<_>, SimError>>()?;
                changes.push(Change::Set { twin, values });
                for emit in &rule.emit {
                    produced.push(self.event(standing, twin, emit, &[], at)?);
                }
            }
        }
        Ok(())
    }

    /// The event an `emit` of a twin produces at `at` (section 5.5, item 3): the fields that
    /// have a value, in the type of each field.
    pub(crate) fn event(
        &self,
        standing: &Standing,
        twin: &TwinSetup,
        emit: &EmitSetup,
        args: &[(Name, Value)],
        at: Nanos,
    ) -> Result<TwinEvent, SimError> {
        let mut given = Vec::with_capacity(emit.fields.len());
        for (field, expr) in &emit.fields {
            if let Some(value) = self.evaluate(standing, twin, expr, args, field)? {
                given.push((field, value));
            }
        }
        Ok(TwinEvent {
            role: twin.role.clone(),
            reading: emit.declared.name.clone(),
            at,
            fields: placed(&twin.role, &emit.declared, given)?,
        })
    }

    /// The earliest change instant after `after` and not after `up_to` (sections 6.3, 6.4 and
    /// 6.5, and "P3-C1"): a waiting rule's activation, a waiting block, a waiting answer, or the
    /// tick or the end of a session. An activation beyond `u64` is never reached.
    pub(crate) fn next_change(&self, live: &Live, after: Nanos, up_to: Nanos) -> Option<Nanos> {
        let activations =
            self.rules
                .iter()
                .zip(&live.standing.phases)
                .filter_map(|(rule, phase)| match phase {
                    Phase::Waiting { since } => due(*since, rule.after),
                    Phase::Resting | Phase::Active => None,
                });
        let blocks = live.blocks.iter().map(|block| block.at);
        let answers = live.answers.iter().map(|answer| answer.at);
        activations
            .chain(blocks)
            .chain(answers)
            .chain(live.sessions.changes())
            .filter(|at| after < *at && *at <= up_to)
            .min()
    }

    /// Applies the blocks that wait for `at`, in the order they were scheduled (section 6.4):
    /// each computes its `set` and `emit` on the values before it, with the arguments of the
    /// call that scheduled it. The rules are settled by the caller.
    pub(crate) fn run_blocks(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        at: Nanos,
    ) -> Result<(), SimError> {
        let (due, waiting): (Vec<Block>, Vec<Block>) = std::mem::take(&mut live.blocks)
            .into_iter()
            .partition(|block| block.at == at);
        live.blocks = waiting;
        for block in due {
            let twin = self.twin_or_unknown(&block.role)?;
            let Some(later) = twin
                .verbs
                .iter()
                .find(|entry| entry.verb == block.verb)
                .and_then(|entry| entry.later.get(block.later))
            else {
                return Err(unknown(&twin.role, &block.verb));
            };
            let standing = &live.standing;
            let values = later
                .set
                .iter()
                .map(|(var, expr)| {
                    Ok((
                        var.clone(),
                        self.required(standing, twin, expr, &block.args, var)?,
                    ))
                })
                .collect::<Result<Vec<_>, SimError>>()?;
            let produced = later
                .emit
                .iter()
                .map(|emit| self.event(standing, twin, emit, &block.args, at))
                .collect::<Result<Vec<_>, SimError>>()?;
            assign(&mut live.standing.roles, twin, values)?;
            for event in produced {
                push_event(events, event);
            }
        }
        Ok(())
    }

    /// Carries out a verb whose arguments fit (section 5.5, item 3): every expression of its
    /// `set`, `put`, `emit` and `later` on the state before the verb, then the `set`, the `put`
    /// in list order, the events at the current time, the blocks of this call in place of the
    /// ones this verb of this role scheduled before, and the rules settled at the current time;
    /// then the answers of the model to this call (section 6.5), and the sessions this verb
    /// stops ("P3-C1").
    /// A delay that is not above 0 or not a whole number of nanoseconds refuses the call and
    /// changes nothing; a block beyond `u64` is not scheduled, it is never reached.
    pub(crate) fn carry_out(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        twin: &TwinSetup,
        entry: &VerbSetup,
        args: &[(Name, Value)],
    ) -> Result<TwinReply, SimError> {
        let standing = &live.standing;
        let values = entry
            .set
            .iter()
            .map(|(var, expr)| Ok((var.clone(), self.required(standing, twin, expr, args, var)?)))
            .collect::<Result<Vec<_>, SimError>>()?;
        let mut puts = Vec::with_capacity(entry.put.len());
        for put in &entry.put {
            let key = self.required(standing, twin, &put.key, args, &put.table)?;
            let value = self.required(standing, twin, &put.value, args, &put.table)?;
            puts.push((&put.table, key, value));
        }
        let produced = entry
            .emit
            .iter()
            .map(|emit| self.event(standing, twin, emit, args, live.now))
            .collect::<Result<Vec<_>, SimError>>()?;
        let mut blocks = Vec::with_capacity(entry.later.len());
        for (index, later) in entry.later.iter().enumerate() {
            let after = self.required(standing, twin, &later.after, args, &entry.verb)?;
            let Some(after) = delay(&after) else {
                return Ok(TwinReply::Rejected {
                    detail: hbs_schema::human_text!(
                        "the delay of `{0}` must be above zero and a whole number of ns",
                        "`{0}`의 지연은 0보다 크고 ns의 정수배여야 한다",
                        entry.verb.as_str()
                    ),
                });
            };
            if let Some(at) = due(live.now, after) {
                blocks.push(Block {
                    role: twin.role.clone(),
                    verb: entry.verb.clone(),
                    later: index,
                    at,
                    args: args.to_vec(),
                });
            }
        }
        assign(&mut live.standing.roles, twin, values)?;
        for (table, key, value) in puts {
            write(&mut live.standing.roles, twin, table, key, value)?;
        }
        for event in produced {
            push_event(events, event);
        }
        live.blocks
            .retain(|block| block.role != twin.role || block.verb != entry.verb);
        live.blocks.extend(blocks);
        let now = live.now;
        self.settle(live, events, now)?;
        self.answer_call(live, events, twin, entry, args)?;
        self.stop_by(live, twin, &entry.verb);
        Ok(TwinReply::Done { values: Vec::new() })
    }
}

/// A delay of a `later` block, and the time of a session or of a window ("P3-C1"): a duration
/// above 0 that is a whole number of nanoseconds.
pub(crate) fn delay(value: &Value) -> Option<Nanos> {
    match value {
        Value::Quantity(quantity) => quantity.to_nanos().ok().filter(|nanos| nanos.0 > 0),
        _ => None,
    }
}

fn role_state<'a>(roles: &'a [RoleState], role: &Name) -> Result<&'a RoleState, SimError> {
    roles
        .iter()
        .find(|state| state.role == *role)
        .ok_or_else(|| SimError::UnknownRole(role.clone()))
}

fn role_state_mut<'a>(
    roles: &'a mut [RoleState],
    role: &Name,
) -> Result<&'a mut RoleState, SimError> {
    roles
        .iter_mut()
        .find(|state| state.role == *role)
        .ok_or_else(|| SimError::UnknownRole(role.clone()))
}

/// Puts values into state variables of a twin, all at once.
pub(crate) fn assign(
    roles: &mut [RoleState],
    twin: &TwinSetup,
    values: Vec<(Name, Value)>,
) -> Result<(), SimError> {
    let state = role_state_mut(roles, &twin.role)?;
    for (var, value) in values {
        let Some((_, slot)) = state.values.iter_mut().find(|(name, _)| *name == var) else {
            return Err(unknown(&twin.role, &var));
        };
        *slot = value;
    }
    Ok(())
}

/// Writes an entry into a table of a twin: the key and the value must be of the table's types
/// (a word of its list among them), and a key the table holds gets the new value in its place.
pub(crate) fn write(
    roles: &mut [RoleState],
    twin: &TwinSetup,
    table: &Name,
    key: Value,
    value: Value,
) -> Result<(), SimError> {
    let Some(declared) = twin.data.tables.iter().find(|known| known.name == *table) else {
        return Err(unknown(&twin.role, table));
    };
    if !is_of_type(&key, &declared.key) || !is_of_type(&value, &declared.value) {
        return Err(mismatch(&twin.role, table));
    }
    let state = role_state_mut(roles, &twin.role)?;
    let Some(entries) = state.tables.iter_mut().find(|known| known.name == *table) else {
        return Err(unknown(&twin.role, table));
    };
    for entry in &mut entries.entries {
        if same_key(&entry.0, &key)? {
            entry.1 = value;
            return Ok(());
        }
    }
    entries.entries.push((key, value));
    Ok(())
}

/// Whether two keys of one table are one key: quantities by number (`9 V` is `9000 mV`, as a
/// condition compares them), every other value by sameness (section 16, item 36 of the
/// description document).
pub(crate) fn same_key(known: &Value, key: &Value) -> Result<bool, SimError> {
    match (known, key) {
        (Value::Quantity(known), Value::Quantity(key)) => {
            Ok(known.compare(key).map_err(SimError::Value)? == Ordering::Equal)
        }
        _ => Ok(known == key),
    }
}

/// The fields given for a reading or an event, each in the type of its field (section 5.4,
/// item 3), in the order the type declares them, with the origin the type declares.
pub(crate) fn placed(
    role: &Name,
    declared: &Reading,
    given: Vec<(&Name, Value)>,
) -> Result<Vec<TwinValue>, SimError> {
    let mut placed = Vec::with_capacity(given.len());
    for (field, value) in given {
        let Some((at, known)) = declared
            .fields
            .iter()
            .enumerate()
            .find(|(_, known)| known.name == *field)
        else {
            return Err(unknown(role, field));
        };
        placed.push((at, known, value));
    }
    placed.sort_by_key(|(at, _, _)| *at);
    placed
        .into_iter()
        .map(|(_, known, value)| {
            Ok(TwinValue {
                name: known.name.clone(),
                value: in_field(role, known, value)?,
                origin: declared.origin,
            })
        })
        .collect()
}

/// A value in the type of its field (sections 5.4, item 3, and 5.5, item 4): a quantity
/// converted exactly to the field's unit (kept as it is in a field that declares no unit), a
/// word of the field's list, or a value of the field's type. A word outside the list is not
/// answered.
pub(crate) fn in_field(role: &Name, field: &ReadingField, value: Value) -> Result<Value, SimError> {
    match (&field.value_type, &field.unit, value) {
        (ValueType::Quantity(_), Some(unit), Value::Quantity(quantity)) => quantity
            .convert(unit)
            .map(Value::Quantity)
            .map_err(SimError::Value),
        (ValueType::Quantity(dimension), None, Value::Quantity(quantity))
            if quantity.unit.dimension == *dimension =>
        {
            Ok(Value::Quantity(quantity))
        }
        (ValueType::Enum(words), _, Value::Word(word)) if words.contains(&word) => {
            Ok(Value::Word(word))
        }
        (value_type, _, value)
            if !matches!(value_type, ValueType::Quantity(_) | ValueType::Enum(_))
                && is_of_type(&value, value_type) =>
        {
            Ok(value)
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

    /// The bound and what settling keeps: rounds that each give a new state change it
    /// [`MAX_CHANGING_ROUNDS`] times, the next new state is not taken, and the kept states are
    /// never more than the bound, also after the refusal. A trail that kept every state, or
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
