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
