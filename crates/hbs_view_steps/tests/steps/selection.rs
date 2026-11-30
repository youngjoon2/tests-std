use super::{now, only, open, publish, wait};
use gpui::{Focusable, TestAppContext};
use hbs_view_steps::{MoveDirection, StepsEvent};
use hbs_workspace::{DerivedState, NavigatorEvent, SelectionSnapshot};
use std::cell::RefCell;
use std::rc::Rc;

#[gpui::test]
fn scrolling_the_card_rail_paints_a_card_beyond_the_initial_viewport(cx: &mut TestAppContext) {
    use gpui::{Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point, px};

    const CARDS: usize = 32;
    let text = format!("test Cards\n{}", "  wait 1 s\n".repeat(CARDS));
    let mut harness = open(cx, text.as_bytes());
    let doc = harness.snapshot();
    let parts = doc.text.lines()[1..=CARDS]
        .iter()
        .map(|line| wait(line, 1_000_000_000))
        .collect();
    publish(&mut harness, only(parts));

    let initial = harness.frame(|view, _| view.painted_slots());
    let position = initial
        .iter()
        .find(|slot| slot.index == 0)
        .unwrap()
        .bounds
        .center();
    let next = initial.iter().map(|slot| slot.index).max().unwrap() + 1;
    assert!(
        next < CARDS,
        "the fixture must extend past the painted cards"
    );
    for _ in 0..32 {
        harness.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::default(),
        });
        harness.draw();
        if harness.frame(|view, _| {
            view.painted_slots()
                .iter()
                .any(|slot| slot.index == next && slot.bounds.contains(&position))
        }) {
            harness.finish();
            return;
        }
    }
    panic!("wheel scrolling never painted card {next} at the first card's position");
}

