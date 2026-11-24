//! Shared projection wording and structural edit refusals for the derived views.
use hbs_plan::{Length, LengthUnknown};
use hbs_schema::SkipReason;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanAnchor {
    Action,
    PreviousLine,
    CallEnd,
    Condition,
    WindowStart,
}
impl PlanAnchor {
    pub fn label(self) -> &'static str {
        let lang = hbs_schema::language::Language::Korean;
        self.label_in(lang)
    }
    pub fn label_in(self, lang: hbs_schema::language::Language) -> &'static str {
        match self {
            Self::Action => hbs_schema::language::StatusWord::ActionCommand.text(lang),
            Self::PreviousLine => hbs_schema::language::StatusWord::EndOfPreviousLine.text(lang),
            Self::CallEnd => hbs_schema::language::StatusWord::EndOfCall.text(lang),
            Self::Condition => hbs_schema::language::StatusWord::ConditionMet.text(lang),
            Self::WindowStart => hbs_schema::language::StatusWord::WindowStart.text(lang),
        }
    }
}
pub fn plan_length_text(value: Length) -> String {
    let lang = hbs_schema::language::Language::Korean;
    plan_length_text_in(value, lang)
}
pub fn plan_length_text_in(value: Length, lang: hbs_schema::language::Language) -> String {
    match value {
        Length::Known(n) => {
            if n.0 == 0 {
                return "0 ms".into();
            }
            for (unit, divisor) in [("s", 1_000_000_000), ("ms", 1_000_000), ("us", 1_000)] {
                if n.0.is_multiple_of(divisor) {
                    return format!("{} {unit}", n.0 / divisor);
                }
            }
            format!("{} ns", n.0)
        }
        Length::Unknown(LengthUnknown::Action) => lang
            .label("Unknown (device action)", "모름(장비 동작)")
            .into(),
        Length::Unknown(LengthUnknown::Until) => lang
            .label("Unknown (condition wait)", "모름(조건 대기)")
            .into(),
        Length::Unknown(LengthUnknown::Slot(slot)) => {
            hbs_schema::human_format!(lang, "Unknown (slot {})", "모름(슬롯 {})", slot.0)
        }
    }
}
pub const PLAN_POSITION: &str = "계획";
pub const PLAN_CLOCK: &str = "상대";

pub fn plan_interval_text(anchor: PlanAnchor, value: Length) -> String {
    let lang = hbs_schema::language::Language::Korean;
    plan_interval_text_in(anchor, value, lang)
}
pub fn plan_interval_text_in(
    anchor: PlanAnchor,
    value: Length,
    lang: hbs_schema::language::Language,
) -> String {
    hbs_schema::human_format!(
        lang,
        "Plan · relative · anchor {} · length {}",
        "{PLAN_POSITION} · {PLAN_CLOCK} · 기준 {} · 길이 {}",
        anchor.label_in(lang),
        plan_length_text_in(value, lang)
    )
}
pub fn plan_skip_text(reason: &SkipReason) -> String {
    let lang = hbs_schema::language::Language::Korean;
    plan_skip_text_in(reason, lang)
}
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
pub fn structural_edit_text(error: hbs_script::EditRefusal) -> &'static str {
    let lang = hbs_schema::language::Language::Korean;
    structural_edit_text_in(error, lang)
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
pub fn edit_failure_text(error: &crate::EditFailure) -> &'static str {
    let lang = hbs_schema::language::Language::Korean;
    edit_failure_text_in(error, lang)
}
pub fn edit_failure_text_in(
    error: &crate::EditFailure,
    lang: hbs_schema::language::Language,
) -> &'static str {
    use crate::EditFailure::*;
    match error {
        ReadOnlyCsv => lang.label("CSV source is read-only", "CSV 원문은 읽기 전용"),
        UnknownDocument => lang.label("Document is closed", "문서가 닫힘"),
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
            lang.label("Source edits overlap", "원문 변경 범위가 겹침")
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

pub fn value_text(value: &hbs_schema::Value) -> String {
    let lang = hbs_schema::language::Language::Korean;
    value_text_in(value, lang)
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
