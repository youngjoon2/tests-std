//! Judging: a condition against a value, the one read of an `expect` outside a window, the
//! samples of a polled judging line (a line of a window, a `watch`, a `wait until`, a `let` in
//! a window), and the end state of a channel (description document, sections 5.3, 5.4, 5.7,
//! 16.5, 16.7, 16.8 and 16.12).
//!
//! Judging uses the engine clock only: the interval of a sample is the exchange interval of its
//! read. The times an adapter reported with a value are recorded and never looked at here.

use std::cmp::Ordering;

use hbs_record::{EndState, Mode, VerdictEvent, VerdictNote};
use hbs_schema::{
    ClockName, InconclusiveReason, Name, Nanos, NotEvaluatedReason, Origin, StepRef, TimeInterval,
    TimeSpan, Tolerance, Value, Verdict,
};
use hbs_script::CompareOp;

use crate::port::{CallReply, Observed};
use crate::value::Test;

/// Whether a value meets a test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holds {
    Yes,
    No,
    /// The value cannot be held against the operands: not the same kind of value, quantities
    /// of different dimensions, or an order or a range on words or on truth values. The engine
    /// reads no meaning from a word: words, like truth values, are only equal or not.
    Incomparable,
}

/// What a judging line records, without its step and mode (the tables of sections 5.4 and
/// 16.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Judgement {
    pub(crate) window: Option<TimeSpan>,
    pub(crate) evidence: Option<TimeInterval>,
    pub(crate) value: Option<Value>,
    pub(crate) origin: Option<Origin>,
    pub(crate) samples: u32,
    pub(crate) gap: Option<u64>,
    pub(crate) verdict: Verdict,
    /// The length of `for D`, on every line of an observer that has one and was judged.
    pub(crate) hold: Option<u64>,
    /// The watermark on the run clock when the line was decided: event lines only (16.13).
    pub(crate) through: Option<Nanos>,
    pub(crate) notes: Vec<VerdictNote>,
}

impl Judgement {
    pub(crate) fn bare(verdict: Verdict) -> Judgement {
        Judgement {
            window: None,
            evidence: None,
            value: None,
            origin: None,
            samples: 0,
            gap: None,
            verdict,
            hold: None,
            through: None,
            notes: Vec::new(),
        }
    }

    /// An error without evidence: a line whose read did not end `done`, or that holds a name
    /// whose `let` erred (X3).
    pub(crate) fn bare_error() -> Judgement {
        Judgement::bare(Verdict::Error)
    }

    /// The line of a judging line that does not run.
    pub(crate) fn not_evaluated(reason: NotEvaluatedReason) -> Judgement {
        Judgement::bare(Verdict::NotEvaluated(reason))
    }

    /// The verdict line. It names the clock exactly when it holds a time.
    pub(crate) fn into_event(self, step: StepRef, mode: Mode, clock: ClockName) -> VerdictEvent {
        let timed = self.window.is_some() || self.evidence.is_some();
        VerdictEvent {
            unrun: None,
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
            hold: self.hold,
            // A watermark is a member of event lines only; no polled line has one.
            through: self.through,
            notes: self.notes,
        }
    }
}

