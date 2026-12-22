//! The boundary between the engine and its host: what the host reports ([`Input`]) and what the
//! engine asks the host to do ([`Effect`]).
//!
//! The device port is the pair [`Effect::Call`] / [`Input::Reply`]. The injected clock is the
//! `now` and `at` of the inputs: the engine never reads time. Which input answers which effect,
//! and what the engine records for each, is in the description document (sections 4 and 5).

use hbs_record::version7::{Basis, SafeSessionLine, SessionWord};
use hbs_record::{EventBody, LineThrough, SafePlanLine, StreamRef};
use hbs_schema::{
    ClockName, Detail, Name, Nanos, Origin, Rating, StepRef, TimeInterval, TimeSpan, Value,
};

use crate::call::CallSerial;
use crate::guard::CheckedCall;
use crate::resources::SessionSerial;

/// What the host opened for one role of the plan.
///
/// Channel identity is host knowledge. The engine learns it here and writes it into the safe
/// plan and the end states. Stage 1 has exactly one channel per role: the host takes an open
/// whose answer has another number of channels as the fault `open_failed`, so a `Started` with
/// another number is a host defect.
///
/// Contract 29d adds what the opened endpoint reported: its ratings, typed from the open
/// reply's `ratings` (`hbs_wire::device::ratings_from_wire`), and its capability groups
/// (`Endpoint::groups`). Both are empty when the endpoint reported none. The guard narrows the
/// limits by the ratings and lets a member of a group through only when the group was
/// reported (description document, section 16.11 steps 2 and 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedRole {
    /// The endpoint reported for this role, within its opened device.
    pub endpoint: String,
    pub role: Name,
    pub channels: Vec<String>,
    /// The ratings the endpoint reported, one per limit kind, in the order received.
    pub ratings: Vec<Rating>,
    /// The capability groups the endpoint reported, in the order received.
    pub groups: Vec<Name>,
}

/// One item of a stream message that the host read against the declarations of the event
/// reading the subscription receives (the subscribed event reading, or the one a subscribed
/// stream `records`): its fields, the origin and the time the adapter reported, and that time's
/// clock.
/// The reported time is evidence only on a simulated run (section 16.4, E3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamItem {
    /// The fields the item carries, in the order received.
    pub values: Vec<(Name, Value)>,
    pub origin: Origin,
    pub t: TimeInterval,
    pub clock: ClockName,
}

/// One item of a stream message as the host handed it over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemIn {
    /// The host read the item against the declarations.
    Understood(StreamItem),
    /// The host could not read the item against the declarations: the JSON text it received,
    /// as received. It is no evidence and makes the coverage of the observers armed on the
    /// stream incomplete (section 16.4, E5).
    Raw(String),
}

/// One `device.event` message of a subscription, as the host handed it over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamBatch {
    /// Message-level unknown members, in received order, preserved for contract 53.
    pub unknown_fields: Vec<hbs_record::UnknownMember>,
    /// The adapter's message number on the subscription (B10).
    pub seq: u64,
    pub items: Vec<ItemIn>,
    /// The watermark the message carried, with its clock, as the record's `event` line keeps it
    /// (contract 29c, `hbs_record.md` 19). `Understood` is one the host read, whatever its
    /// clock (B15): the engine counts it only when the clock is the run clock (B16).
    /// `Raw` is one the host did not hand on as a watermark (`hbs_cli.md` 21.3: a clock
    /// spelling this version does not know, a message with an unknown member): the engine
    /// records it and never counts it (S2-C decisions 39, `fix.md` C10).
    pub through: Option<LineThrough>,
}

/// One value a call returned, as the host saw it.
///
/// The host has checked it against the declared type and the origin ceiling. `t` and `clock`
/// are what the adapter reported: recorded, never used for judging (design 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
    /// The field. A single-valued reading has one field with the reading's own name.
    pub name: Name,
    pub value: Value,
    pub origin: Origin,
    pub t: TimeInterval,
    pub clock: ClockName,
}

