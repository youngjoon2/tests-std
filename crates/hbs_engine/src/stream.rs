//! Event observers: the subscriptions of a run with their continuity and watermark, and the
//! lines that observe an event reading, judged from the items of their stream (description
//! document, sections 16.3, 16.4, 16.7, 16.8 and 16.13; B10 to B17 of `hbs_wire.md` 17.2).
//!
//! A line is armed by a barrier on its stream (E1, B11): items of messages numbered at or below
//! the barrier's `mark_seq` are before its window (B13). Its judging interval `[js, je]` is
//! known once its window opens; an item that comes between the barrier and the opening is held
//! against the window as soon as it is known (see [`Early`]). The memory of a line is constant
//! (section 16.16): the items inside counted, the first item that decides, whether anything was
//! seen since the barrier and whether the coverage broke. Items are not kept.

use hbs_catalog::extract::{Extracted, NumberPattern, number_value};
use hbs_plan::SlotId;
use hbs_record::{Mode, VerdictNote};
use hbs_schema::{
    ClockName, Detail, InconclusiveReason, Name, Nanos, Origin, StepRef, TimeInterval, Unit, Value,
    Verdict,
};
use hbs_script::CompareOp;

use crate::judge::{self, Holds, Judgement, Span, Valued};
use crate::port::StreamItem;
use crate::value::{Test, Unfilled};

// ----- subscriptions -----

/// One subscription of the run, `StreamRef(i + 1)` at index `i` (B3, B10, B16).
#[derive(Clone, Debug)]
pub(crate) struct Subscription {
    pub(crate) role: Name,
    /// The event reading, or the type's stream a `start` started.
    pub(crate) reading: Name,
    pub(crate) state: Subscribed,
    /// The `seq` of the last message handed over on it; 0 before the first (B10, B12).
    pub(crate) last_seq: u64,
    /// The watermark on the run clock (B16): the largest of every run-clock `through` received
    /// (a), the engine-clock end of every barrier answered `done` (b), and on a simulated run
    /// every time the simulator reached (c). `None` before the first.
    pub(crate) watermark: Option<Nanos>,
}

/// How the subscription request ended.
#[derive(Clone, Debug)]
pub(crate) enum Subscribed {
    Asked,
    Done,
    Failed(Option<Detail>),
}

impl Subscription {
    pub(crate) fn new(role: Name, reading: Name) -> Subscription {
        Subscription {
            role,
            reading,
            state: Subscribed::Asked,
            last_seq: 0,
            watermark: None,
        }
    }

    pub(crate) fn answer(&mut self, done: bool, detail: Option<Detail>) {
        self.state = if done {
            Subscribed::Done
        } else {
            Subscribed::Failed(detail)
        };
    }

    /// Whether the subscription answered `done`: it carries messages.
    pub(crate) fn done(&self) -> bool {
        matches!(self.state, Subscribed::Done)
    }

    /// The watermark rises to `ns` unless it is higher already (B16, B17: a lower one changes
    /// nothing).
    pub(crate) fn raise(&mut self, ns: Nanos) {
        self.watermark = Some(self.watermark.map_or(ns, |held| held.max(ns)));
    }
}

// ----- event lines -----

/// How an event line judges its items (sections 16.4, 16.7, 16.8). `always` and `for D` on an
/// event reading are plan errors (E9): the fit does not take them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EventKind {
    /// `expect` in a window: the first matching item inside passes.
    Expect,
    /// `never` in a window, `watch never`: the first matching item inside fails.
    Never,
    /// `let` in a window (X2): the first item inside that passes the filter gives the value.
    Let,
}

/// Where the arming of a line stands.
#[derive(Clone, Copy, Debug)]
enum Arm {
    /// Its barrier is still to come.
    Waiting,
    /// Its barrier answered `done` (B11): the adapter's mark number, the engine-clock end of the
    /// barrier, and the stream's watermark then (the barrier's own, B16 (b)).
    Armed {
        mark_seq: u64,
        end: Nanos,
        base: Option<Nanos>,
    },
    /// Its subscription did not end `done` (E2): there is no stream and no watermark.
    NoStream,
    /// Its barrier did not end `done` (E2): the stream lives, the line is not armed.
    NoBarrier,
}