/// Whether `value` meets `test`. Quantities are compared by number with `Quantity::compare`,
/// which converts the unit, and integers by number, both by order and equality; a range holds
/// both its ends; a tolerance holds the ends `hbs_schema::Tolerance` gives. Words and truth
/// values are only equal or not. A text contains a text or matches a pattern of `*` and `?`
/// anchored at both ends (design 6.4).
pub(crate) fn holds(test: &Test, value: &Value) -> Holds {
    match test {
        Test::Compare { op, value: operand } => compare(*op, value, operand),
        Test::InRange { low, high } => within(value, low, high),
        Test::Near {
            op,
            center,
            tolerance,
        } => {
            let (Value::Quantity(center), Value::Quantity(tolerance)) = (center, tolerance) else {
                return Holds::Incomparable;
            };
            let bounds = Tolerance {
                center: center.clone(),
                tolerance: tolerance.clone(),
            }
            .bounds();
            let Ok((low, high)) = bounds else {
                return Holds::Incomparable;
            };
            let inside = within(value, &Value::Quantity(low), &Value::Quantity(high));
            match (op, inside) {
                (_, Holds::Incomparable) => Holds::Incomparable,
                (CompareOp::Eq, inside) => inside,
                (CompareOp::Ne, Holds::Yes) => Holds::No,
                (CompareOp::Ne, _) => Holds::Yes,
                _ => Holds::Incomparable,
            }
        }
        Test::Contains(operand) => match (value, operand) {
            (Value::Text(text), Value::Text(part)) => answer(text.contains(part.as_str())),
            _ => Holds::Incomparable,
        },
        Test::Matches(operand) => match (value, operand) {
            (Value::Text(text), Value::Text(pattern)) => answer(wildcard(pattern, text)),
            _ => Holds::Incomparable,
        },
        // "It happens" is a test of an event; a level value is no event.
        Test::Occurs => Holds::Incomparable,
    }
}

fn within(value: &Value, low: &Value, high: &Value) -> Holds {
    match (order(value, low), order(value, high)) {
        (Some(from_low), Some(to_high)) => {
            answer(from_low != Ordering::Less && to_high != Ordering::Greater)
        }
        _ => Holds::Incomparable,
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
        (Value::Text(value), Value::Text(operand)) => value == operand,
        (Value::Bytes(value), Value::Bytes(operand)) => value == operand,
        (Value::Address(value), Value::Address(operand)) => value == operand,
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

/// Whether `text` matches `pattern`: `*` is any run of characters, `?` one character, every
/// other character itself, anchored at both ends. Iterative, with one place to come back to.
fn wildcard(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let mut back: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some('*') => {
                back = Some((p, t));
                p += 1;
            }
            Some(&wanted) if wanted == '?' || wanted == text[t] => {
                p += 1;
                t += 1;
            }
            _ => match back {
                Some((star, from)) => {
                    p = star + 1;
                    t = from + 1;
                    back = Some((star, from + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|rest| *rest == '*')
}

/// The value of `field` in a `done` answer. `None` when the read did not end `done` or the
/// answer has no such field.
pub(crate) fn field<'r>(reply: &'r CallReply, field: &Name) -> Option<&'r Observed> {
    match reply {
        CallReply::Done { values } => values.iter().find(|value| value.name == *field),
        _ => None,
    }
}

/// Whether a value is a word its field declares "not known" (L5).
pub(crate) fn not_known(value: &Value, words: &[Name]) -> bool {
    matches!(value, Value::Word(word) if words.contains(word))
}

pub(crate) fn interval(span: TimeSpan) -> TimeInterval {
    TimeInterval {
        earliest: Some(span.start),
        latest: span.end,
    }
}

/// What a polled line holds a sample against: the field it reads, the words of that field
/// that mean "not known", the test with its operands resolved, and the origin of a weak
/// operand (X3) when one is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Against<'a> {
    pub(crate) field: &'a Name,
    pub(crate) not_known: &'a [Name],
    pub(crate) test: &'a Test,
    pub(crate) weak_operand: Option<Origin>,
}

/// The one read of an `expect` outside a window, judged at once (design 6.6).
///
/// A read that did not end `done`, a missing field and a value that cannot be held against the
/// test are an error without evidence. A weak origin, a "not known" word (L5) and an operand
/// from a weak `let` (X3) are inconclusive. Otherwise the read is the evidence: one sample, no
/// gap.
pub(crate) fn check(against: Against<'_>, reply: &CallReply, at: TimeSpan) -> Judgement {
    let error = Judgement::bare(Verdict::Error);
    let Some(seen) = field(reply, against.field) else {
        return error;
    };
    let weak = if seen.origin.is_weak() || not_known(&seen.value, against.not_known) {
        Some(seen.origin)
    } else {
        against.weak_operand
    };
    if let Some(origin) = weak {
        return Judgement {
            evidence: Some(interval(at)),
            origin: Some(origin),
            samples: 1,
            verdict: Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            ..error
        };
    }
    let verdict = match holds(against.test, &seen.value) {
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

/// The judging interval of a polled line, `[js, je]` (sections 5.3 and 16.4): `[s, d + T]`,
/// `[d + D, d + T]` for a delayed window, `[start, start + D]` for a `wait until`, and from
/// the arming instant on for a `watch` (its end is the instant it is disarmed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) start: Nanos,
    pub(crate) end: Nanos,
}

impl Span {
    pub(crate) fn span(self) -> TimeSpan {
        TimeSpan {
            start: self.start,
            end: self.end,
        }
    }
}

/// How a polled line judges its samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `expect` in a window, and a `wait until` (whose first holding sample proceeds).
    Expect,
    /// `expect C for D` (L2), with `D` in ns.
    Hold(u64),
    /// `always`, `watch always`.
    Always,
    /// `never`, `watch never` (L1): `always` of the negated condition.
    Never,
    /// `let` in a window (X2): the first sample inside gives the value.
    Let,
}

/// A value a `let` in a window got: the sample's value, origin and interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Valued {
    pub(crate) value: Value,
    pub(crate) origin: Origin,
    pub(crate) evidence: TimeInterval,
    pub(crate) not_known: bool,
}

/// What a sample did to its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Sampled {
    /// The line is still open.
    Open,
    /// The line is judged: its verdict line.
    Judged(Judgement),
    /// A `let` got its value; it writes no verdict line.
    Valued(Valued),
}

