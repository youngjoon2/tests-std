//! The engine's share of sessions and aggregate readings (contract change P3-C2, ADR 0061
//! decisions 6 and 8; `hbs_engine.md`, "P3-C2"): the name the engine gives a session before it
//! starts it, and the rule that says whether an aggregate's basis lets its line be judged.
//!
//! The hand cases of the rule are `fixtures/s15/aggregate/basis.cases`.

use hbs_catalog::DeviceType;
use hbs_catalog::session::Aggregate;
use hbs_record::version7::Basis;
use hbs_schema::{InconclusiveReason, Name, Value};

use crate::port::CallReply;

/// The identity of one session inside one engine session (the engine's life with its connections:
/// one simulation run or command-line bench run, or a bench session of the engine control from
/// `bench.connect` to its end, with all its runs and manual operations): the first session started
/// is `SessionSerial(1)`, every later start takes the next number, also across runs, and a start
/// the guard refused takes none. So one name names one session for the life of an adapter
/// connection. The engine gives it before it stores the safe plan that stops the session, so the
/// stored plan can name a session the adapter has not started yet. The text form `r<n>` is the
/// `session_id` of bundle E.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionSerial(pub u64);

impl SessionSerial {
    /// The text form: `r` followed by the number in decimal, without sign and without a leading
    /// zero (`r1`, `r12`).
    pub fn as_text(&self) -> String {
        format!("r{}", self.0)
    }
}

/// The most entries of one device's stored safe plan: the adapter runtime's bound
/// (`hbs_adapter.md` 3.3). A session's start that would take its device's plan past it is not sent
/// (`not_sent`, detail `safe_plan_full`) and no plan is stored for it: the start fails, not the run.
pub const SAFE_PLAN_ENTRIES_MAX: usize = 128;

/// What an aggregate's basis allows its judging line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    /// No sample lost and the span is at least the window: the value is judged as any level
    /// value.
    Judge,
    /// A sample was lost, or the span is shorter than the window: the line is inconclusive with
    /// the reason `samples_lost`, whatever the value.
    SamplesLost,
}

/// The rule of ADR 0061 decision 8 for one reply: `lost` above 0 or `to - from` below
/// `window_ns` (the value of the reading's `over` argument) is [`Cover::SamplesLost`]; else
/// [`Cover::Judge`]. Only the span's length is compared: its instants are on the adapter's clock,
/// which the engine's time logic does not join. A span that runs backwards, which the host does
/// not hand over, covers nothing.
pub fn aggregate_cover(basis: &Basis, window_ns: u64) -> Cover {
    let covered = basis
        .to
        .0
        .checked_sub(basis.from.0)
        .is_some_and(|span| span >= window_ns);
    if basis.lost == 0 && covered {
        Cover::Judge
    } else {
        Cover::SamplesLost
    }
}

/// The answer to a call as the engine judges it: what the host handed over, and whether an
/// aggregate reading's values may not be judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Received {
    pub(crate) reply: CallReply,
    /// [`Cover::SamplesLost`]: the values are no evidence for or against anything.
    pub(crate) lost: bool,
}

impl Received {
    /// The answer to anything but a reading of a device: a verb, a code command.
    pub(crate) fn plain(reply: CallReply) -> Received {
        Received { reply, lost: false }
    }

    /// The answer to the reading `reading` of `kind`, asked with `args`. The host hands over a
    /// basis with the values of an aggregate reading and with no others; where the two disagree
    /// nothing says what the values stand on, and they are not judged.
    pub(crate) fn reading(
        kind: &DeviceType,
        reading: &Name,
        args: &[(Name, Value)],
        reply: CallReply,
    ) -> Received {
        let aggregate = kind.resources.aggregate(reading);
        let lost = reply.values().is_some()
            && match (aggregate, reply.basis()) {
                (None, None) => false,
                (Some(aggregate), Some(basis)) => window_ns(kind, reading, aggregate, args)
                    .is_none_or(|window| aggregate_cover(basis, window) == Cover::SamplesLost),
                (None, Some(_)) | (Some(_), None) => true,
            };
        Received { reply, lost }
    }

    /// Why a field the answer does not hold has no value, when it may lack one: an aggregate
    /// reading leaves out what nothing it counted gave (the smallest or largest of no item).
    /// `None` for every other answer, which holds its every field.
    pub(crate) fn missing(&self) -> Option<InconclusiveReason> {
        self.reply.basis().map(|_| {
            if self.lost {
                InconclusiveReason::SamplesLost
            } else {
                InconclusiveReason::NoSample
            }
        })
    }

    pub(crate) fn basis(&self) -> Option<Basis> {
        self.reply.basis().copied()
    }
}

/// The length an aggregate reading was asked to cover: its `over` argument, or the default the
/// type declares for it when the call gave none. `None` when neither is a time.
fn window_ns(
    kind: &DeviceType,
    reading: &Name,
    aggregate: &Aggregate,
    args: &[(Name, Value)],
) -> Option<u64> {
    let given = args
        .iter()
        .find(|(name, _)| *name == aggregate.over)
        .map(|(_, value)| value);
    let declared = || {
        kind.reading(reading)?
            .params
            .iter()
            .find(|param| param.name == aggregate.over)?
            .default
            .as_ref()
    };
    match given.or_else(declared)? {
        Value::Quantity(over) => over.to_nanos().ok().map(|over| over.0),
        _ => None,
    }
}
