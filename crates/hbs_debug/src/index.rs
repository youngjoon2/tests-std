//! A static index of plan nodes. Repetitions retain one body, never one body per round.

use std::collections::HashMap;

use hbs_plan::{
    PlanNode, PlanNodeKind, PlanValue, PlanWindow, RunnablePlan, SlotId, SourceMap, WindowEntry,
};
use hbs_schema::{ScopeSeg, StepRef, Value};
use hbs_text::LineId;

use crate::{DebugError, HeadOf, NotSettable, Resolution};

#[derive(Clone, Debug)]
pub(crate) enum Kind {
    Frame,
    Place {
        scope: bool,
    },
    Repeat(PlanValue),
    Each {
        slot: SlotId,
        values: Vec<PlanValue>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) kind: Kind,
    pub(crate) step: StepRef,
    pub(crate) source: SourceMap,
    pub(crate) end: usize,
    pub(crate) frame: usize,
    pub(crate) loops: Vec<usize>,
    pub(crate) selected: bool,
}

#[derive(Clone, Debug)]
struct Line {
    selected: bool,
    to: Option<LineId>,
    nodes: Vec<StepRef>,
    reason: NotSettable,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            selected: false,
            to: None,
            nodes: Vec::new(),
            reason: NotSettable::EmptyBlock,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Index {
    pub(crate) entries: Vec<Entry>,
    lines: HashMap<(u32, LineId), Line>,
    heads: HashMap<(u32, HeadOf), Line>,
}

impl Index {
    pub(crate) fn new(plan: &RunnablePlan) -> Result<Self, DebugError> {
        let mut index = Self::default();
        for scope in plan.plan().scopes() {
            let selected = scope
                .tests
                .clone()
                .any(|test| plan.selected().contains(&test));
            // File frames have no source line. A child's source suffices for the private
            // frame marker; no frame marker is ever exposed as a position.
            for (nodes, head) in [
                (&scope.setup, HeadOf::FileSetup),
                (&scope.teardown, HeadOf::FileTeardown),
            ] {
                if head == HeadOf::FileTeardown {
                    for test_at in scope.tests.clone() {
                        let test = &plan.plan().tests()[test_at];
                        let chosen = plan.selected().contains(&test_at);
                        let frame = index.frame(test.step.clone(), test.source, chosen);
                        let up = index.entries.len();
                        index.nodes(&test.setup, frame, &[], chosen)?;
                        let body = index.entries.len();
                        index.nodes(&test.body, frame, &[], chosen)?;
                        let down = index.entries.len();
                        index.nodes(&test.teardown, frame, &[], chosen)?;
                        let end = index.entries.len();
                        index.entries[frame].end = end;
                        let first = index.first(frame + 1, end);
                        index.add(test.source, chosen, first, true, NotSettable::EmptyBlock);
                        for watch in &test.watches {
                            index.add(watch.source, chosen, None, false, NotSettable::Watch);
                        }
                        let ordinal = test.step.path.iter().find_map(|part| match part {
                            ScopeSeg::Test(ordinal) => Some(*ordinal),
                            _ => None,
                        });
                        if let Some(test) = ordinal {
                            for (head, start, stop) in [
                                (HeadOf::TestSetup { test }, up, body),
                                (HeadOf::TestTeardown { test }, down, end),
                            ] {
                                let target = index.first(start, stop);
                                index.heads.insert(
                                    (scope.file, head),
                                    index.line(chosen, target, true, NotSettable::EmptyBlock),
                                );
                            }
                        }
                    }
                }
                let start = index.entries.len();
                if let Some(node) = nodes.first() {
                    let frame = index.frame(node.step.clone(), node.source, selected);
                    index.nodes(nodes, frame, &[], selected)?;
                    index.entries[frame].end = index.entries.len();
                }
                let target = index.first(start, index.entries.len());
                index.heads.insert(
                    (scope.file, head),
                    index.line(selected, target, true, NotSettable::EmptyBlock),
                );
            }
        }
        Ok(index)
    }

