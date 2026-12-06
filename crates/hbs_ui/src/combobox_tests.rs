// Headless event and paint patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{window.rs,app/test_context.rs}
// (Apache-2.0), via this kit's menu and text_input_tests. See ../NOTICE.md.
// Only the test platform receives input; no native window, input or clipboard is used.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

use super::*;
use crate::{
    FocusRegion, focus_scope, install_text_input_keymap, metrics::FontSize, theme::ThemeMode,
};
use gpui::{
    EntityInputHandler, Keystroke, Modifiers, PlatformInput, TestAppContext, VisualTestContext,
    point, size,
};

struct Root {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    region: FocusRegion,
    combo: Entity<ComboBox>,
    other: Entity<TextInput>,
    events: Rc<RefCell<Vec<ComboBoxEvent>>>,
    behind_clicks: usize,
    top: f32,
}
impl Root {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let combo =
            cx.new(|cx| ComboBox::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx));
        let other =
            cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 1, window, cx));
        let events = Rc::new(RefCell::new(Vec::new()));
        let record = events.clone();
        cx.subscribe(&combo, move |_, _, event: &ComboBoxEvent, _| {
            record.borrow_mut().push(event.clone())
        })
        .detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        window.focus(&combo.read(cx).focus_handle(cx), cx);
        Self {
            appearance,
            focus: cx.focus_handle(),
            region: FocusRegion::new(0, cx),
            combo,
            other,
            events,
            behind_clicks: 0,
            top: 0.,
        }
    }
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let content = div()
            .flex()
            .flex_col()
            .w(px(360.))
            .child(div().h(px(self.top)).flex_shrink_0())
            .child(self.combo.clone())
            .child(self.other.clone())
            // Drawn after the combo, deliberately underneath its floating list.
            .child(
                div()
                    .id("behind")
                    .debug_selector(|| "behind".into())
                    .h(px(600.))
                    .w_full()
                    .flex_shrink_0()
                    .bg(style.theme.color(Token::TextAccent))
                    .on_click(cx.listener(|this, _, _, _| this.behind_clicks += 1)),
            );
        focus_scope("root", &self.focus, style)
            .size_full()
            .child(self.region.element("region", style, content))
    }
}

