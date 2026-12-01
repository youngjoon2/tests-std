//! Binding the test files of a run to the registry and the DUT profile (description document,
//! sections 4 and 4.11): the plan's files, the roles of every test file with the run's role
//! set, the file scopes, and the order of the diagnostics.
//!
//! The binding of one input is in the sibling modules (`bind` and those it names).

use std::collections::HashMap;

use hbs_schema::{Diagnostic, DiagnosticData, Digest, EffectClass, Name};
use hbs_text::ByteRange;

use crate::bind::Binder;
use crate::input::{PlanInput, ProcedureLayers};
use crate::kind::PlanKind;
use crate::plan::{FileScope, Plan, PlanParts, PlanRole, PlanTest};
use crate::preflight::Selection;

/// Builds the plan of one test file and its closure. Never fails: everything that does not
/// bind is a diagnostic of the plan (description document, sections 4 and 4.12).
///
/// The plan is a function of the input alone. Roles are in the order of their `uses` lines,
/// tests in file order, and the diagnostics of each file (the script's and the binding's) in
/// the order of the start of their range: on one start the script's first, then the
/// binding's in the order they were made. It is the plan [`build_run`] gives for this one
/// input.
pub fn build(input: &PlanInput<'_>) -> Plan {
    build_run(std::slice::from_ref(input))
}

