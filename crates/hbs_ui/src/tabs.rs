// Focus and paint-probe primitives adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/tab_stop.rs and crates/gpui/src/elements/canvas.rs
// (Apache-2.0). Paging, selection and bounded construction are original.
// See ../NOTICE.md.
//
// Contract 46 widens the strip (S1-CG plan 3.5): items with a tooltip, a dirty flag and a
// close mark, the cause of a selection, a selection that takes no focus, and a frame
// record. Items with marks come through `set_items`, which answers with the stage stub of
// `TabItemError` until package S1-G1b fills it and draws the marks.
use crate::{
    Tooltip, TruncatedLabel, UiAppearance, focus_handle, icons::Icon, metrics::FONT_FAMILY,
    theme::Token,
};
use gpui::{
    Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, Render, SharedString, Window,
    canvas, div, prelude::*, px,
};
use std::{
    cell::{Cell, RefCell},
    fmt,
    ops::Range,
    rc::Rc,
};

/// The tooltip line of a dirty item and of a paging control with a dirty item on its side
/// (`ux.md` 3, the state word of a document).
pub const TAB_DIRTY_TOOLTIP: &str = "저장 안 됨";
/// The tooltip of the close mark.
pub const TAB_CLOSE_TOOLTIP: &str = "닫기";

/// Why the selection changed, so that a host can tell a click from strip navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabSelectCause {
    /// A click on a tab. Focus is on the strip.
    Pointer,
    /// `left`, `right`, `home` or `end` in the strip. Focus is on the strip.
    Keyboard,
    /// A paging control, by click or by key. Focus stays on the paging control.
    Paging,
    /// [`TabBar::select`]. Focus is on the strip.
    Program,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabSelected {
    pub index: usize,
    pub cause: TabSelectCause,
}

/// One tab. [`TabBar::new`] and [`TabBar::set_tabs`] make items that are neither dirty nor
/// closable and have no tooltip of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    pub label: SharedString,
    /// The first line of the tab's tooltip; the whole label when `None`.
    pub tooltip: Option<SharedString>,
    pub dirty: bool,
    pub closable: bool,
}

impl TabItem {
    /// An item that is not dirty, not closable and has no tooltip of its own.
    pub fn new(label: impl Into<SharedString>) -> TabItem {
        TabItem {
            label: label.into(),
            tooltip: None,
            dirty: false,
            closable: false,
        }
    }
}

/// A click on the close mark of the item `index`. The strip removes nothing itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabCloseRequested {
    pub index: usize,
}

/// One tab painted in a frame. A mark is `Some` when it was painted in that frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub selected: bool,
    pub dirty_mark: Option<Bounds<Pixels>>,
    pub close_mark: Option<Bounds<Pixels>>,
}

/// What the last paint submitted; not a reading of the screen. `tabs` holds the painted
/// tabs only. `dirty_before` and `dirty_after`: a dirty item lies before or after the
/// visible page, so the paging control of that side carries the dirty mark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabStripFrame {
    pub tabs: Vec<TabFrame>,
    pub dirty_before: bool,
    pub dirty_after: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabItemError {
    /// The item `index` has a label that is empty or only white space.
    EmptyLabel { index: usize },
    /// Contract 46 skeleton: the body comes with package S1-G1b.
    NotInThisStage,
}

impl fmt::Display for TabItemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLabel { index } => write!(f, "탭 {index}의 제목이 비어 있습니다"),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for TabItemError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabIndexError {
    pub index: usize,
    pub len: usize,
}

impl fmt::Display for TabIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "tab index {} is outside a set of {} tabs",
            self.index, self.len
        )
    }
}

impl std::error::Error for TabIndexError {}

/// A paged strip. One roving focus stays on the strip as its visible page changes.
/// Items are supplied before rendering; only the visible page creates elements.
pub struct TabBar {
    items: Vec<TabItem>,
    /// The indices of the dirty items, ascending; prepared when the items change, so that a
    /// frame finds dirty items beside the visible page without walking all items.
    dirty: Vec<usize>,
    selected: Option<usize>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    previous_focus: FocusHandle,
    next_focus: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    visible: Range<usize>,
    frame: Rc<RefCell<TabStripFrame>>,
}

impl EventEmitter<TabSelected> for TabBar {}
impl EventEmitter<TabCloseRequested> for TabBar {}

