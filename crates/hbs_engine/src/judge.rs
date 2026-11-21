//! Judging: a condition against a value, the one read of an `expect` outside a window, the
//! samples of a judging line in a window, and the end state of a channel (description document,
//! sections 5.3, 5.4 and 5.7).
//!
//! Judging uses the engine clock only: the interval of a sample is the exchange interval of its
//! read. The times an adapter reported with a value are recorded and never looked at here.

use std::cmp::Ordering;

use hbs_record::{EndState, Mode, VerdictEvent};
use hbs_schema::{
    ClockName, InconclusiveReason, Name, Nanos, NotEvaluatedReason, Origin, StepRef, TimeInterval,
    TimeSpan, Value, Verdict,
};
use hbs_script::CompareOp;

use crate::fit::{Observation, ObserveMode, TestExpr};
use crate::port::{CallReply, Observed};

/// Whether a value meets the test of an observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holds {
    Yes,
    No,
    /// The value cannot be held against the operands: not the same kind of value, quantities
    /// of different dimensions, or an order or a range on words or on truth values. The engine
    /// reads no meaning from a word: words, like truth values, are only equal or not.
    Incomparable,
}

/// What a judging line records, without its step and mode (the table of section 5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Judgement {
    pub(crate) window: Option<TimeSpan>,
    pub(crate) evidence: Option<TimeInterval>,
    pub(crate) value: Option<Value>,
    pub(crate) origin: Option<Origin>,
    pub(crate) samples: u32,
    pub(crate) gap: Option<u64>,
    pub(crate) verdict: Verdict,
}

impl Judgement {
    /// The line of a judging line that does not run.
    pub(crate) fn not_evaluated(reason: NotEvaluatedReason) -> Judgement {
        Judgement {
            window: None,
            evidence: None,
            value: None,
            origin: None,
            samples: 0,
            gap: None,
            verdict: Verdict::NotEvaluated(reason),
        }
    }

    /// The verdict line. It names the clock exactly when it holds a time.
    pub(crate) fn into_event(self, step: StepRef, mode: Mode, clock: ClockName) -> VerdictEvent {
        let timed = self.window.is_some() || self.evidence.is_some();
        VerdictEvent {
            step,
            mode,
            window: self.window,
            evidence: self.evidence,
            clock: timed.then_some(clock),
            value: self.value.map(Into::into),
            origin: self.origin,
            samples: self.samples,
            gap: self.gap,
            verdict: self.verdict,
            // Contract 29c's members: no observer of stage 1 has a hold, a watermark or a note.
            hold: None,
            through: None,
            notes: Vec::new(),
        }
    }
}

/// The record mode of an observer.
pub(crate) fn mode(mode: ObserveMode) -> Mode {
    match mode {
        ObserveMode::Expect => Mode::Expect,
        ObserveMode::Always => Mode::Always,
    }
}

/// Whether `value` meets `test`. Quantities are compared by number with `Quantity::compare`,
/// which converts the unit, and integers by number, both by order and equality; a range holds
/// both its ends. Words and truth values are only equal or not.
pub(crate) fn holds(test: &TestExpr, value: &Value) -> Holds {
    match test {
        TestExpr::Compare { op, value: operand } => compare(*op, value, operand),
        TestExpr::InRange { low, high } => match (order(value, low), order(value, high)) {
            (Some(from_low), Some(to_high)) => {
                answer(from_low != Ordering::Less && to_high != Ordering::Greater)
            }
            _ => Holds::Incomparable,
        },
    }
}

fn compare(op: CompareOp, value: &Value, operand: &Value) -> Holds {
    if let Some(order) = order(value, operand) {
        return answer(match op {
            CompareOp::Eq => order == Ordering::Equal,
            CompareOp::Ne => order != Ordering::Equal,
            CompareOp::Lt => order == Ordering::Less,
            CompareOp::Le => order != Ordering::Greater,
            CompareOp::Gt => order == Ordering::Greater,
            CompareOp::Ge => order != Ordering::Less,
        });
    }
    let equal = match (value, operand) {
        (Value::Word(value), Value::Word(operand)) => value == operand,
        (Value::Bool(value), Value::Bool(operand)) => value == operand,
        _ => return Holds::Incomparable,
    };
    match op {
        CompareOp::Eq => answer(equal),
        CompareOp::Ne => answer(!equal),
        CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => Holds::Incomparable,
    }
}

