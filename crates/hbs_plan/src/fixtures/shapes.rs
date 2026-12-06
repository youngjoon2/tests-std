//! Helpers the stage-2 plan fixtures are written with: each puts given values into one plan
//! part, with the step and source of the line it is told. A helper decides nothing.

use hbs_catalog::{CommandId, ReadingClass};
use hbs_schema::fixtures::{name, type_id, type_name};
use hbs_schema::{
    DiagnosticData, Digest, EffectClass, Nanos, ScopeSeg, SkipReason, Value, ValueType,
};
use hbs_script::{CompareOp, OnFail};

use crate::fixtures::parts::{File, POLL, equals, lit, word};
use crate::plan::PlanParts;
use crate::{
    CallOrigin, FileScope, Invoke, Observation, ObserveMode, ObservedReading, ObservedSource,
    Observer, Plan, PlanCall, PlanLet, PlanNode, PlanNodeKind, PlanRole, PlanSafe, PlanSlot,
    PlanStart, PlanStep, PlanTest, PlanTestExpr, PlanValue, PlanWindow, RoleSafe, SlotId, SlotKind,
    WindowAnchor, WindowEntry,
};

/// The poll period of the levels of the std pack and the demo pack, as an estimate of one
/// polled observer of a role (plan OD-32 (a)).
pub(crate) const ONE: Option<Nanos> = Some(POLL);

/// A reading of `role` as the plan observes it: the field read, the arguments, the class,
/// the declared poll period and the effective period.
pub(crate) fn reading(
    role: &str,
    reading_name: &str,
    field: &str,
    args: Vec<(&str, PlanValue)>,
    class: ReadingClass,
    effective: Option<Nanos>,
) -> ObservedSource {
    let poll_period = match class {
        ReadingClass::Level => Some(POLL),
        ReadingClass::Event => None,
    };
    ObservedSource::Reading(ObservedReading {
        role: name(role),
        reading: name(reading_name),
        field: name(field),
        args: args
            .into_iter()
            .map(|(arg, value)| (name(arg), value))
            .collect(),
        class,
        poll_period,
        effective_period: effective,
    })
}

/// A single-valued level of `role` (the field has the reading's name).
pub(crate) fn level(role: &str, reading_name: &str, effective: Option<Nanos>) -> ObservedSource {
    reading(
        role,
        reading_name,
        reading_name,
        Vec::new(),
        ReadingClass::Level,
        effective,
    )
}

/// An event of `role`, read at `field`, with its filter arguments.
pub(crate) fn event(
    role: &str,
    reading_name: &str,
    field: &str,
    args: Vec<(&str, PlanValue)>,
) -> ObservedSource {
    reading(role, reading_name, field, args, ReadingClass::Event, None)
}

pub(crate) fn observation(source: ObservedSource, test: PlanTestExpr) -> Observation {
    Observation { source, test }
}

pub(crate) fn compare(op: CompareOp, value: PlanValue) -> PlanTestExpr {
    PlanTestExpr::Compare { op, value }
}

pub(crate) fn between(low: PlanValue, high: PlanValue) -> PlanTestExpr {
    PlanTestExpr::InRange { low, high }
}

pub(crate) fn contains(value: PlanValue) -> PlanTestExpr {
    PlanTestExpr::Contains(value)
}

/// A text value as written.
pub(crate) fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// `$dut.<path>` with the value the run's profile holds there.
pub(crate) fn dut(path: &str, value: Value) -> PlanValue {
    PlanValue::Dut {
        path: path.to_owned(),
        value,
    }
}

/// A role whose position the profile names and whose position reaches a safe state.
pub(crate) fn positioned_role(
    role: &str,
    type_name: &str,
    position: &str,
    verb: &str,
    effect: EffectClass,
    reading: &str,
    confirmed: &str,
) -> PlanRole {
    PlanRole {
        role: name(role),
        type_id: type_id(type_name, 1),
        position: Some(name(position)),
        safe: RoleSafe::Reach(PlanSafe {
            verb: name(verb),
            effect,
            confirm: observation(level(role, reading, None), equals(word(confirmed))),
        }),
    }
}

/// A role whose position sends nothing.
pub(crate) fn idle_role(role: &str, type_name: &str, position: &str) -> PlanRole {
    PlanRole {
        role: name(role),
        type_id: type_id(type_name, 1),
        position: Some(name(position)),
        safe: RoleSafe::Nothing,
    }
}

