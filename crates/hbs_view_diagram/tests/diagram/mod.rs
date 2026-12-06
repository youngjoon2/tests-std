mod fx_ask2;
mod fx_lane;
mod language_change;
mod slot_g;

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
fn selected_source_line_and_legend_show_timing_without_assigning_an_unknown_length(
    cx: &mut TestAppContext,
) {
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    h.update(|v, w, cx| v.select_line(doc.text.lines()[20].id, w, cx))
        .unwrap();
    h.draw();
    let title = h.cx.debug_bounds("text:선택한 줄").unwrap();
    let position = h.cx.debug_bounds("section-hint-21줄").unwrap();
    let legend = h.cx.debug_bounds("diagram-legend").unwrap();
    let unknown = h.cx.debug_bounds("diagram-legend-unknown").unwrap();
    let wait = h.cx.debug_bounds("diagram-legend-wait").unwrap();
    assert!(
        title.right() < position.left()
            && (title.center().y - position.center().y).abs() < gpui::px(2.)
    );
    assert!(legend.contains(&unknown.center()) && legend.contains(&wait.center()));
    h.cx.update(|w, _| {
        for (bounds, token) in [
            (unknown, hbs_ui::theme::Token::TextMuted),
            (wait, hbs_ui::theme::Token::Warning),
        ] {
            assert!(
                w.painted_quads()
                    .iter()
                    .any(|quad| quad.bounds == bounds.scale(w.scale_factor())
                        && quad.border_style == gpui::BorderStyle::Dashed
                        && quad.border_color == hbs_ui::theme::Theme::Dark.color(token)),
                "{bounds:?}"
            );
        }
    });
}

/// Package FU3-PLAN (P2, P3): Selected draws a mark's words in the plan's chunks (the delayed
/// window's `응답 뒤 200 ms부터 1 s까지` and `모름(장비 동작)` whole), the words are the plan's
/// window words that the steps view's Details also shows, and the legend's hatching says the
/// same `지령부터 응답까지, 모름(장비 동작)`. The head's words are the axis's and then the
/// hatching's. Catches a label cut at its spaces again, a bar's words that leave out the delay,
/// and a legend of other words than the windows'.
#[gpui::test]
fn selected_marks_and_the_legend_draw_the_plan_s_window_words(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    h.update(|v, w, cx| v.select_line(doc.text.lines()[20].id, w, cx))
        .unwrap();
    h.draw();
    let f = frame(&mut h);
    let bar = f
        .timeline
        .unwrap_or_default()
        .iter()
        .find(|m| m.kind == MarkKind::WindowBar && m.source.line == doc.text.lines()[20].id)
        .cloned()
        .unwrap_or_else(|| panic!("the delayed window's bar"));
    let interval = bar.interval.unwrap_or_else(|| panic!("the bar's interval"));
    let hbs_view_diagram::PlanAnchor::Window(anchor) = interval.anchor else {
        panic!("a window's anchor")
    };
    let words = hbs_plan::words::window(
        anchor,
        interval.delay,
        interval.length,
        interval.full,
        hbs_schema::language::Language::Korean,
    );
    assert_eq!(bar.label.as_ref(), format!("창 · {}", words.text()));
    assert!(words.text().contains("응답 뒤 200 ms부터 1 s까지"));
    for chunk in ["200 ms부터", "1 s까지 ·", "모름(장비 동작)"] {
        let selector = Box::leak(format!("text:{chunk}").into_boxed_str());
        assert!(h.cx.debug_bounds(selector).is_some(), "{chunk}");
    }
    assert!(
        h.cx.debug_bounds("text:지령부터 응답까지, 모름(장비 동작)")
            .is_some()
    );
    let head = f.axis_caption.unwrap_or_else(|| panic!("the axis words"));
    assert!(
        head.ends_with("빗금: 지령부터 응답까지, 모름(장비 동작)"),
        "{head}"
    );
}