/// Builds the run-level plan of several test files, one input per file in argument order
/// (plan OD-66 (a), section 4.11): the files of every input each once, one file scope per
/// test file, the union of the roles, the tests of every file, the profile of the first input.
/// A role two files bind differently (another type or another safe position) is
/// `role-conflict` on the second file's role token, and the first file's binding is the run's.
/// The diagnostics of the first test file are the plan's [`Plan::diagnostics`]; those of every
/// other file, the other test files included, are [`Plan::foreign_diagnostics`].
pub fn build_run(inputs: &[PlanInput<'_>]) -> Plan {
    build_run_with(inputs, &[])
}

/// [`build`] with the procedure files of the farther layers of the input's profiles
/// (judgment D-22, [`ProcedureLayers`]).
pub fn build_with(input: &PlanInput<'_>, layers: ProcedureLayers<'_>) -> Plan {
    build_run_with(std::slice::from_ref(input), std::slice::from_ref(&layers))
}

/// [`build_run`] with the procedure files of the farther layers of each input's profiles, one
/// [`ProcedureLayers`] per input in the same order (judgment D-22). An input without an entry
/// has no farther layer.
pub fn build_run_with(inputs: &[PlanInput<'_>], layers: &[ProcedureLayers<'_>]) -> Plan {
    build_run_selected(inputs, layers, &Selection::default())
}

/// [`build_with`] for a run that selects `selection` (judgment D-20, [`build_run_selected`]).
pub fn build_selected(
    input: &PlanInput<'_>,
    layers: ProcedureLayers<'_>,
    selection: &Selection,
) -> Plan {
    build_run_selected(
        std::slice::from_ref(input),
        std::slice::from_ref(&layers),
        selection,
    )
}

/// [`build_run_with`] for a run that selects `selection` (`--test`, `--tag`; judgment D-20):
/// a test the selection leaves out is not applied, as a test the run skips is not. A role of a
/// `uses` line the run's profile does not declare that only tests the run does not apply use is
/// no error. Every test is still in the plan, in file order, and bound for its own findings;
/// one the selection leaves out is not shown as skipped, since it is not chosen. The rule of
/// what the selection chooses is [`selected_tests`](crate::selected_tests)'s. An empty
/// selection chooses every test: the plan of [`build_run_with`].
pub fn build_run_selected(
    inputs: &[PlanInput<'_>],
    layers: &[ProcedureLayers<'_>],
    selection: &Selection,
) -> Plan {
    let mut files: Vec<Digest> = Vec::new();
    let mut maps: Vec<Vec<u32>> = Vec::new();
    for input in inputs {
        let mut map = Vec::new();
        for file in input.files {
            let index = match files.iter().position(|seen| seen == file.digest) {
                Some(index) => index,
                None => {
                    files.push(file.digest.clone());
                    files.len() - 1
                }
            };
            map.push(u32::try_from(index).unwrap_or(u32::MAX));
        }
        maps.push(map);
    }
    let profile = inputs
        .first()
        .and_then(|input| input.dut)
        .map(|dut| dut.profile.name.clone());
    // The run's roles, each with the digest of the test file that bound it first.
    let mut roles: Vec<(PlanRole, Digest)> = Vec::new();
    let mut scopes = Vec::new();
    let mut tests: Vec<PlanTest> = Vec::new();
    let mut slots = Vec::new();
    // Every diagnostic, by the plan file whose document its range is of.
    let mut found = Found::default();
    for (place, (input, map)) in inputs.iter().zip(&maps).enumerate() {
        let (Some(&test_file), Some(test_source)) = (map.first(), input.files.first()) else {
            continue;
        };
        let test_digest = test_source.digest;
        let slot_base = u32::try_from(slots.len()).unwrap_or(u32::MAX);
        // An input without an entry of `layers` has no farther layer.
        let farther = layers.get(place).copied().unwrap_or_default();
        let mut binder = Binder::with_layers(input, farther, map, slot_base);
        binder.selection = Some(selection);
        let mut bound_roles = Vec::new();
        let mut parts = None;
        let usable = binder.usable(0);
        if usable {
            bound_roles = binder.bind_roles();
            binder.imports();
            parts = Some(binder.bind_file());
            binder.report_undeclared();
            unconverted_lines(&mut binder);
        }
        // The roles: the run's set is the union; a role bound otherwise is a conflict, which
        // names the earlier test file whose binding stands (S2-C decisions 39 item 2).
        let mut conflicts = Vec::new();
        let mut fresh = Vec::new();
        for (role, range) in bound_roles {
            match roles.iter().find(|(seen, _)| seen.role == role.role) {
                Some((seen, _))
                    if seen.type_id == role.type_id && seen.position == role.position => {}
                Some((_, earlier)) => conflicts.push((range, earlier.clone())),
                None => {
                    fresh.push(role.clone());
                    roles.push((role, test_digest.clone()));
                }
            }
        }
        if usable {
            safe_order(&mut binder, input, place == 0, &fresh);
        }
        for (range, earlier) in conflicts {
            binder.findings.report_with(
                0,
                PlanKind::RoleConflict,
                range,
                DiagnosticData::File { input: earlier },
            );
        }
        let first = tests.len();
        if let Some(parts) = parts {
            tests.extend(parts.tests);
            scopes.push(FileScope {
                file: test_file,
                setup: parts.setup,
                teardown: parts.teardown,
                tests: first..tests.len(),
            });
        } else {
            scopes.push(FileScope {
                file: test_file,
                setup: Vec::new(),
                teardown: Vec::new(),
                tests: first..first,
            });
        }
        slots.append(&mut binder.slots);
        // The script's diagnostics of the test file and of every file a group was expanded
        // from, then the binding's.
        let mut made: Vec<(u32, Diagnostic)> = Vec::new();
        for (index, unit) in binder.units.iter().enumerate() {
            let carried = index == 0 || binder.used.get(index).copied().unwrap_or(false);
            if carried {
                made.extend(
                    unit.source
                        .script
                        .diagnostics
                        .iter()
                        .map(|diagnostic| (unit.index, diagnostic.clone())),
                );
            }
        }
        for (file, diagnostic) in binder.findings.into_vec() {
            if let Some(&index) = map.get(file) {
                made.push((index, diagnostic));
            }
        }
        found.add(made);
    }
    let (diagnostics, foreign) = found.sorted();
    Plan::new(PlanParts {
        files,
        profile,
        roles: roles.into_iter().map(|(role, _)| role).collect(),
        scopes,
        tests,
        slots,
        diagnostics,
        foreign,
    })
}

/// The checks of the run profile's `safe_order` (4.13.1), on range `0..0` of the test file:
/// with `names`, each name the order holds that is no role of the profile
/// (`safe-order-unknown`, in the order written: the first input says it for the run); then each
/// role this test file bound first for the run that the order leaves out while a verb it may
/// use (a base verb or one of a group its DUT role needs) energizes it
/// (`safe-order-incomplete`, in the order of the `uses` lines, plan OD-65 (a)). Each carries
/// the profile and the name (S2-C decisions 39 item 2). Without a profile, or a profile
/// without `safe_order`, there is nothing to check.
fn safe_order(binder: &mut Binder<'_>, input: &PlanInput<'_>, names: bool, fresh: &[PlanRole]) {
    let Some(dut) = input.dut.map(|dut| dut.profile) else {
        return;
    };
    let Some(order) = &dut.safe_order else {
        return;
    };
    let start = ByteRange { start: 0, end: 0 };
    let data = |role: &Name| DiagnosticData::SafeOrder {
        profile: dut.name.clone(),
        role: role.clone(),
    };
    if names {
        for name in order {
            if !dut.roles.iter().any(|role| role.name == *name) {
                binder
                    .findings
                    .report_with(0, PlanKind::SafeOrderUnknown, start, data(name));
            }
        }
    }
    for role in fresh {
        if order.contains(&role.role) {
            continue;
        }
        let Some(kind) = input.registry.type_by_id(&role.type_id) else {
            continue;
        };
        let needs: &[Name] = dut
            .roles
            .iter()
            .find(|declared| declared.name == role.role)
            .map_or(&[], |declared| declared.needs.as_slice());
        let energizes = kind.verbs.iter().any(|verb| {
            let usable = verb
                .group
                .as_ref()
                .is_none_or(|group| needs.contains(group));
            usable
                && kind.effect_of(&verb.name, role.position.as_ref()) == Some(EffectClass::Energize)
        });
        if energizes {
            binder
                .findings
                .report_with(0, PlanKind::SafeOrderIncomplete, start, data(&role.role));
        }
    }
}

/// ADR 0056: every `unconverted` line of the test file is `unconverted-line` on its node range,
/// at any depth and in any test, one the run skips or does not select too, so that no plan of
/// a file that holds one runs on any target. The binding gives such a line no node.
fn unconverted_lines(binder: &mut Binder<'_>) {
    let Some(unit) = binder.units.first() else {
        return;
    };
    let mut found = Vec::new();
    let mut stack: Vec<&hbs_script::Node> = unit.source.script.nodes.iter().rev().collect();
    while let Some(node) = stack.pop() {
        if let hbs_script::NodeKind::Unconverted(line) = &node.kind {
            found.push((node.range, line.reason.value));
        }
        stack.extend(node.children.iter().rev());
    }
    for (range, reason) in found {
        binder.findings.report_message(
            0,
            PlanKind::UnconvertedLine,
            range,
            DiagnosticData::None,
            crate::message::unconverted(reason),
        );
    }
}

/// The diagnostics of a run: those of each input, each once even when two inputs share a file.
#[derive(Default)]
struct Found {
    all: Vec<(u32, Diagnostic)>,
}

impl Found {
    /// The diagnostics of one input. One that an earlier input gave already (a command file two
    /// test files import) is not given again: as a multiset, so two equal diagnostics of one
    /// input stay two.
    fn add(&mut self, made: Vec<(u32, Diagnostic)>) {
        type Key = (u32, usize, usize, &'static str);
        let mut counts: HashMap<Key, Vec<(DiagnosticData, usize)>> = HashMap::new();
        for (file, diagnostic) in &self.all {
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
                _ => self.all.push((file, diagnostic)),
            }
        }
    }

    /// The diagnostics of plan file 0 and those of the other files: by file, then by the start
    /// of their range. The sort is stable, so on one start the script's come first in their
    /// order, then the binding's in the order they were made (section 4.9).
    fn sorted(self) -> (Vec<Diagnostic>, Vec<(u32, Diagnostic)>) {
        let mut all = self.all;
        all.sort_by_key(|(file, diagnostic)| (*file, diagnostic.range.start));
        let mut first = Vec::new();
        let mut foreign = Vec::new();
        for (file, diagnostic) in all {
            if file == 0 {
                first.push(diagnostic);
            } else {
                foreign.push((file, diagnostic));
            }
        }
        (first, foreign)
    }
}
