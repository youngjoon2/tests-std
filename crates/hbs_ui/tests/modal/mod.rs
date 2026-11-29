//! The modal: frames, focus trap and answers (S1-CG plan 1.3; package S1-G1b).
//!
//! The box is shown the way a host shows it: inside the overlay layer, as the last child of
//! a `relative` root, with a focusable element before and after it, so a key that left the
//! box would move focus to one of them through the harness root's focus scope.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder, WINDOW};
use gpui::{
    Entity, FocusHandle, Focusable, Modifiers, TestAppContext, Window, div, point, prelude::*, px,
};
use hbs_ui::{
    UiAppearance, focus_handle,
    modal::{Modal, ModalChosen, ModalFrame, ModalSpec, overlay_layer},
};
use std::{cell::Cell, rc::Rc};

struct ReviewBody;
impl Render for ReviewBody {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("review-body")
            .debug_selector(|| "review-body".into())
            .h(px(25.))
            .child("채널 A · 확인됨")
    }
}

struct ModalHost {
    appearance: Entity<UiAppearance>,
    modal: Entity<Modal>,
    before: FocusHandle,
    after: FocusHandle,
    outside: Rc<Cell<usize>>,
}

impl Render for ModalHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let outside = self.outside.clone();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("before")
                    .track_focus(&self.before)
                    .w_full()
                    .h(px(20.)),
            )
            .child(
                div()
                    .id("after")
                    .track_focus(&self.after)
                    .w_full()
                    .h(px(20.)),
            )
            .child(overlay_layer(style, self.modal.clone(), move |_, _, _| {
                outside.set(outside.get() + 1)
            }))
    }
}

struct Fixture {
    harness: Harness<ModalHost>,
    modal: Entity<Modal>,
    events: Recorder<ModalChosen>,
}

/// Three answers, the second focused first, the third chosen by `escape`.
fn spec() -> ModalSpec {
    ModalSpec::new(
        "견본 확인".into(),
        "견본 질문입니다.".into(),
        Some("견본 덧붙임입니다.".into()),
        vec!["첫째".into(), "둘째".into(), "취소".into()],
        1,
        2,
    )
    .unwrap()
}