/// J87 (B-F2 of the independent review of FU3): in a narrow diagram the whole words of a
/// Selected mark and of the head's line are their tooltips, the state and its reason whole, so
/// a chunk wider than its column that ends in an ellipsis is read in full. Before, neither had a
/// tooltip.
#[gpui::test]
fn the_selected_words_and_the_head_keep_their_whole_line_in_a_tooltip(cx: &mut TestAppContext) {
    use gpui::{Modifiers, px, size};
    let mut h = open(cx);
    h.cx.simulate_resize(size(px(520.), px(600.)));
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    h.update(|v, w, cx| v.select_line(doc.text.lines()[20].id, w, cx))
        .unwrap();
    h.draw();
    let f = frame(&mut h);
    let bar = f
        .timeline
        .unwrap_or_default()
        .iter()
        .find(|m| m.kind == MarkKind::WindowBar && m.source.line == doc.text.lines()[20].id)
        .cloned()
        .unwrap_or_else(|| panic!("the delayed window's bar"));
    let head = f.axis_caption.unwrap_or_else(|| panic!("the axis words"));
    let mark: &'static str = Box::leak(format!("text:{}", bar.label).into_boxed_str());
    let line: &'static str = Box::leak(format!("text:{head}").into_boxed_str());
    // A chunk of the bar's words alone ("1 s까지 ·" is not in the delay's words), and the head.
    let chunk =
        h.cx.debug_bounds("text:1 s까지 ·")
            .expect("a chunk of the bar");
    let band =
        h.cx.debug_bounds("diagram-caption")
            .expect("the head's words");
    for (point, whole) in [(chunk.center(), mark), (band.center(), line)] {
        h.cx.simulate_mouse_move(point, None, Modifiers::none());
        h.draw();
        h.cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        h.draw();
        let tooltip = h.cx.debug_bounds("tooltip").expect("a tooltip");
        let words = h.cx.debug_bounds(whole).expect("the whole words");
        assert!(
            tooltip.contains(&words.center()),
            "{whole}: {tooltip:?} does not hold {words:?}"
        );
        h.cx.simulate_mouse_move(gpui::point(px(1.), px(599.)), None, Modifiers::none());
        h.draw();
    }
}

#[gpui::test]
fn scrolling_the_narrow_information_pane_reveals_the_last_legend_item(cx: &mut TestAppContext) {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point, px, size};

    let mut h = open(cx);
    h.cx.simulate_resize(size(px(520.), px(345.)));
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    h.update(|view, w, cx| view.select_line(doc.text.lines()[20].id, w, cx))
        .unwrap();
    h.draw();
    let viewport = h.cx.debug_bounds("diagram-information").unwrap();
    let last = h.cx.debug_bounds("diagram-legend-unknown").unwrap();
    assert!(
        last.bottom() > viewport.bottom(),
        "{last:?} in {viewport:?}"
    );
    h.cx.simulate_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-600.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::default(),
    });
    h.draw();
    let last = h.cx.debug_bounds("diagram-legend-unknown").unwrap();
    assert!(
        viewport.contains(&last.center()),
        "{last:?} in {viewport:?}"
    );
}

