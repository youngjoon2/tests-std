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
        return DerivedState::Unavailable(Arc::from(match error {
            hbs_plan::ProjectionError::FileUnknown { file } => format!("계획에 파일 {file} 없음"),
            hbs_plan::ProjectionError::InvalidValue { .. } => {
                "계획의 시간 또는 반복 수를 읽지 못함".to_owned()
            }
        }));
    }
    if analysis.projection.is_none() {
        return DerivedState::Unavailable(Arc::from("투영 없음"));
    }
    DerivedState::Current
}
