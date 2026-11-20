//! Binding the test files of a run to the registry and the DUT profile (description document,
//! sections 4 and 4.11): the plan's files, the roles of every test file with the run's role
//! set, the file scopes, and the order of the diagnostics.
//!
//! The binding of one input is in the sibling modules (`bind` and those it names).

use std::collections::HashMap;

use hbs_schema::{Diagnostic, DiagnosticData, Digest};

use crate::bind::Binder;
use crate::input::PlanInput;
use crate::kind::PlanKind;
use crate::plan::{FileScope, Plan, PlanParts, PlanRole, PlanTest};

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
    for (input, map) in inputs.iter().zip(&maps) {
        let (Some(&test_file), Some(test_source)) = (map.first(), input.files.first()) else {
            continue;
        };
        let test_digest = test_source.digest;
        let slot_base = u32::try_from(slots.len()).unwrap_or(u32::MAX);
        let mut binder = Binder::new(input, map, slot_base);
        let mut bound_roles = Vec::new();
        let mut parts = None;
        if binder.usable(0) {
            bound_roles = binder.bind_roles();
            binder.imports();
            parts = Some(binder.bind_file());
        }
        // The roles: the run's set is the union; a role bound otherwise is a conflict, which
        // names the earlier test file whose binding stands (S2-C decisions 39 item 2).
        let mut conflicts = Vec::new();
        for (role, range) in bound_roles {
            match roles.iter().find(|(seen, _)| seen.role == role.role) {
                Some((seen, _))
                    if seen.type_id == role.type_id && seen.position == role.position => {}
                Some((_, earlier)) => conflicts.push((range, earlier.clone())),
                None => roles.push((role, test_digest.clone())),
            }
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
