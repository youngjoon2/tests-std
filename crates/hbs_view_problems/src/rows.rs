use crate::{
    FileGroupRecord, LAYERS, LayerRecord, ProblemRecord, ProblemsError, SEVERITIES,
    labels::{layer_name, severity_name},
};
use gpui::SharedString;
use hbs_ui::{
    icons::Icon,
    tree::{TreeRow, TreeSource},
};
use hbs_workspace::{
    CheckLayer, DocumentAnalysis, DocumentId, DocumentSnapshot, Freshness, LayerState, Now,
    freshness,
};
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Input {
    pub document: Arc<DocumentSnapshot>,
    pub analysis: Option<Arc<DocumentAnalysis>>,
    pub now: Option<Now>,
    /// The files the analysis read from their saved bytes while they are open with unsaved
    /// edits (`Analysis::unsaved_inputs`, FR-UXA-43).
    pub unsaved: Arc<[Arc<Path>]>,
}
impl Input {
    pub fn group(&self, lang: hbs_ui::UiLanguage) -> Result<FileGroupRecord, ProblemsError> {
        let mut rows = Vec::new();
        let mut layers = [
            LayerRecord::Searching,
            LayerRecord::Searching,
            LayerRecord::Searching,
        ];
        if let Some(analysis) = self
            .analysis
            .as_ref()
            .filter(|a| a.key.revision == self.document.revision)
        {
            let age = self
                .now
                .as_ref()
                .map(|n| freshness(&analysis.key, n))
                .unwrap_or([Freshness::Stale; 3]);
            let mut counts = [[0usize; 4]; 3];
            for f in analysis.findings.iter() {
                let diagnostic = &f.diagnostic;
                let pos = self
                    .document
                    .text
                    .position(diagnostic.range.start)
                    .ok_or_else(|| {
                        ProblemsError::Unavailable(
                            lang.label(
                                "Could not read the finding position",
                                "분석 위치를 읽지 못함",
                            )
                            .into(),
                        )
                    })?;
                let severity = SEVERITIES
                    .iter()
                    .position(|(s, _, _)| *s == diagnostic.severity)
                    .ok_or_else(|| {
                        ProblemsError::Unavailable(
                            hbs_schema::language::StatusWord::ValueUnknownToThisVersion
                                .label_with(lang.labels())
                                .into(),
                        )
                    })?;
                counts[f.layer.index()][severity] += 1;
                rows.push(ProblemRecord {
                    line_id: self.document.text.lines()[pos.line - 1].id,
                    severity: diagnostic.severity,
                    layer: f.layer,
                    kind: Arc::from(diagnostic.kind.0),
                    // Every line of the message, joined: the row's detail is cut at its end
                    // with the whole text in its tooltip (FR-UXA-32).
                    message: Arc::from(
                        diagnostic
                            .message_in(match lang {
                                hbs_ui::UiLanguage::English => {
                                    hbs_schema::language::Language::English
                                }
                                hbs_ui::UiLanguage::Korean => {
                                    hbs_schema::language::Language::Korean
                                }
                            })
                            .lines()
                            .collect::<Vec<_>>()
                            .join(" / "),
                    ),
                    line: u32::try_from(pos.line).map_err(|_| {
                        ProblemsError::Unavailable(
                            lang.label("Line number is too large", "줄 번호가 너무 큼")
                                .into(),
                        )
                    })?,
                    column: u32::try_from(pos.column).map_err(|_| {
                        ProblemsError::Unavailable(
                            lang.label("Column number is too large", "칸 번호가 너무 큼")
                                .into(),
                        )
                    })?,
                    range: diagnostic.range,
                    revision: analysis.key.revision,
                    freshness: age[f.layer.index()],
                    profile: match &diagnostic.data {
                        hbs_schema::DiagnosticData::Profile { profile, .. } => {
                            Some(Arc::from(profile.as_str()))
                        }
                        _ => None,
                    },
                });
            }
            rows.sort_by_key(|r| (r.range.start, r.range.end, r.layer.index()));
            for (layer, _, _) in LAYERS {
                let i = layer.index();
                layers[i] = match &analysis.layers[i] {
                    LayerState::Done => LayerRecord::Counts {
                        by_severity: SEVERITIES
                            .iter()
                            .enumerate()
                            .map(|(s, (severity, _, _))| (*severity, counts[i][s]))
                            .collect(),
                        freshness: age[i],
                    },
                    LayerState::Unavailable(reason) => LayerRecord::Unavailable {
                        reason: reason.clone(),
                        freshness: age[i],
                    },
                };
            }
        }
        Ok(FileGroupRecord {
            document: self.document.id,
            path: self.document.path.clone(),
            layers,
            rows: rows.into(),
            unsaved: self.unsaved.clone(),
            profile: self
                .analysis
                .as_ref()
                .filter(|a| a.key.revision == self.document.revision)
                .and_then(|a| a.profile.clone()),
        })
    }
}

