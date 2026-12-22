//! The slot of a step in the walk (contract change SLOT-C, package SLOT-N2, ADR 0067;
//! `hbs_engine.md`, "SLOT-C"): a step whose first line is `slot W` has the time `[S, E]`,
//! E = S + W. Its observers are prepared before S (the grid prepares the next slot's before
//! this slot's hold), its lines judge over `[S, E]` while the step's lines run, it holds until
//! E, reads its end reads, and writes its verdict lines, its `slot` line and its `leave` in that
//! order. What its lines decide is kept until then ([`SlotRun`]): an overran slot's lines carry
//! the note `slot_overrun`, and a failure of one of them stops nothing before the slot's end.
//!
//! The rules of time are pure ([`crate::slot`]); this module holds the walk's part: the slot's
//! state on the frame of its step, its phases, and what a stop, a pause or the run's end does
//! to an open slot.

use hbs_catalog::ReadingClass;
use hbs_plan::step_slot::{
    EndRead, OrderedExpect, PlannedAnchor, SlotEntry, StepSlot, observed_key,
};
use hbs_plan::{ObserveMode, ObservedSource, Observer, PlanNodeKind, PlanStep, SlotId};
use hbs_record::version6::{Overrun, OverrunCause, SlotAnchor, SlotEvent};
use hbs_record::{EventBody, Flow, Mode, ReadCause, VerdictNote};
use hbs_schema::{InconclusiveReason, Name, Nanos, NotEvaluatedReason, StepRef, TimeSpan, Verdict};

use super::{
    Arming, Asked, Ctx, Frame, Iter, Level, Polled, Section, Shape, Stop, Then, Watcher, Work,
    after_child, arming_step, ask_level, block, candidates, event_line, iters, leave, lost_place,
    mismatch, not_evaluated, note_stop, operand_ground, outcome_lines, record, rewrite, stop_now,
    stop_of, top, verdict, wait_for, watermark_of,
};
use crate::call::CallCause;
use crate::engine::EngineError;
use crate::judge::{self, Against, Ground, Judgement, Kind, Span};
use crate::port::Effect;
use crate::resources::Received;
use crate::run::{Context, Run};
use crate::slot::{PreviousSlot, SlotFacts, SlotOverrun, SlotStart, slot_overrun, slot_start};
use crate::stream::{EventKind, EventLine, OrderedPart, Outcome};
use crate::value::{self, Slot, Test, Unfilled};

/// A step's slot while its step is open (ADR 0067).
#[derive(Clone, Debug)]
pub(super) struct SlotRun {
    /// The `slot` line, its rounds written in.
    step: StepRef,
    /// W in ns.
    length: u64,
    /// How the slot before it in the same list ended (`None`: a chain starts here).
    previous: Option<PreviousSlot>,
    /// Where it started; known once it is open.
    anchor: SlotAnchor,
    /// S.
    start: Nanos,
    /// E = S + W.
    pub(super) end: Nanos,
    /// The instant the walk reached it (its step's `enter`).
    arrived: Nanos,
    /// The lines under the `slot` line, in line order, once it is open.
    pub(super) lines: Vec<SlotLine>,
    pub(super) phase: SlotPhase,
    /// A pause fell in the slot (design 8).
    paused: bool,
    /// The instant the step's lines were done.
    lines_done: Option<Nanos>,
    /// The instant the next slot of the grid was prepared, or the lines were done when there is
    /// none; `None` while that is still to come.
    next_ready: Option<Nanos>,
    /// The hold is over, or there was none because the slot overran.
    held_done: bool,
    /// The instant the hold was released.
    held_to: Option<Nanos>,
    /// How it overran, once that is decided.
    overrun: Option<SlotOverrun>,
    /// The line of the step that began last at or before E: the line that ran at E.
    pub(super) running: Option<StepRef>,
    /// The `slot` line of the next slot of the grid, when it is prepared.
    next_slot: Option<StepRef>,
    /// The next slot's event lines, armed before this slot's hold.
    next: Option<Box<Arming>>,
    /// The reply to its last end read.
    end_read: Option<Nanos>,
    /// The event lines the slot before it prepared on the grid whose values were known then:
    /// armed already, they join its lines when it opens (round 3 of package SLOT-N2, J192).
    ready: Vec<EventLine>,
    /// A live test's slot (ADR 0076): one line per event reading of the opened roles, armed with
    /// the slot, that keeps every item since. A line asked for later judges from there.
    tape: Vec<EventLine>,
    /// The event expectations asked for so far, by what they watch, each with the index of its
    /// line: the k-th of one key is judged on the k-th event of it.
    asked: Vec<(usize, OrderedExpect)>,
}

/// Where a slot is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlotPhase {
    /// Its event lines are being armed: it opens when they are.
    Opening,
    /// It is open and the step's lines run.
    Lines,
    /// The step's lines are done: the next slot's preparation, the hold, the last samples and
    /// the end reads, then its lines are written.
    Ending,
    /// Its verdict lines are written and a line of it stops its step at its end: its `slot`
    /// line is written right before the step's `leave` (round 3 of package SLOT-N2, J192: a
    /// debugger's pause at that failure comes between them).
    Judged,
    /// Its lines and its `slot` line are written.
    Over,
}

/// One line under a `slot` line.
#[derive(Clone, Debug)]
pub(super) enum SlotLine {
    /// A judging line or a `let`: polled, or of an event reading (an ordered expectation is one
    /// event line).
    Watcher(Watcher),
    /// `expect C at end`.
    EndRead(Box<EndReadLine>),
    /// A line decided as the slot opened, without observing: a value it reads is a name that
    /// holds none (X3). Its verdict lines.
    Settled(Vec<(StepRef, Mode, Judgement)>),
}

/// An end read and its verdict once read.
#[derive(Clone, Debug)]
pub(super) struct EndReadLine {
    step: StepRef,
    planned: EndRead,
    judged: Option<Judgement>,
}

/// The read of an end read that is outstanding: which line, and what its answer is held against.
#[derive(Clone, Debug)]
pub(crate) struct EndReading {
    index: usize,
    field: Name,
    not_known: Vec<Name>,
    test: Test,
    weak: Option<Ground>,
}

/// How the last slot of a list ended, for a slot step right after it (the grid).
#[derive(Clone, Debug)]
pub(super) struct Chain {
    previous: PreviousSlot,
    /// The next slot's event lines, armed before the hold.
    armed: Option<Box<Arming>>,
}

