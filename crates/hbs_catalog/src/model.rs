//! The typed model of one type file: the type, its verbs and readings, its safe state and its
//! data twin.
//!
//! Every field is public plain data. The invariants listed on each type hold for every value
//! that [`decode_type`](crate::decode_type) returns; a value built by hand may break them,
//! and nothing in this module checks them.

use hbs_schema::{EffectClass, Name, Nanos, Origin, TypeId, Unit, Value, ValueType};
use hbs_script::Condition;

/// One type file, typed.
///
/// Invariants: verb and reading names are unique across both lists; every `limit` of a
/// parameter or a reading field is in `limit_kinds`; every `requires_fresh` entry names a
/// reading; `safe.verb` names a verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceType {
    pub id: TypeId,
    pub per_channel: bool,
    pub safe: SafeState,
    /// The limit kinds a role binds to limits of its DUT profile, in declared order.
    pub limit_kinds: Vec<Name>,
    /// In file order.
    pub verbs: Vec<Verb>,
    /// In file order.
    pub readings: Vec<Reading>,
    pub twin: Twin,
}

/// How safing reaches the safe state and how it is confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeState {
    /// The verb that reaches the safe state.
    pub verb: Name,
    /// A condition whose left operand is a bare name: a single-valued reading of the same
    /// type. Its ranges are offsets into the condition's own text.
    pub confirm: Condition,
}

/// One action of the type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    pub name: Name,
    pub effect: EffectClass,
    /// In file order.
    pub params: Vec<Param>,
    /// Readings the engine reads, and holds against the role's limits, before every call of
    /// this verb.
    pub requires_fresh: Vec<Name>,
}

/// One named argument of a verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: Name,
    pub value_type: ValueType,
    /// The limit kind the argument is held against.
    pub limit: Option<Name>,
    /// Stage 1: always `true`. The type-file subset has no key that declares a default.
    pub required: bool,
}

/// Whether a reading is a level that can be asked at any time or an event that happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingClass {
    Level,
    Event,
}

/// One reading of the type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub name: Name,
    pub class: ReadingClass,
    /// The highest origin a value of this reading may carry. An adapter may only lower it.
    pub origin: Origin,
    /// A single-valued reading has one field with the reading's own name.
    pub fields: Vec<ReadingField>,
    /// How often a level is sampled while a window is open. Present for every level.
    pub poll_period: Option<Nanos>,
}

/// One value of a reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingField {
    pub name: Name,
    pub value_type: ValueType,
    /// The unit the reading reports in. `None` for words.
    pub unit: Option<Unit>,
    /// The limit kind the value is held against when the reading is a precondition.
    pub limit: Option<Name>,
}

/// The data twin of the type: what the simulator runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twin {
    /// State variables with their start values, in file order.
    pub state: Vec<TwinVar>,
    /// Inputs that a DUT model may drive, with their values while nothing drives them.
    pub inputs: Vec<TwinVar>,
    pub verbs: Vec<TwinVerb>,
    pub readings: Vec<TwinReading>,
}

/// A twin state variable or input and its start value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinVar {
    pub name: Name,
    pub initial: Value,
}

/// What a verb does to the twin: each state variable named gets its expression, at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinVerb {
    pub verb: Name,
    pub set: Vec<(Name, TwinExpr)>,
}

/// Where the values of a reading come from in the twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinReading {
    pub reading: Name,
    /// Conditions over state variables and inputs; all must hold for `values` to apply.
    pub when: Vec<Condition>,
    /// Field name and expression, in file order.
    pub values: Vec<(Name, TwinExpr)>,
    /// The value while a `when` condition does not hold. Present exactly when `when` is not
    /// empty; then the reading is single-valued.
    pub otherwise: Option<Value>,
}

/// One expression of the twin.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinExpr {
    /// `"{name}"`: the argument of the verb's parameter `name`.
    Param(Name),
    /// A bare name: a state variable or an input.
    Var(Name),
    /// A quantity or an enumeration word, as written.
    Literal(Value),
}

impl DeviceType {
    /// The verb with this name.
    pub fn verb(&self, name: &Name) -> Option<&Verb> {
        self.verbs.iter().find(|verb| verb.name == *name)
    }

    /// The reading with this name.
    pub fn reading(&self, name: &Name) -> Option<&Reading> {
        self.readings.iter().find(|reading| reading.name == *name)
    }
}