/// A node of `kind` at line `line` inside `path`.
pub(crate) fn node(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    kind: PlanNodeKind,
) -> PlanNode {
    PlanNode {
        step: file.step(line, path),
        source: file.source(line as usize, written),
        kind,
    }
}

/// An action line `role.verb` with its arguments and windows.
pub(crate) fn invoke(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    role_verb: (&str, &str),
    args: Vec<(&str, PlanValue)>,
    windows: Vec<PlanWindow>,
) -> PlanNode {
    let (role, verb) = role_verb;
    node(
        file,
        line,
        path,
        written,
        PlanNodeKind::Invoke(Invoke {
            role: name(role),
            vendor: None,
            verb: name(verb),
            args: args
                .into_iter()
                .map(|(arg, value)| (name(arg), value))
                .collect(),
            below_min: Vec::new(),
            windows,
        }),
    )
}

/// `role.verb` written without arguments and without windows.
pub(crate) fn plain(file: &File, line: u32, path: &[ScopeSeg], role: &str, verb: &str) -> PlanNode {
    let written = format!("{role}.{verb}");
    invoke(
        file,
        line,
        path,
        &written,
        (role, verb),
        Vec::new(),
        Vec::new(),
    )
}

/// A `step` line: its own step has the path of the step (`path` already ends with `step:k`).
pub(crate) fn step_block(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    title: &str,
    nodes: Vec<PlanNode>,
) -> PlanNode {
    node(
        file,
        line,
        path,
        &format!("step {title}"),
        PlanNodeKind::Step(PlanStep {
            title: Some(title.to_owned()),
            slot: None,
            nodes,
        }),
    )
}

/// What a `call` line binds and expands.
pub(crate) struct Called<'a> {
    pub(crate) name: &'a str,
    pub(crate) origin: CallOrigin,
    pub(crate) args: Vec<(&'a str, PlanValue)>,
    pub(crate) roles: Vec<(&'a str, &'a str)>,
    pub(crate) nodes: Vec<PlanNode>,
    pub(crate) windows: Vec<PlanWindow>,
}

/// A `call` line: its own step has the path of the call (`path` already ends with
/// `call:<line>`).
pub(crate) fn call(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    called: Called<'_>,
) -> PlanNode {
    node(
        file,
        line,
        path,
        written,
        PlanNodeKind::Call(PlanCall {
            name: type_name(called.name),
            origin: called.origin,
            args: called
                .args
                .into_iter()
                .map(|(arg, value)| (name(arg), value))
                .collect(),
            roles: called
                .roles
                .into_iter()
                .map(|(param, role)| (name(param), name(role)))
                .collect(),
            nodes: called.nodes,
            windows: called.windows,
        }),
    )
}

/// The command id `name@major` of a pack group.
pub(crate) fn pack_command(qualified: &str, major: u32) -> CallOrigin {
    CallOrigin::Pack {
        id: CommandId {
            name: type_name(qualified),
            major: Some(major),
        },
    }
}

/// The shape of a `within` line: what it counts from, `D` of `D .. T`, `T`, and `full`.
pub(crate) struct Within {
    pub(crate) anchor: WindowAnchor,
    pub(crate) delay: Option<Value>,
    pub(crate) length: Value,
    pub(crate) full: bool,
}

/// `within T` under an action or a `start` line.
pub(crate) fn after_action(length: Value) -> Within {
    Within {
        anchor: WindowAnchor::Action,
        delay: None,
        length,
        full: false,
    }
}

/// A window at line `line` inside `path`.
pub(crate) fn within(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    shape: Within,
    entries: Vec<WindowEntry>,
) -> PlanWindow {
    PlanWindow {
        step: file.step(line, path),
        source: file.source(line as usize, written),
        anchor: shape.anchor,
        delay: shape.delay.map(lit),
        length: lit(shape.length),
        full: shape.full,
        entries,
    }
}

/// A judging line with its hold and its stimulus mark.
#[expect(
    clippy::too_many_arguments,
    reason = "a fixture helper that takes the members of `Observer` one for one, with the line it reads them from; a struct of the same members would only rename them"
)]
pub(crate) fn judge(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    mode: ObserveMode,
    observed: Observation,
    hold: Option<Value>,
    stimulus_unconfirmed: bool,
) -> Observer {
    Observer {
        step: file.step(line, path),
        source: file.source(line as usize, written),
        mode,
        observation: observed,
        hold: hold.map(lit),
        stimulus_unconfirmed,
    }
}

