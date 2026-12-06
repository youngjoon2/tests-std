// Floating/virtual rows and text API patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/popover.rs,
// crates/gpui/src/elements/{anchored,uniform_list,canvas,text}.rs and
// crates/gpui/src/{window,style}.rs (Apache-2.0), via this kit's menu/list.
// See ../NOTICE.md. Candidate policy, validation and input coordination are original.

use crate::{
    InputError, InputTextStyle, TextInput, TextInputEvent, UiAppearance, metrics::FONT_FAMILY,
    theme::Token,
};
use gpui::{
    Anchor, AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable,
    HighlightStyle, KeyDownEvent, MouseButton, Pixels, Render, ScrollStrategy, SharedString,
    StyledText, UnderlineStyle, UniformListScrollHandle, Window, anchored, canvas, deferred, div,
    prelude::*, px, uniform_list,
};
use std::{
    cell::{Cell, RefCell},
    fmt,
    ops::Range,
    rc::Rc,
};

// Local kit dimensions (ST-3): three single-line text slots plus 0.25rem top/bottom.
// A 21rem viewport shows six 3.5rem rows; the data count has no upper limit here.
const ROW_REM: f32 = 3.5;
const MAX_LIST_REM: f32 = 21.;

/// What the open list shows while no candidates for the current text have arrived.
pub const COMBOBOX_SEARCHING: crate::UiPhrase = crate::UiPhrase::new("Searching", "찾는 중");
/// What the open list shows when the candidates for the current text are an empty set.
pub const COMBOBOX_NO_CANDIDATES: crate::UiPhrase =
    crate::UiPhrase::new("No candidates", "후보 없음");

/// Caller-owned identity and display text; matches use UTF-8 byte boundaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxCandidate {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub matches: Vec<Range<usize>>,
    pub disabled_reason: Option<SharedString>,
}
impl ComboBoxCandidate {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            matches: Vec::new(),
            disabled_reason: None,
        }
    }
}

/// A rejected batch leaves the previously supplied rows and highlight intact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboBoxCandidateError {
    pub index: usize,
    pub kind: ComboBoxCandidateErrorKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboBoxCandidateErrorKind {
    Multiline,
    MissingDisabledReason,
    ReversedRange,
    OutsideLabel,
    CharacterBoundary,
    RangeOrder,
}
impl ComboBoxCandidateErrorKind {
    /// The refusal in the window's language (`ux.md` 13.1: the kit's words are a pair, also when
    /// a panel puts them in its own message).
    pub fn message_in(self, lang: crate::UiLanguage) -> &'static str {
        match self {
            Self::Multiline => lang.label(
                "Display text must be a single line",
                "표시 글에 줄바꿈이 있음",
            ),
            Self::MissingDisabledReason => lang.label(
                "Disabled candidate requires an explanation",
                "꺼 둔 후보에 이유가 없음",
            ),
            Self::ReversedRange => lang.label("Match range is reversed", "일치 범위가 뒤집힘"),
            Self::OutsideLabel => lang.label(
                "Match range is outside the label",
                "일치 범위가 이름 밖에 있음",
            ),
            Self::CharacterBoundary => lang.label(
                "Match range splits a UTF-8 character",
                "일치 범위가 UTF-8 문자를 나눔",
            ),
            Self::RangeOrder => lang.label(
                "Match ranges overlap or are out of order",
                "일치 범위가 겹치거나 순서가 어긋남",
            ),
        }
    }
}
impl fmt::Display for ComboBoxCandidateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "candidate {}: {}",
            self.index,
            self.kind.message_in(crate::UiLanguage::English)
        )
    }
}
impl std::error::Error for ComboBoxCandidateError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComboBoxEvent {
    Changed(SharedString),
    Confirmed(SharedString),
    Cancelled,
    Selected { index: usize, id: SharedString },
    OpenChanged(bool),
    Rejected(InputError),
    RenderFailed(SharedString),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboBoxContent {
    #[default]
    Closed,
    Searching,
    Empty,
    Candidates,
}

/// Only actually painted rows are retained, never the whole supplied batch.
#[derive(Clone, Debug)]
pub struct ComboBoxRowFrame {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub candidate: ComboBoxCandidate,
    pub active: bool,
    pub background: Token,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
}

/// In-process paint observations, without querying a native window.
#[derive(Clone, Debug, Default)]
pub struct ComboBoxFrame {
    pub content: ComboBoxContent,
    pub constructed: usize,
    pub rows: Vec<ComboBoxRowFrame>,
    pub popup: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
    pub row_height: Pixels,
    pub padding: Pixels,
    pub max_list_height: Pixels,
}

/// An input with caller-supplied suggestions. Focus always belongs to the input.
pub struct ComboBox {
    input: Entity<TextInput>,
    appearance: Entity<UiAppearance>,
    entries: Vec<ComboBoxCandidate>,
    enabled_indices: Vec<usize>,
    answered_version: Option<Rc<()>>,
    batch: Rc<()>,
    open: bool,
    active: Option<usize>,
    scroll: UniformListScrollHandle,
    /// The popup's vertical bar: candidates past the list's height scroll, and the kit's bar
    /// shows it (`ux.md` 4, J57; BB3-UI F1).
    bar: crate::scrollbar::Scrollbar,
    input_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    frame: Rc<RefCell<ComboBoxFrame>>,
    list_height: f32,
    popup_size: Option<gpui::Size<Pixels>>,
}
impl EventEmitter<ComboBoxEvent> for ComboBox {}
impl Focusable for ComboBox {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl ComboBox {
    pub fn new(
        appearance: Entity<UiAppearance>,
        role: InputTextStyle,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(appearance.clone(), role, tab_index, window, cx).with_trailing_icon()
        });
        cx.subscribe_in(&input, window, Self::input_event).detach();
        cx.observe_in(&input, window, |this, input, window, cx| {
            let input = input.read(cx);
            if input.is_disabled() || !input.focus_handle(cx).is_focused(window) {
                this.close(cx);
            }
            cx.notify();
        })
        .detach();
        cx.on_blur(&input.read(cx).focus_handle(cx), window, |this, _, cx| {
            this.close(cx)
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.close(cx);
            }
        })
        .detach();
        cx.observe_in(&appearance, window, |this, _, _, cx| {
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
            entries: Vec::new(),
            enabled_indices: Vec::new(),
            answered_version: None,
            batch: Rc::new(()),
            open: false,
            active: None,
            bar: crate::scrollbar::Scrollbar::new(
                crate::scrollbar::ScrollAxis::Vertical,
                scroll.clone(),
            ),
            scroll,
            input_bounds: Rc::new(Cell::new(None)),
            frame: Rc::new(RefCell::new(ComboBoxFrame::default())),
            list_height: 0.,
            popup_size: None,
        }
    }

