use hbs_workspace::{DerivedState, DocumentAnalysis, Freshness, LayerState, Now, freshness};
use std::sync::Arc;

pub(crate) fn state(analysis: Option<&DocumentAnalysis>, now: Option<&Now>) -> DerivedState {
    let Some(analysis) = analysis else {
        return DerivedState::Searching;
    };
    let Some(now) = now else {
        return DerivedState::Stale;
    };
    if freshness(&analysis.key, now).contains(&Freshness::Stale) {
        return DerivedState::Stale;
    }
    if let Some(reason) = analysis.layers[..2].iter().find_map(|layer| match layer {
        LayerState::Unavailable(reason) => Some(reason),
        LayerState::Done => None,
    }) {
        return DerivedState::Unavailable(Arc::from(hbs_workspace::layer_reason_text(reason)));
    }
    if let Some(error) = analysis.projection_error {
        let detail = match error {
            hbs_plan::ProjectionError::FileUnknown { file } => {
                format!("투영할 파일을 찾을 수 없음 · 파일 {file}")
            }
            hbs_plan::ProjectionError::InvalidValue { source } => format!(
                "계획 값이 올바르지 않음 · 파일 {} · 바이트 {}..{}",
                source.file, source.range.start, source.range.end
            ),
        };
        return DerivedState::Unavailable(Arc::from(detail));
    }
    if analysis.projection.is_none() {
        return DerivedState::Unavailable(Arc::from("투영 없음"));
    }
    DerivedState::Current
}
pub(crate) fn label(state: &DerivedState) -> String {
    match state {
        DerivedState::Searching => "찾는 중".to_owned(),
        DerivedState::Current => "현재".to_owned(),
        DerivedState::Stale => "낡음".to_owned(),
        DerivedState::Unavailable(reason) => format!("쓸 수 없음({reason})"),
    }
}
pub(crate) fn style(state: &DerivedState) -> (hbs_ui::icons::Icon, hbs_ui::StatusTone) {
    use hbs_ui::{StatusTone, icons::Icon};
    match state {
        DerivedState::Current => (Icon::Success, StatusTone::Info),
        DerivedState::Stale => (Icon::Refresh, StatusTone::Warning),
        DerivedState::Searching => (Icon::Search, StatusTone::Info),
        DerivedState::Unavailable(_) => (Icon::Warning, StatusTone::Warning),
    }
}
