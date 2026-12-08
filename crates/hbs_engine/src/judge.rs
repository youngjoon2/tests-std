//! Judging: a condition against a value, the one read of an `expect` outside a window, the
//! samples of a polled judging line (a line of a window, a `watch`, a `wait until`, a `let` in
//! a window), and the end state of a channel (description document, sections 5.3, 5.4, 5.7,
//! 16.5, 16.7, 16.8 and 16.12).
//!
//! Judging uses the engine clock only: the interval of a sample is the exchange interval of its
//! read. The times an adapter reported with a value are recorded and never looked at here.

use std::cmp::Ordering;

use hbs_record::version5::ComputedInput;
use hbs_record::version7::Basis;
use hbs_record::{EndState, Mode, VerdictEvent, VerdictNote};
use hbs_schema::{
    ClockName, InconclusiveReason, Name, Nanos, NotEvaluatedReason, Origin, StepRef, TimeInterval,
    TimeSpan, Tolerance, Value, Verdict,
};
use hbs_script::CompareOp;

use crate::port::{CallReply, Observed};
use crate::resources::Received;
use crate::value::{Computed, Test};

/// Why a condition is neither true nor false, and the origin its line shows: a weak origin or a
/// "not known" word (L5), of the sample or of an operand (X3); or an aggregate reading whose
/// basis lost samples or does not cover its window (`hbs_engine.md`, "P3-C2").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ground {
    pub(crate) origin: Origin,
    pub(crate) reason: InconclusiveReason,
}

impl Ground {
    pub(crate) fn weak(origin: Origin) -> Ground {
        Ground {
            origin,
            reason: InconclusiveReason::WeakOrigin,
        }
    }

    pub(crate) fn lost(origin: Origin) -> Ground {
        Ground {
            origin,
            reason: InconclusiveReason::SamplesLost,
        }
    }

    pub(crate) fn verdict(self) -> Verdict {
        Verdict::Inconclusive(self.reason)
    }
}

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
    /// The inputs of the computed value the line judged (ADR 0059): present exactly when
    /// `origin` is [`Origin::Computed`].
    pub(crate) computed_from: Option<Vec<ComputedInput>>,
    pub(crate) samples: u32,
    pub(crate) gap: Option<u64>,
    pub(crate) verdict: Verdict,
    /// The length of `for D`, on every line of an observer that has one and was judged.
    pub(crate) hold: Option<u64>,
    /// The watermark on the run clock when the line was decided: event lines only (16.13).
    pub(crate) through: Option<Nanos>,
    pub(crate) notes: Vec<VerdictNote>,
    /// The place of a line of an ordered expectation, from 1 (record version 6, ADR 0067).
    pub(crate) ordinal: Option<u32>,
    /// How late an end read's request came after its slot's nominal end (record version 6).
    pub(crate) read_late: Option<u64>,
    /// What the aggregate reading's sample that decided the line stands on (record version 7).
    pub(crate) basis: Option<Basis>,
}

impl Judgement {
    pub(crate) fn bare(verdict: Verdict) -> Judgement {
        Judgement {
            window: None,
            evidence: None,
            value: None,
            origin: None,
            computed_from: None,
            samples: 0,
            gap: None,
            verdict,
            hold: None,
            through: None,
            notes: Vec::new(),
            ordinal: None,
            read_late: None,
            basis: None,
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
            ordinal: self.ordinal,
            window: self.window,
            evidence: self.evidence,
            clock: timed.then_some(clock),
            value: self.value.map(Into::into),
            origin: self.origin,
            computed_from: self.computed_from,
            samples: self.samples,
            gap: self.gap,
            read_late: self.read_late,
            verdict: self.verdict,
            hold: self.hold,
            // A watermark is a member of event lines only; no polled line has one.
            through: self.through,
            notes: self.notes,
            basis: self.basis,
        }
    }
}

