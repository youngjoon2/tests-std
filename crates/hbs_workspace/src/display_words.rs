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
        match self {
            Self::Action => "동작 지령",
            Self::PreviousLine => "앞 줄 끝",
            Self::CallEnd => "call 끝",
            Self::Condition => "조건 성립",
            Self::WindowStart => "창 시작",
        }
    }
}
pub fn plan_length_text(value: Length) -> String {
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
        Length::Unknown(LengthUnknown::Action) => "모름(장비 동작)".into(),
        Length::Unknown(LengthUnknown::Until) => "모름(조건 대기)".into(),
        Length::Unknown(LengthUnknown::Slot(slot)) => format!("모름(슬롯 {})", slot.0),
    }
}
pub const PLAN_POSITION: &str = "계획";
pub const PLAN_CLOCK: &str = "상대";

pub fn plan_interval_text(anchor: PlanAnchor, value: Length) -> String {
    format!(
        "{PLAN_POSITION} · {PLAN_CLOCK} · 기준 {} · 길이 {}",
        anchor.label(),
        plan_length_text(value)
    )
}
pub fn plan_skip_text(reason: &SkipReason) -> String {
    let reason = match reason {
        SkipReason::NotApplicable => "해당 없음".to_owned(),
        SkipReason::FeatureMissing => "필요한 기능 없음".to_owned(),
        other => format!("이 버전이 모르는 값 {}", other.as_str()),
    };
    format!("계획 · 건너뜀({reason})")
}
pub fn structural_edit_text(error: hbs_script::EditRefusal) -> &'static str {
    use hbs_script::EditRefusal::*;
    match error {
        UnknownLine => "해당 줄이 없음",
        NotANode => "구조를 가진 줄이 아님",
        PlaceNotAllowed => "이 위치에는 옮기거나 넣을 수 없음",
        BrokenContext => "주변 구조에 문제가 있음",
        NotOneLine => "한 줄의 원문이 필요함",
    }
}
pub fn edit_failure_text(error: &crate::EditFailure) -> &'static str {
    use crate::EditFailure::*;
    match error {
        UnknownDocument => "문서가 닫힘",
        StaleBase { .. } => "현재 텍스트 분석이 필요함",
        NothingToUndo => "되돌릴 편집 없음",
        NothingToRedo => "다시 할 편집 없음",
        Text(hbs_text::EditError::InvalidRange(_)) => "원문 범위가 맞지 않음",
        Text(hbs_text::EditError::Overlap { .. }) => "원문 변경 범위가 겹침",
        Text(hbs_text::EditError::InvalidLines { .. }) => "원문 줄 이동 범위가 맞지 않음",
        Text(hbs_text::EditError::Exhausted) => "원문 판 또는 줄 번호 한도",
    }
}

pub fn value_text(value: &hbs_schema::Value) -> String {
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
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}