    pub fn input(&self) -> Entity<TextInput> {
        self.input.clone()
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }
    pub fn frame(&self) -> ComboBoxFrame {
        self.frame.borrow().clone()
    }
    /// The popup's bar as last painted: `None` while the candidates fit, the popup is closed or
    /// it shows no candidates.
    pub fn scrollbar_frame(&self) -> Option<crate::scrollbar::ScrollbarFrame> {
        self.bar.frame()
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        if !self.open
            && !self.input.read(cx).is_disabled()
            && !self.input.read(cx).blocks_composite_keys()
        {
            self.open = true;
            self.active = None;
            self.scroll.scroll_to_item(0, ScrollStrategy::Top);
            cx.emit(ComboBoxEvent::OpenChanged(true));
            cx.notify();
        }
    }
    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            self.active = None;
            cx.emit(ComboBoxEvent::OpenChanged(false));
            cx.notify();
        }
    }

    /// Returns false for a late answer. Validation is atomic, including stale batches.
    /// This function neither filters nor sorts the caller's rows.
    pub fn set_candidates(
        &mut self,
        value: impl Into<SharedString>,
        entries: Vec<ComboBoxCandidate>,
        cx: &mut Context<Self>,
    ) -> Result<bool, ComboBoxCandidateError> {
        for (index, entry) in entries.iter().enumerate() {
            let fail = |kind| ComboBoxCandidateError { index, kind };
            for text in [
                Some(&entry.label),
                entry.detail.as_ref(),
                entry.disabled_reason.as_ref(),
            ]
            .into_iter()
            .flatten()
            {
                if text.contains(['\r', '\n']) {
                    return Err(fail(ComboBoxCandidateErrorKind::Multiline));
                }
            }
            if entry
                .disabled_reason
                .as_ref()
                .is_some_and(|reason| reason.trim().is_empty())
            {
                return Err(fail(ComboBoxCandidateErrorKind::MissingDisabledReason));
            }
            let mut end = 0;
            for range in &entry.matches {
                if range.start > range.end {
                    return Err(fail(ComboBoxCandidateErrorKind::ReversedRange));
                }
                if range.end > entry.label.len() {
                    return Err(fail(ComboBoxCandidateErrorKind::OutsideLabel));
                }
                if !entry.label.is_char_boundary(range.start)
                    || !entry.label.is_char_boundary(range.end)
                {
                    return Err(fail(ComboBoxCandidateErrorKind::CharacterBoundary));
                }
                if range.start < end {
                    return Err(fail(ComboBoxCandidateErrorKind::RangeOrder));
                }
                end = range.end;
            }
        }
        let value = value.into();
        if value.as_ref() != self.input.read(cx).value() {
            return Ok(false);
        }
        self.enabled_indices = entries
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.disabled_reason.is_none().then_some(i))
            .collect();
        self.entries = entries;
        self.answered_version = Some(self.input.read(cx).value_version());
        self.batch = Rc::new(());
        self.active = None;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
        Ok(true)
    }

    fn ready(&self, cx: &App) -> bool {
        self.answered_version
            .as_ref()
            .is_some_and(|version| Rc::ptr_eq(version, &self.input.read(cx).value_version()))
    }
    fn input_event(
        &mut self,
        _: &Entity<TextInput>,
        event: &TextInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Changed(value) => {
                self.active = None;
                // A value can also be committed by blur/disable/handoff. Such an
                // event must not reopen a popup after its input has been left.
                let input = self.input.read(cx);
                if input.focus_handle(cx).is_focused(window)
                    && window.is_window_active()
                    && !input.blocks_composite_keys()
                    && !input.is_disabled()
                {
                    self.open(cx);
                }
                cx.emit(ComboBoxEvent::Changed(value.clone()));
            }
            TextInputEvent::Confirmed(value) => {
                if self.open
                    && self.ready(cx)
                    && let Some(index) = self.active
                {
                    self.choose(index, cx);
                } else {
                    self.close(cx);
                    cx.emit(ComboBoxEvent::Confirmed(value.clone()));
                }
            }
            TextInputEvent::Cancelled => {
                if self.open {
                    self.close(cx);
                } else {
                    cx.emit(ComboBoxEvent::Cancelled);
                }
            }
            TextInputEvent::Rejected(error) => cx.emit(ComboBoxEvent::Rejected(*error)),
            TextInputEvent::RenderFailed(error) => {
                cx.emit(ComboBoxEvent::RenderFailed(error.clone()))
            }
        }
        cx.notify();
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.open
            || !self.ready(cx)
            || self.input.read(cx).blocks_composite_keys()
            || self.input.read(cx).is_disabled()
        {
            return;
        }
        if let Some(entry) = self
            .entries
            .get(index)
            .filter(|entry| entry.disabled_reason.is_none())
        {
            let id = entry.id.clone();
            self.close(cx);
            cx.emit(ComboBoxEvent::Selected { index, id });
        }
    }

    fn move_active(&mut self, down: bool, steps: usize, cx: &mut Context<Self>) {
        if !self.ready(cx) || self.enabled_indices.is_empty() {
            return;
        }
        let last = self.enabled_indices.len() - 1;
        let target = match self.active {
            None => {
                if down {
                    0
                } else {
                    last
                }
            }
            Some(index) if down => {
                let row = index.saturating_add(steps).min(self.entries.len() - 1);
                self.enabled_indices
                    .partition_point(|&index| index < row)
                    .min(last)
            }
            Some(index) => {
                let row = index.saturating_sub(steps);
                self.enabled_indices
                    .partition_point(|&index| index <= row)
                    .saturating_sub(1)
            }
        };
        let index = self.enabled_indices[target];
        self.active = Some(index);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        // T068 decision 1: this guard protects the native route, not just events.
        if self.input.read(cx).blocks_composite_keys() {
            return;
        }
        if self.input.read(cx).is_disabled() {
            return;
        }
        let m = event.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "tab" {
            self.close(cx);
            return;
        } // Existing FocusRegion owns traversal.
        if m.shift {
            return;
        }
        if key == "down" && !self.open {
            self.open(cx);
            cx.stop_propagation();
            return;
        }
        if !self.open {
            return;
        }
        let row_height = self
            .appearance
            .read(cx)
            .snapshot()
            .metrics
            .rem_pixels(ROW_REM);
        let page = (self.list_height / row_height).floor().max(1.) as usize;
        match key {
            "down" => self.move_active(true, 1, cx),
            "up" => self.move_active(false, 1, cx),
            "pagedown" => self.move_active(true, page, cx),
            "pageup" => self.move_active(false, page, cx),
            _ => return,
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
        range
            .filter_map(|index| {
                let entry = self.entries.get(index)?;
                let active = self.active == Some(index);
                let enabled = entry.disabled_reason.is_none();
                let background = if active {
                    Token::GhostSelected
                } else {
                    Token::GhostBackground
                };
                let text_token = if enabled {
                    Token::Text
                } else {
                    Token::TextDisabled
                };
                let highlights: Vec<_> = entry
                    .matches
                    .iter()
                    .cloned()
                    .map(|range| {
                        (
                            range,
                            HighlightStyle {
                                background_color: Some(theme.color(Token::SearchMatchBackground)),
                                underline: Some(UnderlineStyle {
                                    thickness: px(metrics.line()),
                                    color: Some(theme.color(text_token)),
                                    wavy: false,
                                }),
                                ..HighlightStyle::default()
                            },
                        )
                    })
                    .collect();
                let record_entry = entry.clone();
                let record_highlights = highlights.clone();
                let frame = self.frame.clone();
                // Keep the press/click state tied to the displayed batch, including
                // replacements between mouse-down and mouse-up. The Rc stays alive
                // in the old callback, so its identity cannot be reused meanwhile.
                let batch = self.batch.clone();
                let row_id: SharedString =
                    format!("combo-row-{:p}-{index}", Rc::as_ptr(&batch)).into();
                let mut row = div()
                    .id(row_id)
                    .relative()
                    .w_full()
                    .h(px(metrics.rem_pixels(ROW_REM)))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .px(px(metrics.padding()))
                    .py(px(metrics.space()))
                    .bg(theme.color(background))
                    .text_color(theme.color(text_token))
                    .when(enabled, |row| {
                        row.cursor_pointer()
                            .hover(|row| row.bg(theme.color(Token::GhostHover)))
                    })
                    // No focus handle on popup/rows; pointer picking keeps the input handler.
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if Rc::ptr_eq(&this.batch, &batch) {
                            this.choose(index, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .child(
                        div()
                            .debug_selector(move || format!("combo-label-{index}"))
                            .h(px(metrics.rem_pixels(1.)))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .child(
                                StyledText::new(entry.label.clone()).with_highlights(highlights),
                            ),
                    );
                if let Some(detail) = &entry.detail {
                    row = row.child(
                        div()
                            .debug_selector(move || format!("combo-detail-{index}"))
                            .h(px(metrics.rem_pixels(1.)))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .text_color(theme.color(Token::TextMuted))
                            .child(detail.clone()),
                    );
                }
                if let Some(reason) = &entry.disabled_reason {
                    row = row.child(
                        div()
                            .debug_selector(move || format!("combo-reason-{index}"))
                            .h(px(metrics.rem_pixels(1.)))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .text_color(theme.color(Token::TextDisabled))
                            .child(reason.clone()),
                    );
                }
                Some(
                    row.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, _, _| {
                                frame.borrow_mut().rows.push(ComboBoxRowFrame {
                                    index,
                                    bounds,
                                    candidate: record_entry,
                                    active,
                                    background,
                                    highlights: record_highlights,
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

impl Render for ComboBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let m = style.metrics;
        let theme = style.theme;
        let content = if !self.open {
            ComboBoxContent::Closed
        } else if !self.ready(cx) {
            ComboBoxContent::Searching
        } else if self.entries.is_empty() {
            ComboBoxContent::Empty
        } else {
            ComboBoxContent::Candidates
        };
        *self.frame.borrow_mut() = ComboBoxFrame {
            content,
            row_height: px(m.rem_pixels(ROW_REM)),
            padding: px(m.padding()),
            max_list_height: px(m.rem_pixels(MAX_LIST_REM)),
            ..ComboBoxFrame::default()
        };
        let bounds = self.input_bounds.clone();
        let weak = cx.weak_entity();
        let open = self.open;
        let mut root = div()
            .id("combobox")
            .relative()
            .w_full()
            .flex_shrink_0()
            .on_key_down(cx.listener(Self::key_down))
            .child(self.input.clone())
            .child(
                div()
                    .id("combo-chevron")
                    .debug_selector(|| "combo-chevron".into())
                    .absolute()
                    .right_0()
                    .top_0()
                    .h_full()
                    .w(px(m.button_height()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(crate::icons::Icon::Down.draw(
                        theme,
                        if self.input.read(cx).is_disabled() {
                            Token::IconDisabled
                        } else {
                            Token::TextMuted
                        },
                        m,
                    ))
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        if !this.input.read(cx).is_disabled()
                            && !this.input.read(cx).blocks_composite_keys()
                        {
                            let combo = cx.weak_entity();
                            window.defer(cx, move |window, cx| {
                                crate::text_input::after_composition(
                                    window,
                                    cx,
                                    move |window, cx| {
                                        if let Some(combo) = combo.upgrade() {
                                            combo.update(cx, |this, cx| {
                                                if !this.input.read(cx).is_disabled() {
                                                    this.focus_handle(cx).focus(window, cx);
                                                    if this.open {
                                                        this.close(cx)
                                                    } else {
                                                        this.open(cx)
                                                    }
                                                }
                                            });
                                        }
                                    },
                                )
                            });
                        }
                        cx.stop_propagation();
                    })),
            )
            .child(
                canvas(
                    move |rect, window, _| {
                        let changed = bounds.replace(Some(rect)) != Some(rect);
                        if changed && open {
                            let weak = weak.clone();
                            window.on_next_frame(move |_, cx| {
                                if let Some(view) = weak.upgrade() {
                                    view.update(cx, |_, cx| cx.notify());
                                }
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        if !self.open {
            self.bar.clear();
            return root;
        }
        let viewport = window.viewport_size();
        let input_bounds = self.input_bounds.get();
        let width = input_bounds.map_or(m.menu_width(), |bounds| {
            f32::from(bounds.size.width).max(m.menu_width())
        });
        let available =
            input_bounds.map_or(f32::from(viewport.height) - m.row_height(), |bounds| {
                f32::from(viewport.height - bounds.bottom()).max(f32::from(bounds.top()))
            }) - m.space();
        let count = if content == ComboBoxContent::Candidates {
            self.entries.len()
        } else {
            1
        };
        self.list_height = (count.min((MAX_LIST_REM / ROW_REM) as usize) as f32
            * m.rem_pixels(ROW_REM))
        .min(m.rem_pixels(MAX_LIST_REM))
        .min((available - 2. * m.line()).max(0.));
        let popup_size = gpui::size(px(width), px(self.list_height));
        if self.popup_size != Some(popup_size) {
            if let Some(index) = self.active {
                self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            self.popup_size = Some(popup_size);
        }
        let frame = self.frame.clone();
        let mut popup = style
            .floating(div())
            .id("combo-popup")
            .debug_selector(|| "combo-popup".into())
            .relative()
            .occlude()
            .w(px(width))
            .border(px(m.line()))
            .border_color(theme.color(Token::Border))
            .bg(theme.color(Token::ElevatedSurfaceBackground))
            .font_family(FONT_FAMILY)
            .text_size(px(m.ui_font_size()))
            .line_height(px(m.rem_pixels(1.)))
            .text_color(theme.color(Token::Text))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_mouse_down_out(
                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    if !this
                        .input_bounds
                        .get()
                        .is_some_and(|bounds| bounds.contains(&event.position))
                    {
                        this.close(cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                }),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| {
                        // The absolute recorder occupies the padding box;
                        // include the enclosing popup's fixed border as well.
                        frame.borrow_mut().popup = Some(bounds.dilate(px(m.line())));
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        let frame = self.frame.clone();
        let list = div().relative().w_full().h(px(self.list_height)).child(
            canvas(
                |_, _, _| {},
                move |bounds, _, _, _| {
                    frame.borrow_mut().viewport = Some(bounds);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
        popup = popup.child(if content == ComboBoxContent::Candidates {
            list.child(
                uniform_list("combo-rows", self.entries.len(), cx.processor(Self::rows))
                    .track_scroll(&self.scroll)
                    .w_full()
                    .h_full(),
            )
            .child(self.bar.element(style))
        } else {
            self.bar.clear();
            list.flex()
                .items_center()
                .px(px(m.padding()))
                .text_color(theme.color(Token::TextMuted))
                .child(crate::painted_text(
                    if content == ComboBoxContent::Searching {
                        COMBOBOX_SEARCHING
                    } else {
                        COMBOBOX_NO_CANDIDATES
                    }
                    .text(style.language),
                ))
        });
        let mut anchor = anchored()
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(m.space()));
        if let Some(bounds) = input_bounds {
            anchor = anchor.attach(bounds, Anchor::BottomLeft);
        }
        root = root.child(deferred(anchor.child(popup)).priority(1));
        root
    }
}

#[cfg(test)]
#[path = "combobox_tests.rs"]
mod tests;
