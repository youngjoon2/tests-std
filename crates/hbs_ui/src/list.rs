// The uniform-list and test-platform API patterns are adapted from Apache-2.0
// code in https://github.com/zed-industries/zed at
// e8bc16acee5ae1937600d571d441c4b5d7b0d288:
// crates/gpui/src/elements/uniform_list.rs and crates/gpui/src/app/test_context.rs.
// See ../NOTICE.md. No data is retained for rows outside the visible range.

use crate::scrollbar::{ScrollAxis, Scrollbar, ScrollbarFrame};
use crate::{UiAppearance, UiStyle, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    ListSizingBehavior, Pixels, Render, ScrollStrategy, SharedString, UniformListScrollHandle,
    Window, canvas, div, prelude::*, px, uniform_list,
};
use std::{cell::RefCell, fmt, ops::Range, rc::Rc};

type RowRenderer = dyn Fn(usize, UiStyle, &mut Window, &mut App) -> AnyElement;
type RowText = dyn Fn(usize, &App) -> Option<SharedString>;

/// A selection made by a pointer, keyboard, or `select` call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListSelection {
    pub index: usize,
}

/// A person asked for a row's context menu in a list that allows one
/// ([`VirtualList::allow_menu`], package UXR-TEST, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」): the
/// right button on a row (which selects it first), `Shift+F10` or the menu key on the selected
/// row. The owner answers with [`VirtualList::open_menu`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListMenuRequested {
    pub index: usize,
}

/// An available entry of the context menu [`VirtualList::open_menu`] opened was chosen: the row
/// the menu is of and the entry's place among the entries given.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListMenuChosen {
    pub index: usize,
    pub entry: usize,
}

/// The context menu of a list's rows: the menu once opened, the row it was asked for and the
/// place it opens at.
#[derive(Default)]
struct RowMenu {
    menu: Option<(Entity<crate::menu::Menu>, gpui::Subscription)>,
    row: Option<usize>,
    at: Option<gpui::Point<Pixels>>,
}

/// A row index which does not exist in this list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ListIndexError {
    pub index: usize,
    pub count: usize,
}

impl fmt::Display for ListIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "row index {} is outside list length {}",
            self.index, self.count
        )
    }
}

impl std::error::Error for ListIndexError {}

/// Internal drawing observations from the most recent render.
///
/// `constructed` includes the framework's representative-row measurements.
/// `painted` contains only rows submitted in that render, including clipped edge rows.
#[derive(Clone, Debug, Default)]
pub struct ListFrame {
    pub constructed: usize,
    pub painted: Vec<(usize, Bounds<Pixels>)>,
    pub viewport: Option<Bounds<Pixels>>,
    pub empty: bool,
}

/// The height of a list's rows.
#[derive(Clone, Copy)]
enum RowSize {
    Regular,
    Compact,
    Lane,
}

/// A fixed-height, vertically virtualized list with one keyboard selection.
///
/// The parent must give it a bounded height. The callback is called for visible
/// rows and a constant number of representative measurements; it must be cheap.
/// Rows use a uniform height at the configured UI scale and clip to the available width.
pub struct VirtualList {
    rows: RowSize,
    count: usize,
    selected: Option<usize>,
    empty_label: SharedString,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    scrollbar: Option<Scrollbar>,
    renderer: Rc<RowRenderer>,
    /// The text Ctrl+C copies for a row; `None` when the owner gives none (FR-UXB-13).
    copy: Option<Rc<RowText>>,
    frame: Rc<RefCell<ListFrame>>,
    /// The rows' context menu once allowed ([`VirtualList::allow_menu`]).
    menu: Option<RowMenu>,
}

impl EventEmitter<ListSelection> for VirtualList {}
impl EventEmitter<ListMenuRequested> for VirtualList {}
impl EventEmitter<ListMenuChosen> for VirtualList {}

