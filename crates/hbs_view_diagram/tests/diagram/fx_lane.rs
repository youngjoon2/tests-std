//! Package FX-LANE: the timeline's marks stand on one axis by their plan lengths (FR-UXA-14).

use super::{frame, literal, open, publish, simple, snapshot};
use gpui::TestAppContext;
use hbs_plan::{
    Length, LengthUnknown, MarkMode, ProjectedAction, ProjectedKind, ProjectedMark,
    ProjectedWindow, SlotId, SourceMap, WindowAnchor,
};
use hbs_schema::{
    Nanos,
    fixtures::{digest, name, step},
};
use hbs_ui::lane::{Axis, LaneShape, Scale};
use hbs_view_diagram::{MarkKind, MarkRecord};
use hbs_workspace::DocumentSnapshot;

const MS: u64 = 1_000_000;
const S: u64 = 1_000_000_000;

fn at(s: &DocumentSnapshot, i: usize) -> SourceMap {
    let line = &s.text.lines()[i - 1];
    SourceMap {
        file: 0,
        line: line.id,
        range: line.content,
    }
}

fn window(
    s: &DocumentSnapshot,
    i: usize,
    anchor: WindowAnchor,
    delay: Option<Length>,
    length: Length,
    marks: Vec<ProjectedMark>,
) -> ProjectedWindow {
    ProjectedWindow {
        step: step(&digest('a'), i as u32, &[]),
        source: at(s, i),
        anchor,
        delay,
        length,
        full: false,
        marks,
    }
}

fn observer(s: &DocumentSnapshot, i: usize, mode: MarkMode) -> ProjectedMark {
    ProjectedMark {
        step: step(&digest('a'), i as u32, &[]),
        source: at(s, i),
        mode,
    }
}

fn known(nanos: u64) -> Length {
    Length::Known(Nanos(nanos))
}

/// The mark of `kind` on line `i`.
fn mark(marks: &[MarkRecord], s: &DocumentSnapshot, i: usize, kind: MarkKind) -> MarkRecord {
    marks
        .iter()
        .find(|m| m.source.line == s.text.lines()[i - 1].id && m.kind == kind)
        .cloned()
        .unwrap_or_else(|| panic!("no {kind:?} on line {i}"))
}

/// AC 2 (FR-UXA-14): a 1 ms window and a 10 s window are bars of other widths on one axis. The
/// span is 10 000 times the shortest length, past the proportional ratio 50, so the axis is
/// logarithmic: 1 ms ends at `ln 2 / ln 10001` = 0.0753 of the track (place 753), 10 s at the
/// end. Their lengths stay in their labels. Before FX-LANE both bars were drawn the same fixed
/// width (`space * 16`) and the marks had no place on an axis.
#[gpui::test]
fn a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let block = |i, length| {
        literal(
            &s,
            i,
            ProjectedKind::Window(window(
                &s,
                i,
                WindowAnchor::Block,
                None,
                known(length),
                vec![],
            )),
        )
    };
    publish(&mut h, simple(vec![block(2, MS), block(3, 10 * S)]));
    let f = frame(&mut h);
    let axis = f.axis.unwrap_or_else(|| panic!("no axis"));
    assert_eq!(axis, Axis::new([0, MS, 0, 10 * S], false));
    assert_eq!((axis.scale(), axis.span()), (Scale::Logarithmic, 10 * S));
    assert_eq!(
        f.axis_caption.as_deref(),
        Some("계획 · 상대 · 로그 축 · 기준 ━ 10 s")
    );
    for (left, right) in [
        ("diagram-chain-cell-0", "diagram-track-cell-0"),
        ("diagram-chain-cell-1", "diagram-track-cell-1"),
    ] {
        let chain = h.cx.debug_bounds(left).unwrap();
        let track = h.cx.debug_bounds(right).unwrap();
        assert!(track.origin.x >= chain.origin.x + chain.size.width);
        assert!(
            chain.origin.y >= track.origin.y && chain.origin.y < track.origin.y + track.size.height
        );
    }
    assert!(h.cx.debug_bounds("diagram-selected").is_some());
    let marks = f.timeline.unwrap_or_default();
    let short = mark(&marks, &s, 2, MarkKind::WindowBar);
    let long = mark(&marks, &s, 3, MarkKind::WindowBar);
    assert_eq!(
        short.shape,
        Some(LaneShape {
            origin: 0,
            start: 0,
            end: 753,
            lead: false
        })
    );
    assert_eq!(
        long.shape,
        Some(LaneShape {
            origin: 0,
            start: 0,
            end: 10_000,
            lead: false
        })
    );
    assert!(short.label.contains("길이 1 ms"), "{}", short.label);
    assert!(long.label.contains("길이 10 s"), "{}", long.label);
    assert!(
        h.cx.debug_bounds("text:계획 · 상대 · 로그 축 · 기준 ━ 10 s")
            .is_some()
    );
}