struct Fixture {
    root: Entity<Root>,
    combo: Entity<ComboBox>,
    input: Entity<TextInput>,
    cx: VisualTestContext,
}
impl Fixture {
    fn new() -> Self {
        let mut app = TestAppContext::single();
        app.update(|cx| install_text_input_keymap(cx).unwrap());
        let handle = app.open_window(size(px(800.), px(800.)), Root::new);
        let root = handle.root(&mut app).unwrap();
        let cx = VisualTestContext::from_window(handle.into(), &app);
        let combo = root.read_with(&cx, |root, _| root.combo.clone());
        let input = combo.read_with(&cx, |combo, _| combo.input());
        let mut fixture = Self {
            root,
            combo,
            input,
            cx,
        };
        // TestWindow starts inactive. Its in-process activation callback is required
        // for Window::draw to deliver nonempty focus paths to on_focus/on_blur.
        fixture.cx.update(|window, _| window.activate_window());
        fixture.draw();
        fixture
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    fn settle(&mut self) {
        self.draw();
        self.cx.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        self.draw();
    }
    fn raw_key(&mut self, key: &'static str) -> bool {
        self.cx.update(|window, cx| {
            window
                .dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke::parse(key).unwrap(),
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                )
                .propagate
        })
    }
    fn key(&mut self, key: &'static str) {
        self.raw_key(key);
        self.draw();
    }
    fn events(&mut self) -> Vec<ComboBoxEvent> {
        self.cx.run_until_parked();
        self.root.read_with(&self.cx, |root, _| {
            std::mem::take(&mut *root.events.borrow_mut())
        })
    }
    fn set(&mut self, value: &str) {
        let input = self.input.clone();
        self.cx.update(|window, cx| {
            input.update(cx, |input, cx| input.set_value(value, window, cx).unwrap())
        });
        self.draw();
    }
    fn mark(&mut self, text: &str) {
        let input = self.input.clone();
        self.cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, text, None, window, cx)
            })
        });
        self.draw();
    }
    fn replace(&mut self, text: &str) {
        let input = self.input.clone();
        self.cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, text, window, cx)
            })
        });
    }
    fn batch(
        &mut self,
        value: &str,
        entries: Vec<ComboBoxCandidate>,
    ) -> Result<bool, ComboBoxCandidateError> {
        let result = self.combo.update(&mut self.cx, |combo, cx| {
            combo.set_candidates(value, entries, cx)
        });
        self.draw();
        result
    }
    fn active(&self) -> Option<usize> {
        self.combo
            .read_with(&self.cx, |combo, _| combo.active_index())
    }
    fn open(&self) -> bool {
        self.combo.read_with(&self.cx, |combo, _| combo.is_open())
    }
    fn frame(&self) -> ComboBoxFrame {
        self.combo.read_with(&self.cx, |combo, _| combo.frame())
    }
    fn state(&self) -> (String, Option<String>, Range<usize>) {
        self.input.read_with(&self.cx, |input, _| {
            (
                input.value().into(),
                input.composition().map(str::to_owned),
                input.selection_utf16(),
            )
        })
    }
    fn assert_input_focus(&mut self) {
        let combo = self.combo.clone();
        let input = self.input.clone();
        self.cx.update(|window, cx| {
            assert!(input.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(
                combo.read(cx).focus_handle(cx),
                input.read(cx).focus_handle(cx)
            );
        });
    }
    fn assert_visible(&self, index: usize) {
        let frame = self.frame();
        let viewport = frame.viewport.expect("list was painted");
        let row = frame
            .rows
            .iter()
            .find(|row| row.index == index)
            .expect("highlighted row was painted");
        assert!(row.bounds.top() >= viewport.top(), "{row:?}; {viewport:?}");
        assert!(
            row.bounds.bottom() <= viewport.bottom(),
            "{row:?}; {viewport:?}"
        );
    }
}
#[test]
fn trailing_chevron_opens_and_closes_without_changing_text_or_preedit() {
    let mut fixture = Fixture::new();
    fixture.batch("", candidates(3)).unwrap();
    let arrow = fixture.cx.debug_bounds("combo-chevron").unwrap();
    let viewport = fixture
        .input
        .read_with(&fixture.cx, |input, _| input.frame().viewport.unwrap());
    assert!(viewport.right() <= arrow.left());
    assert!(arrow.size.width >= px(14.));
    for expected in [true, false] {
        fixture.cx.simulate_click(arrow.center(), Modifiers::none());
        fixture.settle();
        assert_eq!(fixture.open(), expected);
        fixture.assert_input_focus();
        assert_eq!(fixture.state().0, "");
    }
    fixture.mark("한");
    fixture.cx.simulate_click(arrow.center(), Modifiers::none());
    fixture.settle();
    assert!(!fixture.open());
    assert_eq!(fixture.state().1.as_deref(), Some("한"));
}

fn candidates(count: usize) -> Vec<ComboBoxCandidate> {
    (0..count)
        .map(|index| ComboBoxCandidate::new(format!("id-{index}"), format!("이름 Item {index}")))
        .collect()
}

#[test]
fn opening_never_highlights_or_substitutes_even_one_equal_candidate() {
    // Decisions 3/4: arbitrary text is confirmed verbatim; opening is not a choice.
    for value in ["", "사과", "없는 낱말"] {
        let mut f = Fixture::new();
        f.set(value);
        f.batch(value, vec![ComboBoxCandidate::new("apple-id", "사과")])
            .unwrap();
        if !f.open() {
            f.key("down");
        }
        assert!(f.open());
        assert_eq!(f.active(), None);
        f.assert_input_focus();
        f.events();
        f.key("enter");
        assert_eq!(
            f.events(),
            vec![
                ComboBoxEvent::OpenChanged(false),
                ComboBoxEvent::Confirmed(value.into())
            ]
        );
        assert_eq!(f.state().0, value);
        assert!(!f.open());
    }
}

