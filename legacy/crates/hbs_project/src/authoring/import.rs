use super::*;
use crate::{DiskState, FileErrorKind};
use std::path::Component;

#[derive(Clone, Debug)]
pub enum ImportError {
    File(FileError),
    Csv(hbs_script::ImportError),
    Generation(Arc<PlanError>),
    TargetExists(Arc<DiskSnapshot>),
    Save(SaveError),
    WrongProject,
}
impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "import: {self:?}")
    }
}
impl std::error::Error for ImportError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportChange {
    BomRemoved,
    LineEndingsToLf(Vec<usize>),
    Quoting(Vec<usize>),
    CommentIndentRemoved(Vec<usize>),
    HeaderMoved { from: usize },
}

/// Unforgeable acceptance input. Changing disk bytes requires a new preview.
#[derive(Clone, Debug)]
pub struct ImportPreview {
    project: Arc<()>,
    original: Arc<DiskSnapshot>,
    target: Result<Arc<DiskSnapshot>, FileError>,
    imported: Arc<hbs_script::ImportedCsv>,
    generated: Arc<GeneratedCsv>,
    diff: ByteDiff,
    changes: Vec<ImportChange>,
}
impl ImportPreview {
    pub fn original(&self) -> &DiskSnapshot {
        &self.original
    }
    pub fn target(&self) -> &Result<Arc<DiskSnapshot>, FileError> {
        &self.target
    }
    pub fn imported(&self) -> &hbs_script::ImportedCsv {
        &self.imported
    }
    pub fn generated(&self) -> &GeneratedCsv {
        &self.generated
    }
    pub fn diff(&self) -> &ByteDiff {
        &self.diff
    }
    pub fn changes(&self) -> &[ImportChange] {
        &self.changes
    }
}

#[derive(Clone, Debug)]
pub struct ImportResult {
    /// A verified new source remains even if replacing the original CSV fails.
    pub source: Saved,
    pub csv: Result<Saved, SaveError>,
    pub artifact: Arc<ArtifactObservation>,
}

pub(crate) fn prepare_import(
    root: &Path,
    relative: &Path,
    project: Arc<()>,
) -> Result<Arc<ImportPreview>, ImportError> {
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|p| !matches!(p, Component::Normal(_)))
        || !relative
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
    {
        return Err(ImportError::File(io::file_error(
            relative,
            "import requires a root-relative CSV path",
            FileErrorKind::InvalidPath,
        )));
    }
    let original = Arc::new(crate::observe_file(&root.join(relative)).map_err(ImportError::File)?);
    let bytes = io::bytes(&original).map_err(ImportError::File)?;
    let imported = Arc::new(hbs_script::import_csv(&bytes).map_err(ImportError::Csv)?);
    let source = hbs_script::Document::from_text(&imported.source);
    let generated = Arc::new(
        source
            .generate()
            .map_err(|e| ImportError::Generation(Arc::new(PlanError::Diagnostics(e))))?,
    );
    let document =
        Document::parse(&bytes).map_err(|e| ImportError::Csv(hbs_script::ImportError::Csv(e)))?;
    let changes = classify(&document, &imported, &source, &generated);
    let diff = ByteDiff::new(Some(bytes), generated.bytes.clone().into());
    let target = crate::observe_file(&original.path().with_extension(hbs_script::SOURCE_EXTENSION))
        .map(Arc::new);
    Ok(Arc::new(ImportPreview {
        project,
        original,
        target,
        imported,
        generated,
        diff,
        changes,
    }))
}

pub(crate) fn apply_import(
    preview: &ImportPreview,
    project: &Arc<()>,
) -> Result<ImportResult, ImportError> {
    if !Arc::ptr_eq(&preview.project, project) {
        return Err(ImportError::WrongProject);
    }
    let target = preview
        .target
        .as_ref()
        .map_err(|e| ImportError::File(e.clone()))?;
    if !matches!(target.state(), DiskState::Missing) {
        return Err(ImportError::TargetExists(target.clone()));
    }
    // Refuse already stale input before creating the source; save_bytes checks again later.
    crate::check_disk(&preview.original).map_err(ImportError::Save)?;
    let source = crate::create_file(target.path(), preview.imported.source.as_bytes())
        .map_err(ImportError::Save)?;
    let csv = crate::save_bytes(&preview.original, &preview.generated.bytes);
    let artifact = Arc::new(io::observe_expected(
        &source.disk,
        Ok(&preview.generated.bytes),
        preview.original.path(),
    ));
    Ok(ImportResult {
        source,
        csv,
        artifact,
    })
}

fn classify(
    original: &Document,
    imported: &hbs_script::ImportedCsv,
    source: &hbs_script::Document,
    generated: &GeneratedCsv,
) -> Vec<ImportChange> {
    let mut changes = Vec::new();
    if original.as_bytes().starts_with(&[0xef, 0xbb, 0xbf]) {
        changes.push(ImportChange::BomRemoved);
    }
    let mut endings = Vec::new();
    let mut quoting = Vec::new();
    let mut comments = Vec::new();
    for (index, line) in original.lines().iter().enumerate() {
        let source_line = imported.csv_to_source[index].map(|number| &source.lines()[number - 1]);
        let kind = source_line.map(|line| &line.kind);
        if matches!(kind, Some(hbs_script::LineKind::Raw { .. })) {
            continue;
        }
        if line.ending != hbs_doc::LineEnding::Lf {
            endings.push(line.number);
        }
        let original_content = &original.as_bytes()[line.content.start..line.content.end];
        if let Some(hbs_script::LineKind::Comment { .. }) = kind
            && original_content.first() != Some(&b'#')
        {
            comments.push(line.number);
        }
        let output_line = match source_line {
            Some(source_line) => generated.map.source_to_csv[source_line.number - 1],
            None => Some(1), // The consumed canonical header is the first generated line.
        };
        if (kind.is_none() || matches!(kind, Some(hbs_script::LineKind::Row { .. })))
            && let Some(number) = output_line
        {
            let range = &generated.map.csv_to_source[number - 1].bytes;
            // Non-raw generation always ends with LF (script interface section 3).
            let content = &generated.bytes[range.start..range.end - 1];
            if content != original_content {
                quoting.push(line.number);
            }
        }
        if kind.is_none() && line.number != 1 {
            changes.push(ImportChange::HeaderMoved { from: line.number });
        }
    }
    if !endings.is_empty() {
        changes.push(ImportChange::LineEndingsToLf(endings));
    }
    if !quoting.is_empty() {
        changes.push(ImportChange::Quoting(quoting));
    }
    if !comments.is_empty() {
        changes.push(ImportChange::CommentIndentRemoved(comments));
    }
    changes
}
