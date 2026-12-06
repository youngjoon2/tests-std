use crate::{
    FileGroupRecord, LAYERS, LayerRecord, ProblemRecord, ProblemsError, SEVERITIES,
    labels::{layer_name, severity_name},
};
use gpui::SharedString;
use hbs_text::TextDocument;
use hbs_ui::{
    icons::Icon,
    tree::{TreeRow, TreeSource},
};
use hbs_workspace::{
    CheckLayer, DocumentAnalysis, DocumentId, DocumentSnapshot, Finding, Freshness, LayerState,
    Now, freshness,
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
                let placed = place(&self.document.text, f, lang)?;
                counts[f.layer.index()][placed.severity] += 1;
                rows.push(ProblemRecord {
                    line_id: placed.line_id,
                    severity: f.diagnostic.severity,
                    layer: f.layer,
                    kind: Arc::from(f.diagnostic.kind.0),
                    message: with_original(placed.message, analysis, f),
                    line: placed.line,
                    column: placed.column,
                    range: f.diagnostic.range,
                    revision: analysis.key.revision,
                    freshness: age[f.layer.index()],
                    profile: placed.profile,
                });
            }
            rows.sort_by_key(|r| (r.range.start, r.range.end, r.layer.index()));
            layers = layer_records(&analysis.layers, &counts, age);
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

/// One finding placed in the text it was found in: its line's id, its 1-based line and column
/// (Unicode scalars), the place of its severity in [`SEVERITIES`], every line of its message in
/// `lang` joined, and the DUT profile its data names.
pub(crate) struct Placed {
    pub line_id: hbs_text::LineId,
    pub line: u32,
    pub column: u32,
    pub severity: usize,
    pub message: Arc<str>,
    pub profile: Option<Arc<str>>,
}

/// Places `finding` in `text`, the text it was found in. The open documents' rows and the
/// project check's rows (package FX-PRJ) are made with it.
pub(crate) fn place(
    text: &TextDocument,
    finding: &Finding,
    lang: hbs_ui::UiLanguage,
) -> Result<Placed, ProblemsError> {
    let diagnostic = &finding.diagnostic;
    let pos = text.position(diagnostic.range.start).ok_or_else(|| {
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
    let line_id = text
        .lines()
        .get(pos.line.wrapping_sub(1))
        .map(|line| line.id)
        .ok_or_else(|| {
            ProblemsError::Unavailable(
                lang.label(
                    "Could not read the finding position",
                    "분석 위치를 읽지 못함",
                )
                .into(),
            )
        })?;
    Ok(Placed {
        line_id,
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
        severity,
        // Every line of the message, joined: the row's detail is cut at its end with the whole
        // text in its tooltip (FR-UXA-32).
        message: Arc::from(
            diagnostic
                .message_in(model_language(lang))
                .lines()
                .collect::<Vec<_>>()
                .join(" / "),
        ),
        profile: match &diagnostic.data {
            hbs_schema::DiagnosticData::Profile { profile, .. } => {
                Some(Arc::from(profile.as_str()))
            }
            _ => None,
        },
    })
}

/// The message of the `unconverted-line` of a CSV draft's line (ADR 0056, package CSVD-G) with
/// the line's original after it, `<message> · <원문>`: the row says what did not convert, not
/// only why. Any other message as it is.
fn with_original(message: Arc<str>, analysis: &DocumentAnalysis, finding: &Finding) -> Arc<str> {
    let original = analysis
        .unconverted
        .iter()
        .find(|line| line.range == finding.diagnostic.range)
        .filter(|_| finding.diagnostic.kind.0 == UNCONVERTED_LINE);
    match original {
        Some(line) => format!("{message} · {}", line.original).into(),
        None => message,
    }
}

/// The kind of `hbs_plan`'s finding on an `unconverted` line (`hbs_plan.md` 4.12).
const UNCONVERTED_LINE: &str = "unconverted-line";

/// The language of the model's words for the window's language.
pub(crate) fn model_language(lang: hbs_ui::UiLanguage) -> hbs_schema::language::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_schema::language::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_schema::language::Language::Korean,
    }
}

