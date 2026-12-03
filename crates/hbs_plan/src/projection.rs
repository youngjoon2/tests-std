//! The projection of one test file of a plan (contract 25 widening, description document
//! 18.4): the cards and the timeline the screens draw from the plan's values, test by test,
//! without unrolling a loop and without a length the plan does not know. The values are the
//! plan's: they are not measurements (`spec/ux.md` 6).

use std::collections::HashMap;

use hbs_schema::{Name, Nanos, SkipReason, StepRef, TypeName, Value};

use crate::node::{
    CallOrigin, ObserveMode, Observer, PlanNode, PlanNodeKind, PlanValue, PlanWindow, SlotId,
    WindowAnchor, WindowEntry,
};
use crate::plan::{Plan, SourceMap};
use crate::step_slot::{OrderedExpect, PlannedAnchor, SlotEntry, StepSlot};

/// The projection of the scope of one test file of a plan: its file `setup` and `teardown`
/// and its tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// The file's number in [`Plan::files`].
    pub file: u32,
    /// The file `setup`, in line order.
    pub setup: Vec<Projected>,
    /// The file `teardown`, in line order.
    pub teardown: Vec<Projected>,
    /// The tests of the file, in plan order.
    pub tests: Vec<TestProjection>,
}

/// The projection of one test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestProjection {
    /// The test's index in [`Plan::tests`].
    pub test: usize,
    /// The step and source of the `test` line.
    pub step: StepRef,
    pub source: SourceMap,
    pub title: String,
    /// Why the run's profile skips the test. A skipped test has no part (the plan has no
    /// node of it): it is shown as skipped, not as empty.
    pub skip: Option<SkipReason>,
    /// The `watch` lines of the head, judged through the whole test.
    pub watches: Vec<ProjectedMark>,
    pub setup: Vec<Projected>,
    pub body: Vec<Projected>,
    pub teardown: Vec<Projected>,
}

/// One part of a card or a timeline: one line of the plan, with its step and source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projected {
    pub step: StepRef,
    pub source: SourceMap,
    pub kind: ProjectedKind,
}

/// What a part is. More kinds come with later stages (code commands).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectedKind {
    /// An action. Its own length is not known to the plan.
    Action(ProjectedAction),
    /// `wait D`.
    Wait { length: Length },
    /// `wait until C timeout D`: it ends when the condition holds, at the latest after the
    /// timeout, so its own length is not known (`LengthUnknown::Until`).
    WaitUntil { length: Length, timeout: Length },
    /// `expect C` outside a window: one reading at that point.
    Check,
    /// `ask TEXT` (package FX-ASK1): a person's answer at that point. How long it takes is a
    /// person's, not the plan's: its length is always `Length::Unknown(LengthUnknown::Person)`
    /// (package FX-ASK2), never zero.
    Ask { length: Length },
    /// `operator TEXT` (package FX-ASK1): a person's step, with the length of `Ask`.
    Operator { length: Length },
    /// `let` outside a window.
    Let { slot: SlotId },
    /// `start`: it opens a resource lane (a stream's or a session's).
    Start(ProjectedStart),
    /// `update h`: a tick on the lane of the session `slot` holds, with the windows under it
    /// (contract change P3-C1).
    Update {
        slot: SlotId,
        windows: Vec<ProjectedWindow>,
    },
    /// `stop h`: it closes the lane of the handle `slot`.
    Stop { slot: SlotId },
    /// `attach h`.
    Attach { slot: SlotId },
    /// A window at a block place: counted from the end of the line before it.
    Window(ProjectedWindow),
    /// `step`: one card. A step with `slot W` has its slot (ADR 0067).
    Step {
        title: Option<String>,
        slot: Option<ProjectedSlot>,
        parts: Vec<Projected>,
    },
    /// `call`: a folded box with the lines the group expands to and the windows under the
    /// call line.
    Call(ProjectedCall),
    /// `repeat`: a folded box with the body once and the count. Never unrolled.
    Repeat { count: Count, parts: Vec<Projected> },
    /// `for each`: a folded box with the body once, the variable and its values in written
    /// order. Never unrolled.
    ForEach {
        slot: SlotId,
        values: Vec<PlanValue>,
        parts: Vec<Projected>,
    },
}

/// An action and the windows under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedAction {
    pub role: Name,
    pub vendor: Option<Name>,
    pub verb: Name,
    /// Always `Length::Unknown(LengthUnknown::Action)` in this contract (18.4, rule 3).
    pub length: Length,
    pub windows: Vec<ProjectedWindow>,
}

