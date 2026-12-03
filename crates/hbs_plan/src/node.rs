//! The nodes of a plan: what each executable line of a test file becomes, with its windows,
//! judging lines, values and the names a run fills in (description document, section 3).

use hbs_catalog::{CommandId, ReadingClass};
use hbs_schema::{LimitNote, Name, Nanos, StepRef, TypeName, Value, ValueType};
use hbs_script::CompareOp;

use crate::plan::SourceMap;

/// One executable line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanNode {
    pub step: StepRef,
    pub source: SourceMap,
    pub kind: PlanNodeKind,
}

/// What an executable line does.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanNodeKind {
    /// `ROLE.VERB ...` or `ROLE.VENDOR.VERB ...`, with the windows under it.
    Invoke(Invoke),
    /// `wait D`: at least `duration`.
    Wait { duration: PlanValue },
    /// `expect C` outside a window: one read, judged at once.
    Check(Observation),
    /// `step [TITLE]` and the lines under it.
    Step(PlanStep),
    /// `call NAME ...`: the call site and the lines of the group, expanded.
    Call(PlanCall),
    /// `wait until C timeout D`.
    WaitUntil {
        observation: Observation,
        timeout: PlanValue,
    },
    /// `let NAME = SOURCE` outside a window: one read, its value named.
    Let {
        slot: SlotId,
        reading: ObservedSource,
    },
    /// A `within` at block position, attached to no line.
    Window(PlanWindow),
    /// `start ROLE.STREAM ... as HANDLE`, with the windows under it.
    Start(PlanStart),
    /// `stop HANDLE`.
    Stop { slot: SlotId },
    /// `attach HANDLE`.
    Attach { slot: SlotId },
    /// `repeat COUNT` and its body, once: the plan is not unrolled.
    Repeat {
        count: PlanValue,
        nodes: Vec<PlanNode>,
    },
    /// `for each NAME in VALUES` and its body, once.
    ForEach {
        slot: SlotId,
        values: Vec<PlanValue>,
        nodes: Vec<PlanNode>,
    },
    /// `ask TEXT` (package FX-ASK1): a judging line. A person answers the question yes
    /// (passed) or no (failed); a run without a person to ask is indeterminate (design 6.6).
    /// `text` is a text, or a name the run fills in with one.
    Ask { text: PlanValue },
    /// `operator TEXT` (package FX-ASK1): a person's step, not a judging line. The run waits
    /// until the person confirms it, then goes on (design 6.6).
    Operator { text: PlanValue },
    /// `start ROLE.SESSION ... as HANDLE`: a session of the role's type, with the windows under it
    /// (contract change P3-C1, ADR 0061).
    StartSession(crate::session::PlanSessionStart),
    /// `update HANDLE ARGS`: the arguments a running session changes (ADR 0061).
    Update(crate::session::PlanUpdate),
}

/// A `step` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    /// The title as written, to the end of the line. `None` for a `step` line without one.
    pub title: Option<String>,
    /// The step's `slot W` and the lines under it, when its first line is one (ADR 0067).
    pub slot: Option<crate::step_slot::StepSlot>,
    pub nodes: Vec<PlanNode>,
}

/// A `call` line: the group it calls, what the call binds, and the group's lines expanded at
/// the call site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanCall {
    /// The name as written: `power_up`, `dut.reset`, `acme.adc_read`.
    pub name: TypeName,
    pub origin: CallOrigin,
    /// The value parameters of the group: the caller's value, or the declared default, in the
    /// group's declared order.
    pub args: Vec<(Name, PlanValue)>,
    /// The role parameters of the group and the caller's role for each, in declared order.
    pub roles: Vec<(Name, Name)>,
    /// The group's lines, expanded at this call site (description document, section 3.2).
    pub nodes: Vec<PlanNode>,
    /// The windows under the `call` line, in line order. They open when the call ends.
    pub windows: Vec<PlanWindow>,
}

/// Where the group of a call is defined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallOrigin {
    /// A group of a test or command file, by its index in [`Plan::files`](crate::Plan::files).
    File { file: u32 },
    /// A group of a pack, by its command id in the registry.
    Pack { id: CommandId },
    /// A code command. Its body runs through the hosting connection rather than expanding group lines.
    Code { id: CommandId },
    /// A group of the DUT profile's procedure file, by its index in the plan's files.
    Procedure { file: u32 },
}

/// A `start` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStart {
    pub role: Name,
    /// The stream (`log`, `capture`) the line starts.
    pub stream: Name,
    /// In the order the line writes them, then the declared defaults in declared order.
    pub args: Vec<(Name, PlanValue)>,
    /// The handle the line names.
    pub slot: SlotId,
    pub windows: Vec<PlanWindow>,
}

/// One action as written and bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoke {
    pub role: Name,
    /// The middle name of `ROLE.VENDOR.VERB`.
    pub vendor: Option<Name>,
    pub verb: Name,
    /// The arguments in the order the line writes them, each as written (`12V` is `12 V`),
    /// then the defaults the verb declares for the parameters the line does not write, in
    /// declared order, as [`PlanValue::Default`].
    pub args: Vec<(Name, PlanValue)>,
    /// The arguments below a minimum of the role's limits, as the static check saw them. For
    /// display: the guard computes its own.
    pub below_min: Vec<LimitNote>,
    /// The windows under the line, in line order.
    pub windows: Vec<PlanWindow>,
}