/// A judging line in a window.
pub(crate) fn entry(observer: Observer) -> WindowEntry {
    WindowEntry::Observer(observer)
}

/// A `let` line in a window.
pub(crate) fn let_entry(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    slot: u32,
    source: ObservedSource,
) -> WindowEntry {
    WindowEntry::Let(PlanLet {
        step: file.step(line, path),
        source: file.source(line as usize, written),
        slot: SlotId(slot),
        reading: source,
    })
}

/// A `start` line with its handle.
pub(crate) fn start(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    written: &str,
    role_stream: (&str, &str),
    slot: u32,
) -> PlanNode {
    let (role, stream) = role_stream;
    node(
        file,
        line,
        path,
        written,
        PlanNodeKind::Start(PlanStart {
            role: name(role),
            stream: name(stream),
            args: Vec::new(),
            slot: SlotId(slot),
            windows: Vec::new(),
        }),
    )
}

/// A name a run fills in, declared at line `line` inside `path`.
pub(crate) fn slot(
    file: &File,
    declared: (u32, &[ScopeSeg], &str),
    id: u32,
    slot_name: &str,
    kind: SlotKind,
    value_type: Option<ValueType>,
) -> PlanSlot {
    let (line, path, written) = declared;
    PlanSlot {
        id: SlotId(id),
        name: name(slot_name),
        kind,
        value_type,
        step: file.step(line, path),
        source: file.source(line as usize, written),
        sensitive: false,
    }
}

/// The head of a test beyond its `test` line.
pub(crate) struct Head<'a> {
    pub(crate) tags: Vec<&'a str>,
    pub(crate) duts: Vec<&'a str>,
    pub(crate) on_fail: OnFail,
    pub(crate) watches: Vec<Observer>,
    pub(crate) skip: Option<SkipReason>,
}

/// A head with these tags, no `duts`, `on fail stop`, no watch, not skipped.
pub(crate) fn tagged<'a>(tags: Vec<&'a str>) -> Head<'a> {
    Head {
        tags,
        duts: Vec::new(),
        on_fail: OnFail::Stop,
        watches: Vec::new(),
        skip: None,
    }
}

/// Test `k`, whose `test` line is `line`, with its head and its three sections.
pub(crate) fn test_with(
    file: &File,
    line: u32,
    k: u32,
    title: &str,
    head: Head<'_>,
    sections: [Vec<PlanNode>; 3],
) -> PlanTest {
    let [setup, body, teardown] = sections;
    let names = |listed: Vec<&str>| listed.into_iter().map(name).collect();
    PlanTest {
        step: file.step(line, &[ScopeSeg::File, ScopeSeg::Test(k)]),
        source: file.source(line as usize, &format!("test {title}")),
        title: title.to_owned(),
        id: None,
        tags: names(head.tags),
        duts: names(head.duts),
        needs: Vec::new(),
        on_fail: head.on_fail,
        watches: head.watches,
        skip: head.skip,
        setup,
        body,
        teardown,
    }
}

/// One test file of a plan: its index, the file `setup` and `teardown`, and its tests.
pub(crate) struct Scope {
    pub(crate) file: u32,
    pub(crate) setup: Vec<PlanNode>,
    pub(crate) teardown: Vec<PlanNode>,
    pub(crate) tests: Vec<PlanTest>,
}

/// A plan of the files `files`, bound to `profile`, of these scopes in order.
pub(crate) fn plan_of(
    files: Vec<Digest>,
    profile: &str,
    roles: Vec<PlanRole>,
    slots: Vec<PlanSlot>,
    scopes: Vec<Scope>,
    diagnostics: Vec<hbs_schema::Diagnostic>,
) -> Plan {
    let mut tests = Vec::new();
    let mut planned = Vec::new();
    for scope in scopes {
        let first = tests.len();
        tests.extend(scope.tests);
        planned.push(FileScope {
            file: scope.file,
            setup: scope.setup,
            teardown: scope.teardown,
            tests: first..tests.len(),
        });
    }
    Plan::assemble(PlanParts {
        files,
        profile: Some(name(profile)),
        roles,
        scopes: planned,
        tests,
        slots,
        diagnostics,
        foreign: Vec::new(),
        suite: None,
        captures: Vec::new(),
    })
}

/// The data of a finding without data.
pub(crate) const NO_DATA: DiagnosticData = DiagnosticData::None;

/// `==` on a value as written.
pub(crate) fn is(value: Value) -> PlanTestExpr {
    compare(CompareOp::Eq, lit(value))
}