/// A `start` line, its lane and the windows under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedStart {
    pub role: Name,
    /// The stream, or the session of a session's `start` (contract change P3-C1).
    pub stream: Name,
    /// The handle.
    pub slot: SlotId,
    pub lane: Lane,
    pub windows: Vec<ProjectedWindow>,
}

/// Where a resource lane ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lane {
    /// At this `stop` line: the first one after the `start` in the order of the scope that
    /// closes the handle (the order of the checks with an order, 4.13).
    Stopped(SourceMap),
    /// No `stop` line closes it in its scope: the lane lasts to the end of the scope, where
    /// the engine releases it (`엔진이 해제`).
    Held,
}

/// A `call` line: the group's lines and the windows under the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedCall {
    pub name: TypeName,
    pub origin: CallOrigin,
    pub parts: Vec<Projected>,
    pub windows: Vec<ProjectedWindow>,
}

/// A window: where it is anchored, its delay and length, and the marks on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedWindow {
    pub step: StepRef,
    pub source: SourceMap,
    pub anchor: WindowAnchor,
    /// `D` of `within D .. T`.
    pub delay: Option<Length>,
    /// `T`: from the moment the anchor completes to the end of the window.
    pub length: Length,
    pub full: bool,
    /// The judging lines and `let` lines of the window, in line order.
    pub marks: Vec<ProjectedMark>,
}

/// The slot of a `step` card (ADR 0067, `hbs_plan.md` "SLOT-C"): its length, the plan's anchor,
/// where it stands in its chain of slots, and the lines under the `slot` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedSlot {
    /// The `slot` line.
    pub source: SourceMap,
    /// `W`.
    pub length: Length,
    pub anchor: PlannedAnchor,
    /// From the start of the first slot of the chain to the start of this one: zero for a
    /// [`PlannedAnchor::Start`], the start of the slot before it plus its length for a
    /// [`PlannedAnchor::Grid`]. Unknown when one of those lengths is (the first unknown's
    /// reason). The run may start later (`hbs_engine.md` "SLOT-C"); this is the plan.
    pub from: Length,
    /// The judging lines, ordered expectations (one mark per line), end reads and `let` lines
    /// under the `slot` line, in line order.
    pub marks: Vec<ProjectedMark>,
}

/// A judging line (`expect`, `always`, `never`, and `for D` of an `expect`) or a `let` line in
/// a window, or a `watch` line of a test's head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedMark {
    pub step: StepRef,
    pub source: SourceMap,
    pub mode: MarkMode,
}

/// How a mark is drawn (`spec/ux.md` 6: `always` a band, `never` hatching, `for` a hold mark).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkMode {
    /// `expect C`, with the hold `D` of `for D`.
    Expect {
        hold: Option<Length>,
    },
    Always,
    Never,
    /// `let` in a window.
    Let {
        slot: SlotId,
    },
    /// The `ordinal`-th line of an ordered expectation (ADR 0067): 1 for its head `expect`
    /// line, then its `then` lines in line order.
    Ordered {
        ordinal: u32,
    },
    /// `expect C at end`: one read at the slot's end (ADR 0067).
    EndRead,
}

/// A length the plan gives, or why it gives none. An unknown length is never zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Length {
    Known(Nanos),
    Unknown(LengthUnknown),
}

/// Why the plan gives no length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnknown {
    /// The time the device takes for an action: the plan knows no action's length.
    Action,
    /// A `wait until`: it ends when its condition holds.
    Until,
    /// The value is a slot (a loop variable, a `let`): the run gives it.
    Slot(SlotId),
    /// A person line (`ask`, `operator`; package FX-ASK2): it ends when the person answers, or
    /// at the engine's limit. The plan knows neither.
    Person,
}

/// The count of a `repeat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Known(u32),
    /// The count is a slot: the run gives it.
    Slot(SlotId),
}

/// Why [`project`] gives no projection. It has no `Display`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionError {
    /// `file` is not the number of a test file of the plan (no file scope has it).
    FileUnknown { file: u32 },
    /// A plan value is not a whole nonnegative time or a valid repeat count. Its source
    /// stays visible; the projection does not replace it with zero.
    InvalidValue { source: SourceMap },
}

