//! The slot of a step in a plan (contract change SLOT-C, ADR 0067; `hbs_plan.md`, "SLOT-C"):
//! the length and the planned anchor of a step's `slot W`, the lines under it, an ordered
//! expectation (`then`) with the key it watches, and an end read (`expect C at end`).
//!
//! The types are the contract's plain data (contract 25: fixtures write them as literals and
//! consumers match them). The binder makes them (package SLOT-N1): a step whose first line is
//! `slot W` has a [`StepSlot`] ([`PlanStep::slot`](crate::PlanStep::slot)), and the findings of
//! `hbs_plan.md` "SLOT-C" (`slot-length`, `slot-overrun`, `then-other-source`,
//! `then-needs-event`, `at-end-needs-level`, `ask-in-slot`, `operator-in-slot`) say why a slot
//! line does not bind.

use hbs_schema::{Name, Nanos, StepRef, Value};
use hbs_script::{Condition, Node, NodeKind, Operand, slot::Slot};
use hbs_text::ByteRange;

use crate::bind::{Binder, Ctx};
use crate::kind::PlanKind;
use crate::node::{
    Observation, ObserveMode, ObservedReading, ObservedSource, Observer, PlanLet, PlanNode,
    PlanNodeKind, PlanValue,
};
use crate::plan::SourceMap;
use crate::value::Known;

/// `slot W` and the lines under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepSlot {
    /// The step of the `slot` line: the step's own path (package SLOT-N2: the engine's `slot`
    /// line and an overrun's next slot name it).
    pub step: StepRef,
    /// The `slot` line.
    pub source: SourceMap,
    /// `W` as written: a duration above zero, or a name the run fills in with one.
    pub length: PlanValue,
    pub anchor: PlannedAnchor,
    /// The lines under the `slot` line, in line order.
    pub entries: Vec<SlotEntry>,
}

/// Where the plan places the start of a slot (design 6.5). The run may start it later: after
/// an overran slot, an end read or a pause it takes the instant it reached (`hbs_engine.md`
/// "SLOT-C"); the plan does not know that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlannedAnchor {
    /// The instant the slot's observers are prepared: the first slot of a chain.
    Start,
    /// The nominal end of the previous sibling step's slot in the same body (the grid).
    Grid,
}

/// One line under a `slot` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotEntry {
    /// `expect`, `always`, `never` (with `for D`), judged over [S, S + W].
    Observer(Observer),
    /// An event `expect` and its `then` lines.
    Ordered(OrderedExpect),
    /// `expect C at end`: one read at S + W.
    EndRead(EndRead),
    /// `let NAME = SOURCE`: the first value in [S, S + W] named.
    Let(PlanLet),
}

/// An event `expect` line and its `then` lines (design 6.5): the k-th line is judged on the
/// k-th event of `key` in the window (assumption A2 of `scenario-csv.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderedExpect {
    pub key: ObservedKey,
    /// The head line first, then the `then` lines in line order. Every one is an
    /// [`ObserveMode::Expect`](crate::ObserveMode::Expect) of an event, without a hold.
    pub lines: Vec<Observer>,
}

/// `expect C at end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndRead {
    pub step: StepRef,
    pub source: SourceMap,
    /// A level reading and its test.
    pub observation: Observation,
}

/// What an ordered expectation watches: the role, the reading and the values of the arguments
/// of the reading. Two keys are the same when these are; a value is compared as the value it
/// is (`0x100` is `256`, a `$dut.` value is the value read), and a name the run fills in is the
/// same only as itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedKey {
    pub role: Name,
    pub reading: Name,
    pub filters: Vec<(Name, PlanValue)>,
}

