//! The typed model of one type file: the type, its verbs, readings and streams, its groups and
//! units, its safe state and its data twin (contracts 17 and 24).
//!
//! Every field is public plain data. The invariants listed on each type hold for every value
//! that [`decode_type`](crate::decode_type) returns; a value built by hand may break them,
//! and nothing in this module checks them.

use hbs_schema::{
    EffectClass, Name, Nanos, Origin, Rating, TypeId, Unit, UnitDecl, Value, ValueType,
};
use hbs_script::Condition;

/// One type file, typed.
///
/// Invariants: verb, reading and stream names are unique across the three lists (base and
/// group members share one name space); every `limit` of a parameter or a reading field is in
/// `limit_kinds`; every `requires_fresh` and `confirmed_by` entry names a level reading; every
/// safe verb names a verb; every `group` of a member is in `groups`; every group of
/// `protections` is in `groups`, once, and the `armed` of a watchdog names a level reading of
/// the type, a field of it and a word of that field's enumeration that is no `not_known` word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceType {
    pub id: TypeId,
    /// `title`: not provided when `None`.
    pub title: Option<String>,
    /// `help`: not provided when `None`.
    pub help: Option<String>,
    pub per_channel: bool,
    pub safe: SafeDecl,
    /// The limit kinds a role binds to limits of its DUT profile, in declared order.
    pub limit_kinds: Vec<Name>,
    /// The capability groups the type declares (`[group.<g>]`), in file order.
    pub groups: Vec<Name>,
    /// The groups that declare what they protect (`[group.<g>]`'s `protects`, judgment D-26),
    /// in file order. A group without the declaration is an ordinary group, whatever its name:
    /// nothing reads a protection from a group's name.
    pub protections: Vec<GroupProtection>,
    /// Base verbs and group verbs, in file order (base first).
    pub verbs: Vec<Verb>,
    /// Base readings and group readings, in file order (base first).
    pub readings: Vec<Reading>,
    /// Base streams and group streams, in file order (base first).
    pub streams: Vec<Stream>,
    /// The units the type file declares (`[unit.<symbol>]`), in file order.
    pub units: Vec<UnitDecl>,
    /// `None` only with an explicit `twin = "none"`.
    pub twin: Option<Twin>,
    /// The stage-3 declarations (contract change P3-C1, ADR 0061 and ADR 0062): sessions,
    /// aggregate readings, artifacts, sensitive readings, a stream's highest rate, and the
    /// twin's sessions and aggregate primitives. A type file without them has
    /// [`ResourceDecls::none`](crate::session::ResourceDecls::none).
    pub resources: crate::session::ResourceDecls,
}

/// One capability group that declares what it protects (`protects`, `hbs_catalog.md` 16.5,
/// judgment D-26).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupProtection {
    /// A group of the type.
    pub group: Name,
    pub protects: Protects,
}

/// What a group protects. Arming writes the `setpoint` verbs of such a group that the opened
/// endpoint offers, and reads them back (`hbs_engine.md` 17.5); it writes no verb of another
/// group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Protects {
    /// `protects = "hardware"`: the instrument's own protection (OVP, OCP). Each parameter of
    /// its `setpoint` verbs is bound to a limit kind of the role.
    Hardware,
    /// `protects = "watchdog"`: the instrument's watchdog. Each parameter of its `setpoint`
    /// verbs is a duration.
    Watchdog {
        /// What reads "armed" (`armed`). `None`: the group declares nothing, so whether the
        /// watchdog is armed is not known, and arming refuses it.
        armed: Option<WatchdogArmed>,
    },
}

/// `armed = { reading, field, word }` of a watchdog group: the watchdog is armed exactly when
/// the field `field` of the level reading `reading` holds the word `word`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchdogArmed {
    pub reading: Name,
    pub field: Name,
    pub word: Name,
}

/// What safing a role of the type reaches, as the type declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "contract 24 fixes the variant as plain data that fixtures write as a literal and consumers match; a type holds one, so its size is not a cost"
)]
pub enum SafeDecl {
    /// `safe = { verb, confirm }`: one safe state for every role.
    Fixed(SafeState),
    /// `[safe.position.<word>]`: the role names its position with `safe = "<word>"` in the
    /// DUT profile. `default` is the position of a role that names none; without it the role
    /// must name one.
    ByRole {
        /// In file order.
        positions: Vec<SafePosition>,
        default: Option<Name>,
    },
    /// `safe = "none"`: the type declares that it has no safe state.
    None,
}

