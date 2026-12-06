//! The rows of the project section (package FX-PRJ): the notes of what was not checked, then
//! each test file of the report with its three layer summaries, each with its own findings under
//! it in source order (package UXR-FLOW: the open documents' grammar). Made on the background
//! executor from an immutable report; the tree asks for the rows it paints.

use crate::project_labels::{
    checked_text_in, not_read_text_in, over_limit_text_in, truncated_scan_text_in,
};
use crate::rows::{
    FINDING_STYLE, FindingRow, layer_icon, layer_records, layer_row_text, place, severity_index,
};
use crate::{
    LAYERS, LayerRecord, ProblemFilter, ProblemsError, ProjectFileRecord, ProjectProblemRecord,
};
use gpui::SharedString;
use hbs_text::TextDocument;
use hbs_ui::{
    icons::Icon,
    tree::{TreeRow, TreeSource},
};
use hbs_workspace::{FileCheck, Freshness, ProjectCheckReport, ProjectCheckSnapshot, ScanState};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

/// A note above the files: its id and its text.
#[derive(Clone)]
struct Note {
    id: SharedString,
    label: String,
}

/// What a row of the project section is (package UXR-FLOW, review L8 and P12): the grammar of
/// the open documents' rows. A note; a file's header; one of its three layer summaries under it;
/// or a finding under the summary of its own layer, in source order. A layer with no finding, or
/// `쓸 수 없음(이유)`, keeps its summary row. A file that was not read is its header alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Note(usize),
    Header {
        file: usize,
    },
    Layer {
        file: usize,
        layer: usize,
        header: usize,
    },
    Finding {
        file: usize,
        row: usize,
        layer: usize,
    },
}

#[derive(Clone, Default)]
pub(crate) struct ProjectRows {
    lang: hbs_ui::UiLanguage,
    pub files: Arc<[ProjectFileRecord]>,
    /// The text each file was checked in, by the file's place in `files`; `None` for a file
    /// that was not read.
    texts: Arc<[Option<Arc<TextDocument>>]>,
    notes: Arc<[Note]>,
    collapsed: HashSet<Arc<Path>>,
    kinds: Arc<[Kind]>,
    ids: Arc<[SharedString]>,
    positions: Arc<HashMap<String, usize>>,
    /// How many findings the filter hides, in every file, folded or not.
    pub hidden: usize,
}

