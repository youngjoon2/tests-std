use hbs_workspace::{DerivedState, DocumentAnalysis, Freshness, LayerState, Now, freshness};
use std::sync::Arc;

pub(crate) fn state(
    lang: hbs_ui::UiLanguage,
    analysis: Option<&DocumentAnalysis>,
    now: Option<&Now>,
) -> DerivedState {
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
        return DerivedState::Unavailable(Arc::from(hbs_workspace::layer_reason_text_in(
            reason,
            crate::model_language(lang),
        )));
    }
    DerivedState::Current
}
