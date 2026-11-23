use hbs_workspace::{
    DerivedState, DocumentAnalysis, Freshness, LayerReason, LayerState, Now, ProfileProblem,
    freshness,
};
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
    if let Some(reason) = analysis.layers.iter().find_map(|layer| match layer {
        LayerState::Unavailable(reason) => Some(reason),
        LayerState::Done => None,
    }) {
        return DerivedState::Unavailable(Arc::from(reason_text(reason)));
    }
    if let Some(error) = analysis.projection_error {
        return DerivedState::Unavailable(Arc::from(format!("투영: {error:?}")));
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
// The fixed reason table of hbs_view_source.md 9.9. Views do not depend on other views.
fn reason_text(reason: &LayerReason) -> String {
    match reason {
        LayerReason::NotThisKind => "이 파일 종류에는 없음".to_owned(),
        LayerReason::NotToml => "TOML로 읽지 못함".to_owned(),
        LayerReason::RegistryLoading => "레지스트리를 읽는 중".to_owned(),
        LayerReason::ProjectFile => "프로젝트 파일에 문제가 있음".to_owned(),
        LayerReason::NoDutProfile => "DUT 프로필을 고르지 않음".to_owned(),
        LayerReason::DutProfileNotLoaded(
            ProfileProblem::Chain(_) | ProfileProblem::Findings(_),
        ) => "DUT 프로필을 읽지 못함".to_owned(),
        LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(_)) => {
            "DUT 절차 파일을 읽지 못함".to_owned()
        }
        LayerReason::ProfileNotLoaded { name, .. } => {
            format!("프로필을 읽지 못함: {}", name.as_str())
        }
        LayerReason::PathNotUnicode => "들여올 파일을 읽지 못함: 경로가 유니코드가 아님".to_owned(),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
