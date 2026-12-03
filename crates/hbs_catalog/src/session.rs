//! The stage-3 declarations of a type file (contract change P3-C1, ADR 0061 and ADR 0062;
//! `hbs_catalog.md`, "P3-C1"): sessions (the fourth member kind), aggregate readings, the
//! artifacts a verb or a session declares, sensitive readings, the table parameters of a
//! session, a stream's highest rate, and the twin's sessions and aggregate primitives.
//!
//! The types are the contract's plain data. The decoder does not read the new keys yet: a type
//! file that writes one gets the finding of a key or a word its table does not take, as before
//! (`key-unknown`, `value-type`). Package P3-N1 gives [`decode_resources`] its body, folds the
//! value into the decoder's [`DeviceType`](crate::DeviceType) as the one member `resources`
//! (one member, so that the struct literals of the other crates change once), adds the kinds
//! `session-stop-unfit` and `aggregate-invalid` to [`CatalogKind`](crate::CatalogKind) and
//! removes [`ResourceError::NotInThisStage`]. The words, the constants and the lookups on a
//! value are real.

use hbs_schema::{EffectClass, Name, Nanos, Origin, Quantity, Tree, UnitTable, ValueType};

use crate::model::{Param, ReadingField, TwinEmit, TwinExpr};

/// The most sessions of one declaration a type may let live at once on one endpoint (`max_live`
/// takes 1 to this). A bound of the product, as the adapter's eight subscriptions are.
pub const MAX_LIVE_SESSIONS: u32 = 16;

/// The most bytes one artifact may declare (`max_bytes` takes 1 to this): 1 GiB. The host's
/// bound for one run is its own constant (contract change P3-C2).
pub const MAX_ARTIFACT_BYTES: u64 = 1 << 30;

/// The most rows a table file of a session parameter may hold (`hbs_catalog.md`, "P3-C1").
pub const MAX_TABLE_ROWS: u32 = 100_000;

/// The closed words of a session's state, in the order of the contract. `unknown` is the word
/// that means "not known" (`hbs_catalog.md` 16.8): a condition over it is neither true nor false.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SessionState {
    /// The session is doing its work.
    Running,
    /// A session declared `ends = "self"` ended by itself.
    Finished,
    /// The device or the adapter said the session failed.
    Failed,
    /// The session was stopped (`stop h`, the engine's release, the safe sequence) and the stop
    /// was answered.
    Stopped,
    /// The engine does not know: the adapter died, an answer was lost, the device was enumerated
    /// again. Never filled in with another word.
    Unknown,
}

impl SessionState {
    /// Every state, in the contract's order.
    pub const ALL: [SessionState; 5] = [
        SessionState::Running,
        SessionState::Finished,
        SessionState::Failed,
        SessionState::Stopped,
        SessionState::Unknown,
    ];

    /// The word as a condition, a record and the wire write it.
    pub fn as_str(self) -> &'static str {
        match self {
            SessionState::Running => "running",
            SessionState::Finished => "finished",
            SessionState::Failed => "failed",
            SessionState::Stopped => "stopped",
            SessionState::Unknown => "unknown",
        }
    }

    /// The state a word names, exactly as written.
    pub fn parse(word: &str) -> Option<SessionState> {
        Self::ALL.into_iter().find(|state| state.as_str() == word)
    }
}

/// The field a handle read `h.state` reads: a level field named `state` whose enumeration is
/// [`SessionState::ALL`] and whose "not known" word is `unknown`.
pub fn state_field() -> ReadingField {
    ReadingField {
        name: word(STATE),
        value_type: ValueType::Enum(
            SessionState::ALL
                .into_iter()
                .map(|state| word(state.as_str()))
                .collect(),
        ),
        unit: None,
        limit: None,
        not_known: vec![word(SessionState::Unknown.as_str())],
    }
}

/// The name of the state field of a handle (`h.state`).
pub const STATE: &str = "state";

/// A word of this module as a name. Every word here is one.
fn word(text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => unreachable!("hbs_catalog::session wrote `{text}`, which is not a name"),
    }
}

/// Who keeps a session's work going (`resides`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resides {
    /// `"adapter"`: the adapter process does the work; it ends when the process ends.
    Adapter,
    /// `"device"`: the device does the work and goes on when the adapter dies; the type names a
    /// verb that stops it without a handle (`stopped_by`).
    Device,
}

impl Resides {
    /// The word of the type file.
    pub fn as_str(self) -> &'static str {
        match self {
            Resides::Adapter => "adapter",
            Resides::Device => "device",
        }
    }
}

/// How a session ends (`ends`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// `"until_stop"`: only a stop ends it; it never becomes `finished`.
    UntilStop,
    /// `"self"`: it ends by itself (`finished`) or by a stop.
    ByItself,
}

impl Ends {
    /// The word of the type file.
    pub fn as_str(self) -> &'static str {
        match self {
            Ends::UntilStop => "until_stop",
            Ends::ByItself => "self",
        }
    }
}