impl Focusable for VirtualList {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl VirtualList {
    pub fn new(
        count: usize,
        empty_label: impl Into<SharedString>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        renderer: impl Fn(usize, UiStyle, &mut Window, &mut App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |this, _, cx| {
            // A new row height invalidates the old pixel offset. Retain the
            // selected row as the anchor and reveal it using the new layout.
            if let Some(index) = this.selected {
                this.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            cx.notify();
        })
        .detach();
        Self {
            rows: RowSize::Regular,
            count,
            selected: None,
            empty_label: empty_label.into(),
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            scroll: UniformListScrollHandle::new(),
            scrollbar: None,
            renderer: Rc::new(renderer),
            copy: None,
            frame: Rc::new(RefCell::new(ListFrame::default())),
            menu: None,
        }
    }

    /// Lets a person ask for a row's context menu (package UXR-TEST): the right button on a row
    /// selects it and asks, `Shift+F10` and the menu key ask for the selected row. Each ask
    /// sends [`ListMenuRequested`]; nothing opens until the owner answers with
    /// [`VirtualList::open_menu`].
    pub fn allow_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.is_none() {
            self.menu = Some(RowMenu::default());
            cx.notify();
        }
    }

    /// Opens the context menu of the row the last [`ListMenuRequested`] named with `entries`,
    /// below the pressed point or, from a key, below the row as last painted. Choosing an
    /// available entry sends [`ListMenuChosen`]. Nothing opens without a row asked for or
    /// without entries.
    pub fn open_menu(
        &mut self,
        entries: Vec<crate::menu::MenuEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.menu.as_mut() else {
            return;
        };
        if state.row.is_none() || entries.is_empty() {
            return;
        }
        let at = state
            .at
            .or_else(|| self.frame.borrow().viewport.map(|v| v.origin))
            .unwrap_or_default();
        let menu = match &state.menu {
            Some((menu, _)) => menu.clone(),
            None => {
                let appearance = self.appearance.clone();
                let owner = self.focus.clone();
                let menu = cx.new(|cx| crate::menu::Menu::context(appearance, owner, cx));
                let subscription = cx.subscribe(
                    &menu,
                    |this: &mut Self, _, chosen: &crate::menu::MenuSelected, cx| {
                        if let Some(index) = this.menu.as_ref().and_then(|m| m.row) {
                            cx.emit(ListMenuChosen {
                                index,
                                entry: chosen.index,
                            });
                        }
                    },
                );
                state.menu = Some((menu.clone(), subscription));
                menu
            }
        };
        menu.update(cx, |menu, cx| menu.open_at(at, entries, window, cx));
        cx.notify();
    }

    /// Whether the rows' context menu is open, and its entries as last opened.
    pub fn menu(&self, cx: &App) -> (bool, Vec<crate::menu::MenuEntry>) {
        match self.menu.as_ref().and_then(|state| state.menu.as_ref()) {
            Some((menu, _)) => {
                let menu = menu.read(cx);
                (menu.is_open(), menu.entries().to_vec())
            }
            None => (false, Vec::new()),
        }
    }

    /// Asks for the context menu of the row `index`, opening at `at` or below the row.
    fn ask_menu(&mut self, index: usize, at: Option<gpui::Point<Pixels>>, cx: &mut Context<Self>) {
        if index >= self.count {
            return;
        }
        let at = at.or_else(|| {
            self.frame
                .borrow()
                .painted
                .iter()
                .find(|(painted, _)| *painted == index)
                .map(|(_, bounds)| bounds.bottom_left())
        });
        let Some(state) = self.menu.as_mut() else {
            return;
        };
        state.row = Some(index);
        state.at = at;
        cx.emit(ListMenuRequested { index });
    }

    /// Compact code rows use 25 DIP at UI size 14, with room for one code line and its rule.
    pub fn with_compact_rows(mut self) -> Self {
        self.rows = RowSize::Compact;
        self
    }

    /// Lane rows are the confirmed mock's `.tl-lane` ([`crate::metrics::UiMetrics::lane_row_height`],
    /// 2.4 rem): room for a name and the word under it, two stacked labels (package FU3-KIT K3).
    pub fn with_lane_rows(mut self) -> Self {
        self.rows = RowSize::Lane;
        self
    }

    fn row_height(&self, style: UiStyle) -> Pixels {
        match self.rows {
            // The control step, grown to one content line where a large surface draws its code
            // at the content size (the diagram's chain): the code is never cut.
            RowSize::Compact => px(style
                .metrics
                .height(crate::metrics::Height::Control)
                .max(style.metrics.content_font_size() + style.metrics.line())),
            RowSize::Regular => px(style.metrics.row_height()),
            RowSize::Lane => px(style.metrics.lane_row_height()),
        }
    }

