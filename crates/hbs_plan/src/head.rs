//! The tests of a test file and its file scope (description document, sections 3.1, 3.2 and
//! 4.10 item 7): the test head (`id`, `tags`, `duts`, `needs`, `on fail`, `watch`), whether
//! the test applies to the run's profile, the profiles a test's `$dut` values are checked
//! against, and the sections of the test and of the file.

use std::collections::HashMap;

use hbs_schema::{DiagnosticData, Name, Nanos, ScopeSeg, SkipReason, Spanned};
use hbs_script::{Condition, ConditionTest, Node, NodeKind, OnFail, Operand, Reference, ValueExpr};
use hbs_text::ByteRange;

use crate::bind::{Binder, Ctx, Roles};
use crate::input::Listed;
use crate::kind::PlanKind;
use crate::node::{ObservedSource, PlanNode};
use crate::plan::PlanTest;
use crate::sequence::{LineWalk, Owner};

/// The polled level sources among `sources`, counted by role, in the order of their first one.
pub(crate) fn polled<'s>(sources: impl Iterator<Item = &'s ObservedSource>) -> Vec<(Name, u64)> {
    let mut counts: Vec<(Name, u64)> = Vec::new();
    for source in sources {
        let ObservedSource::Reading(reading) = source else {
            continue;
        };
        if reading.poll_period.is_none() {
            continue;
        }
        match counts.iter_mut().find(|(name, _)| *name == reading.role) {
            Some((_, count)) => *count = count.saturating_add(1),
            None => counts.push((reading.role.clone(), 1)),
        }
    }
    counts
}

/// What the test file binds to: its file `setup` and `teardown` and its tests.
pub(crate) struct FileParts {
    pub(crate) setup: Vec<PlanNode>,
    pub(crate) teardown: Vec<PlanNode>,
    pub(crate) tests: Vec<PlanTest>,
}

/// The `$dut.<path>` values written on a line and on the lines under it, with their ranges.
fn dut_values<'n>(node: &'n Node, found: &mut Vec<(&'n [Name], ByteRange)>) {
    let mut value = |written: &'n Spanned<ValueExpr>| dut_value(written, found);
    match &node.kind {
        NodeKind::Action(action) => {
            action.primary.iter().for_each(&mut value);
            action
                .args
                .iter()
                .for_each(|argument| value(&argument.value));
        }
        NodeKind::Call(call) => {
            call.primary.iter().for_each(&mut value);
            call.args.iter().for_each(|argument| value(&argument.value));
        }
        NodeKind::Start(start) => {
            start.primary.iter().for_each(&mut value);
            start
                .args
                .iter()
                .for_each(|argument| value(&argument.value));
        }
        NodeKind::ArgumentLine(arguments) => {
            arguments.iter().for_each(|argument| value(&argument.value));
        }
        NodeKind::Wait(written)
        | NodeKind::Repeat(written)
        | NodeKind::Ask(written)
        | NodeKind::Operator(written) => value(written),
        NodeKind::WaitUntil { condition, timeout } => {
            condition_values(condition, found);
            dut_value(timeout, found);
        }
        NodeKind::Expect(judge)
        | NodeKind::Always(judge)
        | NodeKind::Never(judge)
        | NodeKind::Then(judge) => {
            condition_values(&judge.condition, found);
            if let Some(hold) = &judge.hold {
                dut_value(hold, found);
            }
        }
        NodeKind::Slot(slot) => value(&slot.length),
        NodeKind::Within(within) => {
            within.delay.iter().for_each(&mut value);
            value(&within.length);
        }
        NodeKind::ForEach { values, .. } | NodeKind::In(values) => {
            values.iter().for_each(&mut value);
        }
        NodeKind::Let { source, .. } => operand_values(source, found),
        NodeKind::Watch { condition, .. } => condition_values(condition, found),
        _ => {}
    }
    for child in &node.children {
        dut_values(child, found);
    }
}

/// The `$dut.<path>` values of a condition: its source's arguments and its test's values.
fn condition_values<'n>(condition: &'n Condition, found: &mut Vec<(&'n [Name], ByteRange)>) {
    operand_values(&condition.left, found);
    match &condition.test {
        ConditionTest::Compare { value, .. }
        | ConditionTest::Contains(value)
        | ConditionTest::Matches(value) => dut_value(value, found),
        ConditionTest::InRange { low, high } => {
            dut_value(low, found);
            dut_value(high, found);
        }
        _ => {}
    }
}

