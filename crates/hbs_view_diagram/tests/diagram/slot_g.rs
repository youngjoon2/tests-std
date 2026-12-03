//! Package SLOT-G (ADR 0067; design 6.10 「다이어그램」, `hbs_view_diagram.md` 「SLOT-G」): a step's
//! slot is its `slot` line's row with the nominal bar [S, S + W] on the timeline's one axis (the
//! plan's, `명목`), the grid's link when it follows the slot before it, the lines of an ordered
//! expectation inside its span by their places (`k번째 사건`) and an end read at its end
//! (`끝 읽기`). The projection is by hand; nothing here is a measurement.

use super::{frame, literal, open, publish, simple, snapshot};
use gpui::TestAppContext;
use hbs_plan::step_slot::PlannedAnchor;
use hbs_plan::{
    Length, LengthUnknown, MarkMode, ProjectedAction, ProjectedKind, ProjectedMark, ProjectedSlot,
    ProjectedWindow, SourceMap, WindowAnchor,
};
use hbs_schema::{
    Nanos,
    fixtures::{digest, name, step},
};
use hbs_ui::lane::{LaneShape, TRACK};
use hbs_view_diagram::{MarkKind, MarkRecord, PlanAnchor, PlanInterval, SlotMark};
use hbs_workspace::DocumentSnapshot;

const MS: u64 = 1_000_000;

fn at(s: &DocumentSnapshot, i: usize) -> SourceMap {
    let line = &s.text.lines()[i - 1];
    SourceMap {
        file: 0,
        line: line.id,
        range: line.content,
    }
}

fn observer(s: &DocumentSnapshot, i: usize, mode: MarkMode) -> ProjectedMark {
    ProjectedMark {
        step: step(&digest('a'), i as u32, &[]),
        source: at(s, i),
        mode,
    }
}

/// The marks of line `i`.
fn on(marks: &[MarkRecord], s: &DocumentSnapshot, i: usize) -> Vec<MarkRecord> {
    let line = s.text.lines()[i - 1].id;
    marks
        .iter()
        .filter(|m| m.source.line == line)
        .cloned()
        .collect()
}

