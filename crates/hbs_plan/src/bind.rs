//! The state of the binding of one input and the walk over the executable lines of its files
//! (description document, sections 3.2, 3.3 and 4.10): the files and their line numbers, the
//! names a line can read (`param`, loop variables, `let` names, handles), the slots, the step
//! numbers, and the node each kind of line becomes.
//!
//! The binding of the parts of a line is in the sibling modules: `roles` (the `uses` lines and
//! the safe state), `head` (tests, their heads and the file scope), `action` (actions,
//! `start`, arguments and limits), `observe` (conditions and windows), `expand` (imports,
//! name spaces and calls), `value` (written values against declared types).

use std::collections::HashMap;

use hbs_bench::DutProfile;
use hbs_catalog::{CommandId, DeviceType, Registry};
use hbs_schema::{Diagnostic, DiagnosticData, Name, ScopeSeg, Spanned, StepRef, ValueType};
use hbs_script::{Judge, Node, NodeKind, Operand, ValueExpr};
use hbs_text::{ByteRange, LineId};

use crate::expand::Space;
use crate::input::{Listed, PlanInput, SourceFile};
use crate::kind::{Findings, PlanKind};
use crate::limits::{MAX_EACH_VALUES, MAX_LOOP_DEPTH, MAX_REPEAT};
use crate::node::{PlanNode, PlanNodeKind, PlanSlot, PlanStep, PlanValue, SlotId, SlotKind};
use crate::plan::SourceMap;
use crate::roles::RoleSlot;
use crate::value::{self, Known, Located};

/// One file of the input: its source, its index in the plan's files, and its line numbers.
pub(crate) struct Unit<'a> {
    pub(crate) source: &'a SourceFile<'a>,
    /// The index of the file in the plan's files.
    pub(crate) index: u32,
    numbers: HashMap<LineId, u32>,
    /// Every node of the script is a line of the document (else `source-mismatch`).
    pub(crate) matched: bool,
}

impl<'a> Unit<'a> {
    fn new(source: &'a SourceFile<'a>, index: u32) -> Unit<'a> {
        let numbers: HashMap<LineId, u32> = source
            .document
            .lines()
            .iter()
            .filter_map(|line| Some((line.id, u32::try_from(line.number).ok()?)))
            .collect();
        let matched = source
            .script
            .nodes
            .iter()
            .all(|node| every_line_in(node, &numbers));
        Unit {
            source,
            index,
            numbers,
            matched,
        }
    }

    /// The 1-based number of the line with this id.
    pub(crate) fn number(&self, id: LineId) -> Option<u32> {
        self.numbers.get(&id).copied()
    }
}

/// Whether the node and every node under it is a line of the document. The depth of a script
/// is bounded by `hbs_script::MAX_DEPTH`, so the recursion is too.
fn every_line_in(node: &Node, numbers: &HashMap<LineId, u32>) -> bool {
    numbers.contains_key(&node.line)
        && node
            .children
            .iter()
            .all(|child| every_line_in(child, numbers))
}

/// What a name of a line reads.
#[derive(Clone, Debug)]
pub(crate) enum Named {
    /// A value parameter of the group being expanded: the caller's value.
    Value {
        value: PlanValue,
        known: Known,
        value_type: ValueType,
    },
    /// A role parameter of the group being expanded.
    Role,
    /// A name a run fills in: a `let` name, a loop variable or a handle.
    Slot {
        id: SlotId,
        kind: SlotKind,
        value_type: Option<ValueType>,
        known: Known,
    },
}

/// One name in scope.
#[derive(Clone, Debug)]
pub(crate) struct NameEntry {
    pub(crate) name: Name,
    pub(crate) named: Named,
}

/// How the role names of the lines being bound are read.
#[derive(Clone, Debug)]
pub(crate) enum Roles {
    /// The roles of the test file's `uses` lines.
    File,
    /// The role parameters of a group: the parameter's name and the caller's role.
    Group(Vec<(Name, Name)>),
}

/// A group being expanded: its file and its `group` line.
pub(crate) type GroupKey = (usize, LineId);

