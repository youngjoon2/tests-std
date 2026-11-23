//! Saved execution inputs from one published analysis generation (contract 27 part 5).
use crate::{Analysis, AnalysisError, AnalysisInput, AnalysisKey, DocumentId, LayerReason};
use hbs_schema::Digest;
use std::{path::Path, sync::Arc};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInputs {
    pub key: AnalysisKey,
    pub test: AnalysisInput,
    /// Leaf first, followed by each parent of the selected DUT.
    pub profile_chain: Arc<[AnalysisInput]>,
    pub files: Arc<[AnalysisInput]>,
    pub dut: Arc<Path>,
    pub digest: Digest,
    pub out: Arc<Path>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RunInputsReason {
    NotATest,
    Stale,
    Unsaved(Arc<[Arc<Path>]>),
    NoDutProfile,
    Layer(LayerReason),
    NoRunFolder,
    Input(Arc<str>),
    Stage(AnalysisError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunInputsState {
    Ready(Arc<RunInputs>),
    Unavailable(RunInputsReason),
}
impl Analysis {
    pub fn run_inputs(&self, _id: DocumentId) -> RunInputsState {
        RunInputsState::Unavailable(RunInputsReason::Stage(AnalysisError::NotInThisStage))
    }
}

pub fn run_folder(opened_folder: &Path, ready: &crate::RegistryReady) -> Option<Arc<Path>> {
    let project = match ready.project_file() {
        crate::ProjectFileState::Read(found) => Some(found.path.parent()?),
        crate::ProjectFileState::NotFound => None,
        _ => return None,
    };
    Some(Arc::from(hbs_files::run_folder_place(
        opened_folder,
        project,
    )))
}