fn operand_values<'n>(operand: &'n Operand, found: &mut Vec<(&'n [Name], ByteRange)>) {
    match operand {
        Operand::Reading { args, .. } => {
            for argument in args {
                dut_value(&argument.value, found);
            }
        }
        Operand::Call(call) => {
            for argument in &call.args {
                dut_value(&argument.value, found);
            }
        }
        _ => {}
    }
}

fn dut_value<'n>(written: &'n Spanned<ValueExpr>, found: &mut Vec<(&'n [Name], ByteRange)>) {
    match &written.value {
        ValueExpr::Reference(Reference::Dut { path }) => found.push((path, written.range)),
        ValueExpr::Toleranced { center, tolerance } => {
            dut_value(center, found);
            dut_value(tolerance, found);
        }
        _ => {}
    }
}

/// The `call` lines at and under a line that do not name a procedure (`dut.<name>`), each
/// with its call.
fn group_calls<'n>(node: &'n Node, found: &mut Vec<(&'n Node, &'n hbs_script::Call)>) {
    if let NodeKind::Call(call) = &node.kind
        && !call.name.value.as_str().starts_with("dut.")
    {
        found.push((node, call));
    }
    for child in &node.children {
        group_calls(child, found);
    }
}

/// The `call dut.<name>` lines at and under a line, with the name and its range.
fn procedure_calls(node: &Node, found: &mut Vec<(Name, ByteRange)>) {
    if let NodeKind::Call(call) = &node.kind
        && let Some(name) = call
            .name
            .value
            .as_str()
            .strip_prefix("dut.")
            .and_then(Name::new)
    {
        found.push((name, call.name.range));
    }
    for child in &node.children {
        procedure_calls(child, found);
    }
}

/// The names a line and the lines under it may give as a role: the role of an action and of
/// a `start`, the role of a reading, and every word value of a `call` (a role argument).
/// Only the roles of the `uses` lines among them are looked at (judgment D-23).
fn role_words<'n>(node: &'n Node, found: &mut Vec<&'n Name>) {
    fn words<'n>(arguments: &'n [hbs_script::Argument], found: &mut Vec<&'n Name>) {
        for argument in arguments {
            if let ValueExpr::Word(name) = &argument.value.value {
                found.push(name);
            }
        }
    }
    fn call_words<'n>(call: &'n hbs_script::Call, found: &mut Vec<&'n Name>) {
        words(&call.args, found);
        if let Some(primary) = &call.primary
            && let ValueExpr::Word(name) = &primary.value
        {
            found.push(name);
        }
    }
    fn operand<'n>(operand: &'n Operand, found: &mut Vec<&'n Name>) {
        match operand {
            Operand::Reading { role, .. } => found.push(&role.value),
            Operand::Call(call) => call_words(call, found),
            _ => {}
        }
    }
    match &node.kind {
        NodeKind::Action(action) => found.push(&action.role.value),
        NodeKind::Start(start) => found.push(&start.role.value),
        NodeKind::Call(call) => call_words(call, found),
        NodeKind::ArgumentLine(arguments) => words(arguments, found),
        NodeKind::WaitUntil { condition, .. } | NodeKind::Watch { condition, .. } => {
            operand(&condition.left, found);
        }
        NodeKind::Expect(judge)
        | NodeKind::Always(judge)
        | NodeKind::Never(judge)
        | NodeKind::Then(judge) => {
            operand(&judge.condition.left, found);
        }
        NodeKind::Let { source, .. } => operand(source, found),
        _ => {}
    }
    for child in &node.children {
        role_words(child, found);
    }
}