/// How safing reaches a safe state and how it is confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeState {
    /// The verb that reaches the safe state.
    pub verb: Name,
    /// A condition whose left operand is a bare name: a single-valued reading of the same
    /// type. Its ranges are offsets into the condition's own text.
    pub confirm: Condition,
}

/// One safe position of a type whose safe state the role chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePosition {
    pub word: Name,
    /// `None`: nothing is sent for this position (a debugger left as it is).
    pub reach: Option<SafeState>,
}

/// The answer of [`DeviceType::safe_for`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeLookup<'a> {
    /// Safing sends this verb and confirms with this condition.
    Reach(&'a SafeState),
    /// The position the role has sends nothing.
    Nothing,
    /// The type declares `safe = "none"` and the role names no word.
    NoneDeclared,
    /// The role names a word that is no position of the type (or the type has no positions).
    WordUnknown,
    /// The type's positions have no default and the role names none.
    WordMissing,
}

/// One action of the type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    pub name: Name,
    /// The capability group the verb belongs to; `None` for a base verb.
    pub group: Option<Name>,
    pub effect: EffectDecl,
    /// In file order.
    pub params: Vec<Param>,
    /// `[verb.<v>.output.<o>]`: the values the verb's answer carries, in file order.
    pub outputs: Vec<ReadingField>,
    /// Readings the engine reads, and holds against the role's limits, before every call of
    /// this verb.
    pub requires_fresh: Vec<Name>,
    /// The level reading that confirms what the verb did. `None`: the verb is not confirmed
    /// by any reading.
    pub confirmed_by: Option<Name>,
    /// The state pair the verb belongs to: a verb of the pair that is not the role's safe
    /// verb takes the holding on (role, channel), the role's safe verb ends it.
    pub pair: Option<Name>,
    /// `released_by`: the verb that releases what this verb turns on, for an `energize` verb
    /// in no state pair (stage 3, ADR 0032 G). `None`: not declared. The rule it must meet is
    /// [`release_faults`](crate::release_faults)'s, held where a pack place's type is taken.
    pub released_by: Option<Name>,
    /// The fixed write width each `address` parameter of the verb declares (`span`), in
    /// parameter order (stage 3, OD-33 (a)). An address parameter that declares none has no
    /// entry: no width is filled in.
    pub spans: Vec<WriteSpan>,
    /// `None`: not provided.
    pub timing: Option<Timing>,
    /// The typical latency. `None`: not provided.
    pub typical: Option<Nanos>,
    pub title: Option<String>,
    pub help: Option<String>,
}

/// The write width one `address` parameter of a verb declares: a call writes the bytes from
/// the argument's address to that address plus `bytes` less one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteSpan {
    /// The `address` parameter.
    pub param: Name,
    /// One or more.
    pub bytes: u64,
}

/// The effect class of a verb, fixed or chosen by the role's safe position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectDecl {
    Always(EffectClass),
    /// `effect = { toward_safe, otherwise }`: `toward_safe` when the verb is the verb of the
    /// role's safe position, `otherwise` for every other role.
    BySafeSide {
        toward_safe: EffectClass,
        otherwise: EffectClass,
    },
}

/// One named argument of a verb, a reading or a stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: Name,
    pub value_type: ValueType,
    /// The limit kind the argument is held against.
    pub limit: Option<Name>,
    /// `false` exactly when the parameter has a default or is an event filter.
    pub required: bool,
    pub default: Option<Value>,
    /// The argument may be written without its name. At most one per member.
    pub primary: bool,
    /// Both ends belong to the range.
    pub range: Option<(Value, Value)>,
    /// The field of the event reading this argument narrows by equality.
    pub filter: Option<Name>,
    pub help: Option<String>,
}

