//! The widened tab strip: dirty and close marks, causes of a selection, paging marks (S1-CG
//! plan 1.3; package S1-G1b). Contract 28 (package S2-G1, `hbs_ui.md` 28.11): a press on the
//! tab that is selected already says so with `changed: false`.
//!
//! The harness window is 50 UI rem wide, so the strip shows four tabs
//! of 10 rem between its two paging controls, and the twelve tab items of the fixture make
//! three pages: 0..4, 4..8, 8..12. Dirty items are 1, 6 and 11.
//
// The windowless test pattern follows https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{app/test_context.rs,window.rs}
// (Apache-2.0), as `../support/mod.rs` does. See ../../NOTICE.md.

use crate::support::{Harness, Recorder};
use gpui::{Modifiers, Pixels, Point, SharedString, TestAppContext, point, prelude::*, px, size};
use hbs_ui::{
    fixtures::rows::tab_items,
    tabs::{
        TabBar, TabCloseRequested, TabFrame, TabItem, TabItemError, TabSelectCause, TabSelected,
        TabStripFrame,
    },
};

struct Fixture {
    harness: Harness<TabBar>,
    selections: Recorder<TabSelected>,
    closes: Recorder<TabCloseRequested>,
}

/// A strip of the fixture's tab items, measured and paged.
fn open(cx: &mut TestAppContext) -> Fixture {
    let mut harness = Harness::new(cx, &[], |appearance, _, cx| {
        cx.new(|cx| TabBar::new(Vec::new(), appearance, 1, cx))
    });
    let width = harness.style().metrics.rem_pixels(50.);
    harness.resize(size(px(width), px(240.)));
    let bar = harness.part.clone();
    let selections = harness.record::<TabBar, TabSelected>(&bar);
    let closes = harness.record::<TabBar, TabCloseRequested>(&bar);
    let mut f = Fixture {
        harness,
        selections,
        closes,
    };
    f.set_items(tab_items()).unwrap();
    f
}

impl Fixture {
    fn set_items(&mut self, items: Vec<TabItem>) -> Result<(), TabItemError> {
        let answer = self
            .harness
            .update(|bar, window, cx| bar.set_items(items, window, cx));
        // The first frame measures the strip; the second pages with its width.
        self.harness.draw();
        self.harness.draw();
        answer
    }

    fn frame(&mut self) -> TabStripFrame {
        self.harness.read(|bar, _| bar.frame())
    }

    fn tab(&mut self, index: usize) -> TabFrame {
        self.frame()
            .tabs
            .into_iter()
            .find(|tab| tab.index == index)
            .unwrap_or_else(|| panic!("tab {index} is not painted"))
    }

    /// Shows the page of `index` without focus or event.
    fn show(&mut self, index: usize) {
        self.harness
            .update(|bar, _, cx| bar.set_selected(index, cx))
            .unwrap();
        self.harness.draw();
    }

    fn hover(&mut self, position: Point<Pixels>) {
        self.harness
            .cx
            .simulate_mouse_move(position, None, Modifiers::none());
        self.harness.draw();
    }

    /// The tabs that painted a close mark.
    fn close_marks(&mut self) -> Vec<usize> {
        self.frame()
            .tabs
            .iter()
            .filter(|tab| tab.close_mark.is_some())
            .map(|tab| tab.index)
            .collect()
    }
}

#[gpui::test]
fn the_fixture_strip_shows_three_pages_of_four(cx: &mut TestAppContext) {
    let mut f = open(cx);
    assert_eq!(f.harness.read(|bar, _| bar.visible_range()), 0..4);
    assert_eq!(f.harness.read(|bar, _| bar.items().to_vec()), tab_items());
    f.show(5);
    assert_eq!(f.harness.read(|bar, _| bar.visible_range()), 4..8);
    f.show(11);
    assert_eq!(f.harness.read(|bar, _| bar.visible_range()), 8..12);
}