/// What an item decided: the members of the verdict line, or the value of a `let`. Or, for an
/// `expect`, nothing yet: the item was neither true nor false (its origin weak, its word "not
/// known", the line's operand on a weak ground), with that origin (FR judgment D-3, FX-ENG4).
#[derive(Clone, Debug)]
enum Found {
    Judged {
        verdict: Verdict,
        evidence: Option<TimeInterval>,
        value: Option<Value>,
        origin: Option<Origin>,
        samples: u32,
        through: Option<Nanos>,
    },
    Valued(Valued),
    Weak(Origin),
}

/// The items of an armed line that came before its window opened (the end of the window is not
/// known before the action is answered), held against a window that starts at `at`.
///
/// The engine clock never goes back, and an answer starts at or after it (section 4.2). Before
/// the action is sent, an item came at or before the window's start `js`: only the items that
/// came exactly at `js` can lie inside the window or across its start, so the items of the
/// latest instant are held against a window that starts then. Once the action of a window
/// without a delay is sent, `js` is known (the send instant `s`): every item that comes before
/// the answer is held against `[s, …]`, and it counts (design 6.5 "응답과 경주하는 사건도 세고",
/// FR judgment D-2; on a simulated run the send and the answer are one instant). When the window
/// opens at `at`, the items count: the count of those inside, and what the first deciding one
/// decided; when it opens later, they were before it. The decision of such an item is written
/// when the window opens: its verdict line names the window, which is not known before.
#[derive(Clone, Debug)]
struct Early {
    at: Nanos,
    samples: u32,
    found: Option<Found>,
    /// The origin of the last item that was neither true nor false for an `expect`.
    weak: Option<Origin>,
}

/// What a line's judging gave: its verdict line, or the value a `let` got.
#[derive(Clone, Debug)]
pub(crate) enum Outcome {
    Judged(Judgement),
    Valued(Valued),
}

/// How the line of a derived reading takes its items (section 3.1, `hbs_catalog::extract`):
/// from the items of the event reading the derived one is computed from, by the extractor
/// `number` with the line's pattern and unit.
#[derive(Clone, Debug)]
pub(crate) struct Derive {
    /// The event reading the line subscribes: the one the derived reading is computed from.
    pub(crate) from: Name,
    /// The text field of `from` the extractor reads.
    pub(crate) field: Name,
    pub(crate) pattern: NumberPattern,
    pub(crate) unit: Unit,
}

/// What one item of `from` is to the derived reading.
enum Taken {
    /// An item of the derived reading. Without a value when the item of `from` carries no text
    /// in the field the extractor reads: E4 makes that an error, as for any field missing.
    Item(StreamItem),
    /// The item is about the reading and its value cannot be read (`Extracted::Unread`): its
    /// text, as received.
    Unread(String),
    /// The item is not about the reading.
    Other,
}

impl Derive {
    /// The item of the derived reading `reading` that `item` of `from` gives (section 3.1): the
    /// number the pattern finds in its text, in the line's unit, with the item's origin and
    /// time.
    fn take(&self, reading: &Name, item: &StreamItem) -> Taken {
        let derived = |values| StreamItem {
            values,
            origin: item.origin,
            t: item.t,
            clock: item.clock,
        };
        let Some(Value::Text(text)) = field_of(item, &self.field) else {
            return Taken::Item(derived(Vec::new()));
        };
        match self.pattern.extract(text) {
            Extracted::Number(number) => Taken::Item(derived(vec![(
                reading.clone(),
                number_value(number, &self.unit),
            )])),
            Extracted::Unread => Taken::Unread(text.clone()),
            Extracted::Other => Taken::Other,
        }
    }
}

/// The last item of a derived reading's line, after its barrier, whose value the extractor
/// could not read: its text, origin and evidence. A line that fails at the end of its window
/// shows it as what it observed (section 3.1).
#[derive(Clone, Debug)]
struct Unread {
    text: String,
    origin: Origin,
    evidence: TimeInterval,
}