/// The order of `value` against `operand` when both have one: two quantities of one dimension
/// (`Quantity::compare`), or two integers. `None` for every other pair.
fn order(value: &Value, operand: &Value) -> Option<Ordering> {
    match (value, operand) {
        (Value::Quantity(value), Value::Quantity(operand)) => value.compare(operand).ok(),
        (Value::Int(value), Value::Int(operand)) => Some(value.cmp(operand)),
        _ => None,
    }
}

fn answer(yes: bool) -> Holds {
    if yes { Holds::Yes } else { Holds::No }
}

/// The value of `field` in a `done` answer. `None` when the read did not end `done` or the
/// answer has no such field.
fn field<'r>(reply: &'r CallReply, field: &Name) -> Option<&'r Observed> {
    match reply {
        CallReply::Done { values } => values.iter().find(|value| value.name == *field),
        _ => None,
    }
}

fn interval(span: TimeSpan) -> TimeInterval {
    TimeInterval {
        earliest: Some(span.start),
        latest: span.end,
    }
}

/// The one read of an `expect` outside a window, judged at once (design 6.6).
///
/// A read that did not end `done`, a missing field and a value that cannot be held against the
/// test are an error without evidence. A weak origin is inconclusive. Otherwise the read is the
/// evidence: one sample, no gap.
pub(crate) fn check(observation: &Observation, reply: &CallReply, at: TimeSpan) -> Judgement {
    let error = Judgement {
        window: None,
        evidence: None,
        value: None,
        origin: None,
        samples: 0,
        gap: None,
        verdict: Verdict::Error,
    };
    let Some(seen) = field(reply, &observation.field) else {
        return error;
    };
    if seen.origin.is_weak() {
        return Judgement {
            evidence: Some(interval(at)),
            origin: Some(seen.origin),
            samples: 1,
            verdict: Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            ..error
        };
    }
    let verdict = match holds(&observation.test, &seen.value) {
        Holds::Yes => Verdict::Pass,
        Holds::No => Verdict::Fail,
        Holds::Incomparable => return error,
    };
    Judgement {
        evidence: Some(interval(at)),
        value: Some(seen.value.clone()),
        origin: Some(seen.origin),
        samples: 1,
        verdict,
        ..error
    }
}

/// The judging interval of a window: from the send instant of the action, `s`, to the instant
/// its answer was known plus the window length, `d + T`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowSpan {
    pub(crate) start: Nanos,
    pub(crate) end: Nanos,
}

impl WindowSpan {
    fn span(self) -> TimeSpan {
        TimeSpan {
            start: self.start,
            end: self.end,
        }
    }
}

/// One judging line of an open window (section 5.3): its sample instants and what its samples
/// showed so far.
///
/// The sample instants of a line are `d`, `d + p`, `d + 2p`, ... before `d + T`, and `d + T`,
/// where `p` is the poll period of its observation. A sample is the read asked at one of them;
/// its interval is the exchange interval of the read.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    mode: ObserveMode,
    period: Nanos,
    /// The next sample instant. `None` once the instant `d + T` was sampled.
    next: Option<Nanos>,
    decided: bool,
    /// The samples so far: their number, the first ask, the last ask and answer.
    count: u32,
    first_ask: Nanos,
    last_ask: Nanos,
    last_answer: Nanos,
    /// The longest distance from `s` to the first ask and between two asks.
    gap: u64,
    /// No distance so far is longer than the poll period.
    covered: bool,
    /// A sample was asked exactly at `d + T`.
    asked_at_end: bool,
    /// An `always` sample that met the test lies across `d + T`.
    straddled: bool,
    last: Option<(Value, Origin)>,
    lowest: Option<Origin>,
}

