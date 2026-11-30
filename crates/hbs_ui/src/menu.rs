// Floating-layer and virtual-list primitives adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/popover.rs, crates/gpui/src/elements/{anchored,uniform_list}.rs,
// and crates/gpui/src/{window.rs,app/test_context.rs} (Apache-2.0). See ../NOTICE.md.
// Dismissal, focus restoration and item navigation are original.
use crate::{Button, UiAppearance, focus_handle, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    Anchor, AnyElement, Bounds, Context, Entity, EventEmitter, FocusHandle, ListAlignment,
    ListOffset, ListState, Pixels, Render, ScrollStrategy, SharedString, UniformListScrollHandle,
    Window, anchored, canvas, deferred, div, list, prelude::*, px, uniform_list,
};
use std::{cell::Cell, ops::Range, rc::Rc};

// A compact floating list shows eight rows before scrolling. This is a kit choice,
// not an upstream measurement or a limit on the number of supplied entries.
const VISIBLE_MENU_ROWS: usize = 8;
/// Height shared by the grouped menu bar and its host title strip.
pub const GROUP_MENU_HEIGHT_REM: f32 = 2.15;
/// What an open menu without entries shows.
pub const MENU_EMPTY: crate::UiPhrase = crate::UiPhrase::new("No items", "항목 없음");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    english: Option<SharedString>,
    label: SharedString,
    reasons: Option<(SharedString, SharedString)>,
    shortcut: Option<SharedString>,
    separator_after: bool,
    children: Vec<MenuEntry>,
}

