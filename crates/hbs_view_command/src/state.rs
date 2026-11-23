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
pub(crate) fn icon(state: &DerivedState) -> (hbs_ui::icons::Icon, hbs_ui::StatusTone) {
    use hbs_ui::{StatusTone, icons::Icon};
    match state {
        DerivedState::Searching => (Icon::Search, StatusTone::Info),
        DerivedState::Current => (Icon::Success, StatusTone::Info),
        DerivedState::Stale => (Icon::Refresh, StatusTone::Warning),
        DerivedState::Unavailable(_) => (Icon::Warning, StatusTone::Warning),
    }
}
