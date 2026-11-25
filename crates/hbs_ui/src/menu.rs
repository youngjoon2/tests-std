// Floating-layer and virtual-list primitives adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/popover.rs, crates/gpui/src/elements/{anchored,uniform_list}.rs,
// and crates/gpui/src/{window.rs,app/test_context.rs} (Apache-2.0). See ../NOTICE.md.
// Dismissal, focus restoration and item navigation are original.
use crate::{
    Button, TruncatedLabel, UiAppearance, focus_handle, icons::Icon, metrics::FONT_FAMILY,
    theme::Token,
};
use gpui::{
    Anchor, AnyElement, Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, Render,
    ScrollStrategy, SharedString, UniformListScrollHandle, Window, anchored, canvas, deferred, div,
    prelude::*, px, uniform_list,
};
use std::{cell::Cell, ops::Range, rc::Rc};

// A compact floating list shows eight rows before scrolling. This is a kit choice,
// not an upstream measurement or a limit on the number of supplied entries.
const VISIBLE_MENU_ROWS: usize = 8;
/// What an open menu without entries shows.
pub const MENU_EMPTY: crate::UiPhrase = crate::UiPhrase::new("No items", "항목 없음");

#[derive(Clone, Debug)]
pub struct MenuEntry {
    english: Option<SharedString>,
    label: SharedString,
    enabled: bool,
}

impl MenuEntry {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            english: None,
        }
    }

    pub fn with_english(mut self, english: Option<SharedString>) -> Self {
        self.english = english;
        self
    }
    pub fn label_in(&self, lang: crate::UiLanguage) -> &SharedString {
        lang.select(self.english.as_ref().unwrap_or(&self.label), &self.label)
    }

    /// Keeps the item visible, with its explanation appended to the displayed label.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Result<Self, &'static str> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err("disabled menu entry requires an explanation");
        }
        if let Some(en) = &mut self.english {
            *en = format!("{en} — {reason}").into();
        }
        self.label = format!("{} — {}", self.label, reason).into();
        self.enabled = false;
        Ok(self)
    }

    /// `disabled` with the explanation in each language: the English label gets `english`,
    /// the Korean label `korean` (FR-UXA-18). An entry without an English label gets `english`
    /// as its English label after the Korean one.
    pub fn disabled_in(
        mut self,
        english: impl Into<SharedString>,
        korean: impl Into<SharedString>,
    ) -> Result<Self, &'static str> {
        let (english, korean) = (english.into(), korean.into());
        if english.trim().is_empty() || korean.trim().is_empty() {
            return Err("disabled menu entry requires an explanation");
        }
        let base = self.english.clone().unwrap_or_else(|| self.label.clone());
        self.english = Some(format!("{base} — {english}").into());
        self.label = format!("{} — {korean}", self.label).into();
        self.enabled = false;
        Ok(self)
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether the entry can be chosen.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuSelected {
    pub index: usize,
}

/// A trigger button and a floating, fixed-height list with a single roving focus.
pub struct Menu {
    english: Option<SharedString>,
    label: SharedString,
    entries: Vec<MenuEntry>,
    enabled_indices: Vec<usize>,
    appearance: Entity<UiAppearance>,
    trigger_focus: FocusHandle,
    popup_focus: FocusHandle,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: UniformListScrollHandle,
    open: bool,
    active: Option<usize>,
    built: usize,
    rendered: Range<usize>,
    popup_size: Option<gpui::Size<Pixels>>,
}

impl EventEmitter<MenuSelected> for Menu {}