#[derive(Clone, Default)]
pub(crate) struct Rows {
    lang: hbs_ui::UiLanguage,
    pub files: Arc<[FileGroupRecord]>,
    // A file header, three layer summaries, then its findings in source order.
    starts: Arc<[usize]>,
    len: usize,
    ids: Arc<[SharedString]>,
    positions: Arc<std::collections::HashMap<String, usize>>,
}
impl Rows {
    pub fn new(inputs: &[Input], lang: hbs_ui::UiLanguage) -> Result<Self, ProblemsError> {
        let mut files = inputs
            .iter()
            .map(|input| input.group(lang))
            .collect::<Result<Vec<_>, _>>()?;
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let mut len = 0;
        let starts = files
            .iter()
            .map(|file| {
                let index = len;
                len += 4 + file.rows.len();
                index
            })
            .collect();
        let mut ids = Vec::with_capacity(len);
        let mut repeated = std::collections::HashMap::<String, usize>::new();
        for file in &files {
            for offset in 0..4 {
                ids.push(SharedString::from(format!(
                    "{:?}:header:{offset}",
                    file.document
                )));
            }
            for row in file.rows.iter() {
                let key = format!(
                    "{:?}:{:?}:{}:{}:{}",
                    file.document,
                    row.line_id,
                    row.layer.index(),
                    row.kind,
                    row.column
                );
                let ordinal = repeated.entry(key.clone()).or_default();
                ids.push(SharedString::from(format!("{key}:{ordinal}")));
                *ordinal += 1;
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
            starts,
            len,
            ids: ids.into(),
            positions: Arc::new(positions),
        })
    }
    fn locate(&self, index: usize) -> Option<(&FileGroupRecord, usize, usize)> {
        if index >= self.len {
            return None;
        }
        let file = self
            .starts
            .partition_point(|s| *s <= index)
            .checked_sub(1)?;
        Some((
            &self.files[file],
            index - self.starts[file],
            self.starts[file],
        ))
    }
    pub fn finding(&self, id: &str) -> Option<(DocumentId, usize)> {
        let (file, offset, _) = self.locate(self.position(id)?)?;
        Some((file.document, offset.checked_sub(4)?))
    }
}
fn layer_text(
    lang: hbs_ui::UiLanguage,
    layer: CheckLayer,
    record: &LayerRecord,
    profile: Option<&Path>,
) -> String {
    // The bench layer names the profile it checked against (GEN-R-7).
    let label = match (layer, profile.and_then(Path::file_name)) {
        (CheckLayer::Bench, Some(name)) => format!(
            "{} · {}",
            layer_name(layer.index(), lang),
            name.to_string_lossy()
        ),
        _ => layer_name(layer.index(), lang).to_owned(),
    };
    match record {
        LayerRecord::Searching => {
            hbs_ui::ui_format!(lang, "{label}: Searching", "{label}: 찾는 중")
        }
        LayerRecord::Unavailable { reason, freshness } => {
            let stale = if *freshness == Freshness::Stale {
                lang.label(" · Stale", " · 낡음")
            } else {
                ""
            };
            hbs_ui::ui_format!(
                lang,
                "{label}: Unavailable ({}){stale}",
                "{label}: 쓸 수 없음({}){stale}",
                // With the cause of a profile that could not be used (FR-UXA-44).
                hbs_workspace::layer_reason_with_cause_in(
                    reason,
                    match lang {
                        hbs_ui::UiLanguage::English => hbs_schema::language::Language::English,
                        hbs_ui::UiLanguage::Korean => hbs_schema::language::Language::Korean,
                    }
                )
            )
        }
        LayerRecord::Counts {
            by_severity,
            freshness,
        } => {
            let counts = by_severity
                .iter()
                .enumerate()
                .map(|(index, (_, n))| format!("{} {n}", severity_name(index, lang)))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{label}: {counts} · {}", age(lang, *freshness))
        }
    }
}
/// `저장된 내용 기준: {이름}, {이름}` for the files read from their saved bytes; `None` when there
/// are none (`ux.md` 3, the message `저장된 내용 기준`).
fn saved_bytes_text(lang: hbs_ui::UiLanguage, paths: &[Arc<Path>]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let names: Vec<String> = paths
        .iter()
        .map(|path| {
            path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            )
        })
        .collect();
    Some(hbs_ui::ui_format!(
        lang,
        "Based on saved content: {}",
        "저장된 내용 기준: {}",
        names.join(", ")
    ))
}