impl SlotRun {
    /// Whether its lines are judging: it is open and not written yet.
    pub(super) fn open(&self) -> bool {
        matches!(self.phase, SlotPhase::Lines | SlotPhase::Ending)
    }

    /// The facts of the overrun table.
    fn facts(&self) -> SlotFacts {
        SlotFacts {
            start: self.start,
            length: self.length,
            arrived: self.arrived,
            lines_done: self.lines_done,
            next_ready: self.next_ready,
            paused: self.paused,
            released: None,
        }
    }

    /// The overrun as the record writes it: what was late and the line that names it.
    fn recorded(&self, overrun: SlotOverrun) -> Overrun {
        let step = match overrun.cause {
            // The line that ran at E; a slot whose every line began after E arrived late, so
            // one is always known here, and the `slot` line stands in otherwise.
            OverrunCause::Lines => Some(self.running.clone().unwrap_or_else(|| self.step.clone())),
            OverrunCause::Prepare => {
                Some(self.next_slot.clone().unwrap_or_else(|| self.step.clone()))
            }
            OverrunCause::Arrival | OverrunCause::Paused => None,
        };
        Overrun {
            by: overrun.by,
            cause: overrun.cause,
            step,
        }
    }

    /// The `slot` line: `held_to` for a slot that kept its time, `overrun` for one that did not,
    /// neither for one that was cut before E.
    fn line(&self, cx: &Context, now: Nanos) -> SlotEvent {
        SlotEvent {
            step: self.step.clone(),
            length: self.length,
            anchor: self.anchor,
            nominal: TimeSpan {
                start: self.start,
                end: self.end,
            },
            lines_done: self.lines_done.unwrap_or(now),
            held_to: self.held_to,
            overrun: self.overrun.map(|overrun| self.recorded(overrun)),
            clock: cx.clock(),
        }
    }

    /// The verdicts its lines decided, in line order, and the lines not decided.
    #[expect(
        clippy::type_complexity,
        reason = "the two lists of one walk over the lines; a struct for one caller adds nothing"
    )]
    fn verdicts(&self) -> (Vec<(StepRef, Mode, Judgement)>, Vec<(StepRef, Mode)>) {
        let mut decided = Vec::new();
        let mut undecided = Vec::new();
        for line in &self.lines {
            match line {
                SlotLine::Watcher(Watcher::Polled(polled)) => match &polled.kept {
                    Some(judged) => {
                        decided.push((polled.step.clone(), polled.mode, (**judged).clone()))
                    }
                    None if !polled.line.decided() && polled.slot.is_none() => {
                        undecided.push((polled.step.clone(), polled.mode));
                    }
                    None => {}
                },
                SlotLine::Watcher(Watcher::Event(line)) => match &line.kept {
                    Some(Outcome::Judged(judged)) => {
                        decided.push((line.step.clone(), line.mode, judged.clone()));
                    }
                    Some(Outcome::Ordered(lines)) => {
                        for (step, judged) in lines {
                            decided.push((step.clone(), Mode::Expect, judged.clone()));
                        }
                    }
                    Some(Outcome::Valued(_)) => {}
                    None if !line.decided() && line.slot.is_none() => {
                        undecided.extend(line.verdict_lines());
                    }
                    None => {}
                },
                SlotLine::EndRead(read) => match &read.judged {
                    Some(judged) => {
                        decided.push((read.step.clone(), Mode::ExpectAtEnd, judged.clone()))
                    }
                    None => undecided.push((read.step.clone(), Mode::ExpectAtEnd)),
                },
                SlotLine::Settled(lines) => decided.extend(lines.iter().cloned()),
            }
        }
        (decided, undecided)
    }

    /// The first of its lines that erred, in line order: an error is not kept for the slot's end
    /// (round 3 of package SLOT-N2, J192 judgment 7).
    fn erred(&self) -> Option<StepRef> {
        let error = |judged: &Judgement| judged.verdict == Verdict::Error;
        self.lines.iter().find_map(|line| match line {
            SlotLine::Watcher(Watcher::Polled(polled)) => polled
                .kept
                .as_deref()
                .filter(|judged| error(judged))
                .map(|_| polled.step.clone()),
            SlotLine::Watcher(Watcher::Event(line)) => match &line.kept {
                Some(Outcome::Judged(judged)) if error(judged) => Some(line.step.clone()),
                Some(Outcome::Ordered(lines)) => lines
                    .iter()
                    .find(|(_, judged)| error(judged))
                    .map(|(step, _)| step.clone()),
                _ => None,
            },
            SlotLine::EndRead(read) => read
                .judged
                .as_ref()
                .filter(|judged| error(judged))
                .map(|_| read.step.clone()),
            SlotLine::Settled(lines) => lines
                .iter()
                .find(|(_, _, judged)| error(judged))
                .map(|(step, _, _)| step.clone()),
        })
    }

    /// The names of its `let` lines that got no value.
    fn unfilled_lets(&self) -> Vec<SlotId> {
        let mut lets = Vec::new();
        for line in &self.lines {
            match line {
                SlotLine::Watcher(Watcher::Polled(polled)) if !polled.line.decided() => {
                    lets.extend(polled.slot);
                }
                SlotLine::Watcher(Watcher::Event(line)) if !line.decided() => {
                    lets.extend(line.slot);
                }
                _ => {}
            }
        }
        lets
    }
}

/// The plan's slot of the step whose frame is `frame`.
fn planned<'c>(cx: &'c Context, frame: &Frame) -> Result<&'c StepSlot, EngineError> {
    let mut parent = frame.path.clone();
    let index = parent.at.pop().ok_or_else(lost_place)?;
    match &block(cx, &parent)?.get(index).ok_or_else(lost_place)?.kind {
        PlanNodeKind::Step(PlanStep {
            slot: Some(slot), ..
        }) => Ok(slot),
        _ => Err(lost_place()),
    }
}

