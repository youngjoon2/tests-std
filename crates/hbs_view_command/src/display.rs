//! Human-readable declared values. No input parsing or limit calculation happens here.
use hbs_schema::{Severity, UnitTable, Value, ValueType};

pub(crate) fn severity(value: Severity) -> &'static str {
    match value {
        Severity::Error => "문제",
        Severity::Warning => "경고",
        Severity::Hint => "힌트",
        Severity::Unresolved => "풀리지 않음",
    }
}
pub(crate) fn value(value: &Value) -> String {
    match value {
        Value::Quantity(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Text(value) => format!("{value:?}"),
        Value::Word(value) | Value::Role(value) => value.as_str().to_owned(),
        Value::Address(value) => format!("0x{value:X}"),
        Value::Path(value) => format!("'{value}'"),
        Value::Unit(value) => value.symbol.clone(),
        Value::Bytes(bytes) => format!(
            "hex\"{}\"",
            bytes
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
pub(crate) fn value_type(value: &ValueType, units: &UnitTable) -> String {
    match value {
        ValueType::Quantity(dimension) => units
            .dimension_name(dimension)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("이 버전이 모르는 값 {dimension:?}")),
        ValueType::Int => "int".to_owned(),
        ValueType::Bool => "bool".to_owned(),
        ValueType::Text => "text".to_owned(),
        ValueType::Bytes => "bytes".to_owned(),
        ValueType::Address => "address".to_owned(),
        ValueType::Path => "path".to_owned(),
        ValueType::Image => "image".to_owned(),
        ValueType::Unit => "unit".to_owned(),
        ValueType::Role(name) => format!("role {}", name.as_str()),
        ValueType::Enum(names) => names
            .iter()
            .map(|name| name.as_str())
            .collect::<Vec<_>>()
            .join(" | "),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
fn bound(source: hbs_bench::BoundSource) -> &'static str {
    match source {
        hbs_bench::BoundSource::Limit => "묶음",
        hbs_bench::BoundSource::Rating => "정격",
    }
}
pub(crate) fn limit(limit: &hbs_plan::FieldLimit) -> String {
    use hbs_plan::FieldLimit;
    match limit {
        FieldLimit::Bound(limit) => format!(
            "{} · min {} ({}, {}) · max {} ({}, {}) · 정격 min {}",
            limit.kind.as_str(),
            limit
                .min
                .as_ref()
                .map_or_else(|| "제공 안 됨".to_owned(), ToString::to_string),
            limit.min_from.map_or("제공 안 됨", bound),
            limit.min_origin.as_deref().unwrap_or("제공 안 됨"),
            limit.max,
            bound(limit.max_from),
            limit.origin,
            limit
                .rating_min
                .as_ref()
                .map_or_else(|| "제공 안 됨".to_owned(), ToString::to_string)
        ),
        FieldLimit::Unbound { kind } => format!("{} · 묶음: 제공 안 됨", kind.as_str()),
        FieldLimit::NoProfile { kind } => format!("{} · DUT 프로필을 고르지 않음", kind.as_str()),
        FieldLimit::AtCall { kind } => format!("{} · call에서 묶음", kind.as_str()),
    }
}
pub(crate) fn effects(effects: &hbs_catalog::Effects) -> String {
    use hbs_catalog::Effects;
    match effects {
        Effects::Declared(classes) => format!(
            "선언 · {}",
            classes
                .iter()
                .map(|class| class.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Effects::Derived(classes) => format!(
            "계산 · {}",
            classes
                .iter()
                .map(|class| class.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Effects::NotDerivable { lines } => format!(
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
            .map(severity),
            ["문제", "경고", "힌트", "풀리지 않음"]
        );
        assert_eq!(value(&Value::Int(3)), "3");
        assert_eq!(value(&Value::Bool(false)), "false");
        assert_eq!(value(&Value::Text("한글".to_owned())), "\"한글\"");
        let names = vec![
            hbs_schema::Name::new("halt").unwrap(),
            hbs_schema::Name::new("run").unwrap(),
        ];
        assert_eq!(
            value_type(&ValueType::Enum(names), &UnitTable::product()),
            "halt | run"
        );
        assert_eq!(
            effects(&hbs_catalog::Effects::Declared(vec![
                hbs_schema::EffectClass::Observe
            ])),
            "선언 · observe"
        );
    }
}
