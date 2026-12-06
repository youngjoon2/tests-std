//! Package FX-UI1b: the move buttons without a chosen card (FR-UXA-19) and the card a chosen
//! row stands in (FR-UXA-20).

use super::{only, open, publish, wait};
use gpui::{Modifiers, TestAppContext};
use hbs_view_steps::StepsEvent;
use std::cell::RefCell;
use std::rc::Rc;

/// Catches a move button that is drawn as if it could act while no card is chosen, or a press
/// of it that changes nothing and says nothing (FR-UXA-19: before FX-UI1b the press did
/// nothing at all).
#[gpui::test]
fn without_a_chosen_card_the_move_buttons_say_why(cx: &mut TestAppContext) {
    let mut h = open(cx, b"test Keys\n  wait 1 s\n  wait 2 s\n");
    let before = h.snapshot();
    publish(
        &mut h,
        only(vec![
            wait(&before.text.lines()[1], 1_000_000_000),
            wait(&before.text.lines()[2], 2_000_000_000),
        ]),
    );
    assert_eq!(h.frame(|view, cx| view.frame(cx).card), None);
    for id in ["move-up", "move-down"] {
        assert!(
            h.cx.debug_bounds(Box::leak(
                format!("{id}-unavailable:쓸 수 없음(고른 카드 없음)").into_boxed_str()
            ))
            .is_some(),
            "{id}"
        );
    }
    let notices = Rc::new(RefCell::new(Vec::new()));
    let sink = notices.clone();
    let _subscription = h.cx.update(|_, cx| {
        cx.subscribe(&h.view, move |_, event: &StepsEvent, _| {
            let StepsEvent::Notice(text) = event;
            sink.borrow_mut().push(text.korean.clone());
        })
    });
    let Some(bounds) = h.cx.debug_bounds("move-up-icon") else {
        panic!("no move-up button");
    };
    h.cx.simulate_click(bounds.center(), Modifiers::none());
    h.draw();
    assert_eq!(
        &*notices.borrow(),
        &["쓸 수 없음(고른 카드 없음)".to_owned()]
    );
    assert_eq!(h.snapshot().text.as_bytes(), before.text.as_bytes());
    h.finish();
}

/// Catches a chosen row whose card is not on screen, or a frame that does not say which card
/// the buttons act on (FR-UXA-20: before FX-UI1b a row inside a step was highlighted alone
/// while the buttons moved the step, and the structural editor opened on the row's line by
/// one way and on the step's by another).
#[gpui::test]
fn a_row_inside_a_step_chooses_the_step(cx: &mut TestAppContext) {
    use hbs_plan::ProjectedKind;
    let mut h = open(cx, b"test Steps\n  step Check\n    wait 1 s\n  wait 2 s\n");
    let before = h.snapshot();
    let lines = before.text.lines();
    let mut step = wait(&lines[1], 0);
    step.kind = ProjectedKind::Step {
        title: Some("Check".into()),
        slot: None,
        parts: vec![wait(&lines[2], 1_000_000_000)],
    };
    publish(&mut h, only(vec![step, wait(&lines[3], 2_000_000_000)]));
    let inner = lines[2].id;
    assert!(
        h.update(|view, window, cx| view.select_line(inner, window, cx))
            .is_ok()
    );
    h.draw();
    assert_eq!(h.frame(|view, cx| view.frame(cx).card), Some(lines[1].id));
    assert!(h.cx.debug_bounds("steps-chosen-card").is_some());
    h.finish();
}

/// The notice of a move button pressed without a chosen card stays the panel's message line
/// after the window's language changes, and is then said in the new language (review I9,
/// ACC-7.25). Catches the notice kept as the text of the language of the moment it came, and
/// the language observer's remaking of the cards wiping it with the analysis state.
#[gpui::test]
fn the_notice_of_a_move_without_a_card_is_said_again_in_the_new_language(cx: &mut TestAppContext) {
    let mut h = open(cx, b"test Keys\n  wait 1 s\n  wait 2 s\n");
    let before = h.snapshot();
    publish(
        &mut h,
        only(vec![
            wait(&before.text.lines()[1], 1_000_000_000),
            wait(&before.text.lines()[2], 2_000_000_000),
        ]),
    );
    let Some(bounds) = h.cx.debug_bounds("move-up-icon") else {
        panic!("no move-up button");
    };
    h.cx.simulate_click(bounds.center(), Modifiers::none());
    h.draw();
    let message = |h: &mut crate::support::Harness<hbs_view_steps::StepsView>| {
        h.frame(|view, cx| view.frame(cx).message.map(|m| m.to_string()))
    };
    assert_eq!(
        message(&mut h).as_deref(),
        Some("쓸 수 없음(고른 카드 없음)")
    );
    let appearance = h.appearance.clone();
    h.cx.update(|_, cx| {
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx))
    });
    h.draw();
    assert_eq!(
        message(&mut h).as_deref(),
        Some("Unavailable (no card chosen)")
    );
    let painted = |h: &mut crate::support::Harness<hbs_view_steps::StepsView>, text: &str| {
        h.cx.debug_bounds(Box::leak(hbs_ui::text_selector(text).into_boxed_str()))
            .is_some()
    };
    assert!(painted(&mut h, "Unavailable (no card chosen)"));
    assert!(!painted(&mut h, "쓸 수 없음(고른 카드 없음)"));
    h.finish();
}