/// The summary of each check layer: its counts by severity when it ran, its reason when it did
/// not, each with the layer's freshness in `age`.
pub(crate) fn layer_records(
    layers: &[LayerState; 3],
    counts: &[[usize; 4]; 3],
    age: [Freshness; 3],
) -> [LayerRecord; 3] {
    let mut records = [
        LayerRecord::Searching,
        LayerRecord::Searching,
        LayerRecord::Searching,
    ];
    for (layer, _, _) in LAYERS {
        let i = layer.index();
        records[i] = match &layers[i] {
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
    records
}

/// The icon of a layer summary row.
pub(crate) fn diagnostic_color(icon: Icon) -> Option<hbs_ui::theme::Token> {
    hbs_ui::icons::DiagnosticKind::ALL
        .into_iter()
        .find(|kind| kind.icon() == icon)
        .map(|kind| kind.color())
}

pub(crate) fn layer_icon(record: &LayerRecord) -> Option<Icon> {
    match record {
        LayerRecord::Searching => Some(Icon::Search),
        LayerRecord::Unavailable {
            freshness: Freshness::Stale,
            ..
        } => Some(Icon::Refresh),
        LayerRecord::Unavailable { .. } => Some(Icon::Warning),
        LayerRecord::Counts {
            by_severity,
            freshness,
        } => [0, 2, 1, 3]
            .into_iter()
            .find(|&i| by_severity[i].1 > 0)
            .map(|i| SEVERITIES[i].2)
            .or_else(|| (*freshness == Freshness::Stale).then_some(Icon::Refresh)),
    }
}

/// The place of `severity` in [`SEVERITIES`]; past the end for one this version does not know,
/// which only a filter that shows every severity keeps.
pub(crate) fn severity_index(severity: hbs_schema::Severity) -> usize {
    SEVERITIES
        .iter()
        .position(|(known, _, _)| *known == severity)
        .unwrap_or(SEVERITIES.len())
}

/// What a finding's row shows.
pub(crate) struct FindingRow<'a> {
    pub severity: hbs_schema::Severity,
    pub layer: CheckLayer,
    pub kind: &'a str,
    pub line: u32,
    pub column: u32,
    pub profile: Option<&'a str>,
    pub message: &'a str,
    pub freshness: Freshness,
}

pub(crate) const FINDING_STYLE: hbs_ui::tree::TreeRowStyle = hbs_ui::tree::TreeRowStyle {
    section: false,
    detail: hbs_ui::tree::TreeDetailStyle::Leading { width_at_14: 52 },
};

impl FindingRow<'_> {
    fn profile_label(&self, lang: hbs_ui::UiLanguage) -> String {
        self.profile.map_or_else(String::new, |profile| {
            hbs_ui::ui_format!(lang, " · DUT profile {profile}", " · DUT 프로필 {profile}")
        })
    }

    pub(crate) fn cells(
        &self,
        lang: hbs_ui::UiLanguage,
    ) -> Option<(String, Option<SharedString>, Option<Icon>)> {
        let icon = SEVERITIES
            .iter()
            .find(|(severity, _, _)| *severity == self.severity)?
            .2;
        let stale = if self.freshness == Freshness::Stale {
            lang.label(" · Stale", " · 낡음")
        } else {
            ""
        };
        Some((
            format!("{}{}{stale}", self.message, self.profile_label(lang)),
            Some(format!("{}:{}", self.line, self.column).into()),
            Some(icon),
        ))
    }

    pub(crate) fn tooltip(&self, lang: hbs_ui::UiLanguage) -> Option<SharedString> {
        let index = SEVERITIES
            .iter()
            .position(|(severity, _, _)| *severity == self.severity)?;
        Some(
            format!(
                "{} · {} · {} · {}:{}{} · {} · {}",
                severity_name(index, lang),
                layer_name(self.layer.index(), lang),
                self.kind,
                self.line,
                self.column,
                self.profile_label(lang),
                self.message,
                age(lang, self.freshness)
            )
            .into(),
        )
    }
}

