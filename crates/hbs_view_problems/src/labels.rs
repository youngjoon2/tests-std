use hbs_schema::Severity;
use hbs_ui::icons::Icon;
use hbs_workspace::CheckLayer;
pub use hbs_workspace::layer_reason_text;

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

pub(crate) fn layer_name(index: usize, lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label(
        ["Text", "Registry", "DUT profile and bench"][index],
        LAYERS[index].1,
    )
}
pub(crate) fn severity_name(index: usize, lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label(
        ["Problem", "Warning", "Unresolved", "Hint"][index],
        SEVERITIES[index].1,
    )
}
