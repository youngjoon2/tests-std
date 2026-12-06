//! The picker: frames, keys, composition, the matcher tables (S1-CG plan 1.3; package S1-G1b).
//!
//! The picker sits in a host with a second focusable element after it, so a `tab` that the
//! picker did not take would move focus there through the harness root's focus scope.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder};
use gpui::{
    Bounds, Entity, FocusHandle, Focusable, Modifiers, MouseButton, Pixels, TestAppContext, Window,
    div, prelude::*, px,
};
use hbs_ui::{
    InputError, UiAppearance,
    fixtures::picker::{expected_picker_keymap, match_cases, order_cases},
    focus_handle,
    picker::{
        PICKER_MAX_ROWS, Picker, PickerAction, PickerContent, PickerError, PickerEvent,
        PickerFrame, PickerItem, PickerItemFault, match_label,
    },
    theme::ThemeMode,
};
use std::ops::Range;

struct PickerHost {
    picker: Entity<Picker>,
    other: FocusHandle,
}

impl Render for PickerHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.picker.clone())
            .child(
                div()
                    .id("other")
                    .track_focus(&self.other)
                    .w_full()
                    .h(px(20.)),
            )
    }
}

struct Fixture {
    harness: Harness<PickerHost>,
    picker: Entity<Picker>,
    events: Recorder<PickerEvent>,
}

fn open(cx: &mut TestAppContext) -> Fixture {
    open_with(cx, &[])
}