    fn frame(&mut self, step: StepRef, source: SourceMap, selected: bool) -> usize {
        let at = self.entries.len();
        self.entries.push(Entry {
            kind: Kind::Frame,
            step,
            source,
            end: at + 1,
            frame: at,
            loops: Vec::new(),
            selected,
        });
        at
    }

    fn nodes(
        &mut self,
        nodes: &[PlanNode],
        frame: usize,
        loops: &[usize],
        selected: bool,
    ) -> Result<(), DebugError> {
        for node in nodes {
            let (kind, children, windows): (Kind, &[PlanNode], &[PlanWindow]) = match &node.kind {
                PlanNodeKind::Step(step) => (Kind::Place { scope: true }, &step.nodes, &[]),
                PlanNodeKind::Call(call) => {
                    (Kind::Place { scope: true }, &call.nodes, &call.windows)
                }
                PlanNodeKind::Repeat { count, nodes } => (Kind::Repeat(count.clone()), nodes, &[]),
                PlanNodeKind::ForEach {
                    slot,
                    values,
                    nodes,
                } => (
                    Kind::Each {
                        slot: *slot,
                        values: values.clone(),
                    },
                    nodes,
                    &[],
                ),
                PlanNodeKind::Invoke(invoke) => {
                    (Kind::Place { scope: false }, &[], &invoke.windows)
                }
                PlanNodeKind::Start(start) => (Kind::Place { scope: false }, &[], &start.windows),
                PlanNodeKind::Window(window) => (
                    Kind::Place { scope: false },
                    &[],
                    std::slice::from_ref(window),
                ),
                // A person line (FX-ASK2, design 6.6) is a line of its own: a place to stop at
                // and to step over, as a `wait` is. No window, no children.
                PlanNodeKind::Wait { .. }
                | PlanNodeKind::Check(_)
                | PlanNodeKind::WaitUntil { .. }
                | PlanNodeKind::Let { .. }
                | PlanNodeKind::Stop { .. }
                | PlanNodeKind::Attach { .. }
                | PlanNodeKind::Ask { .. }
                | PlanNodeKind::Operator { .. } => (Kind::Place { scope: false }, &[], &[]),
                _ => {
                    return Err(DebugError::UnknownNode {
                        node: node.step.clone(),
                    });
                }
            };
            let at = self.entries.len();
            let is_loop = matches!(kind, Kind::Repeat(_) | Kind::Each { .. });
            let child_frame = if matches!(kind, Kind::Place { scope: true }) {
                at
            } else {
                frame
            };
            self.entries.push(Entry {
                kind,
                step: node.step.clone(),
                source: node.source,
                end: at + 1,
                frame,
                loops: loops.to_vec(),
                selected,
            });
            let mut inner = loops.to_vec();
            if is_loop {
                inner.push(at);
            }
            self.nodes(children, child_frame, &inner, selected)?;
            self.entries[at].end = self.entries.len();
            let moved = is_loop || matches!(node.kind, PlanNodeKind::Step(_));
            let target = if moved {
                self.first(at + 1, self.entries.len())
            } else {
                Some(at)
            };
            self.add(
                node.source,
                selected,
                target,
                moved,
                NotSettable::EmptyBlock,
            );
            for window in windows {
                if window.source != node.source {
                    self.add(
                        window.source,
                        selected,
                        Some(at),
                        true,
                        NotSettable::EmptyBlock,
                    );
                }
                for entry in &window.entries {
                    let sources = match entry {
                        WindowEntry::Observer(observer) => vec![observer.source],
                        WindowEntry::Let(value) => vec![value.source],
                        // ADR 0067: every line of an ordered expectation is a line of the window.
                        WindowEntry::Ordered(ordered) => {
                            ordered.lines.iter().map(|line| line.source).collect()
                        }
                    };
                    for source in sources {
                        self.add(source, selected, Some(at), true, NotSettable::EmptyBlock);
                    }
                }
            }
        }
        Ok(())
    }

    fn first(&self, start: usize, end: usize) -> Option<usize> {
        (start..end).find(|&at| matches!(self.entries[at].kind, Kind::Place { .. }))
    }