/// The step's verdict lines of a slot that does not run, with their modes, in line order: the
/// observers (an ordered expectation's every line) and the end reads; a `let` is no check.
pub(super) fn planned_lines(slot: &StepSlot, iters: &[Iter], out: &mut Vec<(StepRef, Mode)>) {
    for entry in &slot.entries {
        match entry {
            SlotEntry::Observer(observer) => out.push((
                rewrite(&observer.step, iters),
                judge::window_mode(observer.mode),
            )),
            SlotEntry::Ordered(ordered) => {
                for line in &ordered.lines {
                    out.push((rewrite(&line.step, iters), Mode::Expect));
                }
            }
            SlotEntry::EndRead(read) => out.push((rewrite(&read.step, iters), Mode::ExpectAtEnd)),
            SlotEntry::Let(_) => {}
        }
    }
}

/// The names the `let` lines under a slot fill.
pub(super) fn planned_lets(slot: &StepSlot, out: &mut Vec<SlotId>) {
    for entry in &slot.entries {
        if let SlotEntry::Let(planned) = entry {
            out.push(planned.slot);
        }
    }
}

/// The event line of an ordered expectation at `place` (ADR 0067): the head line's reading,
/// filters and field, and every line's test. A value of a line that holds no name leaves the
/// whole expectation unfilled (X3).
pub(super) fn ordered_line(
    run: &Run,
    cx: &Context,
    ordered: &OrderedExpect,
    place: (usize, usize),
    iters: &[Iter],
) -> Result<EventLine, EngineError> {
    let head = ordered.lines.first().ok_or_else(lost_place)?;
    let ObservedSource::Reading(reading) = &head.observation.source else {
        return Err(lost_place());
    };
    let shape = Shape {
        step: rewrite(&head.step, iters),
        mode: Mode::Expect,
        kind: EventKind::Ordered,
        place,
        slot: None,
        notes: Vec::new(),
    };
    let line = event_line(run, cx, shape, reading, Some(&head.observation.test))?;
    let mut unfilled = line.unfilled;
    let mut parts = Vec::with_capacity(ordered.lines.len());
    for planned in &ordered.lines {
        let step = rewrite(&planned.step, iters);
        match value::resolve_test(&planned.observation.test, &run.slots) {
            Ok((test, weak)) => parts.push(OrderedPart {
                step,
                test,
                weak: operand_ground(weak, &run.slots, &planned.observation.test),
            }),
            Err(why) => {
                unfilled.get_or_insert(why);
                parts.push(OrderedPart {
                    step,
                    test: Test::Occurs,
                    weak: None,
                });
            }
        }
    }
    let line = line.ordered(parts);
    Ok(match unfilled {
        Some(why) if line.unfilled.is_none() => line.unfilled(why),
        _ => line,
    })
}

/// The event line of one observer under a slot.
fn observed_line(
    run: &Run,
    cx: &Context,
    observer: &Observer,
    kind: EventKind,
    place: (usize, usize),
    iters: &[Iter],
) -> Result<EventLine, EngineError> {
    let ObservedSource::Reading(reading) = &observer.observation.source else {
        return Err(lost_place());
    };
    let shape = Shape {
        step: rewrite(&observer.step, iters),
        mode: judge::window_mode(observer.mode),
        kind,
        place,
        slot: None,
        notes: Vec::new(),
    };
    event_line(run, cx, shape, reading, Some(&observer.observation.test))
}

/// The event lines of a slot, each at `(0, its entry)`: its event observers, its `let` lines of
/// an event reading and its ordered expectations, as a slot's lines ([`EventLine::in_slot`]).
fn event_lines(
    run: &Run,
    cx: &Context,
    slot: &StepSlot,
    iters: &[Iter],
) -> Result<Vec<EventLine>, EngineError> {
    if cx.live() {
        return carriers(run, cx, &rewrite(&slot.step, iters));
    }
    let mut lines = Vec::new();
    for (e, entry) in slot.entries.iter().enumerate() {
        let line = match entry {
            SlotEntry::Observer(observer) => {
                let ObservedSource::Reading(reading) = &observer.observation.source else {
                    continue;
                };
                if reading.class != ReadingClass::Event {
                    continue;
                }
                let kind = match (observer.mode, &observer.hold) {
                    (ObserveMode::Expect, None) => EventKind::Expect,
                    (ObserveMode::Never, None) => EventKind::Never,
                    _ => return Err(mismatch(&reading.role)),
                };
                observed_line(run, cx, observer, kind, (0, e), iters)?
            }
            SlotEntry::Let(planned) => {
                let ObservedSource::Reading(reading) = &planned.reading else {
                    continue;
                };
                if reading.class != ReadingClass::Event {
                    continue;
                }
                let shape = Shape {
                    step: rewrite(&planned.step, iters),
                    mode: Mode::Let,
                    kind: EventKind::Let,
                    place: (0, e),
                    slot: Some(planned.slot),
                    notes: Vec::new(),
                };
                event_line(run, cx, shape, reading, None)?
            }
            SlotEntry::Ordered(ordered) => ordered_line(run, cx, ordered, (0, e), iters)?,
            SlotEntry::EndRead(_) => continue,
        };
        lines.push(line.in_slot());
    }
    Ok(lines)
}

/// The lines of a live test's slot before anything is asked for ([`SlotRun::tape`]).
fn carriers(run: &Run, cx: &Context, step: &StepRef) -> Result<Vec<EventLine>, EngineError> {
    let mut lines = Vec::new();
    for opened in &run.opened {
        let kind = cx.kind(&opened.role)?;
        for reading in &kind.readings {
            let offered = reading
                .group
                .as_ref()
                .is_none_or(|group| opened.groups.contains(group));
            let field = reading
                .default_field
                .clone()
                .or_else(|| reading.fields.first().map(|field| field.name.clone()));
            let Some(field) = field.filter(|_| {
                offered
                    && reading.class == ReadingClass::Event
                    && reading.derived.is_none()
                    && !kind.resources.is_sensitive(&reading.name)
            }) else {
                continue;
            };
            let line = EventLine::new(
                step.clone(),
                Mode::Expect,
                EventKind::Expect,
                opened.role.clone(),
                reading.name.clone(),
                field,
                Vec::new(),
                Test::Occurs,
                None,
                Vec::new(),
                None,
                Vec::new(),
                (0, lines.len()),
            );
            lines.push(line.in_slot());
        }
    }
    Ok(lines)
}