/// One line that observes an event reading: an observer of a window, a `let` in a window, or a
/// `watch` (sections 16.4, 16.7, 16.8).
#[derive(Clone, Debug)]
pub(crate) struct EventLine {
    pub(crate) step: StepRef,
    pub(crate) mode: Mode,
    kind: EventKind,
    pub(crate) role: Name,
    pub(crate) reading: Name,
    /// The field the condition reads (E4): as written, else the default field, else the only
    /// field.
    field: Name,
    /// The filter arguments (E4): each narrows the item's field of that name to the value by
    /// equality.
    filters: Vec<(Name, Value)>,
    test: Test,
    /// The origin of an operand that rests on a weak ground (X3).
    weak: Option<Origin>,
    /// The words the chosen field declares "not known" (L5).
    not_known: Vec<Name>,
    /// The slot a `let` fills.
    pub(crate) slot: Option<SlotId>,
    /// The notes of a pass (E7: `stimulus_unconfirmed` on a passing `never` or `watch never`).
    notes: Vec<VerdictNote>,
    /// Where the line stands: (window, entry) of its node, or (0, its index) for a watch.
    pub(crate) place: (usize, usize),
    /// The line's window has no delay, so `js` is the send instant of its action.
    from_send: bool,
    /// `js`, once the action of a window without a delay was sent (FR judgment D-2).
    known_start: Option<Nanos>,
    /// A value of the line that holds none (X3): the line is judged by that when it opens.
    pub(crate) unfilled: Option<Unfilled>,
    /// Its subscription, an index into the run's subscriptions.
    pub(crate) stream: Option<usize>,
    /// The judging interval, once the window is open. A watch's end is `u64::MAX` until it is
    /// disarmed.
    span: Option<Span>,
    arm: Arm,
    /// The items inside the judging interval that passed the filter (16.13).
    samples: u32,
    /// A message numbered after the barrier came (E6 "nothing observed").
    seen: bool,
    /// The coverage broke (E5): a gap of `seq`, or an item not understood, after the barrier.
    broken: bool,
    decided: bool,
    early: Option<Early>,
    /// An `expect`: the origin of the last item inside or across its judging interval that was
    /// neither true nor false (FR judgment D-3, FX-ENG4). It ends nothing; at `je` without a
    /// match it makes the line inconclusive (weak evidence) with that origin.
    weak_seen: Option<Origin>,
    /// A derived reading's line: how it takes its items from the reading it subscribes.
    derive: Option<Derive>,
    /// The last item after the barrier whose value the extractor could not read.
    unread: Option<Unread>,
}

/// The value of an item's field.
fn field_of<'i>(item: &'i StreamItem, field: &Name) -> Option<&'i Value> {
    item.values
        .iter()
        .find(|(name, _)| name == field)
        .map(|(_, value)| value)
}

/// The judging interval of a line that does not end yet (a watch) ends where it is decided.
const OPEN_END: Nanos = Nanos(u64::MAX);

