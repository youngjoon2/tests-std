//! The projection of one test file of a plan (contract 25 widening, description document
//! 18.4): the cards and the timeline the screens draw from the plan's values, test by test,
//! without unrolling a loop and without a length the plan does not know. The values are the
//! plan's: they are not measurements (`spec/ux.md` 6).

use hbs_schema::{Name, Nanos, SkipReason, StepRef, TypeName};

use crate::node::{CallOrigin, PlanValue, SlotId, WindowAnchor};
use crate::plan::{Plan, SourceMap};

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
    /// `let` outside a window.
    Let { slot: SlotId },
    /// `start`: it opens a resource lane.
    Start(ProjectedStart),
    /// `stop h`: it closes the lane of the handle `slot`.
    Stop { slot: SlotId },
    /// `attach h`.
    Attach { slot: SlotId },
    /// A window at a block place: counted from the end of the line before it.
    Window(ProjectedWindow),
    /// `step`: one card.
    Step {
        title: Option<String>,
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
    /// The body is not in this stage yet: S3-N9p writes it (18.7).
    NotInThisStage,
}

/// The projection of the test file `file` of `plan` (description document 18.4).
///
/// Skeleton: every call answers [`ProjectionError::NotInThisStage`] until the implementation
/// package S3-N9p writes the body.
pub fn project(plan: &Plan, file: u32) -> Result<Projection, ProjectionError> {
    let _ = (plan, file);
    Err(ProjectionError::NotInThisStage)
}