/// A line a live test asks for in its open slot (ADR 0076): it is judged over the slot's
/// `[S, E]` as a line under `slot` in the plan is, what came since the slot was armed counted.
pub(super) fn add_live(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    entry: SlotEntry,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let slot = section
        .frames
        .iter_mut()
        .rev()
        .find_map(|frame| frame.slot.as_deref_mut())
        .filter(|slot| slot.phase == SlotPhase::Lines)
        .ok_or_else(lost_place)?;
    let observer = match entry {
        SlotEntry::EndRead(read) => {
            slot.lines.push(SlotLine::EndRead(Box::new(EndReadLine {
                step: read.step.clone(),
                planned: read,
                judged: None,
            })));
            if slot.paused {
                pause(slot, &mut run.slots, run.now);
            }
            return Ok(());
        }
        SlotEntry::Observer(observer) => observer,
        _ => return Err(lost_place()),
    };
    let ObservedSource::Reading(reading) = &observer.observation.source else {
        return Err(lost_place());
    };
    let new = slot.lines.len();
    let (at, line) = if observer.mode == ObserveMode::Expect {
        let key = observed_key(reading);
        let group = match slot.asked.iter().position(|(_, group)| group.key == key) {
            Some(group) => group,
            None => {
                let lines = Vec::new();
                slot.asked.push((new, OrderedExpect { key, lines }));
                slot.asked.len() - 1
            }
        };
        let (at, group) = slot.asked.get_mut(group).ok_or_else(lost_place)?;
        group.lines.push(observer.clone());
        let line = if group.lines.len() == 1 {
            observed_line(run, cx, &observer, EventKind::Expect, (0, *at), &[])?
        } else {
            ordered_line(run, cx, group, (0, *at), &[])?
        };
        (*at, line)
    } else {
        let line = observed_line(run, cx, &observer, EventKind::Never, (0, new), &[])?;
        (new, line)
    };
    let line = line.in_slot();
    let line = match slot.tape.iter().find(|carrier| line.follows(carrier)) {
        Some(carrier) => line.adopt(carrier),
        None => line,
    };
    let span = Span {
        start: slot.start,
        end: slot.end,
    };
    let line = open_event(run, cx, line, span, out)?;
    match slot.lines.get_mut(at) {
        Some(had) => *had = line,
        None => slot.lines.push(line),
    }
    if slot.paused {
        pause(slot, &mut run.slots, run.now);
    }
    Ok(())
}

/// A slot step was entered (its `enter` written, its frame pushed): its slot begins to open.
/// A slot planned on the grid takes how the slot before it ended and the event lines that slot
/// prepared (`chain`); any other starts a chain and arms its event lines now. The slot opens when
/// they are armed ([`opening`]).
pub(super) fn begin(
    run: &Run,
    cx: &Context,
    section: &mut Section,
    slot: &StepSlot,
    length: Nanos,
    chain: Option<Box<Chain>>,
    iters: &[Iter],
) -> Result<(), EngineError> {
    let (previous, prepared) = match chain {
        Some(chain) if slot.anchor == PlannedAnchor::Grid => (Some(chain.previous), chain.armed),
        _ => (None, None),
    };
    // A line the slot before prepared with a value that held none then (a name a `let` of that
    // slot fills in its hold, X3: a value is taken when the walk reaches its line) is made again
    // now, with the values the slot is entered with, and armed now; the other prepared lines are
    // armed already (round 3 of package SLOT-N2, J192).
    let (ready, armed) = match prepared {
        Some(prepared) if prepared.lines.iter().any(|line| line.unfilled.is_some()) => {
            let stale: Vec<(usize, usize)> = prepared
                .lines
                .iter()
                .filter(|line| line.unfilled.is_some())
                .map(|line| line.place)
                .collect();
            let ready: Vec<EventLine> = prepared
                .lines
                .into_iter()
                .filter(|line| line.unfilled.is_none())
                .collect();
            let again: Vec<EventLine> = event_lines(run, cx, slot, iters)?
                .into_iter()
                .filter(|line| stale.contains(&line.place))
                .collect();
            (ready, Some(Box::new(Arming::new(again))))
        }
        Some(prepared) => (Vec::new(), Some(prepared)),
        None => {
            let lines = event_lines(run, cx, slot, iters)?;
            (
                Vec::new(),
                (!lines.is_empty()).then(|| Box::new(Arming::new(lines))),
            )
        }
    };
    let frame = top(section)?;
    frame.work = Work::Arming(Then::Slot);
    frame.armed = armed;
    frame.slot = Some(Box::new(SlotRun {
        step: rewrite(&slot.step, iters),
        length: length.0,
        previous,
        anchor: SlotAnchor::Start,
        start: run.now,
        end: run.now,
        arrived: run.now,
        lines: Vec::new(),
        phase: SlotPhase::Opening,
        paused: false,
        lines_done: None,
        next_ready: None,
        held_done: false,
        held_to: None,
        overrun: None,
        running: None,
        next_slot: None,
        next: None,
        end_read: None,
        ready,
        tape: Vec::new(),
        asked: Vec::new(),
    }));
    Ok(())
}

/// The slot of the top frame opens once its event lines are armed: `false` while an exchange of
/// the arming is outstanding.
pub(super) fn opening(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let frame = top(section)?;
    if let Some(arming) = frame.armed.as_deref_mut()
        && arming_step(run, cx, arming, out)?
    {
        return Ok(false);
    }
    open(run, cx, section, out)?;
    Ok(true)
}

