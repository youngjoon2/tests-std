use hbs_plan::{Length, LengthUnknown, WindowAnchor};
use hbs_schema::Nanos;
use hbs_view_diagram::{
    MarkKind::*, PLAN_CLOCK, PLAN_POSITION, PlanAnchor, PlanInterval, TIMELINE,
};
const UX: &str = include_str!("../../../../docs/spec/ux.md");
#[test]
fn every_timeline_mark_matches_its_hand_written_representation() {
    assert_eq!(
        TIMELINE,
        [
            (ActionTick, "동작", "눈금"),
            (WaitGap, "대기", "간격"),
            (WindowBar, "창", "막대. 시작 지연을 함께 그린다"),
            (Delay, "창", "막대. 시작 지연을 함께 그린다"),
            (AlwaysBand, "always", "띠"),
            (NeverHatch, "never", "빗금"),
            (HoldMark, "for", "유지 표식"),
            (ResourceLane, "start부터 stop까지의 자원", "레인")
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
    for (_, target, form) in TIMELINE {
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
    assert!(terms.contains(PLAN_POSITION) && terms.contains(PLAN_CLOCK));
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
    ] {
        for length in [
            Length::Known(Nanos(0)),
            Length::Known(Nanos(37)),
            Length::Unknown(LengthUnknown::Action),
        ] {
            let interval = PlanInterval { anchor, length };
            assert_eq!(
                (
                    interval.position(),
                    interval.clock(),
                    interval.anchor.text()
                ),
                ("계획", "상대", label)
            );
            assert_eq!(interval.length, length);
        }
    }
}
