// Focus and paint-probe primitives adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/tab_stop.rs and crates/gpui/src/elements/canvas.rs
// (Apache-2.0). Paging, selection and bounded construction are original.
// See ../NOTICE.md.
//
// Contract 46 widens the strip (S1-CG plan 3.5, `hbs_ui.md` 46.20): items with a tooltip, a
// dirty flag and a close mark, the cause of a selection, a selection that takes no focus,
// and a frame record. Items with marks come through `set_items`; the hover listener and the
// nested tooltips use the API of the same commit, crates/gpui/src/elements/div.rs.
use crate::{
    Tooltip, TruncatedLabel, UiAppearance, UiLanguage, UiPhrase, UiStyle, focus_handle,
    icons::Icon, label_text::elided_text, metrics::FONT_FAMILY, painted_text, theme::Token,
};
use gpui::{
    Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Pixels, Render, SharedString,
    Stateful, Window, canvas, div, prelude::*, px,
};
use std::{
    cell::{Cell, RefCell},
    fmt,
    ops::Range,
    rc::Rc,
};

/// The tooltip line of a dirty item and of a paging control with a dirty item on its side
/// (`ux.md` 3, the state word of a document; both halves are its declared pair).
pub const TAB_DIRTY_TOOLTIP: UiPhrase = UiPhrase::new("Unsaved", "저장 안 됨");
/// The tooltip of the close mark.
pub const TAB_CLOSE_TOOLTIP: UiPhrase = UiPhrase::new("Close", "닫기");
/// The tooltip of the paging control before the visible page.
pub const TAB_PREVIOUS_TOOLTIP: UiPhrase = UiPhrase::new("Previous tab", "이전 탭");
/// The tooltip of the paging control after the visible page.
pub const TAB_NEXT_TOOLTIP: UiPhrase = UiPhrase::new("Next tab", "다음 탭");
/// What an empty strip shows.
pub const TAB_EMPTY: UiPhrase = UiPhrase::new("No tabs", "탭 없음");

/// Why the selection changed, so that a host can tell a click from strip navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabSelectCause {
    /// A click on a tab. Focus is on the strip. Also a click on the tab that was selected
    /// already, with `changed: false`.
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
    /// Contract 28: `false` for a pointer press on the tab that was selected already
    /// (`hbs_ui.md` 28.11); every other event is a change of the selection.
    pub changed: bool,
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
}

impl TabItemError {
    pub fn message_in(&self, language: UiLanguage) -> String {
        match self {
            Self::EmptyLabel { index } => crate::ui_format!(
                language,
                "The label of tab {index} is empty",
                "탭 {index}의 제목이 비어 있습니다"
            ),
        }
    }
}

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

/// Widths for the painted page at one font and viewport size. Replacing items
/// discards the page, and moving the pointer does not remeasure file names.
struct TabPageWidths {
    visible: Range<usize>,
    usable: f32,
    font_size: f32,
    widths: Vec<f32>,
}