/// The slot of the top frame opens now (`hbs_engine.md` "SLOT-C", the anchor table): its start
/// from the slot before it and the instant it is ready, its polled lines sampling from S (or
/// now, when S is past: the grid), its event lines judging over `[S, E]`, the items they held
/// since their barriers counted.
fn open(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let iters = iters(&section.frames);
    let frame = top(section)?;
    let planned = planned(cx, frame)?;
    let mut armed = frame
        .armed
        .take()
        .map(|arming| arming.lines)
        .unwrap_or_default();
    frame.work = Work::Start;
    let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
    armed.append(&mut slot.ready);
    let SlotStart { anchor, start } = slot_start(slot.previous.as_ref(), run.now);
    let end = Nanos(start.0.saturating_add(slot.length));
    slot.anchor = anchor;
    slot.start = start;
    slot.end = end;
    let span = Span { start, end };
    let first = start.max(run.now);
    let mut lines = Vec::with_capacity(planned.entries.len());
    for (e, entry) in planned.entries.iter().enumerate() {
        if let Some(at) = armed.iter().position(|line| line.place == (0, e)) {
            let line = armed.remove(at);
            lines.push(open_event(run, cx, line, span, out)?);
            continue;
        }
        let line = match entry {
            SlotEntry::Observer(observer) => {
                let kind = match (observer.mode, &observer.hold) {
                    (ObserveMode::Expect, Some(hold)) => match value::resolve(hold, &run.slots) {
                        Ok(resolved) => match super::nanos(&resolved.value) {
                            Some(hold) => Ok(Kind::Hold(hold.0)),
                            None => Err(Unfilled::Errored),
                        },
                        Err(why) => Err(why),
                    },
                    (ObserveMode::Expect, None) => Ok(Kind::Expect),
                    (ObserveMode::Always, _) => Ok(Kind::Always),
                    (ObserveMode::Never, _) => Ok(Kind::Never),
                };
                polled(
                    run,
                    cx,
                    rewrite(&observer.step, &iters),
                    judge::window_mode(observer.mode),
                    kind,
                    &observer.observation.source,
                    Some(&observer.observation.test),
                    None,
                    (span, first),
                )?
            }
            SlotEntry::Let(planned) => polled(
                run,
                cx,
                rewrite(&planned.step, &iters),
                Mode::Let,
                Ok(Kind::Let),
                &planned.reading,
                None,
                Some(planned.slot),
                (span, first),
            )?,
            SlotEntry::EndRead(read) => SlotLine::EndRead(Box::new(EndReadLine {
                step: rewrite(&read.step, &iters),
                planned: read.clone(),
                judged: None,
            })),
            // An ordered expectation is an event line, armed above.
            SlotEntry::Ordered(_) => return Err(lost_place()),
        };
        lines.push(line);
    }
    let frame = top(section)?;
    let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
    slot.lines = lines;
    slot.tape = armed;
    slot.phase = SlotPhase::Lines;
    Ok(())
}

/// An event line of a slot opens over `span`: one whose value is a name that holds none is
/// settled at once (X3); what one decides as it opens is kept.
fn open_event(
    run: &mut Run,
    cx: &Context,
    mut line: EventLine,
    span: Span,
    out: &mut Vec<Effect>,
) -> Result<SlotLine, EngineError> {
    if let Some(why) = line.unfilled {
        if let Some(slot) = line.slot {
            run.slots.set(slot, Slot::Missing(why));
        }
        return Ok(settled(line.verdict_lines(), why, line.slot.is_some()));
    }
    let watermark = watermark_of(run, line.stream);
    if let Some(outcome) = line.open(span, watermark) {
        outcome_lines(run, cx, &mut line, outcome, out)?;
    }
    Ok(SlotLine::Watcher(Watcher::Event(Box::new(line))))
}

/// The verdict lines of a slot's line that reads a name holding no value (X3): not evaluated
/// after a failed `let`, an error after an erred one. A `let` gives no verdict line.
fn settled(lines: Vec<(StepRef, Mode)>, why: Unfilled, is_let: bool) -> SlotLine {
    if is_let {
        return SlotLine::Settled(Vec::new());
    }
    let judged = match why {
        Unfilled::Failed => Judgement::not_evaluated(NotEvaluatedReason::EarlierFailure),
        Unfilled::Errored => Judgement::bare_error(),
    };
    SlotLine::Settled(
        lines
            .into_iter()
            .map(|(step, mode)| (step, mode, judged.clone()))
            .collect(),
    )
}

/// A polled line of a slot over `span`, sampling from `first`: as a window's polled line.
#[expect(
    clippy::too_many_arguments,
    reason = "the parts of one polled line as the plan gives them"
)]
fn polled(
    run: &mut Run,
    cx: &Context,
    step: StepRef,
    mode: Mode,
    kind: Result<Kind, Unfilled>,
    source: &ObservedSource,
    test: Option<&hbs_plan::PlanTestExpr>,
    slot: Option<SlotId>,
    (span, first): (Span, Nanos),
) -> Result<SlotLine, EngineError> {
    let level = Level::of(cx, source)?;
    let resolved = kind.and_then(|kind| {
        let (test, weak) = match test {
            Some(test) => value::resolve_test(test, &run.slots)
                .map(|(resolved, weak)| (resolved, operand_ground(weak, &run.slots, test)))?,
            None => (Test::Occurs, None),
        };
        let (args, _) = value::resolve_args(&level.args, &run.slots)?;
        Ok((kind, test, weak, args))
    });
    let (kind, test, weak, args) = match resolved {
        Ok(resolved) => resolved,
        Err(why) => {
            if let Some(slot) = slot {
                run.slots.set(slot, Slot::Missing(why));
            }
            return Ok(settled(vec![(step, mode)], why, slot.is_some()));
        }
    };
    Ok(SlotLine::Watcher(Watcher::Polled(Box::new(Polled {
        step,
        mode,
        cause: ReadCause::Window,
        line: level.line(cx, kind, span, first)?,
        role: level.role,
        reading: level.reading,
        field: level.field,
        args,
        test,
        weak,
        not_known: level.not_known,
        handle: level.handle,
        slot,
        deferred: true,
        kept: None,
    }))))
}

/// A line of the top frame's step begins: it is the line that runs at E while it began at or
/// before E.
pub(super) fn note_line(
    section: &mut Section,
    step: StepRef,
    now: Nanos,
) -> Result<(), EngineError> {
    if let Some(slot) = top(section)?.slot.as_deref_mut()
        && slot.phase == SlotPhase::Lines
        && now <= slot.end
    {
        slot.running = Some(step);
    }
    Ok(())
}

/// The top frame's step whose last line is done notes the instant (`lines_done`), before any
/// sample of that instant is read.
pub(super) fn note_lines_done(
    cx: &Context,
    section: &mut Section,
    now: Nanos,
) -> Result<(), EngineError> {
    let Some(frame) = section.frames.last_mut() else {
        return Ok(());
    };
    let Frame {
        path,
        next,
        work,
        slot,
        ..
    } = frame;
    let Some(slot) = slot.as_deref_mut() else {
        return Ok(());
    };
    if slot.phase == SlotPhase::Lines
        && slot.lines_done.is_none()
        && matches!(work, Work::Start)
        && *next >= block(cx, path)?.len()
    {
        slot.lines_done = Some(now);
    }
    Ok(())
}

