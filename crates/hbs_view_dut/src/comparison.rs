//! Virtual rows are prepared once for a pair of revisions outside render.
use crate::ProfileFields;
use gpui::SharedString;
use hbs_ui::tree::{TreeRow, TreeSource};
use std::collections::HashMap;

pub(super) struct Comparison(Vec<TreeRow>);
impl TreeSource for Comparison {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        self.0.get(i).cloned()
    }
    fn row_style(&self, _: usize) -> hbs_ui::tree::TreeRowStyle {
        hbs_ui::tree::TreeRowStyle {
            detail: hbs_ui::tree::TreeDetailStyle::Count,
            ..Default::default()
        }
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i: usize = id.parse().ok()?;
        (i < self.len()).then_some(i)
    }
}
impl Comparison {
    pub fn empty() -> Self {
        Self(Vec::new())
    }
    /// The width of the widest key in the UI font at body size: the form's key column
    /// (package FU3-UI). Measured where the rows are prepared, off the foreground.
    pub fn widest_key(
        &self,
        metrics: hbs_ui::metrics::UiMetrics,
        fonts: std::sync::Arc<gpui::TextSystem>,
    ) -> gpui::Pixels {
        let text = gpui::WindowTextSystem::new(fonts);
        let font = gpui::font(hbs_ui::metrics::FONT_FAMILY);
        let size = gpui::px(metrics.body_size());
        self.0
            .iter()
            .map(|row| {
                let run = gpui::TextRun {
                    len: row.label.len(),
                    font: font.clone(),
                    ..Default::default()
                };
                text.layout_line(&row.label, size, &[run], None).width
            })
            .fold(gpui::px(0.), gpui::Pixels::max)
    }
    pub fn unavailable(lang: hbs_ui::UiLanguage, current: &ProfileFields) -> Self {
        Self(
            current
                .rows
                .iter()
                .enumerate()
                .map(|(i, f)| TreeRow {
                    id: i.to_string().into(),
                    depth: 0,
                    label: f.path.clone(),
                    detail: Some(
                        hbs_ui::ui_format!(
                            lang,
                            "{} · {} · Saved comparison unavailable",
                            "{} · {} · 저장본 비교 불가",
                            f.value,
                            f.inherited_from
                                .as_deref()
                                .unwrap_or(lang.label("Current profile", "현재 프로필"))
                        )
                        .into(),
                    ),
                    expanded: None,
                    icon: None,
                })
                .collect(),
        )
    }
    pub fn new(
        lang: hbs_ui::UiLanguage,
        current: &ProfileFields,
        saved: Option<&ProfileFields>,
    ) -> Self {
        let mut old: HashMap<_, _> = saved
            .into_iter()
            .flat_map(|f| &f.rows)
            .map(|r| (r.path.as_str(), r))
            .collect();
        let mut rows = Vec::new();
        let mut push = |label: SharedString, detail: String| {
            rows.push(TreeRow {
                id: rows.len().to_string().into(),
                depth: 0,
                label,
                detail: Some(detail.into()),
                expanded: None,
                icon: None,
            });
        };
        for field in &current.rows {
            let source = field
                .inherited_from
                .as_deref()
                .unwrap_or(lang.label("Current profile", "현재 프로필"));
            let previous = old.remove(field.path.as_str());
            let detail = match previous {
                Some(p) if p.value != field.value || p.inherited_from != field.inherited_from => {
                    hbs_ui::ui_format!(
                        lang,
                        "Saved {} ({}) → editing {} ({source})",
                        "저장된 값 {} ({}) → 편집 중 {} ({source})",
                        p.value,
                        p.inherited_from
                            .as_deref()
                            .unwrap_or(lang.label("Current profile", "현재 프로필")),
                        field.value
                    )
                }
                None => hbs_ui::ui_format!(
                    lang,
                    "No saved value → editing {} ({source})",
                    "저장된 값 없음 → 편집 중 {} ({source})",
                    field.value
                ),
                _ => match &field.inherited_from {
                    Some(layer) => format!("{} · {layer}", field.value),
                    None => field.value.to_string(),
                },
            };
            push(field.path.clone(), detail);
        }
        if let Some(saved) = saved {
            for field in &saved.rows {
                if old.contains_key(field.path.as_str()) {
                    push(
                        field.path.clone(),
                        hbs_ui::ui_format!(
                            lang,
                            "Saved {} ({}) → no edited value",
                            "저장된 값 {} ({}) → 편집 중 값 없음",
                            field.value,
                            field
                                .inherited_from
                                .as_deref()
                                .unwrap_or(lang.label("Current profile", "현재 프로필"))
                        ),
                    );
                }
            }
        }
        Self(rows)
    }
}