/// Criterion 2: a 10 ms slot on the grid with two lines of an ordered expectation, an end read
/// and an action, beside a 3 ms window of a block place. The slot's line has its chain row and
/// the slot's bar from 0 to 10 ms on the axis the window shares (proportional, span 10 ms), with
/// the anchor `슬롯 시작`, the nominal word and the grid; the ordered lines stand inside the slot's
/// span by their places; the end read is a mark at the bar's end. Catches a slot step drawn as a
/// plain step (no slot row, no bar, the slot's lines missing: SLOT-N1 drew no line under a
/// `slot`), the span drawn from another anchor or left off the axis, the grid's link missing,
/// the ordered lines without their places, and an end read drawn over the whole span.
#[gpui::test]
fn a_slot_is_a_nominal_bar_with_its_lines_on_the_axis(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let slot = ProjectedSlot {
        source: at(&s, 3),
        length: Length::Known(Nanos(10 * MS)),
        anchor: PlannedAnchor::Grid,
        from: Length::Known(Nanos(10 * MS)),
        marks: vec![
            observer(&s, 4, MarkMode::Ordered { ordinal: 1 }),
            observer(&s, 5, MarkMode::Ordered { ordinal: 2 }),
            observer(&s, 6, MarkMode::EndRead),
        ],
    };
    let send = literal(
        &s,
        7,
        ProjectedKind::Action(ProjectedAction {
            role: name("bus"),
            vendor: None,
            verb: name("send"),
            length: Length::Unknown(LengthUnknown::Action),
            windows: vec![],
        }),
    );
    let card = literal(
        &s,
        2,
        ProjectedKind::Step {
            title: Some("One".into()),
            slot: Some(slot),
            parts: vec![send],
        },
    );
    let window = literal(
        &s,
        8,
        ProjectedKind::Window(ProjectedWindow {
            step: step(&digest('a'), 8, &[]),
            source: at(&s, 8),
            anchor: WindowAnchor::Block,
            delay: None,
            length: Length::Known(Nanos(3 * MS)),
            full: false,
            marks: vec![],
        }),
    );
    publish(&mut h, simple(vec![card, window]));
    let f = frame(&mut h);
    let axis = f.axis.unwrap_or_else(|| panic!("no axis"));
    assert_eq!(axis.span(), 10 * MS);
    let chain = f.chain.unwrap_or_default();
    let row = chain
        .iter()
        .position(|row| row.source.line == s.text.lines()[2].id)
        .unwrap_or_else(|| panic!("no row of the slot line: {chain:?}"));
    let step_row = chain
        .iter()
        .position(|row| row.source.line == s.text.lines()[1].id)
        .unwrap_or_else(|| panic!("no row of the step"));
    assert_eq!(chain[row].depth, chain[step_row].depth + 1);
    assert_eq!(chain[row].step.as_ref().map(|step| step.line), Some(3));
    let marks = f.timeline.unwrap_or_default();
    let full = LaneShape {
        origin: 0,
        start: 0,
        end: TRACK,
        lead: false,
    };
    let bar = on(&marks, &s, 3);
    assert_eq!(bar.len(), 1, "{bar:?}");
    assert_eq!(bar[0].kind, MarkKind::SlotBar);
    assert_eq!(bar[0].slot, Some(SlotMark::Nominal { grid: true }));
    assert_eq!(bar[0].shape, Some(full));
    assert_eq!(
        bar[0].interval,
        Some(PlanInterval {
            anchor: PlanAnchor::SlotStart,
            length: Length::Known(Nanos(10 * MS)),
            delay: None,
            full: false,
        })
    );
    assert_eq!(
        bar[0].label.as_ref(),
        "슬롯 · 명목 · 계획 · 상대 · 기준 슬롯 시작 · 길이 10 ms · 격자"
    );
    for (i, k) in [(4, 1), (5, 2)] {
        let ordered = on(&marks, &s, i);
        assert_eq!(ordered.len(), 1, "{ordered:?}");
        assert_eq!(ordered[0].kind, MarkKind::InsideWindow);
        assert_eq!(ordered[0].slot, Some(SlotMark::Ordered(k)));
        assert_eq!(ordered[0].shape, Some(full));
        assert_eq!(ordered[0].label.as_ref(), format!("창 안 · {k}번째 사건"));
    }
    let end = on(&marks, &s, 6);
    assert_eq!(end.len(), 1, "{end:?}");
    assert_eq!(end[0].slot, Some(SlotMark::EndRead));
    assert_eq!(
        end[0].shape,
        Some(LaneShape {
            origin: 0,
            start: TRACK,
            end: TRACK,
            lead: false,
        })
    );
    assert_eq!(end[0].label.as_ref(), "끝 읽기");
    // The 3 ms window shares the axis: 3/10 of the track.
    let block = on(&marks, &s, 8);
    assert_eq!(block[0].shape.map(|shape| shape.end), Some(TRACK * 3 / 10));
    // A slot whose length a name gives: its row and words, no bar on the axis.
    let unknown = ProjectedSlot {
        source: at(&s, 3),
        length: Length::Unknown(LengthUnknown::Slot(hbs_plan::SlotId(1))),
        anchor: PlannedAnchor::Start,
        from: Length::Known(Nanos(0)),
        marks: vec![observer(&s, 6, MarkMode::EndRead)],
    };
    publish(
        &mut h,
        simple(vec![literal(
            &s,
            2,
            ProjectedKind::Step {
                title: None,
                slot: Some(unknown),
                parts: vec![],
            },
        )]),
    );
    let f = frame(&mut h);
    assert_eq!(f.axis, None);
    let marks = f.timeline.unwrap_or_default();
    let bar = on(&marks, &s, 3);
    assert_eq!(bar[0].shape, None);
    assert_eq!(bar[0].slot, Some(SlotMark::Nominal { grid: false }));
    assert!(
        bar[0].label.contains("길이 모름(슬롯 1)") && !bar[0].label.contains("격자"),
        "{}",
        bar[0].label
    );
    assert_eq!(on(&marks, &s, 6)[0].shape, None);
}
