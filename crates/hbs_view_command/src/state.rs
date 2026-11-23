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
pub(crate) fn reason_text(reason: &LayerReason) -> String {
    match reason {
        LayerReason::NotThisKind => "이 파일 종류에는 없음".to_owned(),
        LayerReason::NotToml => "TOML로 읽지 못함".to_owned(),
        LayerReason::RegistryLoading => "레지스트리를 읽는 중".to_owned(),
        LayerReason::ProjectFile => "프로젝트 파일에 문제가 있음".to_owned(),
        LayerReason::NoDutProfile => "DUT 프로필을 고르지 않음".to_owned(),
        LayerReason::DutProfileNotLoaded(problem) => {
            format!("DUT 프로필을 읽지 못함 · {}", profile_text(problem))
        }
        LayerReason::ProfileNotLoaded { name, problem } => format!(
            "프로필을 읽지 못함 · {} · {}",
            name.as_str(),
            profile_text(problem)
        ),
        LayerReason::PathNotUnicode => "들여올 파일을 읽지 못함: 경로가 유니코드가 아님".to_owned(),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}

fn profile_text(problem: &ProfileProblem) -> String {
    use hbs_workspace::{ChainError, InputError, ProcedureProblem, TomlError};
    let input = |error: &InputError| match error {
        InputError::Read { path, detail } => format!("{} · {detail}", path.display()),
        InputError::PathForm { text } => format!("경로 꼴 · {text}"),
        InputError::DigestMismatch {
            path,
            expected,
            actual,
        } => format!(
            "{} · {} ≠ {}",
            path.display(),
            expected.as_str(),
            actual.as_str()
        ),
    };
    match problem {
        ProfileProblem::Chain(ChainError::Input(error))
        | ProfileProblem::Procedures(ProcedureProblem::Input(error)) => input(error),
        ProfileProblem::Chain(ChainError::Toml {
            path,
            error: TomlError::Syntax { detail, .. },
        }) => format!("{} · {detail}", path.display()),
        ProfileProblem::Chain(
            ChainError::Toml {
                path,
                error: TomlError::InvalidUtf8 { valid_up_to },
            }
            | ChainError::NotText {
                path, valid_up_to, ..
            },
        ) => format!("{} · UTF-8 · {valid_up_to}", path.display()),
        ProfileProblem::Chain(ChainError::Cycle { names, path, .. }) => {
            format!("{} · extends 순환 · {}", path.display(), names.join(" → "))
        }
        ProfileProblem::Chain(ChainError::TooDeep { limit, path, .. }) => {
            format!("{} · extends 한도 {limit}", path.display())
        }
        ProfileProblem::Chain(ChainError::ExtendsForm { path, .. }) => {
            format!("{} · extends 값의 꼴", path.display())
        }
        ProfileProblem::Chain(ChainError::LengthMismatch { expected, read }) => {
            format!("프로필 파일 수 · 기대 {expected} · 읽음 {read}")
        }
        ProfileProblem::Procedures(ProcedureProblem::NotText {
            path, valid_up_to, ..
        }) => format!("{} · UTF-8 · {valid_up_to}", path.display()),
        ProfileProblem::Findings(files) => files
            .iter()
            .flat_map(|file| {
                file.diagnostics
                    .iter()
                    .map(|d| format!("{} · {}", file.path.display(), d.message))
            })
            .collect::<Vec<_>>()
            .join(" / "),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
