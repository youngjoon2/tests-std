//! The picker and its label matcher (contract 46; S1-CG plan 3.2, `hbs_ui.md` 46.16).
//!
//! A query field above a virtualized list. The caller filters and ranks; the picker shows
//! what it is given for the query it was given. [`match_label`] is the kit's matcher a
//! caller may use for that.
//
// Virtual rows, capture-phase key listener, highlighted text and paint probes use the API of
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{uniform_list,div,text,canvas}.rs (Apache-2.0), as this kit's
// combo box does. See ../NOTICE.md. Item policy, keys and the matcher are original.

use crate::{
    InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, metrics::FONT_FAMILY,
    text_input::after_composition, theme::Token,
};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    HighlightStyle, KeyDownEvent, MouseButton, Pixels, Render, ScrollStrategy, SharedString,
    StyledText, UniformListScrollHandle, Window, canvas, div, prelude::*, px, uniform_list,
};
use std::{cell::RefCell, ops::Range, rc::Rc};

/// Rows shown before the list scrolls (ours).
pub const PICKER_MAX_ROWS: usize = 12;
/// What the list shows while no items for the current query have arrived (`ux.md` 2.1.2,
/// "문구").
pub const PICKER_SEARCHING: crate::UiPhrase = crate::UiPhrase::new("Searching", "찾는 중");

/// One row of the list. `matches` are UTF-8 byte ranges of `label`, ascending and not
/// overlapping, each on character boundaries. An item with `disabled_reason` is shown with
/// its reason and can be neither active nor confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerItem {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub hint: Option<SharedString>,
    pub matches: Vec<Range<usize>>,
    pub disabled_reason: Option<SharedString>,
}

impl PickerItem {
    /// An enabled item with only an id and a label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> PickerItem {
        PickerItem {
            id: id.into(),
            label: label.into(),
            detail: None,
            hint: None,
            matches: Vec::new(),
            disabled_reason: None,
        }
    }
}

/// What is wrong with one item of a set given to [`Picker::set_items`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerItemFault {
    Multiline,
    MissingDisabledReason,
    ReversedRange,
    OutsideLabel,
    CharacterBoundary,
    RangeOrder,
}

