//! The roles of a file: each `uses` line bound to a type of the registry and to a role of the
//! DUT profile, and the type's safe state lowered for the role (description document, section
//! 4.1).

use hbs_catalog::{DeviceType, EffectDecl, SafeDecl, TypeLookup};
use hbs_schema::{Name, TypeName};
use hbs_script::{NodeKind, Operand, Script, Uses};
use hbs_text::ByteRange;

use crate::build::Binder;
use crate::kind::PlanKind;
use crate::observe::Place;
use crate::plan::{PlanRole, PlanSafe, RoleSafe};

/// A role of the file's `uses` lines.
#[derive(Clone, Copy)]
pub(crate) struct RoleSlot<'a> {
    pub(crate) name: &'a Name,
    /// The role's type when its `uses` line bound. A line that names a role whose `uses`
    /// line did not bind gets no node and no finding of its own: the finding of the `uses`
    /// line stands for it.
    pub(crate) bound: Option<&'a DeviceType>,
}

impl<'a> Binder<'a> {
    /// The roles of the `uses` lines, in line order. A second `uses` line of a role is
    /// `role-duplicate` and binds nothing.
    pub(crate) fn bind_roles(&mut self) -> Vec<PlanRole> {
        let script: &'a Script = self.input.script;
        let mut planned = Vec::new();
        for node in &script.nodes {
            let NodeKind::Uses(uses) = &node.kind else {
                continue;
            };
            if self.role(&uses.role.value).is_some() {
                self.findings
                    .report(PlanKind::RoleDuplicate, uses.role.range);
                continue;
            }
            let bound = self.bind_uses(uses);
            self.roles.push(RoleSlot {
                name: &uses.role.value,
                bound: bound.as_ref().map(|(kind, _)| *kind),
            });
            planned.extend(bound.map(|(_, role)| role));
        }
        planned
    }

    /// One `uses` line. Every check that does not depend on another's answer reports: the
    /// role in the DUT profile, the type in the registry, and, once the type is found, the
    /// groups and the safe state. The role binds only when all pass.
    fn bind_uses(&mut self, uses: &'a Uses) -> Option<(&'a DeviceType, PlanRole)> {
        let mut bound = true;
        let declared = self
            .input
            .dut
            .roles
            .iter()
            .find(|role| role.name == uses.role.value);
        match declared {
            None => {
                self.findings
                    .report(PlanKind::RoleUndeclared, uses.role.range);
                bound = false;
            }
            Some(role) if role.type_name.as_str() != uses.type_name.value.as_str() => {
                self.findings
                    .report(PlanKind::RoleTypeMismatch, uses.type_name.range);
                bound = false;
            }
            Some(_) => {}
        }
        let kind = self.find_type(uses)?;
        // Stage-1 types declare no group (description document, section 4.1).
        for group in &uses.needs {
            self.findings.report(PlanKind::GroupMissing, group.range);
            bound = false;
        }
        let safe = self.safe(kind, &uses.role.value, uses.type_name.range);
        match safe {
            Some(safe) if bound => Some((
                kind,
                PlanRole {
                    role: uses.role.value.clone(),
                    type_id: kind.id.clone(),
                    position: None,
                    safe: RoleSafe::Reach(safe),
                },
            )),
            _ => None,
        }
    }

    /// The type of the `uses` line's bare type name: one major of the registry, or
    /// `unresolved` when none has it and `type-ambiguous` when two or more have it.
    fn find_type(&mut self, uses: &Uses) -> Option<&'a DeviceType> {
        let registry = self.input.registry;
        let range = uses.type_name.range;
        // A name is always a type name, so `None` does not occur; no type is found by it.
        let answer =
            TypeName::new(uses.type_name.value.as_str()).map(|name| registry.lookup(&name));
        match answer {
            Some(TypeLookup::Found(kind)) => Some(kind),
            Some(TypeLookup::Ambiguous(_)) => {
                self.findings.report(PlanKind::TypeAmbiguous, range);
                None
            }
            Some(TypeLookup::Missing) | None => {
                self.findings.report(PlanKind::Unresolved, range);
                None
            }
        }
    }

    /// The type's safe state lowered for `role`: the safe verb, its effect class, and the
    /// confirmation condition as an observation of the role, read the way the `.hbt`
    /// conditions are (section 4.4).
    ///
    /// The type file is not this document, so a finding about the safe state of a type is
    /// put on the type token `at` of the `uses` line. A decoded type always has its safe
    /// verb and a bare-name confirmation of a reading it has.
    ///
    /// A safe state the role chooses (`SafeDecl::ByRole`), a type without one
    /// (`SafeDecl::None`) and a safe verb whose effect depends on the role are forms of
    /// contract 24 this binder does not implement yet: `not-supported-yet` at `at` (S2-C plan
    /// W-2; the wave package of this crate binds them with `DeviceType::safe_for`).
    fn safe(&mut self, kind: &'a DeviceType, role: &Name, at: ByteRange) -> Option<PlanSafe> {
        let SafeDecl::Fixed(declared) = &kind.safe else {
            self.findings.report(PlanKind::NotSupportedYet, at);
            return None;
        };
        let Some(verb) = kind.verb(&declared.verb) else {
            self.findings.report(PlanKind::Unresolved, at);
            return None;
        };
        let EffectDecl::Always(effect) = verb.effect else {
            self.findings.report(PlanKind::NotSupportedYet, at);
            return None;
        };
        let confirm = &declared.confirm;
        let reading = match &confirm.left {
            Operand::Bare(reading) => reading,
            Operand::Reading { .. } => {
                self.findings.report(PlanKind::OperandNotAllowed, at);
                return None;
            }
            _ => {
                self.findings.report(PlanKind::NotSupportedYet, at);
                return None;
            }
        };
        let confirm = self.observe(role, kind, reading, None, &confirm.test, Place::All(at))?;
        Some(PlanSafe {
            verb: verb.name.clone(),
            effect,
            confirm,
        })
    }
}
