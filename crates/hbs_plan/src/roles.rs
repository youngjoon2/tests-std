//! The roles of a test file: each `uses` line bound to a type of the registry and to a role of
//! the DUT profile, and the role's safe state (description document, sections 4.1 and 4.10
//! item 8).

use hbs_catalog::{DeviceType, SafeLookup, TypeLookup};
use hbs_schema::{DiagnosticData, Name};
use hbs_script::{NodeKind, Operand, Uses};
use hbs_text::ByteRange;

use crate::bind::{Binder, BoundRole, Ctx, Roles};
use crate::kind::PlanKind;
use crate::message;
use crate::node::Observation;
use crate::plan::{PlanRole, PlanSafe, RoleSafe};

/// A role of the test file's `uses` lines.
#[derive(Clone, Copy)]
pub(crate) struct RoleSlot<'a> {
    pub(crate) name: &'a Name,
    /// The role's type when its `uses` line bound. A line that names a role whose `uses` line
    /// did not bind gets no node and no finding of its own: the finding of the `uses` line
    /// stands for it.
    pub(crate) bound: Option<&'a DeviceType>,
    /// The groups the DUT role needs; `None` without a profile.
    pub(crate) needs: Option<&'a [Name]>,
    /// The safe position the profile's role names.
    pub(crate) position: Option<&'a Name>,
    /// The verb safing sends for the role.
    pub(crate) safe: SafeVerb<'a>,
}

/// The verb safing sends for a role: the verb that ends the holding of its state pair
/// (`left-held`, 4.13.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SafeVerb<'a> {
    /// This verb, with a confirmation.
    Verb(&'a Name),
    /// None: the position sends nothing, or the type has no safe state.
    None,
    /// The profile chooses the position and the plan has no profile (section 4.10 item 18):
    /// which verb of a pair takes and which lets go is not known.
    NotKnown,
}

/// What the safe state of a role is.
enum SafeAnswer {
    Known(Box<RoleSafe>),
    /// Without a profile, a type whose roles choose their position and that has no default:
    /// the position is the profile's, so the plan cannot say.
    NotKnown,
    /// A finding says why not.
    Refused,
}

impl<'a> Binder<'a> {
    /// The roles of the `uses` lines of the test file, in line order, each with the range of
    /// its role token. A second `uses` line of a role is `role-duplicate` and binds nothing.
    ///
    /// Without a profile a role whose safe position only the profile can give binds its lines
    /// to its type, and its `PlanRole` says that its safe state is not known
    /// (`RoleSafe::NotKnown`, description document, section 4.10 items 10 and 18).
    pub(crate) fn bind_roles(&mut self) -> Vec<(PlanRole, ByteRange)> {
        let Some(unit) = self.units.get(self.role_file) else {
            return Vec::new();
        };
        let script = unit.source.script;
        let mut planned = Vec::new();
        for node in &script.nodes {
            let NodeKind::Uses(uses) = &node.kind else {
                continue;
            };
            if self.roles.iter().any(|slot| *slot.name == uses.role.value) {
                self.findings
                    .report(self.role_file, PlanKind::RoleDuplicate, uses.role.range);
                continue;
            }
            let (bound, role) = self.bind_uses(uses);
            let declared = self
                .dut
                .and_then(|dut| dut.roles.iter().find(|role| role.name == uses.role.value));
            let needs = declared.map(|role| role.needs.as_slice());
            let position = declared.and_then(|role| role.safe.as_ref().map(|safe| &safe.value));
            let safe = match bound.map(|kind| kind.safe_for(position)) {
                Some(SafeLookup::Reach(state)) => SafeVerb::Verb(&state.verb),
                Some(SafeLookup::WordMissing) if self.dut.is_none() => SafeVerb::NotKnown,
                _ => SafeVerb::None,
            };
            self.roles.push(RoleSlot {
                name: &uses.role.value,
                bound,
                needs,
                position,
                safe,
            });
            planned.extend(role.map(|role| (role, uses.role.range)));
        }
        planned
    }

