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
use hbs_schema::{Diagnostic, DiagnosticData, Name, Nanos, ScopeSeg, Spanned, StepRef, ValueType};
use hbs_script::{Judge, Keyword, Node, NodeKind, Operand, ValueExpr};
use hbs_text::{ByteRange, LineId};

use crate::expand::Space;
use crate::input::{Listed, PlanInput, ProcedureLayers, SourceFile};
use crate::kind::{Findings, PlanKind};
use crate::limits::{MAX_EACH_VALUES, MAX_LOOP_DEPTH, MAX_REPEAT};
use crate::message;
use crate::node::{
    ObservedSource, PlanNode, PlanNodeKind, PlanSlot, PlanStep, PlanValue, SlotId, SlotKind,
};
use crate::plan::SourceMap;
use crate::preflight::Selection;
use crate::roles::{RoleSlot, SafeVerb};
use crate::sequence::{LineWalk, Owner};
use crate::step_slot::PlannedAnchor;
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

/// The finding of a person line (its head `ask` or `operator`), or of a call of a group whose
/// first person line it is, while a watch of the test is armed (package FX-ASK1). `None` for a
/// keyword that heads no person line.
pub(crate) fn while_watching(person: Keyword) -> Option<PlanKind> {
    match person {
        Keyword::Ask => Some(PlanKind::AskWhileWatching),
        Keyword::Operator => Some(PlanKind::OperatorWhileWatching),
        _ => None,
    }
}

/// The same in a step with a `slot` (ADR 0067): a person's answer cannot keep the slot's time.
pub(crate) fn in_slot(person: Keyword) -> Option<PlanKind> {
    match person {
        Keyword::Ask => Some(PlanKind::AskInSlot),
        Keyword::Operator => Some(PlanKind::OperatorInSlot),
        _ => None,
    }
}

/// The finding of a person line, or of a call of a group whose first person line it is, at the
/// place `ctx`: while a watch is armed, then in a slot step. `None` where a person line may
/// stand.
pub(crate) fn person_refused(ctx: &Ctx, person: Keyword) -> Option<PlanKind> {
    if ctx.watched
        && let Some(kind) = while_watching(person)
    {
        return Some(kind);
    }
    if ctx.in_slot {
        return in_slot(person);
    }
    None
}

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
    /// The lines run while a `watch` of their test is armed: the body of a test with a `watch`
    /// line, and the groups it calls (design 6.6). A person line there is refused (package
    /// FX-ASK1).
    pub(crate) watched: bool,
    /// The lines are of a step with a `slot` (ADR 0067), and the groups they call: a person
    /// line there is refused (`ask-in-slot`, `operator-in-slot`).
    pub(crate) in_slot: bool,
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
    /// The test's `duts` line: how many profiles it names and its line number in the test
    /// file, for the words of `dut-value-missing`. `None` outside a test with a `duts` line.
    pub(crate) duts: Option<(usize, u32)>,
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
    /// The safe position the profile's role names (`safe = "<word>"`).
    pub(crate) position: Option<&'a Name>,
    /// The verb safing sends for the role.
    pub(crate) safe: SafeVerb<'a>,
}

impl BoundRole<'_> {
    /// Whether the members of group `group` may be used on this role (plan OD-30 (a)).
    pub(crate) fn offers(&self, group: &Name) -> bool {
        self.needs.is_none_or(|needs| needs.contains(group))
    }
}

/// A `uses` line whose role the run's profile does not declare (judgment D-20): its role and
/// the range of the role token, whether a line the run binds and applies names the role, and
/// whether a test the run does not apply (one it skips by `duts` or `needs`, one its selection
/// leaves out) does.
pub(crate) struct Undeclared {
    pub(crate) role: Name,
    pub(crate) range: ByteRange,
    pub(crate) bound: std::cell::Cell<bool>,
    pub(crate) skipped: bool,
}