impl Menu {
    pub fn with_english(mut self, english: &'static str) -> Self {
        self.english = Some(english.into());
        self
    }
    pub fn new(
        label: impl Into<SharedString>,
        entries: Vec<MenuEntry>,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |this, _, cx| {
            if this.open
                && let Some(index) = this.active
            {
                this.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            cx.notify();
        })
        .detach();
        let enabled_indices = entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.enabled.then_some(i))
            .collect();
        Self {
            label: label.into(),
            english: None,
            entries,
            enabled_indices,
            appearance,
            trigger_focus: focus_handle(tab_index, cx),
            popup_focus: cx.focus_handle(),
            trigger_bounds: Rc::new(Cell::new(None)),
            scroll: UniformListScrollHandle::new(),
            open: false,
            active: None,
            built: 0,
            rendered: 0..0,
            popup_size: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
    /// The entries as given, in order.
    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }
    pub fn focus_handle(&self) -> FocusHandle {
        self.trigger_focus.clone()
    }
    pub fn rendered_range(&self) -> Range<usize> {
        self.rendered.clone()
    }
    pub fn built_item_count(&self) -> usize {
        self.built
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            window.focus(&self.trigger_focus, cx);
            cx.notify();
        }
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(window, cx);
        } else {
            self.open = true;
            self.active = self.enabled_indices.first().copied();
            if let Some(index) = self.active {
                self.scroll.scroll_to_item(index, ScrollStrategy::Top);
            }
            window.focus(&self.popup_focus, cx);
            cx.notify();
        }
    }

    /// Replacing entries closes the popup and restores its trigger focus.
    pub fn set_entries(
        &mut self,
        entries: Vec<MenuEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close(window, cx);
        self.enabled_indices = entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.enabled.then_some(i))
            .collect();
        self.entries = entries;
        self.active = None;
        cx.notify();
    }

    fn move_active(&mut self, next: bool, edge: bool, cx: &mut Context<Self>) {
        if self.enabled_indices.is_empty() {
            return;
        }
        let current = self
            .active
            .and_then(|index| self.enabled_indices.binary_search(&index).ok())
            .unwrap_or(0);
        let target = match (next, edge) {
            (true, true) => self.enabled_indices.len() - 1,
            (false, true) => 0,
            (true, false) => (current + 1) % self.enabled_indices.len(),
            (false, false) => {
                if current == 0 {
                    self.enabled_indices.len() - 1
                } else {
                    current - 1
                }
            }
        };
        self.active = Some(self.enabled_indices[target]);
        self.scroll
            .scroll_to_item(self.enabled_indices[target], ScrollStrategy::Nearest);
        cx.notify();
    }

    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.entries.get(index).is_some_and(|entry| entry.enabled) {
            self.close(window, cx);
            cx.emit(MenuSelected { index });
        }
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.built += range.len();
        self.rendered = range.clone();
        range
            .map(|index| {
                let entry = &self.entries[index];
                let enabled = entry.enabled;
                let active = self.active == Some(index);
                div()
                    .id(("menu-entry", index))
                    .when(active, |row| {
                        row.debug_selector(|| "menu-active-row".into())
                    })
                    .h(px(metrics.row_height()))
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .px(px(metrics.padding()))
                    .border(px(metrics.line()))
                    .border_color(theme.color(if active {
                        Token::BorderFocused
                    } else {
                        Token::BorderTransparent
                    }))
                    .bg(theme.color(if active {
                        Token::GhostSelected
                    } else {
                        Token::GhostBackground
                    }))
                    .text_color(theme.color(if enabled {
                        Token::Text
                    } else {
                        Token::TextDisabled
                    }))
                    .when(enabled, |row| {
                        row.cursor_pointer()
                            .hover(move |row| row.bg(theme.color(Token::GhostHover)))
                    })
                    .child(
                        TruncatedLabel::new(
                            ("menu-entry-label", index),
                            entry.label_in(style.language).clone(),
                            self.appearance.clone(),
                        )
                        .color(if enabled {
                            Token::Text
                        } else {
                            Token::TextDisabled
                        }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate(index, window, cx);
                        cx.stop_propagation();
                    }))
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        // Anchoring moves a popup but does not shrink it. Bound the actual list
        // viewport here, retaining every entry in its virtualized scroll range.
        let viewport = window.viewport_size();
        let popup_width = metrics
            .menu_width()
            .min((f32::from(viewport.width) - metrics.space() * 2.).max(0.));
        let available_height = if let Some(trigger) = self.trigger_bounds.get() {
            let below = f32::from(viewport.height - trigger.bottom()) - metrics.space();
            let above = f32::from(trigger.top()) - metrics.space();
            below.max(above).max(0.)
        } else {
            // The first paint measures the trigger and schedules one corrected frame.
            (f32::from(viewport.height) - metrics.button_height() - metrics.space() * 2.).max(0.)
        };
        let list_height = (metrics.row_height()
            * self.entries.len().clamp(1, VISIBLE_MENU_ROWS) as f32)
            .min((available_height - metrics.line() * 2.).max(0.));
        let popup_size = gpui::size(px(popup_width), px(list_height));
        if self.open && self.popup_size != Some(popup_size) {
            if let Some(index) = self.active {
                self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            self.popup_size = Some(popup_size);
        }
        self.built = 0;
        self.rendered = 0..0;
        let bounds = self.trigger_bounds.clone();
        let bounds_changed = cx.weak_entity();
        let open = self.open;
        let weak = cx.entity().downgrade();
        let trigger = Button::new(
            "menu-button",
            style
                .language
                .select(self.english.as_ref().unwrap_or(&self.label), &self.label)
                .clone(),
            &self.trigger_focus,
            self.appearance.clone(),
        )
        .icon(Icon::Menu)
        .selected(self.open)
        .on_activate(move |window, cx| {
            if let Some(menu) = weak.upgrade() {
                menu.update(cx, |menu, cx| menu.toggle(window, cx));
            }
        });
        let mut root = div()
            .id("menu")
            .debug_selector(|| "menu".into())
            .relative()
            .flex()
            .flex_col()
            .w(px(popup_width))
            .h(px(metrics.button_height()))
            .flex_shrink_0()
            .child(
                canvas(
                    move |rect, window, _| {
                        let changed = bounds.get() != Some(rect);
                        bounds.set(Some(rect));
                        if changed && open {
                            let menu = bounds_changed.clone();
                            window.on_next_frame(move |_, cx| {
                                if let Some(menu) = menu.upgrade() {
                                    menu.update(cx, |_, cx| cx.notify());
                                }
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(trigger);
        if self.open {
            let mut popup = div()
                .id("menu-popup")
                .debug_selector(|| "menu-popup".into())
                .occlude()
                .track_focus(&self.popup_focus)
                .w(px(popup_width))
                .border(px(metrics.line()))
                .border_color(theme.color(Token::Border))
                .bg(theme.color(Token::ElevatedSurfaceBackground))
                .rounded(px(metrics.radius()))
                .font_family(FONT_FAMILY)
                .text_size(px(metrics.ui_font_size()))
                .text_color(theme.color(Token::Text))
                .on_mouse_down_out(
                    cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                        // Let a trigger click reach its toggle exactly once. Other outside clicks
                        // dismiss without also activating or focusing the element underneath.
                        if !this
                            .trigger_bounds
                            .get()
                            .is_some_and(|bounds| bounds.contains(&event.position))
                        {
                            this.close(window, cx);
                            cx.stop_propagation();
                        }
                    }),
                )
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.control
                        || modifiers.alt
                        || modifiers.platform
                        || modifiers.function
                    {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "escape" => this.close(window, cx),
                        "down" if !modifiers.shift => this.move_active(true, false, cx),
                        "up" if !modifiers.shift => this.move_active(false, false, cx),
                        "home" if !modifiers.shift => this.move_active(false, true, cx),
                        "end" if !modifiers.shift => this.move_active(true, true, cx),
                        "tab" => this.move_active(!modifiers.shift, false, cx),
                        "enter" | "space" if !modifiers.shift => {
                            if !event.is_held
                                && let Some(index) = this.active
                            {
                                this.activate(index, window, cx);
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                }));
            if self.entries.is_empty() {
                popup = popup.child(
                    div()
                        .h(px(list_height))
                        .px(px(metrics.padding()))
                        .flex()
                        .items_center()
                        .text_color(theme.color(Token::TextMuted))
                        .child(crate::painted_text(MENU_EMPTY.text(style.language))),
                );
            } else {
                popup = popup.child(
                    uniform_list("menu-rows", self.entries.len(), cx.processor(Self::rows))
                        .track_scroll(&self.scroll)
                        .w_full()
                        .h(px(list_height)),
                );
            }
            let mut anchor = anchored()
                .anchor(Anchor::TopLeft)
                .snap_to_window_with_margin(px(metrics.space()));
            if let Some(bounds) = self.trigger_bounds.get() {
                anchor = anchor.attach(bounds, Anchor::BottomLeft);
            }
            root = root.child(deferred(anchor.child(popup)).priority(1));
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

    struct Fixture {
        menu: Entity<Menu>,
        appearance: Entity<UiAppearance>,
        behind_clicks: usize,
        selected: Option<usize>,
    }
    impl Render for Fixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = self.appearance.read(cx).snapshot().theme;
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.menu.clone())
                // A later sibling overlaps the popup: removing deferred must change draw order.
                .child(
                    div()
                        .id("later-sibling")
                        .debug_selector(|| "later-sibling".into())
                        .w(px(300.))
                        .h(px(300.))
                        .bg(theme.color(Token::TextAccent))
                        .on_click(cx.listener(|this, _, _, _| this.behind_clicks += 1)),
                )
        }
    }
    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn menu_dismissal_restores_focus_and_paints_above_a_later_sibling(cx: &mut TestAppContext) {
        let handle = cx.open_window(size(px(500.), px(440.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let menu = cx.new(|cx| {
                Menu::new(
                    "메뉴",
                    vec![MenuEntry::new("첫 이름"), MenuEntry::new("둘째 이름")],
                    appearance.clone(),
                    1,
                    cx,
                )
            });
            cx.subscribe(&menu, |this: &mut Fixture, _, event: &MenuSelected, _| {
                this.selected = Some(event.index)
            })
            .detach();
            Fixture {
                menu,
                appearance,
                behind_clicks: 0,
                selected: None,
            }
        });
        let fixture = handle.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut cx);
        let menu = fixture.read_with(&cx, |fixture, _| fixture.menu.clone());
        cx.simulate_click(point(px(40.), px(16.)), Modifiers::none());
        redraw(&mut cx);
        assert!(menu.read_with(&cx, |menu, _| menu.is_open()));
        let popup = cx.debug_bounds("menu-popup").unwrap();
        let sibling = cx.debug_bounds("later-sibling").unwrap();
        assert!(popup.intersects(&sibling));
        cx.update(|window, cx| {
            let theme = fixture.read(cx).appearance.read(cx).snapshot().theme;
            let quads = window.painted_quads();
            let later = quads
                .iter()
                .find(|q| q.background == theme.color(Token::TextAccent).into())
                .unwrap();
            let popup = quads
                .iter()
                .find(|q| q.background == theme.color(Token::ElevatedSurfaceBackground).into())
                .unwrap();
            assert!(
                popup.order > later.order,
                "popup must be painted after the later sibling"
            );
        });
        cx.simulate_keystrokes("escape");
        redraw(&mut cx);
        cx.update(|window, cx| {
            let menu = menu.read(cx);
            assert!(!menu.open);
            assert!(menu.trigger_focus.is_focused(window));
        });
        cx.simulate_keystrokes("enter");
        redraw(&mut cx);
        // The trigger's far right is also a real button hit target, not dead space.
        let trigger = cx.debug_bounds("menu").unwrap();
        cx.simulate_click(
            point(trigger.right() - px(4.), trigger.top() + px(16.)),
            Modifiers::none(),
        );
        redraw(&mut cx);
        assert!(
            !menu.read_with(&cx, |menu, _| menu.is_open()),
            "reclick must not close and reopen"
        );
        cx.simulate_keystrokes("space");
        redraw(&mut cx);
        cx.simulate_click(point(px(150.), px(200.)), Modifiers::none());
        redraw(&mut cx);
        cx.update(|window, cx| {
            let menu = menu.read(cx);
            assert!(!menu.open);
            assert!(menu.trigger_focus.is_focused(window));
        });
        assert_eq!(
            fixture.read_with(&cx, |fixture, _| fixture.behind_clicks),
            0
        );
        cx.simulate_keystrokes("enter");
        redraw(&mut cx);
        cx.simulate_click(point(px(80.), px(82.)), Modifiers::none());
        redraw(&mut cx);
        assert_eq!(
            fixture.read_with(&cx, |fixture, _| fixture.selected),
            Some(1)
        );
        assert_eq!(
            fixture.read_with(&cx, |fixture, _| fixture.behind_clicks),
            0
        );
    }

    #[gpui::test]
    fn menu_navigation_skips_disabled_rows_and_keeps_distant_active_row_visible(
        cx: &mut TestAppContext,
    ) {
        let (menu, cx) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut entries: Vec<_> = (0..128)
                .map(|i| MenuEntry::new(format!("한글 English 이름 {i}")))
                .collect();
            entries[1] = MenuEntry::new("둘째").disabled("사용할 수 없음").unwrap();
            let menu = Menu::new("메뉴", entries, appearance, 1, cx);
            window.focus(&menu.trigger_focus, cx);
            menu
        });
        redraw(cx);
        cx.simulate_keystrokes("enter");
        redraw(cx);
        assert!(menu.read_with(cx, |menu, _| menu.built_item_count() <= 11));
        cx.simulate_keystrokes("down");
        redraw(cx);
        assert_eq!(menu.read_with(cx, |menu, _| menu.active_index()), Some(2));
        cx.simulate_keystrokes("end");
        redraw(cx);
        assert_eq!(menu.read_with(cx, |menu, _| menu.active_index()), Some(127));
        assert!(menu.read_with(cx, |menu, _| menu.rendered_range().contains(&127)));
        assert!(menu.read_with(cx, |menu, _| menu.built_item_count() <= 11));
        cx.simulate_keystrokes("tab");
        redraw(cx);
        assert_eq!(menu.read_with(cx, |menu, _| menu.active_index()), Some(0));
        cx.simulate_keystrokes("shift-tab");
        redraw(cx);
        assert_eq!(menu.read_with(cx, |menu, _| menu.active_index()), Some(127));
        cx.simulate_keystrokes("enter");
        redraw(cx);
        assert!(!menu.read_with(cx, |menu, _| menu.is_open()));
    }

    #[gpui::test]
    fn popup_resize_keeps_its_last_row_wholly_inside_a_small_window(cx: &mut TestAppContext) {
        use crate::{metrics::FontSize, theme::ThemeMode};
        let handle = cx.open_window(size(px(400.), px(500.)), |window, cx| {
            let appearance = cx.new(|cx| {
                UiAppearance::new(
                    ThemeMode::Light,
                    FontSize::UI_DEFAULT,
                    FontSize::CONTENT_DEFAULT,
                    window,
                    cx,
                )
            });
            let menu = Menu::new(
                "메뉴",
                (0..128)
                    .map(|i| MenuEntry::new(format!("이름 {i}")))
                    .collect(),
                appearance,
                1,
                cx,
            );
            window.focus(&menu.trigger_focus, cx);
            menu
        });
        let menu = handle.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut cx);
        cx.simulate_keystrokes("enter end");
        redraw(&mut cx);
        let appearance = menu.read_with(&cx, |menu, _| menu.appearance.clone());
        appearance.update(&mut cx, |appearance, cx| {
            appearance.set_fonts(FontSize::MAX, FontSize::CONTENT_DEFAULT, cx)
        });
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 1);
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
        let active = cx.debug_bounds("menu-active-row").unwrap();
        let popup = cx.debug_bounds("menu-popup").unwrap();
        assert_eq!(active.size.height, px(48.));
        assert!(
            active.top() >= popup.top() && active.bottom() <= popup.bottom(),
            "{active:?}; {popup:?}"
        );
        cx.simulate_resize(size(px(180.), px(200.)));
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 1);
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
        let popup = cx.debug_bounds("menu-popup").unwrap();
        let active = cx.debug_bounds("menu-active-row").unwrap();
        let trigger = cx.debug_bounds("menu").unwrap();
        assert!(
            popup.left() >= px(0.) && popup.right() <= px(180.),
            "{popup:?}"
        );
        assert!(
            popup.top() >= trigger.bottom() && popup.bottom() <= px(200.),
            "{popup:?}; {trigger:?}"
        );
        assert_eq!(active.size.height, px(48.));
        assert!(
            active.top() >= popup.top() && active.bottom() <= popup.bottom(),
            "{active:?}; {popup:?}"
        );
        assert_eq!(
            menu.read_with(&cx, |menu, _| menu.active_index()),
            Some(127)
        );
        assert_eq!(menu.read_with(&cx, |menu, _| menu.entries.len()), 128);
        assert!(menu.read_with(&cx, |menu, _| menu.built_item_count() <= 7));
    }

    struct MovingMenu {
        menu: Entity<Menu>,
        origin: gpui::Point<Pixels>,
    }

    impl Render for MovingMenu {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().relative().child(
                div()
                    .absolute()
                    .left(self.origin.x)
                    .top(self.origin.y)
                    .child(self.menu.clone()),
            )
        }
    }

    #[gpui::test]
    fn initial_open_and_moved_trigger_schedule_exactly_one_corrected_frame(
        cx: &mut TestAppContext,
    ) {
        let handle = cx.open_window(size(px(600.), px(500.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let menu = cx.new(|cx| {
                let mut menu = Menu::new(
                    "메뉴",
                    vec![MenuEntry::new("하나"), MenuEntry::new("둘")],
                    appearance,
                    1,
                    cx,
                );
                menu.toggle(window, cx);
                menu
            });
            MovingMenu {
                menu,
                origin: point(px(20.), px(20.)),
            }
        });
        let host = handle.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(handle.into(), cx);
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 1);
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
        let trigger = cx.debug_bounds("menu").unwrap();
        let popup = cx.debug_bounds("menu-popup").unwrap();
        assert_eq!(popup.left(), trigger.left());
        assert_eq!(popup.top(), trigger.bottom());
        cx.update(|_, cx| {
            host.update(cx, |host, cx| {
                host.origin = point(px(120.), px(100.));
                cx.notify();
            })
        });
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 1);
        redraw(&mut cx);
        assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
        let trigger = cx.debug_bounds("menu").unwrap();
        let popup = cx.debug_bounds("menu-popup").unwrap();
        assert_eq!(trigger.origin, point(px(120.), px(100.)));
        assert_eq!(popup.left(), trigger.left());
        assert_eq!(popup.top(), trigger.bottom());
    }
}