impl Line {
    /// The line of a window whose answer was known at `d`.
    pub(crate) fn new(mode: ObserveMode, period: Nanos, d: Nanos) -> Line {
        Line {
            mode,
            period,
            next: Some(d),
            decided: false,
            count: 0,
            first_ask: d,
            last_ask: d,
            last_answer: d,
            gap: 0,
            covered: true,
            asked_at_end: false,
            straddled: false,
            last: None,
            lowest: None,
        }
    }

    /// The next instant at which this line is sampled. `None` when it is judged.
    pub(crate) fn next(&self) -> Option<Nanos> {
        if self.decided { None } else { self.next }
    }

    /// Whether the line is judged.
    pub(crate) fn decided(&self) -> bool {
        self.decided
    }

    /// The answer to the read asked for the sample instant `instant`. Gives the judgement when
    /// the sample decides the line, or when it was the sample of `d + T` and the line is still
    /// open (the end of the window for this line).
    pub(crate) fn sample(
        &mut self,
        window: WindowSpan,
        instant: Nanos,
        observation: &Observation,
        reply: &CallReply,
        at: TimeSpan,
    ) -> Option<Judgement> {
        self.next = following(instant, window.end, self.period);
        let Some(seen) = field(reply, &observation.field) else {
            return Some(self.judged(window, self.received(), None, Verdict::Error));
        };
        if seen.origin.is_weak() {
            self.add(window, at, seen);
            let verdict = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
            let mut judged = self.judged(window, self.received(), None, verdict);
            judged.origin = Some(seen.origin);
            return Some(judged);
        }
        let met = match holds(&observation.test, &seen.value) {
            Holds::Yes => true,
            Holds::No => false,
            Holds::Incomparable => {
                return Some(self.judged(window, self.received(), None, Verdict::Error));
            }
        };
        self.add(window, at, seen);
        let inside = at.start >= window.start && at.end <= window.end;
        let straddles = at.start <= window.end && window.end < at.end;
        let here = (interval(at), seen.value.clone(), seen.origin);
        let straddle = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
        match (self.mode, met) {
            (ObserveMode::Expect, true) if inside => {
                return Some(self.judged_by(window, here, Verdict::Pass));
            }
            (ObserveMode::Expect, true) if straddles => {
                return Some(self.judged(window, self.received(), None, straddle));
            }
            (ObserveMode::Always, false) if inside => {
                return Some(self.judged_by(window, here, Verdict::Fail));
            }
            (ObserveMode::Always, false) if straddles => {
                return Some(self.judged(window, self.received(), None, straddle));
            }
            (ObserveMode::Always, true) if straddles => self.straddled = true,
            _ => {}
        }
        if self.next.is_none() {
            return Some(self.at_end(window));
        }
        None
    }

    /// The line after its sample of `d + T`, still open.
    ///
    /// `expect`: a fail when the coverage is complete, else inconclusive (observation gap).
    /// `always`: inconclusive when the coverage is not complete (observation gap, before
    /// everything else) or when a sample that met the test lies across `d + T` (it is no
    /// evidence for a pass); then a pass with two samples or more, else inconclusive (too few
    /// samples).
    fn at_end(&mut self, window: WindowSpan) -> Judgement {
        let covered = self.covered && self.asked_at_end;
        let reason = match self.mode {
            ObserveMode::Expect if covered => None,
            ObserveMode::Expect => Some(InconclusiveReason::ObservationGap),
            ObserveMode::Always if !covered => Some(InconclusiveReason::ObservationGap),
            ObserveMode::Always if self.straddled => Some(InconclusiveReason::EdgeStraddle),
            ObserveMode::Always if self.count < 2 => Some(InconclusiveReason::TooFewSamples),
            ObserveMode::Always => None,
        };
        if let Some(reason) = reason {
            return self.judged(window, self.received(), None, Verdict::Inconclusive(reason));
        }
        let (verdict, origin) = match self.mode {
            ObserveMode::Expect => (Verdict::Fail, self.last.as_ref().map(|(_, origin)| *origin)),
            ObserveMode::Always => (Verdict::Pass, self.lowest),
        };
        let value = self.last.as_ref().map(|(value, _)| value.clone());
        let mut judged = self.judged(window, self.received(), value, verdict);
        judged.origin = origin;
        judged
    }