/// A picker with focus in its field; `outer_keys` are the host's own bindings.
fn open_with(cx: &mut TestAppContext, outer_keys: &[&'static str]) -> Fixture {
    let mut harness = Harness::new(
        cx,
        outer_keys,
        |appearance: Entity<UiAppearance>, window, cx| {
            cx.new(|cx| PickerHost {
                picker: cx.new(|cx| {
                    Picker::new(
                        appearance,
                        "견본 명령 찾기",
                        "일치하는 견본 없음",
                        1,
                        window,
                        cx,
                    )
                }),
                other: focus_handle(2, cx),
            })
        },
    );
    let picker = harness.read(|host, _| host.picker.clone());
    let events = harness.record::<Picker, PickerEvent>(&picker);
    let field = harness.cx.update(|_, cx| picker.read(cx).focus_handle(cx));
    harness.focus(&field);
    Fixture {
        harness,
        picker,
        events,
    }
}

impl Fixture {
    fn set(&mut self, query: &str, items: Vec<PickerItem>) -> Result<bool, PickerError> {
        let picker = self.picker.clone();
        let answer = self
            .harness
            .cx
            .update(|_, cx| picker.update(cx, |picker, cx| picker.set_items(query, items, cx)));
        self.harness.draw();
        answer
    }

    /// Sets the field's confirmed value as typing would, and draws a frame.
    fn type_value(&mut self, value: &str) {
        let input = self.input();
        self.harness
            .cx
            .update(|window, cx| input.update(cx, |input, cx| input.set_value(value, window, cx)))
            .unwrap();
        self.harness.draw();
    }

    fn input(&mut self) -> Entity<hbs_ui::TextInput> {
        let picker = self.picker.clone();
        self.harness.cx.update(|_, cx| picker.read(cx).input())
    }

    fn frame(&mut self) -> PickerFrame {
        let picker = self.picker.clone();
        self.harness.cx.update(|_, cx| picker.read(cx).frame())
    }

    fn active(&mut self) -> Option<usize> {
        let picker = self.picker.clone();
        self.harness
            .cx
            .update(|_, cx| picker.read(cx).active_index())
    }

    fn field_focused(&mut self) -> bool {
        let picker = self.picker.clone();
        self.harness
            .cx
            .update(|window, cx| picker.read(cx).focus_handle(cx).is_focused(window))
    }

    fn other_focused(&mut self) -> bool {
        let other = self.harness.read(|host, _| host.other.clone());
        self.harness.is_focused(&other)
    }

    fn row(&mut self, index: usize) -> Bounds<Pixels> {
        self.frame()
            .rows
            .iter()
            .find(|row| row.index == index)
            .unwrap_or_else(|| panic!("row {index} is not painted"))
            .bounds
    }
}

fn items(labels: &[&'static str]) -> Vec<PickerItem> {
    labels
        .iter()
        .enumerate()
        .map(|(i, label)| PickerItem::new(format!("cmd.{i}"), *label))
        .collect()
}

/// A change that gives the second item of a set one fault.
type Change = fn(&mut PickerItem);

/// Byte ranges written as `(start, end)`, so a reversed one can be written too.
fn ranges(pairs: &[(usize, usize)]) -> Vec<Range<usize>> {
    pairs
        .iter()
        .map(|&(start, end)| Range { start, end })
        .collect()
}

fn disabled(mut item: PickerItem, reason: &'static str) -> PickerItem {
    item.disabled_reason = Some(reason.into());
    item
}

fn many(count: usize) -> Vec<PickerItem> {
    (0..count)
        .map(|i| PickerItem::new(format!("cmd.{i}"), format!("견본: 명령 {i}")))
        .collect()
}

fn confirmed(index: usize) -> PickerEvent {
    PickerEvent::Confirmed {
        index,
        id: format!("cmd.{index}").into(),
    }
}

fn assert_inside(row: Bounds<Pixels>, viewport: Bounds<Pixels>) {
    assert!(
        row.top() >= viewport.top() && row.bottom() <= viewport.bottom(),
        "row {row:?} outside {viewport:?}"
    );
}

// --- frames ------------------------------------------------------------------------------

/// BB3-UI F1 (`ux.md` 4, J57): a list longer than its twelve rows shows the kit's vertical bar
/// over the list's own viewport, sized by the rows it holds; one that fits, and a list without
/// items, shows none. Catches the list that scrolled without a bar before.
#[gpui::test]
fn a_list_longer_than_its_rows_shows_the_kit_bar(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let style = f.harness.style();
    let bar = |f: &mut Fixture| {
        let picker = f.picker.clone();
        f.harness
            .cx
            .update(|_, cx| picker.read(cx).scrollbar_frame())
    };
    assert_eq!(f.set("", many(PICKER_MAX_ROWS)), Ok(true));
    assert!(bar(&mut f).is_none(), "twelve rows fit");
    assert_eq!(f.set("", many(40)), Ok(true));
    let frame = bar(&mut f).expect("forty rows scroll with a bar");
    let viewport = f.frame().viewport.unwrap();
    let row = style.metrics.picker_row_height();
    assert_eq!(frame.viewport, PICKER_MAX_ROWS as f32 * row);
    assert_eq!(frame.content, 40. * row);
    assert!(
        frame.track.top() >= viewport.top() && frame.track.bottom() <= viewport.bottom(),
        "{frame:?} outside {viewport:?}"
    );
    assert_eq!(f.set("", Vec::new()), Ok(true));
    assert!(bar(&mut f).is_none(), "an empty list");
}

#[gpui::test]
fn fifty_thousand_items_build_only_the_rows_of_the_viewport(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", many(50_000)), Ok(true));
    let style = f.harness.style();
    let frame = f.frame();
    assert_eq!(frame.content, PickerContent::Items);
    let viewport = frame.viewport.unwrap();
    assert_eq!(
        viewport.size.height,
        px(PICKER_MAX_ROWS as f32 * style.metrics.picker_row_height()),
        "the list shows twelve rows before it scrolls"
    );
    assert!(!frame.rows.is_empty());
    assert!(
        frame.rows.len() <= PICKER_MAX_ROWS + 1,
        "{}",
        frame.rows.len()
    );
    assert!(
        frame.constructed <= frame.rows.len() + 4,
        "built {} for {} painted",
        frame.constructed,
        frame.rows.len()
    );
    for row in &frame.rows {
        assert_eq!(
            row.bounds.size.height,
            px(style.metrics.picker_row_height())
        );
        assert!(
            row.bounds.bottom() > viewport.top() && row.bounds.top() < viewport.bottom(),
            "{row:?} does not meet {viewport:?}"
        );
    }
    let bounds = frame.bounds.unwrap();
    assert!(bounds.top() <= viewport.top() && bounds.bottom() >= viewport.bottom());
    // Paging far down keeps the active row in view and the construction bounded.
    for _ in 0..40 {
        assert!(!f.harness.key("pagedown"));
    }
    let active = f.active().unwrap();
    assert!(active >= 40 * (PICKER_MAX_ROWS - 1), "{active}");
    let frame = f.frame();
    let row = frame
        .rows
        .iter()
        .find(|row| row.index == active)
        .expect("the active row is painted");
    assert!(row.active);
    assert_inside(row.bounds, frame.viewport.unwrap());
    assert!(frame.constructed <= frame.rows.len() + 4, "{frame:?}");
}

#[gpui::test]
fn the_frame_records_the_active_and_the_disabled_rows(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let mut set = items(&["탭: 저장", "탭: 닫기", "탭: 다음 탭", "탭: 이전 탭"]);
    set[0] = disabled(set[0].clone(), "쓸 수 없음(열린 문서 탭 없음)");
    set[0].hint = Some("Ctrl+S".into());
    set[3].hint = Some("Ctrl+PageUp".into());
    set[2].detail = Some("다음 탭을 활성으로 한다".into());
    assert_eq!(f.set("", set), Ok(true));
    let reason = f.harness.bounds("picker-right-0").unwrap();
    let key = f.harness.bounds("picker-right-3").unwrap();
    let name = f
        .harness
        .bounds(Box::leak(
            hbs_ui::text_selector("탭: 저장").into_boxed_str(),
        ))
        .unwrap();
    assert!(name.right() < reason.left());
    assert!((key.right() - reason.right()).abs() <= px(1.));
    assert!(
        f.harness
            .bounds(Box::leak(hbs_ui::text_selector("Ctrl+S").into_boxed_str()))
            .is_none()
    );
    let query = f.harness.bounds("picker-search").unwrap();
    assert!(
        (query.size.height
            - px(f
                .harness
                .style()
                .metrics
                .height(hbs_ui::metrics::Height::Wide)))
        .abs()
            <= px(1.)
    );
    // The first enabled item is active, not the first item.
    assert_eq!(f.active(), Some(1));
    let marks: Vec<_> = f
        .frame()
        .rows
        .iter()
        .map(|row| (row.index, row.active, row.disabled))
        .collect();
    assert_eq!(
        marks,
        [
            (0, false, true),
            (1, true, false),
            (2, false, false),
            (3, false, false)
        ]
    );
    let frame = f.frame();
    let viewport = frame.viewport.unwrap();
    assert_eq!(
        viewport.size.height,
        px(4. * f.harness.style().metrics.picker_row_height())
    );
    for pair in frame.rows.windows(2) {
        assert_eq!(pair[0].bounds.bottom(), pair[1].bounds.top(), "{pair:?}");
    }
    for row in &frame.rows {
        assert_inside(row.bounds, viewport);
    }
}

#[gpui::test]
fn the_list_follows_the_query_and_never_shows_a_late_set(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.frame().content, PickerContent::Searching);
    assert_eq!(f.active(), None);
    assert_eq!(f.set("", Vec::new()), Ok(true));
    assert_eq!(f.frame().content, PickerContent::Empty);
    assert_eq!(f.active(), None);
    assert_eq!(f.frame().rows.len(), 0);
    let viewport = f.frame().viewport.unwrap();
    assert_eq!(
        viewport.size.height,
        px(f.harness.style().metrics.picker_row_height()),
        "the empty label takes one row"
    );

    assert_eq!(f.set("", items(&["가", "나"])), Ok(true));
    f.type_value("가");
    assert_eq!(f.events.take(), [PickerEvent::QueryChanged("가".into())]);
    assert_eq!(f.frame().content, PickerContent::Searching);
    assert_eq!(f.active(), None, "the set of the old query is not shown");
    assert!(f.frame().rows.is_empty());
    // An answer for another value is late.
    assert_eq!(f.set("", items(&["가", "나"])), Ok(false));
    assert_eq!(f.frame().content, PickerContent::Searching);
    assert_eq!(f.set("가", items(&["가"])), Ok(true));
    assert_eq!(f.frame().content, PickerContent::Items);
    assert_eq!(f.active(), Some(0));
    // Back to the first value: its earlier set does not come back.
    f.type_value("");
    assert_eq!(f.frame().content, PickerContent::Searching);
    assert_eq!(f.active(), None);
}

#[gpui::test]
fn a_value_answered_in_the_same_update_keeps_its_set(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let picker = f.picker.clone();
    f.harness.cx.update(|window, cx| {
        let input = picker.read(cx).input();
        input
            .update(cx, |input, cx| input.set_value("저장", window, cx))
            .unwrap();
        let answer = picker.update(cx, |picker, cx| {
            picker.set_items("저장", items(&["탭: 저장"]), cx)
        });
        assert_eq!(answer, Ok(true));
    });
    f.harness.draw();
    // The change event of the value arrives after the answer and keeps it.
    assert_eq!(f.events.take(), [PickerEvent::QueryChanged("저장".into())]);
    assert_eq!(f.frame().content, PickerContent::Items);
    assert_eq!(f.active(), Some(0));
}

#[gpui::test]
fn a_set_with_a_fault_is_refused_as_a_whole_and_changes_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", items(&["가", "나"])), Ok(true));
    assert!(!f.harness.key("down"));
    let before = (f.active(), f.frame());
    let with = |change: Change| {
        let mut set = items(&["탭: 저장", "탭: 닫기"]);
        change(&mut set[1]);
        set
    };
    // "탭: 닫기": 탭 is bytes 0..3, ':' 3, space 4, 닫 5..8, 기 8..11.
    let cases: [(Change, PickerItemFault); 10] = [
        (
            |item| item.label = "탭:\n닫기".into(),
            PickerItemFault::Multiline,
        ),
        (
            |item| item.detail = Some("설명\r".into()),
            PickerItemFault::Multiline,
        ),
        (
            |item| item.hint = Some("Ctrl\n+W".into()),
            PickerItemFault::Multiline,
        ),
        (
            |item| item.disabled_reason = Some("이유\n둘".into()),
            PickerItemFault::Multiline,
        ),
        (
            |item| item.disabled_reason = Some(" \t".into()),
            PickerItemFault::MissingDisabledReason,
        ),
        (
            |item| item.matches = ranges(&[(8, 5)]),
            PickerItemFault::ReversedRange,
        ),
        (
            |item| item.matches = ranges(&[(5, 99)]),
            PickerItemFault::OutsideLabel,
        ),
        (
            |item| item.matches = ranges(&[(1, 3)]),
            PickerItemFault::CharacterBoundary,
        ),
        (
            |item| item.matches = ranges(&[(5, 8), (0, 3)]),
            PickerItemFault::RangeOrder,
        ),
        (
            |item| item.matches = ranges(&[(0, 8), (5, 11)]),
            PickerItemFault::RangeOrder,
        ),
    ];
    for (change, fault) in cases {
        assert_eq!(
            f.set("", with(change)),
            Err(PickerError::Item { index: 1, fault }),
            "{fault:?}"
        );
        assert_eq!((f.active(), f.frame()), before, "{fault:?}");
    }
    // The set is checked before the query: a late set with a fault is refused too.
    assert_eq!(
        f.set("늦은 값", with(|item| item.label = "\n".into())),
        Err(PickerError::Item {
            index: 1,
            fault: PickerItemFault::Multiline
        })
    );
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn every_matcher_answer_is_accepted_as_item_matches(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let set: Vec<PickerItem> = match_cases()
        .into_iter()
        .enumerate()
        .filter_map(|(i, case)| {
            let found = match_label(case.query, case.label)?;
            let mut item = PickerItem::new(format!("cmd.{i}"), case.label);
            item.matches = found.ranges;
            Some(item)
        })
        .collect();
    assert!(set.iter().any(|item| item.matches.len() > 1));
    let count = set.len();
    assert_eq!(f.set("", set), Ok(true));
    assert_eq!(f.frame().rows.len(), count.min(PICKER_MAX_ROWS));
}

#[gpui::test]
fn the_order_cases_are_shown_in_the_order_the_caller_gives(cx: &mut TestAppContext) {
    let mut f = open(cx);
    for case in order_cases() {
        f.type_value(case.query);
        let set: Vec<PickerItem> = case
            .order
            .iter()
            .map(|label| {
                let mut item = PickerItem::new(*label, *label);
                if !case.query.is_empty() {
                    item.matches = match_label(case.query, label).unwrap().ranges;
                }
                item
            })
            .collect();
        assert_eq!(f.set(case.query, set), Ok(true), "{:?}", case.query);
        let shown: Vec<usize> = f.frame().rows.iter().map(|row| row.index).collect();
        assert_eq!(
            shown,
            (0..case.order.len()).collect::<Vec<_>>(),
            "{:?}",
            case.query
        );
        let content = if case.order.is_empty() {
            PickerContent::Empty
        } else {
            PickerContent::Items
        };
        assert_eq!(f.frame().content, content, "{:?}", case.query);
    }
}

// --- keys --------------------------------------------------------------------------------

#[gpui::test]
fn every_row_of_the_picker_keymap_performs_its_action(cx: &mut TestAppContext) {
    let mut f = open(cx);
    for (key, action, _) in expected_picker_keymap() {
        assert_eq!(f.set("", many(40)), Ok(true));
        // Start in the middle of the second page, so that every move is visible.
        for _ in 0..15 {
            f.harness.key("down");
        }
        assert_eq!(f.active(), Some(15));
        f.events.take();
        assert!(!f.harness.key(key), "{key} is taken by the picker");
        let seen = (f.active(), f.events.take());
        let expected = match action {
            PickerAction::Next => (Some(16), vec![]),
            PickerAction::Previous => (Some(14), vec![]),
            PickerAction::PageDown => (Some(15 + PICKER_MAX_ROWS), vec![]),
            PickerAction::PageUp => (Some(15 - PICKER_MAX_ROWS), vec![]),
            PickerAction::Confirm => (Some(15), vec![confirmed(15)]),
            PickerAction::Dismiss => (Some(15), vec![PickerEvent::Dismissed]),
        };
        assert_eq!(seen, expected, "{key}");
        assert!(f.field_focused(), "{key}");
    }
}

#[gpui::test]
fn the_arrows_move_over_enabled_items_and_stop_at_the_ends(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let mut set = items(&["가", "나", "다", "라", "마"]);
    set[1] = disabled(set[1].clone(), "쓸 수 없음(견본)");
    set[4] = disabled(set[4].clone(), "쓸 수 없음(견본)");
    assert_eq!(f.set("", set), Ok(true));
    let mut seen = vec![f.active()];
    for key in ["down", "down", "down", "up", "up", "up"] {
        assert!(!f.harness.key(key));
        seen.push(f.active());
    }
    assert_eq!(
        seen,
        [0, 2, 3, 3, 2, 0, 0].map(Some),
        "disabled items are skipped and the ends stop"
    );
    // A page that ends on a disabled item stops at the enabled one before it.
    assert!(!f.harness.key("pagedown"));
    assert_eq!(f.active(), Some(3));
    assert!(!f.harness.key("pageup"));
    assert_eq!(f.active(), Some(0));
    assert!(f.events.take().is_empty(), "moving confirms nothing");
}

#[gpui::test]
fn the_keys_do_nothing_without_an_active_item_and_typing_confirms_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    // Searching: no set for the current value.
    for key in ["down", "up", "pagedown", "pageup", "enter"] {
        assert!(!f.harness.key(key), "{key}");
    }
    assert_eq!(f.active(), None);
    assert!(f.events.take().is_empty());
    // Only disabled items.
    assert_eq!(
        f.set(
            "",
            vec![disabled(PickerItem::new("a", "가"), "쓸 수 없음(견본)")]
        ),
        Ok(true)
    );
    assert_eq!(f.active(), None);
    assert!(!f.harness.key("enter"));
    assert!(f.events.take().is_empty());
    // Typing changes the query and runs nothing, even with one matching item.
    assert_eq!(f.set("", items(&["ab"])), Ok(true));
    f.harness.keys("a b");
    assert_eq!(
        f.events.take(),
        [
            PickerEvent::QueryChanged("a".into()),
            PickerEvent::QueryChanged("ab".into())
        ]
    );
    // `home` and `end` stay caret keys of the field.
    let input = f.input();
    assert!(!f.harness.key("home"));
    assert_eq!(
        f.harness
            .cx
            .update(|_, cx| input.read(cx).selection_utf16()),
        0..0
    );
    assert!(!f.harness.key("end"));
    assert_eq!(
        f.harness
            .cx
            .update(|_, cx| input.read(cx).selection_utf16()),
        2..2
    );
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn tab_and_shift_tab_are_taken_and_focus_stays_in_the_field(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", items(&["가", "나"])), Ok(true));
    for key in ["tab", "shift-tab", "tab"] {
        assert!(!f.harness.key(key), "{key}");
        assert!(f.field_focused(), "{key}");
        assert!(!f.other_focused(), "{key}");
    }
    assert_eq!(f.active(), Some(0));
    assert!(f.events.take().is_empty());
}

#[gpui::test]
fn tab_during_a_composition_commits_it_and_focus_stays(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", items(&["한글"])), Ok(true));
    let input = f.input();
    for step in ["ㅎ", "하", "한"] {
        f.harness.mark(&input, None, step, Some(1..1));
    }
    f.harness.draw();
    assert!(f.events.take().is_empty(), "composing changes no query");
    assert!(!f.harness.key("tab"), "the picker takes tab");
    f.harness
        .cx
        .update(|window, cx| window.simulate_next_frame(cx));
    f.harness.draw();
    f.harness.cx.update(|_, cx| {
        let input = input.read(cx);
        assert_eq!(input.value(), "한");
        assert_eq!(input.composition(), None);
    });
    assert!(f.field_focused());
    assert!(!f.other_focused());
    assert_eq!(f.events.take(), [PickerEvent::QueryChanged("한".into())]);
    // After the composition the keys act again.
    assert_eq!(f.set("한", items(&["한글", "한국"])), Ok(true));
    assert!(!f.harness.key("down"));
    assert_eq!(f.active(), Some(1));
}

#[gpui::test]
fn no_picker_key_acts_during_a_composition(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", items(&["가", "나", "다"])), Ok(true));
    let input = f.input();
    f.harness.mark(&input, None, "ㄱ", Some(1..1));
    f.harness.draw();
    for key in ["down", "pagedown", "enter", "escape", "up"] {
        f.harness.key(key);
        assert_eq!(f.active(), Some(0), "{key}");
    }
    assert!(f.events.take().is_empty());
    f.harness
        .cx
        .update(|_, cx| assert_eq!(input.read(cx).composition(), Some("ㄱ")));
}

// --- pointer -----------------------------------------------------------------------------

#[gpui::test]
fn a_press_on_an_enabled_row_confirms_it_and_focus_stays_in_the_field(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let mut set = items(&["가", "나", "다"]);
    set[2] = disabled(set[2].clone(), "쓸 수 없음(견본)");
    assert_eq!(f.set("", set), Ok(true));
    let second = f.row(1);
    f.harness.click(second.center(), Modifiers::none());
    assert_eq!(f.events.take(), [confirmed(1)]);
    assert_eq!(f.active(), Some(1));
    assert!(f.field_focused());
    let third = f.row(2);
    f.harness.click(third.center(), Modifiers::none());
    assert!(
        f.events.take().is_empty(),
        "a disabled row is not confirmed"
    );
    assert_eq!(f.active(), Some(1));
    // A press on a row of a set that is replaced before the release confirms nothing.
    let first = f.row(0);
    f.harness
        .cx
        .simulate_mouse_down(first.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(f.set("", items(&["라", "마"])), Ok(true));
    f.harness
        .cx
        .simulate_mouse_up(first.center(), MouseButton::Left, Modifiers::none());
    f.harness.draw();
    assert!(f.events.take().is_empty());
    assert!(f.field_focused());
}

#[gpui::test]
fn a_disabled_field_makes_the_picker_inert(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", items(&["가", "나"])), Ok(true));
    let input = f.input();
    f.harness
        .cx
        .update(|window, cx| input.update(cx, |input, cx| input.set_disabled(true, window, cx)));
    f.harness.draw();
    for key in ["down", "enter", "escape"] {
        f.harness.key(key);
    }
    let row = f.row(1);
    f.harness.click(row.center(), Modifiers::none());
    assert_eq!(f.active(), Some(0));
    assert!(f.events.take().is_empty());
}

// --- the field, the fonts, the host ------------------------------------------------------

#[gpui::test]
fn the_refusals_of_the_field_are_events_of_the_picker(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let input = f.input();
    let answer = f
        .harness
        .cx
        .update(|window, cx| input.update(cx, |input, cx| input.set_value("가\n나", window, cx)));
    assert_eq!(answer, Err(InputError::Multiline));
    f.harness.draw();
    assert_eq!(
        f.events.take(),
        [PickerEvent::Rejected(InputError::Multiline)]
    );
}

#[gpui::test]
fn the_rows_scale_with_the_font_and_survive_a_theme_change(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.set("", many(30)), Ok(true));
    for font in [12, 24, 16] {
        f.harness.fonts(font, font);
        let frame = f.frame();
        let row = (24. * font as f32 / 14.).round();
        assert_eq!(f.harness.style().metrics.picker_row_height(), row);
        let row = px(row);
        let pixel = f.harness.cx.update(|w, _| px(1. / w.scale_factor()));
        assert!(
            (frame.rows[0].bounds.size.height - row).abs() <= pixel,
            "font {font}"
        );
        let height = frame.viewport.unwrap().size.height;
        assert!(
            (height - row * PICKER_MAX_ROWS as f32).abs() <= pixel,
            "font {font}: {height:?}"
        );
    }
    f.harness.mode(ThemeMode::Dark);
    assert_eq!(f.active(), Some(0));
    assert_eq!(f.frame().content, PickerContent::Items);
}

#[gpui::test]
fn a_binding_of_the_host_still_runs_from_the_field(cx: &mut TestAppContext) {
    let mut f = open_with(cx, &["f5"]);
    assert_eq!(f.set("", items(&["가"])), Ok(true));
    assert!(!f.harness.key("f5"));
    assert_eq!(f.harness.outer_actions(), 1);
    assert!(f.events.take().is_empty());
}