/// The projection of the test file `file` of `plan` (description document 18.4).
///
/// Loops stay folded and actions retain an unknown duration.
pub fn project(plan: &Plan, file: u32) -> Result<Projection, ProjectionError> {
    let scope = plan
        .scopes()
        .iter()
        .find(|scope| scope.file == file)
        .ok_or(ProjectionError::FileUnknown { file })?;
    let file_lanes = lanes(&[&scope.setup, &scope.teardown]);
    let mut tests = Vec::new();
    for index in scope.tests.clone() {
        let test = &plan.tests()[index];
        let test_lanes = lanes(&[&test.setup, &test.body, &test.teardown]);
        tests.push(TestProjection {
            test: index,
            step: test.step.clone(),
            source: test.source,
            title: test.title.clone(),
            skip: test.skip,
            watches: test.watches.iter().map(mark).collect::<Result<_, _>>()?,
            setup: parts(&test.setup, &test_lanes)?,
            body: parts(&test.body, &test_lanes)?,
            teardown: parts(&test.teardown, &test_lanes)?,
        });
    }
    Ok(Projection {
        file,
        setup: parts(&scope.setup, &file_lanes)?,
        teardown: parts(&scope.teardown, &file_lanes)?,
        tests,
    })
}

/// Walk each static body once. Reversing its preorder finds the first stop *after* a start.
fn lanes(sections: &[&[PlanNode]]) -> HashMap<StepRef, SourceMap> {
    let mut flat = Vec::new();
    let mut stack: Vec<_> = sections
        .iter()
        .rev()
        .flat_map(|nodes| nodes.iter().rev())
        .collect();
    while let Some(node) = stack.pop() {
        flat.push(node);
        let children = match &node.kind {
            PlanNodeKind::Step(step) => &step.nodes,
            PlanNodeKind::Call(call) => &call.nodes,
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => nodes,
            _ => continue,
        };
        stack.extend(children.iter().rev());
    }
    let mut stops = HashMap::new();
    let mut result = HashMap::new();
    for node in flat.into_iter().rev() {
        match &node.kind {
            PlanNodeKind::Stop { slot } => {
                stops.insert(*slot, node.source);
            }
            PlanNodeKind::Start(crate::PlanStart { slot, .. })
            | PlanNodeKind::StartSession(crate::session::PlanSessionStart { slot, .. }) => {
                if let Some(source) = stops.get(slot) {
                    result.insert(node.step.clone(), *source);
                }
            }
            _ => {}
        }
    }
    result
}

fn parts(
    nodes: &[PlanNode],
    lanes: &HashMap<StepRef, SourceMap>,
) -> Result<Vec<Projected>, ProjectionError> {
    // The start and the length of the slot of the part before, for the grid (ADR 0067).
    let mut chain: Option<(Length, Length)> = None;
    nodes
        .iter()
        .map(|node| {
            let before = chain.take();
            let source = node.source;
            let kind = match &node.kind {
                PlanNodeKind::Invoke(action) => ProjectedKind::Action(ProjectedAction {
                    role: action.role.clone(),
                    vendor: action.vendor.clone(),
                    verb: action.verb.clone(),
                    length: Length::Unknown(LengthUnknown::Action),
                    windows: windows(&action.windows)?,
                }),
                PlanNodeKind::Wait { duration } => ProjectedKind::Wait {
                    length: length(duration, source)?,
                },
                PlanNodeKind::WaitUntil { timeout, .. } => ProjectedKind::WaitUntil {
                    length: Length::Unknown(LengthUnknown::Until),
                    timeout: length(timeout, source)?,
                },
                PlanNodeKind::Check(_) => ProjectedKind::Check,
                PlanNodeKind::Ask { .. } => ProjectedKind::Ask {
                    length: Length::Unknown(LengthUnknown::Person),
                },
                PlanNodeKind::Operator { .. } => ProjectedKind::Operator {
                    length: Length::Unknown(LengthUnknown::Person),
                },
                PlanNodeKind::Let { slot, .. } => ProjectedKind::Let { slot: *slot },
                PlanNodeKind::Start(start) => ProjectedKind::Start(ProjectedStart {
                    role: start.role.clone(),
                    stream: start.stream.clone(),
                    slot: start.slot,
                    lane: lanes
                        .get(&node.step)
                        .copied()
                        .map_or(Lane::Held, Lane::Stopped),
                    windows: windows(&start.windows)?,
                }),
                // A session's `start` has a lane as a stream's (contract change P3-C1): `stream`
                // names the session.
                PlanNodeKind::StartSession(start) => ProjectedKind::Start(ProjectedStart {
                    role: start.role.clone(),
                    stream: start.session.clone(),
                    slot: start.slot,
                    lane: lanes
                        .get(&node.step)
                        .copied()
                        .map_or(Lane::Held, Lane::Stopped),
                    windows: windows(&start.windows)?,
                }),
                PlanNodeKind::Update(update) => ProjectedKind::Update {
                    slot: update.slot,
                    windows: windows(&update.windows)?,
                },
                PlanNodeKind::Stop { slot } => ProjectedKind::Stop { slot: *slot },
                PlanNodeKind::Attach { slot } => ProjectedKind::Attach { slot: *slot },
                PlanNodeKind::Window(value) => ProjectedKind::Window(window(value)?),
                PlanNodeKind::Step(step) => {
                    let slot = step
                        .slot
                        .as_ref()
                        .map(|slot| projected_slot(slot, before))
                        .transpose()?;
                    chain = slot.as_ref().map(|slot| (slot.from, slot.length));
                    ProjectedKind::Step {
                        title: step.title.clone(),
                        slot,
                        parts: parts(&step.nodes, lanes)?,
                    }
                }
                PlanNodeKind::Call(call) => ProjectedKind::Call(ProjectedCall {
                    name: call.name.clone(),
                    origin: call.origin.clone(),
                    parts: parts(&call.nodes, lanes)?,
                    windows: windows(&call.windows)?,
                }),
                PlanNodeKind::Repeat {
                    count: value,
                    nodes,
                } => ProjectedKind::Repeat {
                    count: count(value, source)?,
                    parts: parts(nodes, lanes)?,
                },
                PlanNodeKind::ForEach {
                    slot,
                    values,
                    nodes,
                } => ProjectedKind::ForEach {
                    slot: *slot,
                    values: values.clone(),
                    parts: parts(nodes, lanes)?,
                },
            };
            Ok(Projected {
                step: node.step.clone(),
                source,
                kind,
            })
        })
        .collect()
}