#[gpui::test]
fn items_with_marks_record_their_dirty_marks_and_keep_their_width(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let frame = f.frame();
    let dirty: Vec<usize> = frame
        .tabs
        .iter()
        .filter(|tab| tab.dirty_mark.is_some())
        .map(|tab| tab.index)
        .collect();
    assert_eq!(dirty, [1]);
    assert!(f.close_marks().is_empty(), "no pointer, no close mark");
    let tab_width = px(f.harness.style().metrics.tab_width());
    for tab in &frame.tabs {
        assert_eq!(tab.bounds.size.width, tab_width, "{tab:?}");
    }
    // The dirty mark lies inside its tab, left of the label's middle.
    let one = f.tab(1);
    let mark = one.dirty_mark.unwrap();
    assert!(
        mark.left() >= one.bounds.left()
            && mark.right() < one.bounds.center().x
            && mark.top() >= one.bounds.top()
            && mark.bottom() <= one.bounds.bottom(),
        "{mark:?} in {:?}",
        one.bounds
    );
    // The mark is kept while the tab is selected, and cleaning the item removes only the
    // mark: the tab keeps its place and width.
    f.show(1);
    assert!(
        f.tab(1).dirty_mark.is_some(),
        "the selected dirty tab keeps its mark"
    );
    let mut items = tab_items();
    items[1].dirty = false;
    f.set_items(items).unwrap();
    let clean = f.tab(1);
    assert_eq!(clean.dirty_mark, None);
    assert_eq!(clean.bounds, one.bounds);
}

#[gpui::test]
fn the_close_mark_shows_while_the_pointer_is_over_a_closable_tab(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let first = f.tab(0).bounds;
    f.hover(first.center());
    assert_eq!(f.close_marks(), [0]);
    let close = f.tab(0).close_mark.unwrap();
    assert!(
        close.left() > first.center().x && close.right() <= first.right(),
        "the close mark is right of the label: {close:?} in {first:?}"
    );
    // A dirty tab keeps its dirty mark while the pointer is over it.
    let second = f.tab(1).bounds;
    f.hover(second.center());
    assert_eq!(f.close_marks(), [1]);
    assert!(f.tab(1).dirty_mark.is_some());
    assert_eq!(f.tab(1).bounds, second, "the marks change no width");
    // A tab that cannot be closed shows no close mark.
    f.show(4);
    let settings = f.tab(4).bounds;
    f.hover(settings.center());
    assert!(f.close_marks().is_empty());
    let next = f.tab(5).bounds;
    f.hover(next.center());
    assert_eq!(f.close_marks(), [5]);
    // The pointer leaves the strip.
    f.hover(point(next.center().x, px(300.)));
    assert!(f.close_marks().is_empty());
}

#[gpui::test]
fn a_press_on_the_close_mark_asks_to_close_and_selects_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let third = f.tab(2).bounds;
    f.hover(third.center());
    let close = f.tab(2).close_mark.unwrap();
    f.harness.click(close.center(), Modifiers::none());
    assert_eq!(f.closes.take(), [TabCloseRequested { index: 2 }]);
    assert!(
        f.selections.take().is_empty(),
        "the close mark does not select"
    );
    assert_eq!(f.harness.read(|bar, _| bar.selected()), Some(0));
    assert_eq!(
        f.harness.read(|bar, _| bar.items().len()),
        12,
        "the strip removes nothing itself"
    );
    // A press on the label of the same tab selects it, with the cause `Pointer`.
    f.harness.click(third.center(), Modifiers::none());
    assert_eq!(
        f.selections.take(),
        [TabSelected {
            index: 2,
            cause: TabSelectCause::Pointer,
            changed: true,
        }]
    );
    assert!(f.closes.take().is_empty());
}

#[gpui::test]
fn a_dirty_tab_beside_the_page_marks_that_paging_control(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let sides = |f: &mut Fixture| {
        let frame = f.frame();
        (
            frame.dirty_before,
            frame.dirty_after,
            f.harness.bounds("tabs-previous-dirty").is_some(),
            f.harness.bounds("tabs-next-dirty").is_some(),
        )
    };
    // 0..4 holds 1; 6 and 11 lie after.
    assert_eq!(sides(&mut f), (false, true, false, true));
    // 4..8 holds 6; 1 lies before, 11 after.
    f.show(5);
    assert_eq!(sides(&mut f), (true, true, true, true));
    // 8..12 holds 11; 1 and 6 lie before.
    f.show(9);
    assert_eq!(sides(&mut f), (true, false, true, false));
    // Each mark sits on its paging control.
    let previous = f.harness.bounds("tabs-previous").unwrap();
    let mark = f.harness.bounds("tabs-previous-dirty").unwrap();
    assert!(
        mark.left() >= previous.left()
            && mark.right() <= previous.right()
            && mark.top() >= previous.top()
            && mark.bottom() <= previous.bottom(),
        "{mark:?} on {previous:?}"
    );
    // No dirty item, no paging mark.
    let clean: Vec<TabItem> = tab_items()
        .into_iter()
        .map(|item| TabItem {
            dirty: false,
            ..item
        })
        .collect();
    f.set_items(clean).unwrap();
    assert_eq!(sides(&mut f), (false, false, false, false));
}

