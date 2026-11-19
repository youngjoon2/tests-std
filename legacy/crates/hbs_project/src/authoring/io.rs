use super::*;
use crate::{DiskState, EntryKind, FileErrorKind};

pub(super) fn file_error(path: &Path, operation: &'static str, kind: FileErrorKind) -> FileError {
    FileError {
        path: path.to_path_buf(),
        operation,
        kind,
    }
}

pub(super) fn bytes(disk: &DiskSnapshot) -> Result<Arc<[u8]>, FileError> {
    match disk.state() {
        DiskState::File {
            kind: EntryKind::File,
            contents,
        } => Ok(contents.bytes.clone()),
        DiskState::Missing => Err(file_error(
            disk.path(),
            "read authoring input",
            FileErrorKind::Missing,
        )),
        DiskState::Other { kind, .. } | DiskState::File { kind, .. } => Err(file_error(
            disk.path(),
            "read authoring input",
            FileErrorKind::NotFile(*kind),
        )),
    }
}

pub(super) fn observe(
    source: &DiskSnapshot,
    saved_plan: &PlanState,
    csv_path: &Path,
) -> ArtifactObservation {
    observe_expected(
        source,
        saved_plan
            .as_ref()
            .map(|plan| plan.csv.bytes.as_slice())
            .map_err(Arc::clone),
        csv_path,
    )
}

pub(super) fn observe_expected(
    source: &DiskSnapshot,
    expected: Result<&[u8], Arc<PlanError>>,
    csv_path: &Path,
) -> ArtifactObservation {
    let detection = crate::detect_change(source);
    let disk = crate::observe_file(csv_path).map(Arc::new);
    let state = if !matches!(detection, Detection::Unchanged(_)) {
        ArtifactState::Unavailable(ArtifactUnavailable::Source(detection.clone()))
    } else {
        match expected {
            Err(error) => ArtifactState::Unavailable(ArtifactUnavailable::Baseline(error)),
            Ok(expected) => match &disk {
                Err(error) => ArtifactState::Unavailable(ArtifactUnavailable::Csv(error.clone())),
                Ok(disk) if matches!(disk.state(), DiskState::Missing) => ArtifactState::Missing,
                Ok(disk) => match bytes(disk) {
                    Err(error) => ArtifactState::Unavailable(ArtifactUnavailable::Csv(error)),
                    Ok(bytes) if bytes.as_ref() == expected => ArtifactState::Matches,
                    Ok(bytes) => ArtifactState::Differs(Arc::new(ByteDiff::new(
                        Some(bytes),
                        expected.into(),
                    ))),
                },
            },
        }
    };
    ArtifactObservation {
        path: csv_path.to_path_buf(),
        source: detection,
        disk,
        state,
    }
}

pub(super) fn save_source(snapshot: &AuthoringSnapshot) -> SourceSaveResult {
    // Source preflight precedes artifact observation and both writes. save_bytes rechecks it.
    let source_check = crate::check_disk(&snapshot.disk);
    let before = observe(
        &snapshot.disk,
        &snapshot.saved_plan,
        &snapshot.artifact.path,
    );
    let source =
        source_check.and_then(|_| crate::save_bytes(&snapshot.disk, snapshot.source.as_bytes()));
    let csv = if source.is_err() {
        CsvSave::Skipped(CsvSkip::SourceSaveFailed)
    } else {
        match &snapshot.plan {
            Err(error) => CsvSave::Skipped(CsvSkip::Plan(error.clone())),
            Ok(plan) if matches!(before.state, ArtifactState::Matches) => match &before.disk {
                Ok(disk) => CsvSave::Written(crate::save_bytes(disk, &plan.csv.bytes)),
                Err(error) => CsvSave::Written(Err(crate::save_failure(error.clone()))),
            },
            Ok(_) => CsvSave::Skipped(CsvSkip::Artifact(before.state)),
        }
    };
    let (baseline_disk, baseline_plan) = match &source {
        Ok(saved) => (&saved.disk, &snapshot.plan),
        Err(_) => (snapshot.disk.as_ref(), &snapshot.saved_plan),
    };
    let artifact = Arc::new(observe(
        baseline_disk,
        baseline_plan,
        &snapshot.artifact.path,
    ));
    SourceSaveResult {
        source,
        csv,
        artifact,
    }
}

pub(super) fn preview(
    snapshot: &AuthoringSnapshot,
) -> Result<Arc<GenerationPreview>, AuthoringError> {
    let plan = snapshot
        .plan
        .as_ref()
        .map_err(|e| AuthoringError::Plan(e.clone()))?;
    let disk =
        Arc::new(crate::observe_file(&snapshot.artifact.path).map_err(AuthoringError::File)?);
    let before = if matches!(disk.state(), DiskState::Missing) {
        None
    } else {
        Some(bytes(&disk).map_err(AuthoringError::File)?)
    };
    Ok(Arc::new(GenerationPreview {
        stamp: snapshot.stamp.clone(),
        disk,
        diff: ByteDiff::new(before, plan.csv.bytes.clone().into()),
    }))
}

pub(super) fn write_observed(disk: &DiskSnapshot, bytes: &[u8]) -> Result<Saved, SaveError> {
    crate::check_disk(disk)?;
    if !matches!(disk.state(), DiskState::Missing) {
        return crate::save_bytes(disk, bytes);
    }
    let result = crate::create_file(disk.path(), bytes);
    // An entry appearing between preflight and CREATE_NEW is a conflict, never replacement.
    if matches!(&result, Err(SaveError::Failed { cause, .. }) if cause.kind == FileErrorKind::NameOccupied)
    {
        return match crate::observe_file(disk.path()) {
            Ok(observed) => Err(SaveError::Conflict {
                observed: Box::new(observed),
                cleanup_errors: Vec::new(),
            }),
            Err(cause) => Err(crate::save_failure(cause)),
        };
    }
    result
}