/// Whether `value` meets `test`. Quantities are compared by number with `Quantity::compare`,
/// which converts the unit, integers and addresses by number, all by order and equality; a
/// range holds both its ends; a tolerance holds the ends `hbs_schema::Tolerance` gives. Words
/// and truth values are only equal or not. A text contains a text or matches a pattern of `*`
/// and `?` anchored at both ends, and bytes contain a run of bytes (design 6.4).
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
            // Bytes contain bytes when the operand is a run of them in order (design 6.4, FR
            // judgment D-5); every run of bytes contains the empty one.
            (Value::Bytes(bytes), Value::Bytes(part)) => answer(
                part.is_empty() || bytes.windows(part.len()).any(|run| run == part.as_slice()),
            ),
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
/// (`Quantity::compare`), two integers, or two addresses by their number (FR judgment D-5).
/// `None` for every other pair.
fn order(value: &Value, operand: &Value) -> Option<Ordering> {
    match (value, operand) {
        (Value::Quantity(value), Value::Quantity(operand)) => value.compare(operand).ok(),
        (Value::Int(value), Value::Int(operand)) => Some(value.cmp(operand)),
        (Value::Address(value), Value::Address(operand)) => Some(value.cmp(operand)),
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
    reply.values()?.iter().find(|value| value.name == *field)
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
/// that mean "not known", the test with its operands resolved, and the ground of an operand that
/// makes the condition neither true nor false (X3) when one does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Against<'a> {
    pub(crate) field: &'a Name,
    pub(crate) not_known: &'a [Name],
    pub(crate) test: &'a Test,
    pub(crate) weak_operand: Option<Ground>,
}

impl Against<'_> {
    /// Why the sample `seen` of the answer `received` is neither true nor false.
    fn ground(&self, received: &Received, seen: &Observed) -> Option<Ground> {
        if received.lost {
            Some(Ground::lost(seen.origin))
        } else if seen.origin.is_weak() || not_known(&seen.value, self.not_known) {
            Some(Ground::weak(seen.origin))
        } else {
            self.weak_operand
        }
    }
}

/// The one read of a line outside a window whose answer does not hold the field the line reads:
/// an aggregate that has no value for it is inconclusive ([`Received::missing`]), without a value;
/// any other answer is an error without evidence.
pub(crate) fn no_value(received: &Received, at: TimeSpan) -> Judgement {
    let error = Judgement::bare(Verdict::Error);
    match received.missing() {
        Some(reason) => Judgement {
            evidence: Some(interval(at)),
            samples: 1,
            verdict: Verdict::Inconclusive(reason),
            basis: received.basis(),
            ..error
        },
        None => error,
    }
}

