//! Package FX-ASK2 (fix round 1, item 3): the person lines in the diagram. An `ask` and an
//! `operator` part is a wait mark from the end of the line before it, with the length of the
//! person's answer (`모름(사람의 답)`): no place on the axis, never a length of zero, and never
//! the words of a value this version does not know.

use super::{frame, literal, open, publish, simple, snapshot};
use gpui::TestAppContext;
use hbs_plan::{Length, LengthUnknown, ProjectedKind};
use hbs_view_diagram::{MarkKind, PlanAnchor, PlanInterval};

#[gpui::test]
fn a_person_line_is_a_wait_of_the_person_s_answer_off_the_axis(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let person = Length::Unknown(LengthUnknown::Person);
    publish(
        &mut h,
        simple(vec![
            literal(&s, 2, ProjectedKind::Ask { length: person }),
            literal(&s, 3, ProjectedKind::Operator { length: person }),
        ]),
    );
    let f = frame(&mut h);
    // No known length: no axis is drawn for these marks.
    assert_eq!(f.axis, None);
    let marks = f.timeline.unwrap_or_default();
    for i in [2, 3] {
        let line = s.text.lines()[i - 1].id;
        let found: Vec<_> = marks.iter().filter(|m| m.source.line == line).collect();
        assert_eq!(found.len(), 1, "line {i}: {marks:?}");
        let mark = found[0];
        assert_eq!(mark.kind, MarkKind::WaitGap, "line {i}");
        assert_eq!(
            mark.interval,
            Some(PlanInterval {
                anchor: PlanAnchor::PreviousLine,
                length: person,
                delay: None,
                full: false,
            }),
            "line {i}"
        );
        assert_eq!(mark.shape, None, "line {i}");
        assert!(
            mark.label.contains("길이 모름(사람의 답)"),
            "line {i}: {}",
            mark.label
        );
    }
    let chain = f.chain.unwrap_or_default();
    assert!(
        chain
            .iter()
            .all(|row| !row.label.contains("이 버전이 모르는 값")),
        "{chain:?}"
    );
}