#[test]
fn arrows_skip_disabled_rows_stop_at_edges_and_selection_keeps_input_value() {
    // Decisions 2/3/4: no wrapping, no disabled choices, input keeps keyboard focus.
    let mut f = Fixture::new();
    f.set("원래 값");
    let mut rows = candidates(4);
    rows[1].disabled_reason = Some("사용할 수 없음".into());
    f.batch("원래 값", rows).unwrap();
    for (key, expected) in [
        ("down", 0),
        ("down", 2),
        ("down", 3),
        ("down", 3),
        ("up", 2),
        ("up", 0),
        ("up", 0),
    ] {
        f.key(key);
        assert_eq!(f.active(), Some(expected));
        f.assert_input_focus();
    }
    f.events();
    f.key("enter");
    assert_eq!(
        f.events(),
        vec![
            ComboBoxEvent::OpenChanged(false),
            ComboBoxEvent::Selected {
                index: 0,
                id: "id-0".into()
            }
        ]
    );
    assert_eq!(f.state().0, "원래 값");
    assert!(!f.open());
}

#[test]
fn pages_move_a_visible_page_and_skip_a_disabled_destination() {
    // Decision 7: six 3.5rem rows fit a 21rem viewport. Page motion uses row distance.
    let mut f = Fixture::new();
    let mut rows = candidates(30);
    rows[1].disabled_reason = Some("건너뛰는 행".into());
    rows[6].disabled_reason = Some("목적지 비활성".into());
    f.batch("", rows).unwrap();
    f.key("down");
    f.key("down");
    assert_eq!(f.active(), Some(0));
    assert_eq!(f.frame().viewport.unwrap().size.height, px(21. * 14.));
    f.key("pagedown");
    assert_eq!(f.active(), Some(7));
    f.assert_visible(7);
    f.key("pageup");
    assert_eq!(f.active(), Some(0));
    f.assert_visible(0);
}