/// C8/C9: catches accepting any of the four stale key dimensions or a first-analysis move.
#[gpui::test]
fn freshness_and_refusal_are_visible_and_never_edit(cx: &mut TestAppContext) {
    let mut harness = open(cx, b"test Example\n  wait 1 s\n  wait 2 s\n");
    let before = harness.snapshot();
    let line = before.text.lines()[1].id;
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let view = harness.view.clone();
    let subscription = harness.cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &StepsEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    assert!(
        harness
            .update(|view, window, cx| view.set_analysis(None, None, window, cx))
            .is_ok()
    );
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).state),
        DerivedState::Searching
    );
    assert!(
        harness
            .update(|view, window, cx| view.move_card(line, MoveDirection::Down, window, cx))
            .is_err()
    );
    assert_eq!(notices.borrow().len(), 1);
    assert_eq!(harness.snapshot(), before);
    let analysis = publish(
        &mut harness,
        only(vec![
            wait(&before.text.lines()[1], 1),
            wait(&before.text.lines()[2], 2),
        ]),
    );
    for dimension in 0..3 {
        let mut current = now(analysis.key);
        match dimension {
            0 => current.context += 1,
            1 => current.inputs += 1,
            _ => current.registry.as_mut().unwrap().0 += 1,
        }
        assert!(
            harness
                .update(|view, window, cx| view.set_analysis(
                    Some(analysis.clone()),
                    Some(current),
                    window,
                    cx
                ))
                .is_ok()
        );
        harness.draw();
        assert_eq!(
            harness.frame(|view, cx| view.frame(cx).state),
            DerivedState::Stale
        );
    }
    assert!(
        harness
            .update(|view, window, cx| view.set_analysis(
                Some(analysis.clone()),
                Some(now(analysis.key)),
                window,
                cx
            ))
            .is_ok()
    );
    harness.draw();
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).state),
        DerivedState::Current
    );
    let documents = harness.services.documents.clone();
    let id = harness.id;
    documents
        .update(&mut harness.cx, |d, cx| {
            d.edit(
                id,
                before.revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange { start: 0, end: 0 },
                    text: "# changed\n".into(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    let after = harness.snapshot();
    assert_ne!(before.revision, after.revision);
    assert_eq!(
        harness.frame(|v, cx| v.frame(cx).state),
        DerivedState::Stale
    );
    assert!(
        harness
            .update(|v, w, cx| v.move_card(line, MoveDirection::Down, w, cx))
            .is_err()
    );
    harness.cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(harness.snapshot(), after);
    assert!(
        harness
            .cx
            .debug_bounds("status:refresh-cw.svg:낡음")
            .is_some()
    );
    assert!(
        harness
            .cx
            .debug_bounds("status:triangle-alert.svg:쓸 수 없음(현재 텍스트 분석이 필요함)")
            .is_some()
    );
    drop(subscription);
    harness.finish();
}

/// C10/C11: catches a selection feedback loop, focus theft, hidden children and broken kit keys.
#[gpui::test]
fn foreign_selection_reveals_once_and_kit_keys_select_in_order(cx: &mut TestAppContext) {
    let mut harness = open(
        cx,
        b"test Example\n  repeat 3\n    wait 1 s\n    wait 2 s\n",
    );
    let before = harness.snapshot();
    let mut repeated = wait(&before.text.lines()[1], 0);
    repeated.kind = hbs_plan::ProjectedKind::Repeat {
        count: hbs_plan::Count::Known(3),
        parts: vec![
            wait(&before.text.lines()[2], 1),
            wait(&before.text.lines()[3], 2),
        ],
    };
    publish(&mut harness, only(vec![repeated]));
    let navigator = harness.services.navigator.clone();
    let foreign = navigator.update(&mut harness.cx, |navigator, _| navigator.new_tag());
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let subscription = harness.cx.update(|_, cx| {
        cx.subscribe(&navigator, move |_, event: &NavigatorEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    let id = harness.id;
    let focus_before = harness.cx.update(|window, cx| window.focused(cx));
    navigator.update(&mut harness.cx, |navigator, cx| {
        navigator.select(
            SelectionSnapshot {
                document: id,
                line: before.text.lines()[3].id,
                range: None,
                revision: before.revision,
                by: foreign,
            },
            cx,
        )
    });
    harness.draw();
    let frame = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.highlighted, Some(before.text.lines()[3].id));
    assert!(frame.visible.contains(&before.text.lines()[3].id));
    assert!(frame.folded.is_empty());
    assert_eq!(events.borrow().len(), 1);
    assert_eq!(
        harness.cx.update(|window, cx| window.focused(cx)),
        focus_before
    );
    let view = harness.view.clone();
    harness
        .cx
        .update(|window, cx| view.focus_handle(cx).focus(window, cx));
    harness.cx.simulate_keystrokes("home down");
    harness.draw();
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).highlighted),
        Some(before.text.lines()[2].id)
    );
    let own = harness
        .cx
        .update(|_, cx| navigator.read(cx).selection().unwrap().by);
    assert_ne!(own, foreign);
    let event_count = events.borrow().len();
    harness.draw();
    assert_eq!(events.borrow().len(), event_count);
    harness.cx.simulate_keystrokes("home left");
    harness.draw();
    assert_eq!(
        harness.frame(|view, cx| view.frame(cx).folded.as_ref().to_vec()),
        vec![before.text.lines()[1].id]
    );
    drop(subscription);
    harness.finish();
}

/// C8/C9: catches a new key labeling old cards as current, or a late preparation winning.
#[gpui::test]
fn prepared_analysis_is_published_atomically_and_only_the_latest_generation_wins(
    cx: &mut TestAppContext,
) {
    let mut harness = open(cx, b"test Example\n  wait 1 s\n");
    let snapshot = harness.snapshot();
    let first = publish(&mut harness, only(vec![wait(&snapshot.text.lines()[1], 1)]));
    for generation in [1, 2] {
        let mut analysis = (*first).clone();
        analysis.key.inputs = generation;
        analysis.projection = Some(std::sync::Arc::new(only(vec![wait(
            &snapshot.text.lines()[1],
            generation + 1,
        )])));
        let current = now(analysis.key);
        assert!(
            harness
                .update(|view, window, cx| view.set_analysis(
                    Some(std::sync::Arc::new(analysis)),
                    Some(current),
                    window,
                    cx
                ))
                .is_ok()
        );
        let pending = harness.frame(|view, cx| view.frame(cx));
        assert_eq!(pending.key, Some(first.key));
        assert_eq!(pending.state, DerivedState::Stale);
        assert_eq!(
            pending.cards[0].parts[0].kind,
            hbs_plan::ProjectedKind::Wait {
                length: hbs_plan::Length::Known(hbs_schema::Nanos(1))
            }
        );
    }
    harness.draw();
    let frame = harness.frame(|view, cx| view.frame(cx));
    assert_eq!(frame.key.unwrap().inputs, 2);
    assert_eq!(frame.state, DerivedState::Current);
    assert_eq!(
        frame.cards[0].parts[0].kind,
        hbs_plan::ProjectedKind::Wait {
            length: hbs_plan::Length::Known(hbs_schema::Nanos(3))
        }
    );
    harness.finish();
}
