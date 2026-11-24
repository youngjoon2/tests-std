//! Saved input and source lines shown before the user's next run (contract 36).
use crate::{RunInputFile, RunRequest};
use std::{num::NonZeroU32, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunImpact {
    Energize,
    IncreasedSetpoint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedLine {
    pub line: NonZeroU32,
    pub text: Arc<str>,
    pub impact: RunImpact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedRunInput {
    pub file: RunInputFile,
    pub lines: Arc<[ReviewedLine]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMatch {
    NotSelected,
    SameBytes,
    Changed,
}

impl ReviewedRunInput {
    /// An approval for one saved revision cannot be spent on later bytes or a
    /// different file. Imported groups and every profile ancestor are inputs.
    pub fn match_request(&self, request: &RunRequest) -> InputMatch {
        let mut result = InputMatch::NotSelected;
        for file in std::iter::once(&request.file)
            .chain(request.inputs.iter())
            .chain(request.profile_chain.iter())
            .filter(|file| file.path == self.file.path)
        {
            if file.digest != self.file.digest {
                return InputMatch::Changed;
            }
            result = InputMatch::SameBytes;
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunReview {
    generation: Arc<()>,
    request: Arc<RunRequest>,
    debug: bool,
    pub entries: Arc<[(ReviewedRunInput, InputMatch)]>,
}
#[derive(Default)]
pub(crate) struct ReviewLedger {
    pending: Vec<ReviewedRunInput>,
    displayed: Option<RunReview>,
    approved: bool,
}
impl ReviewLedger {
    fn note(&mut self, change: ReviewedRunInput) {
        if change.lines.is_empty() || self.pending.contains(&change) {
            return;
        }
        self.pending.push(change);
        self.dismiss();
    }
    fn dismiss(&mut self) {
        self.displayed = None;
        self.approved = false;
    }
    fn prompt(&mut self, request: &RunRequest, debug: bool) -> Option<RunReview> {
        if let Some(review) = &self.displayed
            && review.request.as_ref() == request
            && review.debug == debug
        {
            return (!self.approved).then(|| review.clone());
        }
        self.dismiss();
        let entries: Vec<_> = self
            .pending
            .iter()
            .filter_map(|change| {
                let state = change.match_request(request);
                (state != InputMatch::NotSelected).then(|| (change.clone(), state))
            })
            .collect();
        if entries.is_empty() {
            return None;
        }
        let review = RunReview {
            generation: Arc::new(()),
            request: Arc::new(request.clone()),
            debug,
            entries: entries.into(),
        };
        self.displayed = Some(review.clone());
        Some(review)
    }
    fn confirm(&mut self, shown: &RunReview) -> bool {
        if self.approved
            || !self
                .displayed
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(&current.generation, &shown.generation))
        {
            return false;
        }
        self.approved = true;
        true
    }
    pub(crate) fn dispatched(&mut self, request: &RunRequest, debug: bool) {
        if self.approved
            && self
                .displayed
                .as_ref()
                .is_some_and(|shown| shown.request.as_ref() == request && shown.debug == debug)
        {
            self.pending
                .retain(|item| item.match_request(request) == InputMatch::NotSelected);
        }
        self.dismiss();
    }
}
impl crate::Runs {
    pub fn note_reviewed(&mut self, change: ReviewedRunInput, cx: &mut gpui::Context<Self>) {
        self.reviewed.note(change);
        self.changed(cx);
    }
    pub fn run_review(&mut self, request: &RunRequest, debug: bool) -> Option<RunReview> {
        self.reviewed.prompt(request, debug)
    }
    pub fn confirm_review(&mut self, shown: &RunReview) -> bool {
        self.reviewed.confirm(shown)
    }
    pub fn cancel_review(&mut self) {
        self.reviewed.dismiss();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RunScope, RunTarget};
    use hbs_schema::Digest;
    use std::path::Path;

    fn file(path: &str, digit: char) -> RunInputFile {
        RunInputFile {
            path: Path::new(path).into(),
            digest: Digest::new(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap(),
        }
    }
    fn change(file: RunInputFile) -> ReviewedRunInput {
        ReviewedRunInput {
            file,
            lines: Arc::from([ReviewedLine {
                line: NonZeroU32::new(4).unwrap(),
                text: "    supply.enable".into(),
                impact: RunImpact::Energize,
            }]),
        }
    }
    #[test]
    fn a_prompt_cannot_be_replayed_after_cancellation_different_inputs_or_a_different_mode() {
        let script = file("example.hbt", 'a');
        let ancestor = file("parent.dut.toml", 'b');
        let group = file("shared.hbg", 'c');
        let mut ledger = ReviewLedger::default();
        ledger.note(change(ancestor.clone()));
        ledger.note(change(group.clone()));
        let mut request = RunRequest {
            file: script,
            inputs: Arc::from([group.clone()]),
            profile_chain: Arc::from([ancestor.clone()]),
            scope: RunScope::File,
            target: RunTarget::Simulated,
            input_digest: group.digest.clone(),
            out: Path::new("example/records").into(),
        };
        let old = ledger.prompt(&request, false).unwrap();
        assert_eq!(old.entries.len(), 2);
        assert!(old.entries.iter().all(|(_, m)| *m == InputMatch::SameBytes));
        ledger.dismiss();
        assert!(!ledger.confirm(&old));
        let second = ledger.prompt(&request, false).unwrap();
        assert!(!ledger.confirm(&old));
        assert!(ledger.confirm(&second));
        assert!(!ledger.confirm(&second));
        assert!(ledger.prompt(&request, false).is_none());
        let debug = ledger.prompt(&request, true).unwrap();
        assert!(!ledger.confirm(&second));
        request.profile_chain = Arc::from([]);
        request.inputs = Arc::from([file("shared.hbg", 'd')]);
        let changed = ledger.prompt(&request, true).unwrap();
        assert!(!ledger.confirm(&debug));
        assert_eq!(&*changed.entries, &[(change(group), InputMatch::Changed)]);
        assert!(ledger.confirm(&changed));
        ledger.dispatched(&request, true);
        assert!(ledger.prompt(&request, true).is_none());
        assert!(!ledger.confirm(&changed));
        request.profile_chain = Arc::from([ancestor]);
        assert_eq!(ledger.prompt(&request, true).unwrap().entries.len(), 1);
    }
}