/// The current run of holding samples of a `for D` line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HoldRun {
    first_ask: Nanos,
    count: u32,
}

/// One polled judging line (sections 5.3, 16.5, 16.7, 16.8): its sample instants and what its
/// samples showed so far.
///
/// The sample instants of a line are its first instant (`d`, or `d + D` for a delayed window,
/// the arming instant of a watch, the start of a `wait until`), then every poll period `p`
/// before `je`, and `je`. A sample is the read asked at one of them; its interval is the
/// exchange interval of the read.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    kind: Kind,
    period: Nanos,
    span: Span,
    /// The next sample instant. `None` once the instant `je` was sampled.
    next: Option<Nanos>,
    decided: bool,
    /// The samples so far: their number, the first ask, the last ask and answer.
    count: u32,
    first_ask: Nanos,
    last_ask: Nanos,
    last_answer: Nanos,
    /// The longest distance from `js` to the first ask and between two asks.
    gap: u64,
    /// No distance so far is longer than the poll period.
    covered: bool,
    /// A sample was asked exactly at `je`.
    asked_at_end: bool,
    /// An `always` (or `never`) sample that met the line lies across `je`.
    straddled: bool,
    last: Option<(Value, Origin)>,
    lowest: Option<Origin>,
    run: Option<HoldRun>,
    /// A `for D` run of one sample inside the window spanned `D`: one sample is no pass (L2,
    /// design 6.5 "그 길이를 덮는 표본이 둘 이상").
    lone: bool,
    notes: Vec<VerdictNote>,
}

impl Line {
    /// A line judged over `span` whose first sample is at `first`, polled every `period`.
    pub(crate) fn new(kind: Kind, period: Nanos, span: Span, first: Nanos) -> Line {
        Line {
            kind,
            period,
            span,
            next: Some(first),
            decided: false,
            count: 0,
            first_ask: first,
            last_ask: first,
            last_answer: first,
            gap: 0,
            covered: true,
            asked_at_end: false,
            straddled: false,
            last: None,
            lowest: None,
            run: None,
            lone: false,
            notes: Vec::new(),
        }
    }

    /// The notes a pass of this line carries (E7: `stimulus_unconfirmed` on a passing `never`).
    pub(crate) fn with_notes(mut self, notes: Vec<VerdictNote>) -> Line {
        self.notes = notes;
        self
    }