/// Why the result of an exchange is not known.
///
/// A passed deadline and a lost reply are two causes (ER-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownCause {
    /// The limit for the answer passed after the request was written.
    Deadline,
    /// The request was written and the connection ended before the answer.
    ReplyLost,
    /// The adapter answered that the outcome is not known (error `outcome_unknown`).
    AdapterSaidUnknown,
    /// The adapter answered with an IO error (error `io`).
    Io,
    /// The host did not understand the answer.
    NotUnderstood,
}

impl UnknownCause {
    /// The spelling of the cause: the `kind` of the detail of an `unknown` record line
    /// (`deadline`, `reply_lost`, `outcome_unknown`, `io`, `not_understood`).
    pub fn as_str(&self) -> &'static str {
        match self {
            UnknownCause::Deadline => "deadline",
            UnknownCause::ReplyLost => "reply_lost",
            UnknownCause::AdapterSaidUnknown => "outcome_unknown",
            UnknownCause::Io => "io",
            UnknownCause::NotUnderstood => "not_understood",
        }
    }
}

/// The result of one call as the host saw it (I7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallReply {
    /// The call ended as asked. A verb gives no value; a reading gives its fields.
    Done { values: Vec<Observed> },
    /// An aggregate reading ended as asked (ADR 0061 decision 8): its fields, and what the
    /// adapter says they stand on. A declared field without a value (the smallest or largest of
    /// no item) is not among them. The host gives it for a reading whose type declares an
    /// aggregate and for nothing else; an aggregate's answer without a basis, or with a span that
    /// runs backwards, is one it does not understand.
    Aggregate { values: Vec<Observed>, basis: Basis },
    /// The device answered a session's call (bundle E): how it took the call, and the session's
    /// state after it. The host gives it for a session's call and for nothing else; every other
    /// end of such a call is one of the variants below.
    Session {
        outcome: SessionOutcome,
        state: SessionWord,
    },
    /// The device answered with a refusal.
    DeviceRejected { detail: Detail },
    /// The device answered that it failed.
    Failed { detail: Detail },
    /// The adapter refused before the device was touched.
    AdapterRejected { detail: Detail },
    /// The adapter answered that the request did not reach the device.
    NotSent { detail: Detail },
    /// Nobody knows how the call ended. Never `Failed`, never `Done`.
    Unknown { cause: UnknownCause, detail: Detail },
}

impl CallReply {
    /// The values of a call that ended as asked; `None` for every other result.
    pub fn values(&self) -> Option<&[Observed]> {
        match self {
            CallReply::Done { values }
            | CallReply::Aggregate { values, .. }
            | CallReply::Session {
                outcome: SessionOutcome::Done { values },
                ..
            } => Some(values),
            _ => None,
        }
    }

    /// What an aggregate reading's values stand on.
    pub fn basis(&self) -> Option<&Basis> {
        match self {
            CallReply::Aggregate { basis, .. } => Some(basis),
            _ => None,
        }
    }
}

/// How the device took a session's call ([`CallReply::Session`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionOutcome {
    /// As asked, with the declared fields the answer gave.
    Done { values: Vec<Observed> },
    /// It answered with a refusal.
    DeviceRejected { detail: Detail },
    /// It answered that it failed.
    Failed { detail: Detail },
}

/// The result of storing a safe plan or of a safe request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExchangeOutcome {
    Done,
    AdapterRejected { detail: Detail },
    NotSent { detail: Detail },
    Unknown { cause: UnknownCause, detail: Detail },
}

/// What the adapter said about one channel when it ran the safe plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeChannelResult {
    pub channel: String,
    /// `None` when the reply did not say.
    pub commanded: Option<bool>,
}

/// What the host knows about the request of the exchange that was outstanding when the port was
/// lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outstanding {
    /// No request was due to the port.
    None,
    /// The request was due and was never written.
    NotWritten,
    /// The request was written: then the connection ended (`ReplyLost`) or the limit passed
    /// (`Deadline`).
    Written(UnknownCause),
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunEnd {
    /// Every test ran and every opened role went through safing.
    Completed,
    /// The port was lost; the run stopped where it was.
    PortLost,
    /// Control or session safety interrupted execution; no successful run is implied.
    Interrupted,
}