/// The one read of an `expect` outside a window, judged at once (design 6.6).
///
/// A read that did not end `done`, a missing field and a value that cannot be held against the
/// test are an error without evidence. A weak origin, a "not known" word (L5) and an operand
/// from a weak `let` (X3) are inconclusive, and so is an aggregate that lost samples, which
/// shows its value. Otherwise the read is the evidence: one sample, no gap.
pub(crate) fn check(against: Against<'_>, received: &Received, at: TimeSpan) -> Judgement {
    let error = Judgement::bare(Verdict::Error);
    let Some(seen) = field(&received.reply, against.field) else {
        return no_value(received, at);
    };
    if let Some(ground) = against.ground(received, seen) {
        return Judgement {
            evidence: Some(interval(at)),
            value: received.lost.then(|| seen.value.clone()),
            origin: Some(ground.origin),
            samples: 1,
            verdict: ground.verdict(),
            basis: received.basis(),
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
        basis: received.basis(),
        ..error
    }
}

/// A computed value held against a test at once (ADR 0059, `hbs_engine.md`, "계산 코드
/// 명령"): the value of a computed command's output or of a name that holds one, with the
/// inputs it rests on. It has no device time: the line has no window, no evidence and no clock,
/// and one sample. When an input it rests on is weak (a weak origin, or a value its field
/// declares "not known", L5) the condition is neither true nor false: 판정 불가(약한 근거)
/// without a value, with the origin `computed` and its inputs; 판정 불가(표본 잃음) when it rests
/// on an aggregate that lost samples. An operand of
/// the test from a weak `let` (X3) is inconclusive with that operand's origin, as for any value.
/// A value the test cannot hold against is an error without evidence.
pub(crate) fn computed(
    value: &Value,
    computed: &Computed,
    test: &Test,
    weak_operand: Option<Ground>,
) -> Judgement {
    let error = Judgement::bare(Verdict::Error);
    let ground = if computed.lost {
        Some(Ground::lost(Origin::Computed))
    } else if computed.inputs.iter().any(crate::value::weak_input) {
        Some(Ground::weak(Origin::Computed))
    } else {
        None
    };
    if let Some(ground) = ground {
        return Judgement {
            origin: Some(ground.origin),
            computed_from: Some(computed.inputs.clone()),
            samples: 1,
            verdict: ground.verdict(),
            ..error
        };
    }
    if let Some(ground) = weak_operand {
        return Judgement {
            origin: Some(ground.origin),
            samples: 1,
            verdict: ground.verdict(),
            ..error
        };
    }
    let verdict = match holds(test, value) {
        Holds::Yes => Verdict::Pass,
        Holds::No => Verdict::Fail,
        Holds::Incomparable => return error,
    };
    Judgement {
        value: Some(value.clone()),
        origin: Some(Origin::Computed),
        computed_from: Some(computed.inputs.clone()),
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
    /// `expect` in a window: the first holding sample inside passes.
    Expect,
    /// `wait until`: the first holding sample inside proceeds; the timeout is a fail (design
    /// 6.6, FR judgment D-2), whatever the coverage and the weak samples (D-3: they only do not
    /// end the wait).
    Until,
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
    /// An aggregate that lost samples or does not cover its window.
    pub(crate) lost: bool,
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

/// The share of its poll period by which a polled line asks its next sample early where the
/// host reaches a wait late (a bench run, a rehearsal): the next sample instant is `p - p /
/// POLL_LEAD_DIVISOR` after the instant before, so a host that answers each wait up to `p /
/// POLL_LEAD_DIVISOR` later than the one before keeps the distance between two asks within `p`
/// (`hbs_engine.md` 5.3.2, FR judgment 96 on the FX-ENG2 request 5). The rule of the distance
/// is not loosened: a later answer is a gap.
pub(crate) const POLL_LEAD_DIVISOR: u64 = 4;

/// Where a polled line places its next sample instant (`hbs_engine.md` 5.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cadence {
    /// The virtual clock of a simulated run: the host reaches every instant exactly, so the
    /// instants are the first, every poll period `p` after it before `je`, and `je` (the
    /// timetable of section 5.3).
    Timetable,
    /// A clock the host reaches late (a bench run, a rehearsal): the next instant is `p - p /
    /// POLL_LEAD_DIVISOR` after the instant before, and `je` at the latest. The instants stay
    /// on one grid from the first: lines of one window with one period and one first instant
    /// share every instant, so the reads of an instant are read together (section 5.5).
    Ahead,
}

/// The current run of holding samples of a `for D` line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HoldRun {
    first_ask: Nanos,
    count: u32,
}

/// A sample that was neither true nor false, as its line's verdict shows it: the value only of
/// an aggregate that lost samples, no origin of an aggregate that has no value for the field.
#[derive(Clone, Debug)]
struct Neither {
    reason: InconclusiveReason,
    origin: Option<Origin>,
    value: Option<Value>,
    basis: Option<Basis>,
}

impl Neither {
    fn show(self, judged: &mut Judgement) {
        judged.origin = self.origin;
        judged.value = self.value;
        judged.basis = self.basis;
    }
}

/// One polled judging line (sections 5.3, 16.5, 16.7, 16.8): its sample instants and what its
/// samples showed so far.
///
/// The sample instants of a line are its first instant (`d`, or `d + D` for a delayed window,
/// the arming instant of a watch, the start of a `wait until`), then every poll period `p`
/// before `je`, and `je`. A sample is the read asked at one of them; its interval is the
/// exchange interval of the read.
///
/// Times are not points on a bench or in a rehearsal (FR judgment D-2): a read is asked when
/// the host reports the instant reached, later than the instant, and answered later still. So
/// the rules hold for any interval, and the points of a simulated run are the special case:
///
/// - A sample is evidence for a verdict only when its interval lies inside `[js, je]`; one
///   asked at or before `je` and answered after it lies across the end.
/// - A sample asked at or after `je` shows that the time passed the end of the window (the
///   watermark of a polled line): with every distance between asks no longer than the poll
///   period, from `js` to the first ask and from the last ask before `je` to `je`, the coverage
///   is complete. On a simulated run that sample is the one asked exactly at `je`.
/// - The line ends with the first sample asked at or after `je`.
/// - Where the host reaches a wait late, the next sample is asked early ([`Cadence::Ahead`]).
#[derive(Clone, Debug)]
pub(crate) struct Line {
    kind: Kind,
    period: Nanos,
    cadence: Cadence,
    span: Span,
    /// The next sample instant. `None` once the instant `je` was sampled.
    next: Option<Nanos>,
    decided: bool,
    /// The samples so far: their number, the first ask, the last ask and answer.
    count: u32,
    first_ask: Nanos,
    last_ask: Nanos,
    last_answer: Nanos,
    /// The longest distance from `js` to the first ask, between two asks, and from the last ask
    /// before `je` to `je`.
    gap: u64,
    /// No distance so far is longer than the poll period.
    covered: bool,
    /// A sample was asked at or after `je`: the time passed the end of the window.
    reached_end: bool,
    /// The samples whose interval lies inside `[js, je]`: their number, the first ask, the
    /// last answer, the last value and the lowest origin (the evidence of a pass that rests on
    /// all of them: `always`, `never`).
    inside: u32,
    inside_first: Nanos,
    inside_last: Nanos,
    inside_value: Option<(Value, Option<Basis>)>,
    inside_lowest: Option<Origin>,
    /// The last sample inside that was neither true nor false (a weak origin, a "not known"
    /// word, an operand on a weak ground, an aggregate that lost samples or has no value for the
    /// field): it did not end an `expect`, a `wait until` (FR judgment D-3) or a `let`.
    weak: Option<Neither>,
    /// The last sample: its value and origin, when it has one, and its basis.
    last: (Option<(Value, Origin)>, Option<Basis>),
    run: Option<HoldRun>,
    /// A `for D` run of one sample inside the window spanned `D`: one sample is no pass (L2,
    /// design 6.5 "그 길이를 덮는 표본이 둘 이상").
    lone: bool,
    notes: Vec<VerdictNote>,
}

impl Line {
    /// A line judged over `span` whose first sample is at `first`, polled every `period` and
    /// placing its later samples by `cadence`.
    pub(crate) fn new(
        kind: Kind,
        period: Nanos,
        cadence: Cadence,
        span: Span,
        first: Nanos,
    ) -> Line {
        Line {
            kind,
            period,
            cadence,
            span,
            next: Some(first),
            decided: false,
            count: 0,
            first_ask: first,
            last_ask: first,
            last_answer: first,
            gap: 0,
            covered: true,
            reached_end: false,
            inside: 0,
            inside_first: first,
            inside_last: first,
            inside_value: None,
            inside_lowest: None,
            weak: None,
            last: (None, None),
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

    /// What the line reads may have changed: it is sampled at `now`, before its next instant. A
    /// line whose judging interval is still to come is sampled when it starts.
    pub(crate) fn wake(&mut self, now: Nanos) {
        if now >= self.span.start
            && let Some(next) = &mut self.next
        {
            *next = (*next).min(now);
        }
    }

    /// Whether the line is judged.
    pub(crate) fn decided(&self) -> bool {
        self.decided
    }

    /// The start `js` of the line's judging interval: a watch's arming instant (FX-LIVE).
    pub(crate) fn start(&self) -> Nanos {
        self.span.start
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
    /// instant, unless a sample was already asked then. Gives the judgement when no sample is
    /// left to read.
    pub(crate) fn close(&mut self, end: Nanos) -> Option<Judgement> {
        self.span.end = end;
        if self.count > 0 && self.last_ask >= end {
            self.reached_end = true;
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
        received: &Received,
        at: TimeSpan,
    ) -> Sampled {
        let span = self.span;
        self.next = match self.cadence {
            Cadence::Timetable => following(instant, span.end, self.period),
            Cadence::Ahead => following(
                instant,
                span.end,
                Nanos(self.period.0 - self.period.0 / POLL_LEAD_DIVISOR),
            ),
        };
        if at.start >= span.end {
            // The time passed the end of the window: this is the line's last sample.
            self.next = None;
        }
        let basis = received.basis();
        let inside = at.start >= span.start && at.end <= span.end;
        let straddles = at.start <= span.end && span.end < at.end;
        let Some(seen) = field(&received.reply, against.field) else {
            let Some(reason) = received.missing() else {
                return Sampled::Judged(self.judged(self.received(), None, Verdict::Error));
            };
            self.add(at, None, basis);
            let neither = Neither {
                reason,
                origin: None,
                value: None,
                basis,
            };
            return self.undecided(neither, inside || straddles);
        };
        if self.kind == Kind::Let {
            self.add(at, Some(seen), basis);
            if inside {
                self.decided = true;
                return Sampled::Valued(Valued {
                    value: seen.value.clone(),
                    origin: seen.origin,
                    evidence: interval(at),
                    not_known: not_known(&seen.value, against.not_known),
                    lost: received.lost,
                });
            }
            if straddles {
                return Sampled::Judged(self.straddled(basis));
            }
            return self.after();
        }
        if let Some(ground) = against.ground(received, seen) {
            self.add(at, Some(seen), basis);
            let neither = Neither {
                reason: ground.reason,
                origin: Some(ground.origin),
                value: received.lost.then(|| seen.value.clone()),
                basis,
            };
            return self.undecided(neither, inside || straddles);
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
        self.add(at, Some(seen), basis);
        let here = (interval(at), seen.value.clone(), seen.origin, basis);
        match (self.kind, met) {
            (Kind::Expect | Kind::Until, true) if inside => {
                return Sampled::Judged(self.judged_by(here, Verdict::Pass));
            }
            (Kind::Expect | Kind::Until, true) if straddles => {
                return Sampled::Judged(self.straddled(basis));
            }
            (Kind::Always, false) | (Kind::Never, true) if inside => {
                return Sampled::Judged(self.judged_by(here, Verdict::Fail));
            }
            (Kind::Always, false) | (Kind::Never, true) if straddles => {
                return Sampled::Judged(self.straddled(basis));
            }
            // A sample that met an `always` or a `never` and does not lie inside the window is
            // no evidence for its pass, and no evidence against it: the pass rests on the
            // samples inside.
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
                    judged.basis = basis;
                    return Sampled::Judged(judged);
                }
                if long && straddles {
                    return Sampled::Judged(self.straddled(basis));
                }
            }
            (Kind::Hold(_), false) => self.run = None,
            _ => {}
        }
        self.after()
    }

    /// After a sample that was neither true nor false, `within` the judging interval or across
    /// its end: it does not end an `expect`, a `wait until` or a `let`, and it breaks a run of
    /// `for D` (FR judgment D-3); `always` and `never` can no longer pass, so they are
    /// inconclusive there.
    fn undecided(&mut self, neither: Neither, within: bool) -> Sampled {
        if matches!(self.kind, Kind::Always | Kind::Never) {
            let verdict = Verdict::Inconclusive(neither.reason);
            let mut judged = self.judged(self.received(), None, verdict);
            neither.show(&mut judged);
            return Sampled::Judged(judged);
        }
        if within {
            self.weak = Some(neither);
        }
        self.run = None;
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

    /// The line after its last sample (the first one asked at or after `je`), still open.
    ///
    /// `wait until`: a fail (the timeout, design 6.6, FR judgment D-2). `expect` and `let`:
    /// inconclusive (observation gap) when the coverage is not complete, inconclusive (no
    /// sample) when no sample lies inside the window, inconclusive (weak evidence) when a sample
    /// inside was neither true nor false (`expect` only, D-3), else a fail. `for D`: the same
    /// gap, then inconclusive (too few samples) when a run of one sample spanned `D` or the run
    /// that reaches `je` is one sample and `D` is shorter than the poll period, then no sample
    /// and weak evidence, else a fail. `always` and `never`: inconclusive when the coverage is
    /// not complete (observation gap, before everything else), then a pass with two samples or
    /// more inside the window, else inconclusive (too few samples).
    fn at_end(&mut self) -> Judgement {
        let covered = self.covered && self.reached_end;
        let weak = self.weak.as_ref().map(|weak| weak.reason);
        let none_inside = (self.inside == 0).then_some(InconclusiveReason::NoSample);
        let reason = match self.kind {
            Kind::Until => None,
            Kind::Expect | Kind::Let | Kind::Hold(_) if !covered => {
                Some(InconclusiveReason::ObservationGap)
            }
            Kind::Let | Kind::Expect => none_inside.or(weak),
            Kind::Hold(_) if self.lone => Some(InconclusiveReason::TooFewSamples),
            Kind::Hold(length) => match self.run {
                Some(run)
                    if run.count == 1
                        && length < self.period.0
                        && self.last_ask == run.first_ask =>
                {
                    Some(InconclusiveReason::TooFewSamples)
                }
                _ => none_inside.or(weak),
            },
            Kind::Always | Kind::Never if !covered => Some(InconclusiveReason::ObservationGap),
            Kind::Always | Kind::Never if self.inside < 2 => {
                Some(InconclusiveReason::TooFewSamples)
            }
            Kind::Always | Kind::Never => None,
        };
        if let Some(reason) = reason {
            let mut judged = self.judged(self.received(), None, Verdict::Inconclusive(reason));
            if let Some(neither) = self.weak.take().filter(|weak| weak.reason == reason) {
                neither.show(&mut judged);
            }
            return judged;
        }
        match self.kind {
            Kind::Let => self.judged(None, None, Verdict::Fail),
            Kind::Always | Kind::Never => {
                // The pass rests on the samples inside the window, and on them only.
                let evidence = TimeInterval {
                    earliest: Some(self.inside_first),
                    latest: self.inside_last,
                };
                let (value, basis) = match self.inside_value.clone() {
                    Some((value, basis)) => (Some(value), basis),
                    None => (None, None),
                };
                let mut judged = self.judged(Some(evidence), value, Verdict::Pass);
                judged.samples = self.inside;
                judged.origin = self.inside_lowest;
                judged.basis = basis;
                judged
            }
            Kind::Expect | Kind::Until | Kind::Hold(_) => {
                let (seen, basis) = self.last.clone();
                let (value, origin) = seen.unzip();
                let mut judged = self.judged(self.received(), value, Verdict::Fail);
                judged.origin = origin;
                judged.basis = basis;
                judged
            }
        }
    }

    /// Counts a sample that can be judged: its distance from the ask before (from `js` for the
    /// first, and up to `je` at most: what lies after the end of the window is no gap of it),
    /// whether the time passed `je`, and, when it lies inside the window, what a pass that rests
    /// on the samples inside shows.
    fn add(&mut self, at: TimeSpan, seen: Option<&Observed>, basis: Option<Basis>) {
        let from = if self.count == 0 {
            self.span.start
        } else {
            self.last_ask
        };
        let distance = at.start.min(self.span.end).0.saturating_sub(from.0);
        if self.count == 0 {
            self.first_ask = at.start;
        }
        self.gap = self.gap.max(distance);
        self.covered &= distance <= self.period.0;
        self.reached_end |= at.start >= self.span.end;
        self.last_ask = at.start;
        self.last_answer = at.end;
        self.count = self.count.saturating_add(1);
        self.last = (seen.map(|seen| (seen.value.clone(), seen.origin)), basis);
        if at.start >= self.span.start && at.end <= self.span.end {
            if self.inside == 0 {
                self.inside_first = at.start;
            }
            self.inside = self.inside.saturating_add(1);
            self.inside_last = at.end;
            let Some(seen) = seen else {
                return;
            };
            self.inside_value = Some((seen.value.clone(), basis));
            self.inside_lowest = match self.inside_lowest {
                Some(lowest) if lowest.at_most(&seen.origin) => Some(lowest),
                _ => Some(seen.origin),
            };
        }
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
            computed_from: None,
            samples: self.count,
            gap: (self.count > 0).then_some(self.gap),
            verdict,
            hold,
            through: None,
            notes,
            ordinal: None,
            read_late: None,
            basis: None,
        }
    }

    /// The line judged by one sample: its interval is the evidence, its value, origin and basis
    /// are the line's.
    fn judged_by(
        &mut self,
        (evidence, value, origin, basis): (TimeInterval, Value, Origin, Option<Basis>),
        verdict: Verdict,
    ) -> Judgement {
        let mut judged = self.judged(Some(evidence), Some(value), verdict);
        judged.origin = Some(origin);
        judged.basis = basis;
        judged
    }

    /// The line a sample across the end of the window would have decided.
    fn straddled(&mut self, basis: Option<Basis>) -> Judgement {
        let straddle = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
        let mut judged = self.judged(self.received(), None, straddle);
        judged.basis = basis;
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
/// against the condition, no aggregate that lost samples) gives confirmed or failed. Otherwise the channel is commanded
/// (unconfirmed) when the safe request ended `done` and the adapter said it commanded the
/// channel, and unknown in every other case.
pub(crate) fn end_state(
    against: Against<'_>,
    declared: Origin,
    read: &Received,
    safe_done: bool,
    commanded: Option<bool>,
) -> EndState {
    let usable = field(&read.reply, against.field).filter(|seen| {
        !read.lost && seen.origin == declared && !not_known(&seen.value, against.not_known)
    });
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
