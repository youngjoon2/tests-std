//! Package FX-ASK2 (fix round 1, item 3): the person lines in the steps view. An `ask` and an
//! `operator` part is a row whose detail is the plan's interval from the end of the line before
//! it, with the length of the person's answer (`모름(사람의 답)`), never `0 ms` and never the words
//! of a value this version does not know.

use super::{only, open, publish, wait};
use gpui::TestAppContext;
use hbs_plan::{Length, LengthUnknown, ProjectedKind};

const PERSON: &str = "test Person\n  ask \"LED on?\"\n  operator \"Press reset\"\n";

#[gpui::test]
fn a_person_line_is_a_row_with_the_length_of_the_person_s_answer(cx: &mut TestAppContext) {
    let mut h = open(cx, PERSON.as_bytes());
    let snapshot = h.snapshot();
    let lines = snapshot.text.lines();
    let person = Length::Unknown(LengthUnknown::Person);
    let mut ask = wait(&lines[1], 0);
    ask.kind = ProjectedKind::Ask { length: person };
    let mut operator = wait(&lines[2], 0);
    operator.kind = ProjectedKind::Operator { length: person };
    publish(&mut h, only(vec![ask, operator]));
    let frame = h.frame(|view, cx| view.frame(cx));
    let details: Vec<(Option<String>, Option<String>)> = frame
        .rows
        .iter()
        .map(|row| {
            (
                row.label.as_deref().map(str::to_owned),
                row.detail.as_deref().map(str::to_owned),
            )
        })
        .collect();
    for (line, written) in [
        (lines[1].id, "ask \"LED on?\""),
        (lines[2].id, "operator \"Press reset\""),
    ] {
        assert!(details.iter().any(|(label, detail)| {
            label.as_deref().is_some_and(|l| l.contains(written)) && detail.is_none()
        }));
        h.update(|v, w, cx| v.select_line(line, w, cx)).unwrap();
        h.draw();
        assert!(
            h.cx.debug_bounds("text:계획 · 상대 · 기준 앞 줄 끝 · 길이 모름(사람의 답)")
                .is_some(),
            "{written}"
        );
    }
    assert!(
        details.iter().all(|(_, detail)| detail
            .as_deref()
            .is_none_or(|d| !d.contains("이 버전이 모르는 값") && !d.contains("0 ms"))),
        "{details:?}"
    );
    h.finish();
}