/// Where the lines being bound stand.
#[derive(Clone, Debug)]
pub(crate) struct Ctx {
    /// The input file of the lines.
    pub(crate) file: usize,
    /// The scopes of the lines (section 3.2).
    pub(crate) path: Vec<ScopeSeg>,
    pub(crate) roles: Roles,
    /// The profiles of `listed` (indices) that the `$dut` values of these lines are checked
    /// against besides the run's (plan OD-28 (a)).
    pub(crate) check: Vec<usize>,
    /// The lines are inside a `step`.
    pub(crate) in_step: bool,
    /// How many `repeat` and `for each` hold the lines, across calls.
    pub(crate) loops: usize,
    /// The groups being expanded, outermost first.
    pub(crate) calls: Vec<GroupKey>,
    /// The names from this index on are in scope.
    pub(crate) floor: usize,
    /// The `let` names from this index on are of this scope (`let-duplicate`).
    pub(crate) frame: usize,
    /// The step counter of the test or the group expansion.
    pub(crate) counter: usize,
    /// Every finding goes to this range: the lines are not of a document (a type's
    /// `safe.confirm`).
    pub(crate) at: Option<ByteRange>,
}

impl Ctx {
    /// The same place one scope deeper.
    pub(crate) fn inside(&self, segment: ScopeSeg) -> Ctx {
        let mut inner = self.clone();
        inner.path.push(segment);
        inner
    }
}

/// What a role name of a line is.
pub(crate) enum RoleRef<'a> {
    /// No `uses` line (or role parameter) names it.
    Unknown,
    /// Its `uses` line did not bind: that line's finding stands for this one.
    Unbound,
    Bound(BoundRole<'a>),
}

/// A role a line names, bound to its type.
#[derive(Clone, Copy)]
pub(crate) struct BoundRole<'a> {
    /// The role of the run (for a role parameter, the caller's role).
    pub(crate) name: &'a Name,
    pub(crate) kind: &'a DeviceType,
    /// The groups the DUT role needs. `None` without a profile: every group is offered.
    pub(crate) needs: Option<&'a [Name]>,
}

impl BoundRole<'_> {
    /// Whether the members of group `group` may be used on this role (plan OD-30 (a)).
    pub(crate) fn offers(&self, group: &Name) -> bool {
        self.needs.is_none_or(|needs| needs.contains(group))
    }
}

/// The state of the binding of one input.
pub(crate) struct Binder<'a> {
    pub(crate) registry: &'a Registry,
    /// The profile of the run.
    pub(crate) dut: Option<&'a DutProfile>,
    /// The procedure file of the run's profile, as an input file.
    pub(crate) procedures: Option<usize>,
    pub(crate) listed: &'a [Listed<'a>],
    pub(crate) pack_groups: &'a [(CommandId, usize)],
    pub(crate) units: Vec<Unit<'a>>,
    pub(crate) findings: Findings,
    /// The roles of the test file's `uses` lines, one per role, in line order.
    pub(crate) roles: Vec<RoleSlot<'a>>,
    pub(crate) slots: Vec<PlanSlot>,
    slot_base: u32,
    pub(crate) names: Vec<NameEntry>,
    pub(crate) steps: Vec<u32>,
    /// Lines bound so far, expanded lines included (`expansion-limit`).
    pub(crate) visits: usize,
    /// The files whose groups were expanded: their script's diagnostics come to the plan.
    pub(crate) used: Vec<bool>,
    /// The name space of each file, once looked at.
    pub(crate) spaces: Vec<Option<Space<'a>>>,
    /// The files whose `source-mismatch` was reported.
    pub(crate) mismatched: Vec<bool>,
    /// The definitions of the groups expanded so far.
    pub(crate) definitions: Vec<(GroupKey, Option<hbs_catalog::CommandDef>)>,
    /// The findings each group's expansions gave, so that a second expansion does not repeat
    /// them.
    pub(crate) emitted: Vec<(GroupKey, Vec<(usize, Diagnostic)>)>,
}