    fn line(
        &self,
        selected: bool,
        target: Option<usize>,
        moved: bool,
        reason: NotSettable,
    ) -> Line {
        let mut line = Line {
            selected,
            ..Line::default()
        };
        if selected {
            match target {
                Some(at) => {
                    line.to = moved.then_some(self.entries[at].source.line);
                    line.nodes.push(self.entries[at].step.clone());
                }
                None => line.reason = reason,
            }
        }
        line
    }

    fn add(
        &mut self,
        source: SourceMap,
        selected: bool,
        target: Option<usize>,
        moved: bool,
        reason: NotSettable,
    ) {
        let next = self.line(selected, target, moved, reason);
        let line = self.lines.entry((source.file, source.line)).or_default();
        if next.selected {
            line.selected = true;
            line.to = next.to;
            line.reason = next.reason;
            line.nodes.extend(next.nodes);
        }
    }

    pub(crate) fn resolve(&self, file: u32, line: LineId, head: Option<HeadOf>) -> Resolution {
        let found = self
            .lines
            .get(&(file, line))
            .or_else(|| head.and_then(|head| self.heads.get(&(file, head))));
        match found {
            None => Resolution::NotSettable(NotSettable::NotInPlan),
            Some(line) if !line.selected => Resolution::NotSettable(NotSettable::NotSelected),
            Some(line) if line.nodes.is_empty() => Resolution::NotSettable(line.reason),
            Some(line) => match line.to {
                Some(to) => Resolution::Moved {
                    to,
                    nodes: line.nodes.clone(),
                },
                None => Resolution::At {
                    nodes: line.nodes.clone(),
                },
            },
        }
    }

    pub(crate) fn count(&self, at: usize, rounds: &[(usize, u32)]) -> Option<u32> {
        match &self.entries[at].kind {
            Kind::Repeat(value) => match self.value(value, rounds)? {
                Value::Int(value) => u32::try_from(*value).ok(),
                _ => None,
            },
            Kind::Each { values, .. } => u32::try_from(values.len()).ok(),
            _ => None,
        }
    }

