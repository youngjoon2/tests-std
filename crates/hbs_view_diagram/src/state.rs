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
    if let Some(error) = analysis.projection_error {
        let detail = match error {
            hbs_plan::ProjectionError::FileUnknown { file } => {
                hbs_ui::ui_format!(
                    lang,
                    "Cannot find the projected file · File {file}",
                    "투영할 파일을 찾을 수 없음 · 파일 {file}"
                )
            }
            hbs_plan::ProjectionError::InvalidValue { source } => hbs_ui::ui_format!(
                lang,
                "Invalid plan value · File {} · Bytes {}..{}",
                "계획 값이 올바르지 않음 · 파일 {} · 바이트 {}..{}",
                source.file,
                source.range.start,
                source.range.end
            ),
        };
        return DerivedState::Unavailable(Arc::from(detail));
    }
    if analysis.projection.is_none() {
        return DerivedState::Unavailable(Arc::from(lang.label("No projection", "투영 없음")));
    }
    DerivedState::Current
}