impl<'a> Binder<'a> {
    /// The binder of one input: `map` gives each input file's index in the plan's files, and
    /// the slots it makes are numbered from `slot_base`.
    pub(crate) fn new(input: &PlanInput<'a>, map: &[u32], slot_base: u32) -> Binder<'a> {
        let units: Vec<Unit<'a>> = input
            .files
            .iter()
            .zip(map)
            .map(|(source, index)| Unit::new(source, *index))
            .collect();
        let count = units.len();
        Binder {
            registry: input.registry,
            dut: input.dut.map(|dut| dut.profile),
            procedures: input.dut.and_then(|dut| dut.procedures),
            listed: input.listed,
            pack_groups: input.pack_groups,
            units,
            findings: Findings::default(),
            roles: Vec::new(),
            slots: Vec::new(),
            slot_base,
            names: Vec::new(),
            steps: Vec::new(),
            visits: 0,
            used: vec![false; count],
            spaces: (0..count).map(|_| None).collect(),
            mismatched: vec![false; count],
            definitions: Vec::new(),
            emitted: Vec::new(),
        }
    }

    /// A finding of the lines of `ctx` on `range`.
    pub(crate) fn report(&mut self, ctx: &Ctx, kind: PlanKind, range: ByteRange) {
        self.findings
            .report(ctx.file, kind, ctx.at.unwrap_or(range));
    }

    /// A finding of the lines of `ctx` on `range`, with `data`.
    pub(crate) fn report_with(
        &mut self,
        ctx: &Ctx,
        kind: PlanKind,
        range: ByteRange,
        data: DiagnosticData,
    ) {
        self.findings
            .report_with(ctx.file, kind, ctx.at.unwrap_or(range), data);
    }

    /// Whether file `file` can be read for lines: its script is of its document. A file that
    /// is not gets `source-mismatch` once, on its range `0..0` (section 4.10, item 11).
    pub(crate) fn usable(&mut self, file: usize) -> bool {
        let Some(unit) = self.units.get(file) else {
            return false;
        };
        if unit.matched {
            return true;
        }
        if let Some(reported) = self.mismatched.get_mut(file)
            && !*reported
        {
            *reported = true;
            self.findings.report(
                file,
                PlanKind::SourceMismatch,
                ByteRange { start: 0, end: 0 },
            );
        }
        false
    }

    /// The step of a line of file `file` inside the scopes `path`, and its source.
    pub(crate) fn place(
        &self,
        file: usize,
        node: &Node,
        path: &[ScopeSeg],
    ) -> Option<(StepRef, SourceMap)> {
        let unit = self.units.get(file)?;
        let line = unit.number(node.line)?;
        Some((
            StepRef {
                input: unit.source.digest.clone(),
                line,
                path: path.to_vec(),
            },
            SourceMap {
                file: unit.index,
                line: node.line,
                range: node.range,
            },
        ))
    }

    /// The node of a line of `ctx` at its path.
    pub(crate) fn node(&self, ctx: &Ctx, node: &Node, kind: PlanNodeKind) -> Option<PlanNode> {
        let (step, source) = self.place(ctx.file, node, &ctx.path)?;
        Some(PlanNode { step, source, kind })
    }

    /// A new slot named on the line `node` of `ctx`.
    pub(crate) fn new_slot(
        &mut self,
        ctx: &Ctx,
        node: &Node,
        name: &Name,
        kind: SlotKind,
        value_type: Option<ValueType>,
    ) -> Option<SlotId> {
        let (step, source) = self.place(ctx.file, node, &ctx.path)?;
        let count = u32::try_from(self.slots.len()).ok()?;
        let id = SlotId(self.slot_base.checked_add(count)?);
        self.slots.push(PlanSlot {
            id,
            name: name.clone(),
            kind,
            value_type,
            step,
            source,
        });
        Some(id)
    }

    /// The name `name` in scope at `ctx`: the latest one declared.
    pub(crate) fn lookup(&self, ctx: &Ctx, name: &Name) -> Option<&Named> {
        self.names
            .get(ctx.floor..)?
            .iter()
            .rev()
            .find(|entry| entry.name == *name)
            .map(|entry| &entry.named)
    }

    pub(crate) fn declare(&mut self, name: &Name, named: Named) {
        self.names.push(NameEntry {
            name: name.clone(),
            named,
        });
    }

    /// Whether a `let` of this name is already in the scope of `ctx`.
    fn let_declared(&self, ctx: &Ctx, name: &Name) -> bool {
        self.names.get(ctx.frame..).is_some_and(|names| {
            names.iter().any(|entry| {
                entry.name == *name
                    && matches!(
                        entry.named,
                        Named::Slot {
                            kind: SlotKind::Let,
                            ..
                        }
                    )
            })
        })
    }

    /// A new step counter (a test, a group expansion); its index.
    pub(crate) fn new_counter(&mut self) -> usize {
        self.steps.push(0);
        self.steps.len() - 1
    }

    /// The next step number of the counter of `ctx`.
    fn next_step(&mut self, ctx: &Ctx) -> Option<u32> {
        let counter = self.steps.get_mut(ctx.counter)?;
        *counter = counter.checked_add(1)?;
        Some(*counter)
    }

    /// The role `name` of a line of `ctx`.
    pub(crate) fn role_of(&self, ctx: &Ctx, name: &Name) -> RoleRef<'a> {
        let actual = match &ctx.roles {
            Roles::File => name,
            Roles::Group(map) => match map.iter().find(|(param, _)| param == name) {
                Some((_, role)) => role,
                None => return RoleRef::Unknown,
            },
        };
        let Some(slot) = self.roles.iter().find(|slot| slot.name == actual) else {
            return RoleRef::Unknown;
        };
        match slot.bound {
            Some(kind) => RoleRef::Bound(BoundRole {
                name: slot.name,
                kind,
                needs: slot.needs,
            }),
            None => RoleRef::Unbound,
        }
    }