/// A paged strip. One roving focus stays on the strip as its visible page changes.
/// Items are supplied before rendering; only the visible page creates elements.
///
/// Items given by [`TabBar::set_items`] are drawn with two places that are always reserved
/// beside the label, so a tab never changes width: the dirty mark at the left, shown while
/// the item is dirty, and the close mark at the right, shown while the pointer is over a
/// closable tab. Such a tab has one tooltip. Items made from labels are drawn as in
/// contract 3.
pub struct TabBar {
    items: Vec<TabItem>,
    /// The last replacement came from `set_items`: the tabs carry the two places.
    marked: bool,
    compact: bool,
    compact_fit: Option<(f32, f32, bool)>,
    /// The tab the pointer is over, from the tab's hover listener; only a painted tab
    /// counts.
    hovered: Option<usize>,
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
    page_widths: Option<TabPageWidths>,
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
            marked: false,
            compact: false,
            compact_fit: None,
            hovered: None,
            appearance,
            focus: focus_handle(tab_index, cx),
            previous_focus: focus_handle(tab_index, cx),
            next_focus: focus_handle(tab_index, cx),
            bounds: Rc::new(Cell::new(None)),
            visible: 0..0,
            page_widths: None,
            frame: Rc::new(RefCell::new(TabStripFrame::default())),
        }
    }

    /// Center work tabs fit their captions and keep the active document's close control visible.
    pub fn document_strip(
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            compact: true,
            ..Self::new(Vec::new(), appearance, tab_index, cx)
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
        self.replace(
            labels.into_iter().map(TabItem::new).collect(),
            false,
            window,
            cx,
        );
    }

    /// Replaces the set with items that may be dirty, closable and have a tooltip. Refused
    /// as a whole, and nothing changes, when an item's label is empty or only white space
    /// (the first such item). Selection and focus follow the rules of `set_tabs`.
    pub fn set_items(
        &mut self,
        items: Vec<TabItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), TabItemError> {
        if let Some(index) = items.iter().position(|item| item.label.trim().is_empty()) {
            return Err(TabItemError::EmptyLabel { index });
        }
        self.replace(items, true, window, cx);
        Ok(())
    }

    fn replace(
        &mut self,
        items: Vec<TabItem>,
        marked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let had_focus = self.focus.contains_focused(window, cx)
            || self.previous_focus.is_focused(window)
            || self.next_focus.is_focused(window);
        self.items = items;
        self.page_widths = None;
        self.compact_fit = None;
        self.marked = marked;
        self.dirty = dirty_indices(&self.items);
        self.selected = if self.items.is_empty() {
            None
        } else {
            Some(self.selected.unwrap_or(0).min(self.items.len() - 1))
        };
        if self.hovered.is_some_and(|index| index >= self.items.len()) {
            self.hovered = None;
        }
        if had_focus {
            window.focus(&self.focus, cx);
        }
        cx.notify();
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
        // A press on the tab that is selected already says so (contract 28, `hbs_ui.md`
        // 28.11): the host gives focus to that tab's view. Keys, paging and `select` emit only
        // on a change.
        if changed || cause == TabSelectCause::Pointer {
            cx.emit(TabSelected {
                index,
                cause,
                changed,
            });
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

/// The bounds of the dirty mark and of the close mark one tab painted in a frame.
type MarkBounds = (Option<Bounds<Pixels>>, Option<Bounds<Pixels>>);

// Insets inside the one-DIP tab border. The label and trailing marks share this space.
const TAB_LEFT_INSET: f32 = 11.;
const TAB_RIGHT_INSET: f32 = 9.;

impl TabBar {
    fn caption_width(item: &TabItem, viewport: f32, style: UiStyle, window: &Window) -> f32 {
        let metrics = style.metrics;
        let text = if item.label.chars().nth(255).is_some() {
            viewport
        } else {
            let run = gpui::TextRun {
                len: item.label.len(),
                font: gpui::font(FONT_FAMILY),
                ..Default::default()
            };
            f32::from(
                window
                    .text_system()
                    .shape_line(item.label.clone(), px(metrics.ui_font_size()), &[run], None)
                    .width,
            )
        };
        let places = u8::from(item.dirty || item.closable) + u8::from(item.closable);
        (text
            + f32::from(metrics.scaled_px(TAB_LEFT_INSET + TAB_RIGHT_INSET))
            + 2. * metrics.line()
            + metrics.icon_size() * f32::from(places)
            + 1.)
            .ceil()
    }

    /// Stop as soon as a whole page cannot fit, even if the project has thousands of tabs.
    fn captions_fit(&mut self, width: f32, style: UiStyle, window: &Window) -> bool {
        let font_size = style.metrics.ui_font_size();
        if let Some((old_width, old_size, fit)) = self.compact_fit
            && old_width == width
            && old_size == font_size
        {
            return fit;
        }
        let mut left = width;
        let fit = self.items.iter().all(|item| {
            left -= Self::caption_width(item, width, style, window);
            left >= 0.
        });
        self.compact_fit = Some((width, font_size, fit));
        fit
    }

    /// Reserve every visible tab's navigation slot first. Long labels share the
    /// remaining strip space in proportion to their measured shortfall.
    fn fit_visible_labels(&mut self, usable: f32, style: UiStyle, window: &Window) {
        let metrics = style.metrics;
        if self.page_widths.as_ref().is_some_and(|page| {
            page.visible == self.visible
                && page.usable == usable
                && page.font_size == metrics.ui_font_size()
        }) {
            return;
        }
        let count = self.visible.len();
        let minimum = if self.compact {
            f32::from(metrics.scaled_px(TAB_LEFT_INSET + TAB_RIGHT_INSET)) + 2. * metrics.line()
        } else {
            metrics.tab_width()
        };
        let base = minimum.min(usable / count.max(1) as f32);
        let spare = (usable - base * count as f32).max(0.);
        let mut widths = vec![base; count];
        if spare > 0. && self.marked {
            for (width, item) in widths.iter_mut().zip(&self.items[self.visible.clone()]) {
                *width = base.max(Self::caption_width(item, usable, style, window));
            }
            let requested: f32 = widths.iter().map(|w| w - base).sum();
            if requested > spare {
                for width in &mut widths {
                    *width = base + (*width - base) * spare / requested;
                }
            }
        }
        self.page_widths = Some(TabPageWidths {
            visible: self.visible.clone(),
            usable,
            font_size: metrics.ui_font_size(),
            widths,
        });
    }

    /// The content of a tab of `set_items`: the dirty place, the label, the close place, the
    /// hover listener and the one tooltip of the tab.
    fn marked_tab(
        &self,
        tab: Stateful<Div>,
        index: usize,
        marks: &Rc<Cell<MarkBounds>>,
        style: UiStyle,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let metrics = style.metrics;
        let theme = style.theme;
        let item = &self.items[index];
        let slot = || {
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w(px(metrics.icon_size()))
                .h_full()
        };
        let mut dirty = slot();
        if item.dirty {
            let marks = marks.clone();
            dirty = dirty.child(
                dirty_dot(style).relative().child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, _, _| marks.set((Some(bounds), marks.get().1)),
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
            );
        }
        let close_label = item.label.clone();
        // A clean work tab lends its reserved dirty slot to the close hit target. The cross
        // sits near the title, while the full right edge and the dirty tab's width stay put.
        let use_dirty_slot_for_close = self.compact && item.closable && !item.dirty;
        let mut close = slot()
            .when(use_dirty_slot_for_close, |target| {
                target
                    .w(px(2. * metrics.icon_size()))
                    .justify_start()
                    .pl(metrics.gap(crate::metrics::Space::Tight))
            })
            .id(("tab-close", index))
            .debug_selector(move || format!("tab-close:{close_label}"))
            .relative();
        if item.closable
            && (self.hovered == Some(index) || (self.compact && self.selected == Some(index)))
        {
            let marks = marks.clone();
            let appearance = self.appearance.clone();
            close = close
                .cursor_pointer()
                .hover(move |s| s.bg(theme.color(Token::GhostHover)))
                .tooltip(move |_, cx| {
                    cx.new(|cx| {
                        Tooltip::localized(
                            TAB_CLOSE_TOOLTIP.english,
                            TAB_CLOSE_TOOLTIP.korean,
                            appearance.clone(),
                            cx,
                        )
                    })
                    .into()
                })
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(TabCloseRequested { index });
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .debug_selector(move || format!("tab-close-glyph-{index}"))
                        .flex()
                        .flex_shrink_0()
                        .child(Icon::Close.draw(theme, Token::Icon, metrics)),
                )
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, _, _| marks.set((marks.get().0, Some(bounds))),
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
        }
        let first = item.tooltip.clone().unwrap_or_else(|| item.label.clone());
        let item_dirty = item.dirty;
        let appearance = self.appearance.clone();
        let (before, after) = if self.compact {
            (None, Some(dirty))
        } else {
            (Some(dirty), None)
        };
        let reserve_mark = (item.dirty || item.closable) && !use_dirty_slot_for_close;
        tab.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            if *hovered {
                this.hovered = Some(index);
            } else if this.hovered == Some(index) {
                this.hovered = None;
            }
            cx.notify();
        }))
        .tooltip(move |_, cx| {
            let [english, korean] = with_dirty_line([first.clone(), first.clone()], item_dirty);
            cx.new(|cx| Tooltip::localized(english, korean, appearance.clone(), cx))
                .into()
        })
        .when(reserve_mark, |tab| tab.children(before))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(elided_text(
                    item.label.clone(),
                    style,
                    crate::label_text::LabelRole::Body,
                    if self.selected == Some(index) {
                        Token::Text
                    } else {
                        Token::TextMuted
                    },
                )),
        )
        .when(reserve_mark, |tab| tab.children(after))
        .when(item.closable, |tab| tab.child(close))
    }
}