    /// The next instant at which this line is sampled. `None` when it is judged.
    pub(crate) fn next(&self) -> Option<Nanos> {
        if self.decided { None } else { self.next }
    }

    /// Whether the line is judged.
    pub(crate) fn decided(&self) -> bool {
        self.decided
    }

    pub(crate) fn pause(&mut self) -> Option<Judgement> {
        (!self.decided).then(|| {
            self.judged(
                None,
                None,
                Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
            )
        })
    }

    /// The judging interval.
    pub(crate) fn span(&self) -> Span {
        self.span
    }

    /// Ends an open-ended line (a watch) at `end`: the instant `end` is its last sample
    /// instant, unless a sample was already asked exactly then. Gives the judgement when no
    /// sample is left to read.
    pub(crate) fn close(&mut self, end: Nanos) -> Option<Judgement> {
        self.span.end = end;
        if self.count > 0 && self.last_ask == end {
            self.asked_at_end = true;
            self.next = None;
            return Some(self.at_end());
        }
        self.next = Some(end);
        None
    }

    /// The read for the sample instant `instant` was refused by the guard: the line errs there
    /// (section 16.11 "읽기의 거부", the order of samples of section 5.3, rule 1).
    pub(crate) fn refused(&mut self, instant: Nanos) -> Judgement {
        self.next = following(instant, self.span.end, self.period);
        self.judged(self.received(), None, Verdict::Error)
    }

    /// The answer to the read asked for the sample instant `instant`. Gives what the sample
    /// decided: the verdict line, the value of a `let`, or nothing yet.
    pub(crate) fn sample(
        &mut self,
        instant: Nanos,
        against: Against<'_>,
        reply: &CallReply,
        at: TimeSpan,
    ) -> Sampled {
        let span = self.span;
        self.next = following(instant, span.end, self.period);
        let Some(seen) = field(reply, against.field) else {
            return Sampled::Judged(self.judged(self.received(), None, Verdict::Error));
        };
        let unknown = not_known(&seen.value, against.not_known);
        let inside = at.start >= span.start && at.end <= span.end;
        let straddles = at.start <= span.end && span.end < at.end;
        if self.kind == Kind::Let {
            self.add(at, seen);
            if inside {
                self.decided = true;
                return Sampled::Valued(Valued {
                    value: seen.value.clone(),
                    origin: seen.origin,
                    evidence: interval(at),
                    not_known: unknown,
                });
            }
            if straddles {
                let straddle = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
                return Sampled::Judged(self.judged(self.received(), None, straddle));
            }
            return self.after();
        }
        let weak = if seen.origin.is_weak() || unknown {
            Some(seen.origin)
        } else {
            against.weak_operand
        };
        if let Some(origin) = weak {
            self.add(at, seen);
            let verdict = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
            let mut judged = self.judged(self.received(), None, verdict);
            judged.origin = Some(origin);
            return Sampled::Judged(judged);
        }
        let met = match holds(against.test, &seen.value) {
            Holds::Yes => true,
            Holds::No => false,
            Holds::Incomparable => {
                return Sampled::Judged(self.judged(self.received(), None, Verdict::Error));
            }
        };
        let previous_ask = self.last_ask;
        let had = self.count;
        self.add(at, seen);
        let here = (interval(at), seen.value.clone(), seen.origin);
        let straddle = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
        match (self.kind, met) {
            (Kind::Expect, true) if inside => {
                return Sampled::Judged(self.judged_by(here, Verdict::Pass));
            }
            (Kind::Expect, true) if straddles => {
                return Sampled::Judged(self.judged(self.received(), None, straddle));
            }
            (Kind::Always, false) | (Kind::Never, true) if inside => {
                return Sampled::Judged(self.judged_by(here, Verdict::Fail));
            }
            (Kind::Always, false) | (Kind::Never, true) if straddles => {
                return Sampled::Judged(self.judged(self.received(), None, straddle));
            }
            (Kind::Always, true) | (Kind::Never, false) if straddles => self.straddled = true,
            (Kind::Hold(length), true) => {
                let joins = self.run.is_some()
                    && had > 0
                    && at.start.0.saturating_sub(previous_ask.0) <= self.period.0;
                let run = match self.run {
                    Some(run) if joins => HoldRun {
                        first_ask: run.first_ask,
                        count: run.count.saturating_add(1),
                    },
                    _ => HoldRun {
                        first_ask: at.start,
                        count: 1,
                    },
                };
                self.run = Some(run);
                let long = at.end.0.saturating_sub(run.first_ask.0) >= length;
                if long && inside && run.count < 2 {
                    // One sample whose exchange spans `D` is no pass: the next one may join it.
                    self.lone = true;
                } else if long && inside {
                    let evidence = TimeInterval {
                        earliest: Some(run.first_ask),
                        latest: at.end,
                    };
                    let mut judged =
                        self.judged(Some(evidence), Some(seen.value.clone()), Verdict::Pass);
                    judged.origin = Some(seen.origin);
                    return Sampled::Judged(judged);
                }
                if long && straddles {
                    return Sampled::Judged(self.judged(self.received(), None, straddle));
                }
            }
            (Kind::Hold(_), false) => self.run = None,
            _ => {}
        }
        self.after()
    }