#[gpui::test]
fn set_items_refuses_an_empty_label_and_keeps_the_strip(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let before = (f.harness.read(|bar, _| bar.items().to_vec()), f.frame());
    for (index, label) in [(3, "  "), (0, ""), (11, "\t")] {
        let mut items = tab_items();
        items[index].label = SharedString::new_static(label);
        assert_eq!(
            f.set_items(items),
            Err(TabItemError::EmptyLabel { index }),
            "{label:?}"
        );
        assert_eq!(
            (f.harness.read(|bar, _| bar.items().to_vec()), f.frame()),
            before
        );
    }
}

#[gpui::test]
fn set_items_keeps_the_selection_and_focus_rules_of_set_tabs(cx: &mut TestAppContext) {
    let mut f = open(cx);
    f.harness
        .update(|bar, window, cx| bar.select(10, window, cx))
        .unwrap();
    f.harness.draw();
    f.selections.take();
    let strip = f.harness.read(|bar, _| bar.focus_handle());
    assert!(f.harness.is_focused(&strip));
    f.set_items(tab_items()[..5].to_vec()).unwrap();
    assert_eq!(f.harness.read(|bar, _| bar.selected()), Some(4));
    assert!(f.harness.is_focused(&strip));
    f.set_items(tab_items()[..5].to_vec()).unwrap();
    assert_eq!(
        f.harness.read(|bar, _| bar.selected()),
        Some(4),
        "the same index when it exists"
    );
    f.set_items(Vec::new()).unwrap();
    assert_eq!(f.harness.read(|bar, _| bar.selected()), None);
    assert!(f.harness.is_focused(&strip));
    assert!(
        f.selections.take().is_empty(),
        "replacing the set is no selection event"
    );
}

#[gpui::test]
fn paging_through_marked_tabs_keeps_the_focus_on_the_paging_control(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let next = f.harness.bounds("tabs-next").unwrap();
    f.harness.click(next.center(), Modifiers::none());
    assert_eq!(
        f.selections.take(),
        [TabSelected {
            index: 4,
            cause: TabSelectCause::Paging,
            changed: true,
        }]
    );
    let strip = f.harness.read(|bar, _| bar.focus_handle());
    assert!(!f.harness.is_focused(&strip));
    assert!(!f.harness.key("enter"));
    assert_eq!(
        f.selections.take(),
        [TabSelected {
            index: 8,
            cause: TabSelectCause::Paging,
            changed: true,
        }]
    );
    assert_eq!(f.harness.read(|bar, _| bar.visible_range()), 8..12);
    // The paging control selects the first tab of its page: the dirty mark of that page
    // stays on its tab.
    assert!(f.tab(11).dirty_mark.is_some());
}

#[gpui::test]
fn labels_from_set_tabs_are_drawn_without_marks_again(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let labels: Vec<SharedString> = tab_items().into_iter().map(|item| item.label).collect();
    f.harness
        .update(|bar, window, cx| bar.set_tabs(labels.clone(), window, cx));
    f.harness.draw();
    let first = f.tab(0).bounds;
    f.hover(first.center());
    let frame = f.frame();
    assert!(
        frame
            .tabs
            .iter()
            .all(|tab| tab.dirty_mark.is_none() && tab.close_mark.is_none())
    );
    assert!(!frame.dirty_before && !frame.dirty_after);
    assert_eq!(
        f.harness.read(|bar, _| bar.items().to_vec()),
        labels.into_iter().map(TabItem::new).collect::<Vec<_>>()
    );
}

