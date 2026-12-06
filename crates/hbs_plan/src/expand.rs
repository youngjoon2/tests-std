//! Files, names and calls (description document, sections 3.2 and 4.10 items 1 and 2): the
//! `import` lines and the name space of each file, and a `call` line resolved to a group and
//! expanded at its call site with its parameters bound.

use std::collections::HashMap;

use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, MAX_CALL_DEPTH,
};
use hbs_catalog::{GroupCommandError, group_command};
use hbs_schema::{Diagnostic, DiagnosticData, Name, ScopeSeg, Severity, TypeName, ValueType};
use hbs_script::{Call, Keyword, Node, NodeKind, ValueExpr};
use hbs_text::ByteRange;

use crate::action::written_arguments;
use crate::bind::{Binder, Ctx, GroupKey, Named, RoleRef, Roles};
use crate::input::{ImportTarget, Listed};
use crate::kind::PlanKind;
use crate::limits::MAX_PLAN_NODES;
use crate::message;
use crate::node::{CallOrigin, PlanCall, PlanNode, PlanNodeKind, PlanValue, WindowAnchor};
use crate::sequence::Owner;
use crate::value::Known;

/// The groups a file sees: its own and those of the files its `import` lines name (design 6.8:
/// not the imports of those files). A name two groups share is not resolved: the finding of
/// the line that brings the second (`group-duplicate`) stands for its calls.
pub(crate) struct Space<'a> {
    groups: Vec<(&'a Name, Group<'a>)>,
    ambiguous: Vec<Name>,
}

/// Findings counted by their file, range and kind, with their data and count.
type Counts = HashMap<(usize, usize, usize, &'static str), Vec<(DiagnosticData, usize)>>;

/// A group: its file and its `group` line.
#[derive(Clone, Copy)]
pub(crate) struct Group<'a> {
    pub(crate) file: usize,
    pub(crate) node: &'a Node,
}

impl Group<'_> {
    fn key(&self) -> GroupKey {
        (self.file, self.node.line)
    }
}

/// A call resolved: the group, where it is defined, and its definition when the registry
/// holds it (a pack group).
struct Target<'a> {
    group: Group<'a>,
    origin: CallOrigin,
    def: Option<&'a CommandDef>,
}

/// What a profile's procedure files give for `dut.<name>` (judgment D-22).
pub(crate) enum Procedure<'a> {
    Found(Group<'a>),
    /// The nearest layer that has the name has two groups of it: its finding stands.
    Ambiguous,
    Missing,
}

/// The `group` lines at file level of a script, with their names.
fn own_groups(nodes: &[Node]) -> Vec<(&Name, &Node)> {
    nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Group(name) => Some((&name.value, node)),
            _ => None,
        })
        .collect()
}

/// Whether the node or a node under it is a `step` line.
fn holds_step(node: &Node) -> bool {
    node.children
        .iter()
        .any(|child| matches!(child.kind, NodeKind::Step(_)) || holds_step(child))
}

/// The first person line (`ask`, `operator`) of the node's subtree, in line order (package
/// FX-ASK1). The groups its `call` lines name are looked at when they are expanded.
fn first_person(node: &Node) -> Option<Keyword> {
    node.children.iter().find_map(|child| match &child.kind {
        NodeKind::Ask(_) => Some(Keyword::Ask),
        NodeKind::Operator(_) => Some(Keyword::Operator),
        _ => first_person(child),
    })
}

/// The end of the last line of a node's subtree.
fn subtree_end(node: &Node) -> usize {
    node.children
        .iter()
        .map(subtree_end)
        .fold(node.range.end, usize::max)
}

impl<'a> Binder<'a> {
    /// A form uses the same name space and parameter declaration as call expansion,
    /// without binding arguments or expanding the group's body.
    pub(crate) fn form_definition(
        &mut self,
        ctx: &Ctx,
        call: &'a Call,
    ) -> Option<(CallOrigin, CommandDef)> {
        if let CommandLookup::Found(def) = self.registry.command(&call.name.value)
            && matches!(def.kind, CommandKind::Code { .. })
        {
            return Some((CallOrigin::Code { id: def.id.clone() }, def.clone()));
        }
        let target = self.resolve(ctx, call)?;
        let definition = self.definition(&target)?;
        Some((target.origin, definition))
    }