impl ProblemRecord {
    fn finding(&self) -> FindingRow<'_> {
        FindingRow {
            severity: self.severity,
            layer: self.layer,
            kind: &self.kind,
            line: self.line,
            column: self.column,
            profile: self.profile.as_deref(),
            message: &self.message,
            freshness: self.freshness,
        }
    }
}

/// What a row of the open documents' tree is (package UXR-VIS, review L8): a file's header, one
/// of its three layer summaries under it, or a finding under the summary of its own layer. A
/// layer's findings keep their source order. A layer with no finding, or `쓸 수 없음(이유)`,
/// keeps its summary row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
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
pub(crate) struct Rows {
    lang: hbs_ui::UiLanguage,
    pub files: Arc<[FileGroupRecord]>,
    headers: Arc<[FileHeader]>,
    collapsed: std::collections::HashSet<DocumentId>,
    // A file header; then each layer's summary with that layer's findings under it.
    kinds: Arc<[Kind]>,
    ids: Arc<[SharedString]>,
    positions: Arc<std::collections::HashMap<String, usize>>,
    /// How many findings the filter hides, in every file, folded or not (package UXR-FLOW).
    pub hidden: usize,
}
#[derive(Clone)]
struct FileHeader {
    label: SharedString,
    detail: SharedString,
    tooltip: SharedString,
}

impl FileHeader {
    fn new(file: &FileGroupRecord, lang: hbs_ui::UiLanguage, root: Option<&Path>) -> Self {
        let label = root
            .and_then(|root| file.path.strip_prefix(root).ok())
            .unwrap_or(&file.path)
            .to_string_lossy()
            .replace('\\', "/")
            .into();
        let mut detail = file.rows.len().to_string();
        let mut tooltip = file.path.display().to_string();
        if let Some(reason) = saved_bytes_text(lang, &file.unsaved) {
            for field in [&mut detail, &mut tooltip] {
                field.push_str(" · ");
                field.push_str(&reason);
            }
        }
        Self {
            label,
            detail: detail.into(),
            tooltip: tooltip.into(),
        }
    }
}