/// The step's lines are done: the slot of the top frame ends.
pub(super) fn lines_ended(section: &mut Section, now: Nanos) -> Result<bool, EngineError> {
    let Some(slot) = top(section)?.slot.as_deref_mut() else {
        return Ok(false);
    };
    if slot.phase != SlotPhase::Lines {
        return Ok(false);
    }
    slot.lines_done.get_or_insert(now);
    slot.phase = SlotPhase::Ending;
    Ok(true)
}

/// The next step of the top frame's slot after its lines (`hbs_engine.md` "SLOT-C", 걷기 2 to
/// 6): the next slot of the grid prepared, the hold to E (none when the slot overran), the last
/// samples of its polled lines, its event lines judged at their end, its end reads one by one,
/// then its lines written and its step left. Each exchange or wait returns; the next step goes
/// on.
pub(super) fn ending(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    watches: &[Watcher],
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let iters = iters(&section.frames);
    if !prepared(run, cx, section, &iters, out)? {
        return Ok(());
    }
    // The hold.
    let slot = top(section)?.slot.as_deref_mut().ok_or_else(lost_place)?;
    if !slot.held_done {
        let overrun = slot_overrun(&slot.facts());
        if overrun.is_none() && run.now < slot.end {
            let end = slot.end;
            let found = candidates(watches, Some(section));
            return wait_for(run, &found, Some(end), out);
        }
        // The hold is released now: a pause in it that took it past E is an overrun (J192).
        let overrun = overrun.or_else(|| {
            slot_overrun(&SlotFacts {
                released: Some(run.now),
                ..slot.facts()
            })
        });
        slot.overrun = overrun;
        slot.held_to = overrun.is_none().then_some(run.now);
        slot.held_done = true;
    }
    // The last samples of its polled lines.
    let pending = slot.lines.iter().any(
        |line| matches!(line, SlotLine::Watcher(Watcher::Polled(polled)) if !polled.line.decided()),
    );
    if pending {
        let found = candidates(watches, Some(section));
        if found.iter().any(|(_, next)| *next <= run.now) {
            // Due now: the walk's next step reads it.
            return Ok(());
        }
        return wait_for(run, &found, None, out);
    }
    // Its event lines at their end.
    for line in &mut slot.lines {
        if let SlotLine::Watcher(Watcher::Event(line)) = line
            && !line.decided()
        {
            let watermark = watermark_of(run, line.stream);
            if let Some(outcome) = line.at_end(watermark) {
                outcome_lines(run, cx, line, outcome, out)?;
            }
        }
    }
    // Its end reads, one at a time.
    if read_next(run, cx, section, out)? {
        return Ok(());
    }
    finish(run, cx, section, ctx, out)
}

/// The next slot of the grid is prepared before the hold: its event lines are armed, after this
/// slot's lines (`true` when the preparation is done or there is none).
fn prepared(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    iters: &[Iter],
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let frame = top(section)?;
    let ready = frame
        .slot
        .as_deref()
        .ok_or_else(lost_place)?
        .next_ready
        .is_some();
    if ready {
        return Ok(true);
    }
    if !matches!(frame.work, Work::Arming(Then::Prepare)) {
        let next = next_slot(cx, &section.frames)?;
        let frame = top(section)?;
        let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
        let lines = if cx.live() {
            // Whether a slot comes next is known only when the program asks for it.
            carriers(run, cx, &slot.step)?
        } else {
            let Some(next) = next else {
                slot.next_ready = slot.lines_done;
                return Ok(true);
            };
            slot.next_slot = Some(rewrite(&next.step, iters));
            event_lines(run, cx, next, iters)?
        };
        if lines.is_empty() {
            slot.next_ready = Some(run.now);
            return Ok(true);
        }
        frame.armed = Some(Box::new(Arming::new(lines)));
        frame.work = Work::Arming(Then::Prepare);
    }
    let frame = top(section)?;
    let arming = frame.armed.as_deref_mut().ok_or_else(lost_place)?;
    if arming_step(run, cx, arming, out)? {
        return Ok(false);
    }
    frame.work = Work::Start;
    let armed = frame.armed.take();
    let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
    slot.next = armed;
    slot.next_ready = Some(run.now);
    Ok(true)
}

/// The slot of the next node of the parent list, when that node is a slot step planned on the
/// grid (the step right after this one in the same list).
fn next_slot<'c>(cx: &'c Context, frames: &[Frame]) -> Result<Option<&'c StepSlot>, EngineError> {
    let Some(parent) = frames.len().checked_sub(2).and_then(|at| frames.get(at)) else {
        return Ok(None);
    };
    let nodes = block(cx, &parent.path)?;
    Ok(match nodes.get(parent.next + 1).map(|node| &node.kind) {
        Some(PlanNodeKind::Step(PlanStep {
            slot: Some(slot), ..
        })) if slot.anchor == PlannedAnchor::Grid => Some(slot),
        _ => None,
    })
}

/// Asks for the next end read not read yet (`true`), or `false` when none is left. A read the
/// guard refuses, or whose value is a name that holds none, is judged at once.
fn read_next(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    loop {
        let frame = top(section)?;
        let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
        let window = TimeSpan {
            start: slot.start,
            end: slot.end,
        };
        let Some((index, read)) =
            slot.lines
                .iter()
                .enumerate()
                .find_map(|(index, line)| match line {
                    SlotLine::EndRead(read) if read.judged.is_none() => Some((index, read.clone())),
                    _ => None,
                })
        else {
            return Ok(false);
        };
        let observation = &read.planned.observation;
        let level = Level::of(cx, &observation.source)?;
        let resolved =
            value::resolve_test(&observation.test, &run.slots).and_then(|(test, weak)| {
                let (args, _) = value::resolve_args(&level.args, &run.slots)?;
                Ok((
                    test,
                    operand_ground(weak, &run.slots, &observation.test),
                    args,
                ))
            });
        let judged = match resolved {
            Err(Unfilled::Failed) => Judgement::not_evaluated(NotEvaluatedReason::EarlierFailure),
            Err(Unfilled::Errored) => Judgement::bare_error(),
            Ok((test, weak, args)) => {
                let asked = ask_level(
                    run,
                    cx,
                    &level.role,
                    &level.reading,
                    &args,
                    level.handle,
                    ReadCause::Line,
                    CallCause::Line,
                    read.step.clone(),
                    out,
                )?;
                if !matches!(asked, Asked::Refused) {
                    top(section)?.work = Work::EndReading(Box::new(EndReading {
                        index,
                        field: level.field,
                        not_known: level.not_known,
                        test,
                        weak,
                    }));
                    if let Asked::State(received, _) = asked {
                        // A session's state: what the engine knows at the slot's end.
                        let at = TimeSpan {
                            start: run.now,
                            end: run.now,
                        };
                        end_read_answered(section, &received, at)?;
                    }
                    return Ok(true);
                }
                // The guard refused the read: its `read` line says why, and the line errs.
                Judgement {
                    window: Some(window),
                    ..Judgement::bare_error()
                }
            }
        };
        let erred = judged.verdict == Verdict::Error;
        let slot = top(section)?.slot.as_deref_mut().ok_or_else(lost_place)?;
        if let Some(SlotLine::EndRead(read)) = slot.lines.get_mut(index) {
            read.judged = Some(judged);
        }
        if erred {
            // An error stops the part at once (J192 judgment 7): no other read is asked; the
            // walk's next step finds it ([`erred`]).
            return Ok(true);
        }
    }
}

