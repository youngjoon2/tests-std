use hbs_schema::Severity;
use hbs_ui::icons::Icon;
use hbs_workspace::{CheckLayer, LayerReason, ProfileProblem};

pub const OPEN_DOCUMENTS: &str = "열린 문서";
pub const LAYERS: [(CheckLayer, &str); 3] = [
    (CheckLayer::Text, "텍스트"),
    (CheckLayer::Registry, "레지스트리"),
    (CheckLayer::Bench, "DUT 프로필과 벤치"),
];
pub const SEVERITIES: [(Severity, &str, Icon); 4] = [
    (Severity::Error, "문제", Icon::Error),
    (Severity::Warning, "경고", Icon::Warning),
    (Severity::Unresolved, "풀리지 않음", Icon::Error),
    (Severity::Hint, "힌트", Icon::Info),
];

/// The source view and the Problems panel both read the word table of contract 28 §9.9.
pub fn layer_reason_text(reason: &LayerReason) -> String {
    match reason {
        LayerReason::NotThisKind => "이 파일 종류에는 없음".into(),
        LayerReason::NotToml => "TOML로 읽지 못함".into(),
        LayerReason::RegistryLoading => "레지스트리를 읽는 중".into(),
        LayerReason::ProjectFile => "프로젝트 파일에 문제가 있음".into(),
        LayerReason::NoDutProfile => "DUT 프로필을 고르지 않음".into(),
        LayerReason::DutProfileNotLoaded(
            ProfileProblem::Chain(_) | ProfileProblem::Findings(_),
        ) => "DUT 프로필을 읽지 못함".into(),
        LayerReason::DutProfileNotLoaded(ProfileProblem::Procedures(_)) => {
            "DUT 절차 파일을 읽지 못함".into()
        }
        LayerReason::ProfileNotLoaded { name, .. } => {
            format!("프로필을 읽지 못함: {}", name.as_str())
        }
        LayerReason::PathNotUnicode => "들여올 파일을 읽지 못함: 경로가 유니코드가 아님".into(),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