impl Rows {
    pub fn new(
        inputs: &[Input],
        lang: hbs_ui::UiLanguage,
        root: Option<Arc<Path>>,
        collapsed: std::collections::HashSet<DocumentId>,
        filter: &crate::ProblemFilter,
    ) -> Result<Self, ProblemsError> {
        let mut files = inputs
            .iter()
            .map(|input| input.group(lang))
            .collect::<Result<Vec<_>, _>>()?;
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let total: usize = files.iter().map(|file| 4 + file.rows.len()).sum();
        let mut kinds = Vec::with_capacity(total);
        let mut ids = Vec::with_capacity(total);
        let mut repeated = std::collections::HashMap::<String, usize>::new();
        let mut hidden = 0;
        for (index, file) in files.iter().enumerate() {
            let header = kinds.len();
            kinds.push(Kind::Header { file: index });
            ids.push(SharedString::from(format!("{:?}:header:0", file.document)));
            hidden += file
                .rows
                .iter()
                .filter(|row| !filter.keeps(severity_index(row.severity), &row.message, &row.kind))
                .count();
            if collapsed.contains(&file.document) {
                continue;
            }
            for (layer, (check, _, _)) in LAYERS.iter().enumerate() {
                let summary = kinds.len();
                kinds.push(Kind::Layer {
                    file: index,
                    layer,
                    header,
                });
                ids.push(SharedString::from(format!(
                    "{:?}:header:{}",
                    file.document,
                    layer + 1
                )));
                for (at, row) in file.rows.iter().enumerate() {
                    if row.layer != *check {
                        continue;
                    }
                    let key = format!(
                        "{:?}:{:?}:{}:{}:{}",
                        file.document,
                        row.line_id,
                        row.layer.index(),
                        row.kind,
                        row.column
                    );
                    let ordinal = repeated.entry(key.clone()).or_default();
                    let id = SharedString::from(format!("{key}:{ordinal}"));
                    *ordinal += 1;
                    if !filter.keeps(severity_index(row.severity), &row.message, &row.kind) {
                        continue;
                    }
                    kinds.push(Kind::Finding {
                        file: index,
                        row: at,
                        layer: summary,
                    });
                    ids.push(id);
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
            headers: files
                .iter()
                .map(|file| FileHeader::new(file, lang, root.as_deref()))
                .collect(),
            files: files.into(),
            collapsed,
            kinds: kinds.into(),
            ids: ids.into(),
            positions: Arc::new(positions),
            hidden,
        })
    }
    pub fn file_header(&self, id: &str) -> Option<DocumentId> {
        match self.kinds.get(self.position(id)?)? {
            Kind::Header { file } => Some(self.files[*file].document),
            _ => None,
        }
    }
    /// Whether the row `id` is a layer summary that is `쓸 수 없음(DUT 프로필을 고르지 않음)`: its
    /// next action is the DUT profile finder (package UXR-FLOW).
    pub fn needs_dut_profile(&self, id: &str) -> bool {
        match self.kinds.get(self.position(id).unwrap_or(usize::MAX)) {
            Some(Kind::Layer { file, layer, .. }) => {
                needs_dut_profile(&self.files[*file].layers[*layer])
            }
            _ => false,
        }
    }
    pub fn finding(&self, id: &str) -> Option<(DocumentId, usize)> {
        match self.kinds.get(self.position(id)?)? {
            Kind::Finding { file, row, .. } => Some((self.files[*file].document, *row)),
            _ => None,
        }
    }
}
/// The whole words of a layer's summary, its freshness word included: the tooltip of a layer's
/// row in the open documents' rows.
pub(crate) fn layer_text(
    lang: hbs_ui::UiLanguage,
    layer: CheckLayer,
    record: &LayerRecord,
    profile: Option<&Path>,
) -> String {
    layer_words(lang, layer, record, profile, true)
}

/// The words a layer's row shows in the project's rows: [`layer_text`] without the freshness word
/// of a current layer, since the panel's current layer shows neither the word `현재` nor its icon
/// (`ux.md` 3, judgment J81 1; the open documents' rows do the same). A stale layer keeps
/// ` · 낡음`.
pub(crate) fn layer_row_text(
    lang: hbs_ui::UiLanguage,
    layer: CheckLayer,
    record: &LayerRecord,
    profile: Option<&Path>,
) -> String {
    layer_words(lang, layer, record, profile, false)
}

fn layer_words(
    lang: hbs_ui::UiLanguage,
    layer: CheckLayer,
    record: &LayerRecord,
    profile: Option<&Path>,
    says_current: bool,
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
                hbs_workspace::layer_reason_with_cause_in(reason, model_language(lang))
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
            if says_current || *freshness == Freshness::Stale {
                format!("{label}: {counts} · {}", age(lang, *freshness))
            } else {
                format!("{label}: {counts}")
            }
        }
    }
}
/// Whether a layer summary says `쓸 수 없음(DUT 프로필을 고르지 않음)` (package UXR-FLOW): Enter on
/// its row asks for the DUT profile finder, where the person picks one.
pub(crate) fn needs_dut_profile(record: &LayerRecord) -> bool {
    matches!(
        record,
        LayerRecord::Unavailable {
            reason: hbs_workspace::LayerReason::NoDutProfile,
            ..
        }
    )
}

/// The tooltip `text` of a layer summary with its next step when it has one (package UXR-FLOW):
/// ` · 다음 할 일: DUT 프로필 고르기(Enter)`.
pub(crate) fn with_next_step(
    lang: hbs_ui::UiLanguage,
    text: String,
    record: &LayerRecord,
) -> String {
    if needs_dut_profile(record) {
        format!("{text}{}", lang.label(DUT_NEXT_STEP.0, DUT_NEXT_STEP.1))
    } else {
        text
    }
}

/// The next step of a layer without a DUT profile, after its words (package UXR-FLOW).
pub const DUT_NEXT_STEP: (&str, &str) = (
    " · Next step: Choose DUT profile (Enter)",
    " · 다음 할 일: DUT 프로필 고르기(Enter)",
);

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