/// The answer to an end read of the top frame's slot (`hbs_engine.md` "SLOT-C", 걷기 5): judged
/// as an `expect` outside a window, over the slot's `[S, E]`, its evidence the read's interval,
/// with how late its request came after E. The next slot after an end read starts at the reply
/// of the last one (A4).
pub(super) fn end_read_answered(
    section: &mut Section,
    received: &Received,
    at: TimeSpan,
) -> Result<(), EngineError> {
    let frame = top(section)?;
    let Work::EndReading(reading) = std::mem::replace(&mut frame.work, Work::Start) else {
        return Err(lost_place());
    };
    let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
    let judged = judge::check(
        Against {
            field: &reading.field,
            not_known: &reading.not_known,
            test: &reading.test,
            weak_operand: reading.weak,
        },
        received,
        at,
    );
    let judged = Judgement {
        window: Some(TimeSpan {
            start: slot.start,
            end: slot.end,
        }),
        read_late: Some(at.start.0.saturating_sub(slot.end.0)),
        ..judged
    };
    slot.end_read = Some(at.end);
    match slot.lines.get_mut(reading.index) {
        Some(SlotLine::EndRead(read)) => {
            read.judged = Some(judged);
            Ok(())
        }
        _ => Err(lost_place()),
    }
}

/// The slot of the top frame is over: its verdict lines in line order (each with `slot_overrun`
/// when it overran), its `slot` line, how it ended for the slot step after it, and its step
/// left; or stopped, when a line of it failed or erred (design 6.7: the stop comes at the slot's
/// end, `on fail continue` goes on with the next step).
fn finish(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let frame = top(section)?;
    let slot = frame.slot.as_deref_mut().ok_or_else(lost_place)?;
    let (decided, undecided) = slot.verdicts();
    if !undecided.is_empty() {
        return Err(lost_place());
    }
    let overran = slot.overrun.is_some();
    let mut stop: Option<Stop> = None;
    let mut failed: Option<StepRef> = None;
    let mut stopping = Vec::new();
    for (step, mode, mut judged) in decided {
        if overran {
            judged.notes.push(VerdictNote::SlotOverrun);
        }
        if let Some(found) = stop_of(ctx, judged.verdict, false) {
            failed.get_or_insert_with(|| step.clone());
            stopping.push(step.clone());
            stop = Some(match stop {
                Some(Stop::Error) => Stop::Error,
                Some(_) if found == Stop::Error => Stop::Error,
                Some(earlier) => earlier,
                None => found,
            });
        }
        verdict(out, cx, step, mode, judged);
    }
    // A stop at the slot's end writes its `slot` line right before its step's `leave` ([`cut`]):
    // a debugger's pause at that failure comes between them (J192).
    if stop.is_some() {
        slot.phase = SlotPhase::Judged;
    } else {
        record(out, EventBody::Slot(slot.line(cx, run.now)));
        slot.phase = SlotPhase::Over;
    }
    let chain = Chain {
        previous: PreviousSlot {
            nominal_end: slot.end,
            overran,
            paused: slot.paused,
            end_read: slot.end_read,
        },
        armed: slot.next.take(),
    };
    let parent = section
        .frames
        .len()
        .checked_sub(2)
        .and_then(|at| section.frames.get_mut(at))
        .ok_or_else(lost_place)?;
    parent.chain = Some(Box::new(chain));
    if let Some(stop) = stop {
        for step in stopping {
            section.note_line(step);
        }
        if ctx.part.needs_pass()
            && let Some(step) = failed
        {
            section.setup_failure.get_or_insert_with(|| Box::new(step));
        }
        if stop_now(run, cx, section, ctx, stop, Some(Vec::new()), out)? {
            return Ok(());
        }
        // Nothing stopped: the `slot` line, then the step is left.
        let slot = top(section)?.slot.as_deref_mut().ok_or_else(lost_place)?;
        record(out, EventBody::Slot(slot.line(cx, run.now)));
        slot.phase = SlotPhase::Over;
    }
    let frame = section.frames.pop().ok_or_else(lost_place)?;
    if let Some(scope) = frame.scope {
        leave(
            out,
            scope.step,
            scope.kind,
            Flow::RanToEnd,
            run.now,
            cx.clock(),
        );
        after_child(run, cx, section, ctx, out)?;
    }
    Ok(())
}