#[test]
fn first_escape_only_dismisses_then_cancel_is_forwarded_and_tab_traverses() {
    // Decisions 2/6: Tab never chooses and uses the existing region cycle.
    let mut f = Fixture::new();
    f.batch("", candidates(3)).unwrap();
    f.key("down");
    f.key("down");
    f.events();
    f.key("escape");
    assert_eq!(f.events(), vec![ComboBoxEvent::OpenChanged(false)]);
    f.key("escape");
    assert_eq!(f.events(), vec![ComboBoxEvent::Cancelled]);
    f.key("down");
    assert_eq!(f.active(), None);
    f.events();
    f.key("tab");
    assert_eq!(f.events(), vec![ComboBoxEvent::OpenChanged(false)]);
    let root = f.root.clone();
    f.cx.update(|window, cx| {
        assert!(
            root.read(cx)
                .other
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    f.key("shift-tab");
    f.assert_input_focus();
    f.key("down");
    f.key("shift-tab");
    assert!(!f.open());
    let root = f.root.clone();
    f.cx.update(|window, cx| {
        assert!(
            root.read(cx)
                .other
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
}

#[test]
fn editing_keys_still_edit_unicode_without_moving_candidate_highlight() {
    // T058 + decision 1: the parent listener does not take input editing keys.
    let mut f = Fixture::new();
    f.set("A😀한Z");
    f.batch("A😀한Z", candidates(3)).unwrap();
    f.key("down");
    for key in ["home", "right", "end", "left"] {
        f.key(key);
        assert_eq!(f.active(), Some(0));
    }
    assert_eq!(f.state().2, 4..4);
    f.key("backspace");
    assert_eq!(f.state().0, "A😀Z");
    assert_eq!(f.state().2, 3..3);
    assert_eq!(f.active(), None);
    assert_eq!(f.frame().content, ComboBoxContent::Searching);
}

#[test]
fn composition_guard_keeps_native_route_highlight_and_events_unchanged() {
    // Acceptance 3 / WU-6. Removing key_down's composition guard must fail this test.
    let mut f = Fixture::new();
    f.batch("", candidates(4)).unwrap();
    f.key("down");
    f.key("down");
    f.key("down");
    assert_eq!(f.active(), Some(1));
    f.mark("한");
    let state = f.state();
    assert_eq!(state, ("".into(), Some("한".into()), 1..1));
    f.events();
    for key in ["up", "down", "pageup", "pagedown", "enter", "escape"] {
        assert!(f.raw_key(key), "native route must remain open for {key}");
        assert_eq!(
            f.active(),
            Some(1),
            "composition must not move highlight for {key}"
        );
        assert_eq!(f.state(), state);
        assert!(f.open());
        assert!(
            f.events().is_empty(),
            "no composition-driven events for {key}"
        );
    }
    f.replace("한");
    f.draw();
    f.batch("한", candidates(4)).unwrap();
    f.events();
    f.key("up");
    assert_eq!(
        f.active(),
        Some(3),
        "first key after commit is handled again"
    );
    assert_eq!(f.state(), ("한".into(), None, 1..1));
}

fn handoff(native_result: bool) {
    let mut f = Fixture::new();
    f.batch("", candidates(4)).unwrap();
    f.key("down");
    f.key("down");
    f.mark("한");
    f.events();
    f.raw_key("tab");
    f.draw(); // Paint keeps the old input handler while scheduling next-frame handoff.
    f.assert_input_focus();
    if native_result {
        f.replace("한");
        f.batch("한", candidates(4)).unwrap();
        assert_eq!(f.state().1, None);
    }
    let input = f.input.clone();
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            assert!(input.blocks_composite_keys());
            assert!(!input.accepts_text_input(window, cx));
        })
    });
    let active = f.active();
    f.events();
    for key in ["up", "down", "pageup", "pagedown", "enter", "escape"] {
        assert!(f.raw_key(key));
        assert_eq!(f.active(), active);
        assert!(f.events().is_empty());
    }
    f.cx.update(|window, cx| assert!(window.simulate_next_frame(cx) > 0));
    f.draw();
    assert_eq!(f.state(), ("한".into(), None, 1..1));
    assert!(!f.open(), "blur's commit event must not reopen the list");
    let root = f.root.clone();
    f.cx.update(|window, cx| {
        assert!(
            root.read(cx)
                .other
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        )
    });
    assert!(!f.events().iter().any(|event| matches!(
        event,
        ComboBoxEvent::Selected { .. } | ComboBoxEvent::Confirmed(_) | ComboBoxEvent::Cancelled
    )));
}
#[test]
fn pending_handoff_ignores_keys_even_after_native_result_clears_composition() {
    handoff(true);
}
#[test]
fn pending_handoff_without_native_result_commits_once_and_closes() {
    handoff(false);
}

/// Catches the open list's `Searching` or `No candidates` drawn in Korean only, or an open
/// list that keeps the old words after a change of language (S7-LANG2).
#[test]
fn the_list_states_are_drawn_in_the_window_language() {
    let mut f = Fixture::new();
    let painted = |f: &mut Fixture, text: &str| {
        let selector: &'static str = Box::leak(crate::text_selector(text).into_boxed_str());
        f.cx.debug_bounds(selector).is_some()
    };
    let appearance = f.root.read_with(&f.cx, |root, _| root.appearance.clone());
    let set_language = |f: &mut Fixture, language| {
        f.cx.update(|_, cx| appearance.update(cx, |look, cx| look.set_language(language, cx)));
        f.draw();
    };
    f.set("A");
    assert_eq!(f.frame().content, ComboBoxContent::Searching);
    assert!(painted(&mut f, "Searching") && !painted(&mut f, "찾는 중"));
    set_language(&mut f, crate::UiLanguage::Korean);
    assert!(painted(&mut f, "찾는 중") && !painted(&mut f, "Searching"));
    f.batch("A", Vec::new()).unwrap();
    assert_eq!(f.frame().content, ComboBoxContent::Empty);
    assert!(painted(&mut f, "후보 없음") && !painted(&mut f, "No candidates"));
    set_language(&mut f, crate::UiLanguage::English);
    assert!(painted(&mut f, "No candidates") && !painted(&mut f, "후보 없음"));
}

#[test]
fn late_batches_never_appear_as_current_and_empty_is_distinct_from_searching() {
    // Decision 5: a response is bound to its exact committed value, not arrival order.
    let mut f = Fixture::new();
    f.set("A");
    f.batch("A", candidates(2)).unwrap();
    assert_eq!(f.frame().content, ComboBoxContent::Candidates);
    f.set("B");
    assert_eq!(f.frame().content, ComboBoxContent::Searching);
    assert!(f.frame().rows.is_empty());
    assert!(
        !f.batch("A", vec![ComboBoxCandidate::new("old", "古い")])
            .unwrap()
    );
    assert_eq!(f.frame().content, ComboBoxContent::Searching);
    assert!(f.frame().rows.is_empty());
    assert!(
        f.batch("B", vec![ComboBoxCandidate::new("new", "새 값")])
            .unwrap()
    );
    assert_eq!(f.frame().rows[0].candidate.id.as_ref(), "new");
    f.batch("B", Vec::new()).unwrap();
    assert_eq!(f.frame().content, ComboBoxContent::Empty);
    assert!(f.frame().rows.is_empty());
    f.events();
    f.key("enter");
    assert_eq!(
        f.events().last(),
        Some(&ComboBoxEvent::Confirmed("B".into()))
    );
}

#[test]
fn returning_to_an_earlier_value_needs_a_fresh_batch_and_queued_changes_keep_latest_batch() {
    // Decision 5: a prior displayed batch must not resurrect after edits. Event delivery
    // may lag caller updates, so an older Changed event must not erase the latest answer.
    let mut f = Fixture::new();
    f.set("A");
    f.batch("A", vec![ComboBoxCandidate::new("first-A", "이전 A")])
        .unwrap();
    f.set("B");
    f.set("A");
    assert_eq!(f.frame().content, ComboBoxContent::Searching);
    assert!(f.frame().rows.is_empty());

    let input = f.input.clone();
    let combo = f.combo.clone();
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| input.set_value("B", window, cx).unwrap());
        input.update(cx, |input, cx| input.set_value("C", window, cx).unwrap());
        combo.update(cx, |combo, cx| {
            assert!(
                combo
                    .set_candidates("C", vec![ComboBoxCandidate::new("latest-C", "현재 C")], cx)
                    .unwrap()
            );
        });
    });
    f.draw();
    assert_eq!(f.state().0, "C");
    assert_eq!(f.frame().content, ComboBoxContent::Candidates);
    assert_eq!(f.frame().rows[0].candidate.id.as_ref(), "latest-C");
}