impl TabBar {
    pub fn new(
        labels: Vec<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let items: Vec<TabItem> = labels.into_iter().map(TabItem::new).collect();
        Self {
            selected: if items.is_empty() { None } else { Some(0) },
            dirty: dirty_indices(&items),
            items,
            appearance,
            focus: focus_handle(tab_index, cx),
            previous_focus: focus_handle(tab_index, cx),
            next_focus: focus_handle(tab_index, cx),
            bounds: Rc::new(Cell::new(None)),
            visible: 0..0,
            frame: Rc::new(RefCell::new(TabStripFrame::default())),
        }
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }
    pub fn visible_range(&self) -> Range<usize> {
        self.visible.clone()
    }
    pub fn items(&self) -> &[TabItem] {
        &self.items
    }
    pub fn frame(&self) -> TabStripFrame {
        self.frame.borrow().clone()
    }

    /// Selects an item, focuses the strip and emits `TabSelected` with the cause
    /// `Program` when the selection changed.
    pub fn select(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabIndexError> {
        self.select_by(index, TabSelectCause::Program, window, cx)
    }

    /// Changes the selection without taking focus and without an event: a host keeps the
    /// strip in step with what it activated itself.
    pub fn set_selected(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), TabIndexError> {
        self.check_index(index)?;
        self.selected = Some(index);
        cx.notify();
        Ok(())
    }

    /// Replacing the set keeps the same index when possible, otherwise its last item.
    /// The strip focus survives replacement, including an empty set.
    pub fn set_tabs(
        &mut self,
        labels: Vec<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let had_focus = self.focus.contains_focused(window, cx)
            || self.previous_focus.is_focused(window)
            || self.next_focus.is_focused(window);
        self.items = labels.into_iter().map(TabItem::new).collect();
        self.dirty = dirty_indices(&self.items);
        self.selected = if self.items.is_empty() {
            None
        } else {
            Some(self.selected.unwrap_or(0).min(self.items.len() - 1))
        };
        if had_focus {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    /// Replaces the set with items that may be dirty, closable and have a tooltip. Refused
    /// as a whole when an item's label is empty or only white space. Selection and focus
    /// follow the rules of `set_tabs`.
    pub fn set_items(
        &mut self,
        _items: Vec<TabItem>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabItemError> {
        Err(TabItemError::NotInThisStage)
    }

    fn check_index(&self, index: usize) -> Result<(), TabIndexError> {
        if index < self.items.len() {
            Ok(())
        } else {
            Err(TabIndexError {
                index,
                len: self.items.len(),
            })
        }
    }

    fn select_by(
        &mut self,
        index: usize,
        cause: TabSelectCause,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabIndexError> {
        self.check_index(index)?;
        let changed = self.selected != Some(index);
        self.selected = Some(index);
        // A paging control keeps its focus, so that `enter` pages on (S1-CG plan 3.6).
        if cause != TabSelectCause::Paging {
            window.focus(&self.focus, cx);
        }
        if changed {
            cx.emit(TabSelected { index, cause });
        }
        cx.notify();
        Ok(())
    }

    fn page(&mut self, next: bool, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.visible.len().max(1);
        let target = if next {
            self.visible.end
        } else {
            self.visible.start.saturating_sub(count)
        };
        if target < self.items.len() {
            let _ = self.select_by(target, TabSelectCause::Paging, window, cx);
        }
    }
}

fn dirty_indices(items: &[TabItem]) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| item.dirty.then_some(index))
        .collect()
}

impl Render for TabBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let width = self
            .bounds
            .get()
            .map(|b| f32::from(b.size.width))
            .unwrap_or(metrics.tab_width());
        let overflow = self.items.len() as f64 * f64::from(metrics.tab_width()) > f64::from(width);
        let navigation_width = if overflow {
            metrics.button_height().min(width / 3.)
        } else {
            0.
        };
        let usable = (width - 2. * navigation_width).max(0.);
        let capacity = ((usable / metrics.tab_width()).floor() as usize).max(1);
        let start = self
            .selected
            .map(|index| index / capacity * capacity)
            .unwrap_or(0);
        let end = start.saturating_add(capacity).min(self.items.len());
        self.visible = start..end;
        *self.frame.borrow_mut() = TabStripFrame {
            tabs: Vec::with_capacity(self.visible.len()),
            dirty_before: self.dirty.first().is_some_and(|&index| index < start),
            dirty_after: self.dirty.last().is_some_and(|&index| index >= end),
        };
        let tab_width = metrics
            .tab_width()
            .min(usable / self.visible.len().max(1) as f32);
        if !overflow
            && (self.previous_focus.is_focused(window) || self.next_focus.is_focused(window))
        {
            window.focus(&self.focus, cx);
        }
        let measured = self.bounds.clone();
        let weak = cx.entity().downgrade();
        let mut root = div()
            .id("tab-bar")
            .debug_selector(|| "tab-bar".into())
            .relative()
            .flex()
            .w_full()
            .min_w_0()
            .h(px(metrics.tab_height()))
            .track_focus(&self.focus)
            .bg(theme.color(Token::TabBarBackground))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.ui_font_size()))
            .text_color(theme.color(Token::Text))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if modifiers.control
                    || modifiers.alt
                    || modifiers.platform
                    || modifiers.function
                    || modifiers.shift
                {
                    return;
                }
                let Some(selected) = this.selected else {
                    return;
                };
                let target = match event.keystroke.key.as_str() {
                    "left" => selected.saturating_sub(1),
                    "right" => selected.saturating_add(1).min(this.items.len() - 1),
                    "home" => 0,
                    "end" => this.items.len() - 1,
                    _ => return,
                };
                let _ = this.select_by(target, TabSelectCause::Keyboard, window, cx);
                cx.stop_propagation();
            }))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let changed = measured.get().map(|old| old.size) != Some(bounds.size);
                        measured.set(Some(bounds));
                        if changed && let Some(entity) = weak.upgrade() {
                            entity.update(cx, |_, cx| cx.notify());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        if overflow {
            let enabled = start > 0;
            let focus = self.previous_focus.clone();
            let appearance = self.appearance.clone();
            root = root.child(
                div()
                    .id("tabs-previous")
                    .debug_selector(|| "tabs-previous".into())
                    .track_focus(&self.previous_focus)
                    .w(px(navigation_width))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border(px(metrics.line()))
                    .border_color(theme.color(Token::BorderTransparent))
                    .focus_visible(move |s| s.border_color(theme.color(Token::BorderFocused)))
                    .tooltip(move |_, cx| {
                        cx.new(|cx| Tooltip::new("이전 탭", appearance.clone(), cx))
                            .into()
                    })
                    .child(Icon::Prev.draw(
                        theme,
                        if enabled {
                            Token::Icon
                        } else {
                            Token::IconDisabled
                        },
                        metrics,
                    ))
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus, cx)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if enabled {
                            this.page(false, window, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            let m = event.keystroke.modifiers;
                            if !m.control
                                && !m.alt
                                && !m.platform
                                && !m.function
                                && !m.shift
                                && matches!(event.keystroke.key.as_str(), "enter" | "space")
                            {
                                if enabled && !event.is_held {
                                    this.page(false, window, cx);
                                }
                                cx.stop_propagation();
                            }
                        },
                    )),
            );
        }
        for index in self.visible.clone() {
            let active = self.selected == Some(index);
            let focused = active && self.focus.is_focused(window);
            let painted = self.frame.clone();
            root = root.child(
                div()
                    .id(("tab", index))
                    .relative()
                    .w(px(tab_width))
                    .h_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(metrics.padding()))
                    .bg(theme.color(if active {
                        Token::TabActiveBackground
                    } else {
                        Token::TabInactiveBackground
                    }))
                    .border(px(metrics.line()))
                    .border_color(theme.color(if focused {
                        Token::BorderFocused
                    } else {
                        Token::BorderTransparent
                    }))
                    .hover(move |s| s.bg(theme.color(Token::ElementHover)))
                    .child(TruncatedLabel::new(
                        ("tab-label", index),
                        self.items[index].label.clone(),
                        self.appearance.clone(),
                    ))
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, _, _| {
                                painted.borrow_mut().tabs.push(TabFrame {
                                    index,
                                    bounds,
                                    selected: active,
                                    dirty_mark: None,
                                    close_mark: None,
                                });
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let _ = this.select_by(index, TabSelectCause::Pointer, window, cx);
                        cx.stop_propagation();
                    })),
            );
        }
        if self.items.is_empty() {
            root = root.child(
                div()
                    .flex_1()
                    .h_full()
                    .px(px(metrics.padding()))
                    .flex()
                    .items_center()
                    .border(px(metrics.line()))
                    .border_color(theme.color(if self.focus.is_focused(window) {
                        Token::BorderFocused
                    } else {
                        Token::BorderTransparent
                    }))
                    .text_color(theme.color(Token::TextMuted))
                    .child("탭 없음"),
            );
        }
        if overflow {
            let enabled = end < self.items.len();
            let focus = self.next_focus.clone();
            let appearance = self.appearance.clone();
            root = root.child(
                div()
                    .id("tabs-next")
                    .debug_selector(|| "tabs-next".into())
                    .track_focus(&self.next_focus)
                    .w(px(navigation_width))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border(px(metrics.line()))
                    .border_color(theme.color(Token::BorderTransparent))
                    .focus_visible(move |s| s.border_color(theme.color(Token::BorderFocused)))
                    .tooltip(move |_, cx| {
                        cx.new(|cx| Tooltip::new("다음 탭", appearance.clone(), cx))
                            .into()
                    })
                    .child(Icon::Next.draw(
                        theme,
                        if enabled {
                            Token::Icon
                        } else {
                            Token::IconDisabled
                        },
                        metrics,
                    ))
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus, cx)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if enabled {
                            this.page(true, window, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            let m = event.keystroke.modifiers;
                            if !m.control
                                && !m.alt
                                && !m.platform
                                && !m.function
                                && !m.shift
                                && matches!(event.keystroke.key.as_str(), "enter" | "space")
                            {
                                if enabled && !event.is_held {
                                    this.page(true, window, cx);
                                }
                                cx.stop_propagation();
                            }
                        },
                    )),
            );
        }
        root
    }
}