fn open(cx: &mut TestAppContext, outer_keys: &[&'static str]) -> Fixture {
    open_with(cx, outer_keys, spec())
}
fn open_with(
    cx: &mut TestAppContext,
    outer_keys: &[&'static str],
    specification: ModalSpec,
) -> Fixture {
    let mut harness = Harness::new(cx, outer_keys, |appearance, window, cx| {
        cx.new(|cx| ModalHost {
            modal: cx.new(|cx| {
                let body = cx.new(|_| ReviewBody);
                Modal::new(specification, appearance.clone(), window, cx).with_content(body)
            }),
            appearance,
            before: focus_handle(1, cx),
            after: focus_handle(3, cx),
            outside: Rc::new(Cell::new(0)),
        })
    });
    let modal = harness.read(|host, _| host.modal.clone());
    let events = harness.record::<Modal, ModalChosen>(&modal);
    Fixture {
        harness,
        modal,
        events,
    }
}

impl Fixture {
    fn frame(&mut self) -> ModalFrame {
        let modal = self.modal.clone();
        self.harness.cx.update(|_, cx| modal.read(cx).frame())
    }

    fn focus_box(&mut self) {
        let modal = self.modal.clone();
        let focus = self
            .harness
            .cx
            .update(|_, cx| modal.read(cx).focus_handle(cx));
        self.harness.focus(&focus);
    }

    /// The box holds the focus, and neither neighbour does.
    fn assert_trapped(&mut self, at: &str) {
        let modal = self.modal.clone();
        let part = self.harness.part.clone();
        let (inside, before, after) = self.harness.cx.update(|window, cx| {
            let host = part.read(cx);
            (
                modal.read(cx).focus_handle(cx).is_focused(window),
                host.before.is_focused(window),
                host.after.is_focused(window),
            )
        });
        assert!(inside && !before && !after, "{at}: focus left the box");
    }
}

fn chosen(index: usize) -> ModalChosen {
    ModalChosen { index }
}

#[gpui::test]
fn the_box_draws_its_answers_and_marks_the_initial_one_once_focused(cx: &mut TestAppContext) {
    let mut f = open(cx, &[]);
    let frame = f.frame();
    let body = f.harness.bounds("review-body").unwrap();
    assert!(body.size.height > px(0.) && body.bottom() <= frame.choices[0].top());
    assert_eq!(
        frame.focused, None,
        "no answer has focus before the host focuses the box"
    );
    assert_eq!(frame.choices.len(), 3);
    f.focus_box();
    let frame = f.frame();
    assert_eq!(frame.focused, Some(1));
    let bounds = frame.bounds.unwrap();
    let height = f.harness.style().metrics.button_height();
    for pair in frame.choices.windows(2) {
        assert!(
            pair[0].right() <= pair[1].left(),
            "answers in order: {pair:?}"
        );
    }
    for choice in &frame.choices {
        assert!((choice.size.height - px(height)).abs() <= px(1.));
        assert!(
            choice.left() >= bounds.left()
                && choice.right() <= bounds.right()
                && choice.top() >= bounds.top()
                && choice.bottom() <= bounds.bottom(),
            "{choice:?} outside the box {bounds:?}"
        );
    }
    let layer = f.harness.bounds("overlay-layer").unwrap();
    assert!(bounds.left() >= layer.left() && bounds.right() <= layer.right());
    assert!(
        (bounds.center().x - layer.center().x).abs() < px(1.),
        "the box sits at the top centre: {bounds:?} in {layer:?}"
    );
    assert!(
        f.events.take().is_empty(),
        "showing the box chooses nothing"
    );
}

#[gpui::test]
fn the_dialog_header_and_footer_frame_the_body_and_the_close_button_cancels(
    cx: &mut TestAppContext,
) {
    let mut f = open(cx, &[]);
    let header = f.harness.bounds("dialog-header").unwrap();
    let body = f.harness.bounds("dialog-body").unwrap();
    let footer = f.harness.bounds("dialog-footer").unwrap();
    let close = f.harness.bounds("dialog-dismiss").unwrap();
    let layer = f.harness.bounds("overlay-layer").unwrap();
    assert!(header.top() >= layer.top() + px(59.));
    assert!(header.bottom() <= body.top() && body.bottom() <= footer.top());
    assert!(header.contains(&close.center()) && close.center().x > header.center().x);
    assert_eq!(
        close.size.width, close.size.height,
        "icon-only dismiss target"
    );
    let language = f
        .harness
        .read(|host, cx| host.appearance.read(cx).snapshot().language);
    f.harness
        .cx
        .simulate_mouse_move(close.center(), None, gpui::Modifiers::none());
    f.harness.draw();
    f.harness
        .cx
        .executor()
        .advance_clock(std::time::Duration::from_secs(1));
    f.harness.draw();
    let tooltip = language.label("text:Close  Esc", "text:닫기  Esc");
    assert!(
        f.harness.bounds(tooltip).is_some(),
        "the dismiss tooltip names its shortcut"
    );
    for (mode, ink) in [
        (hbs_ui::theme::ThemeMode::Dark, gpui::black().opacity(0.28)),
        (
            hbs_ui::theme::ThemeMode::Light,
            gpui::Hsla::from(gpui::rgb(0x14161e)).opacity(0.18),
        ),
    ] {
        f.harness.mode(mode);
        f.harness.draw();
        f.harness.cx.update(|w, _| {
            assert!(
                w.painted_quads()
                    .iter()
                    .any(|quad| quad.bounds == layer.scale(w.scale_factor())
                        && quad.background == ink.into()),
                "{mode:?} overlay"
            );
        });
    }
    f.harness.click(close.center(), gpui::Modifiers::none());
    assert_eq!(f.events.take(), [chosen(2)]);
}

#[gpui::test]
fn custom_form_keeps_its_status_and_left_and_right_actions_in_the_footer(cx: &mut TestAppContext) {
    struct Form {
        appearance: Entity<UiAppearance>,
        focus: FocusHandle,
        cancelled: Rc<Cell<usize>>,
    }
    impl Render for Form {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let style = self.appearance.read(cx).snapshot();
            let cancelled = self.cancelled.clone();
            let frame = hbs_ui::modal::DialogFrame::new(
                style,
                "Example",
                div().track_focus(&self.focus).child("Body"),
                move |_, _| {
                    cancelled.set(cancelled.get() + 1);
                },
            )
            .status("Waiting")
            .left(hbs_ui::painted_text("Back"))
            .right(hbs_ui::painted_text("Cancel"))
            .right(hbs_ui::painted_text("Next"));
            div().relative().size_full().child(overlay_layer(
                style,
                div().w(px(360.)).child(frame),
                |_, _, _| {},
            ))
        }
    }
    let mut h = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| Form {
            appearance,
            focus: focus_handle(1, cx),
            cancelled: Rc::new(Cell::new(0)),
        })
    });
    let footer = h.bounds("dialog-footer").unwrap();
    let mut last = None;
    for name in ["Waiting", "Back", "Cancel", "Next"] {
        let bounds = h
            .bounds(Box::leak(hbs_ui::text_selector(name).into_boxed_str()))
            .unwrap();
        assert!(
            footer.contains(&bounds.center()) && last.is_none_or(|prior| prior <= bounds.left())
        );
        if name == "Back" {
            assert!(bounds.right() < footer.center().x);
        }
        if name == "Cancel" {
            assert!(bounds.left() > footer.center().x);
        }
        last = Some(bounds.right());
    }
    let focus = h.read(|form, _| form.focus.clone());
    h.focus(&focus);
    h.key("escape");
    assert_eq!(h.read(|form, _| form.cancelled.get()), 1);
}

