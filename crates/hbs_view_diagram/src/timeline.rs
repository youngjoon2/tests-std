use hbs_plan::{Length, WindowAnchor};

pub const PLAN_POSITION: &str = "계획";
pub const PLAN_CLOCK: &str = "상대";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    ActionTick,
    WaitGap,
    WindowBar,
    Delay,
    AlwaysBand,
    NeverHatch,
    HoldMark,
    ResourceLane,
}
/// Each representation copies the row of ux §6 that defines it.
pub const TIMELINE: [(MarkKind, &str, &str); 8] = [
    (MarkKind::ActionTick, "동작", "눈금"),
    (MarkKind::WaitGap, "대기", "간격"),
    (MarkKind::WindowBar, "창", "막대. 시작 지연을 함께 그린다"),
    (MarkKind::Delay, "창", "막대. 시작 지연을 함께 그린다"),
    (MarkKind::AlwaysBand, "`always`", "띠"),
    (MarkKind::NeverHatch, "`never`", "빗금"),
    (MarkKind::HoldMark, "`for`", "유지 표식"),
    (
        MarkKind::ResourceLane,
        "`start`부터 `stop`까지의 자원",
        "레인",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanAnchor {
    ActionStart,
    PreviousLine,
    Window(WindowAnchor),
    ConditionStart,
}
impl PlanAnchor {
    pub(crate) fn shared(self) -> hbs_workspace::PlanAnchor {
        use hbs_workspace::PlanAnchor as Common;
        match self {
            Self::ActionStart | Self::Window(WindowAnchor::Action) => Common::Action,
            Self::PreviousLine => Common::PreviousLine,
            Self::Window(WindowAnchor::Call) => Common::CallEnd,
            Self::Window(WindowAnchor::Block) => Common::WindowStart,
            Self::ConditionStart => Common::Condition,
        }
    }
    pub fn text(self) -> &'static str {
        self.shared().label()
    }
}

/// A length in the plan and the reference from which it is counted, decision 51.
/// Neither target choice nor adapter timestamps are inputs to its position or clock labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanInterval {
    pub anchor: PlanAnchor,
    pub length: Length,
}
impl PlanInterval {
    pub const fn position(&self) -> &'static str {
        PLAN_POSITION
    }
    pub const fn clock(&self) -> &'static str {
        PLAN_CLOCK
    }
}