impl EventLine {
    /// A line of `kind` over the event `reading` of `role`, whose values are all known.
    #[expect(
        clippy::too_many_arguments,
        reason = "the parts of one line as the plan gives them; a builder for one caller adds nothing"
    )]
    pub(crate) fn new(
        step: StepRef,
        mode: Mode,
        kind: EventKind,
        role: Name,
        reading: Name,
        field: Name,
        filters: Vec<(Name, Value)>,
        test: Test,
        weak: Option<Origin>,
        not_known: Vec<Name>,
        slot: Option<SlotId>,
        notes: Vec<VerdictNote>,
        place: (usize, usize),
    ) -> EventLine {
        EventLine {
            step,
            mode,
            kind,
            role,
            reading,
            field,
            filters,
            test,
            weak,
            not_known,
            slot,
            notes,
            place,
            from_send: false,
            known_start: None,
            unfilled: None,
            stream: None,
            span: None,
            arm: Arm::Waiting,
            samples: 0,
            seen: false,
            broken: false,
            decided: false,
            early: None,
            weak_seen: None,
            derive: None,
            unread: None,
        }
    }

    /// The line of a derived reading: it subscribes `derive.from` and takes its items from that
    /// reading's items (section 3.1).
    pub(crate) fn derived(mut self, derive: Derive) -> EventLine {
        self.derive = Some(derive);
        self
    }

    /// The event reading the line's stream carries: the one a derived reading is computed from,
    /// else the line's own.
    pub(crate) fn subscribes(&self) -> &Name {
        self.derive
            .as_ref()
            .map_or(&self.reading, |derive| &derive.from)
    }

    /// A line one of whose values is a name that holds none (X3). It needs no stream.
    pub(crate) fn unfilled(mut self, why: Unfilled) -> EventLine {
        self.unfilled = Some(why);
        self
    }

    /// A line of a window without a delay: its `js` is the send instant of the action the
    /// window is attached to (`[s, d + T]`).
    pub(crate) fn counted_from_send(mut self) -> EventLine {
        self.from_send = true;
        self
    }

    /// The action the line's window is attached to was sent at `s`: for a window without a
    /// delay, `js` is known from now on, and every item that comes before the answer is held
    /// against `[s, …]` (FR judgment D-2). The items held before came earlier than `s`, or at
    /// `s` (on a simulated run): only those of `s` stay.
    pub(crate) fn sent(&mut self, s: Nanos) {
        if !self.from_send || self.decided {
            return;
        }
        self.known_start = Some(s);
        if self.early.as_ref().is_some_and(|early| early.at < s) {
            self.early = None;
        }
    }

    pub(crate) fn decided(&self) -> bool {
        self.decided
    }

    /// The start `js` of the line's judging interval once its window is open; `None` while it
    /// is armed before its window (FX-LIVE).
    pub(crate) fn from(&self) -> Option<Nanos> {
        self.span.map(|span| span.start)
    }

    pub(crate) fn pause(&mut self, now: Nanos) -> Option<Judgement> {
        (!self.decided).then(|| {
            self.judged(
                Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
                None,
                None,
                None,
                None,
                now,
            )
        })
    }

    /// The end of the judging interval, once the window is open.
    pub(crate) fn end(&self) -> Option<Nanos> {
        self.span.map(|span| span.end)
    }

    /// Whether the line is armed and open, so that time reaching its end decides it.
    pub(crate) fn due(&self, now: Nanos) -> bool {
        !self.decided
            && matches!(self.arm, Arm::Armed { .. })
            && self.span.is_some_and(|span| span.end <= now)
    }

    /// The subscription answered: no stream when it did not end `done` (E2).
    pub(crate) fn subscribed(&mut self, index: usize, done: bool) {
        self.stream = Some(index);
        if !done {
            self.arm = Arm::NoStream;
        }
    }

    /// The barrier answered: armed after it when `done`, not armed otherwise (E2).
    pub(crate) fn marked(&mut self, armed: Option<(u64, Nanos, Option<Nanos>)>) {
        self.arm = match armed {
            Some((mark_seq, end, base)) => Arm::Armed {
                mark_seq,
                end,
                base,
            },
            None => Arm::NoBarrier,
        };
    }

    /// A watch is disarmed at `end` (T3): that is its `je`.
    pub(crate) fn close(&mut self, end: Nanos) {
        if let Some(span) = &mut self.span {
            span.end = end;
        }
    }

    /// A message of the line's stream came: a gap of `seq` (B12) or an item not understood
    /// after the barrier breaks the coverage (E5); a message numbered after the barrier is
    /// something seen (E6).
    pub(crate) fn message(&mut self, seq: u64, gap: bool, raw: bool) {
        if self.decided {
            return;
        }
        let Arm::Armed { mark_seq, .. } = self.arm else {
            return;
        };
        if gap {
            self.broken = true;
        }
        if seq > mark_seq {
            self.seen = true;
            if raw {
                self.broken = true;
            }
        }
    }

    /// The window opens with the judging interval `span`: a line that holds a name without a
    /// value, or whose subscription or barrier did not end `done`, is decided at once (X3, E2);
    /// the items that came at the window's start count.
    pub(crate) fn open(&mut self, span: Span, watermark: Option<Nanos>) -> Option<Outcome> {
        self.span = Some(span);
        let gap = Verdict::Inconclusive(InconclusiveReason::ObservationGap);
        match self.arm {
            // No stream, so no watermark (`hbs_record.md` 16.5, reading 4).
            Arm::NoStream => {
                return Some(Outcome::Judged(
                    self.judged(gap, None, None, None, None, span.start),
                ));
            }
            Arm::NoBarrier | Arm::Waiting => {
                return Some(Outcome::Judged(
                    self.judged(gap, None, None, None, watermark, span.start),
                ));
            }
            Arm::Armed { .. } => {}
        }
        let early = self.early.take()?;
        if early.at != span.start {
            // Every one of them came before the window's start.
            return None;
        }
        self.samples = self.samples.saturating_add(early.samples);
        if early.weak.is_some() {
            self.weak_seen = early.weak;
        }
        match early.found? {
            Found::Valued(valued) => {
                self.decided = true;
                Some(Outcome::Valued(valued))
            }
            Found::Judged {
                verdict,
                evidence,
                value,
                origin,
                samples,
                through,
            } => {
                self.samples = samples;
                Some(Outcome::Judged(
                    self.judged(verdict, evidence, value, origin, through, early.at),
                ))
            }
            // Held apart (`Early::weak`): a weak item decides nothing.
            Found::Weak(_) => None,
        }
    }

    /// An understood item of a message numbered `seq`, handed over at `at`. `watermark` is the
    /// stream's watermark after the message's own; `run_clock` is the clock whose reported times
    /// are evidence (`None` on a run where they are not, section 16.4's named exception).
    pub(crate) fn item(
        &mut self,
        seq: u64,
        at: Nanos,
        item: &StreamItem,
        watermark: Option<Nanos>,
        run_clock: Option<ClockName>,
    ) -> Option<Outcome> {
        if self.decided {
            return None;
        }
        let Arm::Armed { mark_seq, end, .. } = self.arm else {
            return None;
        };
        // Before the window (B13).
        if seq <= mark_seq {
            return None;
        }
        // E3: the reported earlier bound on the run clock, else the barrier's end. A bound
        // that is not known, or after the instant the item was handed over, is no bound. Where
        // the reported times are no evidence (a bench without the common counter, section
        // 16.4's named exception), an item a line of a window without a delay received after
        // its action was sent is evidence from the send instant (FX-END, the FX-BENCH judgment
        // 3): the window's `js` once it is open, the instant the engine sent the action before.
        // An item received before the send keeps the barrier's end.
        let earliest = match (run_clock, item.t.earliest) {
            (Some(clock), Some(earliest)) if item.clock == clock && earliest <= at => earliest,
            (None, _) if self.from_send => match (self.span, self.known_start) {
                (Some(span), _) if span.start <= at => span.start,
                (None, Some(sent)) if sent <= at => sent,
                _ => end,
            },
            _ => end,
        };
        let evidence = TimeInterval {
            earliest: Some(earliest.min(at)),
            latest: at,
        };
        // A derived reading's line judges the items the extractor takes (section 3.1).
        let taken;
        let item = match &self.derive {
            None => item,
            Some(derive) => match derive.take(&self.reading, item) {
                Taken::Item(made) => {
                    taken = made;
                    &taken
                }
                Taken::Unread(text) => {
                    self.unread = Some(Unread {
                        text,
                        origin: item.origin,
                        evidence,
                    });
                    return None;
                }
                Taken::Other => return None,
            },
        };
        let watermark = self.above_barrier(watermark);
        match self.span {
            Some(span) => {
                let mut samples = self.samples;
                let found = self.found(span, evidence, item, &mut samples, watermark);
                self.samples = samples;
                self.outcome(found?, at)
            }
            None => {
                // Held against a window that starts at the send instant of its action when that
                // is known (D-2), else at the instant the item came, and that is not over before
                // the answer.
                let start = self.known_start.unwrap_or(at);
                let early = self.early.get_or_insert(Early {
                    at: start,
                    samples: 0,
                    found: None,
                    weak: None,
                });
                if early.at < start {
                    // The items of the earlier instant came before the window.
                    *early = Early {
                        at: start,
                        samples: 0,
                        found: None,
                        weak: None,
                    };
                }
                if early.found.is_some() {
                    return None;
                }
                let mut samples = early.samples;
                let span = Span {
                    start,
                    end: OPEN_END,
                };
                let found = self.found(span, evidence, item, &mut samples, watermark);
                if let Some(early) = &mut self.early {
                    early.samples = samples;
                    match found {
                        Some(Found::Weak(origin)) => early.weak = Some(origin),
                        found => early.found = found,
                    }
                }
                None
            }
        }
    }

    /// The watermark a verdict line shows (16.13): the stream's, when one above the barrier's
    /// own came (B16 (b): the engine-clock end of the barrier that armed the line). The
    /// barrier's own watermark is none the stream gave: a line that holds no other shows no
    /// watermark, never the barrier's (decision 47's C2).
    fn above_barrier(&self, watermark: Option<Nanos>) -> Option<Nanos> {
        match self.arm {
            Arm::Armed { end, .. } => watermark.filter(|held| *held > end),
            _ => watermark,
        }
    }

    /// What one item does to the line held against `span` (E3, E4, E6 to E8, L5, X2, X3):
    /// where its evidence lies first, then the filter, then the chosen field and the condition.
    /// An item outside the judging interval is recorded and judges nothing, whatever its fields
    /// (decision 47's C6). `samples` counts the items inside that pass the filter, up to the one
    /// that decides.
    fn found(
        &self,
        span: Span,
        evidence: TimeInterval,
        item: &StreamItem,
        samples: &mut u32,
        through: Option<Nanos>,
    ) -> Option<Found> {
        let judged = |verdict, evidence, value, origin, samples| Found::Judged {
            verdict,
            evidence,
            value,
            origin,
            samples,
            through,
        };
        let earliest = evidence.earliest.unwrap_or(evidence.latest);
        let inside = earliest >= span.start && evidence.latest <= span.end;
        let across = !inside && earliest <= span.end && evidence.latest >= span.start;
        if !inside && !across {
            return None;
        }
        // E4: a field the item does not carry, or a value that cannot be compared, is an error.
        for (field, wanted) in &self.filters {
            let Some(value) = field_of(item, field) else {
                return Some(judged(Verdict::Error, None, None, None, *samples));
            };
            let equal = Test::Compare {
                op: CompareOp::Eq,
                value: wanted.clone(),
            };
            match judge::holds(&equal, value) {
                Holds::Yes => {}
                Holds::No => return None,
                Holds::Incomparable => {
                    return Some(judged(Verdict::Error, None, None, None, *samples));
                }
            }
        }
        if inside {
            *samples = samples.saturating_add(1);
        }
        let edge = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
        let Some(value) = field_of(item, &self.field) else {
            return Some(judged(Verdict::Error, None, None, None, *samples));
        };
        if self.kind == EventKind::Let {
            if inside {
                return Some(Found::Valued(Valued {
                    value: value.clone(),
                    origin: item.origin,
                    evidence,
                    not_known: judge::not_known(value, &self.not_known),
                }));
            }
            return Some(judged(edge, Some(evidence), None, None, *samples));
        }
        // L5 and X3: a condition over a "not known" word, or with an operand on a weak ground,
        // is neither true nor false. It makes a `never` inconclusive there; an `expect` goes on,
        // and a match after it still passes (FR judgment D-3 on event lines, FX-ENG4).
        let weak = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
        let neither = if judge::not_known(value, &self.not_known) {
            Some(item.origin)
        } else {
            self.weak
        };
        if let Some(origin) = neither {
            if self.kind == EventKind::Expect {
                return Some(Found::Weak(origin));
            }
            return Some(judged(weak, None, None, Some(origin), *samples));
        }
        let matched = match &self.test {
            Test::Occurs => true,
            test => match judge::holds(test, value) {
                Holds::Yes => true,
                Holds::No => false,
                Holds::Incomparable => {
                    return Some(judged(Verdict::Error, None, None, None, *samples));
                }
            },
        };
        if !matched {
            return None;
        }
        // E8: a matching item of a weak origin would decide the line: a `never` is inconclusive;
        // an `expect` goes on to the next item (FR judgment D-3 on event lines, FX-ENG4).
        if item.origin.is_weak() {
            if self.kind == EventKind::Expect {
                return Some(Found::Weak(item.origin));
            }
            return Some(judged(weak, None, None, Some(item.origin), *samples));
        }
        if across {
            return Some(judged(edge, Some(evidence), None, None, *samples));
        }
        let verdict = match self.kind {
            EventKind::Never => Verdict::Fail,
            _ => Verdict::Pass,
        };
        Some(judged(
            verdict,
            Some(evidence),
            Some(value.clone()),
            Some(item.origin),
            *samples,
        ))
    }

    /// What the item that `found` came from does to the line: its verdict line or value, or
    /// nothing yet for an item of an `expect` that was neither true nor false, whose origin the
    /// line keeps for its end.
    fn outcome(&mut self, found: Found, at: Nanos) -> Option<Outcome> {
        match found {
            Found::Valued(valued) => {
                self.decided = true;
                Some(Outcome::Valued(valued))
            }
            Found::Judged {
                verdict,
                evidence,
                value,
                origin,
                samples,
                through,
            } => {
                self.samples = samples;
                Some(Outcome::Judged(
                    self.judged(verdict, evidence, value, origin, through, at),
                ))
            }
            Found::Weak(origin) => {
                self.weak_seen = Some(origin);
                None
            }
        }
    }

    /// The line at the end of its judging interval, undecided (E6, E7, X2, T3): complete
    /// coverage (the watermark at or above `je`, no gap, no item not understood) fails an
    /// `expect` and a `let` and passes a `never`; nothing seen since the barrier (no message,
    /// no rise of the watermark) is inconclusive (no sample); else inconclusive (observation
    /// gap). Only a watermark above the barrier's own is shown (C2).
    pub(crate) fn at_end(&mut self, watermark: Option<Nanos>) -> Option<Outcome> {
        if self.decided {
            return None;
        }
        let span = self.span?;
        let Arm::Armed { base, .. } = self.arm else {
            return None;
        };
        let covered = !self.broken && watermark.is_some_and(|held| held >= span.end);
        let risen = match (watermark, base) {
            (Some(held), Some(base)) => held > base,
            (Some(_), None) => true,
            (None, _) => false,
        };
        let shown = self.above_barrier(watermark);
        // An `expect` without a match that held an item neither true nor false (D-3, FX-ENG4).
        let weak = self.weak_seen.filter(|_| self.kind == EventKind::Expect);
        let verdict = if covered {
            match self.kind {
                EventKind::Never => Verdict::Pass,
                EventKind::Expect if weak.is_some() => {
                    Verdict::Inconclusive(InconclusiveReason::WeakOrigin)
                }
                EventKind::Expect | EventKind::Let => Verdict::Fail,
            }
        } else if !self.seen && !risen {
            Verdict::Inconclusive(InconclusiveReason::NoSample)
        } else {
            Verdict::Inconclusive(InconclusiveReason::ObservationGap)
        };
        // A failed derived line shows the text it could not read (FX-ENG3); an `expect` left
        // inconclusive by its weak items shows their origin (FX-ENG4). The two never meet: the
        // first is a fail, the second no fail.
        let (value, unread) = self.unread_inside(span, verdict);
        let origin = weak
            .filter(|_| verdict == Verdict::Inconclusive(InconclusiveReason::WeakOrigin))
            .or(unread);
        Some(Outcome::Judged(
            self.judged(verdict, None, value, origin, shown, span.end),
        ))
    }

    /// What a derived reading's line that fails at the end of its window observed (section
    /// 3.1): the text of the last item inside the judging interval whose value the extractor
    /// could not read, as received, with its origin. Nothing for another verdict, another line,
    /// or when no such item came inside.
    fn unread_inside(&mut self, span: Span, verdict: Verdict) -> (Option<Value>, Option<Origin>) {
        let inside = |evidence: &TimeInterval| {
            evidence.earliest.unwrap_or(evidence.latest) >= span.start
                && evidence.latest <= span.end
        };
        match self.unread.take() {
            Some(unread) if verdict == Verdict::Fail && inside(&unread.evidence) => {
                (Some(Value::Text(unread.text)), Some(unread.origin))
            }
            _ => (None, None),
        }
    }

    /// The line judged now (the table of section 16.13). A watch decided before it is disarmed
    /// ends its window where it was decided (`[arming, the violation]`).
    fn judged(
        &mut self,
        verdict: Verdict,
        evidence: Option<TimeInterval>,
        value: Option<Value>,
        origin: Option<Origin>,
        through: Option<Nanos>,
        at: Nanos,
    ) -> Judgement {
        self.decided = true;
        let window = self.span.map(|span| {
            let end = if span.end == OPEN_END { at } else { span.end };
            Span {
                start: span.start,
                end: end.max(span.start),
            }
            .span()
        });
        let notes = if verdict == Verdict::Pass {
            self.notes.clone()
        } else {
            Vec::new()
        };
        Judgement {
            window,
            evidence,
            value,
            origin,
            computed_from: None,
            samples: self.samples,
            gap: None,
            verdict,
            hold: None,
            through,
            notes,
        }
    }
}