impl<'a> Binder<'a> {
    /// Judgment D-23: the roles that the lines `nodes` use, held against each listed profile
    /// of `check` that they apply to (`needs`: the profile declares every feature): the role
    /// is declared (`role-undeclared`), of the `uses` line's type (`role-type-mismatch`) and
    /// needs the line's groups (`group-missing`), on the `uses` line's tokens, each with the
    /// profile (`Profile { profile }`) and its name in the words. Each finding once per profile
    /// and token.
    fn listed_roles(&mut self, check: &[usize], needs: &[&Spanned<Name>], nodes: &'a [Node]) {
        let Some(unit) = self.units.get(self.role_file) else {
            return;
        };
        let script = unit.source.script;
        let mut named: Vec<&Name> = Vec::new();
        for node in nodes {
            role_words(node, &mut named);
        }
        let listed = self.listed;
        for index in check {
            let Some(Listed::Profile(input)) = listed.get(*index) else {
                continue;
            };
            let profile = input.profile;
            let applies = needs
                .iter()
                .all(|feature| profile.features.contains(&feature.value));
            if !applies {
                continue;
            }
            for node in &script.nodes {
                let NodeKind::Uses(uses) = &node.kind else {
                    continue;
                };
                if !named.contains(&&uses.role.value) {
                    continue;
                }
                let role = uses.role.value.as_str();
                let name = profile.name.as_str();
                let declared = profile
                    .roles
                    .iter()
                    .find(|declared| declared.name == uses.role.value);
                let Some(declared) = declared else {
                    self.listed_role_finding(
                        *index,
                        PlanKind::RoleUndeclared,
                        uses.role.range,
                        crate::message::Wording {
                            english: format!(
                                "DUT profile {name} does not declare the role {role}."
                            ),
                            korean: format!("DUT 프로필 `{name}`에 없는 역할: `{role}`."),
                        },
                    );
                    continue;
                };
                if declared.type_name.as_str() != uses.type_name.value.as_str() {
                    let theirs = declared.type_name.as_str();
                    let ours = uses.type_name.value.as_str();
                    self.listed_role_finding(
                        *index,
                        PlanKind::RoleTypeMismatch,
                        uses.type_name.range,
                        crate::message::Wording {
                            english: format!(
                                "DUT profile {name} gives the role {role} the type {theirs}, not {ours}."
                            ),
                            korean: format!(
                                "DUT 프로필 `{name}`의 역할 `{role}`에 준 타입: `{theirs}`(기대한 타입: `{ours}`)."
                            ),
                        },
                    );
                    continue;
                }
                for group in &uses.needs {
                    if declared.needs.contains(&group.value) {
                        continue;
                    }
                    let wanted = group.value.as_str();
                    self.listed_role_finding(
                        *index,
                        PlanKind::GroupMissing,
                        group.range,
                        crate::message::Wording {
                            english: format!(
                                "In DUT profile {name} the role {role} does not need the group {wanted}."
                            ),
                            korean: format!(
                                "DUT 프로필 `{name}`의 역할 `{role}`의 needs에 없는 그룹: `{wanted}`."
                            ),
                        },
                    );
                }
            }
        }
    }

    /// One finding of [`Binder::listed_roles`] on the `uses` line, once per listed profile and
    /// range.
    fn listed_role_finding(
        &mut self,
        index: usize,
        kind: PlanKind,
        range: ByteRange,
        words: crate::message::Wording,
    ) {
        if self.listed_roles_reported.contains(&(index, range)) {
            return;
        }
        self.listed_roles_reported.push((index, range));
        let Some(Listed::Profile(input)) = self.listed.get(index) else {
            return;
        };
        let data = DiagnosticData::Profile {
            profile: input.profile.name.clone(),
            limit: None,
        };
        self.findings
            .report_message(self.role_file, kind, range, data, words);
    }

    /// The listed profiles (indices into `listed`) that the `duts` names `names` give, other
    /// than the run's.
    fn listed_of(&self, names: &[&Name]) -> Vec<usize> {
        let run = self.dut.map(|dut| &dut.name);
        self.listed
            .iter()
            .enumerate()
            .filter_map(|(index, listed)| match listed {
                Listed::Profile(input)
                    if names.contains(&&input.profile.name) && Some(&input.profile.name) != run =>
                {
                    Some(index)
                }
                _ => None,
            })
            .collect()
    }

