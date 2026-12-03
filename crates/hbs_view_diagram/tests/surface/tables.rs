use hbs_plan::{
    Length, LengthUnknown, WindowAnchor,
    words::{POSITION, RELATIVE},
};
use hbs_schema::Nanos;
use hbs_ui::UiLanguage;
use hbs_view_diagram::{MarkKind::*, PlanAnchor, PlanInterval, TIMELINE};
const UX: &str = include_str!("../../../../docs/spec/ux.md");
/// The representation of each mark's Korean target in the table of ux §6, by hand.
const REPRESENTATIONS: [(&str, &str); 9] = [
    ("동작", "눈금"),
    ("대기", "간격"),
    ("창", "막대. 시작 지연을 함께 그린다"),
    ("창", "막대. 시작 지연을 함께 그린다"),
    ("always", "띠"),
    ("never", "빗금"),
    ("for", "유지 표식"),
    ("start부터 stop까지의 자원", "레인"),
    ("슬롯", "명목 막대. 격자로 이은 슬롯에는 잇는 표식"),
];
#[test]
fn every_timeline_mark_matches_its_hand_written_targets() {
    assert_eq!(
        TIMELINE,
        [
            (ActionTick, "Action", "동작"),
            (WaitGap, "Wait", "대기"),
            (WindowBar, "Window", "창"),
            (Delay, "Window", "창"),
            (AlwaysBand, "always", "always"),
            (NeverHatch, "never", "never"),
            (HoldMark, "for", "for"),
            (
                ResourceLane,
                "Resource from start to stop",
                "start부터 stop까지의 자원"
            ),
            (SlotBar, "Slot", "슬롯")
        ]
    );
}
#[test]
fn marker_rows_and_plan_clock_are_grounded_in_ux() {
    let timeline = UX
        .split("## 6. ")
        .nth(1)
        .unwrap_or_else(|| panic!("ux §6"))
        .split("## 7. ")
        .next()
        .unwrap_or_default();
    for ((_, _, target), (copied, form)) in TIMELINE.into_iter().zip(REPRESENTATIONS) {
        assert_eq!(target, copied);
        assert!(
            timeline
                .replace('`', "")
                .contains(&format!("| {target} | {form} |")),
            "{target}"
        );
    }
    let terms = UX
        .split("## 3. ")
        .nth(1)
        .unwrap_or_else(|| panic!("ux §3"))
        .split("## 4. ")
        .next()
        .unwrap_or_default();
    assert_eq!(
        (POSITION.phrase().korean, RELATIVE.korean),
        ("계획", "상대")
    );
    assert!(terms.contains("| 위치 | 계획 / ") && terms.contains("상대"));
}
#[test]
fn every_planned_length_keeps_its_anchor_and_relative_clock() {
    for (anchor, label) in [
        (PlanAnchor::ActionStart, "동작 지령"),
        (PlanAnchor::PreviousLine, "앞 줄 끝"),
        (PlanAnchor::Window(WindowAnchor::Action), "동작 지령"),
        (PlanAnchor::Window(WindowAnchor::Call), "call 끝"),
        (PlanAnchor::Window(WindowAnchor::Block), "창 시작"),
        (PlanAnchor::ConditionStart, "조건 성립"),
        (PlanAnchor::SlotStart, "슬롯 시작"),
    ] {
        for length in [
            Length::Known(Nanos(0)),
            Length::Known(Nanos(37)),
            Length::Unknown(LengthUnknown::Action),
        ] {
            let interval = PlanInterval {
                anchor,
                length,
                delay: None,
                full: false,
            };
            assert_eq!(
                (
                    interval.position(UiLanguage::Korean),
                    interval.clock(UiLanguage::Korean),
                    interval.anchor.text(UiLanguage::Korean)
                ),
                ("계획", "상대", label)
            );
            assert_eq!(
                (
                    interval.position(UiLanguage::English),
                    interval.clock(UiLanguage::English)
                ),
                ("Plan", "Relative")
            );
            assert_eq!(interval.length, length);
        }
    }
}