/// The state of the binding of one input.
pub(crate) struct Binder<'a> {
    /// The file whose `uses` lines supply the role scope (zero for a plan input; the
    /// selected document for a form query).
    pub(crate) role_file: usize,
    pub(crate) registry: &'a Registry,
    /// The profile of the run.
    pub(crate) dut: Option<&'a DutProfile>,
    /// The procedure files of the run's profile, as input files: the one its nearest layer
    /// names, then those of the farther layers (judgment D-22), nearest first.
    pub(crate) procedures: Vec<usize>,
    /// The same for each entry of `listed`.
    pub(crate) listed_procedures: Vec<Vec<usize>>,
    /// The roles whose `uses` line names a role the run's profile does not declare, with the
    /// range of the role token (judgment D-20).
    pub(crate) undeclared: Vec<Undeclared>,
    /// The tests the run selects (`--test`, `--tag`; judgment D-20): a test it leaves out is not
    /// applied, as a test the run skips is not.
    pub(crate) selection: Option<&'a Selection>,
    /// The first segment of the path of the file-level `setup` and `teardown` lines: `file`, or
    /// `suite` for a run suite's scope file (ADR 0058).
    pub(crate) file_root: ScopeSeg,
    /// Whether the lines being bound are applied by the run: false while the lines of a test
    /// the selection leaves out are bound. A role such a line names is not bound by the run
    /// (judgment D-20).
    pub(crate) applied: bool,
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
    /// What the lines walked so far hold (the checks in line order, 4.13).
    pub(crate) seq: LineWalk,
    /// The group expansions made so far: the number of the next one.
    pub(crate) expansions: usize,
    /// The lines a `left-held` was given for: a group line left held by two tests is one
    /// finding of the group's file.
    pub(crate) left_reported: Vec<(usize, ByteRange)>,
    /// The findings of the roles held against listed profiles (judgment D-23) made so far: the
    /// listed profile and the range.
    pub(crate) listed_roles_reported: Vec<(usize, ByteRange)>,
    /// The polled level observers of each role among the `watch` lines of the test being
    /// bound (section 3.5).
    pub(crate) watch_polls: Vec<(Name, u64)>,
    /// For the test being bound, the most polled level observers of each role that one line's
    /// windows (or one `wait until`) hold: what a `watch` of that role is sampled beside.
    pub(crate) line_polls: Vec<(Name, u64)>,
    /// The `needs-hold` findings of the windows being bound, by their mark, with the role and
    /// declared period of the level and the source as written: their words name the effective
    /// period, known once every window of the line is bound.
    pub(crate) holds: Vec<(usize, Name, Nanos, String)>,
    /// The member and the argument whose value is being bound, as `type.member` and the
    /// argument's name: for the words of `unit-missing`.
    pub(crate) arg_place: Option<(String, Name)>,
    /// Whether the line about to be bound follows a step with a slot in its list: a `step`
    /// line with a slot then starts on the grid (ADR 0067). Set by [`Binder::listed_line`].
    pub(crate) grid: bool,
    /// What each handle holds: a stream, or a session of a role (contract change P3-C1).
    pub(crate) handles: Vec<(SlotId, HandleOf)>,
    /// The node range of the line being bound: where the stage refusal of a part of it stands.
    pub(crate) current: Option<ByteRange>,
    /// The lines the stage refusal `not-in-this-stage` was given for, once each.
    pub(crate) refused_lines: Vec<(usize, ByteRange)>,
    /// The starts of the streams that declare `max_rate`, for the capture estimate.
    pub(crate) captures: Vec<crate::plan::Capture>,
}

/// What a handle holds (contract change P3-C1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HandleOf {
    Stream,
    /// A session: the role of the run and the session's name.
    Session {
        role: Name,
        session: Name,
    },
}