/// One session a type declares: `[session.<s>]` or `[group.<g>.session.<s>]`.
///
/// Invariants (of a value P3-N1's decoder gives): the name is unique among the verbs, readings,
/// streams and sessions of the type; `effect` is not `de_energize`; `max_live` is 1 to
/// [`MAX_LIVE_SESSIONS`]; every `update` entry is a parameter; `poll_period` is present exactly
/// when `fields` is not empty; `stopped_by` is present exactly when `resides` is `Device`, and
/// names a verb of the same group that is `de_energize` for every role and has no parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub name: Name,
    /// The capability group; `None` for a base session.
    pub group: Option<Name>,
    /// The class the guard holds the start and every update against. Fixed for every role.
    pub effect: EffectClass,
    pub resides: Resides,
    pub ends: Ends,
    /// The most sessions of this declaration alive at once on one endpoint.
    pub max_live: u32,
    /// In file order: the start's arguments.
    pub params: Vec<Param>,
    /// The parameters an `update` may change while the session runs, in file order.
    pub update: Vec<Name>,
    /// The values a handle read `h.<field>` gives, in file order.
    pub fields: Vec<SessionField>,
    /// How often the engine reads the fields while an observer reads one.
    pub poll_period: Option<Nanos>,
    /// The verb that stops every session of this declaration without a handle (device-resident
    /// sessions).
    pub stopped_by: Option<Name>,
    /// The table parameters and their declared columns, in parameter order.
    pub tables: Vec<TableParam>,
    /// The files the session may leave when it stops.
    pub artifacts: Vec<ArtifactDecl>,
    pub title: Option<String>,
    pub help: Option<String>,
}

/// One value of a session (`[...session.<s>.field.<f>]`): a reading field and the highest
/// origin its values may carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionField {
    pub field: ReadingField,
    pub origin: Origin,
}

/// A parameter of the type word `table`: a table file committed to the project, of the declared
/// columns (owner answer Q2 of DRAFT-3 through J113).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableParam {
    pub param: Name,
    /// In declared order: the header row of the file.
    pub columns: Vec<TableColumn>,
}

/// One column of a table parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub name: Name,
    /// A quantity, `int`, `bool` or an enumeration.
    pub value_type: ValueType,
}

/// `aggregate = { of, over }` of a level reading: a summary of the event reading `of` over the
/// window its duration parameter `over` gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aggregate {
    /// An event reading of the type, not derived.
    pub of: Name,
    /// A duration parameter of the aggregate reading.
    pub over: Name,
}

/// One file a verb or a session declares it may leave (`artifacts = [{ name, media, max_bytes }]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactDecl {
    /// Unique among the artifacts of its member.
    pub name: Name,
    /// A media type `type/subtype` as written.
    pub media: String,
    /// 1 to [`MAX_ARTIFACT_BYTES`].
    pub max_bytes: u64,
}

/// One session the twin serves (`[twin.session.<s>]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinSession {
    pub session: Name,
    /// The period of the ticks: a duration parameter of the session or a duration. `None`: the
    /// session has no ticks.
    pub every: Option<TwinExpr>,
    /// After how long a session declared `ends = "self"` is `finished`. Present exactly then.
    pub lasts: Option<TwinExpr>,
    /// What each tick sets and produces, computed on the state before the tick.
    pub set: Vec<(Name, TwinExpr)>,
    pub emit: Vec<TwinEmit>,
    /// The values of the session's fields, in file order.
    pub fields: Vec<(Name, TwinSessionValue)>,
}

/// The value of one field of a twin session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinSessionValue {
    /// An expression of the twin (a parameter of the session, a state variable, a literal).
    Expr(TwinExpr),
    /// `{ count = "ticks" }`: the ticks since the start.
    Ticks,
}

/// A closed aggregate primitive of the twin (`{ aggregate = "<word>" }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinAggregate {
    /// `count`: the items in the window.
    Count,
    /// `min` of a field of the event reading.
    Min { field: Name },
    /// `max` of a field of the event reading.
    Max { field: Name },
    /// `max_gap`: the longest time between the window's start, the items and its end.
    MaxGap,
}

/// The stage-3 declarations of one type file, in file order. A type file without any has
/// [`ResourceDecls::none`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceDecls {
    /// Base sessions, then group sessions.
    pub sessions: Vec<Session>,
    /// The aggregate readings: reading and its aggregate.
    pub aggregates: Vec<(Name, Aggregate)>,
    /// The readings declared `sensitive = true`.
    pub sensitive: Vec<Name>,
    /// The verbs that declare artifacts, and theirs.
    pub verb_artifacts: Vec<(Name, Vec<ArtifactDecl>)>,
    /// The streams that declare `max_rate`, and the rate (a frequency above zero).
    pub max_rates: Vec<(Name, Quantity)>,
    /// The twin's sessions.
    pub twin_sessions: Vec<TwinSession>,
    /// The twin's aggregate readings: reading, then each field and its primitive.
    pub twin_aggregates: Vec<(Name, Vec<(Name, TwinAggregate)>)>,
}

impl ResourceDecls {
    /// No stage-3 declaration: the value of every type file before P3-C1's keys.
    pub fn none() -> ResourceDecls {
        ResourceDecls::default()
    }

    /// The session with this name.
    pub fn session(&self, name: &Name) -> Option<&Session> {
        self.sessions.iter().find(|session| session.name == *name)
    }

    /// The aggregate of the reading with this name, when it is an aggregate reading.
    pub fn aggregate(&self, reading: &Name) -> Option<&Aggregate> {
        self.aggregates
            .iter()
            .find(|(name, _)| name == reading)
            .map(|(_, aggregate)| aggregate)
    }

    /// Whether the reading with this name is declared sensitive.
    pub fn is_sensitive(&self, reading: &Name) -> bool {
        self.sensitive.contains(reading)
    }
}

/// Why [`decode_resources`] gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceError {
    /// The stage skeleton of P3-C1: package P3-N1 gives the body and removes this variant.
    NotInThisStage,
}

/// The stage-3 declarations of the type file `tree` (`hbs_catalog.md`, "P3-C1"). Skeleton:
/// [`ResourceError::NotInThisStage`].
pub fn decode_resources(tree: &Tree, units: &UnitTable) -> Result<ResourceDecls, ResourceError> {
    let _ = (tree, units);
    Err(ResourceError::NotInThisStage)
}