/// The slot of a step card. `before` is the start and the length of the slot of the part right
/// before it in its list, when that part is a slot step.
fn projected_slot(
    slot: &StepSlot,
    before: Option<(Length, Length)>,
) -> Result<ProjectedSlot, ProjectionError> {
    let from = match (slot.anchor, before) {
        (PlannedAnchor::Grid, Some((start, length))) => after(start, length),
        _ => Length::Known(Nanos(0)),
    };
    let mut marks = Vec::new();
    for entry in &slot.entries {
        match entry {
            SlotEntry::Observer(observer) => marks.push(mark(observer)?),
            SlotEntry::Ordered(ordered) => marks.extend(ordered_marks(ordered)),
            SlotEntry::EndRead(read) => marks.push(ProjectedMark {
                step: read.step.clone(),
                source: read.source,
                mode: MarkMode::EndRead,
            }),
            SlotEntry::Let(value) => marks.push(ProjectedMark {
                step: value.step.clone(),
                source: value.source,
                mode: MarkMode::Let { slot: value.slot },
            }),
        }
    }
    Ok(ProjectedSlot {
        source: slot.source,
        length: length(&slot.length, slot.source)?,
        anchor: slot.anchor,
        from,
        marks,
    })
}

/// `start + length`, or the first unknown of the two.
fn after(start: Length, length: Length) -> Length {
    match (start, length) {
        (Length::Known(start), Length::Known(length)) => {
            Length::Known(Nanos(start.0.saturating_add(length.0)))
        }
        (Length::Unknown(why), _) | (_, Length::Unknown(why)) => Length::Unknown(why),
    }
}

/// One mark per line of an ordered expectation, numbered from 1.
fn ordered_marks(ordered: &OrderedExpect) -> Vec<ProjectedMark> {
    (1..)
        .zip(&ordered.lines)
        .map(|(ordinal, line)| ProjectedMark {
            step: line.step.clone(),
            source: line.source,
            mode: MarkMode::Ordered { ordinal },
        })
        .collect()
}

fn windows(values: &[PlanWindow]) -> Result<Vec<ProjectedWindow>, ProjectionError> {
    values.iter().map(window).collect()
}

fn window(value: &PlanWindow) -> Result<ProjectedWindow, ProjectionError> {
    Ok(ProjectedWindow {
        step: value.step.clone(),
        source: value.source,
        anchor: value.anchor,
        delay: value
            .delay
            .as_ref()
            .map(|delay| length(delay, value.source))
            .transpose()?,
        length: length(&value.length, value.source)?,
        full: value.full,
        marks: {
            let mut marks = Vec::new();
            for entry in &value.entries {
                match entry {
                    WindowEntry::Observer(observer) => marks.push(mark(observer)?),
                    WindowEntry::Let(value) => marks.push(ProjectedMark {
                        step: value.step.clone(),
                        source: value.source,
                        mode: MarkMode::Let { slot: value.slot },
                    }),
                    WindowEntry::Ordered(ordered) => marks.extend(ordered_marks(ordered)),
                }
            }
            marks
        },
    })
}