    /// The nodes of the lines `nodes`, in line order.
    pub(crate) fn lines(&mut self, ctx: &Ctx, nodes: &'a [Node]) -> Vec<PlanNode> {
        nodes
            .iter()
            .filter_map(|node| self.line(ctx, node))
            .collect()
    }

    /// The node of one executable line, when every part of it binds (section 4.7). A line the
    /// script broke, and a line whose place rule the script's own finding states (an `always`
    /// or a `never` outside a window, a hold outside a window), has no node and no finding of
    /// the binding.
    pub(crate) fn line(&mut self, ctx: &Ctx, node: &'a Node) -> Option<PlanNode> {
        self.visits = self.visits.saturating_add(1);
        match &node.kind {
            NodeKind::Action(action) => self.action(ctx, node, action),
            NodeKind::Call(call) => self.call(ctx, node, call),
            NodeKind::Start(start) => self.start(ctx, node, start),
            NodeKind::Within(within) => {
                let window =
                    self.window(ctx, node, within, crate::node::WindowAnchor::Block, false)?;
                self.node(ctx, node, PlanNodeKind::Window(window))
            }
            NodeKind::Wait(written) => {
                let duration = self.duration(ctx, written)?;
                self.node(
                    ctx,
                    node,
                    PlanNodeKind::Wait {
                        duration: duration.value,
                    },
                )
            }
            NodeKind::WaitUntil { condition, timeout } => {
                let observation =
                    self.observation(ctx, condition, node.range, crate::observe::Site::WaitUntil);
                let timeout = self.duration(ctx, timeout);
                let (observation, timeout) = (observation?, timeout?);
                self.node(
                    ctx,
                    node,
                    PlanNodeKind::WaitUntil {
                        observation,
                        timeout: timeout.value,
                    },
                )
            }
            NodeKind::Expect(Judge {
                condition,
                hold: None,
            }) => {
                let observation =
                    self.observation(ctx, condition, node.range, crate::observe::Site::Check)?;
                self.node(ctx, node, PlanNodeKind::Check(observation))
            }
            NodeKind::Let { name, source } => self.let_line(ctx, node, name, source),
            NodeKind::Stop(handle) => {
                let slot = self.handle(ctx, handle)?;
                self.node(ctx, node, PlanNodeKind::Stop { slot })
            }
            NodeKind::Attach(handle) => {
                let slot = self.handle(ctx, handle)?;
                self.node(ctx, node, PlanNodeKind::Attach { slot })
            }
            NodeKind::Repeat(count) => self.repeat(ctx, node, count),
            NodeKind::ForEach { variable, values } => self.for_each(ctx, node, variable, values),
            NodeKind::Step(title) => self.step_block(ctx, node, title.as_ref()),
            // `always`, `never` and a held `expect` outside a window carry the script's
            // finding; broken lines carry theirs; head and file lines are not items.
            _ => None,
        }
    }