/// The key `reading` watches (`hbs_plan.md` "SLOT-C"): its role and reading, and its arguments
/// (the filters of an event, [`ObservedReading::args`]) by the order of their names, each value
/// as the value it is: a written value, a declared default and a `$dut.` value are
/// [`PlanValue::Literal`] of their value, a name the run fills in stays that name. The bound
/// reading keeps its arguments in the order they were written, then the declared defaults; the
/// one order of the names makes two keys of the same arguments equal however they are written.
pub fn observed_key(reading: &ObservedReading) -> ObservedKey {
    let mut filters: Vec<(Name, PlanValue)> = reading
        .args
        .iter()
        .map(|(name, value)| (name.clone(), compared(value)))
        .collect();
    filters.sort_by(|(one, _), (other, _)| one.as_str().cmp(other.as_str()));
    ObservedKey {
        role: reading.role.clone(),
        reading: reading.reading.clone(),
        filters,
    }
}

/// A value of a key as the value it is.
fn compared(value: &PlanValue) -> PlanValue {
    match value {
        PlanValue::Literal(value) | PlanValue::Default(value) | PlanValue::Dut { value, .. } => {
            PlanValue::Literal(value.clone())
        }
        PlanValue::Slot(slot) => PlanValue::Slot(*slot),
        PlanValue::Secret(source) => PlanValue::Secret(source.clone()),
    }
}

/// The nanoseconds of a time the plan knows: written, a declared default or a `$dut.` value.
/// `None` for a name the run fills in.
fn known_nanos(value: &PlanValue) -> Option<u64> {
    match value {
        PlanValue::Literal(Value::Quantity(time))
        | PlanValue::Default(Value::Quantity(time))
        | PlanValue::Dut {
            value: Value::Quantity(time),
            ..
        } => time.to_nanos().ok().map(|Nanos(ns)| ns),
        _ => None,
    }
}

/// The range of the source of a condition as written: the role to the last argument of a
/// reading (`BUS_B.frame id=0x100`), else the operand.
fn source_span(condition: &Condition) -> ByteRange {
    match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } => {
            let named = field.as_ref().map_or(reading.range, |field| field.range);
            let end = args
                .last()
                .map_or(named.end, |argument| argument.value.range.end);
            ByteRange {
                start: role.range.start,
                end,
            }
        }
        _ => condition.range,
    }
}

/// The key of an observer whose source is an event reading.
fn event_key(observer: &Observer) -> Option<ObservedKey> {
    match &observer.observation.source {
        ObservedSource::Reading(reading) if reading.class == hbs_catalog::ReadingClass::Event => {
            Some(observed_key(reading))
        }
        _ => None,
    }
}

/// A bound `slot W`: the slot, the known length in nanoseconds (`None` when the run fills it
/// in) and the range of the written length.
pub(crate) type BoundSlot = (StepSlot, Option<u64>, ByteRange);

impl<'a> Binder<'a> {
    /// `slot W` of the step whose lines `ctx` binds, and the lines under it (`hbs_plan.md`
    /// "SLOT-C"): `W` is a duration (the rules of a `within` length), and a known `W` of zero
    /// is `slot-length` on the value. `None` when the length does not bind.
    pub(crate) fn step_slot(
        &mut self,
        ctx: &Ctx,
        line: &'a Node,
        slot: &'a Slot,
        anchor: PlannedAnchor,
    ) -> Option<BoundSlot> {
        let length = self.duration(ctx, &slot.length);
        let entries = self.entries(ctx, line, None, false, false);
        let length = length?;
        let zero = |value: &Value| matches!(value, Value::Quantity(time) if time.to_nanos() == Ok(Nanos(0)));
        let mut refused = false;
        match &length.known {
            Known::One(value) if zero(value) => {
                self.report(ctx, PlanKind::SlotLength, length.range);
                refused = true;
            }
            Known::Each(located) => {
                for at in located.iter().filter(|at| zero(&at.value)) {
                    self.findings
                        .report(at.file, PlanKind::SlotLength, at.range);
                    refused = true;
                }
            }
            _ => {}
        }
        if refused {
            return None;
        }
        let (step, source) = self.place(ctx.file, line, &ctx.path)?;
        let nanos = known_nanos(&length.value);
        Some((
            StepSlot {
                step,
                source,
                length: length.value,
                anchor,
                entries,
            },
            nanos,
            slot.length.range,
        ))
    }