fn mark(observer: &Observer) -> Result<ProjectedMark, ProjectionError> {
    Ok(ProjectedMark {
        step: observer.step.clone(),
        source: observer.source,
        mode: match observer.mode {
            ObserveMode::Expect => MarkMode::Expect {
                hold: observer
                    .hold
                    .as_ref()
                    .map(|hold| length(hold, observer.source))
                    .transpose()?,
            },
            ObserveMode::Always => MarkMode::Always,
            ObserveMode::Never => MarkMode::Never,
        },
    })
}

fn length(value: &PlanValue, source: SourceMap) -> Result<Length, ProjectionError> {
    match value {
        PlanValue::Slot(slot) => Ok(Length::Unknown(LengthUnknown::Slot(*slot))),
        PlanValue::Literal(Value::Quantity(value))
        | PlanValue::Dut {
            value: Value::Quantity(value),
            ..
        }
        | PlanValue::Default(Value::Quantity(value)) => value
            .to_nanos()
            .map(Length::Known)
            .map_err(|_| ProjectionError::InvalidValue { source }),
        _ => Err(ProjectionError::InvalidValue { source }),
    }
}

fn count(value: &PlanValue, source: SourceMap) -> Result<Count, ProjectionError> {
    match value {
        PlanValue::Slot(slot) => Ok(Count::Slot(*slot)),
        PlanValue::Literal(Value::Int(value))
        | PlanValue::Dut {
            value: Value::Int(value),
            ..
        }
        | PlanValue::Default(Value::Int(value)) => u32::try_from(*value)
            .ok()
            .filter(|value| *value <= crate::MAX_REPEAT)
            .map(Count::Known)
            .ok_or(ProjectionError::InvalidValue { source }),
        _ => Err(ProjectionError::InvalidValue { source }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(line: u32, kind: PlanNodeKind) -> PlanNode {
        let document = hbs_text::TextDocument::parse(b"a\nb\nc\nd\ne\n").expect("text");
        PlanNode {
            step: StepRef {
                input: hbs_schema::Digest::new(
                    "sha256:0000000000000000000000000000000000000000000000000000000000000000",
                )
                .expect("digest"),
                line,
                path: vec![hbs_schema::ScopeSeg::File],
            },
            source: SourceMap {
                file: 0,
                line: document.lines()[line as usize - 1].id,
                range: document.lines()[line as usize - 1].content,
            },
            kind,
        }
    }

    #[test]
    fn lanes_ignore_earlier_stops_and_choose_the_first_later_stop() {
        let slot = SlotId(1);
        let start = node(
            2,
            PlanNodeKind::Start(crate::PlanStart {
                role: Name::new("uart").expect("name"),
                stream: Name::new("capture").expect("name"),
                args: vec![],
                slot,
                windows: vec![],
            }),
        );
        let before = node(1, PlanNodeKind::Stop { slot });
        let first = node(3, PlanNodeKind::Stop { slot });
        let last = node(4, PlanNodeKind::Stop { slot });
        let nodes = [before, start.clone(), first.clone(), last];
        assert_eq!(lanes(&[&nodes]).get(&start.step), Some(&first.source));
        assert!(lanes(&[&nodes[..2]]).is_empty());
    }

    #[test]
    fn projection_values_preserve_slots_and_reject_invalid_counts_and_durations() {
        let source = node(
            1,
            PlanNodeKind::Check(crate::Observation {
                source: crate::ObservedSource::Slot(SlotId(0)),
                test: crate::PlanTestExpr::Occurs,
            }),
        )
        .source;
        assert_eq!(
            count(&PlanValue::Slot(SlotId(2)), source),
            Ok(Count::Slot(SlotId(2)))
        );
        assert_eq!(
            count(&PlanValue::Default(Value::Int(7)), source),
            Ok(Count::Known(7))
        );
        for value in [
            Value::Int(-1),
            Value::Int(i128::from(crate::MAX_REPEAT) + 1),
            Value::Bool(true),
        ] {
            assert_eq!(
                count(&PlanValue::Literal(value), source),
                Err(ProjectionError::InvalidValue { source })
            );
        }
        assert_eq!(
            length(&PlanValue::Literal(Value::Int(0)), source),
            Err(ProjectionError::InvalidValue { source })
        );
        let quantity = hbs_schema::Quantity::parse("-1 ms", &hbs_schema::UnitTable::product())
            .expect("quantity");
        assert_eq!(
            length(&PlanValue::Literal(Value::Quantity(quantity)), source),
            Err(ProjectionError::InvalidValue { source })
        );
    }
}