impl PickerItemFault {
    fn message(self, lang: crate::UiLanguage) -> &'static str {
        match self {
            Self::Multiline => {
                lang.label("The text contains a line break", "글자에 줄바꿈이 있습니다")
            }
            Self::MissingDisabledReason => lang.label(
                "Disabled item has no reason",
                "꺼 둔 항목에 이유가 없습니다",
            ),
            Self::ReversedRange => {
                lang.label("Match range is reversed", "일치 범위가 뒤집혔습니다")
            }
            Self::OutsideLabel => lang.label(
                "Match falls outside the label",
                "일치 범위가 제목 밖에 있습니다",
            ),
            Self::CharacterBoundary => lang.label(
                "Match splits a UTF-8 character",
                "일치 범위가 UTF-8 문자를 나눕니다",
            ),
            Self::RangeOrder => lang.label(
                "Match ranges overlap or are out of order",
                "일치 범위가 겹치거나 순서가 어긋났습니다",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerError {
    /// The item `index` of the set has the fault; the set is refused as a whole.
    Item {
        index: usize,
        fault: PickerItemFault,
    },
}

impl PickerError {
    pub fn text_in(&self, lang: crate::UiLanguage) -> String {
        match self {
            Self::Item { index, fault } => crate::ui_format!(
                lang,
                "Item {index}: {}",
                "항목 {index}: {}",
                fault.message(lang)
            ),
        }
    }
}

/// What a key of [`PICKER_KEYMAP`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerAction {
    Next,
    Previous,
    PageDown,
    PageUp,
    Confirm,
    Dismiss,
}

/// The picker's keys, taken while its field has focus and nothing is composing. Every
/// other key is the field's.
pub const PICKER_KEYMAP: [(&str, PickerAction); 6] = [
    ("down", PickerAction::Next),
    ("up", PickerAction::Previous),
    ("pagedown", PickerAction::PageDown),
    ("pageup", PickerAction::PageUp),
    ("enter", PickerAction::Confirm),
    ("escape", PickerAction::Dismiss),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerEvent {
    /// The confirmed value of the field changed; the caller answers with `set_items`.
    QueryChanged(SharedString),
    /// `enter` or a click on an enabled item. The picker closes nothing itself.
    Confirmed {
        index: usize,
        id: SharedString,
    },
    Dismissed,
    Rejected(InputError),
    RenderFailed(SharedString),
}

/// What the list holds for the current query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerContent {
    /// No items for the current query have arrived; the list shows [`PICKER_SEARCHING`].
    Searching,
    /// The items for the current query are an empty set; the list shows the empty label.
    Empty,
    Items,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRowFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub active: bool,
    pub disabled: bool,
}

/// What the picker holds and what its last paint submitted; not a reading of the screen.
/// `content` is the state of the list; the other fields stay empty until a paint records
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerFrame {
    pub content: PickerContent,
    pub constructed: usize,
    pub rows: Vec<PickerRowFrame>,
    pub bounds: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
}

/// A query field above a list. Focus stays in the field; the active row is a mark in the
/// list, not a focus position. The parent gives the picker a finite width; the list is as
/// high as its rows, at most [`PICKER_MAX_ROWS`] of them, and a parent may give it less.
pub struct Picker {
    input: Entity<TextInput>,
    appearance: Entity<UiAppearance>,
    empty_label: SharedString,
    /// The accepted set, as given.
    items: Vec<PickerItem>,
    /// The indices of the enabled items of `items`, ascending; prepared when a set is
    /// accepted, so that moving never walks the set.
    enabled: Vec<usize>,
    /// The version of the field value the accepted set answers. The set is shown only while
    /// the field still holds that value (as the combo box binds its candidates).
    answered: Option<Rc<()>>,
    /// Counts accepted sets. Rows of an earlier set carry another element id and another
    /// number, so a press on them never confirms an item of a later set.
    batch: u64,
    content: PickerContent,
    active: Option<usize>,
    scroll: UniformListScrollHandle,
    /// The list's vertical bar: a list longer than [`PICKER_MAX_ROWS`] rows scrolls, and the
    /// kit's bar shows it (`ux.md` 4, J57; BB3-UI F1).
    bar: crate::scrollbar::Scrollbar,
    frame: Rc<RefCell<PickerFrame>>,
    /// `tab` and `shift-tab` go on to the focus order around the picker instead of being
    /// taken (`set_tab_passes`).
    tab_passes: bool,
}

impl EventEmitter<PickerEvent> for Picker {}

impl Focusable for Picker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Picker {
    /// An idle picker: an empty field with `placeholder`, no items, nothing active. The
    /// kit's key protection is installed before (`install_text_input_keymap`). A placeholder
    /// the field refuses (one with a line break) is not shown; the refusal is emitted as
    /// [`PickerEvent::Rejected`] before any subscriber can exist, so a caller passes one
    /// line.
    pub fn new(
        appearance: Entity<UiAppearance>,
        placeholder: impl Into<SharedString>,
        empty_label: impl Into<SharedString>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                tab_index,
                window,
                cx,
            )
        });
        let placeholder = placeholder.into();
        if let Err(error) = input.update(cx, |input, cx| {
            input.as_picker_query(window, cx);
            input.set_placeholder(placeholder, window, cx)
        }) {
            cx.emit(PickerEvent::Rejected(error));
        }
        cx.subscribe(&input, Self::input_event).detach();
        cx.observe(&appearance, |this: &mut Self, _, cx| {
            // A new row height invalidates the pixel offset; keep the active row in view.
            if let Some(index) = this.active {
                this.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            cx.notify();
        })
        .detach();
        let scroll = UniformListScrollHandle::new();
        Self {
            input,
            appearance,
            empty_label: empty_label.into(),
            items: Vec::new(),
            enabled: Vec::new(),
            answered: None,
            batch: 0,
            content: PickerContent::Searching,
            active: None,
            bar: crate::scrollbar::Scrollbar::new(
                crate::scrollbar::ScrollAxis::Vertical,
                scroll.clone(),
            ),
            scroll,
            frame: Rc::new(RefCell::new(PickerFrame {
                content: PickerContent::Searching,
                constructed: 0,
                rows: Vec::new(),
                bounds: None,
                viewport: None,
            })),
            tab_passes: false,
        }
    }

