//! Human-readable declared values. No input parsing or limit calculation happens here.
use hbs_schema::{Severity, UnitTable, ValueType};

pub(crate) fn severity(lang: hbs_ui::UiLanguage, value: Severity) -> &'static str {
    match value {
        Severity::Error => hbs_schema::language::StatusWord::Problem.label_with(lang.labels()),
        Severity::Warning => hbs_schema::language::StatusWord::Warning.label_with(lang.labels()),
        Severity::Hint => hbs_schema::language::StatusWord::Hint.label_with(lang.labels()),
        Severity::Unresolved => {
            hbs_schema::language::StatusWord::Unresolved.label_with(lang.labels())
        }
    }
}
pub(crate) fn value(lang: hbs_ui::UiLanguage, value: &hbs_schema::Value) -> String {
    hbs_workspace::value_text_in(value, crate::model_language(lang))
}
pub(crate) fn value_type(value: &ValueType, units: &UnitTable) -> String {
    value.declaration(units)
}
/// Whether a typed field takes a quantity whose dimension the written value or another argument
/// gives (`quantity`, `like:<a>`; package CALC-G): its unit is the written value's, so the form
/// names no list of units for it.
pub(crate) fn follows(value: &ValueType) -> bool {
    matches!(
        value,
        ValueType::AnyQuantity | ValueType::Like(_) | ValueType::LikeUnit(_)
    )
}
/// One declared output (package CALC-G): its name, its type as declared (`like:a`,
/// `like_unit:unit`, `int`, a dimension), the fixed unit when it has one, and its origin in the
/// word of ux 3's origin axis (`계산`). An origin the declaration does not give is
/// `제공 안 됨`.
pub(crate) fn output(
    lang: hbs_ui::UiLanguage,
    output: &hbs_catalog::Output,
    units: &UnitTable,
) -> String {
    let mut parts = vec![
        output.name.as_str().to_owned(),
        value_type(&output.value_type, units),
    ];
    if let Some(unit) = &output.unit {
        parts.push(unit.symbol.clone());
    }
    parts.push(
        output
            .origin
            .map_or(hbs_schema::language::StatusWord::NotProvided, |origin| {
                origin.word()
            })
            .label_with(lang.labels())
            .to_owned(),
    );
    parts.join(" · ")
}
fn bound(lang: hbs_ui::UiLanguage, source: hbs_bench::BoundSource) -> &'static str {
    match source {
        hbs_bench::BoundSource::Limit => lang.label("Bound", "묶음"),
        hbs_bench::BoundSource::Rating => lang.label("Rating", "정격"),
    }
}
pub(crate) fn limit(lang: hbs_ui::UiLanguage, limit: &hbs_plan::FieldLimit) -> String {
    use hbs_plan::FieldLimit;
    match limit {
        FieldLimit::Bound(limit) => hbs_ui::ui_format!(
            lang,
            "{} · min {} ({}, {}) · max {} ({}, {}) · rated min {}",
            "{} · min {} ({}, {}) · max {} ({}, {}) · 정격 min {}",
            limit.kind.as_str(),
            limit.min.as_ref().map_or_else(
                || hbs_schema::language::StatusWord::Unknown
                    .label_with(lang.labels())
                    .to_owned(),
                ToString::to_string
            ),
            limit.min_from.map_or(
                hbs_schema::language::StatusWord::Unknown.label_with(lang.labels()),
                |v| bound(lang, v)
            ),
            limit
                .min_origin
                .as_deref()
                .unwrap_or(hbs_schema::language::StatusWord::Unknown.label_with(lang.labels())),
            limit.max,
            bound(lang, limit.max_from),
            limit.origin,
            limit.rating_min.as_ref().map_or_else(
                || hbs_schema::language::StatusWord::Unknown
                    .label_with(lang.labels())
                    .to_owned(),
                ToString::to_string
            )
        ),
        FieldLimit::Unbound { kind } => {
            hbs_ui::ui_format!(lang, "{} · Unbound", "{} · 묶음 없음", kind.as_str())
        }
        FieldLimit::NoProfile { kind } => hbs_ui::ui_format!(
            lang,
            "{} · No DUT profile selected",
            "{} · DUT 프로필을 고르지 않음",
            kind.as_str()
        ),
        FieldLimit::AtCall { kind } => hbs_ui::ui_format!(
            lang,
            "{} · Bound at call",
            "{} · call에서 묶음",
            kind.as_str()
        ),
    }
}
pub(crate) fn effects(lang: hbs_ui::UiLanguage, effects: &hbs_catalog::Effects) -> String {
    use hbs_catalog::Effects;
    match effects {
        // A command that declares no effect (a computed one, package CALC-G) says so.
        Effects::Declared(classes) if classes.is_empty() => {
            hbs_ui::ui_format!(lang, "Declared · None", "선언 · 없음")
        }
        Effects::Declared(classes) => hbs_ui::ui_format!(
            lang,
            "Declared · {}",
            "선언 · {}",
            classes
                .iter()
                .map(|class| class.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Effects::Derived(classes) => hbs_ui::ui_format!(
            lang,
            "Derived · {}",
            "계산 · {}",
            classes
                .iter()
                .map(|class| class.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Effects::NotDerivable { lines } => hbs_ui::ui_format!(
            lang,
            "Unresolved · Line {}",
            "풀리지 않음 · 줄 {}",
            lines
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::Value;
    /// F1/E6: catches implementation debug names used in place of domain values and fixed labels.
    #[test]
    fn declared_values_and_severities_use_product_words() {
        assert_eq!(
            [
                Severity::Error,
                Severity::Warning,
                Severity::Hint,
                Severity::Unresolved
            ]
            .map(|v| severity(hbs_ui::UiLanguage::Korean, v)),
            ["문제", "경고", "힌트", "풀리지 않음"]
        );
        assert_eq!(value(hbs_ui::UiLanguage::Korean, &Value::Int(3)), "3");
        assert_eq!(
            value(hbs_ui::UiLanguage::Korean, &Value::Bool(false)),
            "false"
        );
        assert_eq!(
            value(hbs_ui::UiLanguage::Korean, &Value::Text("한글".to_owned())),
            "\"한글\""
        );
        let names = vec![
            hbs_schema::Name::new("halt").unwrap(),
            hbs_schema::Name::new("run").unwrap(),
        ];
        assert_eq!(
            value_type(&ValueType::Enum(names), &UnitTable::product()),
            "halt | run"
        );
        assert_eq!(
            effects(
                hbs_ui::UiLanguage::Korean,
                &hbs_catalog::Effects::Declared(vec![hbs_schema::EffectClass::Observe])
            ),
            "선언 · observe"
        );
    }
}