    /// After a sample that decided nothing: the end of the line when it was the sample of
    /// `je`.
    fn after(&mut self) -> Sampled {
        if self.next.is_none() {
            return Sampled::Judged(self.at_end());
        }
        Sampled::Open
    }

    /// The line after its sample of `je`, still open.
    ///
    /// `expect` and `let`: a fail when the coverage is complete, else inconclusive
    /// (observation gap). `for D`: inconclusive (observation gap) when the coverage is not
    /// complete, inconclusive (too few samples) when a run of one sample spanned `D` or the run
    /// that reaches `je` is one sample and `D` is shorter than the poll period, else a fail.
    /// `always` and `never`: inconclusive when the coverage is not complete (observation gap,
    /// before everything else) or when a sample that met the line lies across `je` (it is no
    /// evidence for a pass); then a pass with two samples or more, else inconclusive (too few
    /// samples).
    fn at_end(&mut self) -> Judgement {
        let covered = self.covered && self.asked_at_end;
        let reason = match self.kind {
            Kind::Expect | Kind::Let if covered => None,
            Kind::Expect | Kind::Let => Some(InconclusiveReason::ObservationGap),
            Kind::Hold(_) if !covered => Some(InconclusiveReason::ObservationGap),
            Kind::Hold(_) if self.lone => Some(InconclusiveReason::TooFewSamples),
            Kind::Hold(length) => match self.run {
                Some(run)
                    if run.count == 1
                        && length < self.period.0
                        && self.last_ask == run.first_ask =>
                {
                    Some(InconclusiveReason::TooFewSamples)
                }
                _ => None,
            },
            Kind::Always | Kind::Never if !covered => Some(InconclusiveReason::ObservationGap),
            Kind::Always | Kind::Never if self.straddled => Some(InconclusiveReason::EdgeStraddle),
            Kind::Always | Kind::Never if self.count < 2 => Some(InconclusiveReason::TooFewSamples),
            Kind::Always | Kind::Never => None,
        };
        if let Some(reason) = reason {
            return self.judged(self.received(), None, Verdict::Inconclusive(reason));
        }
        let (verdict, origin) = match self.kind {
            Kind::Expect | Kind::Hold(_) => {
                (Verdict::Fail, self.last.as_ref().map(|(_, origin)| *origin))
            }
            Kind::Let => (Verdict::Fail, None),
            Kind::Always | Kind::Never => (Verdict::Pass, self.lowest),
        };
        if self.kind == Kind::Let {
            return self.judged(None, None, verdict);
        }
        let value = self.last.as_ref().map(|(value, _)| value.clone());
        let mut judged = self.judged(self.received(), value, verdict);
        judged.origin = origin;
        judged
    }