    /// Replaces display text in an open picker while preserving its query and focus.
    pub fn set_labels(
        &mut self,
        placeholder: impl Into<SharedString>,
        empty_label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let placeholder = placeholder.into();
        if self
            .input
            .update(cx, |input, cx| {
                input.set_placeholder(placeholder, window, cx)
            })
            .is_ok()
        {
            self.empty_label = empty_label.into();
            cx.notify();
        }
    }

    /// The query field. Its value, placeholder and disabled state use the field's surface.
    pub fn input(&self) -> Entity<TextInput> {
        self.input.clone()
    }

    /// The index of the active item; `None` while no enabled item is shown.
    /// The accepted set, as given (its labels, keys and reasons).
    pub fn items(&self) -> &[PickerItem] {
        &self.items
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    /// Preserve a still-enabled choice when its parent translates the same list.
    pub fn activate_index(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.enabled.binary_search(&index).is_ok() {
            self.active = Some(index);
            self.scroll.scroll_to_item(index, ScrollStrategy::Top);
            cx.notify();
        }
    }
    pub fn frame(&self) -> PickerFrame {
        PickerFrame {
            content: self.content,
            ..self.frame.borrow().clone()
        }
    }

    /// The list's bar as last painted: `None` while the rows fit (at most [`PICKER_MAX_ROWS`])
    /// or the list shows no items.
    pub fn scrollbar_frame(&self) -> Option<crate::scrollbar::ScrollbarFrame> {
        self.bar.frame()
    }

    /// Gives the items for `query`. The set is checked first, as a whole: the first item
    /// with a fault refuses it (`PickerError::Item`) and nothing changes. Then it is
    /// accepted (`Ok(true)`) when `query` equals the field's current confirmed value, else
    /// it is a late answer (`Ok(false)`) and nothing changes. An accepted set makes its first
    /// enabled item active. The picker neither filters nor sorts.
    pub fn set_items(
        &mut self,
        query: &str,
        items: Vec<PickerItem>,
        cx: &mut Context<Self>,
    ) -> Result<bool, PickerError> {
        for (index, item) in items.iter().enumerate() {
            if let Some(fault) = item_fault(item) {
                return Err(PickerError::Item { index, fault });
            }
        }
        let input = self.input.read(cx);
        if query != input.value() {
            return Ok(false);
        }
        self.answered = Some(input.value_version());
        self.enabled = items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| item.disabled_reason.is_none().then_some(index))
            .collect();
        self.content = if items.is_empty() {
            PickerContent::Empty
        } else {
            PickerContent::Items
        };
        self.items = items;
        self.batch = self.batch.wrapping_add(1);
        self.active = self.enabled.first().copied();
        self.scroll
            .scroll_to_item(self.active.unwrap_or(0), ScrollStrategy::Top);
        cx.notify();
        Ok(true)
    }

    /// Whether the accepted set answers the value the field holds now.
    fn ready(&self, cx: &App) -> bool {
        self.answered
            .as_ref()
            .is_some_and(|version| Rc::ptr_eq(version, &self.input.read(cx).value_version()))
    }