    /// The `duts` names of a test, in the order written.
    fn duts_of(test: &'a Node) -> Vec<&'a Spanned<Name>> {
        test.children
            .iter()
            .filter_map(|child| match &child.kind {
                NodeKind::Duts(names) => Some(names.iter()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The file scope and the tests of the test file, in file order.
    pub(crate) fn bind_file(&mut self) -> FileParts {
        let mut parts = FileParts {
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: Vec::new(),
        };
        let Some(unit) = self.units.first() else {
            return parts;
        };
        let script = unit.source.script;
        self.test_names(&script.nodes);
        // File `setup` and `teardown` are checked against every profile a test of the file
        // lists (section 4.10, item 7).
        let mut every: Vec<&Name> = Vec::new();
        for node in &script.nodes {
            if let NodeKind::Test(_) = node.kind {
                every.extend(Self::duts_of(node).into_iter().map(|name| &name.value));
            }
        }
        let file_check = self.listed_of(&every);
        // Judgment D-23: the roles the file `setup` and `teardown` use, against every profile
        // a test of the file lists.
        for node in &script.nodes {
            if let NodeKind::Setup | NodeKind::Teardown = node.kind {
                self.listed_roles(&file_check, &[], &node.children);
            }
        }
        // The lines are walked in the order a run reaches them (4.13): the file `setup`, each
        // test from the state the file `setup` leaves, then the file `teardown` from that same
        // state; what the file scope still holds at its end is `left-held`.
        self.seq = LineWalk::new(Owner::File);
        for node in &script.nodes {
            if let NodeKind::Setup = node.kind {
                let ctx = self.file_ctx(ScopeSeg::Setup, &file_check);
                parts.setup.extend(self.lines(&ctx, &node.children));
            }
        }
        let after_setup = self.seq.clone();
        let mut count: u32 = 0;
        for node in &script.nodes {
            if let NodeKind::Test(title) = &node.kind {
                // A step reference numbers tests with a `u32`. No document holds that many
                // test lines; a test past the last number would get none.
                let Some(k) = count.checked_add(1) else {
                    continue;
                };
                count = k;
                self.seq = after_setup.entering(Owner::Test);
                parts.tests.extend(self.test_line(node, title, k));
                self.report_left(Owner::Test);
            }
        }
        self.seq = after_setup;
        for node in &script.nodes {
            if let NodeKind::Teardown = node.kind {
                // The names the file `teardown` makes are its own.
                let mark = self.names.len();
                let ctx = self.file_ctx(ScopeSeg::Teardown, &file_check);
                parts.teardown.extend(self.lines(&ctx, &node.children));
                self.names.truncate(mark);
            }
        }
        self.report_left(Owner::File);
        parts
    }

    /// D-16 (FR-ALL-01): a name `--test` takes, a title or an `id`, names one test of the file.
    /// A test's title that is the first `id` of another test, or a test's first `id` that is
    /// the title of another, is `test-name-ambiguous` on the later of the two, the title or the
    /// `id` name. Two equal titles and two equal ids are the script's (`title-duplicate`,
    /// `id-duplicate`); a test whose title is its own `id` names one test.
    fn test_names(&mut self, nodes: &[Node]) {
        let mut titles: HashMap<&str, usize> = HashMap::new();
        let mut ids: HashMap<&str, usize> = HashMap::new();
        let tests = nodes.iter().filter_map(|node| match &node.kind {
            NodeKind::Test(title) => Some((node, title)),
            _ => None,
        });
        for (index, (node, title)) in tests.enumerate() {
            let id = node.children.iter().find_map(|child| match &child.kind {
                NodeKind::Id(name) => Some(name),
                _ => None,
            });
            let repeated = titles.contains_key(title.value.as_str());
            if !repeated && ids.get(title.value.as_str()).is_some_and(|&of| of != index) {
                self.findings
                    .report(0, PlanKind::TestNameAmbiguous, title.range);
            }
            titles.entry(title.value.as_str()).or_insert(index);
            if let Some(id) = id {
                let repeated = ids.contains_key(id.value.as_str());
                if !repeated && titles.get(id.value.as_str()).is_some_and(|&of| of != index) {
                    self.findings
                        .report(0, PlanKind::TestNameAmbiguous, id.range);
                }
                ids.entry(id.value.as_str()).or_insert(index);
            }
        }
    }

    /// The place of the lines of the file `setup` or `teardown`.
    fn file_ctx(&mut self, section: ScopeSeg, check: &[usize]) -> Ctx {
        let counter = self.new_counter();
        Ctx {
            file: 0,
            path: vec![self.file_root, section],
            roles: Roles::File,
            check: check.to_vec(),
            in_step: false,
            watched: false,
            in_slot: false,
            loops: 0,
            calls: Vec::new(),
            floor: 0,
            frame: 0,
            counter,
            at: None,
            duts: None,
        }
    }

    /// Test `k` of the file: its head, and its `setup`, body and `teardown` lines in line
    /// order (section 4.10, item 7). A test with a `duts` line that does not name the run's
    /// profile is skipped `NotApplicable`, one that `needs` a feature the run's profile does not
    /// declare `FeatureMissing`; a skipped test has no nodes and nothing of it is bound to the
    /// run's profile, while its `$dut` values and `call dut.` lines are still checked against
    /// the listed profiles of its `duts` line.
    fn test_line(&mut self, node: &'a Node, title: &Spanned<String>, k: u32) -> Option<PlanTest> {
        let body = vec![ScopeSeg::File, ScopeSeg::Test(k)];
        let (step, source) = self.place(0, node, &body)?;
        let mut id = None;
        let mut tags = Vec::new();
        let mut needs: Vec<&'a Spanned<Name>> = Vec::new();
        let mut on_fail = None;
        for child in &node.children {
            match &child.kind {
                NodeKind::Id(name) if id.is_none() => id = Some(name.value.clone()),
                NodeKind::Tags(names) => tags.extend(names.iter().map(|name| name.value.clone())),
                NodeKind::Needs(names) => needs.extend(names),
                NodeKind::OnFail(choice) if on_fail.is_none() => on_fail = Some(choice.value),
                _ => {}
            }
        }
        let duts = Self::duts_of(node);
        self.duts_profiles(&duts);
        let names: Vec<&Name> = duts.iter().map(|name| &name.value).collect();
        let duts_line = node.children.iter().find_map(|child| match &child.kind {
            NodeKind::Duts(_) => self.units.first().and_then(|unit| unit.number(child.line)),
            _ => None,
        });
        let mut distinct: Vec<&Name> = Vec::new();
        for name in &names {
            if !distinct.contains(name) {
                distinct.push(name);
            }
        }
        let check = self.listed_of(&names);
        self.features(&duts, &needs);
        self.listed_roles(&check, &needs, &node.children);
        let skip = self.dut.and_then(|dut| {
            if !names.is_empty() && !names.contains(&&dut.name) {
                Some(SkipReason::NotApplicable)
            } else if needs
                .iter()
                .any(|feature| !dut.features.contains(&feature.value))
            {
                Some(SkipReason::FeatureMissing)
            } else {
                None
            }
        });
        let counter = self.new_counter();
        let mark = self.names.len();
        let ctx = Ctx {
            file: 0,
            path: body.clone(),
            roles: Roles::File,
            check,
            in_step: false,
            watched: false,
            in_slot: false,
            loops: 0,
            calls: Vec::new(),
            floor: 0,
            frame: mark,
            counter,
            at: None,
            duts: duts_line.map(|line| (distinct.len(), line)),
        };
        let mut watches = Vec::new();
        let mut setup = Vec::new();
        let mut lines = Vec::new();
        let mut teardown = Vec::new();
        // Judgment D-20: a test the run does not apply (skipped by `duts` or `needs`, or left
        // out by the selection) uses its roles in no line of this run, so a role only such
        // tests use is no error.
        let chosen = self.selection.is_none_or(|selection| {
            crate::preflight::chooses(selection, &title.value, id.as_ref(), &tags)
        });
        if skip.is_some() || !chosen {
            let mut used: Vec<&Name> = Vec::new();
            for child in &node.children {
                role_words(child, &mut used);
            }
            for undeclared in &mut self.undeclared {
                if used.contains(&&undeclared.role) {
                    undeclared.skipped = true;
                }
            }
        }
        // A test the selection leaves out is bound as any other for its own findings, and is
        // not shown as skipped (it is not chosen); the roles its lines name are not bound by
        // the run.
        let applied = self.applied;
        self.applied = applied && chosen;
        if skip.is_some() {
            self.skipped(&ctx, node);
        } else {
            // The `watch` lines first: the lines of the test are sampled beside them (3.5).
            for child in &node.children {
                if let NodeKind::Watch { mode, condition } = &child.kind {
                    watches.extend(self.watch(&ctx, child, mode.value, condition));
                }
            }
            self.watch_polls = polled(watches.iter().map(|watch| &watch.observation.source));
            self.line_polls = Vec::new();
            // A watch is armed from after the setup to before the teardown (design 6.6): the
            // body's lines, and the groups they call, run while it is (package FX-ASK1).
            let watched = node
                .children
                .iter()
                .any(|child| matches!(child.kind, NodeKind::Watch { .. }));
            let body_ctx = Ctx {
                watched,
                ..ctx.clone()
            };
            for child in &node.children {
                match &child.kind {
                    NodeKind::Watch { .. } => {}
                    NodeKind::Setup => {
                        let inner = ctx.inside(ScopeSeg::Setup);
                        setup.extend(self.lines(&inner, &child.children));
                    }
                    NodeKind::Teardown => {
                        let inner = ctx.inside(ScopeSeg::Teardown);
                        teardown.extend(self.lines(&inner, &child.children));
                    }
                    NodeKind::About(_)
                    | NodeKind::Id(_)
                    | NodeKind::Tags(_)
                    | NodeKind::Duts(_)
                    | NodeKind::Needs(_)
                    | NodeKind::OnFail(_) => {}
                    _ => {
                        let bound = self.listed_line(&body_ctx, child, &lines);
                        lines.extend(bound);
                    }
                }
            }
            // A `watch` is open beside whichever line runs: its own role's watches and the most
            // that one line of the test holds (3.5).
            for watch in &mut watches {
                if let ObservedSource::Reading(reading) = &mut watch.observation.source
                    && let Some(poll) = reading.poll_period
                {
                    let beside = self
                        .line_polls
                        .iter()
                        .find(|(name, _)| *name == reading.role)
                        .map_or(0, |(_, count)| *count);
                    let count = self.watch_count(&reading.role).saturating_add(beside);
                    reading.effective_period = Some(Nanos(poll.0.saturating_mul(count)));
                }
            }
            self.watch_polls = Vec::new();
            self.line_polls = Vec::new();
        }
        self.applied = applied;
        self.names.truncate(mark);
        Some(PlanTest {
            step,
            source,
            title: title.value.clone(),
            id,
            tags,
            duts: names.into_iter().cloned().collect(),
            needs: needs.iter().map(|feature| feature.value.clone()).collect(),
            on_fail: on_fail.unwrap_or(OnFail::Stop),
            watches,
            skip,
            setup,
            body: lines,
            teardown,
        })
    }

    /// The `duts` names the caller gave no profile for (`dut-profile-unknown`: no profile of
    /// that name is there) or could not read (`dut-profile-unreadable`, with the loader's
    /// reason), on the name (plan OD-69 (a)). Judgment D-21: both are warnings that name the
    /// profile and the cause; the test and the file still run on the run's profile. Without a
    /// profile of the run these are not looked at.
    fn duts_profiles(&mut self, duts: &[&Spanned<Name>]) {
        let Some(run) = self.dut else {
            return;
        };
        for name in duts {
            if name.value == run.name {
                continue;
            }
            let found = self
                .listed
                .iter()
                .find(|listed| *listed.name() == name.value);
            let reason = match found {
                Some(Listed::Profile(_)) => continue,
                Some(Listed::NotLoaded { reason, .. }) => {
                    Some((reason.english.as_str(), reason.korean.as_str()))
                }
                None => None,
            };
            match reason {
                Some((english, korean)) => {
                    let profile = name.value.as_str();
                    self.findings.report_message(
                        0,
                        PlanKind::DutProfileUnreadable,
                        name.range,
                        DiagnosticData::None,
                        crate::message::Wording {
                            english: format!(
                                "DUT profile {profile}: could not read it: {english}. The test runs on the other profiles of this line."
                            ),
                            korean: format!(
                                "DUT 프로필 `{profile}` 파일을 읽지 못했다: {korean}. 이 테스트는 이 줄의 다른 프로필로 돈다."
                            ),
                        },
                    );
                }
                None => {
                    let profile = name.value.as_str();
                    self.findings.report_message(
                        0,
                        PlanKind::DutProfileUnknown,
                        name.range,
                        DiagnosticData::None,
                        crate::message::Wording {
                            english: format!(
                                "DUT profile {profile}: missing (there is no profile of this name). The test runs on the other profiles of this line."
                            ),
                            korean: format!(
                                "DUT 프로필 없음: `{profile}`(이 이름의 프로필이 없다). 이 테스트는 이 줄의 다른 프로필로 돈다."
                            ),
                        },
                    );
                }
            }
        }
    }

    /// `feature-missing` on each feature of a test's `needs` that no profile of its `duts` line
    /// declares (plan OD-29 (b)). Only a test with a `duts` line whose every profile was given
    /// is looked at: a profile not known is not one without the feature.
    fn features(&mut self, duts: &[&Spanned<Name>], needs: &[&Spanned<Name>]) {
        let Some(run) = self.dut else {
            return;
        };
        if duts.is_empty() {
            return;
        }
        let mut profiles = Vec::new();
        for name in duts {
            if name.value == run.name {
                profiles.push(run);
                continue;
            }
            let given = self.listed.iter().find_map(|listed| match listed {
                Listed::Profile(input) if input.profile.name == name.value => Some(input.profile),
                _ => None,
            });
            match given {
                Some(profile) => profiles.push(profile),
                None => return,
            }
        }
        for feature in needs {
            let declared = profiles
                .iter()
                .any(|profile| profile.features.contains(&feature.value));
            if !declared {
                self.findings
                    .report(0, PlanKind::FeatureMissing, feature.range);
            }
        }
    }

    /// The checks a skipped test still has: its `$dut` values, those of its `watch` lines and of
    /// the groups it calls (FR-FNA-19), and its `call dut.` lines against the listed profiles
    /// of its `duts` line (section 4.10, item 14).
    fn skipped(&mut self, ctx: &Ctx, test: &'a Node) {
        let mut values = Vec::new();
        let mut calls = Vec::new();
        for child in &test.children {
            dut_values(child, &mut values);
            procedure_calls(child, &mut calls);
        }
        for (path, range) in values {
            let segments: Vec<&str> = path.iter().map(Name::as_str).collect();
            self.dut_missing(ctx, &segments, range, None);
        }
        let mut seen = Vec::new();
        self.skipped_groups(ctx, &test.children, 0, &mut seen);
        for (name, range) in calls {
            self.procedure_in_listed(ctx, &name, range);
        }
    }
    /// The groups the lines `nodes` of file `ctx.file` call (by a name of the file's name
    /// space or a pack group), and the groups those call, to `MAX_CALL_DEPTH`, each once:
    /// their `$dut` values against the listed profiles of the check, in the group's file
    /// (FR-FNA-19). A `call` line of the test file whose group has such a finding gets
    /// `call-has-errors`, as a call does when it is expanded (section 4.10, item 2).
    fn skipped_groups(
        &mut self,
        ctx: &Ctx,
        nodes: &'a [Node],
        depth: usize,
        seen: &mut Vec<(usize, hbs_text::LineId)>,
    ) {
        if depth >= hbs_catalog::MAX_CALL_DEPTH {
            return;
        }
        let mut calls: Vec<(&'a Node, &'a hbs_script::Call)> = Vec::new();
        for node in nodes {
            group_calls(node, &mut calls);
        }
        for (line, call) in calls {
            let Some(group) = self.named_group(ctx.file, call) else {
                continue;
            };
            if seen.contains(&(group.file, group.node.line)) {
                continue;
            }
            seen.push((group.file, group.node.line));
            let mark = self.findings.mark();
            let inner = Ctx {
                file: group.file,
                at: None,
                ..ctx.clone()
            };
            let mut values = Vec::new();
            for child in &group.node.children {
                dut_values(child, &mut values);
            }
            for (path, range) in values {
                let segments: Vec<&str> = path.iter().map(Name::as_str).collect();
                self.dut_missing(&inner, &segments, range, None);
            }
            self.skipped_groups(&inner, &group.node.children, depth + 1, seen);
            if depth == 0 && self.findings.refusing_since(mark) {
                self.report(ctx, PlanKind::CallHasErrors, line.range);
            }
        }
    }
}