    /// Counts a sample that can be judged.
    fn add(&mut self, window: WindowSpan, at: TimeSpan, seen: &Observed) {
        let from = if self.count == 0 {
            window.start
        } else {
            self.last_ask
        };
        let distance = at.start.0.saturating_sub(from.0);
        if self.count == 0 {
            self.first_ask = at.start;
        }
        self.gap = self.gap.max(distance);
        self.covered &= distance <= self.period.0;
        self.asked_at_end |= at.start == window.end;
        self.last_ask = at.start;
        self.last_answer = at.end;
        self.count = self.count.saturating_add(1);
        self.last = Some((seen.value.clone(), seen.origin));
        self.lowest = match self.lowest {
            Some(lowest) if lowest.rank() <= seen.origin.rank() => Some(lowest),
            _ => Some(seen.origin),
        };
    }

    /// From the start of the first sample to the end of the last. `None` without a sample.
    fn received(&self) -> Option<TimeInterval> {
        (self.count > 0).then_some(TimeInterval {
            earliest: Some(self.first_ask),
            latest: self.last_answer,
        })
    }

    /// The line judged now, by the samples so far. The value and the origin are the caller's.
    fn judged(
        &mut self,
        window: WindowSpan,
        evidence: Option<TimeInterval>,
        value: Option<Value>,
        verdict: Verdict,
    ) -> Judgement {
        self.decided = true;
        Judgement {
            window: Some(window.span()),
            evidence,
            value,
            origin: None,
            samples: self.count,
            gap: (self.count > 0).then_some(self.gap),
            verdict,
        }
    }

    /// The line judged by one sample: its interval is the evidence, its value and origin are
    /// the line's.
    fn judged_by(
        &mut self,
        window: WindowSpan,
        (evidence, value, origin): (TimeInterval, Value, Origin),
        verdict: Verdict,
    ) -> Judgement {
        let mut judged = self.judged(window, Some(evidence), Some(value), verdict);
        judged.origin = Some(origin);
        judged
    }
}

/// The sample instant after `instant` of a line with poll period `period` in a window that
/// ends at `end`: the next multiple of the period, or `end` when that is not before `end`.
/// `None` after `end`. A period of zero gives no instant between `d` and `end`.
fn following(instant: Nanos, end: Nanos, period: Nanos) -> Option<Nanos> {
    if instant >= end {
        return None;
    }
    if period.0 == 0 {
        return Some(end);
    }
    Some(Nanos(instant.0.saturating_add(period.0).min(end.0)))
}

/// The end state of one channel (the table of section 5.7). The state comes from the confirm
/// read, never from what the adapter said: a read that can be used (`done`, the declared origin,
/// the field present, a value that can be held against the condition) gives confirmed or failed.
/// Otherwise the channel is commanded (unconfirmed) when the safe request ended `done` and the
/// adapter said it commanded the channel, and unknown in every other case.
pub(crate) fn end_state(
    confirm: &Observation,
    declared: Origin,
    read: &CallReply,
    safe_done: bool,
    commanded: Option<bool>,
) -> EndState {
    let usable = field(read, &confirm.field).filter(|seen| seen.origin == declared);
    match usable.map(|seen| holds(&confirm.test, &seen.value)) {
        Some(Holds::Yes) => EndState::Confirmed,
        Some(Holds::No) => EndState::Failed,
        Some(Holds::Incomparable) | None => unconfirmed(safe_done, commanded),
    }
}

/// The end state of a channel whose confirm read cannot be used, or has no answer because the
/// port was lost: commanded (unconfirmed) when the safe request ended `done` and the adapter
/// said it commanded the channel, unknown otherwise.
pub(crate) fn unconfirmed(safe_done: bool, commanded: Option<bool>) -> EndState {
    if safe_done && commanded == Some(true) {
        EndState::Commanded
    } else {
        EndState::Unknown
    }
}
