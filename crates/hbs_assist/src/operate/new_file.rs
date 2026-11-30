//! The new file an operation proposes in the review (contract 59, 4.4 (b)): `import_test`
//! writes no file; the assembly gives the converted `.hbt` here, the review shows it as a new
//! file against an empty base, the assembly analyses it as it analyses a review, and the person
//! accepts or rejects it. Accepting is the assembly's new write (no overwrite); this model
//! writes nothing.

use super::{CardState, NewFileProposal, OperateError, Operation};
use crate::{Assist, AssistEvent, NewFileRow};
use gpui::Context;

/// Whether `path` is a project path (contract 59, 4.4: no absolute path, drive, `\`, and no
/// empty, `.` or `..` name between the `/`).
fn project_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|name| !name.is_empty() && name != "." && name != "..")
}

impl Assist {
    /// Contract 59 (4.4 (b)): a new file the performing `import_test` card proposes in the
    /// review. The card must perform that operation with that target and source; the target is
    /// a project path of a test file that the review does not propose already (the letter case
    /// aside, as the system takes names). The review then shows it, not yet acceptable, and the
    /// assembly is told to analyse it (`AssistEvent::NewFileProposed`). Nothing is written.
    pub fn propose_new_file(
        &mut self,
        proposal: NewFileProposal,
        cx: &mut Context<Self>,
    ) -> Result<(), OperateError> {
        let card = proposal.card;
        let index = self
            .card_index(card)
            .ok_or(OperateError::UnknownCard(card))?;
        let entry = &self.operating.cards[index];
        let imports = matches!(
            (&entry.state, entry.operation.as_ref()),
            (
                CardState::Performing(_),
                Operation::ImportTest { source, target },
            ) if *source == proposal.source && *target == proposal.target
        );
        if !imports {
            return Err(OperateError::NotAwaiting(card));
        }
        if !project_path(&proposal.target) {
            return Err(OperateError::NotProjectPath(proposal.target));
        }
        if hbs_files::kind_of(std::path::Path::new(&proposal.target)) != hbs_files::FileKind::Test {
            return Err(OperateError::NotATestFile(proposal.target));
        }
        if self
            .operating
            .proposals
            .iter()
            .any(|file| file.target.eq_ignore_ascii_case(&proposal.target))
        {
            return Err(OperateError::AlreadyProposed(proposal.target));
        }
        self.operating.proposals.push(NewFileRow::proposed(
            card,
            self.session.as_ref().map(|session| crate::ReviewOrigin {
                agent_name: session.1,
                turn: entry.turn,
            }),
            proposal.target.into(),
            proposal.source.into(),
            proposal.text,
        ));
        let review = (*self.review).clone();
        self.set_review(review, cx);
        cx.emit(AssistEvent::NewFileProposed { card });
        Ok(())
    }

    /// The assembly's analysis of the new file of card `card` (the review's analysis against an
    /// empty base, `proposal::assess_new_file`): the row becomes acceptable, or needs the
    /// person's own confirmation, or shows why it cannot be accepted, and is current (not
    /// `낡음`). False when the review does not propose it any more.
    pub fn assess_new_file(
        &mut self,
        card: u64,
        assessment: Result<crate::proposal::Assessment, crate::proposal::ReviewRefusal>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(file) = self
            .operating
            .proposals
            .iter_mut()
            .find(|file| file.card == card)
        else {
            return false;
        };
        file.assessed(assessment);
        let review = (*self.review).clone();
        self.set_review(review, cx);
        true
    }

    /// Package AIC-STALE: what the analysis the row of card `card` shows read changed (the
    /// assembly tells, and analyses it again). The row is `낡음`: its notes stay that analysis's,
    /// it cannot be accepted and it is out of "모두 수락" until the next analysis comes
    /// (`assess_new_file`). False when the review does not propose it, it shows no analysis yet
    /// or it is stale already: nothing changes.
    pub fn new_file_stale(&mut self, card: u64, cx: &mut Context<Self>) -> bool {
        let Some(file) = self
            .operating
            .proposals
            .iter_mut()
            .find(|file| file.card == card)
        else {
            return false;
        };
        if !file.went_stale() {
            return false;
        }
        let review = (*self.review).clone();
        self.set_review(review, cx);
        true
    }

    /// The assembly wrote the accepted new file of card `card`: its proposal goes from the
    /// review. False when the review does not propose it.
    pub fn accepted_new_file(&mut self, card: u64, cx: &mut Context<Self>) -> bool {
        let before = self.operating.proposals.len();
        self.operating.proposals.retain(|file| file.card != card);
        if self.operating.proposals.len() == before {
            return false;
        }
        let review = (*self.review).clone();
        self.set_review(review, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    /// The project path rule of contract 59 (4.4). Catches a check that lets an absolute path,
    /// a drive, a backslash or a parent step through, or refuses a plain nested name.
    #[test]
    fn a_project_path_is_slash_separated_names_inside_the_project() {
        for good in ["tests/old.hbt", "old.hbt", "a/b/c.hbt"] {
            assert!(super::project_path(good), "{good}");
        }
        for bad in [
            "",
            "/tests/old.hbt",
            r"C:\EXAMPLE\old.hbt",
            "C:/old.hbt",
            r"tests\old.hbt",
            "../old.hbt",
            "tests/../old.hbt",
            "./old.hbt",
            "tests//old.hbt",
            "tests/",
        ] {
            assert!(!super::project_path(bad), "{bad}");
        }
    }
}