/// The window a `within` line opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanWindow {
    /// The step of the `within` line.
    pub step: StepRef,
    pub source: SourceMap,
    pub anchor: WindowAnchor,
    /// `D` of `within D .. T`.
    pub delay: Option<PlanValue>,
    /// `T` of `within T` and of `within D .. T`: where the window ends after its completion
    /// instant (design 6.5).
    pub length: PlanValue,
    /// `within ... full`: the window lasts to its end.
    pub full: bool,
    /// The judging lines and `let` lines of the window, in line order.
    pub entries: Vec<WindowEntry>,
}

/// What a window counts from: the three rows of the table in design 6.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAnchor {
    /// Under an action or a `start` line: from the send instant to the reply.
    Action,
    /// Under a `call` line: from the end of the call.
    Call,
    /// At block position: from the instant the run reaches the line.
    Block,
}

/// One line of a window.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "contract 25 fixes the variant as plain data that fixtures write as a literal and consumers match; a window holds a few, so their size is not a cost"
)]
pub enum WindowEntry {
    Observer(Observer),
    /// `let NAME = SOURCE` in a window: the first value in the interval is named.
    Let(PlanLet),
    /// An event `expect` of the window and its `then` lines (ADR 0067, `hbs_plan.md` "SLOT-C").
    Ordered(crate::step_slot::OrderedExpect),
}

/// A `let` line in a window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanLet {
    pub step: StepRef,
    pub source: SourceMap,
    pub slot: SlotId,
    pub reading: ObservedSource,
}

/// Which judging line an observer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObserveMode {
    Expect,
    Always,
    Never,
}

/// One judging line: in a window, or a `watch` line of a test head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observer {
    pub step: StepRef,
    pub source: SourceMap,
    pub mode: ObserveMode,
    pub observation: Observation,
    /// `for D`.
    pub hold: Option<PlanValue>,
    /// Set on a `never` whose window is attached to a stimulus the declarations cannot confirm
    /// (description document, section 3.4). The engine copies it to the verdict and never
    /// clears it.
    pub stimulus_unconfirmed: bool,
}

/// What is read and how it is judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub source: ObservedSource,
    pub test: PlanTestExpr,
}

/// What a condition reads.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObservedSource {
    /// A reading of a role.
    Reading(ObservedReading),
    /// A single declared result of an external command invocation.
    Code {
        id: CommandId,
        args: Vec<(Name, PlanValue)>,
        roles: Vec<(Name, Name)>,
        output: Name,
    },
    /// A name a run fills in (`$idle`).
    Slot(SlotId),
    /// A handle read `h.state` or `h.<field>` of a session (contract change P3-C1): a level.
    Handle(crate::session::HandleRead),
}

/// A reading of a role, as its type declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedReading {
    pub role: Name,
    pub reading: Name,
    /// The field the condition reads: as written, else the reading's default field, else its
    /// only field. A single-valued reading has one field with its own name.
    pub field: Name,
    /// The reading's arguments as written, then its declared defaults (filters of an event,
    /// query arguments of a level).
    pub args: Vec<(Name, PlanValue)>,
    pub class: ReadingClass,
    /// The declared poll period of a level. `None` for an event.
    pub poll_period: Option<Nanos>,
    /// The period the plan expects the level to be sampled at while the observer is active:
    /// the declared period times the polled observers of the role that can be active together
    /// (plan OD-32 (a)). `None` for an event and for a single read.
    pub effective_period: Option<Nanos>,
}

/// The test of an observation. The operands are values as written, not converted.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanTestExpr {
    Compare {
        op: CompareOp,
        value: PlanValue,
    },
    InRange {
        low: PlanValue,
        high: PlanValue,
    },
    /// `== center +- tolerance` or `!= center +- tolerance`.
    Near {
        op: CompareOp,
        center: PlanValue,
        tolerance: PlanValue,
    },
    Contains(PlanValue),
    Matches(PlanValue),
    /// The source alone: an event that happens.
    Occurs,
}

/// A value of a plan.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanValue {
    /// As written in the line.
    Literal(Value),
    /// `$dut.<path>`: the value the run's profile holds at `path`, read when the plan was
    /// built. An image is the path its entry writes.
    Dut { path: String, value: Value },
    /// A `let` name or a loop variable: known when the run fills it in.
    Slot(SlotId),
    /// The default the type or group declares for a parameter the line does not write
    /// (S2-C decisions 23 item 7): what is sent, with where it came from.
    Default(Value),
    /// The value of a `secret` argument (ADR 0062): where it comes from, never the value. The
    /// host fills it in just before the call.
    Secret(crate::session::SecretSource),
}

/// The name of a slot: its index in [`Plan::slots`](crate::Plan::slots).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotId(pub u32);

/// A name a run fills in: a `let` name, a loop variable or a handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSlot {
    pub id: SlotId,
    pub name: Name,
    pub kind: SlotKind,
    /// The type of its value: the source field's type for a `let`, the type of the listed
    /// values for a loop variable. `None` for a handle.
    pub value_type: Option<ValueType>,
    /// The step and source of the line that names it.
    pub step: StepRef,
    pub source: SourceMap,
    /// A `let` that read a sensitive reading (ADR 0062): its value is a secret, which flows into
    /// `secret` arguments only ([`SecretSource::Sensitive`](crate::session::SecretSource)) and
    /// stands in a record as its mark.
    pub sensitive: bool,
}

/// What kind of name a slot is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Let,
    LoopVariable,
    Handle,
}
