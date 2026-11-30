use hbs_plan::{Length, WindowAnchor};

pub use hbs_workspace::{PLAN_CLOCK, PLAN_POSITION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    ActionTick,
    WaitGap,
    WindowBar,
    Delay,
    InsideWindow,
    AlwaysBand,
    NeverHatch,
    HoldMark,
    ResourceLane,
}
/// The target of each mark in English and Korean: the Korean is the target column of the row
/// of ux §6 that defines the mark. The engine keywords (`always`, `never`, `for`) are the same in
/// both languages.
pub const TIMELINE: [(MarkKind, &str, &str); 8] = [
    (MarkKind::ActionTick, "Action", "동작"),
    (MarkKind::WaitGap, "Wait", "대기"),
    (MarkKind::WindowBar, "Window", "창"),
    (MarkKind::Delay, "Window", "창"),
    (MarkKind::AlwaysBand, "always", "always"),
    (MarkKind::NeverHatch, "never", "never"),
    (MarkKind::HoldMark, "for", "for"),
    (
        MarkKind::ResourceLane,
        "Resource from start to stop",
        "start부터 stop까지의 자원",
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
    /// The anchor's declared word (`ux.md` 3 「계획 구간의 기준」).
    pub(crate) fn word(self) -> hbs_schema::language::StatusWord {
        use hbs_schema::language::StatusWord;
        match self {
            Self::ActionStart => StatusWord::ActionCommand,
            Self::Window(anchor) => hbs_plan::words::window_anchor(anchor),
            Self::PreviousLine => StatusWord::EndOfPreviousLine,
            Self::ConditionStart => StatusWord::ConditionMet,
        }
    }
    pub fn text(self, lang: hbs_ui::UiLanguage) -> &'static str {
        self.word().label_with(lang.labels())
    }
}

/// A length in the plan and the reference from which it is counted, decision 51.
/// Neither target choice nor adapter timestamps are inputs to its position or clock labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanInterval {
    pub anchor: PlanAnchor,
    pub length: Length,
    /// A window's bar: the start delay `D` of `within D .. T` (package FU3-PLAN: its words say
    /// from where to where the window is). `None` for every other mark.
    pub delay: Option<Length>,
    /// A window's bar: `within … full`. `false` for every other mark.
    pub full: bool,
}
impl PlanInterval {
    /// The position word of every plan interval, `계획`, from its declared pair.
    pub fn position(&self, lang: hbs_ui::UiLanguage) -> &'static str {
        PLAN_POSITION.label_with(lang.labels())
    }
    /// The clock name of every plan interval, `상대`.
    pub fn clock(&self, lang: hbs_ui::UiLanguage) -> &'static str {
        lang.label(PLAN_CLOCK.english, PLAN_CLOCK.korean)
    }
}