#[gpui::test]
fn hand_projection_draws_single_and_delayed_windows_and_relative_holds(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    publish(&mut h, hand::projection_suite());
    let f = frame(&mut h);
    let chain = f.chain.as_deref().unwrap_or_default();
    assert!(
        chain
            .iter()
            .any(|r| r.label.contains("계획 · 건너뜀(해당 없음)")
                && r.icon == Some(hbs_ui::icons::Icon::Info))
    );
    let marks = f.timeline.unwrap_or_default();
    let delay = marks
        .iter()
        .find(|m| m.kind == MarkKind::Delay && m.source.line == doc.text.lines()[20].id)
        .unwrap_or_else(|| panic!("delay"));
    // P3 of package FU3-PLAN: the delay and the end of a window under an action count from the
    // response, and the time from the command to the response is not known to the plan; the
    // bar's words are the window's from its line, as in the steps view.
    assert!(
        delay
            .label
            .contains("계획 · 상대 · 기준 동작 지령 · 응답 뒤 200 ms까지"),
        "{}",
        delay.label
    );
    assert!(delay.label.contains("지령부터 응답까지, 모름(장비 동작)"));
    let bar = marks
        .iter()
        .find(|m| m.kind == MarkKind::WindowBar && m.source.line == doc.text.lines()[20].id)
        .unwrap_or_else(|| panic!("bar"));
    assert!(
        bar.label.contains(
            "창 · 계획 · 상대 · 기준 동작 지령 · 응답 뒤 200 ms부터 1 s까지 · 지령부터 응답까지, 모름(장비 동작)"
        ),
        "{}",
        bar.label
    );
    let hold = marks
        .iter()
        .find(|m| m.kind == MarkKind::HoldMark && m.source.line == doc.text.lines()[21].id)
        .unwrap_or_else(|| panic!("hold"));
    assert!(hold.label.contains("계획 · 상대 · 기준 조건 성립"));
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
    assert!(marks.iter().filter_map(|m| m.interval).all(|s| (
        s.position(hbs_ui::UiLanguage::Korean),
        s.clock(hbs_ui::UiLanguage::Korean),
        s.position(hbs_ui::UiLanguage::English),
        s.clock(hbs_ui::UiLanguage::English)
    ) == (
        "계획", "상대", "Plan", "Relative"
    )));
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
    let bars = lanes
        .iter()
        .filter(|m| m.kind == MarkKind::ResourceLane)
        .collect::<Vec<_>>();
    assert_eq!(
        bars.iter().map(|m| m.lane_span).collect::<Vec<_>>(),
        [Some((0, 4)), Some((1, 5))]
    );
    assert!(
        bars[0]
            .label
            .contains("계획 · 상대 · 기준 동작 지령 (start)")
            && bars[0].label.contains("stop · 파일 0 · 6줄")
    );
    for bar in &bars {
        assert!(bar.label.starts_with("start부터 stop까지의 자원 · "));
        assert!(!bar.label.contains('`'));
    }
    assert!(bars[1].label.contains("stop · 파일 0 · 7줄"));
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
/// BB3-UI F6: a `repeat` whose count a slot gives says the count's unknown in the plan's words
/// (`hbs_plan::words::slot_unknown`), and the head's position word is the plan's. Catches the
/// diagram's own `Repeat count unknown (slot n)` with its lower-case fixed word, and a head word
/// written apart from the plan's.
#[gpui::test]
fn a_slot_count_says_its_unknown_in_the_plan_s_words(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let repeat = literal(
        &s,
        3,
        ProjectedKind::Repeat {
            count: Count::Slot(SlotId(3)),
            parts: vec![literal(
                &s,
                4,
                ProjectedKind::Wait {
                    length: Length::Known(Nanos(51)),
                },
            )],
        },
    );
    publish(&mut h, simple(vec![repeat]));
    let chain = frame(&mut h).chain.unwrap_or_default();
    let words = hbs_plan::words::slot_unknown(SlotId(3), hbs_schema::language::Language::Korean);
    assert_eq!(words, "모름(슬롯 3)");
    assert!(
        chain[0].label.ends_with(&format!(" · 반복 횟수 {words}")),
        "{}",
        chain[0].label
    );
    let plan = hbs_plan::words::POSITION.text(hbs_schema::language::Language::Korean);
    assert!(
        h.cx.debug_bounds(Box::leak(hbs_ui::text_selector(plan).into_boxed_str()))
            .is_some()
    );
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
    let view = h.view.clone();
    h.cx.update(|w, cx| gpui::Focusable::focus_handle(view.read(cx), cx).focus(w, cx));
    h.cx.simulate_keystrokes("right");
    h.draw();
    assert_eq!(frame(&mut h).highlighted, Some(inner));
    h.cx.simulate_keystrokes("left");
    h.draw();
    assert_eq!(frame(&mut h).highlighted, Some(outer_line));
    let shown = frame(&mut h).chain.unwrap_or_default();
    let missing = s
        .text
        .lines()
        .iter()
        .find(|line| !shown.iter().any(|r| r.source.line == line.id))
        .unwrap_or_else(|| panic!("a non-plan line"))
        .id;
    h.cx.update(|_, cx| {
        nav.update(cx, |n, cx| {
            n.select(
                SelectionSnapshot {
                    document: s.id,
                    revision: s.revision,
                    line: missing,
                    range: None,
                    by: other,
                },
                cx,
            )
        })
    });
    h.draw();
    let after = frame(&mut h);
    assert!(after.highlighted.is_none() && !after.painted.iter().any(|row| row.selected));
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

#[gpui::test]
fn new_key_and_old_geometry_are_never_published_together(cx: &mut TestAppContext) {
    use hbs_ui::icons::Icon;
    use hbs_workspace::{DerivedState, LayerReason, LayerState};
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    let shape = |ns| {
        simple(vec![literal(
            &doc,
            2,
            ProjectedKind::Wait {
                length: Length::Known(Nanos(ns)),
            },
        )])
    };
    publish(&mut h, shape(1_000_000_000));
    let mut answer = (*hand::projected_analysis(&doc, shape(5_000_000_000))).clone();
    answer.key.inputs += 1;
    let key = answer.key;
    let now = Now {
        revision: key.revision,
        registry: key.registry,
        inputs: key.inputs,
        context: key.context,
    };
    h.update(|v, w, c| v.set_analysis(Some(Arc::new(answer.clone())), Some(now), w, c))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pending = frame(&mut h);
    assert_eq!(
        (
            pending.state,
            pending.message.as_deref(),
            pending.message_icon
        ),
        (DerivedState::Searching, Some("찾는 중"), Icon::Search)
    );
    assert!(pending.key.is_none() && pending.timeline.is_none());
    h.draw();
    assert!(h.cx.debug_bounds("status:circle-check.svg:현재").is_none());
    let next = frame(&mut h);
    assert_eq!(
        (
            next.key,
            next.state,
            next.message.as_deref(),
            next.message_icon
        ),
        (
            Some(key),
            DerivedState::Current,
            Some("현재"),
            Icon::Success
        )
    );
    assert_eq!(
        &*next.timeline.unwrap_or_default()[0].label,
        "대기 · 계획 · 상대 · 기준 앞 줄 끝 · 길이 5 s"
    );
    let mut newer = now;
    newer.context += 1;
    h.update(|v, w, c| v.set_analysis(Some(Arc::new(answer.clone())), Some(newer), w, c))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    assert!(h.cx.debug_bounds("status:refresh-cw.svg:낡음").is_some());
    let stale = frame(&mut h);
    assert_eq!(
        (stale.state, stale.message.as_deref(), stale.message_icon),
        (DerivedState::Stale, Some("낡음"), Icon::Refresh)
    );
    answer.projection = None;
    answer.layers[1] = LayerState::Unavailable(LayerReason::RegistryLoading);
    h.update(|v, w, c| v.set_analysis(Some(Arc::new(answer)), Some(now), w, c))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    assert!(
        h.cx.debug_bounds("status:triangle-alert.svg:쓸 수 없음(레지스트리를 읽는 중)")
            .is_some()
    );
    let unavailable = frame(&mut h);
    assert_eq!(
        unavailable.message.as_deref(),
        Some("쓸 수 없음(레지스트리를 읽는 중)")
    );
    assert_eq!(unavailable.message_icon, Icon::Warning);
    assert!(
        matches!(unavailable.state, DerivedState::Unavailable(_)) && unavailable.chain.is_none()
    );
}
#[gpui::test]
fn real_unbound_projection_keeps_unresolved_verbs_and_profile_values_in_source_order(
    cx: &mut TestAppContext,
) {
    use hbs_text::{ByteRange, Patch};
    use hbs_workspace::{DerivedState, EditMerge};
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    let replacement = "uses supply main\n\ntest Example\n  wait 1 s\n  main.boost voltage=12V\n  main.set voltage=$dut.rail.vbat.nominal limit=2A\n  wait 5 s\n";
    let docs = h.services.documents.clone();
    h.cx.update(|_, cx| {
        docs.update(cx, |d, cx| {
            d.edit(
                doc.id,
                doc.revision,
                &[Patch {
                    range: ByteRange {
                        start: 0,
                        end: doc.text.as_bytes().len(),
                    },
                    text: replacement.into(),
                }],
                EditMerge::NewStep,
                cx,
            )
        })
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    assert!(
        h.cx.debug_bounds(
            "status:triangle-alert.svg:DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)"
        )
        .is_some()
    );
    let f = frame(&mut h);
    assert_eq!(f.state, DerivedState::Current);
    assert_eq!(
        f.dut_layer.as_deref(),
        Some("DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)")
    );
    let chain = f.chain.unwrap_or_default();
    let labels = chain.iter().map(|r| r.label.as_ref()).collect::<Vec<_>>();
    let offset = labels
        .iter()
        .position(|l| *l == "wait 1 s")
        .unwrap_or_else(|| panic!("{labels:?}"));
    assert_eq!(
        &labels[offset..=offset + 3],
        [
            "wait 1 s",
            "main.boost voltage=12V",
            "main.set voltage=$dut.rail.vbat.nominal limit=2A",
            "wait 5 s"
        ]
    );
    for row in &chain[offset + 1..offset + 3] {
        assert_eq!(row.detail.as_deref(), Some("풀리지 않음"));
        assert_eq!(row.icon, Some(hbs_ui::icons::Icon::Error));
        assert!(row.step.is_none());
        assert!(
            f.painted
                .iter()
                .any(|p| p.label.as_deref() == Some(row.label.as_ref())
                    && p.detail == row.detail
                    && p.icon == row.icon)
        );
    }
}
#[gpui::test]
fn long_projected_chain_materializes_only_visible_rows(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let s = snapshot(&mut h);
    let action = literal(
        &s,
        2,
        ProjectedKind::Wait {
            length: Length::Known(Nanos(200_000_000)),
        },
    );
    publish(&mut h, simple(vec![action; 10_000]));
    let f = frame(&mut h);
    assert_eq!(f.chain.unwrap_or_default().len(), 10_000);
    assert_eq!(f.timeline.unwrap_or_default().len(), 10_000);
    assert!((1..100).contains(&f.rows_built.unwrap_or_default()));
    assert!((1..100).contains(&f.painted.len()));
    assert!(
        f.painted
            .iter()
            .all(|r| r.bounds.size.height == gpui::px(24.))
    );
}

#[gpui::test]
fn the_largest_code_line_fits_the_compact_chain_at_the_smallest_ui(cx: &mut TestAppContext) {
    use hbs_ui::metrics::FontSize;
    let mut h = Harness::open(cx, &["tests/suite.hbt"], |id, s, a, w, c| {
        a.update(c, |look, cx| {
            look.set_fonts(FontSize::new(12).unwrap(), FontSize::new(24).unwrap(), cx);
        });
        create_diagram(
            id,
            DiagramServices::new(s.documents, s.navigator, s.analysis),
            a,
            0,
            w,
            c,
        )
    });
    publish(&mut h, hand::projection_suite());
    let frame = frame(&mut h);
    let row = frame
        .painted
        .iter()
        .find(|r| r.index == 0)
        .expect("first chain row");
    let label =
        h.cx.debug_bounds("diagram-chain-cell-0")
            .expect("code cell");
    assert_eq!(row.bounds.size.height, gpui::px(25.));
    assert_eq!(label.size.height, gpui::px(24.));
    assert!(label.top() >= row.bounds.top());
    assert!(label.bottom() <= row.bounds.bottom() - gpui::px(1.));
}

#[gpui::test]
fn a_projected_line_in_another_file_keeps_its_exact_source_range(cx: &mut TestAppContext) {
    let mut h = open(cx);
    let doc = snapshot(&mut h);
    let mut external = literal(
        &doc,
        2,
        ProjectedKind::Wait {
            length: Length::Known(Nanos(500_000_000)),
        },
    );
    external.source.file = 1;
    external.source.range = hbs_text::ByteRange {
        start: 700,
        end: 712,
    };
    publish(&mut h, simple(vec![external]));
    let f = frame(&mut h);
    let foreign = f
        .chain
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.source.file == 1)
        .unwrap();
    assert!(foreign.line_label.is_none());
    assert!(
        f.painted
            .iter()
            .any(|r| r.label.as_deref() == Some("원문 · 파일 1 · 바이트 700..712"))
    );
}