    /// One `uses` line. Every check that does not depend on another's answer reports: the role
    /// in the DUT profile, the type in the registry, and, once the type is found, the groups and
    /// the safe state. The role binds only when all pass.
    fn bind_uses(&mut self, uses: &'a Uses) -> (Option<&'a DeviceType>, Option<PlanRole>) {
        let mut bound = true;
        let declared = self
            .dut
            .and_then(|dut| dut.roles.iter().find(|role| role.name == uses.role.value));
        if self.dut.is_some() {
            match declared {
                None => {
                    // Judgment D-20: `role-undeclared` stands only when a line the run binds
                    // names the role ([`Binder::report_undeclared`]); a role only tests that
                    // do not apply to this run use is no error.
                    self.undeclared.push(crate::bind::Undeclared {
                        role: uses.role.value.clone(),
                        range: uses.role.range,
                        bound: std::cell::Cell::new(false),
                        skipped: false,
                    });
                    bound = false;
                }
                Some(role) if role.type_name.as_str() != uses.type_name.value.as_str() => {
                    self.findings.report(
                        self.role_file,
                        PlanKind::RoleTypeMismatch,
                        uses.type_name.range,
                    );
                    bound = false;
                }
                Some(_) => {}
            }
        }
        let Some(kind) = self.find_type(uses) else {
            return (None, None);
        };
        for group in &uses.needs {
            let offered = kind.groups.contains(&group.value)
                && declared.is_none_or(|role| role.needs.contains(&group.value));
            if !offered {
                self.findings
                    .report(self.role_file, PlanKind::GroupMissing, group.range);
                bound = false;
            }
        }
        let word = declared.and_then(|role| role.safe.as_ref().map(|safe| &safe.value));
        let needs = declared.map(|role| role.needs.as_slice());
        // The safe word is the profile role's: it is looked at only for a role the line binds
        // (S2-C3 row h2, 4.13.1).
        let answer = self.safe(kind, &uses.role.value, needs, word, uses, bound);
        let role = |safe| PlanRole {
            role: uses.role.value.clone(),
            type_id: kind.id.clone(),
            position: word.cloned(),
            safe,
        };
        match answer {
            SafeAnswer::Known(safe) if bound => (Some(kind), Some(role(*safe))),
            SafeAnswer::NotKnown if bound => (Some(kind), Some(role(RoleSafe::NotKnown))),
            _ => (None, None),
        }
    }

    /// Judgment D-20: `role-undeclared` on the role token of each `uses` line whose role the
    /// run's profile does not declare, unless only tests the run does not apply use it: tests it
    /// skips (`duts`, `needs`), which show their skip and its reason, and tests its selection
    /// leaves out (`--test`, `--tag`), which are not chosen. Then the role is no error. A role a
    /// line the run binds and applies names (the file `setup` and `teardown`, a test that
    /// applies, the groups they call), and one no test uses at all (design 6.9), keep the
    /// error.
    pub(crate) fn report_undeclared(&mut self) {
        let named: Vec<ByteRange> = self
            .undeclared
            .iter()
            .filter(|undeclared| undeclared.bound.get() || !undeclared.skipped)
            .map(|undeclared| undeclared.range)
            .collect();
        for range in named {
            self.findings
                .report(self.role_file, PlanKind::RoleUndeclared, range);
        }
    }

