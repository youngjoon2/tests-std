use crate::{
    FileGroupRecord, LAYERS, LayerRecord, ProblemRecord, ProblemsError, SEVERITIES,
    layer_reason_text,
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
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Input {
    pub document: Arc<DocumentSnapshot>,
    pub analysis: Option<Arc<DocumentAnalysis>>,
    pub now: Option<Now>,
}
impl Input {
    pub fn group(&self) -> Result<FileGroupRecord, ProblemsError> {
        let mut rows = Vec::new();
        let mut layers = [
            LayerRecord::Searching,
            LayerRecord::Searching,
            LayerRecord::Searching,
        ];
        if let Some(analysis) = &self.analysis {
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
                    .ok_or_else(|| ProblemsError::Unavailable("분석 위치를 읽지 못함".into()))?;
                let severity = SEVERITIES
                    .iter()
                    .position(|(s, _, _)| *s == diagnostic.severity)
                    .ok_or_else(|| ProblemsError::Unavailable("이 버전이 모르는 값".into()))?;
                counts[f.layer.index()][severity] += 1;
                rows.push(ProblemRecord {
                    severity: diagnostic.severity,
                    layer: f.layer,
                    kind: Arc::from(diagnostic.kind.0),
                    message: Arc::from(diagnostic.message.lines().next().unwrap_or("")),
                    line: u32::try_from(pos.line)
                        .map_err(|_| ProblemsError::Unavailable("줄 번호가 너무 큼".into()))?,
                    column: u32::try_from(pos.column)
                        .map_err(|_| ProblemsError::Unavailable("칸 번호가 너무 큼".into()))?,
                    range: diagnostic.range,
                    revision: analysis.key.revision,
                    freshness: age[f.layer.index()],
                });
            }
            rows.sort_by_key(|r| (r.range.start, r.range.end, r.layer.index()));
            for (layer, _) in LAYERS {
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
                    LayerState::Unavailable(reason) => LayerRecord::Unavailable(reason.clone()),
                };
            }
        }
        Ok(FileGroupRecord {
            document: self.document.id,
            path: self.document.path.clone(),
            layers,
            rows: rows.into(),
        })
    }
}

#[derive(Clone, Default)]
pub(crate) struct Rows {
    pub files: Arc<[FileGroupRecord]>,
    // A file header, three layer summaries, then its findings in source order.
    starts: Arc<[usize]>,
    len: usize,
    generation: u64,
}
impl Rows {
    pub fn new(inputs: &[Input], generation: u64) -> Result<Self, ProblemsError> {
        let mut files = inputs
            .iter()
            .map(Input::group)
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
        Ok(Self {
            files: files.into(),
            starts,
            len,
            generation,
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
fn layer_text(layer: CheckLayer, record: &LayerRecord) -> String {
    let label = LAYERS[layer.index()].1;
    match record {
        LayerRecord::Searching => format!("{label}: 찾는 중"),
        LayerRecord::Unavailable(reason) => {
            format!("{label}: 쓸 수 없음({})", layer_reason_text(reason))
        }
        LayerRecord::Counts {
            by_severity,
            freshness,
        } => {
            let counts = by_severity
                .iter()
                .zip(SEVERITIES)
                .map(|((_, n), (_, label, _))| format!("{label} {n}"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{label}: {counts} · {}", age(*freshness))
        }
    }
}
fn age(f: Freshness) -> &'static str {
    match f {
        Freshness::Current => "현재",
        Freshness::Stale => "낡음",
    }
}
impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.len
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        let (file, offset, _) = self.locate(index)?;
        let (label, detail, icon) = match offset {
            0 => (file.path.display().to_string(), None, Icon::File),
            1..=3 => (
                layer_text(LAYERS[offset - 1].0, &file.layers[offset - 1]),
                None,
                Icon::Info,
            ),
            _ => {
                let r = &file.rows[offset - 4];
                let (_, word, icon) = SEVERITIES.iter().find(|(s, _, _)| *s == r.severity)?;
                (
                    format!(
                        "{word} · {} · {} · {}:{}",
                        LAYERS[r.layer.index()].1,
                        r.kind,
                        r.line,
                        r.column
                    ),
                    Some(SharedString::from(format!(
                        "{} · {}",
                        r.message,
                        age(r.freshness)
                    ))),
                    *icon,
                )
            }
        };
        Some(TreeRow {
            id: format!("{}:{index}", self.generation).into(),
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
        let (generation, index) = id.split_once(':')?;
        if generation.parse().ok() != Some(self.generation) {
            return None;
        }
        index.parse::<usize>().ok().filter(|i| *i < self.len)
    }
}
