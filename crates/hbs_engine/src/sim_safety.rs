//! Dynamic releases use the same stored-plan boundary in a simulator session.

use crate::fit::SafeFit;
use crate::guard::Cleared;
use crate::run::{CallLine, Context, Pending, Run, unexpected};
use crate::{Effect, EngineError, JournalChange, JournalSettlement};
use hbs_record::{EndState, EndStateEvent, EventBody, RevocationReason, SafePlanLine};
use hbs_schema::Name;

#[derive(Clone, Debug)]
pub(crate) struct StoredPlan {
    pub(crate) role: Name,
    pub(crate) revision: u64,
    pub(crate) entries: Vec<SafePlanLine>,
    pub(crate) stored: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Deferred {
    pub(crate) cleared: Cleared,
    pub(crate) line: CallLine,
}

impl Run {
    /// Returns true when a changed release plan must be acknowledged first. Existing
    /// stage-two state-pair plans are unchanged; no redundant revision is produced.
    pub(crate) fn refresh_sim_plan(
        &mut self,
        cx: &Context,
        role: &Name,
        out: &mut Vec<Effect>,
    ) -> Result<bool, EngineError> {
        if !cx
            .kind(role)?
            .verbs
            .iter()
            .any(|verb| verb.released_by.is_some())
        {
            return Ok(false);
        }
        let opened = self
            .opened
            .iter()
            .find(|opened| opened.role == *role)
            .ok_or_else(|| unexpected("release plan role is not open"))?;
        let mut targets = Vec::new();
        if let SafeFit::Reach { verb, .. } = &cx.role(role)?.safe {
            targets.push(verb.clone());
        }
        for holding in &self.held {
            if let Some((held_role, release)) = holding.safe_entry()
                && held_role == role
                && !targets.contains(release)
            {
                targets.push(release.clone());
            }
        }
        let entries: Vec<_> = targets
            .into_iter()
            .flat_map(|target| {
                opened.channels.iter().map(move |channel| SafePlanLine {
                    channel: channel.clone(),
                    target: target.clone(),
                    delay_ms: 0,
                    grace_ms: 0,
                })
            })
            .collect();
        let previous = self
            .sim_plans
            .iter_mut()
            .find(|plan| plan.role == *role)
            .ok_or_else(|| unexpected("release plan has no initial revision"))?;
        if previous.entries == entries && previous.stored {
            return Ok(false);
        }
        if !previous.stored {
            self.control
                .end(hbs_record::NotRunReason::SafePlanUnstored, self.now);
            self.emergency = Some(crate::session::reason(
                "safe_plan_unstored",
                "the simulator did not store the release plan",
            ));
            self.emergency_end = Some(hbs_record::NotRunReason::SafePlanUnstored);
            return Ok(true);
        }
        previous.revision = previous
            .revision
            .checked_add(1)
            .ok_or_else(|| unexpected("safe plan revision exhausted"))?;
        previous.entries = entries.clone();
        previous.stored = false;
        out.push(Effect::StoreSafePlan {
            role: role.clone(),
            revision: previous.revision,
            entries: entries.clone(),
        });
        self.pending = Pending::SafePlan {
            role: role.clone(),
            revision: previous.revision,
            entries,
        };
        Ok(true)
    }

    /// A successful declared release with no safe predicate proves only a command. Preserve
    /// that fact until final safety, and discard it if the channel is energized again.
    pub(crate) fn completed_release_ends(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        for role in std::mem::take(&mut self.completed_releases) {
            if self.ended.contains(&role) {
                continue;
            }
            let opened = self
                .opened
                .iter()
                .find(|opened| opened.role == role)
                .ok_or_else(|| unexpected("completed release role disappeared"))?;
            for channel in &opened.channels {
                out.push(Effect::Record(EventBody::EndState(EndStateEvent {
                    role: role.clone(),
                    channel: channel.clone(),
                    state: EndState::Commanded,
                    reason: None,
                })));
            }
            self.ended.push(role.clone());
            if self.session.is_some() {
                self.journal.enqueue(
                    self.session_channel(&role)?,
                    JournalChange::Settle(JournalSettlement::Commanded),
                );
                let now = self.now;
                self.session_mut()?
                    .revoke(cx, now, RevocationReason::SafetyRequested, out);
            }
        }
        Ok(())
    }
}