    /// `step [TITLE]`: its own step reference has the path of the step (section 3.2).
    fn step_block(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        title: Option<&Spanned<String>>,
    ) -> Option<PlanNode> {
        let k = self.next_step(ctx)?;
        let mut inner = ctx.inside(ScopeSeg::Step(k));
        inner.in_step = true;
        let nodes = self.lines(&inner, &node.children);
        self.node(
            &inner,
            node,
            PlanNodeKind::Step(PlanStep {
                title: title.map(|title| title.value.clone()),
                nodes,
            }),
        )
    }

    /// `repeat COUNT` and its body once: the count is a whole number from 0 to `MAX_REPEAT`
    /// (`repeat-limit` on the count above it), the loop at most `MAX_LOOP_DEPTH` deep in the
    /// expanded plan (`repeat-limit` on the line). The body of a refused loop is not bound.
    fn repeat(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        count: &'a Spanned<ValueExpr>,
    ) -> Option<PlanNode> {
        if ctx.loops >= MAX_LOOP_DEPTH {
            self.report(ctx, PlanKind::RepeatLimit, node.range);
            return None;
        }
        let bound = self.value(ctx, count, &ValueType::Int)?;
        let out_of_bound = |value: &hbs_schema::Value| matches!(value, hbs_schema::Value::Int(n) if *n < 0 || *n > i128::from(MAX_REPEAT));
        let mut within_bound = true;
        match &bound.known {
            Known::One(value) if out_of_bound(value) => {
                self.report(ctx, PlanKind::RepeatLimit, bound.range);
                within_bound = false;
            }
            Known::Each(located) => {
                for at in located.iter().filter(|at| out_of_bound(&at.value)) {
                    self.findings
                        .report(at.file, PlanKind::RepeatLimit, at.range);
                    within_bound = false;
                }
            }
            _ => {}
        }
        if !within_bound {
            return None;
        }
        let mut inner = ctx.clone();
        inner.loops += 1;
        let mark = self.names.len();
        let nodes = self.lines(&inner, &node.children);
        self.names.truncate(mark);
        self.node(
            ctx,
            node,
            PlanNodeKind::Repeat {
                count: bound.value,
                nodes,
            },
        )
    }