/// How the time of a verb passes (design 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timing {
    Immediate,
    /// The call blocks for as long as the parameter `by` says.
    Blocks {
        by: Name,
    },
    /// The device counts the time, by the parameter `by` when one is named.
    DeviceTimed {
        by: Option<Name>,
    },
    Uninterruptible,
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
    /// The capability group the reading belongs to; `None` for a base reading.
    pub group: Option<Name>,
    pub class: ReadingClass,
    /// The highest origin a value of this reading may carry. An adapter may only lower it.
    pub origin: Origin,
    /// A single-valued reading has one field with the reading's own name. A derived reading
    /// has none.
    pub fields: Vec<ReadingField>,
    /// The field a condition reads when it names none. `None` for a reading with one field.
    pub default_field: Option<Name>,
    /// Query arguments of a level, filter arguments of an event, in file order.
    pub params: Vec<Param>,
    /// How often a level is sampled while a window is open. Present for every level.
    pub poll_period: Option<Nanos>,
    /// Computed by the engine from an event reading.
    pub derived: Option<Derived>,
    pub title: Option<String>,
    pub help: Option<String>,
}

/// A reading the engine computes from another reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    /// The event reading it is computed from.
    pub from: Name,
    /// The extractor, a word of the engine's closed list.
    pub extract: Name,
}

/// One value of a reading or of a verb's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingField {
    pub name: Name,
    pub value_type: ValueType,
    /// The unit the reading reports in. `None` for values that are not quantities.
    pub unit: Option<Unit>,
    /// The limit kind the value is held against when the reading is a precondition.
    pub limit: Option<Name>,
    /// The words of the field's enumeration that mean "not known": a condition over such a
    /// value is neither true nor false.
    pub not_known: Vec<Name>,
}

/// A started form: `start <role>.<stream> as <handle>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub name: Name,
    /// The capability group the stream belongs to; `None` for a base stream.
    pub group: Option<Name>,
    /// The event reading whose items the stream carries.
    pub records: Option<Name>,
    pub params: Vec<Param>,
    pub title: Option<String>,
    pub help: Option<String>,
}

/// The data twin of the type: what the simulator runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twin {
    /// State variables with their start values, in file order.
    pub state: Vec<TwinVar>,
    /// Inputs that a DUT model may drive, with their values while nothing drives them.
    pub inputs: Vec<TwinVar>,
    /// Tables keyed by one type, in file order. Each starts empty.
    pub tables: Vec<TwinTable>,
    /// The groups a simulated open of the type reports, as declared.
    pub groups: Vec<Name>,
    /// The streams the twin serves, as declared.
    pub streams: Vec<Name>,
    /// The twin's own ratings: no instrument's.
    pub rating: Vec<Rating>,
    pub verbs: Vec<TwinVerb>,
    pub readings: Vec<TwinReading>,
    /// Reactions inside the twin, in file order.
    pub rules: Vec<TwinRule>,
}

/// A twin state variable or input and its start value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinVar {
    pub name: Name,
    pub initial: Value,
}

/// A table of the twin: keys of one type to values of one type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinTable {
    pub name: Name,
    pub key: ValueType,
    pub value: ValueType,
}

/// What a verb does to the twin: each state variable named gets its expression, the table
/// entries are written, the events are queued and the later blocks are scheduled, all
/// computed on the state before the verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinVerb {
    pub verb: Name,
    pub set: Vec<(Name, TwinExpr)>,
    pub put: Vec<TwinPut>,
    pub emit: Vec<TwinEmit>,
    pub later: Vec<TwinLater>,
}

/// One entry written into a table of the twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinPut {
    pub table: Name,
    pub key: TwinExpr,
    pub value: TwinExpr,
}

/// One event the twin produces: an event reading of the type and its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinEmit {
    pub reading: Name,
    /// Field name and expression, in file order. A field not listed is not carried.
    pub fields: Vec<(Name, TwinExpr)>,
}

/// What a verb does after a delay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinLater {
    /// A duration parameter of the verb or a duration literal.
    pub after: TwinExpr,
    pub set: Vec<(Name, TwinExpr)>,
    pub emit: Vec<TwinEmit>,
}

/// A reaction inside one twin: when every condition holds, at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinRule {
    /// Conditions over state variables and inputs of the same twin.
    pub when: Vec<Condition>,
    pub set: Vec<(Name, TwinExpr)>,
    pub emit: Vec<TwinEmit>,
}

