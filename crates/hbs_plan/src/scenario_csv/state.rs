//! Compare the resources still held at the end of one HBT test / CSV test case.
use std::collections::BTreeMap;

use hbs_catalog::{Registry, SafeDecl};
use hbs_schema::{Name, TypeId};

use super::{Problem, Reason, Refusal};

/// What one action does to the holdings of its role: the holding it ends (its own verb as the
/// release of an earlier one), and the holding it takes with the release verb that ends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Effect {
    role: Name,
    verb: Name,
    holds: Option<Name>,
}

impl Effect {
    /// The effect of `role.member` of the type `device`, as the pack declares its state pairs
    /// and release verbs. A pair whose safe position the DUT decides cannot say its release:
    /// that is unresolved.
    pub(super) fn of(
        registry: &Registry,
        device: &TypeId,
        member: &Name,
        role: &Name,
    ) -> Result<Effect, Problem> {
        let device = registry.type_by_id(device).ok_or_else(|| {
            (
                Reason::Unresolved,
                hbs_schema::language::LocalizedText::raw(member.as_str().to_owned()),
            )
        })?;
        let verb = device.verb(member).ok_or_else(|| {
            (
                Reason::Unresolved,
                hbs_schema::language::LocalizedText::raw(member.as_str().to_owned()),
            )
        })?;
        let holds = if let Some(release) = &verb.released_by {
            Some(release.clone())
        } else if verb.pair.is_some() {
            match &device.safe {
                SafeDecl::Fixed(state) if state.verb != verb.name => Some(state.verb.clone()),
                SafeDecl::ByRole { .. } => {
                    return Err((
                        Reason::Unresolved,
                        hbs_schema::human_text!(
                            "{0}.{1}",
                            "{0}.{1}",
                            role.as_str(),
                            verb.name.as_str()
                        ),
                    ));
                }
                _ => None,
            }
        } else {
            None
        };
        Ok(Effect {
            role: role.clone(),
            verb: verb.name.clone(),
            holds,
        })
    }
}

#[derive(Default)]
pub(super) struct Holdings {
    // A release on a different role never clears these source lines.
    by_release: BTreeMap<(Name, Name), Vec<Refusal>>,
}

impl Holdings {
    /// The action of `effect` on the line `line`: it ends the holding its verb releases and
    /// takes the one it holds, which the line `line` (`original`) took.
    pub(super) fn apply(&mut self, effect: Effect, line: usize, original: &str) {
        self.by_release
            .remove(&(effect.role.clone(), effect.verb.clone()));
        let Some(release) = effect.holds else {
            return;
        };
        let command = format!("{}.{}", effect.role.as_str(), release.as_str());
        let refusal = Refusal::new(
            line,
            original,
            Reason::Structure,
            hbs_schema::human_text!("scope ends before {command}", "{command} 전에 범위가 끝남"),
        );
        self.by_release
            .entry((effect.role, release))
            .or_default()
            .push(refusal);
    }

    pub(super) fn finish_test(&mut self, errors: &mut Vec<Refusal>) {
        errors.extend(std::mem::take(&mut self.by_release).into_values().flatten());
    }

    /// The release commands (`role.verb`) the test ends before, each once, in the order of the
    /// first line that took its holding (then by the command): the `hold` lines of a draft
    /// (ADR 0056). The holdings are cleared for the next test.
    pub(super) fn finish_draft(&mut self) -> Vec<String> {
        let mut pending: Vec<(usize, String)> = std::mem::take(&mut self.by_release)
            .into_iter()
            .map(|((role, release), lines)| {
                let first = lines.iter().map(|r| r.line).min().unwrap_or(0);
                (first, format!("{}.{}", role.as_str(), release.as_str()))
            })
            .collect();
        pending.sort();
        pending.into_iter().map(|(_, command)| command).collect()
    }
}