/// The rest of the timeline on the same axis, proportional (3 s against a shortest 100 ms): a
/// window under an action without a delay starts at the sending in the hatched lead and its
/// `always` band stands over it; the delayed window's delay mark ends at its start mark at
/// 200 ms and its bar ends at 1 s; the hold `for 100 ms` and `wait 1 s` count from the origin. A
/// window whose length a name gives has no place: no length is drawn for it. Catches marks of
/// one document placed on axes of their own, a band drawn over the whole track, and an unknown
/// length drawn as a length.
#[gpui::test]
fn every_known_length_of_a_document_stands_on_its_one_axis(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let action = literal(
        &s,
        2,
        ProjectedKind::Action(ProjectedAction {
            role: name("main"),
            vendor: None,
            verb: name("on"),
            length: Length::Unknown(LengthUnknown::Action),
            windows: vec![
                window(
                    &s,
                    3,
                    WindowAnchor::Action,
                    None,
                    known(3 * S),
                    vec![observer(&s, 4, MarkMode::Always)],
                ),
                window(
                    &s,
                    5,
                    WindowAnchor::Action,
                    Some(known(200 * MS)),
                    known(S),
                    vec![observer(
                        &s,
                        6,
                        MarkMode::Expect {
                            hold: Some(known(100 * MS)),
                        },
                    )],
                ),
                window(
                    &s,
                    7,
                    WindowAnchor::Action,
                    None,
                    Length::Unknown(LengthUnknown::Slot(SlotId(1))),
                    vec![],
                ),
            ],
        }),
    );
    let wait = literal(&s, 8, ProjectedKind::Wait { length: known(S) });
    publish(&mut h, simple(vec![action, wait]));
    let f = frame(&mut h);
    let axis = f.axis.unwrap_or_else(|| panic!("no axis"));
    assert_eq!(
        (axis.scale(), axis.span(), axis.origin()),
        (Scale::Proportional, 3 * S, 1_500)
    );
    assert_eq!(
        f.axis_caption.as_deref(),
        Some("계획 · 상대 · 비례 축 · 기준 ━ 3 s · 빗금: 지령부터 응답까지, 모름(장비 동작)")
    );
    let marks = f.timeline.unwrap_or_default();
    let shape = |i, kind| mark(&marks, &s, i, kind).shape;
    let sent = Some(LaneShape {
        origin: 1_500,
        start: 0,
        end: 10_000,
        lead: true,
    });
    assert_eq!(shape(3, MarkKind::WindowBar), sent);
    assert_eq!(shape(4, MarkKind::AlwaysBand), sent);
    // 1500 + 8500 * k, rounded: k = 0.2 / 3, 1 / 3, 0.1 / 3.
    assert_eq!(
        shape(5, MarkKind::Delay),
        Some(LaneShape {
            origin: 1_500,
            start: 2_067,
            end: 2_067,
            lead: false
        })
    );
    assert_eq!(
        shape(5, MarkKind::WindowBar),
        Some(LaneShape {
            origin: 1_500,
            start: 2_067,
            end: 4_333,
            lead: false
        })
    );
    assert_eq!(
        shape(6, MarkKind::HoldMark),
        Some(LaneShape {
            origin: 1_500,
            start: 1_500,
            end: 1_783,
            lead: false
        })
    );
    assert_eq!(
        shape(8, MarkKind::WaitGap),
        Some(LaneShape {
            origin: 1_500,
            start: 1_500,
            end: 4_333,
            lead: false
        })
    );
    let unknown = mark(&marks, &s, 7, MarkKind::WindowBar);
    assert_eq!(unknown.shape, None);
    assert!(unknown.label.contains("모름(슬롯 1)"), "{}", unknown.label);
    assert_eq!(shape(2, MarkKind::ActionTick), None);
}

#[gpui::test]
fn conditional_wait_draws_its_timeout_without_a_known_completion(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    publish(
        &mut h,
        simple(vec![literal(
            &s,
            2,
            ProjectedKind::WaitUntil {
                length: Length::Unknown(LengthUnknown::Until),
                timeout: known(2 * S),
            },
        )]),
    );
    let record = frame(&mut h);
    let stop = mark(
        record.timeline.as_deref().unwrap(),
        &s,
        2,
        MarkKind::WaitGap,
    );
    assert_eq!(stop.timeout_end, Some(hbs_ui::lane::TRACK));
    assert!(stop.shape.is_none());
    assert_eq!(record.axis.unwrap().span(), 2 * S);
}