/// Where the values of a reading come from in the twin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinReading {
    pub reading: Name,
    /// Conditions over state variables and inputs; all must hold for `values` to apply.
    pub when: Vec<Condition>,
    /// Field name and expression, in file order.
    pub values: Vec<(Name, TwinExpr)>,
    /// The further cases (`case`, package FX-TWIN, section 16.6.1), in file order: while a
    /// `when` condition does not hold, the first case whose conditions all hold gives the
    /// reading's value, and `otherwise` only when none holds. Empty unless `when` is not empty.
    pub cases: Vec<TwinCase>,
    /// The value while a `when` condition does not hold (and no case holds). Present exactly
    /// when `when` is not empty; then the reading is single-valued.
    pub otherwise: Option<Value>,
}

/// A further case of a single-valued twin reading (`case = [{ when = [...], value = "..." }]`,
/// package FX-TWIN, section 16.6.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinCase {
    /// Conditions over state variables and inputs, one or more; all must hold.
    pub when: Vec<Condition>,
    /// The expression of the reading's field in this case. `None`: in this case the twin does
    /// not know the value, and the reading's answer has no field (it is not made up).
    pub value: Option<TwinExpr>,
}

/// One expression of the twin.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinExpr {
    /// `"{name}"`: the argument of the verb's or reading's parameter `name`.
    Param(Name),
    /// A bare name: a state variable or an input.
    Var(Name),
    /// A value as written.
    Literal(Value),
    /// `"<table>[<key>]"`: the entry of a twin table. No entry gives no value.
    Lookup { table: Name, key: Box<TwinExpr> },
    /// `"<value> & <mask>"`: the bitwise and of two integers.
    Masked {
        value: Box<TwinExpr>,
        mask: Box<TwinExpr>,
    },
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

    /// The stream with this name.
    pub fn stream(&self, name: &Name) -> Option<&Stream> {
        self.streams.iter().find(|stream| stream.name == *name)
    }

    /// The session with this name (contract change P3-C1).
    pub fn session(&self, name: &Name) -> Option<&crate::session::Session> {
        self.resources.session(name)
    }

    /// What the group `group` protects, as the type declares it. `None` for an ordinary group
    /// and for a name that is no group of the type.
    pub fn protects(&self, group: &Name) -> Option<&Protects> {
        self.protections
            .iter()
            .find(|protection| protection.group == *group)
            .map(|protection| &protection.protects)
    }

    /// The safe state of a role of this type that names `safe_word` (`safe = "<word>"` in the
    /// DUT profile) or none.
    pub fn safe_for(&self, safe_word: Option<&Name>) -> SafeLookup<'_> {
        match (&self.safe, safe_word) {
            (SafeDecl::Fixed(state), None) => SafeLookup::Reach(state),
            (SafeDecl::None, None) => SafeLookup::NoneDeclared,
            (SafeDecl::Fixed(_) | SafeDecl::None, Some(_)) => SafeLookup::WordUnknown,
            (SafeDecl::ByRole { positions, default }, word) => {
                let Some(word) = word.or(default.as_ref()) else {
                    return SafeLookup::WordMissing;
                };
                match positions.iter().find(|position| position.word == *word) {
                    Some(SafePosition {
                        reach: Some(state), ..
                    }) => SafeLookup::Reach(state),
                    Some(SafePosition { reach: None, .. }) => SafeLookup::Nothing,
                    None => SafeLookup::WordUnknown,
                }
            }
        }
    }

    /// The effect class of `verb` for a role that names `safe_word`: the fixed class, or for
    /// an effect by safe side, `toward_safe` when `verb` is the verb the role's safe state
    /// sends and `otherwise` when it is not. `None` when the type has no such verb, or when
    /// the effect depends on the side and the role's safe state is not known
    /// ([`SafeLookup::NoneDeclared`], [`SafeLookup::WordUnknown`],
    /// [`SafeLookup::WordMissing`]).
    pub fn effect_of(&self, verb: &Name, safe_word: Option<&Name>) -> Option<EffectClass> {
        match self.verb(verb)?.effect {
            EffectDecl::Always(effect) => Some(effect),
            EffectDecl::BySafeSide {
                toward_safe,
                otherwise,
            } => match self.safe_for(safe_word) {
                SafeLookup::Reach(state) if state.verb == *verb => Some(toward_safe),
                SafeLookup::Reach(_) | SafeLookup::Nothing => Some(otherwise),
                SafeLookup::NoneDeclared | SafeLookup::WordUnknown | SafeLookup::WordMissing => {
                    None
                }
            },
        }
    }
}