/// Which person line asks (package FX-ASK1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonLine {
    /// `ask`: a question answered yes or no, a judging line.
    Ask,
    /// `operator`: an instruction the person confirms.
    Operator,
}

/// What a person line asks a person (package FX-ASK1, `hbs_engine.md` 17.8.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonRequest {
    pub step: StepRef,
    pub line: PersonLine,
    /// The question or the instruction as the run shows it: a `$` reference resolved.
    pub text: String,
    /// When the wait for the answer ends, on the engine clock: the pause limit after the
    /// asking (the engine constant, which the DUT profile only shortens, design 8). On a
    /// simulated run the host measures the same length in real time.
    pub until: Nanos,
    /// The length of the limit in milliseconds, for a host that measures it in real time.
    pub limit_ms: u64,
}

/// What the host reports to the engine.
///
/// Contract 29d adds the inputs of bundle B (`Subscribed`, `Marked`, `Stream`); contract 32
/// (stage 3) adds control and parallel safing, so a downstream `match` keeps a wildcard arm.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Manual(Box<crate::manual::Request>),
    Debug {
        now: Nanos,
        token: u64,
        action: Box<crate::DebugAction>,
    },
    /// Session safety and control inputs (contract 32a, section 17).
    Safety(Box<crate::SafetyInput>),
    Command(Box<crate::command::Input>),
    /// What the program of a live test asks for, or its end (ADR 0076). An input of a program
    /// that is over gives nothing.
    Program(crate::program::Input),
    /// The host opened the plan's roles. The first input of every run.
    Started {
        now: Nanos,
        opened: Vec<OpenedRole>,
    },
    /// The answer to [`Effect::Call`]. `at` is [send instant, the instant the host learned the
    /// result] on the engine clock.
    Reply {
        serial: CallSerial,
        reply: CallReply,
        at: TimeSpan,
    },
    /// The answer to [`Effect::StoreSafePlan`].
    SafePlanResult {
        role: Name,
        revision: u64,
        outcome: ExchangeOutcome,
    },
    /// The answer to [`Effect::Safe`]. `at` as in `Reply`. `channels` is what the answer said, as
    /// received: a channel the plan has several actions on stands once for each. `sessions` is
    /// what it said of the plan's sessions; empty when it was not understood.
    SafeResult {
        role: Name,
        outcome: ExchangeOutcome,
        channels: Vec<SafeChannelResult>,
        sessions: Vec<SafeSessionLine>,
        at: TimeSpan,
    },
    /// The answer to [`Effect::WaitUntil`]: the engine clock reached `now`.
    TimeReached {
        now: Nanos,
    },
    /// The connection to the device side ended. It takes the place of the answer to the effect
    /// that was outstanding.
    PortLost {
        /// What ended the connection, as the host knows it: a word of the one list of the
        /// record core (`hbs_record.md`, section 5.4), the actual end reason.
        detail: Detail,
        now: Nanos,
        outstanding: Outstanding,
    },
    /// The answer to [`Effect::Subscribe`] (contract 29d). `at` is [now, now] when the host
    /// refused it before sending (`NotSent`, the stream budget of contract 29f).
    Subscribed {
        stream: StreamRef,
        outcome: ExchangeOutcome,
        at: TimeSpan,
    },
    /// The answer to [`Effect::Mark`] (contract 29d): the barrier on the stream. `mark_seq` is
    /// the adapter's number of the last message it sent before the barrier, only with
    /// [`ExchangeOutcome::Done`]. `at` as in `Reply`: the engine uses its own interval of the
    /// exchange, never a time the adapter reported (B14).
    Marked {
        stream: StreamRef,
        outcome: ExchangeOutcome,
        mark_seq: Option<u64>,
        at: TimeSpan,
    },
    /// The answer to [`Effect::Person`] (package FX-ASK1), at `now` on the engine clock. An
    /// `ask` takes `Yes`, `No`, `NoOperator` or `Timeout`; an `operator` takes `Confirmed`,
    /// `NoOperator` or `Timeout`. A host without a channel to a person answers `NoOperator` at
    /// once. On a simulated run virtual time does not run while a person answers: `now` is the
    /// engine's now, and `Timeout` is the host's, which measures the limit in real time. On any
    /// other run the engine ends the wait itself at the request's `until`.
    Person {
        now: Nanos,
        answer: hbs_record::OperatorAnswer,
    },
    /// One `device.event` message of a subscription (contract 29d). The one input that answers
    /// no effect: it comes between an effect and its answer, and the outstanding exchange stays
    /// outstanding. `at` is the instant the message carries, on the engine clock: on a
    /// simulated run the answer of the `sim.advance` it came under, under any other exchange
    /// the engine's now (description document, section 16.1; S2-C decisions 39 item 6). It is
    /// taken after `Started` and before `Finished` for a stream whose `Subscribed` was `done`,
    /// and gives `Record` and `Capture` effects only (section 16.3).
    Stream {
        stream: StreamRef,
        batch: StreamBatch,
        at: Nanos,
    },
    /// A session the run started left `running` unasked (`device.session_event`). Like
    /// [`Input::Stream`] it answers no effect, and `at` is the instant it carries on the engine
    /// clock. `fault`: the host could not read it as that session's event (`event_gap`,
    /// `not_understood`), and `state` is `unknown`.
    SessionEvent {
        session: SessionSerial,
        state: SessionWord,
        fault: Option<Detail>,
        at: Nanos,
    },
}