/// A frame with an open slot is left before the slot's end (a stop, the run's end, a failure of
/// a line above the slot's lines): its decided lines with their verdicts, the lines not decided
/// not evaluated for `reason` (none for a cleanup the end skips, whose lines are not written),
/// then its `slot` line: without a hold, an overrun when E is past. Nothing for a slot written
/// already; a slot still opening has no `slot` line, and its lines are not evaluated.
pub(super) fn cut(
    frame: &Frame,
    cx: &Context,
    reason: Option<NotEvaluatedReason>,
    now: Nanos,
    iters: &[Iter],
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let Some(slot) = frame.slot.as_deref() else {
        return Ok(());
    };
    match slot.phase {
        SlotPhase::Over => {}
        // Its verdict lines are written; its `slot` line comes now, before the `leave`.
        SlotPhase::Judged => record(out, EventBody::Slot(slot.line(cx, now))),
        SlotPhase::Opening => {
            if let Some(reason) = reason {
                let mut lines = Vec::new();
                planned_lines(planned(cx, frame)?, iters, &mut lines);
                not_evaluated(out, lines, reason);
            }
        }
        SlotPhase::Lines | SlotPhase::Ending => {
            let mut line = slot.clone();
            if !line.held_done && now > line.end {
                line.lines_done.get_or_insert(now);
                line.next_ready.get_or_insert(now);
                line.overrun = slot_overrun(&line.facts());
            }
            let (decided, undecided) = slot.verdicts();
            for (step, mode, mut judged) in decided {
                if line.overrun.is_some() {
                    judged.notes.push(VerdictNote::SlotOverrun);
                }
                verdict(out, cx, step, mode, judged);
            }
            if let Some(reason) = reason {
                not_evaluated(out, undecided, reason);
            }
            record(out, EventBody::Slot(line.line(cx, now)));
        }
    }
    Ok(())
}

/// The names of the `let` lines of a frame's slot that got no value, when the frame is left
/// before the slot's end.
pub(super) fn cut_lets(
    frame: &Frame,
    cx: &Context,
    out: &mut Vec<SlotId>,
) -> Result<(), EngineError> {
    let Some(slot) = frame.slot.as_deref() else {
        return Ok(());
    };
    match slot.phase {
        SlotPhase::Over | SlotPhase::Judged => {}
        SlotPhase::Opening => planned_lets(planned(cx, frame)?, out),
        SlotPhase::Lines | SlotPhase::Ending => out.extend(slot.unfilled_lets()),
    }
    Ok(())
}

/// An error of a line of an open slot stops the part at once (round 3 of package SLOT-N2, J192
/// judgment 7): it is not kept for the slot's end as a failure is. The stop cuts the slot
/// ([`cut`]): its decided lines with their verdicts, the others not evaluated, its `slot` line.
pub(super) fn erred(section: &mut Section, ctx: Ctx, now: Nanos) {
    if section.halt.is_some() {
        return;
    }
    let found = section.frames.iter().find_map(|frame| {
        frame
            .slot
            .as_deref()
            .filter(|slot| slot.open())
            .and_then(SlotRun::erred)
    });
    if let Some(step) = found {
        note_stop(section, ctx, Verdict::Error, step, false, now);
    }
}

/// Where the run stands in a frame whose step's lines are done and whose slot is not over (it
/// holds, reads its end reads, or stops at its end): its `slot` line.
pub(super) fn standing(frame: &Frame) -> Option<StepRef> {
    frame
        .slot
        .as_deref()
        .filter(|slot| {
            matches!(
                slot.phase,
                SlotPhase::Lines | SlotPhase::Ending | SlotPhase::Judged
            )
        })
        .map(|slot| slot.step.clone())
}

/// Whether a line of the top frame's open slot erred: its step's first line does not begin.
pub(super) fn top_erred(section: &mut Section) -> Result<bool, EngineError> {
    Ok(top(section)?
        .slot
        .as_deref()
        .is_some_and(|slot| slot.open() && slot.erred().is_some()))
}

/// A pause between two slots of the grid (round 3 of package SLOT-N2, J192): the slot after it
/// starts where the walk is after the pause (`after_pause`), not on the grid.
pub(super) fn pause_chain(chain: &mut Chain) {
    chain.previous.paused = true;
}

/// A pause while a slot is open (design 8, `hbs_engine.md` "SLOT-C"): its lines not decided are
/// inconclusive (`paused_in_window`), kept for its end, and the slot after it starts where the
/// walk reaches it (`after_pause`).
pub(super) fn pause(slot: &mut SlotRun, slots: &mut value::Slots, now: Nanos) {
    if slot.phase == SlotPhase::Opening {
        // A pause before it opened: it starts where the walk is after the pause (J192).
        if let Some(previous) = slot.previous.as_mut() {
            previous.paused = true;
        }
        return;
    }
    if !slot.open() {
        return;
    }
    slot.paused = true;
    let window = TimeSpan {
        start: slot.start,
        end: slot.end,
    };
    for line in &mut slot.lines {
        match line {
            SlotLine::Watcher(Watcher::Polled(polled)) => {
                if let Some(judged) = polled.line.pause() {
                    if let Some(slot) = polled.slot {
                        slots.set(slot, Slot::Missing(Unfilled::Failed));
                    }
                    polled.kept = Some(Box::new(judged));
                }
            }
            SlotLine::Watcher(Watcher::Event(line)) => {
                if let Some(outcome) = line.pause(now) {
                    if let Some(slot) = line.slot {
                        slots.set(slot, Slot::Missing(Unfilled::Failed));
                    }
                    line.kept = Some(outcome);
                }
            }
            SlotLine::EndRead(read) if read.judged.is_none() => {
                read.judged = Some(Judgement {
                    window: Some(window),
                    ..Judgement::bare(Verdict::Inconclusive(InconclusiveReason::PausedInWindow))
                });
            }
            SlotLine::EndRead(_) | SlotLine::Settled(_) => {}
        }
    }
}

/// The event lines of a frame's slot and of the next slot it prepared, and of the next slot its
/// list's last slot prepared (the chain): the lines a stream message reaches there.
pub(super) fn event_lines_mut<'f>(
    slot: &'f mut Option<Box<SlotRun>>,
    chain: &'f mut Option<Box<Chain>>,
) -> Vec<&'f mut EventLine> {
    let mut lines = Vec::new();
    if let Some(slot) = slot.as_deref_mut() {
        let open = slot.open();
        let SlotRun {
            ready,
            lines: own,
            next,
            tape,
            ..
        } = slot;
        lines.extend(ready.iter_mut());
        lines.extend(tape.iter_mut());
        if open {
            for line in own {
                if let SlotLine::Watcher(Watcher::Event(line)) = line {
                    lines.push(&mut **line);
                }
            }
        }
        if let Some(next) = next.as_deref_mut() {
            lines.extend(next.lines.iter_mut());
        }
    }
    if let Some(armed) = chain
        .as_deref_mut()
        .and_then(|chain| chain.armed.as_deref_mut())
    {
        lines.extend(armed.lines.iter_mut());
    }
    lines
}
