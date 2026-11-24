//! Compare the resources still held at the end of one HBT test / CSV test case.
use std::collections::BTreeMap;

use hbs_catalog::{CsvCommand, Registry, SafeDecl};
use hbs_schema::{Name, language::Language};

use super::{Problem, Reason, Refusal};

#[derive(Default)]
pub(super) struct Holdings {
    // A release on a different role never clears these source lines.
    by_release: BTreeMap<(Name, Name), Vec<Refusal>>,
}

impl Holdings {
    pub(super) fn action(
        &mut self,
        registry: &Registry,
        map: &CsvCommand,
        role: &Name,
        line: usize,
        original: &str,
    ) -> Result<(), Problem> {
        let device = map
            .device
            .as_ref()
            .and_then(|id| registry.type_by_id(id))
            .ok_or_else(|| (Reason::Unresolved, map.member.as_str().into()))?;
        let verb = device
            .verb(&map.member)
            .ok_or_else(|| (Reason::Unresolved, map.member.as_str().into()))?;
        self.by_release.remove(&(role.clone(), verb.name.clone()));
        let release = if let Some(verb) = &verb.released_by {
            verb
        } else if verb.pair.is_some() {
            match &device.safe {
                SafeDecl::Fixed(state) if state.verb != verb.name => &state.verb,
                SafeDecl::ByRole { .. } => {
                    return Err((
                        Reason::Unresolved,
                        format!("{}.{}", role.as_str(), verb.name.as_str()).into(),
                    ));
                }
                _ => return Ok(()),
            }
        } else {
            return Ok(());
        };
        let command = format!("{}.{}", role.as_str(), release.as_str());
        let mut refusal = Refusal::new(
            line,
            original,
            Reason::Structure,
            format!("scope ends before {command}"),
        );
        refusal.translated = Some((Language::Korean, format!("{command} 전에 범위가 끝남")));
        self.by_release
            .entry((role.clone(), release.clone()))
            .or_default()
            .push(refusal);
        Ok(())
    }
    pub(super) fn finish_test(&mut self, errors: &mut Vec<Refusal>) {
        errors.extend(std::mem::take(&mut self.by_release).into_values().flatten());
    }
}