    /// `slot-overrun` on the written length `range` (`hbs_plan.md` "SLOT-C"): the `wait` lines
    /// at the top of the step (`nodes`, outside loops and calls) add up to the known `length` or
    /// more, so on a real clock the slot always overruns. A length or a wait the run fills in
    /// leaves the sum unknown, and nothing is said.
    pub(crate) fn slot_overrun(
        &mut self,
        ctx: &Ctx,
        length: Option<u64>,
        range: ByteRange,
        nodes: &[PlanNode],
    ) {
        let Some(length) = length else {
            return;
        };
        let mut sum: u64 = 0;
        for node in nodes {
            if let PlanNodeKind::Wait { duration } = &node.kind {
                let Some(wait) = known_nanos(duration) else {
                    return;
                };
                sum = sum.saturating_add(wait);
            }
        }
        if sum >= length {
            self.report(ctx, PlanKind::SlotOverrun, range);
        }
    }

    /// An `expect` line of a window or a slot and its `then` lines (`hbs_plan.md` "SLOT-C"):
    /// every line binds as the `expect` of a window (without a hold), the ordered expectation
    /// reads an event (`then-needs-event` on a `then` line's source otherwise), and every
    /// `then` line watches the head line's key (`then-other-source` on its source otherwise).
    /// `None` when a line does not bind or a finding stands.
    pub(crate) fn ordered(
        &mut self,
        ctx: &Ctx,
        head: &'a Node,
        condition: &'a Condition,
    ) -> Option<OrderedExpect> {
        let bound = self.observer(ctx, head, ObserveMode::Expect, condition, None);
        if let Some((observer, token)) = &bound {
            self.needs_hold(ctx, head, observer, *token);
        }
        let key = bound.as_ref().and_then(|(observer, _)| event_key(observer));
        let mut complete = bound.is_some();
        let mut lines = Vec::new();
        for child in &head.children {
            self.visits = self.visits.saturating_add(1);
            let NodeKind::Then(judge) = &child.kind else {
                continue;
            };
            let Some((then, _)) =
                self.observer(ctx, child, ObserveMode::Expect, &judge.condition, None)
            else {
                complete = false;
                continue;
            };
            let span = source_span(&judge.condition);
            match (&key, event_key(&then)) {
                (Some(key), Some(then_key)) => {
                    if *key != then_key {
                        self.report(ctx, PlanKind::ThenOtherSource, span);
                        complete = false;
                    }
                }
                // A head line that did not bind says why on its own line.
                _ if bound.is_none() => {}
                _ => {
                    self.report(ctx, PlanKind::ThenNeedsEvent, span);
                    complete = false;
                }
            }
            lines.push(then);
        }
        let (head, _) = bound?;
        let key = key?;
        if !complete {
            return None;
        }
        lines.insert(0, head);
        Some(OrderedExpect { key, lines })
    }

    /// `expect C at end` under a slot (`hbs_plan.md` "SLOT-C"): one read of a level at the
    /// slot's end, bound as an `expect` outside a window is; an event is `at-end-needs-level`
    /// on the source.
    pub(crate) fn end_read(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        condition: &'a Condition,
    ) -> Option<EndRead> {
        let outer = self.current.replace(node.range);
        let source = self.source(ctx, &condition.left, node.range);
        self.current = outer;
        let source = source?;
        if source.event {
            self.report(ctx, PlanKind::AtEndNeedsLevel, source_span(condition));
            return None;
        }
        let test = self.test(ctx, &source, &condition.test)?;
        let (step, source_map) = self.place(ctx.file, node, &ctx.path)?;
        Some(EndRead {
            step,
            source: source_map,
            observation: Observation {
                source: source.source,
                test,
            },
        })
    }
}