    /// Gives the text Ctrl+C puts on the clipboard for the selected row (FR-UXB-13). The owner
    /// draws the rows, so it says what a row's text is; a row it answers `None` for copies
    /// nothing. Without it the list takes no Ctrl+C.
    pub fn set_copy_text(&mut self, text: impl Fn(usize, &App) -> Option<SharedString> + 'static) {
        self.copy = Some(Rc::new(text));
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// Opt in to an always-visible overlay when content exceeds the viewport.
    /// Disabled by default; row layout and focus order do not change.
    pub fn set_scrollbar(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if enabled && self.scrollbar.is_none() {
            self.scrollbar = Some(Scrollbar::new(ScrollAxis::Vertical, self.scroll.clone()));
        } else if !enabled && let Some(bar) = self.scrollbar.take() {
            bar.clear();
        }
        cx.notify();
    }

    pub fn scrollbar_frame(&self) -> Option<ScrollbarFrame> {
        self.scrollbar.as_ref().and_then(Scrollbar::frame)
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Replaces the message shown when the list is empty.
    pub fn set_empty_label(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.empty_label = label.into();
        cx.notify();
    }

    /// The caller owns row identities and should clear selection before reordering.
    /// Invalidates the rows and forgets a selection removed by the new length.
    pub fn set_count(&mut self, count: usize, cx: &mut Context<Self>) {
        self.count = count;
        if count == 0
            && let Some(bar) = &self.scrollbar
        {
            bar.clear();
        }
        if self.selected.is_some_and(|index| index >= count) {
            self.selected = None;
        }
        cx.notify();
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        cx.notify();
    }

    /// Selects a real row and brings it into view on the next layout.
    pub fn select(&mut self, index: usize, cx: &mut Context<Self>) -> Result<(), ListIndexError> {
        if index >= self.count {
            return Err(ListIndexError {
                index,
                count: self.count,
            });
        }
        let changed = self.selected != Some(index);
        self.selected = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        if changed {
            cx.emit(ListSelection { index });
        }
        cx.notify();
        Ok(())
    }

    pub fn frame(&self) -> ListFrame {
        self.frame.borrow().clone()
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control
            && !(modifiers.alt || modifiers.platform || modifiers.function || modifiers.shift)
            && event.keystroke.key == "c"
            && let Some(copy) = self.copy.clone()
        {
            if let Some(text) = self.selected.and_then(|index| copy(index, cx)) {
                crate::clipboard::write_text(text.to_string(), cx);
                cx.stop_propagation();
            }
            return;
        }
        // The selected row's context menu: `Shift+F10` and the menu key, the kit's fixed keys.
        let others = modifiers.control || modifiers.alt || modifiers.platform || modifiers.function;
        let menu_key = match event.keystroke.key.as_str() {
            "f10" => modifiers.shift && !others,
            "menu" => !modifiers.shift && !others,
            _ => false,
        };
        if menu_key && self.menu.is_some() {
            if let Some(index) = self.selected {
                self.ask_menu(index, None, cx);
                cx.stop_propagation();
            }
            return;
        }
        if modifiers.control
            || modifiers.alt
            || modifiers.platform
            || modifiers.function
            || modifiers.shift
        {
            return;
        }
        if self.count == 0 {
            return;
        }
        let index = match event.keystroke.key.as_str() {
            // T071: page movement belongs to the list, never to a focusable bar.
            // Keep the default (bar-less) list's existing keyboard contract.
            "pagedown" | "pageup" if self.scrollbar.is_some() => {
                let height = f32::from(self.row_height(self.appearance.read(cx).snapshot()));
                let page = (f32::from(self.scroll.0.borrow().base_handle.bounds().size.height)
                    / height)
                    .floor()
                    .max(1.) as usize;
                let selected = self.selected.unwrap_or(0);
                if event.keystroke.key == "pagedown" {
                    selected.saturating_add(page).min(self.count - 1)
                } else {
                    selected.saturating_sub(page)
                }
            }
            "down" => self
                .selected
                .map_or(0, |index| (index + 1).min(self.count - 1)),
            "up" => self
                .selected
                .map_or(self.count - 1, |index| index.saturating_sub(1)),
            "home" => 0,
            "end" => self.count - 1,
            _ => return,
        };
        // All branches above produce an existing row, including the boundaries.
        if self.select(index, cx).is_ok() {
            cx.stop_propagation();
        }
    }
}

impl Render for VirtualList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        *self.frame.borrow_mut() = ListFrame {
            empty: self.count == 0,
            ..ListFrame::default()
        };
        let viewport = self.frame.clone();
        let mut root = div()
            .id("virtual-list")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(style.theme.color(Token::PanelBackground))
            .text_color(style.theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            // Callers may supply richer row elements, which remain clipped.
            .line_height(px(metrics.body_size()))
            .border(px(metrics.line()))
            .border_color(style.theme.color(
                if self.focus.is_focused(window) && window.last_input_was_keyboard() {
                    Token::BorderFocused
                } else {
                    Token::BorderTransparent
                },
            ))
            .on_key_down(cx.listener(Self::on_key))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| {
                        viewport.borrow_mut().viewport = Some(bounds);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );

        if self.count == 0 {
            if let Some(bar) = &self.scrollbar {
                bar.clear();
            }
            return root.child(style.empty_state(self.empty_label.clone()));
        }

        let frame = self.frame.clone();
        let renderer = self.renderer.clone();
        let row_height = self.row_height(style);
        let menu_allowed = self.menu.is_some();
        if let Some((menu, _)) = self.menu.as_ref().and_then(|state| state.menu.as_ref()) {
            root = root.child(menu.clone());
        }
        root = root.child(
            uniform_list(
                "rows",
                self.count,
                cx.processor(move |this, range: Range<usize>, window, cx| {
                    frame.borrow_mut().constructed += range.len();
                    let focused = this.focus.contains_focused(window, cx);
                    range
                        .map(|index| {
                            let painted = frame.clone();
                            let content = renderer(index, style, window, cx);
                            let selected = this.selected == Some(index);
                            div()
                                .id(index)
                                .relative()
                                .w_full()
                                .h(row_height)
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .px(metrics.start_line())
                                .bg(if selected {
                                    style.selected_row_color()
                                } else {
                                    style.theme.color(Token::GhostBackground)
                                })
                                .when(!selected, |row| {
                                    row.hover(|row| row.bg(style.theme.color(Token::GhostHover)))
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus, cx);
                                    // This callback belongs to a row from the current frame. The
                                    // length may change before the click; retain the explicit check.
                                    let _ = this.select(index, cx);
                                }))
                                .when(menu_allowed, |row| {
                                    // The right button selects the row and asks for its menu.
                                    row.on_mouse_down(
                                        gpui::MouseButton::Right,
                                        cx.listener(
                                            move |this,
                                                  event: &gpui::MouseDownEvent,
                                                  window,
                                                  cx| {
                                                window.focus(&this.focus, cx);
                                                if this.select(index, cx).is_ok() {
                                                    this.ask_menu(index, Some(event.position), cx);
                                                }
                                                cx.stop_propagation();
                                            },
                                        ),
                                    )
                                })
                                .child(content)
                                .child(
                                    canvas(
                                        |_, _, _| {},
                                        move |bounds, _, window, _| {
                                            if selected {
                                                style.paint_selected_row_outline(
                                                    bounds, focused, window,
                                                );
                                            }
                                            painted.borrow_mut().painted.push((index, bounds));
                                        },
                                    )
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full(),
                                )
                        })
                        .collect()
                }),
            )
            .with_sizing_behavior(ListSizingBehavior::Auto)
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h(px(0.))
            .w_full(),
        );
        if let Some(bar) = &self.scrollbar {
            root = root.child(bar.element(style));
        }
        root
    }
}

