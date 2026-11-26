//! FX-ASK2 (ADR 0043, design 6.6 and 7): a person line the engine asks the client's person, and
//! that person's answer (`hbs_wire.md` 「FX-ASK2 · 사람의 물음과 답」). Bundle C's additions: the
//! bytes of every earlier method are the same.
use crate::Known;
use hbs_schema::{ClockName, Nanos, StepRef};

spelling_table!(PersonLine, 2, {Ask => "ask", Operator => "operator"});

/// The answer of a person line, as the record spells it (`yes`, `no`, `confirmed`, `none`,
/// `timeout`).
pub use hbs_record::OperatorAnswer as PersonReply;

/// `run.person_asked`: the engine of `run` asks a person, and waits for the answer of
/// `token` (FX-ASK2). The text is the line's question or instruction as the run shows it (a `$`
/// reference resolved). The engine's instant of the asking and the end of the wait on that clock
/// (`at`, `until`): the wait's length left is `until - at`, which the client measures in real
/// time. On a simulated run virtual time does not run while a person answers, and `until` is
/// never reached on the virtual clock. `limit_ms` is the length of the whole limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonAsked {
    pub run: String,
    pub token: u64,
    pub line: Known<PersonLine>,
    pub step: StepRef,
    pub text: String,
    pub limit_ms: u64,
    pub at: (Known<ClockName>, Nanos),
    pub until: Nanos,
}

/// `run.person_answer`: the person's answer to the asking `token` of `run`, or `timeout` when the
/// client measured the limit in real time and no answer came. The engine takes it only while it
/// asks that token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonAnswer {
    pub run: String,
    pub token: u64,
    pub answer: Known<PersonReply>,
}

/// `run.person_ended`: the engine of `run` no longer asks `token`: the line took an answer, or
/// its wait reached its limit on a clock that is real, or a stop, a pause, a lost port or the
/// run's end withdrew it (the record says which). Every `run.person_asked` has one before the
/// next asking and before `run.finished`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonEnded {
    pub run: String,
    pub token: u64,
}
