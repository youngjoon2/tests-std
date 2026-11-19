use super::*;
use crate::authoring::{ArtifactState, AuthoringSnapshot, PlanError};

#[derive(Clone, Debug)]
pub struct RunAuthoringSource {
    pub path: PathBuf,
    pub bytes: Arc<[u8]>,
}

#[derive(Clone, Debug)]
pub enum AuthoringRunError {
    UnsavedSource,
    NoPlan(Arc<PlanError>),
    Artifact(Arc<crate::authoring::ArtifactObservation>),
    SourceChanged(Box<Detection>),
}

impl RunModel {
    /// Includes synchronous disk checks; invoke through the background run service.
    pub fn authoring_start_availability(&self, source: &AuthoringSnapshot) -> Result<(), RunError> {
        let (disk, document) = authoring_inputs(source)?;
        self.start_availability(disk, document)
    }

    /// Captures both files from one snapshot before the first await and persists both in intent.
    pub fn start_authoring<'a>(
        &'a mut self,
        snapshot: &AuthoringSnapshot,
        input: MockRun,
        now: Duration,
    ) -> impl std::future::Future<Output = Result<RunId, RunError>> + use<'a> {
        self.start_authoring_inner(snapshot, input, now, None)
    }

    pub fn start_authoring_debug<'a>(
        &'a mut self,
        snapshot: &AuthoringSnapshot,
        input: MockRun,
        options: DebugStart,
        now: Duration,
    ) -> impl std::future::Future<Output = Result<RunId, RunError>> + use<'a> {
        self.start_authoring_inner(snapshot, input, now, Some(options))
    }
}

/// Shared source/plan/artifact gates; run-only conditions stay in start_availability.
pub(crate) fn authoring_inputs(
    source: &AuthoringSnapshot,
) -> Result<(&DiskSnapshot, &Document), RunError> {
    if source.dirty {
        return Err(RunError::Authoring(Box::new(
            AuthoringRunError::UnsavedSource,
        )));
    }
    let plan = source
        .plan
        .as_ref()
        .map_err(|error| RunError::Authoring(Box::new(AuthoringRunError::NoPlan(error.clone()))))?;
    if !matches!(source.artifact.state, ArtifactState::Matches) {
        return Err(RunError::Authoring(Box::new(AuthoringRunError::Artifact(
            source.artifact.clone(),
        ))));
    }
    match detect_change(&source.disk) {
        Detection::Unchanged(_) => {}
        change => {
            return Err(RunError::Authoring(Box::new(
                AuthoringRunError::SourceChanged(Box::new(change)),
            )));
        }
    }
    let disk = source.artifact.disk.as_ref().map_err(|_| {
        RunError::Authoring(Box::new(AuthoringRunError::Artifact(
            source.artifact.clone(),
        )))
    })?;
    Ok((disk, &plan.document))
}

impl RunModel {
    fn start_authoring_inner<'a>(
        &'a mut self,
        snapshot: &AuthoringSnapshot,
        input: MockRun,
        now: Duration,
        debug: Option<DebugStart>,
    ) -> impl std::future::Future<Output = Result<RunId, RunError>> + use<'a> {
        let snapshot = snapshot.clone();
        async move {
            self.authoring_start_availability(&snapshot)?;
            let plan = snapshot.plan.as_ref().map_err(|error| {
                RunError::Authoring(Box::new(AuthoringRunError::NoPlan(error.clone())))
            })?;
            if input.script != snapshot.artifact.path {
                return Err(RunError::ScriptMismatch);
            }
            let source = RunSource {
                path: snapshot.artifact.path.clone(),
                bytes: Arc::from(plan.csv.bytes.as_slice()),
                revision_label: snapshot.stamp.revision().to_string(),
                revision: None,
                stamp: Some(plan.stamp.clone()),
                authoring: Some(RunAuthoringSource {
                    path: snapshot.disk.path().to_path_buf(),
                    bytes: Arc::from(snapshot.saved_source.as_bytes()),
                }),
            };
            let debug = debug
                .map(|options| self.debug_launch(&source, &plan.document, options))
                .transpose()?;
            self.start_owned(source, input, now, debug).await
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedAuthoringLocation {
    pub executed_line: usize,
    /// Present only when current source bytes exactly equal the recorded source bytes.
    pub current_line: Option<usize>,
}

#[derive(Clone, Debug)]
pub enum RecordedAuthoringState {
    NoAuthoring,
    InvalidSource(hbs_script::ParseError),
    NoPlan(hbs_script::GenerateError),
    CsvMismatch,
    Ready(Box<RecordedAuthoringMap>),
}

#[derive(Clone, Debug)]
pub struct RecordedAuthoringMap {
    /// IDs belong ONLY to this independently parsed historical CSV, never a live editor.
    pub document: Document,
    pub current_source_matches: bool,
    map: hbs_script::SourceMap,
}
impl RecordedAuthoringMap {
    pub fn locate_row(&self, row: hbs_doc::RowId) -> Option<RecordedAuthoringLocation> {
        let row = self.document.row(row)?;
        let executed_line = self.map.csv_to_source.get(row.line - 1)?.source_line?;
        Some(RecordedAuthoringLocation {
            executed_line,
            current_line: self.current_source_matches.then_some(executed_line),
        })
    }
    pub fn lookup(
        &self,
        reference: hbs_doc::ExternalReference<'_>,
    ) -> Result<hbs_doc::RowLookup, hbs_doc::LookupError> {
        self.document.lookup(reference)
    }
    pub fn notice(&self) -> &'static str {
        if self.current_source_matches {
            "실행 당시 형식과 현재 원천 바이트가 같음"
        } else {
            "지금 원천과 다름: 실행 당시 줄만"
        }
    }
}
impl RunSource {
    /// Regenerates and verifies the complete CSV before using any historical correspondence.
    /// This parses whole files and must run on a background executor.
    pub fn authoring_map(&self, current_source: Option<&[u8]>) -> RecordedAuthoringState {
        let Some(source) = &self.authoring else {
            return RecordedAuthoringState::NoAuthoring;
        };
        let document = match hbs_script::Document::parse(&source.bytes) {
            Ok(document) => document,
            Err(error) => return RecordedAuthoringState::InvalidSource(error),
        };
        let csv = match document.generate() {
            Ok(csv) => csv,
            Err(error) => return RecordedAuthoringState::NoPlan(error),
        };
        if csv.bytes.as_slice() != self.bytes.as_ref() {
            return RecordedAuthoringState::CsvMismatch;
        }
        let Ok(document) = Document::parse(&self.bytes) else {
            return RecordedAuthoringState::CsvMismatch;
        };
        RecordedAuthoringState::Ready(Box::new(RecordedAuthoringMap {
            document,
            map: csv.map,
            current_source_matches: current_source == Some(source.bytes.as_ref()),
        }))
    }
}