fn age(lang: hbs_ui::UiLanguage, f: Freshness) -> &'static str {
    match f {
        Freshness::Current => hbs_schema::language::StatusWord::Current.label_with(lang.labels()),
        Freshness::Stale => hbs_schema::language::StatusWord::Stale.label_with(lang.labels()),
    }
}
impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.len
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        let (file, offset, _) = self.locate(index)?;
        let (label, detail, icon) = match offset {
            // A file whose findings were made from saved bytes of open files says so, as the
            // source view's strip does (FR-UXA-43).
            0 => (
                file.path.display().to_string(),
                saved_bytes_text(self.lang, &file.unsaved).map(SharedString::from),
                Icon::File,
            ),
            1..=3 => (
                layer_text(
                    self.lang,
                    LAYERS[offset - 1].0,
                    &file.layers[offset - 1],
                    file.profile.as_deref(),
                ),
                None,
                match &file.layers[offset - 1] {
                    LayerRecord::Searching => Icon::Search,
                    LayerRecord::Counts {
                        freshness: Freshness::Stale,
                        ..
                    }
                    | LayerRecord::Unavailable {
                        freshness: Freshness::Stale,
                        ..
                    } => Icon::Refresh,
                    LayerRecord::Unavailable { .. } => Icon::Warning,
                    LayerRecord::Counts { .. } => Icon::Success,
                },
            ),
            _ => {
                let r = &file.rows[offset - 4];
                let index = SEVERITIES.iter().position(|(s, _, _)| *s == r.severity)?;
                let word = severity_name(index, self.lang);
                let icon = SEVERITIES[index].2;
                // The profile the finding's data names, after its place (FX-DOC1 request 6b).
                let profile = r.profile.as_deref().map_or_else(String::new, |profile| {
                    hbs_ui::ui_format!(
                        self.lang,
                        " · DUT profile {profile}",
                        " · DUT 프로필 {profile}"
                    )
                });
                (
                    format!(
                        "{word} · {} · {} · {}:{}{profile}",
                        layer_name(r.layer.index(), self.lang),
                        r.kind,
                        r.line,
                        r.column
                    ),
                    Some(SharedString::from(format!(
                        "{} · {}",
                        r.message,
                        age(self.lang, r.freshness)
                    ))),
                    icon,
                )
            }
        };
        Some(TreeRow {
            id: self.ids.get(index)?.clone(),
            depth: u16::from(offset != 0),
            label: label.into(),
            detail,
            icon: Some(icon),
            expanded: None,
        })
    }
    fn parent(&self, index: usize) -> Option<usize> {
        let (_, offset, first) = self.locate(index)?;
        (offset != 0).then_some(first)
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
}