pub(crate) fn age(lang: hbs_ui::UiLanguage, f: Freshness) -> &'static str {
    match f {
        Freshness::Current => hbs_schema::language::StatusWord::Current.label_with(lang.labels()),
        Freshness::Stale => hbs_schema::language::StatusWord::Stale.label_with(lang.labels()),
    }
}
impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.kinds.len()
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        let id = self.ids.get(index)?.clone();
        match *self.kinds.get(index)? {
            Kind::Header { file } => {
                let header = &self.headers[file];
                Some(TreeRow {
                    id,
                    depth: 0,
                    label: header.label.clone(),
                    detail: Some(header.detail.clone()),
                    icon: Some(Icon::File),
                    expanded: Some(!self.collapsed.contains(&self.files[file].document)),
                })
            }
            Kind::Layer { file, layer, .. } => {
                let file = &self.files[file];
                let record = &file.layers[layer];
                let label = match record {
                    LayerRecord::Counts {
                        by_severity,
                        freshness,
                    } => {
                        let name = layer_name(layer, self.lang);
                        let profile = file
                            .profile
                            .as_deref()
                            .filter(|_| layer == 2)
                            .and_then(|p| p.file_name())
                            .map(|n| format!(" · {}", n.to_string_lossy()))
                            .unwrap_or_default();
                        let total: usize = by_severity.iter().map(|(_, n)| n).sum();
                        let stale = if *freshness == Freshness::Stale {
                            self.lang.label(" · Stale", " · 낡음")
                        } else {
                            ""
                        };
                        format!("{name}{profile} · {total}{stale}")
                    }
                    _ => layer_text(self.lang, LAYERS[layer].0, record, file.profile.as_deref()),
                };
                Some(TreeRow {
                    id,
                    depth: 1,
                    label: label.into(),
                    detail: None,
                    icon: layer_icon(record),
                    expanded: None,
                })
            }
            Kind::Finding { file, row, .. } => {
                let (label, detail, icon) =
                    self.files[file].rows[row].finding().cells(self.lang)?;
                Some(TreeRow {
                    id,
                    depth: 2,
                    label: label.into(),
                    detail,
                    icon,
                    expanded: None,
                })
            }
        }
    }
    fn row_icon_color(&self, index: usize) -> Option<hbs_ui::theme::Token> {
        let icon = match *self.kinds.get(index)? {
            Kind::Header { .. } => None,
            Kind::Layer { file, layer, .. } => layer_icon(&self.files[file].layers[layer]),
            Kind::Finding { file, row, .. } => {
                let row = self.files[file].rows.get(row)?;
                Some(
                    SEVERITIES
                        .iter()
                        .find(|(severity, _, _)| *severity == row.severity)?
                        .2,
                )
            }
        };
        crate::rows::diagnostic_color(icon?)
    }
    fn reserve_icon_space(&self, index: usize) -> bool {
        !matches!(self.kinds.get(index), Some(Kind::Header { .. }) | None)
    }
    fn row_style(&self, index: usize) -> hbs_ui::tree::TreeRowStyle {
        match self.kinds.get(index) {
            Some(Kind::Header { .. }) => hbs_ui::tree::TreeRowStyle {
                detail: hbs_ui::tree::TreeDetailStyle::Count,
                ..Default::default()
            },
            Some(Kind::Finding { .. }) => FINDING_STYLE,
            _ => Default::default(),
        }
    }
    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        match *self.kinds.get(index)? {
            Kind::Header { file } => Some(self.headers[file].tooltip.clone()),
            Kind::Layer { file, layer, .. } => {
                let file = &self.files[file];
                let record = &file.layers[layer];
                let text = layer_text(self.lang, LAYERS[layer].0, record, file.profile.as_deref());
                Some(with_next_step(self.lang, text, record).into())
            }
            Kind::Finding { file, row, .. } => {
                self.files[file].rows[row].finding().tooltip(self.lang)
            }
        }
    }
    fn parent(&self, index: usize) -> Option<usize> {
        match *self.kinds.get(index)? {
            Kind::Header { .. } => None,
            Kind::Layer { header, .. } => Some(header),
            Kind::Finding { layer, .. } => Some(layer),
        }
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
}