#[test]
fn replacing_batch_between_pointer_press_and_release_never_picks_the_new_row() {
    // Decisions 4/5: a click belongs to the candidate displayed when pressed, not a
    // different identity that later occupies the same index and screen position.
    let mut f = Fixture::new();
    f.batch("", vec![ComboBoxCandidate::new("before", "이전 후보")])
        .unwrap();
    f.key("down");
    let position = f.frame().rows[0].bounds.center();
    f.events();
    f.cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
    f.batch("", vec![ComboBoxCandidate::new("after", "새 후보")])
        .unwrap();
    f.cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    f.draw();
    assert!(f.open());
    assert!(f.events().is_empty());
    assert_eq!(f.state().0, "");
    f.cx.simulate_click(position, Modifiers::none());
    f.draw();
    assert_eq!(
        f.events(),
        vec![
            ComboBoxEvent::OpenChanged(false),
            ComboBoxEvent::Selected {
                index: 0,
                id: "after".into()
            }
        ]
    );
}

#[test]
fn invalid_mixed_unicode_ranges_are_atomic_and_explain_the_cause() {
    // Decision 5 / ER-5: do not clamp, split a scalar, reorder, or replace previous rows.
    let mut f = Fixture::new();
    let mut valid = ComboBoxCandidate::new("mixed", "A한😀Z");
    valid.matches = vec![1..4, 4..8];
    f.batch("", vec![valid.clone()]).unwrap();
    f.key("down");
    f.key("down");
    for (ranges, reason) in [
        (std::iter::once(2..4).collect(), "splits"),
        (
            std::iter::once(Range { start: 5, end: 4 }).collect(),
            "reversed",
        ),
        (std::iter::once(0..10).collect(), "outside"),
        (vec![4..8, 1..4], "order"),
        (vec![1..8, 4..8], "overlap"),
        (std::iter::once(usize::MAX..usize::MAX).collect(), "outside"),
    ] {
        let mut invalid = valid.clone();
        invalid.matches = ranges;
        let error = f
            .batch("", vec![ComboBoxCandidate::new("new", "new"), invalid])
            .unwrap_err();
        assert_eq!(error.index, 1);
        assert!(
            error
                .kind
                .message_in(crate::UiLanguage::English)
                .contains(reason),
            "{error}"
        );
        assert_eq!(f.active(), Some(0));
        assert_eq!(f.frame().rows[0].candidate, valid);
    }
    let mut invalid = valid.clone();
    invalid.disabled_reason = Some(" ".into());
    assert!(
        f.batch("stale", vec![invalid])
            .unwrap_err()
            .kind
            .message_in(crate::UiLanguage::English)
            .contains("explanation")
    );
    assert_eq!(f.active(), Some(0));
    assert_eq!(f.frame().rows[0].candidate, valid);
}

