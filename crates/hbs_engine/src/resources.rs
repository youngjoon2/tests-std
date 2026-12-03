//! The engine's share of sessions and aggregate readings (contract change P3-C2, ADR 0061
//! decisions 6 and 8; `hbs_engine.md`, "P3-C2"): the name the engine gives a session before it
//! starts it, and the rule that says whether an aggregate's basis lets its line be judged.
//!
//! [`SessionSerial`] is real. [`aggregate_cover`] is a skeleton in this package: it answers
//! [`ResourceRuleError::NotInThisStage`] until package P3-N2 gives the body (the hand cases are
//! `fixtures/s15/aggregate/basis.cases`) and removes the variant.

use hbs_record::version7::Basis;

/// The identity of one session inside one run: the first session the run starts is
/// `SessionSerial(1)`, every later start takes the next number, and a start the guard refused
/// takes none. The engine gives it before it stores the safe plan that stops the session, so the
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

/// Why a rule of this module gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceRuleError {
    /// The stage skeleton of P3-C2: package P3-N2 gives the body and removes this variant.
    NotInThisStage,
}

/// The rule of ADR 0061 decision 8 for one reply: `lost` above 0 or `to - from` below
/// `window_ns` (the value of the reading's `over` argument) is [`Cover::SamplesLost`]; else
/// [`Cover::Judge`]. Only the span's length is compared: its instants are on the adapter's clock,
/// which the engine's time logic does not join. Skeleton: [`ResourceRuleError::NotInThisStage`].
pub fn aggregate_cover(basis: &Basis, window_ns: u64) -> Result<Cover, ResourceRuleError> {
    let _ = (basis, window_ns);
    Err(ResourceRuleError::NotInThisStage)
}
