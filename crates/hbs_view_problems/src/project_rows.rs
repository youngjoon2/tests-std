//! The rows of the project section (package FX-PRJ): the notes of what was not checked, then
//! each test file of the report with its three layer summaries and its findings in source
//! order. Made on the background executor from an immutable report; the tree asks for the rows
//! it paints.

use crate::project_labels::{
    checked_text_in, not_read_text_in, over_limit_text_in, truncated_scan_text_in,
};
use crate::rows::{FINDING_STYLE, FindingRow, layer_icon, layer_records, layer_row_text, place};
use crate::{LAYERS, LayerRecord, ProblemsError, ProjectFileRecord, ProjectProblemRecord};
use gpui::SharedString;
use hbs_text::TextDocument;
use hbs_ui::{
    icons::Icon,
    tree::{TreeRow, TreeSource},
};
use hbs_workspace::{FileCheck, Freshness, ProjectCheckReport, ProjectCheckSnapshot, ScanState};
use std::collections::HashMap;
use std::sync::Arc;

/// A note above the files: its id and its text.
#[derive(Clone)]
struct Note {
    id: SharedString,
    label: String,
}

#[derive(Clone, Default)]
pub(crate) struct ProjectRows {
    lang: hbs_ui::UiLanguage,
    pub files: Arc<[ProjectFileRecord]>,
    /// The text each file was checked in, by the file's place in `files`; `None` for a file
    /// that was not read.
    texts: Arc<[Option<Arc<TextDocument>>]>,
    notes: Arc<[Note]>,
    /// The row of each file's header.
    starts: Arc<[usize]>,
    len: usize,
    ids: Arc<[SharedString]>,
    positions: Arc<HashMap<String, usize>>,
}

impl ProjectRows {
    /// The rows of `snapshot`'s report in `lang`; none without a report.
    pub fn new(
        snapshot: &ProjectCheckSnapshot,
        lang: hbs_ui::UiLanguage,
    ) -> Result<Self, ProblemsError> {
        // The service gives a report its freshness, always.
        let (Some(report), Some(freshness)) = (&snapshot.report, snapshot.freshness) else {
            return Ok(Self {
                lang,
                ..Self::default()
            });
        };
        let mut notes = Vec::new();
        if report.left > 0 {
            notes.push(Note {
                id: "project:over".into(),
                label: over_limit_text_in(lang, report.limit, report.left),
            });
        }
        if let ScanState::Truncated { limit } = report.scan {
            notes.push(Note {
                id: "project:scan".into(),
                label: truncated_scan_text_in(lang, limit),
            });
        }
        let Records { files, texts } = records(report, freshness, lang)?;
        let mut len = notes.len();
        let starts: Vec<usize> = files
            .iter()
            .map(|file| {
                let at = len;
                len += 1 + file.layers.as_ref().map_or(0, |_| 3) + file.rows.len();
                at
            })
            .collect();
        let mut ids: Vec<SharedString> = notes.iter().map(|note| note.id.clone()).collect();
        for (index, file) in files.iter().enumerate() {
            ids.push(format!("project:{index}:file").into());
            if file.layers.is_some() {
                for layer in 0..3 {
                    ids.push(format!("project:{index}:layer:{layer}").into());
                }
            }
            for row in 0..file.rows.len() {
                ids.push(format!("project:{index}:finding:{row}").into());
            }
        }
        let positions = ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.to_string(), i))
            .collect();
        Ok(Self {
            lang,
            files: files.into(),
            texts: texts.into(),
            notes: notes.into(),
            starts: starts.into(),
            len,
            ids: ids.into(),
            positions: Arc::new(positions),
        })
    }

    /// The file and the row of a finding's row id.
    pub fn finding(&self, id: &str) -> Option<(usize, usize)> {
        let index = self.position(id)?;
        let (file, offset) = self.locate(index)?;
        let before = 1 + self.files[file].layers.as_ref().map_or(0, |_| 3);
        Some((file, offset.checked_sub(before)?))
    }

    /// The text the file at `file` was checked in.
    pub fn text(&self, file: usize) -> Option<Arc<TextDocument>> {
        self.texts.get(file).cloned().flatten()
    }

    /// The file of row `index` and the row's offset in it; `None` for a note.
    fn locate(&self, index: usize) -> Option<(usize, usize)> {
        if index >= self.len || index < self.notes.len() {
            return None;
        }
        let file = self
            .starts
            .partition_point(|s| *s <= index)
            .checked_sub(1)?;
        Some((file, index - self.starts[file]))
    }
}

/// The records of the files of a report and, in the same order, the text each was checked in.
struct Records {
    files: Vec<ProjectFileRecord>,
    texts: Vec<Option<Arc<TextDocument>>>,
}