#[cfg(test)]
// Unwraps below are assertions about the test platform and deliberately fail the test.
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::{AppContext, Modifiers, TestAppContext, VisualTestContext, point, size};

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn tabs_page_click_keys_and_shrinking_keep_selection_visible(cx: &mut TestAppContext) {
        let handle = cx.open_window(size(px(400.), px(180.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let bar = TabBar::new(
                (0..128)
                    .map(|i| format!("한글 English 긴 이름 {i}").into())
                    .collect(),
                appearance,
                1,
                cx,
            );
            window.focus(&bar.focus, cx);
            bar
        });
        let bar = handle.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut cx);
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.visible_range()), 0..2);
        cx.simulate_click(point(px(220.), px(16.)), Modifiers::none());
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.selected()), Some(1));
        cx.simulate_keystrokes("right");
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.visible_range()), 2..4);
        let next = cx.debug_bounds("tabs-next").unwrap();
        cx.simulate_click(next.center(), Modifiers::none());
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.selected()), Some(4));
        cx.simulate_keystrokes("end");
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.selected()), Some(127));
        assert!(bar.read_with(&cx, |bar, _| bar.visible_range().contains(&127)));
        cx.simulate_resize(size(px(160.), px(180.)));
        redraw(&mut cx);
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.visible_range()), 127..128);
        cx.update(|window, cx| assert!(bar.read(cx).focus.is_focused(window)));
        cx.simulate_keystrokes("home");
        redraw(&mut cx);
        assert_eq!(bar.read_with(&cx, |bar, _| bar.selected()), Some(0));
    }

    #[gpui::test]
    fn hiding_overflow_controls_returns_their_focus_to_the_strip(cx: &mut TestAppContext) {
        let handle = cx.open_window(size(px(160.), px(180.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TabBar::new(vec!["첫 탭".into(), "둘째 탭".into()], appearance, 1, cx)
        });
        let bar = handle.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut cx);
        redraw(&mut cx);
        assert!(cx.debug_bounds("tabs-next").is_some());
        cx.update(|window, cx| {
            let focus = bar.read(cx).next_focus.clone();
            window.focus(&focus, cx);
        });
        redraw(&mut cx);
        cx.simulate_resize(size(px(400.), px(180.)));
        redraw(&mut cx);
        redraw(&mut cx);
        assert!(cx.debug_bounds("tabs-next").is_none());
        cx.update(|window, cx| assert!(bar.read(cx).focus.is_focused(window)));
    }

    #[gpui::test]
    fn tabs_empty_replacement_and_bad_index_are_explicit(cx: &mut TestAppContext) {
        let (bar, cx) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TabBar::new(vec!["단일 이름".into()], appearance, 1, cx)
        });
        redraw(cx);
        redraw(cx);
        cx.update(|window, cx| {
            bar.update(cx, |bar, cx| {
                assert_eq!(
                    bar.select(1, window, cx),
                    Err(TabIndexError { index: 1, len: 1 })
                );
                window.focus(&bar.focus, cx);
                bar.set_tabs(Vec::new(), window, cx);
                assert_eq!(bar.selected(), None);
                assert!(bar.focus.is_focused(window));
            });
        });
        redraw(cx);
        assert!(bar.read_with(cx, |bar, _| bar.visible_range().is_empty()));
    }
}