#[test]
fn painted_rows_include_detail_reason_and_non_color_match_decoration() {
    // Decisions 5/7: paint observations retain the provided text and real underline style.
    let mut f = Fixture::new();
    let mut mixed = ComboBoxCandidate::new("mixed", "A한😀Z");
    mixed.detail = Some("보조 English".into());
    mixed.matches = vec![1..4, 4..8];
    mixed.disabled_reason = Some("선택 불가 이유".into());
    f.batch("", vec![mixed.clone()]).unwrap();
    f.key("down");
    let frame = f.frame();
    let row = &frame.rows[0];
    assert_eq!(row.candidate, mixed);
    assert_eq!(row.background, Token::GhostBackground);
    assert_eq!(row.highlights.len(), 2);
    let theme = f
        .root
        .read_with(&f.cx, |root, cx| root.appearance.read(cx).snapshot().theme);
    for (index, (range, style)) in row.highlights.iter().enumerate() {
        assert_eq!(*range, mixed.matches[index]);
        assert_eq!(
            style.background_color,
            Some(theme.color(Token::SearchMatchBackground))
        );
        assert_eq!(style.underline.unwrap().thickness, px(1.));
    }
    let label = f.cx.debug_bounds("combo-label-0").unwrap();
    let detail = f.cx.debug_bounds("combo-detail-0").unwrap();
    let reason = f.cx.debug_bounds("combo-reason-0").unwrap();
    assert_eq!(detail.size.height, px(14.));
    assert_eq!(reason.size.height, px(14.));
    assert!(detail.top() >= label.bottom());
    assert!(reason.top() >= detail.bottom());
    assert!(reason.bottom() <= row.bounds.bottom());
    f.cx.update(|window, _| {
        let painted = window.painted_underlines();
        assert!(
            painted.iter().any(|underline| {
                let bounds = row.bounds.scale(window.scale_factor());
                underline.bounds.intersects(&bounds)
                    && underline.bounds.left() >= label.left().scale(window.scale_factor())
                    && underline.bounds.right() <= label.right().scale(window.scale_factor())
                    && underline.thickness == px(1.).scale(window.scale_factor())
                    && underline.color == theme.color(Token::TextDisabled)
            }),
            "matching text must submit a real underline primitive: {painted:?}"
        );
    });
    f.key("down");
    assert_eq!(
        f.active(),
        None,
        "an all-disabled batch has no invented highlight"
    );
}

#[test]
fn hover_does_not_move_keyboard_highlight_and_click_retains_input_focus() {
    // Decisions 2/3: hover is only visual; a pointer click selects its own row.
    let mut f = Fixture::new();
    let mut rows = candidates(3);
    rows[1].disabled_reason = Some("사용 불가".into());
    f.batch("", rows).unwrap();
    f.key("down");
    f.key("down");
    let row = f
        .frame()
        .rows
        .iter()
        .find(|row| row.index == 2)
        .unwrap()
        .bounds;
    f.events();
    f.cx.simulate_mouse_move(row.center(), None, Modifiers::none());
    f.draw();
    assert_eq!(f.active(), Some(0));
    assert!(f.events().is_empty());
    let root = f.root.clone();
    f.cx.update(|window, cx| {
        let theme = root.read(cx).appearance.read(cx).snapshot().theme;
        assert!(
            window.painted_quads().iter().any(|quad| {
                quad.bounds == row.scale(window.scale_factor())
                    && quad.background == theme.color(Token::GhostHover).into()
            }),
            "hover must paint the hover token on the pointer's row"
        );
    });
    let disabled = f
        .frame()
        .rows
        .iter()
        .find(|row| row.index == 1)
        .unwrap()
        .bounds;
    f.cx.simulate_click(disabled.center(), Modifiers::none());
    f.draw();
    assert!(f.open());
    assert_eq!(f.active(), Some(0));
    assert!(f.events().is_empty());
    f.cx.simulate_click(row.center(), Modifiers::none());
    f.draw();
    assert_eq!(
        f.events(),
        vec![
            ComboBoxEvent::OpenChanged(false),
            ComboBoxEvent::Selected {
                index: 2,
                id: "id-2".into()
            }
        ]
    );
    assert_eq!(f.state().0, "");
    f.assert_input_focus();
}