    fn input_event(
        &mut self,
        _: Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Changed(value) => {
                // A caller may change the value and answer it in one update; the answer
                // stays when this event arrives after it.
                if !self.ready(cx) {
                    self.content = PickerContent::Searching;
                    self.active = None;
                    cx.notify();
                }
                cx.emit(PickerEvent::QueryChanged(value.clone()));
            }
            // `enter` and `escape` are the picker's keys: its listener takes them before the
            // field, which therefore confirms and cancels nothing itself.
            TextInputEvent::Confirmed(_) | TextInputEvent::Cancelled => {}
            TextInputEvent::Rejected(error) => cx.emit(PickerEvent::Rejected(*error)),
            TextInputEvent::RenderFailed(message) => {
                cx.emit(PickerEvent::RenderFailed(message.clone()))
            }
        }
    }

    /// The rows shown by the last paint, at least one; [`PICKER_MAX_ROWS`] before a paint.
    fn page(&self, cx: &App) -> usize {
        let row = self
            .appearance
            .read(cx)
            .snapshot()
            .metrics
            .picker_row_height();
        self.frame
            .borrow()
            .viewport
            .map_or(PICKER_MAX_ROWS, |viewport| {
                (f32::from(viewport.size.height) / row).floor().max(1.) as usize
            })
    }

    /// Moves the active item over the enabled items and stops at the ends: one step, or a
    /// page of `steps` rows, as the kit's combo box does.
    fn move_active(&mut self, down: bool, steps: usize, cx: &mut Context<Self>) {
        let Some(active) = self.active else {
            return;
        };
        let (Some(last_row), Some(last)) = (
            self.items.len().checked_sub(1),
            self.enabled.len().checked_sub(1),
        ) else {
            return;
        };
        let target = if down {
            let row = active.saturating_add(steps).min(last_row);
            self.enabled.partition_point(|&index| index < row).min(last)
        } else {
            let row = active.saturating_sub(steps);
            self.enabled
                .partition_point(|&index| index <= row)
                .saturating_sub(1)
        };
        let index = self.enabled[target];
        if self.active != Some(index) {
            self.active = Some(index);
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    fn confirm(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.ready(cx) {
            return;
        }
        if let Some(item) = self
            .items
            .get(index)
            .filter(|item| item.disabled_reason.is_none())
        {
            let id = item.id.clone();
            self.active = Some(index);
            cx.notify();
            cx.emit(PickerEvent::Confirmed { index, id });
        }
    }

    /// Lets `tab` and `shift-tab` go on to the focus order the picker stands in (the region
    /// or scope around it), for a picker that is one stop of a dialog's Tab order (FR-UXA-6).
    /// By default the picker takes them and does nothing (the palette and the finder, `ux.md`
    /// 2.1.2). Either way, while the field composes or waits for a focus handover, `tab` only
    /// commits the composition and focus stays.
    pub fn set_tab_passes(&mut self, passes: bool) {
        self.tab_passes = passes;
    }

    /// The picker's keys, before the field sees them (capture phase). While the field is
    /// disabled the picker takes nothing, as the kit's combo box. While it composes, or
    /// waits for a focus handover, only `tab` is taken: it goes to the kit's handover path
    /// with nothing more to do, so the composition is committed and focus stays.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (disabled, composing) = {
            let input = self.input.read(cx);
            (input.is_disabled(), input.blocks_composite_keys())
        };
        let m = event.keystroke.modifiers;
        if disabled || m.control || m.alt || m.platform || m.function {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "tab" {
            if composing {
                after_composition(window, cx, |_, _| {});
            } else if self.tab_passes {
                return;
            }
            cx.stop_propagation();
            return;
        }
        if composing || m.shift {
            return;
        }
        let Some(&(_, action)) = PICKER_KEYMAP.iter().find(|(bound, _)| *bound == key) else {
            return;
        };
        match action {
            PickerAction::Next => self.move_active(true, 1, cx),
            PickerAction::Previous => self.move_active(false, 1, cx),
            PickerAction::PageDown => self.move_active(true, self.page(cx), cx),
            PickerAction::PageUp => self.move_active(false, self.page(cx), cx),
            PickerAction::Confirm => {
                if !event.is_held
                    && let Some(index) = self.active
                {
                    self.confirm(index, cx);
                }
            }
            PickerAction::Dismiss => {
                if !event.is_held {
                    cx.emit(PickerEvent::Dismissed);
                }
            }
        }
        cx.stop_propagation();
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
        self.frame.borrow_mut().constructed += range.len();
        let marked = HighlightStyle {
            color: Some(theme.color(Token::TextAccent)),
            font_weight: Some(FontWeight::BOLD),
            ..HighlightStyle::default()
        };
        range
            .filter_map(|index| {
                let item = self.items.get(index)?;
                let active = self.active == Some(index);
                let disabled = item.disabled_reason.is_some();
                let highlights: Vec<_> = item
                    .matches
                    .iter()
                    .filter(|range| !range.is_empty())
                    .map(|range| (range.clone(), marked))
                    .collect();
                let batch = self.batch;
                let frame = self.frame.clone();
                let mut row = div()
                    .id(index)
                    .relative()
                    .w_full()
                    .h(px(metrics.picker_row_height()))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .gap(px(metrics.space()))
                    .px(px(metrics.padding()))
                    .border_1()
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
                    .text_color(theme.color(if disabled {
                        Token::TextDisabled
                    } else {
                        Token::Text
                    }))
                    // Rows take no focus: a press keeps the field's input handler.
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .child({
                        let words = item.label.clone();
                        div()
                            .debug_selector(move || crate::text_selector(&words))
                            .flex_shrink_0()
                            .max_w_full()
                            .overflow_hidden()
                            .child(StyledText::new(item.label.clone()).with_highlights(highlights))
                    });
                if !disabled {
                    row = row
                        .cursor_pointer()
                        .hover(|row| row.bg(theme.color(Token::GhostHover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.batch == batch && !this.input.read(cx).is_disabled() {
                                this.confirm(index, cx);
                            }
                            cx.stop_propagation();
                        }));
                }
                if let Some(detail) = &item.detail {
                    row = row.child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_color(theme.color(Token::TextMuted))
                            .child(detail.clone()),
                    );
                }
                row = row.child(div().flex_1().min_w_0());
                if let Some(note) = item.disabled_reason.as_ref().or(item.hint.as_ref()) {
                    row = row.child(
                        div()
                            .debug_selector(move || format!("picker-right-{index}"))
                            .max_w_full()
                            .min_w_0()
                            .overflow_hidden()
                            .text_size(px(metrics.secondary_size()))
                            .text_color(theme.color(Token::TextMuted))
                            .child(crate::painted_text(note.clone())),
                    );
                }
                Some(
                    row.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, _, _| {
                                frame.borrow_mut().rows.push(PickerRowFrame {
                                    index,
                                    bounds: bounds.dilate(px(metrics.line())),
                                    active,
                                    disabled,
                                });
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                    .into_any_element(),
                )
            })
            .collect()
    }
}