    /// `for each NAME in VALUES` with the values of its `in` lines, and its body once. The
    /// values have one type (`value-type` on a value of another), the slot that type; at most
    /// `MAX_EACH_VALUES` values and `MAX_LOOP_DEPTH` loops (`repeat-limit` on the line). A
    /// line of the body that reads the variable is checked with every listed value.
    fn for_each(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        variable: &'a Spanned<Name>,
        values: &'a [Spanned<ValueExpr>],
    ) -> Option<PlanNode> {
        let mut written: Vec<&'a Spanned<ValueExpr>> = values.iter().collect();
        for child in &node.children {
            if let NodeKind::In(more) = &child.kind {
                written.extend(more);
            }
        }
        if ctx.loops >= MAX_LOOP_DEPTH || written.len() > MAX_EACH_VALUES {
            self.report(ctx, PlanKind::RepeatLimit, node.range);
            return None;
        }
        let mut complete = true;
        let mut listed: Vec<PlanValue> = Vec::new();
        let mut located: Option<Vec<Located>> = Some(Vec::new());
        let mut value_type: Option<ValueType> = None;
        for value in written {
            let Some((bound, of_type)) = self.listed_value(ctx, value) else {
                complete = false;
                continue;
            };
            let fits = match &mut value_type {
                None => {
                    value_type = Some(of_type);
                    true
                }
                Some(first) => value::unify(first, &of_type),
            };
            if !fits {
                self.report(ctx, PlanKind::ValueType, value.range);
                complete = false;
                continue;
            }
            match (&mut located, bound.known) {
                (Some(all), Known::One(one)) => all.push(Located {
                    value: one,
                    file: ctx.file,
                    range: ctx.at.unwrap_or(value.range),
                }),
                (Some(all), Known::Each(each)) => all.extend(each),
                (all, _) => *all = None,
            }
            listed.push(bound.value);
        }
        if !complete {
            return None;
        }
        let slot = self.new_slot(
            ctx,
            node,
            &variable.value,
            SlotKind::LoopVariable,
            value_type.clone(),
        )?;
        let mark = self.names.len();
        self.declare(
            &variable.value,
            Named::Slot {
                id: slot,
                kind: SlotKind::LoopVariable,
                value_type,
                known: located.map_or(Known::Unknown, Known::Each),
            },
        );
        let mut inner = ctx.clone();
        inner.loops += 1;
        let body: Vec<&'a Node> = node
            .children
            .iter()
            .filter(|child| !matches!(child.kind, NodeKind::In(_)))
            .collect();
        let nodes = body
            .into_iter()
            .filter_map(|child| self.line(&inner, child))
            .collect();
        self.names.truncate(mark);
        self.node(
            ctx,
            node,
            PlanNodeKind::ForEach {
                slot,
                values: listed,
                nodes,
            },
        )
    }

    /// `let NAME = SOURCE` outside a window: one read of a level (`needs-window` on an event),
    /// its value named once in its scope (`let-duplicate` on the name).
    fn let_line(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        name: &'a Spanned<Name>,
        source: &'a Operand,
    ) -> Option<PlanNode> {
        if self.let_declared(ctx, &name.value) {
            self.report(ctx, PlanKind::LetDuplicate, name.range);
            return None;
        }
        let bound = self.source(ctx, source, node.range)?;
        if bound.event {
            self.report(ctx, PlanKind::NeedsWindow, bound.range);
            return None;
        }
        let slot = self.new_slot(
            ctx,
            node,
            &name.value,
            SlotKind::Let,
            bound.value_type.clone(),
        )?;
        self.declare(
            &name.value,
            Named::Slot {
                id: slot,
                kind: SlotKind::Let,
                value_type: bound.value_type,
                known: Known::Unknown,
            },
        );
        self.node(
            ctx,
            node,
            PlanNodeKind::Let {
                slot,
                reading: bound.source,
            },
        )
    }

    /// A `let` line in a window: like [`Binder::let_line`], and an event may be read there.
    pub(crate) fn window_let(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        name: &'a Spanned<Name>,
        source: &'a Operand,
    ) -> Option<crate::node::PlanLet> {
        if self.let_declared(ctx, &name.value) {
            self.report(ctx, PlanKind::LetDuplicate, name.range);
            return None;
        }
        let bound = self.source(ctx, source, node.range)?;
        let slot = self.new_slot(
            ctx,
            node,
            &name.value,
            SlotKind::Let,
            bound.value_type.clone(),
        )?;
        self.declare(
            &name.value,
            Named::Slot {
                id: slot,
                kind: SlotKind::Let,
                value_type: bound.value_type,
                known: Known::Unknown,
            },
        );
        let (step, source) = self.place(ctx.file, node, &ctx.path)?;
        Some(crate::node::PlanLet {
            step,
            source,
            slot,
            reading: bound.source,
        })
    }

    /// The slot of the handle a `stop` or `attach` line names: a `start … as NAME` before it in
    /// scope, else `stop-without-start` on the name.
    fn handle(&mut self, ctx: &Ctx, handle: &Spanned<Name>) -> Option<SlotId> {
        let found = match self.lookup(ctx, &handle.value) {
            Some(Named::Slot {
                id,
                kind: SlotKind::Handle,
                ..
            }) => Some(*id),
            _ => None,
        };
        if found.is_none() {
            self.report(ctx, PlanKind::StopWithoutStart, handle.range);
        }
        found
    }
}