    fn value<'a>(&'a self, value: &'a PlanValue, rounds: &[(usize, u32)]) -> Option<&'a Value> {
        match value {
            PlanValue::Literal(value)
            | PlanValue::Dut { value, .. }
            | PlanValue::Default(value) => Some(value),
            PlanValue::Slot(slot) => {
                for (offset, &(at, round)) in rounds.iter().enumerate().rev() {
                    if let Kind::Each {
                        slot: bound,
                        values,
                    } = &self.entries[at].kind
                        && bound == slot
                    {
                        return self.value(
                            values.get(round.checked_sub(1)? as usize)?,
                            &rounds[..offset],
                        );
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub(crate) fn step(&self, at: usize, rounds: &[(usize, u32)]) -> StepRef {
        let entry = &self.entries[at];
        let mut path = Vec::with_capacity(entry.step.path.len() + rounds.len());
        for offset in 0..=entry.step.path.len() {
            for &(loop_at, round) in rounds {
                if self.entries[loop_at].step.path.len() == offset {
                    path.push(ScopeSeg::Iter(round));
                }
            }
            if let Some(part) = entry.step.path.get(offset) {
                path.push(*part);
            }
        }
        StepRef {
            input: entry.step.input.clone(),
            line: entry.step.line,
            path,
        }
    }

    pub(crate) fn placed(&self, step: &StepRef) -> bool {
        self.entries.iter().enumerate().any(|(at, entry)| {
            if !entry.selected
                || !matches!(entry.kind, Kind::Place { .. })
                || entry.step.input != step.input
                || entry.step.line != step.line
            {
                return false;
            }
            let mut rounds = Vec::new();
            let mut read = 0;
            for offset in 0..=entry.step.path.len() {
                for &loop_at in &entry.loops {
                    if self.entries[loop_at].step.path.len() == offset {
                        let Some(ScopeSeg::Iter(round)) = step.path.get(read) else {
                            return false;
                        };
                        if *round == 0
                            || self
                                .count(loop_at, &rounds)
                                .is_some_and(|count| *round > count)
                        {
                            return false;
                        }
                        rounds.push((loop_at, *round));
                        read += 1;
                    }
                }
                if let Some(part) = entry.step.path.get(offset) {
                    if step.path.get(read) != Some(part) {
                        return false;
                    }
                    read += 1;
                }
            }
            // No missing, extra or misplaced round is accepted.
            read == step.path.len() && self.entries[at].loops.len() == rounds.len()
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{Arrival, Unavailable};

    fn hand_node(line: u32) -> PlanNode {
        let document =
            hbs_text::TextDocument::parse(b"x\nx\nx\nx\nx\nx\nx\nx\nx\nx\n").expect("hand text");
        let source = SourceMap {
            file: 0,
            line: document.lines()[line as usize - 1].id,
            range: hbs_text::ByteRange {
                start: (line as usize - 1) * 2,
                end: (line as usize - 1) * 2 + 1,
            },
        };
        PlanNode {
            step: StepRef {
                input: hbs_schema::Digest::new(
                    "sha256:0000000000000000000000000000000000000000000000000000000000000000",
                )
                .expect("hand digest"),
                line,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
            },
            source,
            kind: PlanNodeKind::Wait {
                duration: PlanValue::Slot(SlotId(0)),
            },
        }
    }

    fn hand_loop() -> PlanNode {
        let mut node = hand_node(5);
        node.kind = PlanNodeKind::Repeat {
            count: PlanValue::Literal(Value::Int(1_000_000)),
            nodes: (6..=8).map(hand_node).collect(),
        };
        node
    }

    pub(crate) fn million_index() -> Index {
        let first = hand_node(4);
        let mut index = Index::default();
        let frame = index.frame(first.step.clone(), first.source, true);
        index
            .nodes(&[first, hand_loop()], frame, &[], true)
            .expect("known nodes");
        index.entries[frame].end = index.entries.len();
        index
    }

    #[test]
    fn nested_loop_counts_use_outer_values_and_validate_round_placement() {
        let mut inner = hand_loop();
        if let PlanNodeKind::Repeat { count, .. } = &mut inner.kind {
            *count = PlanValue::Slot(SlotId(7));
        }
        let mut outer = inner.clone();
        outer.kind = PlanNodeKind::ForEach {
            slot: SlotId(7),
            values: vec![
                PlanValue::Literal(Value::Int(0)),
                PlanValue::Dut {
                    path: "var.cycles".into(),
                    value: Value::Int(2),
                },
                PlanValue::Default(Value::Int(1)),
            ],
            nodes: vec![inner],
        };
        let mut index = Index::default();
        let frame = index.frame(outer.step.clone(), outer.source, true);
        index
            .nodes(&[outer], frame, &[], true)
            .expect("known nodes");
        index.entries[frame].end = index.entries.len();
        let mut cursor = index
            .first_cursor()
            .expect("known counts")
            .expect("nonzero second value");
        assert_eq!(cursor.rounds, [(1, 2), (2, 1)]);
        for (outer, inner) in [(2, 1), (2, 2), (3, 1)] {
            for node_at in 3..6 {
                assert_eq!(cursor.at, node_at);
                assert_eq!(cursor.rounds, [(1, outer), (2, inner)]);
                let step = index.step(cursor.at, &cursor.rounds);
                assert_eq!(
                    step.path,
                    [
                        ScopeSeg::File,
                        ScopeSeg::Test(1),
                        ScopeSeg::Iter(outer),
                        ScopeSeg::Iter(inner)
                    ]
                );
                assert!(index.placed(&step));
                let next = index
                    .advance(&cursor, Arrival::Inside, &[])
                    .expect("known counts");
                if node_at == 5 && outer == 3 {
                    assert_eq!(next, None);
                } else {
                    cursor = next.expect("next place");
                }
            }
        }
        let mut invalid = index.step(3, &[(1, 1), (2, 1)]);
        assert!(!index.placed(&invalid), "zero inner rounds");
        invalid.path = vec![
            ScopeSeg::File,
            ScopeSeg::Iter(2),
            ScopeSeg::Test(1),
            ScopeSeg::Iter(1),
        ];
        assert!(!index.placed(&invalid), "round before its loop path");
        invalid.path = vec![
            ScopeSeg::File,
            ScopeSeg::Test(1),
            ScopeSeg::Iter(2),
            ScopeSeg::Iter(3),
        ];
        assert!(!index.placed(&invalid), "inner count is two");
    }

    #[test]
    fn unknown_counts_block_crossing_but_reported_positive_rounds_remain_places() {
        let mut index = million_index();
        index.entries[2].kind = Kind::Repeat(PlanValue::Slot(SlotId(99)));
        let cursor = index
            .first_cursor()
            .expect("action precedes loop")
            .expect("action");
        for arrival in [
            Arrival::Inside,
            Arrival::PastLine,
            Arrival::PastFrame,
            Arrival::NextBreakpoint,
        ] {
            assert_eq!(
                index.advance(&cursor, arrival, &[]),
                Err(Unavailable::RoundsUnknown)
            );
        }
        assert!(
            index.placed(&index.step(3, &[(2, 7)])),
            "run may report a count the plan cannot know"
        );
        assert!(!index.placed(&index.step(3, &[(2, 0)])));
        index.entries[2].kind = Kind::Repeat(PlanValue::Literal(Value::Int(0)));
        assert_eq!(index.advance(&cursor, Arrival::Inside, &[]), Ok(None));
        assert!(!index.placed(&index.step(3, &[(2, 1)])));
    }

    /// FX-ASK2 (design 6.6): an `ask` and an `operator` are places of their own, between the
    /// lines around them, and a step walks onto each and past it; a breakpoint on their line
    /// resolves to them. The slip: the person lines unknown to the index (before the package the
    /// index refused the plan, `UnknownNode`, and no replay or live position opened on a test
    /// that held one), or taken as a block the step passes over.
    #[test]
    fn a_person_line_is_a_place_the_walk_stands_on() {
        let first = hand_node(4);
        let mut ask = hand_node(5);
        ask.kind = PlanNodeKind::Ask {
            text: PlanValue::Literal(Value::Text("Is the LED green?".into())),
        };
        let mut operator = hand_node(6);
        operator.kind = PlanNodeKind::Operator {
            text: PlanValue::Literal(Value::Text("Press the reset button".into())),
        };
        let last = hand_node(7);
        let mut index = Index::default();
        let frame = index.frame(first.step.clone(), first.source, true);
        index
            .nodes(
                &[first, ask.clone(), operator.clone(), last],
                frame,
                &[],
                true,
            )
            .expect("known nodes");
        index.entries[frame].end = index.entries.len();
        let mut cursor = index
            .first_cursor()
            .expect("known counts")
            .expect("first place");
        let mut lines = vec![index.step(cursor.at, &cursor.rounds).line];
        while let Some(next) = index
            .advance(&cursor, Arrival::PastLine, &[])
            .expect("known counts")
        {
            cursor = next;
            lines.push(index.step(cursor.at, &cursor.rounds).line);
        }
        assert_eq!(lines, [4, 5, 6, 7]);
        for node in [&ask, &operator] {
            assert!(index.placed(&node.step));
            assert_eq!(
                index.resolve(node.source.file, node.source.line, None),
                Resolution::At {
                    nodes: vec![node.step.clone()]
                }
            );
        }
    }

    #[test]
    fn repeated_source_lines_keep_every_selected_expansion_in_plan_order() {
        let first = hand_node(6);
        let source = first.source;
        let mut second = first.clone();
        second.step.path.push(ScopeSeg::Call(40));
        let mut index = Index::default();
        let frame = index.frame(first.step.clone(), first.source, true);
        index
            .nodes(&[first.clone(), second.clone()], frame, &[], true)
            .expect("known nodes");
        index
            .nodes(std::slice::from_ref(&first), frame, &[], false)
            .expect("unselected expansion");
        assert_eq!(
            index.resolve(source.file, source.line, None),
            Resolution::At {
                nodes: vec![first.step, second.step]
            }
        );
    }
}