    /// The input file each `import` line of file `file` names, by the line's index among the
    /// file's `import` lines.
    fn imported(&self, file: usize) -> Vec<Option<usize>> {
        let Some(unit) = self.units.get(file) else {
            return Vec::new();
        };
        unit.source
            .script
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Import(_)))
            .map(|node| {
                unit.source
                    .imports
                    .iter()
                    .find(|(line, _)| *line == node.line)
                    .and_then(|(_, target)| match target {
                        ImportTarget::File(index) if *index < self.units.len() => Some(*index),
                        _ => None,
                    })
            })
            .collect()
    }

    /// Whether file `to` is reached from file `from` through `import` lines (`from` itself
    /// included).
    fn reaches(&self, from: usize, to: usize) -> bool {
        let mut seen = vec![false; self.units.len()];
        let mut stack = vec![from];
        while let Some(file) = stack.pop() {
            if file == to {
                return true;
            }
            let Some(visited) = seen.get_mut(file) else {
                continue;
            };
            if *visited {
                continue;
            }
            *visited = true;
            stack.extend(self.imported(file).into_iter().flatten());
        }
        false
    }

    /// The name spaces of the test file and of every file its imports reach, each once, with
    /// the findings of their `import` lines (section 4.10, item 1).
    pub(crate) fn imports(&mut self) {
        let mut stack = vec![0];
        let mut seen = vec![false; self.units.len()];
        while let Some(file) = stack.pop() {
            let Some(visited) = seen.get_mut(file) else {
                continue;
            };
            if *visited {
                continue;
            }
            *visited = true;
            self.ensure_space(file);
            stack.extend(self.imported(file).into_iter().flatten());
        }
    }

    /// The name space of file `file`, made once. An `import` line whose input is missing or
    /// not text is `import-missing` (so is one the input does not resolve), a case mismatch
    /// `import-case`, a path of another form `import-path`, an unreadable file
    /// `import-unreadable`, a line of a cycle `import-cycle`, all on the path token. A second
    /// visible group of one name is `group-duplicate` on the `import` line that brings it (on
    /// the second `group` line's name when one file defines it twice).
    pub(crate) fn ensure_space(&mut self, file: usize) {
        if self.spaces.get(file).is_none_or(Option::is_some) {
            return;
        }
        let mut space = Space {
            groups: Vec::new(),
            ambiguous: Vec::new(),
        };
        if self.usable(file) {
            let Some(unit) = self.units.get(file) else {
                return;
            };
            let source = unit.source;
            for (name, node) in own_groups(&source.script.nodes) {
                if space.groups.iter().any(|(seen, _)| *seen == name) {
                    if let NodeKind::Group(written) = &node.kind {
                        self.findings
                            .report(file, PlanKind::GroupDuplicate, written.range);
                    }
                    space.ambiguous.push(name.clone());
                } else {
                    space.groups.push((name, Group { file, node }));
                }
            }
            for node in &source.script.nodes {
                let NodeKind::Import(path) = &node.kind else {
                    continue;
                };
                let target = source
                    .imports
                    .iter()
                    .find(|(line, _)| *line == node.line)
                    .map(|(_, target)| target);
                let kind = match target {
                    None | Some(ImportTarget::Missing | ImportTarget::NotText) => {
                        Some(PlanKind::ImportMissing)
                    }
                    Some(ImportTarget::CaseMismatch { .. }) => Some(PlanKind::ImportCase),
                    Some(ImportTarget::PathForm { .. }) => Some(PlanKind::ImportPath),
                    Some(ImportTarget::Unreadable { .. }) => Some(PlanKind::ImportUnreadable),
                    Some(ImportTarget::File(index)) if *index >= self.units.len() => {
                        Some(PlanKind::ImportMissing)
                    }
                    Some(ImportTarget::File(_)) => None,
                };
                if let Some(kind) = kind {
                    if let Some(ImportTarget::Unreadable { detail }) = target {
                        // The reader's detail is the system's words (or the closure's bound), as
                        // given: the raw marker in both languages (`ux.md` 13.1).
                        let phrase = kind.phrase();
                        let written = &path.value;
                        let diagnostic = hbs_schema::Diagnostic::paired(
                            kind.severity(),
                            kind.layer(),
                            hbs_schema::DiagnosticKind(kind.as_str()),
                            path.range,
                            hbs_schema::language::LocalizedText::render(|lang| {
                                format!(
                                    "{}: {written}: {}",
                                    lang.text(phrase),
                                    hbs_schema::language::RawSource::Unnamed
                                        .marked_in(lang, detail)
                                )
                            }),
                            DiagnosticData::None,
                        );
                        self.findings.push(file, diagnostic);
                    } else {
                        self.findings.report(file, kind, path.range);
                    }
                    continue;
                }
                let Some(ImportTarget::File(imported)) = target else {
                    continue;
                };
                let imported = *imported;
                if self.reaches(imported, file) {
                    self.findings
                        .report(file, PlanKind::ImportCycle, path.range);
                }
                if !self.usable(imported) {
                    continue;
                }
                let Some(other) = self.units.get(imported) else {
                    continue;
                };
                let mut duplicate = false;
                for (name, group) in own_groups(&other.source.script.nodes) {
                    if space.groups.iter().any(|(seen, _)| *seen == name) {
                        duplicate = true;
                        space.ambiguous.push(name.clone());
                    } else {
                        space.groups.push((
                            name,
                            Group {
                                file: imported,
                                node: group,
                            },
                        ));
                    }
                }
                if duplicate {
                    self.findings
                        .report(file, PlanKind::GroupDuplicate, path.range);
                }
            }
        }
        if let Some(slot) = self.spaces.get_mut(file) {
            *slot = Some(space);
        }
    }

    /// The group `name` file `file` sees: `Ok(None)` when two groups share the name (a finding
    /// stands for the call), `Err(())` when none has it.
    fn visible(&mut self, file: usize, name: &Name) -> Result<Option<Group<'a>>, ()> {
        self.ensure_space(file);
        let Some(Some(space)) = self.spaces.get(file) else {
            return Err(());
        };
        if space.ambiguous.contains(name) {
            return Ok(None);
        }
        match space.groups.iter().find(|(seen, _)| *seen == name) {
            Some((_, group)) => Ok(Some(*group)),
            None => Err(()),
        }
    }

    /// The group a `call` line of file `file` names in that file's name space, or the pack
    /// group it names, without a finding: for the checks of a skipped test, whose lines are
    /// not expanded (section 4.10, item 14). `dut.<name>` is not looked up here.
    pub(crate) fn named_group(&mut self, file: usize, call: &'a Call) -> Option<Group<'a>> {
        let written = call.name.value.as_str();
        if written.starts_with("dut.") {
            return None;
        }
        if !written.contains('.') {
            let name = Name::new(written)?;
            return self.visible(file, &name).ok().flatten();
        }
        self.pack_group(&call.name.value).map(|target| target.group)
    }

    /// The group a `call` names (section 4.10, item 1): a name of the file's name space,
    /// `dut.<name>` in the procedure file of the run's profile (and of every listed profile of
    /// the test), `<pack>.<name>` a group command of the registry with its command file in
    /// `pack_groups`. A name nothing defines is `unresolved` on the name.
    fn resolve(&mut self, ctx: &Ctx, call: &'a Call) -> Option<Target<'a>> {
        let written = &call.name;
        let segments: Vec<&str> = written.value.as_str().split('.').collect();
        match segments.as_slice() {
            [single] => {
                let name = Name::new(single)?;
                match self.visible(ctx.file, &name) {
                    Ok(Some(group)) => {
                        let index = self.units.get(group.file)?.index;
                        Some(Target {
                            group,
                            origin: CallOrigin::File { file: index },
                            def: None,
                        })
                    }
                    Ok(None) => None,
                    Err(()) => {
                        self.report(ctx, PlanKind::Unresolved, written.range);
                        None
                    }
                }
            }
            ["dut", procedure] => {
                let name = Name::new(procedure)?;
                self.procedure_in_listed(ctx, &name, written.range);
                let dut = self.dut?;
                let files = self.procedures.clone();
                let group = match self.procedure_group(&files, &name) {
                    Procedure::Found(group) => group,
                    // Two groups of one name in one layer: that finding stands for the call.
                    Procedure::Ambiguous => return None,
                    Procedure::Missing => {
                        let words = message::procedure_missing(
                            dut.name.as_str(),
                            procedure,
                            !files.is_empty(),
                        );
                        let at = ctx.at.unwrap_or(written.range);
                        self.findings.report_message(
                            ctx.file,
                            PlanKind::Unresolved,
                            at,
                            DiagnosticData::None,
                            words,
                        );
                        return None;
                    }
                };
                let index = self.units.get(group.file)?.index;
                Some(Target {
                    group,
                    origin: CallOrigin::Procedure { file: index },
                    def: None,
                })
            }
            _ => {
                let found = self.pack_group(&written.value);
                if found.is_none() {
                    self.report(ctx, PlanKind::Unresolved, written.range);
                }
                found
            }
        }
    }

    /// The `group` line `name` at file level of file `file`.
    fn own_group(&self, file: usize, name: &Name) -> Option<&'a Node> {
        let unit = self.units.get(file)?;
        own_groups(&unit.source.script.nodes)
            .into_iter()
            .find(|(found, _)| *found == name)
            .map(|(_, node)| node)
    }

    /// The pack group `name`: a group command of the registry whose command file is in
    /// `pack_groups`, and its `group` line there (the last name of the id).
    fn pack_group(&mut self, name: &TypeName) -> Option<Target<'a>> {
        let registry = self.registry;
        let CommandLookup::Found(def) = registry.command(name) else {
            return None;
        };
        if def.kind != CommandKind::Group {
            return None;
        }
        let (_, file) = self.pack_groups.iter().find(|(id, _)| *id == def.id)?;
        let file = *file;
        if !self.usable(file) {
            return None;
        }
        let last = Name::new(name.as_str().rsplit('.').next()?)?;
        let node = self.own_group(file, &last)?;
        Some(Target {
            group: Group { file, node },
            origin: CallOrigin::Pack { id: def.id.clone() },
            def: Some(def),
        })
    }

    /// The group `dut.<name>` of a profile whose procedure files are `files`, nearest layer
    /// first (judgment D-22): the first layer whose name space (its own groups and those it
    /// imports) has the name gives it; a farther layer's group of that name is not seen.
    pub(crate) fn procedure_group(&mut self, files: &[usize], name: &Name) -> Procedure<'a> {
        for file in files {
            if !self.usable(*file) {
                continue;
            }
            match self.visible(*file, name) {
                Ok(Some(group)) => return Procedure::Found(group),
                Ok(None) => return Procedure::Ambiguous,
                Err(()) => {}
            }
        }
        Procedure::Missing
    }

    /// `unresolved` with the profile for every listed profile of the test whose procedure
    /// files do not define `name` (design 6.8: every profile of `duts` must have it; judgment
    /// D-19: each listed profile with its own procedure files). The words name the profile
    /// and say that its procedure file has no group of the name.
    pub(crate) fn procedure_in_listed(&mut self, ctx: &Ctx, name: &Name, range: ByteRange) {
        let listed = self.listed;
        for index in ctx.check.clone() {
            let Some(Listed::Profile(input)) = listed.get(index) else {
                continue;
            };
            let files = self
                .listed_procedures
                .get(index)
                .cloned()
                .unwrap_or_default();
            if let Procedure::Missing = self.procedure_group(&files, name) {
                let words = message::procedure_missing(
                    input.profile.name.as_str(),
                    name.as_str(),
                    !files.is_empty(),
                );
                self.findings.report_message(
                    ctx.file,
                    PlanKind::Unresolved,
                    ctx.at.unwrap_or(range),
                    DiagnosticData::Profile {
                        profile: input.profile.name.clone(),
                        limit: None,
                    },
                    words,
                );
            }
        }
    }

    /// The definition of a group of a test, command or procedure file
    /// (`hbs_catalog::group_command`), once per group. A `param` line it refuses is a finding
    /// of the group's file and the group has no definition.
    fn definition(&mut self, target: &Target<'a>) -> Option<CommandDef> {
        if let Some(def) = target.def {
            return Some(def.clone());
        }
        let key = target.group.key();
        if let Some((_, def)) = self.definitions.iter().find(|(seen, _)| *seen == key) {
            return def.clone();
        }
        let unit = self.units.get(target.group.file)?;
        let NodeKind::Group(name) = &target.group.node.kind else {
            return None;
        };
        let origin = match target.origin {
            CallOrigin::Procedure { .. } => CommandOrigin::DutProcedure,
            _ => CommandOrigin::ProjectFile,
        };
        let id = CommandId {
            name: TypeName::new(name.value.as_str())?,
            major: None,
        };
        let answer = group_command(
            id,
            target.group.node,
            unit.source.document,
            origin,
            self.registry,
        );
        let def = match answer {
            Ok(def) => Some(def),
            Err(GroupCommandError::Param { diagnostic, .. }) => {
                self.param_finding(target.group.file, &diagnostic);
                None
            }
            Err(GroupCommandError::NotAGroup | GroupCommandError::NotInDocument) => None,
        };
        self.definitions.push((key, def.clone()));
        def
    }

    /// Whether a script finding of the group's file that stops a plan lies on the group's lines.
    fn script_refuses(&self, group: Group<'a>) -> bool {
        let Some(unit) = self.units.get(group.file) else {
            return false;
        };
        let start = group.node.range.start;
        let end = subtree_end(group.node);
        unit.source.script.diagnostics.iter().any(|diagnostic| {
            matches!(diagnostic.severity, Severity::Error | Severity::Unresolved)
                && diagnostic.range.start >= start
                && diagnostic.range.end <= end
        })
    }

    /// The node of a `call` line (section 4.10, item 2): the group resolved, its parameters
    /// bound (role parameters to roles of the caller of the declared type, value parameters
    /// to values, the declared default when not written), and its lines expanded at the call
    /// site in the name space of the file that defines it. A call of a group the call is
    /// already inside is `group-recursion` on the name; a call deeper than `MAX_CALL_DEPTH`, or
    /// one past `MAX_PLAN_NODES` lines bound, `expansion-limit` on the line; a group holding a
    /// `step` called inside a `step`, `step-in-step` on the line. An expanded line's finding is
    /// a finding of the group's file, and the `call` line gets `call-has-errors` when one of
    /// them, or a script finding on the group's lines, stops a plan.
    pub(crate) fn call(&mut self, ctx: &Ctx, node: &'a Node, call: &'a Call) -> Option<PlanNode> {
        let registry = self.registry;
        if let CommandLookup::Found(def) = registry.command(&call.name.value)
            && matches!(def.kind, CommandKind::Code { .. })
        {
            let (args, roles, _) =
                self.call_arguments(ctx, written_arguments(&call.args, node), call, def)?;
            let line = self.units.get(ctx.file)?.number(node.line)?;
            let path = ctx.inside(ScopeSeg::Call(line)).path;
            let (step, source) = self.place(ctx.file, node, &path)?;
            // A code command declares no confirming reading: what it does is never confirmed
            // (section 3.6), so a `never` under it is `stimulus-unconfirmed`.
            let windows = self.windows_under(ctx, node, WindowAnchor::Call, true, None);
            return Some(PlanNode {
                step,
                source,
                kind: PlanNodeKind::Call(PlanCall {
                    name: call.name.value.clone(),
                    origin: CallOrigin::Code { id: def.id.clone() },
                    args,
                    roles,
                    nodes: Vec::new(),
                    windows,
                }),
            });
        }
        let target = self.resolve(ctx, call)?;
        let key = target.group.key();
        if ctx.calls.contains(&key) {
            self.report(ctx, PlanKind::GroupRecursion, call.name.range);
            return None;
        }
        if ctx.calls.len() >= MAX_CALL_DEPTH || self.visits > MAX_PLAN_NODES {
            self.report(ctx, PlanKind::ExpansionLimit, node.range);
            return None;
        }
        if ctx.in_step && holds_step(target.group.node) {
            self.report(ctx, PlanKind::StepInStep, node.range);
            return None;
        }
        // Package FX-ASK1: a group with a person line, called while a watch is armed, is
        // refused on the call line as the line itself would be in the body; so is one called
        // from a slot step (ADR 0067).
        if let Some(finding) = first_person(target.group.node)
            .and_then(|person| crate::bind::person_refused(ctx, person))
        {
            self.report(ctx, finding, node.range);
            return None;
        }
        let Some(def) = self.definition(&target) else {
            if let Some(used) = self.used.get_mut(target.group.file) {
                *used = true;
            }
            self.report(ctx, PlanKind::CallHasErrors, node.range);
            return None;
        };
        let (args, roles, names) =
            self.call_arguments(ctx, written_arguments(&call.args, node), call, &def)?;
        let line = self.units.get(ctx.file)?.number(node.line)?;
        let inner_path = ctx.inside(ScopeSeg::Call(line)).path;
        let counter = self.new_counter();
        let mark = self.names.len();
        // D-7: a procedure of the run's profile runs only with that profile. Its lines are not
        // checked against the values of the other profiles of the `duts` line: each of them
        // has a procedure file of its own (section 4.10, item 20).
        let check = match target.origin {
            CallOrigin::Procedure { .. } => Vec::new(),
            _ => ctx.check.clone(),
        };
        let inner = Ctx {
            file: target.group.file,
            path: inner_path.clone(),
            roles: Roles::Group(roles.clone()),
            check,
            in_step: ctx.in_step,
            watched: ctx.watched,
            in_slot: ctx.in_slot,
            loops: ctx.loops,
            calls: ctx.calls.iter().copied().chain([key]).collect(),
            floor: mark,
            frame: mark,
            counter,
            at: None,
            duts: ctx.duts,
        };
        for (name, named) in names {
            self.declare(&name, named);
        }
        let found_mark = self.findings.mark();
        // The handles the group starts are the expansion's: it must stop them (design 6.7).
        // The state pairs it takes are its caller's scope's.
        self.expansions = self.expansions.saturating_add(1);
        let expansion = Owner::Group(self.expansions);
        let starter = self.seq.starter;
        self.seq.starter = expansion;
        let body: Vec<&'a Node> = target
            .group
            .node
            .children
            .iter()
            .filter(|child| !matches!(child.kind, NodeKind::About(_) | NodeKind::Param(_)))
            .collect();
        let mut nodes: Vec<PlanNode> = Vec::new();
        for child in body {
            let bound = self.listed_line(&inner, child, &nodes);
            nodes.extend(bound);
        }
        self.report_left(expansion);
        self.seq.starter = starter;
        self.names.truncate(mark);
        if let Some(used) = self.used.get_mut(target.group.file) {
            *used = true;
        }
        let refusing =
            self.findings.refusing_since(found_mark) || self.script_refuses(target.group);
        let made = self.findings.split_off(found_mark);
        self.keep_once(key, made);
        if refusing {
            self.report(ctx, PlanKind::CallHasErrors, node.range);
        }
        let unconfirmed = nodes
            .iter()
            .any(|expanded| self.holds_unconfirmed(expanded));
        let windows = self.windows_under(ctx, node, WindowAnchor::Call, unconfirmed, None);
        let (step, source) = self.place(ctx.file, node, &inner_path)?;
        Some(PlanNode {
            step,
            source,
            kind: PlanNodeKind::Call(PlanCall {
                name: call.name.value.clone(),
                origin: target.origin,
                args,
                roles,
                nodes,
                windows,
            }),
        })
    }

    /// The findings of one expansion of group `key`, without those an earlier expansion of the
    /// group already gave: a group called twice says each of its findings once (as a multiset,
    /// so two equal findings of one expansion stay two).
    fn keep_once(&mut self, key: GroupKey, made: Vec<(usize, Diagnostic)>) {
        let index = match self.emitted.iter().position(|(seen, _)| *seen == key) {
            Some(index) => index,
            None => {
                self.emitted.push((key, Vec::new()));
                self.emitted.len() - 1
            }
        };
        let Some((_, before)) = self.emitted.get_mut(index) else {
            return;
        };
        // The earlier findings, counted by place and kind; the data is compared in the bucket.
        let mut counts: Counts = HashMap::new();
        for (file, diagnostic) in before.iter() {
            let bucket = counts
                .entry((
                    *file,
                    diagnostic.range.start,
                    diagnostic.range.end,
                    diagnostic.kind.0,
                ))
                .or_default();
            match bucket.iter_mut().find(|(data, _)| *data == diagnostic.data) {
                Some((_, count)) => *count += 1,
                None => bucket.push((diagnostic.data.clone(), 1)),
            }
        }
        let mut kept = Vec::new();
        for (file, diagnostic) in made {
            let bucket = counts
                .entry((
                    file,
                    diagnostic.range.start,
                    diagnostic.range.end,
                    diagnostic.kind.0,
                ))
                .or_default();
            match bucket.iter_mut().find(|(data, _)| *data == diagnostic.data) {
                Some((_, count)) if *count > 0 => *count -= 1,
                _ => kept.push((file, diagnostic)),
            }
        }
        before.extend(kept.iter().cloned());
        self.findings.extend(kept);
    }

    /// Whether a node holds an action whose effect the declarations cannot confirm (section
    /// 3.6): for the windows under a `call` line.
    fn holds_unconfirmed(&self, node: &PlanNode) -> bool {
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                let Some(slot) = self.roles.iter().find(|slot| *slot.name == invoke.role) else {
                    return true;
                };
                let Some(kind) = slot.bound else {
                    return true;
                };
                let Some(verb) = kind.verb(&invoke.verb) else {
                    return true;
                };
                self.unconfirmed(
                    crate::bind::BoundRole {
                        name: slot.name,
                        kind,
                        needs: slot.needs,
                        position: slot.position,
                        safe: slot.safe,
                    },
                    verb,
                )
            }
            PlanNodeKind::Step(step) => {
                step.nodes.iter().any(|inner| self.holds_unconfirmed(inner))
            }
            PlanNodeKind::Call(call) => {
                matches!(call.origin, CallOrigin::Code { .. })
                    || call.nodes.iter().any(|inner| self.holds_unconfirmed(inner))
            }
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
                nodes.iter().any(|inner| self.holds_unconfirmed(inner))
            }
            _ => false,
        }
    }

    /// The parameters of a call bound: the value parameters with the caller's value or the
    /// declared default (`Literal`, section 3.4), in declared order; the role parameters with
    /// the caller's role, in declared order; and the names the group's lines read. A group has
    /// no primary parameter (`primary-undeclared`); a role argument names a role of the caller
    /// (`role-unknown`) of the declared type (`value-type`); a required parameter not written
    /// is `arg-missing` on the group name. `None` when a part does not bind.
    #[expect(
        clippy::type_complexity,
        reason = "the three lists a call binds, each in declared order; a struct of them would only rename the tuple"
    )]
    pub(crate) fn call_arguments(
        &mut self,
        ctx: &Ctx,
        arguments: Vec<&'a hbs_script::Argument>,
        call: &'a Call,
        def: &CommandDef,
    ) -> Option<(
        Vec<(Name, PlanValue)>,
        Vec<(Name, Name)>,
        Vec<(Name, Named)>,
    )> {
        let mut complete = true;
        if let Some(primary) = &call.primary {
            self.report(ctx, PlanKind::PrimaryUndeclared, primary.range);
            complete = false;
        }
        let mut written_names: Vec<&Name> = Vec::new();
        let mut values: Vec<(Name, PlanValue, Known)> = Vec::new();
        let mut roles: Vec<(Name, Name)> = Vec::new();
        // ADR 0059: the type each following parameter got in this call, the parameters whose
        // written value has a finding, the `like:` arguments bound once their parameter is,
        // and where each value is written.
        let mut followed: Vec<(Name, ValueType)> = Vec::new();
        let mut failed: Vec<&Name> = Vec::new();
        let mut following: Vec<(&'a hbs_script::Argument, &Name)> = Vec::new();
        let mut written_at: Vec<(&Name, ByteRange)> = Vec::new();
        for argument in arguments {
            let name = &argument.name.value;
            let Some(param) = def.params.iter().find(|param| param.name == *name) else {
                self.report(ctx, PlanKind::ArgUnknown, argument.name.range);
                complete = false;
                continue;
            };
            if written_names.contains(&name) {
                self.report(ctx, PlanKind::ArgDuplicate, argument.name.range);
                complete = false;
                continue;
            }
            written_names.push(name);
            written_at.push((name, argument.value.range));
            match &param.value_type {
                ValueType::AnyQuantity => {
                    match self.any_quantity(ctx, &argument.value) {
                        Some((bound, value_type)) => {
                            followed.push((name.clone(), value_type));
                            values.push((name.clone(), bound.value, bound.known));
                        }
                        None => {
                            failed.push(name);
                            complete = false;
                        }
                    }
                    continue;
                }
                ValueType::Like(target) => {
                    following.push((argument, target));
                    continue;
                }
                _ => {}
            }
            if let ValueType::Role(type_name) = &param.value_type {
                let ValueExpr::Word(role) = &argument.value.value else {
                    self.report(ctx, PlanKind::ValueType, argument.value.range);
                    complete = false;
                    continue;
                };
                match self.role_of(ctx, role) {
                    RoleRef::Bound(bound) if bound.kind.id.name == *type_name => {
                        roles.push((name.clone(), bound.name.clone()));
                    }
                    RoleRef::Bound(_) => {
                        self.report(ctx, PlanKind::ValueType, argument.value.range);
                        complete = false;
                    }
                    RoleRef::Unbound => complete = false,
                    RoleRef::Unknown => {
                        self.report(ctx, PlanKind::RoleUnknown, argument.value.range);
                        complete = false;
                    }
                }
                continue;
            }
            self.arg_place = Some((call.name.value.as_str().to_owned(), name.clone()));
            let bound = self.value(ctx, &argument.value, &param.value_type);
            self.arg_place = None;
            let Some(bound) = bound else {
                failed.push(name);
                complete = false;
                continue;
            };
            if let Some((low, high)) = &param.range {
                complete &= self.in_range(ctx, &bound, &param.value_type, low, high);
            }
            values.push((name.clone(), bound.value, bound.known));
        }
        // A `like:<a>` argument once `a` is bound: a quantity of the dimension `a` got. When the
        // value of `a` has a finding, nothing that leans on it is checked (`hbs_plan.md`, "따르는
        // 차원과 계산 출처").
        while !following.is_empty() {
            let before = following.len();
            let pending: Vec<Name> = following
                .iter()
                .map(|(argument, _)| argument.name.value.clone())
                .collect();
            let mut waiting = Vec::new();
            for (argument, target) in std::mem::take(&mut following) {
                if pending.contains(target) {
                    waiting.push((argument, target));
                    continue;
                }
                let name = &argument.name.value;
                let dimension = if failed.contains(&target) {
                    None
                } else {
                    followed_dimension(def, &followed, target)
                };
                let Some(dimension) = dimension else {
                    failed.push(name);
                    complete = false;
                    continue;
                };
                let place = ValueType::Quantity(dimension);
                match self.like_value(ctx, &argument.value, &place) {
                    Some(bound) => {
                        followed.push((name.clone(), place));
                        values.push((name.clone(), bound.value, bound.known));
                    }
                    None => {
                        failed.push(name);
                        complete = false;
                    }
                }
            }
            following = waiting;
            if following.len() == before {
                // A `like:` that waits on itself: the registry refuses such a declaration
                // (`like-unknown`), so no line of a plan meets it.
                complete = false;
                break;
            }
        }
        for param in &def.params {
            if matches!(def.kind, CommandKind::Code { .. })
                && !written_names.contains(&&param.name)
                && let ValueType::Role(required) = &param.value_type
                && let RoleRef::Bound(bound) = self.role_of(ctx, &param.name)
            {
                if &bound.kind.id.name == required {
                    roles.push((param.name.clone(), bound.name.clone()));
                } else {
                    self.report(ctx, PlanKind::ValueType, call.name.range);
                    complete = false;
                }
                continue;
            }
            if param.required && !written_names.contains(&&param.name) {
                self.report(ctx, PlanKind::ArgMissing, call.name.range);
                complete = false;
            }
        }
        if !complete {
            return None;
        }
        let mut args = Vec::new();
        let mut ordered_roles = Vec::new();
        let mut names = Vec::new();
        for param in &def.params {
            if matches!(param.value_type, ValueType::Role(_)) {
                let (_, role) = roles.iter().find(|(name, _)| *name == param.name)?;
                ordered_roles.push((param.name.clone(), role.clone()));
                names.push((param.name.clone(), Named::Role));
                continue;
            }
            let (value, known) = match values.iter().find(|(name, ..)| *name == param.name) {
                Some((_, value, known)) => (value.clone(), known.clone()),
                None => {
                    let default = param.default.clone()?;
                    (PlanValue::Literal(default.clone()), Known::One(default))
                }
            };
            // A following parameter's type in this call is the one its value got (ADR 0059).
            let value_type = followed
                .iter()
                .find(|(name, _)| *name == param.name)
                .map_or_else(|| param.value_type.clone(), |(_, got)| got.clone());
            args.push((param.name.clone(), value.clone()));
            names.push((
                param.name.clone(),
                Named::Value {
                    value,
                    known,
                    value_type,
                },
            ));
        }
        // An output in the unit of a `unit` parameter needs that unit when the plan is built: a
        // value a run fills in gives the output no type (`hbs_plan.md`, "따르는 차원과 계산
        // 출처").
        for output in &def.outputs {
            let ValueType::LikeUnit(unit) = &output.value_type else {
                continue;
            };
            let late = names.iter().any(|(name, named)| {
                name == unit
                    && matches!(
                        named,
                        Named::Value {
                            value: PlanValue::Slot(_),
                            ..
                        }
                    )
            });
            if late {
                let at = written_at
                    .iter()
                    .find(|(name, _)| *name == unit)
                    .map_or(call.name.range, |(_, range)| *range);
                self.report(ctx, PlanKind::ValueType, at);
                return None;
            }
        }
        Some((args, ordered_roles, names))
    }

    /// The value of a `quantity` argument (ADR 0059): a written quantity, a `$name` or a
    /// `$dut.` value that is a quantity, with its type; anything else is `value-type` on the
    /// value.
    fn any_quantity(
        &mut self,
        ctx: &Ctx,
        written: &hbs_schema::Spanned<ValueExpr>,
    ) -> Option<(crate::value::Bound, ValueType)> {
        let (bound, value_type) = self.listed_value(ctx, written)?;
        if matches!(value_type, ValueType::Quantity(_)) {
            Some((bound, value_type))
        } else {
            self.report(ctx, PlanKind::ValueType, written.range);
            None
        }
    }

    /// The value of a `like:<a>` argument once `a` got a quantity of `place`'s dimension: a
    /// `$name` of another dimension is `dimension-mismatch` on the value (ADR 0059), as a
    /// written quantity or a `$dut.` value of another dimension is.
    fn like_value(
        &mut self,
        ctx: &Ctx,
        written: &hbs_schema::Spanned<ValueExpr>,
        place: &ValueType,
    ) -> Option<crate::value::Bound> {
        if let ValueExpr::Reference(hbs_script::Reference::Name { name, field: None }) =
            &written.value
        {
            let held = match self.lookup(ctx, name) {
                Some(Named::Value { value_type, .. }) => Some(value_type.clone()),
                Some(Named::Slot {
                    value_type: Some(value_type),
                    ..
                }) => Some(value_type.clone()),
                _ => None,
            };
            if let Some(ValueType::Quantity(held)) = held
                && ValueType::Quantity(held) != *place
            {
                self.report(ctx, PlanKind::DimensionMismatch, written.range);
                return None;
            }
        }
        self.value(ctx, written, place)
    }
}