/// The records of the files of `report` with the texts they were checked in.
fn records(
    report: &ProjectCheckReport,
    freshness: Freshness,
    lang: hbs_ui::UiLanguage,
) -> Result<Records, ProblemsError> {
    let mut files = Vec::with_capacity(report.files.len());
    let mut texts = Vec::with_capacity(report.files.len());
    for file in report.files.iter() {
        match &file.check {
            FileCheck::Checked {
                text,
                findings,
                layers,
                profile,
            } => {
                let mut counts = [[0usize; 4]; 3];
                let mut rows = Vec::with_capacity(findings.len());
                for finding in findings.iter() {
                    let placed = place(text, finding, lang)?;
                    counts[finding.layer.index()][placed.severity] += 1;
                    rows.push(ProjectProblemRecord {
                        severity: finding.diagnostic.severity,
                        layer: finding.layer,
                        kind: Arc::from(finding.diagnostic.kind.0),
                        message: placed.message,
                        line: placed.line,
                        column: placed.column,
                        range: finding.diagnostic.range,
                        profile: placed.profile,
                    });
                }
                rows.sort_by_key(|r| (r.range.start, r.range.end, r.layer.index()));
                files.push(ProjectFileRecord {
                    path: file.path.clone(),
                    source: file.source,
                    layers: Some(layer_records(layers, &counts, [freshness; 3])),
                    not_read: None,
                    rows: rows.into(),
                    profile: profile.clone(),
                    freshness,
                });
                texts.push(Some(Arc::clone(text)));
            }
            FileCheck::NotRead(error) => {
                files.push(ProjectFileRecord {
                    path: file.path.clone(),
                    source: file.source,
                    layers: None,
                    not_read: Some(error.clone()),
                    rows: Arc::from([]),
                    profile: None,
                    freshness,
                });
                texts.push(None);
            }
        }
    }
    Ok(Records { files, texts })
}

impl ProjectFileRecord {
    fn finding(&self, offset: usize) -> Option<FindingRow<'_>> {
        let first = if self.layers.is_some() { 4 } else { 1 };
        let r = self.rows.get(offset.checked_sub(first)?)?;
        Some(FindingRow {
            severity: r.severity,
            layer: r.layer,
            kind: &r.kind,
            line: r.line,
            column: r.column,
            profile: r.profile.as_deref(),
            message: &r.message,
            freshness: self.freshness,
        })
    }
}

impl TreeSource for ProjectRows {
    fn len(&self) -> usize {
        self.len
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        if let Some(note) = self.notes.get(index) {
            return Some(TreeRow {
                id: note.id.clone(),
                depth: 0,
                label: note.label.clone().into(),
                detail: None,
                icon: Some(Icon::Warning),
                expanded: None,
            });
        }
        let (at, offset) = self.locate(index)?;
        let file = &self.files[at];
        let layers = file.layers.as_ref();
        let (label, detail, icon) = match (offset, layers) {
            (0, _) => {
                let source = checked_text_in(self.lang, file.source);
                match &file.not_read {
                    Some(error) => (
                        file.path.display().to_string(),
                        Some(SharedString::from(format!(
                            "{source} · {}",
                            not_read_text_in(self.lang, error)
                        ))),
                        Some(Icon::Warning),
                    ),
                    None => (
                        file.path.display().to_string(),
                        Some(SharedString::from(source)),
                        Some(Icon::File),
                    ),
                }
            }
            (1..=3, Some(layers)) => {
                let record: &LayerRecord = &layers[offset - 1];
                (
                    // A current layer shows no freshness word, as in the open documents' rows
                    // (`ux.md` 3, judgment J81 1).
                    layer_row_text(
                        self.lang,
                        LAYERS[offset - 1].0,
                        record,
                        file.profile.as_deref(),
                    ),
                    None,
                    layer_icon(record),
                )
            }
            _ => file.finding(offset)?.cells(self.lang)?,
        };
        Some(TreeRow {
            id: self.ids.get(index)?.clone(),
            depth: u16::from(offset != 0),
            label: label.into(),
            detail,
            icon,
            expanded: None,
        })
    }

    fn row_icon_color(&self, index: usize) -> Option<hbs_ui::theme::Token> {
        let (at, offset) = self.locate(index)?;
        let file = &self.files[at];
        let icon = if let Some(finding) = file.finding(offset) {
            Some(
                crate::SEVERITIES
                    .iter()
                    .find(|(severity, _, _)| *severity == finding.severity)?
                    .2,
            )
        } else {
            layer_icon(file.layers.as_ref()?.get(offset.checked_sub(1)?)?)
        };
        crate::rows::diagnostic_color(icon?)
    }
    fn reserve_icon_space(&self, index: usize) -> bool {
        self.locate(index).is_some_and(|(_, offset)| offset > 0)
    }

    fn row_style(&self, index: usize) -> hbs_ui::tree::TreeRowStyle {
        self.locate(index)
            .and_then(|(file, offset)| self.files[file].finding(offset))
            .map_or_else(Default::default, |_| FINDING_STYLE)
    }

    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        let (file, offset) = self.locate(index)?;
        self.files[file].finding(offset)?.tooltip(self.lang)
    }

    fn parent(&self, index: usize) -> Option<usize> {
        let (file, offset) = self.locate(index)?;
        (offset != 0).then(|| self.starts[file])
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
}