/// `first` in English and in Korean, and under each the line of [`TAB_DIRTY_TOOLTIP`] in that
/// language when `dirty`.
fn with_dirty_line(first: [SharedString; 2], dirty: bool) -> [SharedString; 2] {
    let [english, korean] = first;
    if dirty {
        [
            format!("{english}\n{}", TAB_DIRTY_TOOLTIP.english).into(),
            format!("{korean}\n{}", TAB_DIRTY_TOOLTIP.korean).into(),
        ]
    } else {
        [english, korean]
    }
}

/// A paging control's tooltip, with the dirty line when a dirty item lies on its side.
fn paging_tooltip(
    phrase: UiPhrase,
    dirty: bool,
    appearance: Entity<UiAppearance>,
    cx: &mut gpui::App,
) -> gpui::AnyView {
    let [english, korean] = with_dirty_line([phrase.english.into(), phrase.korean.into()], dirty);
    cx.new(|cx| Tooltip::localized(english, korean, appearance, cx))
        .into()
}

/// The dirty mark: a filled circle in the `icon` token, drawn by the kit (no icon file). It is
/// a dot whose shape is its meaning (`ux.md` 2.1.1, 3), not a box, so the square corners of
/// every box (ADR 0046) leave it round. The only other round shapes the kit paints are the
/// track and knob of a toggle's switch (ADR 0050, `toggle.rs`).
fn dirty_dot(style: UiStyle) -> Div {
    let size = style.metrics.padding();
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(size / 2.))
        .bg(style.theme.color(Token::Icon))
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
        let overflow = if self.compact {
            !self.captions_fit(width, style, window)
        } else {
            self.items.len() as f64 * f64::from(metrics.tab_width()) > f64::from(width)
        };
        let navigation_width = if overflow {
            metrics.button_height().min(width / 3.)
        } else {
            0.
        };
        let usable = (width - 2. * navigation_width).max(0.);
        let capacity = if overflow {
            ((usable / metrics.tab_width()).floor() as usize).max(1)
        } else {
            self.items.len().max(1)
        };
        let start = self
            .selected
            .map(|index| index / capacity * capacity)
            .unwrap_or(0);
        let end = start.saturating_add(capacity).min(self.items.len());
        self.visible = start..end;
        // The hover listener of a tab that is not painted cannot report the pointer leaving.
        if self
            .hovered
            .is_some_and(|index| !self.visible.contains(&index))
        {
            self.hovered = None;
        }
        // The prepared dirty indices are ascending, so their ends decide both sides.
        let dirty_before = self.dirty.first().is_some_and(|&index| index < start);
        let dirty_after = self.dirty.last().is_some_and(|&index| index >= end);
        *self.frame.borrow_mut() = TabStripFrame {
            tabs: Vec::with_capacity(self.visible.len()),
            dirty_before,
            dirty_after,
        };
        self.fit_visible_labels(usable, style, window);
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
                    .relative()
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
                        paging_tooltip(TAB_PREVIOUS_TOOLTIP, dirty_before, appearance.clone(), cx)
                    })
                    .when(dirty_before, |control| {
                        control.child(
                            dirty_dot(style)
                                .debug_selector(|| "tabs-previous-dirty".into())
                                .absolute()
                                .top(px(metrics.space()))
                                .right(px(metrics.space())),
                        )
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
        let widths = self
            .page_widths
            .as_ref()
            .map_or(&[][..], |page| page.widths.as_slice());
        for (index, &tab_width) in self.visible.clone().zip(widths) {
            let active = self.selected == Some(index);
            // The first closable tab after the strip's fixed tabs draws the boundary between
            // the two groups (review L18): a line in the border colour at its start.
            let boundary =
                index > 0 && self.items[index].closable && !self.items[index - 1].closable;
            let focused =
                active && self.focus.is_focused(window) && window.last_input_was_keyboard();
            let painted = self.frame.clone();
            // The bounds of the two marks painted in this frame, written by the marks and read
            // by the tab's recorder, which paints after them.
            let marks: Rc<Cell<MarkBounds>> = Rc::new(Cell::new((None, None)));
            let recorded = marks.clone();
            let label = self.items[index].label.clone();
            let tab = div()
                .id(("tab", index))
                .debug_selector(move || format!("tab:{label}"))
                .relative()
                .w(px(tab_width))
                .h_full()
                .min_w_0()
                .flex_shrink_0()
                .flex()
                .items_center()
                .pl(metrics.scaled_px(TAB_LEFT_INSET))
                .pr(metrics.scaled_px(TAB_RIGHT_INSET))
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
                .when(boundary, |tab| {
                    tab.child(
                        div()
                            .debug_selector(|| "tab-group-boundary".into())
                            .absolute()
                            .left_0()
                            .top_0()
                            .h_full()
                            .w(px(metrics.line()))
                            .bg(theme.color(Token::Border)),
                    )
                });
            let tab = if self.marked {
                self.marked_tab(tab, index, &marks, style, cx)
            } else {
                tab.child(
                    TruncatedLabel::new(
                        ("tab-label", index),
                        self.items[index].label.clone(),
                        self.appearance.clone(),
                    )
                    .color(if active {
                        Token::Text
                    } else {
                        Token::TextMuted
                    }),
                )
            };
            root = root.child(
                tab.map(|tab| {
                    tab.child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .bottom_0()
                            .w(px(metrics.line()))
                            .bg(theme.color(Token::BorderVariant)),
                    )
                })
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, _, _| {
                            let (dirty_mark, close_mark) = recorded.get();
                            painted.borrow_mut().tabs.push(TabFrame {
                                index,
                                // The recorder fills the padding box; the tab's border is
                                // one line on every side.
                                bounds: bounds.dilate(px(metrics.line())),
                                selected: active,
                                dirty_mark,
                                close_mark,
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
                    .child(painted_text(TAB_EMPTY.text(style.language))),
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
                    .relative()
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
                        paging_tooltip(TAB_NEXT_TOOLTIP, dirty_after, appearance.clone(), cx)
                    })
                    .when(dirty_after, |control| {
                        control.child(
                            dirty_dot(style)
                                .debug_selector(|| "tabs-next-dirty".into())
                                .absolute()
                                .top(px(metrics.space()))
                                .right(px(metrics.space())),
                        )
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

#[cfg(test)]
// Unwraps below are assertions about the test platform and deliberately fail the test.
#[allow(clippy::unwrap_used)]
mod tooltip_tests {
    //! The one tooltip of a tab of `set_items` and the tooltips of the paging controls
    //! (contract 46). The texts are read from the kit's tooltip view as it renders.
    use super::*;
    use crate::tooltip::take_rendered_tooltips;
    use gpui::{AppContext, Modifiers, Point, TestAppContext, VisualTestContext, size};
    use std::time::Duration;

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        cx.run_until_parked();
    }

    /// Moves the pointer to `position`, waits past the tooltip delay and returns the texts
    /// of the tooltips the window rendered in the frame after it.
    fn tooltips_at(position: Point<Pixels>, cx: &mut VisualTestContext) -> Vec<SharedString> {
        cx.simulate_mouse_move(position, None, Modifiers::none());
        redraw(cx);
        cx.executor().advance_clock(Duration::from_secs(1));
        take_rendered_tooltips();
        redraw(cx);
        take_rendered_tooltips()
    }

    fn strip(
        items: Vec<TabItem>,
        width: f32,
        cx: &mut TestAppContext,
    ) -> (Entity<TabBar>, &mut VisualTestContext) {
        let (bar, cx) = cx.add_window_view(|window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            TabBar::new(Vec::new(), appearance, 1, cx)
        });
        cx.simulate_resize(size(px(width), px(120.)));
        cx.update(|window, cx| bar.update(cx, |bar, cx| bar.set_items(items, window, cx)))
            .unwrap();
        redraw(cx);
        redraw(cx);
        (bar, cx)
    }

    #[gpui::test]
    fn work_tab_close_ink_follows_the_name_and_preserves_the_dirty_and_click_slots(
        cx: &mut TestAppContext,
    ) {
        use crate::metrics::FontSize;
        cx.update(|cx| crate::install_fonts(cx).unwrap());
        let (bar, win) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            TabBar::document_strip(look, 1, cx)
        });
        win.simulate_resize(size(px(720.), px(100.)));
        let file = "boot.hbt";
        let mut item = TabItem::new(file);
        item.closable = true;
        let closed = Rc::new(Cell::new(None));
        let seen = closed.clone();
        win.update(|_, cx| {
            cx.subscribe(&bar, move |_, ev: &TabCloseRequested, _| {
                seen.set(Some(ev.index))
            })
            .detach();
        });
        for font in [12, 14, 18, 24] {
            win.update(|w, cx| {
                let look = bar.read(cx).appearance.clone();
                look.update(cx, |look, cx| {
                    look.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
                });
                bar.update(cx, |bar, cx| bar.set_items(vec![item.clone()], w, cx))
                    .unwrap();
            });
            redraw(win);
            redraw(win);
            let tab = bar.read_with(win, |b, _| b.frame().tabs[0].clone());
            let hit = tab.close_mark.unwrap();
            let cross = win.debug_bounds("tab-close-glyph-0").unwrap();
            let name = crate::label_text::take_painted_labels()
                .into_iter()
                .rev()
                .find(|r| r.source == file)
                .unwrap();
            assert_eq!(name.painted, file);
            let name_right = win.update(|w, _| {
                let text = w.text_system();
                let line = text.shape_line(
                    file.into(),
                    name.font_size,
                    &[gpui::TextRun {
                        len: file.len(),
                        font: gpui::font(FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                );
                let run = line.runs.last().unwrap();
                let glyph = run.glyphs.last().unwrap();
                let ink = text
                    .typographic_bounds(run.font_id, name.font_size, 't')
                    .unwrap();
                name.bounds.left() + glyph.position.x + ink.right()
            });
            // x.svg's 24-unit box has its first stroke at x=5 including the round cap.
            let gap = cross.left() + cross.size.width * (5. / 24.) - name_right;
            let ratio = font as f32 / 14.;
            assert!((gap - px(9. * ratio)).abs() <= px(2.), "UI {font}: {gap:?}");
            assert!(tab.dirty_mark.is_none());
            assert!((hit.size.width - px(2. * font as f32)).abs() <= px(1.));
            closed.set(None);
            win.simulate_click(
                gpui::point(hit.right() - px(1.), hit.center().y),
                Modifiers::none(),
            );
            assert_eq!(closed.get(), Some(0));
            let mut dirty = item.clone();
            dirty.dirty = true;
            win.update(|w, cx| bar.update(cx, |bar, cx| bar.set_items(vec![dirty], w, cx)))
                .unwrap();
            redraw(win);
            let marked = bar.read_with(win, |b, _| b.frame().tabs[0].clone());
            assert_eq!(marked.bounds, tab.bounds);
            let dot = marked.dirty_mark.unwrap();
            let target = marked.close_mark.unwrap();
            assert!(dot.left() > name_right && dot.right() <= target.left());
            assert_eq!(target.right(), hit.right());
        }
    }

    /// The ordinary studio tabs have room for their full bilingual labels alongside a
    /// closable file. A mutation that gives the panel labels permanent close/dirty slots
    /// takes that space away. Inspect the text actually shaped for the tab, including any
    /// ellipsis introduced by the measured layout.
    #[gpui::test]
    fn studio_tab_titles_are_painted_in_full_at_the_default_ui_size(cx: &mut TestAppContext) {
        use crate::label_text::take_painted_labels;
        cx.update(|cx| crate::install_fonts(cx).unwrap());
        for labels in [
            ["Welcome", "Review", "Pack manager", "action-event.hbt"],
            ["환영", "검토", "팩 관리자", "전원_시동_측정_기록.csv"],
        ] {
            let mut items: Vec<_> = labels.iter().map(|word| TabItem::new(*word)).collect();
            items[3].closable = true;
            items[3].dirty = true;
            let (bar, cx) = strip(items, 720., cx);
            cx.update(|window, cx| {
                bar.update(cx, |bar, cx| {
                    bar.compact = true;
                    bar.page_widths = None;
                    bar.select(3, window, cx).unwrap();
                })
            });
            take_painted_labels();
            redraw(cx);
            let text = take_painted_labels();
            let tabs = bar.read_with(cx, |bar, _| bar.frame().tabs);
            assert!(tabs[3].dirty_mark.is_some());
            assert!(tabs[3].close_mark.is_some());
            assert!(tabs[1].bounds.size.width < tabs[3].bounds.size.width);
            assert!(tabs[3].bounds.right() <= px(720.));
            for (index, label) in labels.iter().enumerate() {
                let painted = text
                    .iter()
                    .find(|r| r.source == *label && r.painted == *label)
                    .expect("studio tab title in full");
                if index < 3 {
                    let selector = Box::leak(format!("tab:{label}").into_boxed_str());
                    let tab = cx.debug_bounds(selector).expect("whole tab");
                    assert!(
                        (painted.bounds.left() - tab.left() - px(12.)).abs() < px(1.),
                        "{label} left inset"
                    );
                    assert!(
                        (tab.right() - painted.bounds.right() - px(10.)).abs() < px(1.),
                        "{label} right inset"
                    );
                }
            }
        }
    }

    /// Catches the empty strip's line drawn in Korean only or not following a change of
    /// language. The shell draws no empty strip (its center strip shows while an entry is
    /// active), so the kit's own window is the place this line is drawn (S7-LANG2).
    #[gpui::test]
    fn the_empty_strip_line_is_in_the_window_language(cx: &mut TestAppContext) {
        let (bar, cx) = strip(Vec::new(), 400., cx);
        let painted = |cx: &mut VisualTestContext, text: &str| {
            let selector: &'static str = Box::leak(crate::text_selector(text).into_boxed_str());
            cx.debug_bounds(selector).is_some()
        };
        assert!(painted(cx, "No tabs") && !painted(cx, "탭 없음"));
        let appearance = bar.read_with(cx, |bar, _| bar.appearance.clone());
        cx.update(|_, cx| {
            appearance.update(cx, |look, cx| look.set_language(UiLanguage::Korean, cx))
        });
        redraw(cx);
        assert!(painted(cx, "탭 없음") && !painted(cx, "No tabs"));
    }

    #[gpui::test]
    fn a_marked_tab_has_one_tooltip_and_its_close_mark_says_close(cx: &mut TestAppContext) {
        let items = vec![
            TabItem {
                tooltip: Some("견본 폴더/전원 시험.hbt".into()),
                dirty: true,
                closable: true,
                ..TabItem::new("전원 시험.hbt")
            },
            TabItem {
                closable: true,
                ..TabItem::new("통신 시험.hbt")
            },
            TabItem {
                dirty: true,
                ..TabItem::new("설정")
            },
        ];
        let (bar, cx) = strip(items, 800., cx);
        let tabs = bar.read_with(cx, |bar, _| bar.frame().tabs);
        assert_eq!(tabs.len(), 3);
        // The first line is the item's tooltip; a dirty item adds the line of the state word,
        // in the window's language (English by default). The item's own words are not
        // translated.
        assert_eq!(
            tooltips_at(tabs[0].bounds.center(), cx),
            ["견본 폴더/전원 시험.hbt\nUnsaved"]
        );
        let close = bar.read_with(cx, |bar, _| bar.frame().tabs[0].close_mark.unwrap());
        assert_eq!(tooltips_at(close.center(), cx), ["Close"]);
        // Without a tooltip of its own the first line is the whole label; the label shows no
        // tooltip of its own beside it.
        assert_eq!(tooltips_at(tabs[1].bounds.center(), cx), ["통신 시험.hbt"]);
        assert_eq!(tooltips_at(tabs[2].bounds.center(), cx), ["설정\nUnsaved"]);
        // The open tooltip follows a change of language without the pointer moving.
        let appearance = bar.read_with(cx, |bar, _| bar.appearance.clone());
        cx.update(|_, cx| {
            appearance.update(cx, |look, cx| look.set_language(UiLanguage::Korean, cx))
        });
        take_rendered_tooltips();
        redraw(cx);
        assert_eq!(take_rendered_tooltips(), ["설정\n저장 안 됨"]);
        // The close mark shows while its tab is hovered.
        assert_eq!(
            tooltips_at(tabs[0].bounds.center(), cx),
            ["견본 폴더/전원 시험.hbt\n저장 안 됨"]
        );
        assert_eq!(tooltips_at(close.center(), cx), ["닫기"]);
    }

    #[gpui::test]
    fn a_paging_control_with_a_dirty_tab_beside_it_adds_the_dirty_line(cx: &mut TestAppContext) {
        let items: Vec<TabItem> = (0..8)
            .map(|i| TabItem {
                dirty: i == 7,
                closable: true,
                ..TabItem::new(format!("견본 {i}.hbt"))
            })
            .collect();
        let (bar, cx) = strip(items, 400., cx);
        let frame = bar.read_with(cx, |bar, _| bar.frame());
        assert!(frame.dirty_after && !frame.dirty_before);
        let next = cx.debug_bounds("tabs-next").unwrap();
        assert_eq!(tooltips_at(next.center(), cx), ["Next tab\nUnsaved"]);
        let previous = cx.debug_bounds("tabs-previous").unwrap();
        assert_eq!(tooltips_at(previous.center(), cx), ["Previous tab"]);
        let appearance = bar.read_with(cx, |bar, _| bar.appearance.clone());
        cx.update(|_, cx| {
            appearance.update(cx, |look, cx| look.set_language(UiLanguage::Korean, cx))
        });
        assert_eq!(tooltips_at(next.center(), cx), ["다음 탭\n저장 안 됨"]);
        assert_eq!(tooltips_at(previous.center(), cx), ["이전 탭"]);
    }
}