/// What the engine asks the host to do next.
///
/// The effects of one step are performed in order. In stage 1 at most one `Call`,
/// `StoreSafePlan`, `Safe` or `WaitUntil` is outstanding at a time; contract 29d adds the
/// terminal effects `Subscribe` and `Mark`, and one exchange stays outstanding at a time.
/// Contract 32 adds effects, so a downstream `match` keeps a wildcard arm. Not `Clone`: an
/// effect that holds a checked call is one request.
///
/// ```compile_fail,E0277
/// fn copy(effect: &hbs_engine::Effect) -> hbs_engine::Effect {
///     Clone::clone(effect)
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    /// Host work for session safety. Device calls still use `Call` and `CheckedCall`.
    Safety(crate::SafetyEffect),
    Command(Box<crate::command::Effect>),
    /// The program of a live test: run it, answer it, end it. While it runs its own code nothing
    /// else is outstanding and the simulator's clock stands.
    Program(crate::program::Effect),
    /// Send this call once, with this deadline.
    Call {
        call: CheckedCall,
        deadline_ms: u64,
    },
    /// Store the safe plan of the role's device.
    StoreSafePlan {
        role: Name,
        revision: u64,
        entries: Vec<SafePlanLine>,
    },
    /// Run the stored safe plan of the role's device.
    Safe {
        role: Name,
    },
    /// Let the engine clock reach `at`, then report `TimeReached`.
    WaitUntil {
        at: Nanos,
    },
    /// Append this line to the record.
    Record(EventBody),
    /// The run is over. Nothing follows.
    Finished(RunEnd),
    /// Subscribe the event reading or the stream (`start`) `reading` of `role` as the stream
    /// `stream` (contract 29d, B3). A terminal effect, answered by [`Input::Subscribed`]. The
    /// engine gives it the first time an observer, a watch or a `start` needs the stream, and
    /// never twice for one stream (B4).
    Subscribe {
        stream: StreamRef,
        role: Name,
        reading: Name,
    },
    /// Put a barrier on the stream (contract 29d, B11): before the line its observers are
    /// attached to is sent (E1), and to close a `watch` (T3). A terminal effect, answered by
    /// [`Input::Marked`].
    Mark {
        stream: StreamRef,
    },
    /// Ask a person (package FX-ASK1): show the question of an `ask` or the instruction of an
    /// `operator` and give its answer. A terminal effect, answered by [`Input::Person`].
    Person(PersonRequest),
    /// Append this line to the attachment of the started capture `handle` (contract 29d, H4):
    /// the `event` line of each message of its stream while it is started. Not terminal, like
    /// `Record`.
    Capture {
        handle: Name,
        body: EventBody,
    },
}