#[cfg(test)]
// Test assertions deliberately fail when the widget's contract is broken.
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, point, size};

    fn add_list(
        count: usize,
        cx: &mut TestAppContext,
    ) -> (Entity<VirtualList>, &mut gpui::VisualTestContext) {
        cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let list = VirtualList::new(
                count,
                "목록이 비어 있음",
                appearance,
                1,
                |index, _, _, _| div().child(format!("항목 Item {index}")).into_any_element(),
                cx,
            );
            window.focus(&list.focus, cx);
            list
        })
    }

    fn assert_visible(view: &Entity<VirtualList>, cx: &gpui::VisualTestContext, index: usize) {
        view.read_with(cx, |list, _| {
            let frame = list.frame();
            let viewport = frame.viewport.expect("the list must have been painted");
            let row = frame
                .painted
                .iter()
                .find(|(i, _)| *i == index)
                .expect("the selected row must be painted")
                .1;
            assert!(
                row.top() >= viewport.top(),
                "row top: {row:?}; viewport: {viewport:?}"
            );
            assert!(
                row.bottom() <= viewport.bottom(),
                "row bottom: {row:?}; viewport: {viewport:?}"
            );
        });
    }

    /// FR-UXB-13: catches a list whose selected row cannot be copied. With the owner's text,
    /// Ctrl+C copies the selected row's; without a selection nothing is copied. Before FX-UI1b
    /// the list took no Ctrl+C.
    #[gpui::test]
    fn ctrl_c_copies_the_text_the_owner_gives_for_the_selected_row(cx: &mut TestAppContext) {
        let (view, cx) = add_list(3, cx);
        view.update(cx, |list, _| {
            list.set_copy_text(|index, _| Some(format!("항목 Item {index}").into()))
        });
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("전".into()));
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some("전".into())
        );
        view.update(cx, |list, cx| list.select(2, cx).expect("valid row"));
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some("항목 Item 2".into())
        );
    }

    /// Package UXR-FIN2 (contract tidy UXR-C3 6, the right button's path of a list that allows a
    /// menu, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」): the right button on a row selects it and asks
    /// for its menu; the owner's entries open, an off entry cannot be chosen and Enter on the
    /// active one sends its choice with the row; Shift+F10 asks for the selected row's menu.
    /// Catches a right press that leaves the selection where it was or asks for another row, a
    /// choice sent without its row, and a list that asks nothing from the key.
    #[gpui::test]
    fn the_right_button_selects_the_row_and_asks_for_its_menu(cx: &mut TestAppContext) {
        let (view, cx) = add_list(4, cx);
        view.update(cx, |list, cx| list.allow_menu(cx));
        cx.run_until_parked();
        let asked = Rc::new(RefCell::new(Vec::new()));
        let chosen = Rc::new(RefCell::new(Vec::new()));
        let (into_asked, into_chosen) = (asked.clone(), chosen.clone());
        let _watch = cx.update(|_, cx| {
            [
                cx.subscribe(&view, move |_, e: &ListMenuRequested, _| {
                    into_asked.borrow_mut().push(*e)
                }),
                cx.subscribe(&view, move |_, e: &ListMenuChosen, _| {
                    into_chosen.borrow_mut().push(*e)
                }),
            ]
        });
        let row = view.read_with(cx, |list, _| {
            list.frame()
                .painted
                .iter()
                .find(|(index, _)| *index == 2)
                .expect("row 2 is painted")
                .1
        });
        cx.simulate_event(gpui::MouseDownEvent {
            position: row.center(),
            modifiers: gpui::Modifiers::none(),
            button: gpui::MouseButton::Right,
            click_count: 1,
            first_mouse: false,
        });
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |list, _| list.selected()), Some(2));
        assert_eq!(*asked.borrow(), [ListMenuRequested { index: 2 }]);
        let entries = vec![
            crate::menu::MenuEntry::new("꺼진 항목")
                .disabled("쓸 수 없음(이유)")
                .expect("one line"),
            crate::menu::MenuEntry::new("열기"),
        ];
        cx.update(|window, cx| view.update(cx, |list, cx| list.open_menu(entries, window, cx)));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        assert_eq!(*chosen.borrow(), [ListMenuChosen { index: 2, entry: 1 }]);
        view.update(cx, |list, cx| list.select(0, cx).expect("valid row"));
        cx.update(|window, cx| {
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx)
        });
        cx.simulate_keystrokes("shift-f10");
        assert_eq!(
            *asked.borrow(),
            [
                ListMenuRequested { index: 2 },
                ListMenuRequested { index: 0 }
            ]
        );
    }

    #[gpui::test]
    fn one_and_fifty_thousand_rows_construct_only_viewport_plus_measurements(
        cx: &mut TestAppContext,
    ) {
        for count in [1, 50_000] {
            let (view, cx) = add_list(count, cx);
            cx.simulate_resize(size(px(400.), px(240.)));
            cx.run_until_parked();
            for index in [0, count / 2, count - 1] {
                view.update(cx, |list, cx| list.select(index, cx).expect("valid row"));
                cx.run_until_parked();
                assert_visible(&view, cx, index);
                view.read_with(cx, |list, _| {
                    let frame = list.frame();
                    assert!(frame.constructed > 0);
                    assert!(frame.constructed <= frame.painted.len() + 4, "{frame:?}");
                    assert!(
                        frame.constructed <= 12,
                        "240 DIP viewport must not build the full list: {frame:?}"
                    );
                });
            }
        }
    }

    #[gpui::test]
    fn appearance_changes_keep_distant_selection_inside_the_new_viewport(cx: &mut TestAppContext) {
        use crate::metrics::FontSize;
        let (view, cx) = add_list(50_000, cx);
        cx.simulate_resize(size(px(400.), px(240.)));
        cx.run_until_parked();
        view.update(cx, |list, cx| {
            list.select(49_999, cx).expect("last row exists")
        });
        cx.run_until_parked();
        assert_visible(&view, cx, 49_999);
        let appearance = view.read_with(cx, |list, _| list.appearance.clone());
        for font in [FontSize::MAX, FontSize::MIN, FontSize::UI_DEFAULT] {
            appearance.update(cx, |appearance, cx| {
                appearance.set_fonts(font, FontSize::CONTENT_DEFAULT, cx);
            });
            cx.run_until_parked();
            assert_eq!(view.read_with(cx, |list, _| list.selected()), Some(49_999));
            assert_visible(&view, cx, 49_999);
            view.read_with(cx, |list, _| {
                let frame = list.frame();
                assert_eq!(list.count(), 50_000);
                assert!(frame.constructed <= frame.painted.len() + 4, "{frame:?}");
                let (_, row) = frame
                    .painted
                    .iter()
                    .find(|(index, _)| *index == 49_999)
                    .expect("last row painted with new metrics");
                assert_eq!(row.size.height, px(font.pixels() * 2.));
            });
        }
    }

    #[gpui::test]
    fn compact_row_height_and_keyboard_pages_follow_ui_zoom(cx: &mut TestAppContext) {
        use crate::metrics::FontSize;
        let (view, visual) = cx.add_window_view(|window, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut list = VirtualList::new(
                100,
                "Empty",
                look,
                0,
                |index, _, _, _| div().child(format!("Row {index}")).into_any_element(),
                cx,
            )
            .with_compact_rows();
            list.set_scrollbar(true, cx);
            window.focus(&list.focus, cx);
            list
        });
        visual.simulate_resize(size(px(400.), px(234.)));
        let look = view.read_with(visual, |list, _| list.appearance.clone());
        // Compact rows are the control step, or one content line where that is taller.
        for (ui, content, wanted) in [(14, 15, 24.), (21, 16, 36.), (12, 24, 25.)] {
            look.update(visual, |look, cx| {
                look.set_fonts(
                    FontSize::new(ui).expect("UI"),
                    FontSize::new(content).expect("code"),
                    cx,
                );
            });
            visual.simulate_keystrokes("home");
            visual.run_until_parked();
            visual.update(|w, cx| w.draw(cx).clear(cx));
            let frame = view.read_with(visual, |list, _| list.frame());
            assert!(frame.painted.len() >= 2);
            assert!(
                frame
                    .painted
                    .iter()
                    .all(|(_, b)| (b.size.height - px(wanted)).abs() < px(0.02))
            );
            let page = (f32::from(frame.viewport.expect("viewport").size.height) / wanted).floor()
                as usize;
            visual.simulate_keystrokes("pagedown");
            assert_eq!(
                view.read_with(visual, |list, _| list.selected()),
                Some(page)
            );
            visual.simulate_keystrokes("pageup");
            assert_eq!(view.read_with(visual, |list, _| list.selected()), Some(0));
        }
    }

    #[gpui::test]
    fn keyboard_movement_and_pointer_selection_reveal_real_rows(cx: &mut TestAppContext) {
        let (view, cx) = add_list(50_000, cx);
        cx.simulate_resize(size(px(400.), px(240.)));
        cx.run_until_parked();
        cx.simulate_keystrokes("end");
        assert_eq!(view.read_with(cx, |list, _| list.selected()), Some(49_999));
        assert_visible(&view, cx, 49_999);
        for expected in (49_989..49_999).rev() {
            cx.simulate_keystrokes("up");
            assert_eq!(
                view.read_with(cx, |list, _| list.selected()),
                Some(expected)
            );
            assert_visible(&view, cx, expected);
        }
        cx.simulate_keystrokes("home");
        for expected in 1..12 {
            cx.simulate_keystrokes("down");
            assert_eq!(
                view.read_with(cx, |list, _| list.selected()),
                Some(expected)
            );
            assert_visible(&view, cx, expected);
        }
        let (index, bounds) = view.read_with(cx, |list, _| list.frame().painted[1]);
        cx.simulate_click(
            point(bounds.left() + px(8.), bounds.top() + px(8.)),
            gpui::Modifiers::default(),
        );
        assert_eq!(view.read_with(cx, |list, _| list.selected()), Some(index));
    }

    #[gpui::test]
    fn empty_and_removed_rows_have_no_invented_selection(cx: &mut TestAppContext) {
        let (view, cx) = add_list(0, cx);
        cx.simulate_keystrokes("down end up home");
        view.read_with(cx, |list, _| {
            assert_eq!(list.selected(), None);
            assert!(list.frame().empty);
            assert_eq!(list.frame().constructed, 0);
            assert!(list.frame().painted.is_empty());
        });
        view.update(cx, |list, cx| {
            assert_eq!(
                list.select(0, cx),
                Err(ListIndexError { index: 0, count: 0 })
            );
            list.set_count(2, cx);
            list.select(1, cx).expect("valid row");
            list.set_count(1, cx);
            assert_eq!(list.selected(), None);
            list.set_count(0, cx);
        });
        cx.run_until_parked();
        assert!(view.read_with(cx, |list, _| list.frame().empty));
    }

    #[gpui::test]
    fn selected_band_and_outline_survive_pointer_hover_in_both_themes(cx: &mut TestAppContext) {
        use crate::theme::{Theme, ThemeMode};
        let (view, cx) = add_list(4, cx);
        let appearance = view.read_with(cx, |list, _| list.appearance.clone());
        for (mode, theme) in [
            (ThemeMode::Dark, Theme::Dark),
            (ThemeMode::Light, Theme::Light),
        ] {
            appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx));
            cx.run_until_parked();
            let bounds = view.read_with(cx, |list, _| list.frame().painted[2].1);
            cx.simulate_click(bounds.center(), gpui::Modifiers::none());
            cx.run_until_parked();
            cx.update(|window, _| {
                let band = bounds.scale(window.scale_factor());
                let quads = window.painted_quads();
                assert!(quads.iter().any(|q| q.bounds == band
                    && q.background == gpui::solid_background(theme.selected_row_color())));
                assert!(quads.iter().any(|q| q.bounds == band
                    && q.border_color == theme.color(Token::BorderFocused)
                    && q.border_widths.left == px(1.).scale(window.scale_factor())));
            });
        }
    }

    #[gpui::test]
    fn row_words_follow_the_body_scale_independently_of_content_font_extremes(
        cx: &mut TestAppContext,
    ) {
        use crate::{metrics::FontSize, theme::ThemeMode};
        for (ui, content, row_height, text_height) in [(12, 24, 24., 10.5), (24, 12, 48., 21.)] {
            let text_bounds = Rc::new(RefCell::new(None));
            let record = text_bounds.clone();
            let (view, cx) = cx.add_window_view(|window, cx| {
                let appearance = cx.new(|cx| {
                    UiAppearance::new(
                        ThemeMode::Light,
                        FontSize::new(ui).expect("valid UI font"),
                        FontSize::new(content).expect("valid content font"),
                        window,
                        cx,
                    )
                });
                VirtualList::new(
                    1,
                    "목록이 비어 있음",
                    appearance,
                    1,
                    move |_, _, _, _| {
                        let record = record.clone();
                        div()
                            .relative()
                            .child("한글 English")
                            .child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds, _, _, _| {
                                        *record.borrow_mut() = Some(bounds);
                                    },
                                )
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full(),
                            )
                            .into_any_element()
                    },
                    cx,
                )
            });
            cx.simulate_resize(size(px(400.), px(240.)));
            cx.run_until_parked();
            let frame = view.read_with(cx, |list, _| list.frame());
            assert_eq!(frame.painted.len(), 1);
            assert_eq!(frame.painted[0].1.size.height, px(row_height));
            let text = text_bounds.borrow().expect("content text painted");
            assert_eq!(text.size.height, px(text_height));
            assert!(text.top() >= frame.painted[0].1.top());
            assert!(text.bottom() <= frame.painted[0].1.bottom());
        }
    }
}