impl<'a> Binder<'a> {
    /// The binder of one input with the procedure files of the farther layers of the input's
    /// profiles (judgment D-22; [`ProcedureLayers::default`] for an input without one): `map`
    /// gives each input file's index in the plan's files, and the slots it makes are numbered
    /// from `slot_base`.
    pub(crate) fn with_layers(
        input: &PlanInput<'a>,
        layers: ProcedureLayers<'_>,
        map: &[u32],
        slot_base: u32,
    ) -> Binder<'a> {
        let mut procedures: Vec<usize> = input
            .dut
            .and_then(|dut| dut.procedures)
            .into_iter()
            .collect();
        procedures.extend(layers.run.iter().copied());
        let listed_procedures = input
            .listed
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let mut files: Vec<usize> = match entry {
                    Listed::Profile(dut) => dut.procedures.into_iter().collect(),
                    Listed::NotLoaded { .. } => Vec::new(),
                };
                if let Some(farther) = layers.listed.get(index) {
                    files.extend(farther.iter().copied());
                }
                files
            })
            .collect();
        let units: Vec<Unit<'a>> = input
            .files
            .iter()
            .zip(map)
            .map(|(source, index)| Unit::new(source, *index))
            .collect();
        let count = units.len();
        Binder {
            role_file: 0,
            registry: input.registry,
            dut: input.dut.map(|dut| dut.profile),
            procedures,
            listed_procedures,
            undeclared: Vec::new(),
            selection: None,
            file_root: ScopeSeg::File,
            applied: true,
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
            seq: LineWalk::new(Owner::File),
            expansions: 0,
            left_reported: Vec::new(),
            listed_roles_reported: Vec::new(),
            watch_polls: Vec::new(),
            line_polls: Vec::new(),
            holds: Vec::new(),
            arg_place: None,
            grid: false,
            handles: Vec::new(),
            current: None,
            refused_lines: Vec::new(),
            captures: Vec::new(),
        }
    }

    /// The stage refusal `not-in-this-stage` on the line being bound (contract change P3-C1),
    /// once per line.
    pub(crate) fn stage_refuse(&mut self, ctx: &Ctx) {
        if let Some(range) = self.current {
            self.stage_refuse_at(ctx, range);
        }
    }

    /// The stage refusal on the line of `range`, once per line.
    pub(crate) fn stage_refuse_at(&mut self, ctx: &Ctx, range: ByteRange) {
        let at = ctx.at.unwrap_or(range);
        if self.refused_lines.contains(&(ctx.file, at)) {
            return;
        }
        self.refused_lines.push((ctx.file, at));
        self.findings.report(ctx.file, PlanKind::NotInThisStage, at);
    }

    /// What the handle `slot` holds. `None` for a slot no `start` made.
    pub(crate) fn handle_of(&self, slot: SlotId) -> Option<&HandleOf> {
        self.handles
            .iter()
            .find(|(id, _)| *id == slot)
            .map(|(_, held)| held)
    }

    /// Whether the `let` slot `slot` read a sensitive reading (ADR 0062).
    pub(crate) fn is_sensitive(&self, slot: SlotId) -> bool {
        self.slots
            .iter()
            .any(|found| found.id == slot && found.sensitive)
    }

    /// Marks the `let` slot `slot` as one that read a sensitive reading.
    pub(crate) fn mark_sensitive(&mut self, slot: SlotId) {
        for found in &mut self.slots {
            if found.id == slot {
                found.sensitive = true;
            }
        }
    }

    /// Whether `name` is a role name of the lines of `ctx`: a role of the file's `uses` lines, or
    /// in a group a role parameter (`handle-is-role`).
    pub(crate) fn is_role_name(&self, ctx: &Ctx, name: &Name) -> bool {
        match &ctx.roles {
            Roles::File => self.roles.iter().any(|slot| slot.name == name),
            Roles::Group(map) => map.iter().any(|(param, _)| param == name),
        }
    }

    /// The role of the run named `name`, bound.
    pub(crate) fn run_role(&self, name: &Name) -> Option<BoundRole<'a>> {
        let slot = self.roles.iter().find(|slot| slot.name == name)?;
        Some(BoundRole {
            name: slot.name,
            kind: slot.bound?,
            needs: slot.needs,
            position: slot.position,
            safe: slot.safe,
        })
    }

    /// A finding of the lines of `ctx` on `range`. A kind whose words name what the range
    /// holds (`unit-unknown`, `path-needs-raw`, `needs-window`, `always-on-event`) gets them
    /// from the document.
    pub(crate) fn report(&mut self, ctx: &Ctx, kind: PlanKind, range: ByteRange) {
        let written = match ctx.at {
            None => self.written(ctx.file, range),
            Some(_) => None,
        };
        let message = written.and_then(|text| match kind {
            PlanKind::UnitUnknown => Some(message::unit_unknown_of(
                text,
                self.registry.units(),
                self.registry.ambiguous_unit(text),
            )),
            PlanKind::PathNeedsRaw => Some(message::path_needs_raw(text)),
            PlanKind::NeedsWindow => Some(message::needs_window(text)),
            PlanKind::AlwaysOnEvent => Some(message::always_on_event(text)),
            _ => None,
        });
        let at = ctx.at.unwrap_or(range);
        match message {
            Some(message) => {
                self.findings
                    .report_message(ctx.file, kind, at, DiagnosticData::None, message);
            }
            None => self.findings.report(ctx.file, kind, at),
        }
    }

    /// The text at `range` of input file `file`, as written.
    pub(crate) fn written(&self, file: usize, range: ByteRange) -> Option<&'a str> {
        let unit = self.units.get(file)?;
        let document: &'a hbs_text::TextDocument = unit.source.document;
        document.text(range)
    }

    /// `left-held` on each line `owner` still holds, once per line (4.13.1).
    pub(crate) fn report_left(&mut self, owner: Owner) {
        for (file, range) in self.seq.left(owner) {
            if self.left_reported.contains(&(file, range)) {
                continue;
            }
            self.left_reported.push((file, range));
            self.findings.report(file, PlanKind::LeftHeld, range);
        }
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
            sensitive: false,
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
                position: slot.position,
                safe: slot.safe,
            }),
            None => {
                // A line the run binds names a role its profile does not declare: that `uses`
                // line's `role-undeclared` stands (judgment D-20).
                if let Some(undeclared) = self
                    .undeclared
                    .iter()
                    .find(|undeclared| undeclared.role == *slot.name)
                    .filter(|_| self.applied)
                {
                    undeclared.bound.set(true);
                }
                RoleRef::Unbound
            }
        }
    }

    /// The nodes of the lines `nodes`, in line order.
    pub(crate) fn lines(&mut self, ctx: &Ctx, nodes: &'a [Node]) -> Vec<PlanNode> {
        let mut bound = Vec::new();
        for node in nodes {
            bound.extend(self.listed_line(ctx, node, &bound));
        }
        bound
    }

    /// The node of one line of a list of lines (a test body, a step, a group body, a loop
    /// body) whose nodes so far are `before`: a step with a slot right after a step with a slot
    /// starts on the grid (ADR 0067, `hbs_plan.md` "SLOT-C").
    pub(crate) fn listed_line(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        before: &[PlanNode],
    ) -> Option<PlanNode> {
        self.grid = matches!(
            before.last().map(|last| &last.kind),
            Some(PlanNodeKind::Step(PlanStep { slot: Some(_), .. }))
        );
        self.line(ctx, node)
    }

    /// The node of one executable line, when every part of it binds (section 4.7). A line the
    /// script broke, and a line whose place rule the script's own finding states (an `always`
    /// or a `never` outside a window, a hold outside a window), has no node and no finding of
    /// the binding.
    pub(crate) fn line(&mut self, ctx: &Ctx, node: &'a Node) -> Option<PlanNode> {
        let outer = self.current.replace(node.range);
        let bound = self.line_here(ctx, node);
        self.current = outer;
        bound
    }

    fn line_here(&mut self, ctx: &Ctx, node: &'a Node) -> Option<PlanNode> {
        self.visits = self.visits.saturating_add(1);
        match &node.kind {
            NodeKind::Action(action) => self.action(ctx, node, action),
            NodeKind::Call(call) => self.call(ctx, node, call),
            NodeKind::Start(start) => self.start(ctx, node, start),
            NodeKind::Within(within) => {
                let window =
                    self.window(ctx, node, within, crate::node::WindowAnchor::Block, false);
                let mut windows: Vec<crate::node::PlanWindow> = window.into_iter().collect();
                self.estimate(ctx, &mut windows, None);
                let window = windows.pop()?;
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
                let (mut observation, timeout) = (observation?, timeout?);
                self.sampled_alone(&mut observation.source);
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
                at_end: None,
            }) => {
                let observation =
                    self.observation(ctx, condition, node.range, crate::observe::Site::Check)?;
                self.node(ctx, node, PlanNodeKind::Check(observation))
            }
            NodeKind::Let { name, source } => self.let_line(ctx, node, name, source),
            NodeKind::Stop(handle) => {
                let slot = self.handle(ctx, handle, true)?;
                self.node(ctx, node, PlanNodeKind::Stop { slot })
            }
            NodeKind::Attach(handle) => {
                let slot = self.handle(ctx, handle, false)?;
                self.attach_artifacts(ctx, slot, handle.range);
                self.node(ctx, node, PlanNodeKind::Attach { slot })
            }
            NodeKind::Update(update) => self.update(ctx, node, update),
            NodeKind::Repeat(count) => self.repeat(ctx, node, count),
            NodeKind::ForEach { variable, values } => self.for_each(ctx, node, variable, values),
            NodeKind::Step(title) => self.step_block(ctx, node, title.as_ref()),
            NodeKind::Ask(text) => self.person(ctx, node, Keyword::Ask, text, |text| {
                PlanNodeKind::Ask { text }
            }),
            NodeKind::Operator(text) => self.person(ctx, node, Keyword::Operator, text, |text| {
                PlanNodeKind::Operator { text }
            }),
            // A CSV draft's `unconverted` line has no node: its `unconverted-line` is made once
            // for the whole test file, a test the run does not apply included (`build`).
            NodeKind::Unconverted(_) => None,
            // `always`, `never` and a held `expect` outside a window carry the script's
            // finding; broken lines carry theirs; head and file lines are not items.
            _ => None,
        }
    }

    /// `ask TEXT` or `operator TEXT` (package FX-ASK1): the text is a value of type text, as a
    /// text argument is (a `"..."` text, a `$dut.` value, a `$name` the run fills in). While a
    /// watch of the test is armed the line is refused (`ask-while-watching`,
    /// `operator-while-watching`, design 6.6), and the line has no node.
    fn person(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        person: Keyword,
        text: &'a Spanned<ValueExpr>,
        kind: impl FnOnce(PlanValue) -> PlanNodeKind,
    ) -> Option<PlanNode> {
        if let Some(finding) = person_refused(ctx, person) {
            self.report(ctx, finding, node.range);
            return None;
        }
        let bound = self.value(ctx, text, &ValueType::Text)?;
        self.node(ctx, node, kind(bound.value))
    }

    /// `step [TITLE]`: its own step reference has the path of the step (section 3.2). A first
    /// line `slot W` gives the step its slot (ADR 0067): its lines are bound in the step's
    /// scope, and a slot that does not bind leaves the step without a node, its finding saying
    /// why.
    fn step_block(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        title: Option<&Spanned<String>>,
    ) -> Option<PlanNode> {
        let anchor = if std::mem::take(&mut self.grid) {
            PlannedAnchor::Grid
        } else {
            PlannedAnchor::Start
        };
        let k = self.next_step(ctx)?;
        let mut inner = ctx.inside(ScopeSeg::Step(k));
        inner.in_step = true;
        let written = node.children.first().and_then(|first| match &first.kind {
            NodeKind::Slot(slot) => Some((first, slot)),
            _ => None,
        });
        inner.in_slot = written.is_some();
        let slot = written.map(|(line, slot)| self.step_slot(&inner, line, slot, anchor));
        let nodes = self.lines(&inner, &node.children);
        let slot = match slot {
            None => None,
            Some(bound) => {
                let (bound, length, range) = bound?;
                self.slot_overrun(&inner, length, range, &nodes);
                Some(bound)
            }
        };
        self.node(
            &inner,
            node,
            PlanNodeKind::Step(PlanStep {
                title: title.map(|title| title.value.clone()),
                slot,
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
        let mut nodes = Vec::new();
        for child in body {
            let bound = self.listed_line(&inner, child, &nodes);
            nodes.extend(bound);
        }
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
        if bound.sensitive {
            self.mark_sensitive(slot);
        }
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

    /// A `let` line in a window: like [`Binder::let_line`], and an event may be read there. It
    /// takes the first value inside the window, so its source is read over time
    /// ([`Binder::sampled`]).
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
        let outer = self.current.replace(node.range);
        let bound = self.source(ctx, source, node.range);
        self.current = outer;
        let bound = bound?;
        if !self.sampled(ctx, &bound) {
            return None;
        }
        let slot = self.new_slot(
            ctx,
            node,
            &name.value,
            SlotKind::Let,
            bound.value_type.clone(),
        )?;
        if bound.sensitive {
            self.mark_sensitive(slot);
        }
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
    /// scope, else `stop-without-start` on the name (4.13.1). A `stop` needs the handle held
    /// (not stopped yet, in line order) and lets it go; an `attach` also takes a stopped one.
    fn handle(&mut self, ctx: &Ctx, handle: &Spanned<Name>, stopping: bool) -> Option<SlotId> {
        let found = match self.lookup(ctx, &handle.value) {
            Some(Named::Slot {
                id,
                kind: SlotKind::Handle,
                ..
            }) => Some(*id),
            _ => None,
        };
        let found = found.filter(|slot| !stopping || self.seq.held(*slot));
        match found {
            Some(slot) => {
                if stopping {
                    self.seq.stop(slot);
                }
            }
            None => self.report(ctx, PlanKind::StopWithoutStart, handle.range),
        }
        found
    }

    /// The effective period of a level read by one line alone (`wait until`): its declared
    /// period times the one reader and the test's polled `watch` lines of the role (3.5).
    fn sampled_alone(&mut self, source: &mut ObservedSource) {
        let ObservedSource::Reading(reading) = source else {
            return;
        };
        let Some(poll) = reading.poll_period else {
            return;
        };
        let role = reading.role.clone();
        self.note_line(&[(role.clone(), 1)]);
        let count = 1 + self.watch_count(&role);
        reading.effective_period = Some(Nanos(poll.0.saturating_mul(count)));
    }

    /// The polled `watch` lines of the test being bound that read role `role`.
    pub(crate) fn watch_count(&self, role: &Name) -> u64 {
        self.watch_polls
            .iter()
            .find(|(name, _)| name == role)
            .map_or(0, |(_, count)| *count)
    }

    /// One line's polled level observers, by role: the most of each role in the test so far.
    pub(crate) fn note_line(&mut self, counts: &[(Name, u64)]) {
        for (role, count) in counts {
            match self.line_polls.iter_mut().find(|(name, _)| name == role) {
                Some((_, most)) => *most = (*most).max(*count),
                None => self.line_polls.push((role.clone(), *count)),
            }
        }
    }
}
