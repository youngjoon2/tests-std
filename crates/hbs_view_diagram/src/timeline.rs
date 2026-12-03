use hbs_plan::{Length, WindowAnchor, words};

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
    /// A step's slot (ADR 0067, package SLOT-G): its nominal bar [S, S + W], the plan's.
    SlotBar,
}
/// A mark of a step's slot (ADR 0067, package SLOT-G): what the bar and the lines under the
/// `slot` line show beyond their kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotMark {
    /// The slot's nominal bar; `grid` when it follows the slot before it on the grid (its S is
    /// that slot's nominal end), which the bar's link mark shows.
    Nominal { grid: bool },
    /// The `k`-th line of an ordered expectation (`k번째 사건`).
    Ordered(u32),
    /// An end read, `expect … at end` (`끝 읽기`): a mark at the bar's end.
    EndRead,
}
/// The target of each mark in English and Korean: the Korean is the target column of the row
/// of ux §6 that defines the mark. The engine keywords (`always`, `never`, `for`) are the same in
/// both languages.
pub const TIMELINE: [(MarkKind, &str, &str); 9] = [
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
    (MarkKind::SlotBar, "Slot", "슬롯"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanAnchor {
    ActionStart,
    PreviousLine,
    Window(WindowAnchor),
    ConditionStart,
    /// The start S of a step's slot (ADR 0067): `슬롯 시작`.
    SlotStart,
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
            Self::SlotStart => StatusWord::SlotStart,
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
        words::POSITION.label_with(lang.labels())
    }
    /// The clock name of every plan interval, `상대`.
    pub fn clock(&self, lang: hbs_ui::UiLanguage) -> &'static str {
        lang.label(words::RELATIVE.english, words::RELATIVE.korean)
    }
}
