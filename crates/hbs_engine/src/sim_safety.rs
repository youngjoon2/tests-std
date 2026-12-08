//! Dynamic releases and sessions use the same stored-plan boundary in a simulator session.

use crate::guard::Cleared;
use crate::run::{CallLine, Context, Pending, Run, unexpected};
use crate::{Effect, EngineError, JournalChange, JournalSettlement};
use hbs_record::{
    EndState, EndStateEvent, EventBody, LineOutcome, RevocationReason, SafePlanLine,
};
use hbs_schema::{Detail, Name};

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
        let releases = cx
            .kind(role)?
            .verbs
            .iter()
            .any(|verb| verb.released_by.is_some());
        if !releases && !self.has_sessions(role) {
            return Ok(false);
        }
        let entries = self.plan_entries(cx, role)?;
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

    /// The call that waited for its plan to be stored is not sent.
    pub(crate) fn deferred_lost(&mut self, cx: &Context, why: Detail, out: &mut Vec<Effect>) {
        let Some(deferred) = self.sim_deferred.take() else {
            return;
        };
        if let Some((serial, _)) = deferred.line.session() {
            self.session_not_started(serial);
        }
        out.push(Effect::Record(deferred.line.lost(
            self.now,
            None,
            cx.clock(),
            LineOutcome::NotSent,
            why,
        )));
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