impl ProjectRows {
    /// The rows of `snapshot`'s report in `lang`, the files of `collapsed` folded and the
    /// findings `filter` keeps; none without a report.
    pub fn new(
        snapshot: &ProjectCheckSnapshot,
        lang: hbs_ui::UiLanguage,
        collapsed: HashSet<Arc<Path>>,
        filter: &ProblemFilter,
    ) -> Result<Self, ProblemsError> {
        // The service gives a report its freshness, always.
        let (Some(report), Some(freshness)) = (&snapshot.report, snapshot.freshness) else {
            return Ok(Self {
                lang,
                collapsed,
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
        let mut kinds: Vec<Kind> = (0..notes.len()).map(Kind::Note).collect();
        let mut ids: Vec<SharedString> = notes.iter().map(|note| note.id.clone()).collect();
        let mut hidden = 0;
        for (index, file) in files.iter().enumerate() {
            let header = kinds.len();
            kinds.push(Kind::Header { file: index });
            ids.push(format!("project:{index}:file").into());
            hidden += file
                .rows
                .iter()
                .filter(|r| !filter.keeps(severity_index(r.severity), &r.message, &r.kind))
                .count();
            if file.layers.is_none() || collapsed.contains(&file.path) {
                continue;
            }
            for (layer, (check, _, _)) in LAYERS.iter().enumerate() {
                let summary = kinds.len();
                kinds.push(Kind::Layer {
                    file: index,
                    layer,
                    header,
                });
                ids.push(format!("project:{index}:layer:{layer}").into());
                for (row, finding) in file.rows.iter().enumerate() {
                    if finding.layer != *check
                        || !filter.keeps(
                            severity_index(finding.severity),
                            &finding.message,
                            &finding.kind,
                        )
                    {
                        continue;
                    }
                    kinds.push(Kind::Finding {
                        file: index,
                        row,
                        layer: summary,
                    });
                    ids.push(format!("project:{index}:finding:{row}").into());
                }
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
            collapsed,
            kinds: kinds.into(),
            ids: ids.into(),
            positions: Arc::new(positions),
            hidden,
        })
    }

    /// The file and the row of a finding's row id.
    pub fn finding(&self, id: &str) -> Option<(usize, usize)> {
        match self.kinds.get(self.position(id)?)? {
            Kind::Finding { file, row, .. } => Some((*file, *row)),
            _ => None,
        }
    }

    /// Whether the row `id` is a layer summary that is `쓸 수 없음(DUT 프로필을 고르지 않음)`.
    pub fn needs_dut_profile(&self, id: &str) -> bool {
        match self.position(id).and_then(|at| self.kinds.get(at)) {
            Some(Kind::Layer { file, layer, .. }) => self.files[*file]
                .layers
                .as_ref()
                .is_some_and(|layers| crate::rows::needs_dut_profile(&layers[*layer])),
            _ => false,
        }
    }

    /// The path of the file whose header has the row id `id`.
    pub fn file_header(&self, id: &str) -> Option<Arc<Path>> {
        match self.kinds.get(self.position(id)?)? {
            Kind::Header { file } => Some(self.files[*file].path.clone()),
            _ => None,
        }
    }

    /// The text the file at `file` was checked in.
    pub fn text(&self, file: usize) -> Option<Arc<TextDocument>> {
        self.texts.get(file).cloned().flatten()
    }

    fn finding_row(&self, file: usize, row: usize) -> Option<FindingRow<'_>> {
        let file = self.files.get(file)?;
        let r = file.rows.get(row)?;
        Some(FindingRow {
            severity: r.severity,
            layer: r.layer,
            kind: &r.kind,
            line: r.line,
            column: r.column,
            profile: r.profile.as_deref(),
            message: &r.message,
            freshness: file.freshness,
        })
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

impl TreeSource for ProjectRows {
    fn len(&self) -> usize {
        self.kinds.len()
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        let id = self.ids.get(index)?.clone();
        let (label, detail, icon, depth, expanded) = match *self.kinds.get(index)? {
            Kind::Note(note) => {
                let note = self.notes.get(note)?;
                (note.label.clone(), None, Some(Icon::Warning), 0, None)
            }
            Kind::Header { file } => {
                let file = &self.files[file];
                let source = checked_text_in(self.lang, file.source);
                match &file.not_read {
                    Some(error) => (
                        file.path.display().to_string(),
                        Some(SharedString::from(format!(
                            "{source} · {}",
                            not_read_text_in(self.lang, error)
                        ))),
                        Some(Icon::Warning),
                        0,
                        None,
                    ),
                    None => (
                        file.path.display().to_string(),
                        Some(SharedString::from(source)),
                        Some(Icon::File),
                        0,
                        Some(!self.collapsed.contains(&file.path)),
                    ),
                }
            }
            Kind::Layer { file, layer, .. } => {
                let file = &self.files[file];
                let record: &LayerRecord = &file.layers.as_ref()?[layer];
                (
                    // A current layer shows no freshness word, as in the open documents' rows
                    // (`ux.md` 3, judgment J81 1).
                    layer_row_text(self.lang, LAYERS[layer].0, record, file.profile.as_deref()),
                    None,
                    layer_icon(record),
                    1,
                    None,
                )
            }
            Kind::Finding { file, row, .. } => {
                let (label, detail, icon) = self.finding_row(file, row)?.cells(self.lang)?;
                (label, detail, icon, 2, None)
            }
        };
        Some(TreeRow {
            id,
            depth,
            label: label.into(),
            detail,
            icon,
            expanded,
        })
    }

    fn row_icon_color(&self, index: usize) -> Option<hbs_ui::theme::Token> {
        let icon = match *self.kinds.get(index)? {
            Kind::Note(_) | Kind::Header { .. } => None,
            Kind::Layer { file, layer, .. } => {
                layer_icon(&self.files[file].layers.as_ref()?[layer])
            }
            Kind::Finding { file, row, .. } => {
                let severity = self.files[file].rows.get(row)?.severity;
                Some(
                    crate::SEVERITIES
                        .iter()
                        .find(|(known, _, _)| *known == severity)?
                        .2,
                )
            }
        };
        crate::rows::diagnostic_color(icon?)
    }

    fn reserve_icon_space(&self, index: usize) -> bool {
        matches!(
            self.kinds.get(index),
            Some(Kind::Layer { .. } | Kind::Finding { .. })
        )
    }

    fn row_style(&self, index: usize) -> hbs_ui::tree::TreeRowStyle {
        match self.kinds.get(index) {
            Some(Kind::Finding { .. }) => FINDING_STYLE,
            _ => Default::default(),
        }
    }

    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        match *self.kinds.get(index)? {
            Kind::Finding { file, row, .. } => self.finding_row(file, row)?.tooltip(self.lang),
            Kind::Layer { file, layer, .. } => {
                let file = &self.files[file];
                let record = &file.layers.as_ref()?[layer];
                let text =
                    layer_row_text(self.lang, LAYERS[layer].0, record, file.profile.as_deref());
                Some(crate::rows::with_next_step(self.lang, text, record).into())
            }
            _ => None,
        }
    }

    fn parent(&self, index: usize) -> Option<usize> {
        match *self.kinds.get(index)? {
            Kind::Note(_) | Kind::Header { .. } => None,
            Kind::Layer { header, .. } => Some(header),
            Kind::Finding { layer, .. } => Some(layer),
        }
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
}
