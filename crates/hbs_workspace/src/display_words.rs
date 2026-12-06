//! Shared projection wording and structural edit refusals for the derived views. The words of
//! a plan interval (its position, clock, anchor and length) are `hbs_plan::words`, which this
//! crate passes on as [`crate::plan_words`] (package FU3-KIT K1).
use hbs_schema::SkipReason;

pub fn plan_skip_text_in(reason: &SkipReason, lang: hbs_schema::language::Language) -> String {
    let reason = match reason {
        SkipReason::NotApplicable => lang.label("Not applicable", "해당 없음").to_owned(),
        SkipReason::FeatureMissing => lang
            .label("Required feature missing", "필요한 기능 없음")
            .to_owned(),
        other => hbs_schema::human_format!(
            lang,
            "Value unknown to this version {}",
            "이 버전이 모르는 값 {}",
            other.as_str()
        ),
    };
    hbs_schema::human_format!(lang, "Plan · Skipped ({reason})", "계획 · 건너뜀({reason})")
}
pub fn structural_edit_text_in(
    error: hbs_script::EditRefusal,
    lang: hbs_schema::language::Language,
) -> &'static str {
    use hbs_script::EditRefusal::*;
    match error {
        UnknownLine => lang.label("Line does not exist", "해당 줄이 없음"),
        NotANode => lang.label("Line has no structure", "구조를 가진 줄이 아님"),
        PlaceNotAllowed => lang.label(
            "Cannot move or insert here",
            "이 위치에는 옮기거나 넣을 수 없음",
        ),
        BrokenContext => lang.label(
            "Problem with surrounding structure",
            "주변 구조에 문제가 있음",
        ),
        NotOneLine => lang.label("One line of source is required", "한 줄의 원문이 필요함"),
    }
}
/// The reason of a refused edit or save of a DUT profile or bench file while the bench is armed
/// (`EditFailure::SafetyLocked`, `SaveError::SafetyLocked`), the words of the DUT view.
pub const SAFETY_READ_ONLY: &str = "안전 항목 읽기 전용";

pub fn edit_failure_text_in(
    error: &crate::EditFailure,
    lang: hbs_schema::language::Language,
) -> &'static str {
    use crate::EditFailure::*;
    match error {
        ReadOnlyCsv => lang.label("CSV source is read-only", "CSV 원문은 읽기 전용"),
        SafetyLocked => lang.label("Safety fields are read-only", SAFETY_READ_ONLY),
        UnknownDocument => lang.label("Document closed", "문서가 닫힘"),
        StaleBase { .. } => lang.label(
            "Current text analysis required",
            "현재 텍스트 분석이 필요함",
        ),
        NothingToUndo => lang.label("No edit to undo", "되돌릴 편집 없음"),
        NothingToRedo => lang.label("No edit to redo", "다시 할 편집 없음"),
        Text(hbs_text::EditError::InvalidRange(_)) => {
            lang.label("Invalid source range", "원문 범위가 맞지 않음")
        }
        Text(hbs_text::EditError::Overlap { .. }) => {
            lang.label("Source text edits overlap", "원문 변경 범위가 겹침")
        }
        Text(hbs_text::EditError::InvalidLines { .. }) => {
            lang.label("Invalid line move", "원문 줄 이동 범위가 맞지 않음")
        }
        Text(hbs_text::EditError::Exhausted) => lang.label(
            "Revision or line limit reached",
            "원문 판 또는 줄 번호 한도",
        ),
    }
}

pub fn value_text_in(value: &hbs_schema::Value, lang: hbs_schema::language::Language) -> String {
    use hbs_schema::Value;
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
        other => hbs_schema::human_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}