/// The first fault of an item, in the order of the combo box: a line break in a text, a
/// disabled item without a reason, then the match ranges.
fn item_fault(item: &PickerItem) -> Option<PickerItemFault> {
    let texts = [
        Some(&item.label),
        item.detail.as_ref(),
        item.hint.as_ref(),
        item.disabled_reason.as_ref(),
    ];
    if texts
        .into_iter()
        .flatten()
        .any(|text| text.contains(['\r', '\n']))
    {
        return Some(PickerItemFault::Multiline);
    }
    if item
        .disabled_reason
        .as_ref()
        .is_some_and(|reason| reason.trim().is_empty())
    {
        return Some(PickerItemFault::MissingDisabledReason);
    }
    let mut end = 0;
    for range in &item.matches {
        if range.start > range.end {
            return Some(PickerItemFault::ReversedRange);
        }
        if range.end > item.label.len() {
            return Some(PickerItemFault::OutsideLabel);
        }
        if !item.label.is_char_boundary(range.start) || !item.label.is_char_boundary(range.end) {
            return Some(PickerItemFault::CharacterBoundary);
        }
        if range.start < end {
            return Some(PickerItemFault::RangeOrder);
        }
        end = range.end;
    }
    None
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        *self.frame.borrow_mut() = PickerFrame {
            content: self.content,
            constructed: 0,
            rows: Vec::new(),
            bounds: None,
            viewport: None,
        };
        if self.content != PickerContent::Items {
            self.bar.clear();
        }
        let shown = match self.content {
            PickerContent::Items => self.items.len().min(PICKER_MAX_ROWS),
            PickerContent::Searching | PickerContent::Empty => 1,
        };
        let bounds = self.frame.clone();
        let viewport = self.frame.clone();
        let list = div()
            .id("picker-list")
            .relative()
            .w_full()
            .h(px(shown as f32 * metrics.picker_row_height()))
            .min_h_0()
            .flex_shrink(1.)
            .overflow_hidden()
            .child(
                canvas(
                    |_, _, _| {},
                    move |rect, _, _, _| viewport.borrow_mut().viewport = Some(rect),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        let list = match self.content {
            PickerContent::Items => list
                .child(
                    uniform_list(
                        ("picker-rows", self.batch),
                        self.items.len(),
                        cx.processor(Self::rows),
                    )
                    .track_scroll(&self.scroll)
                    .size_full(),
                )
                .child(self.bar.element(style)),
            PickerContent::Searching | PickerContent::Empty => list
                .flex()
                .items_center()
                .px(px(metrics.padding()))
                .text_color(theme.color(Token::TextMuted))
                .child(crate::painted_text(
                    if self.content == PickerContent::Searching {
                        SharedString::new_static(PICKER_SEARCHING.text(style.language))
                    } else {
                        self.empty_label.clone()
                    },
                )),
        };
        div()
            .id("picker")
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.ui_font_size()))
            .line_height(px(metrics.ui_font_size()))
            .text_color(theme.color(Token::Text))
            .capture_key_down(cx.listener(Self::key_down))
            .child(
                div()
                    .debug_selector(|| "picker-search".into())
                    .flex()
                    .items_center()
                    .px(px(metrics.padding()))
                    .h(px(metrics.height(crate::metrics::Height::Wide)))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(theme.color(Token::BorderVariant))
                    .child(crate::icons::Icon::Search.draw(theme, Token::TextMuted, metrics))
                    .child(div().flex_1().min_w_0().child(self.input.clone())),
            )
            .child(list)
            .child(
                canvas(
                    |_, _, _| {},
                    move |rect, _, _, _| bounds.borrow_mut().bounds = Some(rect),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

/// How well a query matches a label; the derived order is best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchRank {
    /// The label starts with the query.
    Prefix,
    /// The query is a contiguous part of the label that starts right after a space or `:`.
    WordStart,
    /// The query is a contiguous part of the label elsewhere.
    Substring,
    /// The query's characters appear in the label in order.
    Scattered,
}

/// The parts of a label a query matched: UTF-8 byte ranges of the label, ascending, neither
/// overlapping nor touching, each on character boundaries; usable as [`PickerItem::matches`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelMatch {
    pub ranges: Vec<Range<usize>>,
    pub rank: MatchRank,
}

/// Matches `query` against `label` (S1-CG GD-17; ours, the Zed reference does not give
/// the rule). Characters are compared as Unicode scalars, each replaced by the first scalar
/// of its `char::to_lowercase`.
///
/// - An empty query matches with no range and rank `Prefix`.
/// - `Prefix`: the label starts with the query; one range.
/// - `WordStart`: the first contiguous occurrence that starts right after a space or `:`;
///   one range.
/// - `Substring`: the first contiguous occurrence; one range.
/// - `Scattered`: each character of the query at the earliest place after the one before;
///   the ranges of neighbouring characters are joined.
/// - `None` otherwise.
pub fn match_label(query: &str, label: &str) -> Option<LabelMatch> {
    let query: Vec<char> = query.chars().map(fold).collect();
    if query.is_empty() {
        return Some(LabelMatch {
            ranges: Vec::new(),
            rank: MatchRank::Prefix,
        });
    }
    let label: Vec<(Range<usize>, char)> = label
        .char_indices()
        .map(|(at, c)| (at..at + c.len_utf8(), fold(c)))
        .collect();
    let length = query.len();
    let mut substring = None;
    for start in 0..label.len().saturating_sub(length - 1) {
        let window = &label[start..start + length];
        if !window.iter().zip(&query).all(|((_, c), q)| c == q) {
            continue;
        }
        let range = window[0].0.start..window[length - 1].0.end;
        if start == 0 {
            return Some(LabelMatch {
                ranges: vec![range],
                rank: MatchRank::Prefix,
            });
        }
        if matches!(label[start - 1].1, ' ' | ':') {
            return Some(LabelMatch {
                ranges: vec![range],
                rank: MatchRank::WordStart,
            });
        }
        substring.get_or_insert(range);
    }
    if let Some(range) = substring {
        return Some(LabelMatch {
            ranges: vec![range],
            rank: MatchRank::Substring,
        });
    }
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut next = 0;
    for q in &query {
        let found = next + label[next..].iter().position(|(_, c)| c == q)?;
        let range = label[found].0.clone();
        match ranges.last_mut() {
            Some(last) if last.end == range.start => last.end = range.end,
            _ => ranges.push(range),
        }
        next = found + 1;
    }
    Some(LabelMatch {
        ranges,
        rank: MatchRank::Scattered,
    })
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}