#[gpui::test]
fn the_marks_follow_the_font(cx: &mut TestAppContext) {
    let mut f = open(cx);
    for font in [12, 24, 16] {
        f.harness.fonts(font, font);
        f.harness.draw();
        let tab = f.tab(1);
        let mark = tab.dirty_mark.unwrap();
        assert_eq!(
            mark.size.width,
            px((8. * font as f32 / 14.).round()),
            "font {font}"
        );
        assert_eq!(
            tab.bounds.size.height,
            px((28. * font as f32 / 14.).round()),
            "font {font}"
        );
    }
}

// ---- contract 28 (28.11): a press on the selected tab ----

fn selected(index: usize, cause: TabSelectCause, changed: bool) -> [TabSelected; 1] {
    [TabSelected {
        index,
        cause,
        changed,
    }]
}

#[gpui::test]
fn a_press_on_the_selected_tab_says_it_changed_nothing(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let strip = f.harness.read(|bar, _| bar.focus_handle());
    let first = f.tab(0).bounds;
    assert_eq!(f.harness.read(|bar, _| bar.selected()), Some(0));
    for _ in 0..2 {
        f.harness.click(first.center(), Modifiers::none());
        assert_eq!(
            f.selections.take(),
            selected(0, TabSelectCause::Pointer, false)
        );
        assert_eq!(f.harness.read(|bar, _| bar.selected()), Some(0));
        assert!(f.harness.is_focused(&strip));
    }
    // A press on another tab is a change; pressing it again is not.
    let third = f.tab(2).bounds;
    f.harness.click(third.center(), Modifiers::none());
    assert_eq!(
        f.selections.take(),
        selected(2, TabSelectCause::Pointer, true)
    );
    f.harness.click(third.center(), Modifiers::none());
    assert_eq!(
        f.selections.take(),
        selected(2, TabSelectCause::Pointer, false)
    );
    assert!(f.closes.take().is_empty());
}

#[gpui::test]
fn keys_paging_and_select_send_only_changes(cx: &mut TestAppContext) {
    let mut f = open(cx);
    let first = f.tab(0).bounds;
    f.harness.click(first.center(), Modifiers::none());
    let _ = f.selections.take();
    // `home` on the first tab changes nothing and says nothing.
    assert!(!f.harness.key("home"));
    assert!(f.selections.take().is_empty());
    assert!(!f.harness.key("right"));
    assert_eq!(
        f.selections.take(),
        selected(1, TabSelectCause::Keyboard, true)
    );
    // `select` of the selected tab says nothing; of another, it is a change.
    f.harness
        .update(|bar, window, cx| bar.select(1, window, cx))
        .unwrap();
    assert!(f.selections.take().is_empty());
    f.harness
        .update(|bar, window, cx| bar.select(3, window, cx))
        .unwrap();
    assert_eq!(
        f.selections.take(),
        selected(3, TabSelectCause::Program, true)
    );
    let next = f.harness.bounds("tabs-next").unwrap();
    f.harness.click(next.center(), Modifiers::none());
    assert_eq!(
        f.selections.take(),
        selected(4, TabSelectCause::Paging, true)
    );
}

/// Review L18 (package UXR-VIS): the first closable tab after the strip's fixed tabs draws the
/// boundary between the two groups at its start; a page without that place draws none. Catches
/// a strip whose fixed tabs read as documents.
#[gpui::test]
fn a_line_parts_the_fixed_tabs_from_the_documents(cx: &mut TestAppContext) {
    let mut f = open(cx);
    // Item 4 (`설정`) is not closable, item 5 is: page 4..8 holds the boundary.
    f.show(5);
    let boundary = f
        .harness
        .bounds("tab-group-boundary")
        .expect("the boundary before the first document after the fixed tab");
    let document = f.tab(5).bounds;
    assert!((boundary.left() - document.left()).abs() <= px(1.));
    assert!((boundary.size.height - document.size.height).abs() <= px(2.));
    assert_eq!(boundary.size.width, px(1.));
    // Page 0..4: closable tabs only, no boundary.
    f.show(0);
    assert!(f.harness.bounds("tab-group-boundary").is_none());
}