#[gpui::test]
fn tab_and_the_arrows_move_between_answers_wrap_and_never_leave_the_box(cx: &mut TestAppContext) {
    let mut f = open(cx, &[]);
    f.focus_box();
    let mut seen = Vec::new();
    for key in [
        "tab",
        "tab",
        "tab",
        "shift-tab",
        "shift-tab",
        "left",
        "left",
        "right",
        "right",
        "right",
    ] {
        assert!(!f.harness.key(key), "{key} is taken by the box");
        f.assert_trapped(key);
        seen.push(f.frame().focused.unwrap());
    }
    // From 1: tab 2, 0 (wrap), 1; shift-tab 0, 2 (wrap); left 1, 0; right 1, 2, 0 (wrap).
    assert_eq!(seen, [2, 0, 1, 0, 2, 1, 0, 1, 2, 0]);
    assert!(f.events.take().is_empty(), "moving chooses nothing");
}

#[gpui::test]
fn enter_and_space_choose_the_marked_answer_and_escape_the_cancel_answer(cx: &mut TestAppContext) {
    let mut f = open(cx, &[]);
    f.focus_box();
    assert!(!f.harness.key("enter"));
    assert_eq!(f.events.take(), [chosen(1)]);
    assert!(!f.harness.key("left"));
    assert!(!f.harness.key("space"));
    assert_eq!(f.events.take(), [chosen(0)]);
    assert!(!f.harness.key("escape"));
    assert_eq!(
        f.events.take(),
        [chosen(2)],
        "escape chooses the cancel answer"
    );
    // The box does not close itself: it still holds focus and its mark.
    f.assert_trapped("after escape");
    assert_eq!(f.frame().focused, Some(0));
    // Keys that are not the box's pass on.
    assert!(f.harness.key("up"));
    assert!(f.harness.key("ctrl-tab"));
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn a_press_on_an_answer_chooses_it_and_a_press_outside_chooses_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx, &[]);
    f.focus_box();
    let third = f.frame().choices[2];
    f.harness.click(third.center(), Modifiers::none());
    assert_eq!(f.events.take(), [chosen(2)]);
    f.assert_trapped("after a press on an answer");
    assert_eq!(
        f.frame().focused,
        Some(2),
        "the pressed answer carries the mark"
    );
    let outside = point(px(4.), WINDOW.height - px(4.));
    f.harness.click(outside, Modifiers::none());
    assert!(f.events.take().is_empty());
    let reports = f.harness.read(|host, _| host.outside.get());
    assert_eq!(reports, 1, "the layer reports the press to its host");
    f.assert_trapped("after a press outside");
}

#[gpui::test]
fn a_root_key_of_the_host_still_runs_while_the_box_has_focus(cx: &mut TestAppContext) {
    let mut f = open(cx, &["f5"]);
    f.focus_box();
    assert!(!f.harness.key("f5"));
    assert_eq!(f.harness.outer_actions(), 1);
    f.assert_trapped("after the root key");
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn the_box_stays_inside_the_window_at_every_font(cx: &mut TestAppContext) {
    let mut f = open(cx, &[]);
    f.focus_box();
    for font in [12, 24, 16] {
        f.harness.fonts(font, font);
        let frame = f.frame();
        let bounds = frame.bounds.unwrap();
        assert!(
            bounds.right() <= WINDOW.width && bounds.bottom() <= WINDOW.height,
            "font {font}: {bounds:?}"
        );
        assert_eq!(frame.choices.len(), 3);
        assert!((frame.choices[0].size.height - px(1.7 * font as f32)).abs() <= px(1.));
        assert_eq!(frame.focused, Some(1));
    }
}

#[gpui::test]
fn switching_an_open_modal_keeps_focus_and_the_cancel_answer(cx: &mut TestAppContext) {
    let spec = ModalSpec::bilingual(
        ["Review".into(), "검토".into()],
        ["Choose".into(), "고르기".into()],
        Some(["원문".into(), "원문".into()]),
        vec![
            ["Accept".into(), "승인".into()],
            ["Cancel".into(), "취소".into()],
        ],
        1,
        1,
    )
    .unwrap();
    let mut f = open_with(cx, &[], spec);
    f.focus_box();
    let modal = f.modal.clone();
    let appearance = f.harness.appearance.clone();
    assert_eq!(
        f.harness
            .cx
            .update(|_, cx| modal.read(cx).spec().title().to_owned()),
        "Review"
    );
    f.harness.key("left");
    assert_eq!(f.frame().focused, Some(0));
    f.harness.cx.update(|_, cx| {
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx))
    });
    f.harness.draw();
    f.harness.cx.update(|_, cx| {
        let spec = modal.read(cx).spec();
        assert_eq!(spec.title(), "검토");
        assert_eq!(spec.message(), "고르기");
        assert_eq!(spec.detail(), Some("원문"));
        assert_eq!(spec.choices()[0].as_ref(), "승인");
    });
    assert_eq!(f.frame().focused, Some(0));
    assert!(f.events.take().is_empty());
    f.harness.key("escape");
    assert_eq!(f.events.take(), [chosen(1)]);
}