/// The dimension the parameter `target` of `def` has in a call: its declared one, or the one
/// its value got when it follows the call (`followed`). `None` when it follows and its value
/// did not bind.
fn followed_dimension(
    def: &CommandDef,
    followed: &[(Name, ValueType)],
    target: &Name,
) -> Option<hbs_schema::Dimension> {
    let got = followed
        .iter()
        .find(|(name, _)| name == target)
        .map(|(_, got)| got);
    let declared = def
        .params
        .iter()
        .find(|param| param.name == *target)
        .map(|param| &param.value_type);
    match (got, declared) {
        (Some(ValueType::Quantity(dimension)), _)
        | (None, Some(ValueType::Quantity(dimension))) => Some(dimension.clone()),
        _ => None,
    }
}

/// The type of a code command's output in a call whose parameters bound as `names` (ADR 0059):
/// a `like` output has the dimension its parameter got, a `like_unit` output the dimension of
/// the unit its `unit` parameter got; any other output its declared type. `None` when the call
/// gives it none.
pub(crate) fn output_type(
    output: &hbs_catalog::Output,
    names: &[(Name, Named)],
) -> Option<ValueType> {
    let bound = |wanted: &Name| {
        names.iter().find_map(|(name, named)| match named {
            Named::Value {
                value, value_type, ..
            } if name == wanted => Some((value, value_type)),
            _ => None,
        })
    };
    match &output.value_type {
        ValueType::Like(parameter) => match bound(parameter)? {
            (_, ValueType::Quantity(dimension)) => Some(ValueType::Quantity(dimension.clone())),
            _ => None,
        },
        ValueType::LikeUnit(parameter) => match bound(parameter)?.0 {
            PlanValue::Literal(hbs_schema::Value::Unit(unit))
            | PlanValue::Default(hbs_schema::Value::Unit(unit))
            | PlanValue::Dut {
                value: hbs_schema::Value::Unit(unit),
                ..
            } => Some(ValueType::Quantity(unit.dimension.clone())),
            _ => None,
        },
        declared => Some(declared.clone()),
    }
}