#[test]
fn popup_paints_after_later_sibling_and_occludes_inside_and_outside_clicks() {
    // Decision 7 / T054 overlay contract: deferred drawing and occlusion are observable.
    let mut f = Fixture::new();
    f.batch("", candidates(4)).unwrap();
    f.key("down");
    let frame = f.frame();
    let sibling = f.cx.debug_bounds("behind").unwrap();
    assert!(frame.popup.unwrap().intersects(&sibling));
    let root = f.root.clone();
    f.cx.update(|window, cx| {
        let theme = root.read(cx).appearance.read(cx).snapshot().theme;
        let quads = window.painted_quads();
        let behind = quads
            .iter()
            .find(|quad| {
                quad.bounds == sibling.scale(window.scale_factor())
                    && quad.background == theme.color(Token::TextAccent).into()
            })
            .unwrap();
        let popup = quads
            .iter()
            .find(|quad| {
                quad.bounds == frame.popup.unwrap().scale(window.scale_factor())
                    && quad.background == theme.color(Token::ElevatedSurfaceBackground).into()
            })
            .unwrap();
        assert!(
            popup.order > behind.order,
            "popup={popup:?}, behind={behind:?}"
        );
    });
    let pick = frame
        .rows
        .iter()
        .find(|row| row.index == 2)
        .unwrap()
        .bounds
        .center();
    f.cx.simulate_click(pick, Modifiers::none());
    f.draw();
    assert_eq!(f.root.read_with(&f.cx, |root, _| root.behind_clicks), 0);
    f.key("down");
    f.events();
    f.cx.simulate_click(point(px(120.), px(550.)), Modifiers::none());
    f.draw();
    assert!(!f.open());
    assert_eq!(f.events(), vec![ComboBoxEvent::OpenChanged(false)]);
    assert_eq!(f.root.read_with(&f.cx, |root, _| root.behind_clicks), 0);
}

#[test]
fn one_and_fifty_thousand_candidates_build_only_visible_rows_and_reveal_the_last() {
    // PF-1/PF-2 / decision 7: data count must not determine per-frame row construction.
    for count in [1, 50_000] {
        let mut f = Fixture::new();
        f.batch("", candidates(count)).unwrap();
        f.key("down");
        assert_eq!(f.active(), None);
        f.key("up"); // An explicit upward navigation from no highlight reaches the last row.
        assert_eq!(f.active(), Some(count - 1));
        f.assert_visible(count - 1);
        let frame = f.frame();
        assert!(frame.constructed > 0);
        assert!(frame.constructed <= frame.rows.len() + 4, "{frame:?}");
        assert!(
            frame.constructed <= 10,
            "constructed {} of {count}",
            frame.constructed
        );
        f.draw();
        assert!(f.frame().constructed <= 10);
    }
}

/// BB3-UI F1 (`ux.md` 4, J57): more candidates than the popup's rows show the kit's vertical bar
/// over the popup's list, sized by the candidates; candidates that fit and a closed popup show
/// none. Catches the popup that scrolled without a bar before.
#[test]
fn more_candidates_than_the_rows_show_the_kit_bar() {
    let mut f = Fixture::new();
    let bar = |f: &Fixture| f.combo.read_with(&f.cx, |combo, _| combo.scrollbar_frame());
    f.batch("", candidates(3)).unwrap();
    f.key("down");
    assert!(f.open());
    assert!(bar(&f).is_none(), "three candidates fit");
    f.batch("", candidates(40)).unwrap();
    let frame = bar(&f).expect("forty candidates scroll with a bar");
    let viewport = f.frame().viewport.expect("list was painted");
    assert!(frame.content > frame.viewport, "{frame:?}");
    assert!(
        frame.track.top() >= viewport.top() && frame.track.bottom() <= viewport.bottom(),
        "{frame:?} outside {viewport:?}"
    );
    f.key("escape");
    assert!(!f.open());
    assert!(bar(&f).is_none(), "a closed popup");
}