impl MenuEntry {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            reasons: None,
            english: None,
            shortcut: None,
            separator_after: false,
            children: Vec::new(),
        }
    }

    /// Divides visual sections without adding a selectable entry or changing command indices.
    pub fn with_separator_after(mut self, separator: bool) -> Self {
        self.separator_after = separator;
        self
    }

    pub fn with_shortcut(mut self, shortcut: Option<SharedString>) -> Self {
        self.shortcut = shortcut;
        self
    }
    pub fn shortcut(&self) -> Option<&str> {
        self.shortcut.as_deref()
    }
    pub fn with_children(mut self, children: Vec<MenuEntry>) -> Self {
        self.children = children;
        self
    }
    pub fn children(&self) -> &[MenuEntry] {
        &self.children
    }

    pub fn with_english(mut self, english: Option<SharedString>) -> Self {
        self.english = english;
        self
    }
    pub fn label_in(&self, lang: crate::UiLanguage) -> &SharedString {
        lang.select(self.english.as_ref().unwrap_or(&self.label), &self.label)
    }

    /// A disabled item keeps its name. Its reason takes the shortcut column.
    pub fn disabled(self, reason: impl Into<SharedString>) -> Result<Self, &'static str> {
        let reason = reason.into();
        self.disabled_in(reason.clone(), reason)
    }

    pub fn disabled_in(
        mut self,
        english: impl Into<SharedString>,
        korean: impl Into<SharedString>,
    ) -> Result<Self, &'static str> {
        let (english, korean) = (english.into(), korean.into());
        if english.trim().is_empty() || korean.trim().is_empty() {
            return Err("disabled menu entry requires an explanation");
        }
        self.reasons = Some((english, korean));
        Ok(self)
    }

    pub fn reason_in(&self, lang: crate::UiLanguage) -> Option<&SharedString> {
        self.reasons.as_ref().map(|(en, ko)| lang.select(en, ko))
    }

    fn right_text(&self, lang: crate::UiLanguage) -> Option<&SharedString> {
        self.reason_in(lang).or(self.shortcut.as_ref())
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether the entry can be chosen.
    pub fn is_enabled(&self) -> bool {
        self.reasons.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuSelected {
    pub index: usize,
    pub child: Option<usize>,
}

/// A trigger button and a floating, fixed-height list with a single roving focus.
pub struct Menu {
    english: Option<SharedString>,
    label: SharedString,
    trigger_icon: Option<Icon>,
    entries: Vec<MenuEntry>,
    groups: Vec<(crate::UiPhrase, usize)>,
    group: usize,
    measured_width: Option<(crate::UiLanguage, f32, f32)>,
    submenu: Option<usize>,
    group_bounds: Vec<Rc<Cell<Option<Bounds<Pixels>>>>>,
    enabled_indices: Vec<usize>,
    appearance: Entity<UiAppearance>,
    trigger_focus: FocusHandle,
    popup_focus: FocusHandle,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: UniformListScrollHandle,
    section_scroll: ListState,
    separators: usize,
    keyboard_highlight: bool,
    open: bool,
    active: Option<usize>,
    built: usize,
    rendered: Range<usize>,
    popup_size: Option<gpui::Size<Pixels>>,
}

/// Requests fresh command state when a heading is opened with either pointer or keyboard.
pub struct MenuOpened;
impl EventEmitter<MenuOpened> for Menu {}
impl EventEmitter<MenuSelected> for Menu {}

impl Menu {
    pub fn with_trigger_icon(mut self, icon: Icon) -> Self {
        self.trigger_icon = Some(icon);
        self
    }
    /// Shows the default label and trailing chevron, including after an icon-only override.
    pub fn with_fitted_trigger(mut self) -> Self {
        self.trigger_icon = None;
        self
    }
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
                && this.keyboard_highlight
                && let Some(index) = this.active
            {
                this.reveal(index);
            }
            cx.notify();
        })
        .detach();
        let enabled_indices = entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.is_enabled().then_some(i))
            .collect();
        Self {
            label: label.into(),
            english: None,
            trigger_icon: None,
            entries,
            groups: Vec::new(),
            group: 0,
            measured_width: None,
            submenu: None,
            group_bounds: Vec::new(),
            enabled_indices,
            appearance,
            trigger_focus: focus_handle(tab_index, cx),
            popup_focus: cx.focus_handle(),
            trigger_bounds: Rc::new(Cell::new(None)),
            scroll: UniformListScrollHandle::new(),
            section_scroll: ListState::new(0, ListAlignment::Top, px(0.)),
            separators: 0,
            keyboard_highlight: false,
            open: false,
            active: None,
            built: 0,
            rendered: 0..0,
            popup_size: None,
        }
    }

    /// Starts each title-bar group at the given top-level entry index.
    pub fn with_groups(mut self, groups: Vec<(crate::UiPhrase, usize)>) -> Self {
        self.group_bounds = groups.iter().map(|_| Rc::new(Cell::new(None))).collect();
        self.groups = groups;
        self.rebuild_navigation();
        self
    }
    pub fn groups(&self) -> &[(crate::UiPhrase, usize)] {
        &self.groups
    }
    fn slice(&self) -> &[MenuEntry] {
        if let Some(parent) = self.submenu {
            return &self.entries[parent].children;
        }
        let first = self.groups.get(self.group).map_or(0, |(_, start)| *start);
        let end = self
            .groups
            .get(self.group + 1)
            .map_or(self.entries.len(), |(_, start)| *start);
        self.entries.get(first..end).unwrap_or_default()
    }
    fn popup_width(&mut self, window: &Window, style: crate::UiStyle) -> f32 {
        let metrics = style.metrics;
        let minimum = if self.groups.is_empty() && self.trigger_icon.is_none() {
            metrics.menu_width()
        } else {
            metrics.rem_pixels(19.3)
        };
        if !self.open {
            return minimum;
        }
        if let Some((lang, size, width)) = self.measured_width
            && lang == style.language
            && size == metrics.ui_font_size()
        {
            return width;
        }
        let line_width = |s: &SharedString, size| {
            let run = gpui::TextRun {
                len: s.len(),
                font: gpui::font(FONT_FAMILY),
                ..Default::default()
            };
            f32::from(
                window
                    .text_system()
                    .shape_line(s.clone(), px(size), &[run], None)
                    .width,
            )
        };
        let width = self
            .slice()
            .iter()
            .map(|e| {
                let hint = e.right_text(style.language).map_or(0., |s| {
                    line_width(s, metrics.secondary_size()).ceil() + metrics.padding()
                });
                let arrow = if e.children.is_empty() {
                    0.
                } else {
                    metrics.icon_size()
                };
                line_width(e.label_in(style.language), metrics.ui_font_size()).ceil()
                    + hint
                    + arrow
                    + metrics.padding() * 2.
                    + metrics.line() * 4.
            })
            .fold(minimum, f32::max)
            .ceil();
        self.measured_width = Some((style.language, metrics.ui_font_size(), width));
        width
    }
    fn rebuild_navigation(&mut self) {
        self.measured_width = None;
        self.separators = self
            .slice()
            .iter()
            .filter(|entry| entry.separator_after)
            .count();
        self.section_scroll.reset(self.slice().len());
        self.enabled_indices = self
            .slice()
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.is_enabled().then_some(i))
            .collect();
        self.active = self.enabled_indices.first().copied();
        // Pointer-opened menus start at their first entry, including unavailable actions.
        // The keyboard cursor starts at the first action it can run.
        let start = if self.keyboard_highlight {
            self.active.unwrap_or(0)
        } else {
            0
        };
        if self.separators == 0 {
            self.scroll.scroll_to_item(start, ScrollStrategy::Top);
        } else {
            self.section_scroll.scroll_to(ListOffset {
                item_ix: start,
                offset_in_item: px(0.),
            });
        }
    }
    pub fn select_group(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.groups.is_empty() && index >= self.groups.len() {
            return;
        }
        self.group = index;
        self.submenu = None;
        if let Some(bounds) = self.group_bounds.get(index) {
            self.trigger_bounds = bounds.clone();
        }
        if !self.open {
            cx.emit(MenuOpened);
        }
        self.open = true;
        self.keyboard_highlight = window.last_input_was_keyboard();
        self.rebuild_navigation();
        window.focus(&self.popup_focus, cx);
        cx.notify();
    }
    fn reveal(&self, index: usize) {
        if self.separators == 0 {
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        } else if self.section_scroll.bounds_for_item(index).is_some() {
            self.section_scroll.scroll_to_reveal_item(index);
        } else {
            self.section_scroll.scroll_to(ListOffset {
                item_ix: index,
                offset_in_item: px(0.),
            });
        }
    }
    fn across(&mut self, next: bool, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.groups.len();
        if count != 0 {
            let delta = if next { 1 } else { count - 1 };
            self.select_group((self.group + delta) % count, window, cx);
        }
    }
    fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.submenu.take() {
            let first = self.groups.get(self.group).map_or(0, |(_, i)| *i);
            self.rebuild_navigation();
            self.active = Some(index - first);
            self.reveal(index - first);
            cx.notify();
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
            self.submenu = None;
            window.focus(&self.trigger_focus, cx);
            cx.notify();
        }
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(window, cx);
        } else {
            self.select_group(self.group, window, cx);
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
        self.entries = entries;
        self.rebuild_navigation();
        self.active = None;
        cx.notify();
    }

    /// Installs newly checked entries while the heading that requested them keeps focus.
    pub fn refresh_open_entries(&mut self, entries: Vec<MenuEntry>, cx: &mut Context<Self>) {
        self.submenu = None;
        self.entries = entries;
        self.rebuild_navigation();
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
        self.keyboard_highlight = true;
        self.reveal(self.enabled_indices[target]);
        cx.notify();
    }

    fn activate(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.slice().get(index).filter(|entry| entry.is_enabled()) else {
            return;
        };
        let first = self.groups.get(self.group).map_or(0, |(_, i)| *i);
        if !entry.children.is_empty() && self.submenu.is_none() {
            self.submenu = Some(first + index);
            self.rebuild_navigation();
            cx.notify();
            return;
        }
        let event = match self.submenu {
            Some(parent) => MenuSelected {
                index: parent,
                child: Some(index),
            },
            None => MenuSelected {
                index: first + index,
                child: None,
            },
        };
        self.close(window, cx);
        cx.emit(event);
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.rendered = range.clone();
        range.map(|index| self.row(index, cx)).collect()
    }

    fn row(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.built += 1;
        let entry = &self.slice()[index];
        let enabled = entry.is_enabled();
        let active = self.keyboard_highlight && self.active == Some(index);
        let item = div()
            .id(("menu-entry", index))
            .relative()
            .when(active, |row| {
                row.debug_selector(|| "menu-active-row".into())
            })
            .h(px(metrics.tree_row_height()))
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
            .bg(if active {
                style.selected_row_color()
            } else {
                theme.color(Token::GhostBackground)
            })
            .text_color(theme.color(if enabled {
                Token::Text
            } else {
                Token::TextDisabled
            }))
            .when(enabled, |row| {
                row.cursor_pointer()
                    .hover(move |row| row.bg(style.selected_row_color()))
            })
            .child(
                crate::painted_text(entry.label_in(style.language).clone())
                    .flex_shrink_0()
                    .whitespace_nowrap(),
            )
            .when_some(entry.right_text(style.language).cloned(), |row, key| {
                let title = entry.label_in(style.language).clone();
                let note = key.clone();
                row.child(
                    div()
                        .debug_selector(move || format!("menu-right-{index}"))
                        .min_w_0()
                        .overflow_hidden()
                        .ml_auto()
                        .pl(px(metrics.padding()))
                        .text_size(px(metrics.secondary_size()))
                        .text_color(theme.color(Token::TextMuted))
                        .child(
                            div()
                                .debug_selector(move || format!("menu-note:{title}:{note}"))
                                .child(crate::painted_text(key)),
                        ),
                )
            })
            .when(!entry.children.is_empty(), |row| {
                row.child(
                    div()
                        .ml_auto()
                        .child(Icon::Next.draw(theme, Token::Icon, metrics)),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.activate(index, window, cx);
                cx.stop_propagation();
            }));
        if entry.separator_after {
            div()
                .w_full()
                .child(item)
                .child(
                    div()
                        .py(px(metrics.rem_pixels(4. / 14.)))
                        .px(px(metrics.padding()))
                        .child(
                            div()
                                .debug_selector(move || format!("menu-divider-{index}"))
                                .h(px(metrics.line()))
                                .bg(theme.color(Token::BorderVariant)),
                        ),
                )
                .into_any_element()
        } else {
            item.into_any_element()
        }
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
        let preferred_width = self.popup_width(window, style);
        let popup_width =
            preferred_width.min((f32::from(viewport.width) - metrics.space() * 2.).max(0.));
        let available_height = if let Some(trigger) = self.trigger_bounds.get() {
            let below = f32::from(viewport.height - trigger.bottom()) - metrics.space();
            let above = f32::from(trigger.top()) - metrics.space();
            below.max(above).max(0.)
        } else {
            // The first paint measures the trigger and schedules one corrected frame.
            (f32::from(viewport.height) - metrics.button_height() - metrics.space() * 2.).max(0.)
        };
        let popup_padding = metrics.rem_pixels(4. / 14.);
        let section_height = (2. * popup_padding + metrics.line()) * self.separators as f32;
        let breadcrumb_height = if self.submenu.is_some() {
            metrics.tree_row_height()
        } else {
            0.
        };
        let list_height = (section_height
            + metrics.tree_row_height()
                * self.slice().len().clamp(
                    1,
                    if self.groups.is_empty() {
                        VISIBLE_MENU_ROWS
                    } else {
                        usize::MAX
                    },
                ) as f32)
            .min(
                (available_height - (metrics.line() + popup_padding) * 2. - breadcrumb_height)
                    .max(0.),
            );
        let popup_size = gpui::size(px(popup_width), px(list_height));
        if self.open && self.popup_size != Some(popup_size) {
            if self.keyboard_highlight
                && let Some(index) = self.active
            {
                self.reveal(index);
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
        .selected(self.open);
        let trigger = if let Some(icon) = self.trigger_icon {
            trigger.icon_only(icon)
        } else {
            trigger.trailing_icon(Icon::Down)
        };
        let trigger = trigger.on_activate(move |window, cx| {
            if let Some(menu) = weak.upgrade() {
                menu.update(cx, |menu, cx| menu.toggle(window, cx));
            }
        });
        let mut root = div()
            .id("menu")
            .debug_selector(|| "menu".into())
            .self_start()
            .relative()
            .flex()
            .flex_col()
            .when(self.trigger_icon.is_some(), |trigger| {
                trigger.w(px(metrics.button_height()))
            })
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
        if !self.groups.is_empty() {
            root = div()
                .id("menu-bar")
                .debug_selector(|| "menu".into())
                .relative()
                .flex()
                .gap(metrics.scaled_px(2.))
                .items_center()
                .flex_shrink_0()
                .h(px(metrics.rem_pixels(GROUP_MENU_HEIGHT_REM)));
            for (index, (label, _)) in self.groups.iter().enumerate() {
                let bounds = self.group_bounds[index].clone();
                let changed = cx.weak_entity();
                let active = self.group == index;
                let open = self.open && active;
                root = root.child(
                    div()
                        .id(("menu-head", index))
                        .debug_selector(move || format!("menu-head-{index}"))
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h_full()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .px(metrics.scaled_px(9.))
                        .border_1()
                        .border_color(theme.color(Token::BorderTransparent))
                        .when(active, |d| {
                            d.track_focus(&self.trigger_focus).focus_visible(|d| {
                                d.border_color(theme.color(Token::BorderFocused))
                            })
                        })
                        .when(open, |d| d.bg(theme.color(Token::GhostSelected)))
                        .hover(|d| d.bg(theme.color(Token::GhostHover)))
                        .child(
                            canvas(
                                move |rect, window, _| {
                                    if bounds.replace(Some(rect)) != Some(rect) && open {
                                        let changed = changed.clone();
                                        window.on_next_frame(move |_, cx| {
                                            if let Some(menu) = changed.upgrade() {
                                                menu.update(cx, |_, cx| cx.notify())
                                            }
                                        });
                                    }
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_full(),
                        )
                        .child(
                            div()
                                .debug_selector(move || format!("menu-head-text-{index}"))
                                .child(crate::painted_text(label.text(style.language))),
                        )
                        .on_hover(cx.listener(move |this, hovered, w, cx| {
                            if *hovered && this.open && this.group != index {
                                this.select_group(index, w, cx);
                            }
                        }))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if this.open && this.group == index {
                                this.close(w, cx)
                            } else {
                                this.select_group(index, w, cx)
                            }
                            cx.stop_propagation();
                        }))
                        .on_key_down(cx.listener(
                            move |this, event: &gpui::KeyDownEvent, w, cx| {
                                if event.keystroke.modifiers != gpui::Modifiers::none() {
                                    return;
                                }
                                match event.keystroke.key.as_str() {
                                    "enter" | "space" | "down" => this.select_group(index, w, cx),
                                    "left" => this.across(false, w, cx),
                                    "right" => this.across(true, w, cx),
                                    _ => return,
                                }
                                cx.stop_propagation();
                            },
                        )),
                );
            }
        }
        if self.open {
            let mut popup = style
                .floating(div())
                .id("menu-popup")
                .debug_selector(|| "menu-popup".into())
                .occlude()
                .track_focus(&self.popup_focus)
                .w(px(popup_width))
                .py(px(popup_padding))
                .border(px(metrics.line()))
                .border_color(theme.color(Token::Border))
                .bg(theme.color(Token::ElevatedSurfaceBackground))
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
                            && !this
                                .group_bounds
                                .iter()
                                .any(|b| b.get().is_some_and(|b| b.contains(&event.position)))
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
                        "escape" | "left" if this.submenu.is_some() => this.back(cx),
                        "escape" => this.close(window, cx),
                        "left" if !this.groups.is_empty() => this.across(false, window, cx),
                        "right" if !this.groups.is_empty() => {
                            if let Some(i) = this
                                .active
                                .filter(|&i| !this.slice()[i].children.is_empty())
                            {
                                this.activate(i, window, cx);
                            } else if this.submenu.is_none() {
                                this.across(true, window, cx);
                            }
                        }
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
            if let Some(parent) = self.submenu {
                let name = self.entries[parent].label_in(style.language).clone();
                popup = popup.child(
                    div()
                        .id("menu-parent")
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .h(px(metrics.tree_row_height()))
                        .px(px(metrics.padding()))
                        .child(Icon::Prev.draw(theme, Token::Icon, metrics))
                        .child(crate::painted_text(name))
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                );
            }
            if self.slice().is_empty() {
                popup = popup.child(
                    div()
                        .h(px(list_height))
                        .px(px(metrics.padding()))
                        .flex()
                        .items_center()
                        .text_color(theme.color(Token::TextMuted))
                        .child(crate::painted_text(MENU_EMPTY.text(style.language))),
                );
            } else if self.separators > 0 {
                popup = popup.child(
                    list(
                        self.section_scroll.clone(),
                        cx.processor(|menu, index, _, cx| {
                            menu.rendered = if menu.rendered.is_empty() {
                                index..index + 1
                            } else {
                                menu.rendered.start.min(index)..menu.rendered.end.max(index + 1)
                            };
                            menu.row(index, cx)
                        }),
                    )
                    .w_full()
                    .h(px(list_height)),
                );
            } else {
                popup = popup.child(
                    uniform_list("menu-rows", self.slice().len(), cx.processor(Self::rows))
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
    fn menu_names_and_reasons_fit_and_the_export_trigger_has_a_trailing_chevron(
        cx: &mut TestAppContext,
    ) {
        let reason = "Unavailable (bench connected or run in progress)";
        let name = "New project…";
        let entries = || {
            vec![
                MenuEntry::new(name).disabled(reason).unwrap(),
                MenuEntry::new("Save").with_shortcut(Some("Ctrl+S".into())),
            ]
        };
        let handle = cx.open_window(size(px(820.), px(340.)), |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let menu = cx.new(|cx| Menu::new("Export", entries(), appearance.clone(), 0, cx));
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
        let label = cx.debug_bounds("menu-button-label").unwrap();
        let arrow = cx.debug_bounds("menu-button-icon").unwrap();
        let trigger = cx.debug_bounds("menu").unwrap();
        assert!(
            label.right() <= arrow.left() && trigger.size.width < px(120.),
            "{trigger:?}: {label:?}, {arrow:?}"
        );
        cx.simulate_click(label.center(), Modifiers::none());
        redraw(&mut cx);
        let verify = |cx: &mut VisualTestContext| {
            let popup = cx.debug_bounds("menu-popup").unwrap();
            for (label, note, index) in [(name, reason, 0), ("Save", "Ctrl+S", 1)] {
                let left = cx
                    .debug_bounds(Box::leak(crate::text_selector(label).into_boxed_str()))
                    .unwrap();
                let right = cx
                    .debug_bounds(Box::leak(
                        format!("menu-note:{label}:{note}").into_boxed_str(),
                    ))
                    .unwrap();
                let (a, b) = cx.update(|w, cx| {
                    let metrics = fixture.read(cx).appearance.read(cx).snapshot().metrics;
                    let width = |text: &str, size| {
                        w.text_system()
                            .shape_line(
                                text.to_owned().into(),
                                px(size),
                                &[gpui::TextRun {
                                    len: text.len(),
                                    font: gpui::font(FONT_FAMILY),
                                    ..Default::default()
                                }],
                                None,
                            )
                            .width
                    };
                    (
                        width(label, metrics.body_size()),
                        width(note, metrics.secondary_size()),
                    )
                });
                assert!(
                    left.size.width + px(0.5) >= a
                        && right.size.width + px(0.5) >= b
                        && popup.left() <= left.left()
                        && left.right() <= right.left()
                        && right.right() <= popup.right(),
                    "row {index}: {popup:?} {left:?} {right:?}; measured {a:?} {b:?}"
                );
            }
        };
        verify(&mut cx);
        fixture.update(&mut cx, |f, cx| {
            f.menu = cx.new(|cx| {
                Menu::new("File", entries(), f.appearance.clone(), 0, cx)
                    .with_groups(vec![(crate::UiPhrase::new("File", "파일"), 0)])
            });
            cx.notify();
        });
        redraw(&mut cx);
        let head = cx.debug_bounds("menu-head-0").unwrap();
        cx.simulate_click(head.center(), Modifiers::none());
        redraw(&mut cx);
        let popup = cx.debug_bounds("menu-popup").unwrap();
        assert!(
            (head.size.height - px(30.)).abs() <= px(1.)
                && (head.bottom() - popup.top()).abs() <= px(1.),
            "{head:?}, {popup:?}"
        );
        verify(&mut cx);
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
        assert!(
            cx.debug_bounds("menu-active-row").is_none(),
            "opening with the pointer leaves only the hovered row highlighted"
        );
        cx.simulate_keystrokes("down");
        redraw(&mut cx);
        assert!(cx.debug_bounds("menu-active-row").is_some());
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
        let popup = cx.debug_bounds("menu-popup").unwrap();
        let row_height = menu.read_with(&cx, |m, cx| {
            m.appearance.read(cx).snapshot().metrics.tree_row_height()
        });
        cx.simulate_click(
            point(popup.left() + px(8.), popup.top() + px(1.5 * row_height)),
            Modifiers::none(),
        );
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
    fn opening_by_pointer_keeps_leading_unavailable_reasons_in_view(cx: &mut TestAppContext) {
        for separator in [false, true] {
            let (menu, cx) = cx.add_window_view(|window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                let mut entries: Vec<_> = (0..9)
                    .map(|i| {
                        MenuEntry::new(format!("Action {i}"))
                            .disabled("Waiting")
                            .unwrap()
                            .with_separator_after(separator && i == 3)
                    })
                    .collect();
                entries.push(MenuEntry::new("Close panel"));
                Menu::new("More", entries, appearance, 0, cx)
            });
            redraw(cx);
            let trigger = cx.debug_bounds("menu").unwrap();
            cx.simulate_click(trigger.center(), Modifiers::none());
            redraw(cx);
            let popup = cx.debug_bounds("menu-popup").unwrap();
            let first = cx.debug_bounds("menu-note:Action 0:Waiting").unwrap();
            assert!(first.top() >= popup.top() && first.bottom() <= popup.bottom());
            assert_eq!(menu.read_with(cx, |menu, _| menu.active_index()), Some(9));
            cx.simulate_keystrokes("end");
            redraw(cx);
            let active = cx.debug_bounds("menu-active-row").unwrap();
            assert!(active.top() >= popup.top() && active.bottom() <= popup.bottom());
        }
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
        let pixel = cx.update(|w, _| px(1. / w.scale_factor()));
        assert!((active.size.height - px(1.6 * FontSize::MAX.pixels())).abs() <= pixel);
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
        assert!((active.size.height - px(1.6 * FontSize::MAX.pixels())).abs() <= pixel);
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