    /// Counts a sample that can be judged.
    fn add(&mut self, at: TimeSpan, seen: &Observed) {
        let from = if self.count == 0 {
            self.span.start
        } else {
            self.last_ask
        };
        let distance = at.start.0.saturating_sub(from.0);
        if self.count == 0 {
            self.first_ask = at.start;
        }
        self.gap = self.gap.max(distance);
        self.covered &= distance <= self.period.0;
        self.asked_at_end |= at.start == self.span.end;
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
        evidence: Option<TimeInterval>,
        value: Option<Value>,
        verdict: Verdict,
    ) -> Judgement {
        self.decided = true;
        // A watch judged before it is disarmed ends its window at the sample that judged it
        // (16.13: [arming, the violation]).
        if self.span.end == Nanos(u64::MAX) {
            self.span.end = self.last_answer;
        }
        let hold = match self.kind {
            Kind::Hold(length) => Some(length),
            _ => None,
        };
        let notes = if verdict == Verdict::Pass {
            self.notes.clone()
        } else {
            Vec::new()
        };
        Judgement {
            window: Some(self.span.span()),
            evidence,
            value,
            origin: None,
            samples: self.count,
            gap: (self.count > 0).then_some(self.gap),
            verdict,
            hold,
            through: None,
            notes,
        }
    }

    /// The line judged by one sample: its interval is the evidence, its value and origin are
    /// the line's.
    fn judged_by(
        &mut self,
        (evidence, value, origin): (TimeInterval, Value, Origin),
        verdict: Verdict,
    ) -> Judgement {
        let mut judged = self.judged(Some(evidence), Some(value), verdict);
        judged.origin = Some(origin);
        judged
    }
}

/// The sample instant after `instant` of a line with poll period `period` that ends at `end`:
/// the next multiple of the period, or `end` when that is not before `end`. `None` after
/// `end`. A period of zero gives no instant between the first and `end`.
fn following(instant: Nanos, end: Nanos, period: Nanos) -> Option<Nanos> {
    if instant >= end {
        return None;
    }
    if period.0 == 0 {
        return Some(end);
    }
    Some(Nanos(instant.0.saturating_add(period.0).min(end.0)))
}

/// The end state of one channel (the tables of sections 5.7 and 16.12). The state comes from
/// the confirm read, never from what the adapter said: a read that can be used (`done`, the
/// declared origin, the field present, a value that is no "not known" word and can be held
/// against the condition) gives confirmed or failed. Otherwise the channel is commanded
/// (unconfirmed) when the safe request ended `done` and the adapter said it commanded the
/// channel, and unknown in every other case.
pub(crate) fn end_state(
    against: Against<'_>,
    declared: Origin,
    read: &CallReply,
    safe_done: bool,
    commanded: Option<bool>,
) -> EndState {
    let usable = field(read, against.field)
        .filter(|seen| seen.origin == declared && !not_known(&seen.value, against.not_known));
    match usable.map(|seen| holds(against.test, &seen.value)) {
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

/// The end state of a channel two parts of whose safing are judged apart: a failure read on
/// either part stays a failure, and otherwise the less certain part decides (confirmed, then
/// commanded, then unknown). A release the confirm read does not read is never confirmed by
/// the read of the position (section 17.14, FR-FNA-7).
pub(crate) fn weaker(a: EndState, b: EndState) -> EndState {
    let rank = |state: EndState| match state {
        EndState::Failed => 0,
        EndState::Unknown => 1,
        EndState::Commanded => 2,
        EndState::Confirmed => 3,
    };
    if rank(a) <= rank(b) { a } else { b }
}

/// The record mode of a polled line in a window.
pub(crate) fn window_mode(mode: hbs_plan::ObserveMode) -> Mode {
    match mode {
        hbs_plan::ObserveMode::Expect => Mode::Expect,
        hbs_plan::ObserveMode::Always => Mode::Always,
        hbs_plan::ObserveMode::Never => Mode::Never,
    }
}