#[test]
fn geometry_scales_with_fonts_uses_both_themes_and_opens_above_when_needed() {
    // Decision 7: 3.5rem rows, 0.5rem side padding, 21rem cap and input-width minimum.
    let mut f = Fixture::new();
    f.batch("", candidates(20)).unwrap();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for font in [12, 16, 24] {
            let root = f.root.clone();
            f.cx.update(|_, cx| {
                let appearance = root.read(cx).appearance.clone();
                appearance.update(cx, |appearance, cx| {
                    appearance.set_mode(mode, cx);
                    appearance.set_fonts(
                        FontSize::new(font).unwrap(),
                        FontSize::CONTENT_DEFAULT,
                        cx,
                    );
                });
            });
            if !f.open() {
                f.key("down");
            }
            f.settle();
            let frame = f.frame();
            let input = f
                .input
                .read_with(&f.cx, |input, _| input.frame().bounds.unwrap());
            assert_eq!(frame.rows[0].bounds.size.height, px(font as f32 * 3.5));
            let padding = px((8. * font as f32 / 14.).round());
            assert_eq!(frame.padding, padding);
            let label = f.cx.debug_bounds("combo-label-0").unwrap();
            assert_eq!(label.left() - frame.rows[0].bounds.left(), padding);
            assert_eq!(frame.viewport.unwrap().size.height, px(font as f32 * 21.));
            assert_eq!(frame.max_list_height, px(font as f32 * 21.));
            assert_eq!(frame.popup, f.cx.debug_bounds("combo-popup"));
            assert!(
                frame.popup.unwrap().size.width >= input.size.width,
                "font={font}, popup={:?}, input={input:?}",
                frame.popup
            );
            assert!(frame.popup.unwrap().top() >= input.bottom());
            f.cx.update(|window, _| {
                let expected = if mode == ThemeMode::Light {
                    crate::theme::Theme::Light
                } else {
                    crate::theme::Theme::Dark
                };
                let quads = window.painted_quads();
                // GPUI paints the background and border as separate primitives.
                assert!(quads.iter().any(|quad| {
                    quad.bounds == frame.popup.unwrap().scale(window.scale_factor())
                        && quad.background
                            == expected.color(Token::ElevatedSurfaceBackground).into()
                }));
                assert!(quads.iter().any(|quad| {
                    quad.bounds == frame.popup.unwrap().scale(window.scale_factor())
                        && quad.border_color == expected.color(Token::Border)
                        && quad.border_widths.top == px(1.).scale(window.scale_factor())
                }));
            });
        }
    }
    f.root.update(&mut f.cx, |root, cx| {
        root.top = 620.;
        cx.notify();
    });
    f.settle();
    let input = f
        .input
        .read_with(&f.cx, |input, _| input.frame().bounds.unwrap());
    let popup = f.frame().popup.unwrap();
    assert!(popup.bottom() <= input.top(), "{popup:?}; {input:?}");
    assert!(popup.size.width >= input.size.width);
    f.key("up");
    f.assert_visible(19);
}

#[test]
fn blur_and_disabling_close_without_reopening_from_composition_commit() {
    // Decision 6: both blur and disable can commit text, but must leave the popup shut.
    for disable in [false, true] {
        let mut f = Fixture::new();
        f.batch("", candidates(3)).unwrap();
        f.key("down");
        f.mark("한");
        let input = f.input.clone();
        let root = f.root.clone();
        f.cx.update(|window, cx| {
            if disable {
                input.update(cx, |input, cx| input.set_disabled(true, window, cx));
            } else {
                window.focus(&root.read(cx).other.read(cx).focus_handle(cx), cx);
            }
        });
        f.draw();
        assert_eq!(f.state(), ("한".into(), None, 1..1), "disable={disable}");
        assert!(!f.open());
        assert_eq!(f.frame().content, ComboBoxContent::Closed);
        assert!(
            !f.events()
                .iter()
                .any(|event| matches!(event, ComboBoxEvent::Selected { .. }))
        );
    }
}

#[test]
fn deactivation_does_not_reopen_a_popup_when_preedit_is_committed() {
    // Decision 6: losing active focus closes even when the input's handle is retained.
    // This checks the test platform's callback, not native IME completion ordering.
    let mut f = Fixture::new();
    f.batch("", candidates(3)).unwrap();
    f.key("down");
    f.mark("한");
    f.events();
    f.cx.deactivate_window();
    f.draw();
    assert_eq!(f.state(), ("한".into(), None, 1..1));
    assert!(!f.open());
    assert!(f.events().contains(&ComboBoxEvent::OpenChanged(false)));
}
