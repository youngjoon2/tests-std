use hbs_schema::Severity;
use hbs_schema::language::StatusWord;
use hbs_ui::icons::Icon;
use hbs_workspace::CheckLayer;
pub use hbs_workspace::layer_reason_text_in;

/// The name of the open documents' group, in English and Korean.
pub const OPEN_DOCUMENTS: (&str, &str) = ("Open documents", "열린 문서");
/// The check layers in their order, with their names in English and Korean.
pub const LAYERS: [(CheckLayer, &str, &str); 3] = [
    (CheckLayer::Text, "Text", "텍스트"),
    (CheckLayer::Registry, "Registry", "레지스트리"),
    (
        CheckLayer::Bench,
        "DUT profile and bench",
        "DUT 프로필과 벤치",
    ),
];
/// The severities in their order with their declared words (`ux.md` 3) and icons.
pub const SEVERITIES: [(Severity, StatusWord, Icon); 4] = [
    (Severity::Error, StatusWord::Problem, Icon::Error),
    (Severity::Warning, StatusWord::Warning, Icon::Warning),
    (Severity::Unresolved, StatusWord::Unresolved, Icon::Error),
    (Severity::Hint, StatusWord::Hint, Icon::Info),
];

pub(crate) fn layer_name(index: usize, lang: hbs_ui::UiLanguage) -> &'static str {
    let (_, english, korean) = LAYERS[index];
    lang.label(english, korean)
}
pub(crate) fn severity_name(index: usize, lang: hbs_ui::UiLanguage) -> &'static str {
    SEVERITIES[index].1.label_with(lang.labels())
}
