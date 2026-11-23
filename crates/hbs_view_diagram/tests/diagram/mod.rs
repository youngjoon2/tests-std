use crate::support::Harness;
use gpui::TestAppContext;
use hbs_plan::{
    Count, Lane, Length, Projected, ProjectedKind, ProjectedStart, Projection, SlotId, SourceMap,
};
use hbs_schema::{
    Nanos,
    fixtures::{digest, name, step},
};
use hbs_view_diagram::{
    DiagramFrame, DiagramServices, DiagramView, MarkKind, PlanAnchor, create_diagram,
};
use hbs_workspace::{
    DocumentSnapshot, NavigatorEvent, Now, SelectionSnapshot, fixtures::projection as hand,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

fn open(cx: &mut TestAppContext) -> Harness<DiagramView> {
    Harness::open(cx, &["tests/suite.hbt"], |id, s, a, w, c| {
        create_diagram(
            id,
            DiagramServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    })
}
fn snapshot(h: &mut Harness<DiagramView>) -> Arc<DocumentSnapshot> {
    let id = h.ids[0];
    h.update(|v, _, cx| {
        v.services()
            .documents()
            .read(cx)
            .snapshot(id)
            .unwrap_or_else(|| panic!("suite"))
    })
}
fn frame(h: &mut Harness<DiagramView>) -> DiagramFrame {
    h.update(|v, _, cx| v.frame(cx))
}
fn publish(h: &mut Harness<DiagramView>, projection: Projection) {
    let a = hand::projected_analysis(&snapshot(h), projection);
    let now = Now {
        revision: a.key.revision,
        registry: a.key.registry,
        inputs: a.key.inputs,
        context: a.key.context,
    };
    assert!(
        h.update(|v, w, c| v.set_analysis(Some(a), Some(now), w, c))
            .is_ok()
    );
    h.draw();
}

#[gpui::test]
fn hand_projection_draws_single_and_delayed_windows_and_relative_holds(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    let f = frame(&mut h);
    let marks = f.timeline.unwrap_or_default();
    let timed = |i: usize, kind: MarkKind| {
        marks
            .iter()
            .find(|m| m.source.line == doc.text.lines()[i - 1].id && m.kind == kind)
            .and_then(|m| m.interval)
            .unwrap_or_else(|| panic!("missing mark {kind:?} at {i}"))
    };
    let span = timed(18, MarkKind::WindowBar);
    assert_eq!(
        (span.anchor, span.length),
        (
            PlanAnchor::Window(hbs_plan::WindowAnchor::Action),
            Length::Known(Nanos(3_000_000_000))
        )
    );
    assert_eq!(
        timed(21, MarkKind::Delay).length,
        Length::Known(Nanos(200_000_000))
    );
    assert_eq!(
        timed(21, MarkKind::WindowBar).length,
        Length::Known(Nanos(1_000_000_000))
    );
    assert_eq!(
        timed(22, MarkKind::HoldMark).anchor,
        PlanAnchor::ConditionStart
    );
    assert_eq!(
        timed(25, MarkKind::WindowBar).anchor,
        PlanAnchor::Window(hbs_plan::WindowAnchor::Block)
    );
    for (line, kind) in [
        (17, MarkKind::ActionTick),
        (23, MarkKind::NeverHatch),
        (26, MarkKind::AlwaysBand),
    ] {
        assert!(
            marks
                .iter()
                .any(|m| m.source.line == doc.text.lines()[line - 1].id && m.kind == kind)
        );
    }
    assert!(
        marks
            .iter()
            .filter_map(|m| m.interval)
            .all(|s| (s.position(), s.clock()) == ("계획", "상대"))
    );
    assert!((1..100).contains(&f.rows_built.unwrap_or_default()));
}
fn literal(s: &DocumentSnapshot, i: usize, kind: ProjectedKind) -> Projected {
    let line = &s.text.lines()[i - 1];
    Projected {
        source: SourceMap {
            file: 0,
            line: line.id,
            range: line.content,
        },
        step: step(&digest('a'), i as u32, &[]),
        kind,
    }
}
fn simple(body: Vec<Projected>) -> Projection {
    Projection {
        file: 0,
        setup: body,
        tests: Vec::new(),
        teardown: Vec::new(),
    }
}
#[gpui::test]
fn million_repeats_and_overlapping_lanes_keep_source_occurrences(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let end_a = literal(&s, 6, ProjectedKind::Stop { slot: SlotId(2) });
    let end_b = literal(&s, 7, ProjectedKind::Stop { slot: SlotId(3) });
    let start = |i, n, end| {
        literal(
            &s,
            i,
            ProjectedKind::Start(ProjectedStart {
                role: name("bus"),
                stream: name("log"),
                slot: SlotId(n),
                lane: Lane::Stopped(end),
                windows: Vec::new(),
            }),
        )
    };
    let repeat = literal(
        &s,
        3,
        ProjectedKind::Repeat {
            count: Count::Known(1_000_000),
            parts: vec![literal(
                &s,
                4,
                ProjectedKind::Wait {
                    length: Length::Known(Nanos(51)),
                },
            )],
        },
    );
    publish(
        &mut h,
        simple(vec![
            start(1, 2, end_a.source),
            start(2, 3, end_b.source),
            repeat,
            end_a.clone(),
            end_b.clone(),
        ]),
    );
    let f = frame(&mut h);
    let chain = f.chain.unwrap_or_default();
    assert_eq!(chain.len(), 5);
    assert!(chain[2].label.contains("1000000"));
    assert_eq!(&*f.folded.unwrap_or_default(), &[s.text.lines()[2].id]);
    let lanes = f.timeline.unwrap_or_default();
    assert_eq!(
        lanes
            .iter()
            .filter_map(|m| m.lane.clone())
            .collect::<Vec<_>>(),
        [
            (SlotId(2), Lane::Stopped(end_a.source)),
            (SlotId(3), Lane::Stopped(end_b.source))
        ]
    );
    assert!(
        h.update(|v, w, c| v.set_folded(s.text.lines()[2].id, false, w, c))
            .is_ok()
    );
    h.draw();
    let f = frame(&mut h);
    assert_eq!(f.chain.unwrap_or_default().len(), 6);
    assert!(f.timeline.unwrap_or_default().iter().any(|m| {
        m.kind == MarkKind::WaitGap
            && m.interval
                .is_some_and(|s| s.length == Length::Known(Nanos(51)))
    }));
    assert!((1..100).contains(&f.rows_built.unwrap_or_default()));
}
#[gpui::test]
fn outside_selection_reveals_the_fold_and_self_selection_emits_once(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let mut p = hand::projection_suite();
    let main = &mut p.tests[0].body;
    let outer = main
        .iter()
        .find(|p| matches!(&p.kind, ProjectedKind::Repeat { .. }))
        .unwrap_or_else(|| panic!("hand repeat"));
    let ProjectedKind::Repeat { parts, .. } = &outer.kind else {
        panic!("repeat")
    };
    let outer_line = outer.source.line;
    let inner = parts[0].source.line;
    publish(&mut h, p);
    let nav = h.services.navigator.clone();
    let event = Rc::new(RefCell::new(Vec::new()));
    let sink = event.clone();
    let (subscription, other) = h.cx.update(|_, cx| {
        let keep = cx.subscribe(&nav, move |_, e: &NavigatorEvent, _| {
            if let NavigatorEvent::SelectionChanged(s) = e {
                sink.borrow_mut().push((s.line, s.by));
            }
        });
        let tag = nav.update(cx, |n, _| n.new_tag());
        nav.update(cx, |n, cx| {
            n.select(
                SelectionSnapshot {
                    document: s.id,
                    line: inner,
                    revision: s.revision,
                    range: None,
                    by: tag,
                },
                cx,
            )
        });
        (keep, tag)
    });
    h.draw();
    let f = frame(&mut h);
    assert_eq!(f.highlighted, Some(inner));
    assert!(!f.folded.unwrap_or_default().contains(&outer_line));
    assert_eq!(&*event.borrow(), &[(inner, other)]);
    assert!(h.update(|v, w, c| v.select_line(outer_line, w, c)).is_ok());
    h.draw();
    assert_eq!(frame(&mut h).highlighted, Some(outer_line));
    assert_eq!(event.borrow().len(), 2);
    assert_ne!(event.borrow()[1].1, other);
    drop(subscription);
}

#[gpui::test]
fn folded_call_and_for_each_expose_one_group_body_and_the_call_window(cx: &mut TestAppContext) {
    let mut h = Harness::open(cx, &["tests/s3_cycle.hbt"], |id, s, a, w, c| {
        create_diagram(
            id,
            DiagramServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    });
    let s = snapshot(&mut h);
    let line = |n: usize| s.text.lines()[n - 1].id;
    publish(&mut h, hand::projection_s3_cycle());
    let initial = frame(&mut h);
    assert_eq!(&*initial.folded.unwrap_or_default(), &[line(22)]);
    let for_each = initial.chain.unwrap_or_default();
    assert!(
        for_each
            .iter()
            .any(|r| r.source.line == line(22) && r.label.contains("100 ms, 1 s, 5 s"))
    );
    assert!(
        h.update(|v, w, c| v.set_folded(line(22), false, w, c))
            .is_ok()
    );
    h.draw();
    let middle = frame(&mut h);
    assert_eq!(&*middle.folded.unwrap_or_default(), &[line(24)]);
    assert!(
        !middle
            .chain
            .unwrap_or_default()
            .iter()
            .any(|r| r.source.line == line(9))
    );
    assert!(
        h.update(|v, w, c| v.set_folded(line(24), false, w, c))
            .is_ok()
    );
    h.draw();
    let f = frame(&mut h);
    assert_eq!(
        f.chain
            .unwrap_or_default()
            .iter()
            .filter(|r| r.source.line == line(9))
            .count(),
        1
    );
    let marks = f.timeline.unwrap_or_default();
    assert!(marks.iter().any(|m| m.source.line == line(25)
        && m.kind == MarkKind::WindowBar
        && m.interval.is_some_and(|i| i.anchor
            == PlanAnchor::Window(hbs_plan::WindowAnchor::Call)
            && i.length == Length::Known(Nanos(500_000_000)))));
    assert!(marks.iter().any(|m| m.source.line == line(9)
        && m.kind == MarkKind::WaitGap
        && m.interval.is_some_and(
            |i| i.length == Length::Unknown(hbs_plan::LengthUnknown::Slot(SlotId(1)))
        )));
}