    /// The type of the `uses` line's type name: one major of the registry (or the pinned one),
    /// `unresolved` when none has it and `type-ambiguous` when two or more have it.
    fn find_type(&mut self, uses: &Uses) -> Option<&'a DeviceType> {
        let registry = self.registry;
        let range = uses.type_name.range;
        match registry.lookup(&uses.type_name.value) {
            TypeLookup::Found(kind) => Some(kind),
            TypeLookup::Ambiguous(_) => {
                self.findings
                    .report(self.role_file, PlanKind::TypeAmbiguous, range);
                None
            }
            TypeLookup::Missing => {
                self.findings.report_message(
                    self.role_file,
                    PlanKind::Unresolved,
                    range,
                    DiagnosticData::None,
                    message::unresolved_type(uses.type_name.value.as_str()),
                );
                None
            }
        }
    }

    /// The safe state of a role whose profile writes the position `word` (`DeviceType::
    /// safe_for`): the verb, its effect on this role (`DeviceType::effect_of`) and the
    /// confirmation as an observation of the role (`Reach`), a position that sends nothing
    /// (`Nothing`), or a type without a safe state (`NoneDeclared`). A word the type does not
    /// have is `safe-word-unknown`, a missing one where the type has no default
    /// `safe-word-missing`, both on the role token, for a role whose profile role and type the
    /// line `bound` already.
    ///
    /// The type file is not this document, so a finding about the type's own safe state is put
    /// on the type token of the `uses` line.
    fn safe(
        &mut self,
        kind: &'a DeviceType,
        role: &'a Name,
        needs: Option<&'a [Name]>,
        word: Option<&'a Name>,
        uses: &Uses,
        bound: bool,
    ) -> SafeAnswer {
        let at = uses.type_name.range;
        match kind.safe_for(word) {
            SafeLookup::Reach(state) => {
                let Some(verb) = kind.verb(&state.verb) else {
                    self.findings
                        .report(self.role_file, PlanKind::Unresolved, at);
                    return SafeAnswer::Refused;
                };
                let Some(effect) = kind.effect_of(&state.verb, word) else {
                    self.findings
                        .report(self.role_file, PlanKind::Unresolved, at);
                    return SafeAnswer::Refused;
                };
                let Operand::Bare(reading) = &state.confirm.left else {
                    self.findings
                        .report(self.role_file, PlanKind::OperandNotAllowed, at);
                    return SafeAnswer::Refused;
                };
                let ctx = Ctx {
                    file: self.role_file,
                    path: Vec::new(),
                    roles: Roles::File,
                    check: Vec::new(),
                    in_step: false,
                    watched: false,
                    in_slot: false,
                    loops: 0,
                    calls: Vec::new(),
                    floor: self.names.len(),
                    frame: self.names.len(),
                    counter: 0,
                    at: Some(at),
                    duts: None,
                };
                let lowered = BoundRole {
                    name: role,
                    kind,
                    needs,
                    position: word,
                    safe: SafeVerb::Verb(&state.verb),
                };
                let Some(source) =
                    self.reading_source(&ctx, lowered, reading, None, Vec::new(), at)
                else {
                    return SafeAnswer::Refused;
                };
                if source.event {
                    self.findings
                        .report(self.role_file, PlanKind::NeedsWindow, at);
                    return SafeAnswer::Refused;
                }
                let Some(test) = self.test(&ctx, &source, &state.confirm.test) else {
                    return SafeAnswer::Refused;
                };
                SafeAnswer::Known(Box::new(RoleSafe::Reach(PlanSafe {
                    verb: verb.name.clone(),
                    effect,
                    confirm: Observation {
                        source: source.source,
                        test,
                    },
                })))
            }
            SafeLookup::Nothing => SafeAnswer::Known(Box::new(RoleSafe::Nothing)),
            SafeLookup::NoneDeclared => SafeAnswer::Known(Box::new(RoleSafe::NoneDeclared)),
            SafeLookup::WordUnknown => {
                if self.dut.is_some() && bound {
                    self.findings.report(
                        self.role_file,
                        PlanKind::SafeWordUnknown,
                        uses.role.range,
                    );
                }
                SafeAnswer::Refused
            }
            SafeLookup::WordMissing => {
                if self.dut.is_some() && bound {
                    self.findings.report(
                        self.role_file,
                        PlanKind::SafeWordMissing,
                        uses.role.range,
                    );
                    SafeAnswer::Refused
                } else {
                    SafeAnswer::NotKnown
                }
            }
        }
    }
}
