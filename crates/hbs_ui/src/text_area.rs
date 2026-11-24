// InputHandler and Element API patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/input.rs
// and crates/gpui/src/{window.rs,app/context.rs,text_system/line.rs} (Apache-2.0),
// via task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/input.rs. See ../NOTICE.md.
// Changes: shared widget, cached shaping, events, selection, clipboard, scrolling,
// per-window handoff, T058 v2 keymap contract. No direct platform/OS API calls.
use crate::{
    InputError, InputTextStyle, UiAppearance, UiStyle, focus_handle,
    input_buffer::{InputBuffer, single_line},
    input_focus::{self, AfterComposition, CompositionInput, active_input},
    scrollbar::{ScrollAxis, Scrollbar},
    theme::Token,
};
use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, Element,
    ElementId, ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, GlobalElementId, InspectorElementId, IntoElement, KeyDownEvent, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, ScrollHandle, SharedString,
    Style, TextAlign, UTF16Selection, Window, div, fill, point, prelude::*, px, relative, size,
};
use std::ops::Range;
#[path = "text_area_layout.rs"]
mod layout;

// ST-3: bounded conversation drafts, not document editing. Four rows follows
// ux 8.1; twelve is a Studio starting point that leaves room for the conversation.
pub const TEXT_AREA_MAX_BYTES: usize = 64 * 1024;
pub const TEXT_AREA_MIN_LINES: usize = 4;
pub const TEXT_AREA_MAX_LINES: usize = 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextAreaEvent {
    Changed(SharedString),
    Submitted(SharedString),
    Cancelled,
    Rejected(InputError),
    RenderFailed(SharedString),
}

/// Geometry submitted by this widget, not a screenshot or an OS-window query.
#[derive(Clone, Debug, Default)]
pub struct TextAreaFrame {
    pub bounds: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
    pub caret: Option<Bounds<Pixels>>,
    pub composition: Vec<Bounds<Pixels>>,
    pub selection: Vec<Bounds<Pixels>>,
    pub visual_lines: usize,
    pub visible_lines: Range<usize>,
    pub painted_lines: usize,
    pub scroll: Pixels,
    pub font_size: Pixels,
    pub placeholder: bool,
    pub disabled: bool,
    pub focused: bool,
}

pub struct TextArea {
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
    role: InputTextStyle,
    buffer: InputBuffer,
    value: SharedString,
    placeholder: SharedString,
    disabled: bool,
    dragging: bool,
    pending: Option<AfterComposition>,
    handoff_scheduled: bool,
    layout: layout::Layout,
    font_size: Pixels,
    scroll: ScrollHandle,
    scrollbar: Scrollbar,
    reveal: bool,
    preferred_x: Option<Pixels>,
    caret_row_hint: Option<usize>,
    geometry_valid: bool,
    coordinates_dirty: bool,
    origin: Point<Pixels>,
    frame: TextAreaFrame,
    paint_error: Option<SharedString>,
}
impl EventEmitter<TextAreaEvent> for TextArea {}
impl Focusable for TextArea {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextArea {
    /// Install the kit keymap AFTER application bindings, before constructing inputs.
    /// The parent supplies a finite width. Height is derived from the chosen font.
    pub fn new(
        appearance: Entity<UiAppearance>,
        role: InputTextStyle,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = focus_handle(tab_index, cx);
        cx.observe_in(&appearance, window, |this, _, window, cx| {
            this.rebuild(window, cx);
            this.reveal = true;
            this.invalidate(window, cx);
        })
        .detach();
        cx.on_focus(&focus, window, |this, window, cx| {
            let input = cx.weak_entity();
            input_focus::register_input(window, input, cx);
            this.reveal = true;
            this.invalidate(window, cx);
        })
        .detach();
        cx.on_blur(&focus, window, |this, window, cx| {
            this.pending = None;
            this.dragging = false;
            this.commit_local(window, cx);
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() && this.focus.is_focused(window) {
                this.pending = None;
                // T058 decision 6: native late-result ambiguity remains documented.
                this.commit_local(window, cx);
            }
        })
        .detach();
        let window_id = window.window_handle().window_id();
        let entity_id = cx.entity_id();
        cx.on_release(move |_, cx| {
            input_focus::remove_input(window_id, entity_id, cx);
        })
        .detach();
        let scroll = ScrollHandle::new();
        let scrollbar = Scrollbar::new(ScrollAxis::Vertical, scroll.clone());
        let mut this = Self {
            focus,
            appearance,
            role,
            buffer: InputBuffer::multiline(TEXT_AREA_MAX_BYTES),
            value: "".into(),
            placeholder: "".into(),
            disabled: false,
            dragging: false,
            pending: None,
            handoff_scheduled: false,
            layout: layout::Layout::default(),
            font_size: px(0.),
            scroll,
            scrollbar,
            reveal: true,
            preferred_x: None,
            caret_row_hint: None,
            geometry_valid: false,
            coordinates_dirty: true,
            origin: point(px(0.), px(0.)),
            frame: TextAreaFrame::default(),
            paint_error: None,
        };
        this.rebuild(window, cx);
        this
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn composition(&self) -> Option<&str> {
        self.buffer
            .mark_range()
            .map(|range| &self.buffer.text()[range])
    }
    pub fn selection_utf16(&self) -> Range<usize> {
        self.buffer.selected_utf16()
    }
    pub fn frame(&self) -> &TextAreaFrame {
        &self.frame
    }
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Caller-driven replacement; rejects while composing instead of losing preedit.
    /// It is allowed when disabled, which only disables user edits.
    pub fn set_value(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), InputError> {
        let result = if self.buffer.composing() {
            Err(InputError::Composing)
        } else {
            self.buffer.set_value(text)
        };
        self.reset_edit_position(result);
        self.applied(result, window, cx)
    }
    pub fn set_placeholder(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), InputError> {
        let text = text.into();
        if let Err(error) = single_line(&text).and_then(|()| {
            if text.len() > TEXT_AREA_MAX_BYTES {
                Err(InputError::TooLarge {
                    limit: TEXT_AREA_MAX_BYTES,
                })
            } else {
                Ok(())
            }
        }) {
            cx.emit(TextAreaEvent::Rejected(error));
            return Err(error);
        }
        self.placeholder = text;
        self.rebuild(window, cx);
        self.invalidate(window, cx);
        Ok(())
    }
    pub fn set_disabled(&mut self, disabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled == disabled {
            return;
        }
        self.pending = None;
        self.dragging = false;
        self.commit_local(window, cx);
        self.disabled = disabled;
        self.rebuild(window, cx);
        self.invalidate(window, cx);
    }
    fn invalidate(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.geometry_valid = false;
        self.coordinates_dirty = true;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }
    fn reset_edit_position(&mut self, result: Result<(), InputError>) {
        if result.is_ok() {
            self.caret_row_hint = None;
            self.preferred_x = None;
        }
    }
    fn applied(
        &mut self,
        result: Result<(), InputError>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Result<(), InputError> {
        match result {
            Err(error) => {
                cx.emit(TextAreaEvent::Rejected(error));
                Err(error)
            }
            Ok(()) => {
                let value = self.buffer.value();
                if self.value.as_ref() != value {
                    self.value = value.into();
                    cx.emit(TextAreaEvent::Changed(self.value.clone()));
                }
                self.rebuild(window, cx);
                self.reveal = true;
                self.invalidate(window, cx);
                Ok(())
            }
        }
    }
    fn commit_local(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.buffer.unmark();
        let _ = self.applied(Ok(()), window, cx);
    }
    fn request_handoff(&mut self, action: AfterComposition, cx: &mut Context<Self>) {
        // Keep this handler installed, non-accepting, for a painted frame (G4/G5).
        // Repeated requests replace only the destination, not the scheduled frame.
        self.pending = Some(action);
        cx.notify();
    }
    fn finish_handoff(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AfterComposition> {
        self.handoff_scheduled = false;
        let action = self.pending.take()?;
        self.commit_local(window, cx);
        Some(action)
    }
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let m = event.keystroke.modifiers;
        if self.pending.is_some() || self.buffer.composing() {
            // Application bindings have already been blocked by the composing
            // context. Do NOT stop propagation: Windows still needs this key.
            return;
        }
        if key == "tab" {
            return;
        } // Existing focus scope/region owns traversal.
        if m.alt || m.platform || m.function {
            return;
        }
        let used = if m.control {
            matches!(key, "a" | "c" | "x" | "v" | "home" | "end")
        } else {
            matches!(
                key,
                "left"
                    | "right"
                    | "up"
                    | "down"
                    | "home"
                    | "end"
                    | "backspace"
                    | "delete"
                    | "enter"
                    | "escape"
            )
        };
        if !used {
            return;
        }
        if self.disabled {
            cx.stop_propagation();
            return;
        }
        if !m.control && ((key == "enter" && !m.shift) || key == "escape") {
            if !event.is_held {
                cx.emit(if key == "enter" {
                    TextAreaEvent::Submitted(self.value.clone())
                } else {
                    TextAreaEvent::Cancelled
                });
            }
            cx.stop_propagation();
            return;
        }
        if !matches!(key, "up" | "down" | "home" | "end" | "c") {
            self.caret_row_hint = None;
        }
        if key != "up" && key != "down" {
            self.preferred_x = None;
        }
        if m.control {
            match key {
                "a" => self.buffer.select_all(),
                "home" | "end" => {
                    self.caret_row_hint = None;
                    self.buffer.move_cursor(key, m.shift);
                }
                "c" | "x" => {
                    let range = self.buffer.selection();
                    if !range.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.buffer.text()[range].to_owned(),
                        ));
                        if key == "x" {
                            self.buffer.delete(false);
                        }
                    }
                }
                "v" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        self.paste(item, window, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        } else {
            match key {
                "left" | "right" => {
                    self.caret_row_hint = None;
                    self.buffer.move_cursor(key, m.shift);
                }
                "up" | "down" | "home" | "end" => self.move_visual(key, m.shift),
                "backspace" => self.buffer.delete(true),
                "delete" => self.buffer.delete(false),
                "enter" if m.shift => {
                    let result = self.buffer.replace(None, "\n");
                    let _ = self.applied(result, window, cx);
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        }
        let _ = self.applied(Ok(()), window, cx);
        cx.stop_propagation();
    }
    fn row_for_byte(&self, byte: usize) -> usize {
        if self.buffer.text().is_empty() {
            return 0;
        }
        self.layout
            .rows
            .partition_point(|row| row.range.start <= byte)
            .saturating_sub(1)
    }
    fn caret_row(&self) -> usize {
        self.caret_row_hint
            .filter(|&i| {
                self.layout.rows.get(i).is_some_and(|row| {
                    row.range.start <= self.buffer.caret() && self.buffer.caret() <= row.range.end
                })
            })
            .unwrap_or_else(|| self.row_for_byte(self.buffer.caret()))
    }
    fn move_visual(&mut self, key: &str, extend: bool) {
        let current = self.caret_row();
        let Some(row) = self.layout.rows.get(current) else {
            return;
        };
        let (target_row, byte) = match key {
            "home" => (current, row.range.start),
            "end" => (current, row.range.end),
            _ => {
                let x = *self.preferred_x.get_or_insert_with(|| {
                    row.line
                        .x_for_index(self.buffer.caret().saturating_sub(row.range.start))
                });
                let target = if key == "up" {
                    current.saturating_sub(1)
                } else {
                    (current + 1).min(self.layout.rows.len().saturating_sub(1))
                };
                let row = &self.layout.rows[target];
                (target, row.range.start + row.line.closest_index_for_x(x))
            }
        };
        if self
            .buffer
            .cursor(byte.min(self.buffer.text().len()), extend)
            .is_ok()
        {
            self.caret_row_hint = Some(target_row);
        }
    }
    fn mouse_position(&self, position: Point<Pixels>) -> (usize, usize) {
        if self.buffer.text().is_empty() || self.layout.rows.is_empty() {
            return (0, 0);
        }
        let row = ((f32::from(position.y - self.origin.y) / f32::from(self.font_size * 1.5))
            .floor()
            .max(0.) as usize)
            .min(self.layout.rows.len() - 1);
        let line = &self.layout.rows[row];
        (
            line.range.start + line.line.closest_index_for_x(position.x - self.origin.x),
            row,
        )
    }
    fn mouse_byte(&self, position: Point<Pixels>) -> usize {
        self.mouse_position(position).0
    }
    fn place_mouse(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (byte, row) = self.mouse_position(position);
        self.caret_row_hint = Some(row);
        self.preferred_x = None;
        let result = self.buffer.cursor(byte, extend);
        let _ = self.applied(result, window, cx);
        window.focus(&self.focus, cx);
        let input = cx.weak_entity();
        input_focus::register_input(window, input, cx);
    }
    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.prevent_default(); // Defeat track_focus's immediate focus (T004 G10).
        if self.disabled {
            return;
        }
        let position = event.position;
        let extend = event.modifiers.shift;
        self.dragging = true;
        let target = cx.entity();
        let action: AfterComposition = Box::new(move |window, cx| {
            target.update(cx, |target, cx| {
                target.place_mouse(position, extend, window, cx)
            });
        });
        if self.buffer.composing() || self.pending.is_some() {
            self.request_handoff(action, cx);
        } else if let Some(old) = active_input(window, cx, Some(cx.entity_id()))
            && old.blocks(cx)
        {
            old.request(action, cx);
        } else {
            self.place_mouse(position, extend, window, cx);
        }
    }
    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragging
            && event.pressed_button == Some(MouseButton::Left)
            && !self.disabled
            && !self.buffer.composing()
            && self.pending.is_none()
            && self.focus.is_focused(window)
        {
            let (byte, row) = self.mouse_position(event.position);
            self.caret_row_hint = Some(row);
            self.preferred_x = None;
            let result = self.buffer.cursor(byte, true);
            let _ = self.applied(result, window, cx);
        }
    }
    fn rebuild(&mut self, window: &Window, cx: &App) {
        let style = self.appearance.read(cx).snapshot();
        self.font_size = px(match self.role {
            InputTextStyle::Ui => style.metrics.ui_font_size(),
            InputTextStyle::Content => style.metrics.content_font_size(),
        });
        let placeholder = self.buffer.text().is_empty();
        let text = if placeholder {
            self.placeholder.as_ref()
        } else {
            self.buffer.text()
        };
        let color = style.theme.color(if self.disabled {
            Token::TextDisabled
        } else if placeholder {
            Token::TextPlaceholder
        } else {
            Token::Text
        });
        if self
            .layout
            .update(text, self.font_size, color, self.layout.width, window)
        {
            self.caret_row_hint = None;
            self.preferred_x = None;
        }
    }
    fn range_rects(&self, bytes: Range<usize>, viewport: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
        let height = self.font_size * 1.5;
        let first = self
            .row_for_byte(bytes.start)
            .max(self.frame.visible_lines.start);
        let last = (self.row_for_byte(bytes.end) + 1).min(self.frame.visible_lines.end);
        let mut result = Vec::new();
        for i in first..last {
            let row = &self.layout.rows[i];
            let start = bytes.start.max(row.range.start);
            let end = bytes.end.min(row.range.end);
            if start > end || (!bytes.is_empty() && start == end && bytes.end <= row.range.end) {
                continue;
            }
            let left = self.origin.x + row.line.x_for_index(start - row.range.start);
            let mut right = self.origin.x + row.line.x_for_index(end - row.range.start);
            // A selected LF has a small visible cell, though it is not a glyph.
            if bytes.end > row.range.end
                && self.buffer.text().as_bytes().get(row.range.end) == Some(&b'\n')
            {
                right += self.font_size * 0.5;
            }
            let top = self.origin.y + height * i;
            result.push(Bounds::from_corners(
                point(
                    left.clamp(viewport.left(), viewport.right()),
                    top.clamp(viewport.top(), viewport.bottom()),
                ),
                point(
                    right.clamp(viewport.left(), viewport.right()),
                    (top + height).clamp(viewport.top(), viewport.bottom()),
                ),
            ));
        }
        result
    }
}

impl CompositionInput for TextArea {
    fn input_focus(&self) -> &FocusHandle {
        &self.focus
    }
    fn blocks_composite_keys(&self) -> bool {
        self.buffer.composing() || self.pending.is_some()
    }
    fn request_handoff(&mut self, action: AfterComposition, cx: &mut Context<Self>) {
        TextArea::request_handoff(self, action, cx);
    }
}

impl EntityInputHandler for TextArea {
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.disabled && self.pending.is_none()
    }
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        *actual = None;
        match self.buffer.range_from_utf16(range.clone()) {
            Ok(bytes) => {
                *actual = Some(range);
                Some(self.buffer.text()[bytes].to_owned())
            }
            Err(error) => {
                cx.emit(TextAreaEvent::Rejected(error));
                None
            }
        }
    }
    fn selected_text_range(
        &mut self,
        ignore_disabled: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        (ignore_disabled || !self.disabled).then(|| UTF16Selection {
            range: self.buffer.selected_utf16(),
            reversed: self.buffer.reversed(),
        })
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.buffer.text().encode_utf16().count())
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let result = if self.disabled {
            Err(InputError::Disabled)
        } else {
            self.buffer.select_utf16(range)
        };
        if result.is_ok() {
            self.caret_row_hint = None;
            self.preferred_x = None;
        }
        let _ = self.applied(result, window, cx);
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.buffer.marked_utf16()
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_local(window, cx);
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Results during handoff MUST still reach the old composition; accepts=false
        // is the native completion request, not permission to discard RESULTSTR.
        let result = if self.disabled {
            Err(InputError::Disabled)
        } else {
            self.buffer.replace(range, text)
        };
        self.reset_edit_position(result);
        let _ = self.applied(result, window, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let result = if self.disabled {
            Err(InputError::Disabled)
        } else {
            self.buffer.mark(range, text, selected)
        };
        self.reset_edit_position(result);
        let _ = self.applied(result, window, cx);
    }
    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            let result = if self.disabled {
                Err(InputError::Disabled)
            } else if self.buffer.composing() || self.pending.is_some() {
                Err(InputError::Composing)
            } else {
                self.buffer.replace(None, &text)
            };
            self.reset_edit_position(result);
            let _ = self.applied(result, window, cx);
        }
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let bytes = match self.buffer.range_from_utf16(range) {
            Ok(bytes) => bytes,
            Err(error) => {
                cx.emit(TextAreaEvent::Rejected(error));
                return None;
            }
        };
        if !self.geometry_valid {
            return None;
        }
        let viewport = self.frame.viewport?;
        let row_index = if bytes.is_empty() && bytes.start == self.buffer.caret() {
            self.caret_row()
        } else {
            self.row_for_byte(bytes.start)
        };
        let row = self.layout.rows.get(row_index)?;
        let mut left = self.origin.x
            + row
                .line
                .x_for_index(bytes.start.saturating_sub(row.range.start));
        let mut right = self.origin.x
            + row
                .line
                .x_for_index(bytes.end.min(row.range.end).saturating_sub(row.range.start));
        if bytes.is_empty() {
            left = left.clamp(
                viewport.left(),
                (viewport.right() - px(1.)).max(viewport.left()),
            );
            right = left;
        }
        let top = self.origin.y + self.font_size * 1.5 * row_index;
        Some(Bounds::from_corners(
            point(
                left.clamp(viewport.left(), viewport.right()),
                top.clamp(viewport.top(), viewport.bottom()),
            ),
            point(
                right.clamp(viewport.left(), viewport.right()),
                (top + self.font_size * 1.5).clamp(viewport.top(), viewport.bottom()),
            ),
        ))
    }
    fn selection_bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        if !self.geometry_valid {
            return Vec::new();
        }
        if range.is_empty() {
            return self
                .bounds_for_range(range, bounds, window, cx)
                .into_iter()
                .collect();
        }
        let Some(viewport) = self.frame.viewport else {
            return Vec::new();
        };
        match self.buffer.range_from_utf16(range) {
            Ok(bytes) => self.range_rects(bytes, viewport),
            Err(error) => {
                cx.emit(TextAreaEvent::Rejected(error));
                Vec::new()
            }
        }
    }
    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        if !self.geometry_valid || !self.frame.viewport?.contains(&position) {
            return None;
        }
        let byte = self.mouse_byte(position);
        self.buffer
            .range_to_utf16(byte..byte)
            .ok()
            .map(|range| range.start)
    }
}

struct AreaElement {
    input: Entity<TextArea>,
    style: UiStyle,
}
struct AreaPaint {
    viewport: Bounds<Pixels>,
    origin: Point<Pixels>,
    rows: Range<usize>,
}
impl IntoElement for AreaElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for AreaElement {
    type RequestLayoutState = ();
    type PrepaintState = AreaPaint;
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let input = self.input.clone();
        let gutter = px(self.style.metrics.ui_font_size() * 0.5);
        let style = Style {
            size: size(relative(1.).into(), gpui::Length::Auto),
            flex_shrink: 0.,
            ..Style::default()
        };
        let id = window.request_measured_layout(style, move |known, available, window, cx| {
            input.update(cx, |input, cx| {
                let width = known
                    .width
                    .unwrap_or(match available.width {
                        AvailableSpace::Definite(width) => width,
                        AvailableSpace::MinContent => px(0.),
                        AvailableSpace::MaxContent => input.layout.width + gutter,
                    })
                    .max(px(0.));
                let text_width = (width - gutter - px(1.)).max(px(1.));
                if input.layout.width != text_width {
                    input.layout.width = text_width;
                    input.rebuild(window, cx);
                    input.reveal = true;
                    input.caret_row_hint = None;
                    input.geometry_valid = false;
                }
                size(
                    width,
                    input.font_size
                        * 1.5
                        * if input.buffer.text().is_empty() {
                            TEXT_AREA_MIN_LINES
                        } else {
                            input.layout.rows.len().max(TEXT_AREA_MIN_LINES)
                        },
                )
            })
        });
        (id, ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        cx: &mut App,
    ) -> AreaPaint {
        self.input.update(cx, |input, _| {
            let owner = input.scroll.bounds();
            let viewport = Bounds::new(
                owner.origin,
                size(input.layout.width + px(1.), owner.size.height),
            );
            let height = input.font_size * 1.5;
            let row = input.caret_row();
            let caret_top = height * row;
            let mut scroll = -input.scroll.offset().y;
            if input.reveal {
                scroll = scroll
                    .max(caret_top + height - viewport.size.height)
                    .min(caret_top);
                if let Some(mark) = input.buffer.mark_range() {
                    let start = height * input.row_for_byte(mark.start);
                    let end = height * (input.row_for_byte(mark.end) + 1);
                    if end - start <= viewport.size.height {
                        scroll = scroll.max(end - viewport.size.height).min(start);
                    }
                }
                scroll = scroll.clamp(px(0.), input.scroll.max_offset().y);
                input.scroll.set_offset(point(px(0.), -scroll));
                input.reveal = false;
            }
            let origin = point(bounds.left(), viewport.top() - scroll);
            let first = (f32::from(scroll) / f32::from(height)).floor().max(0.) as usize;
            let end =
                (f32::from(scroll + viewport.size.height) / f32::from(height)).ceil() as usize;
            let rows = first.min(input.layout.rows.len())..end.min(input.layout.rows.len());
            let caret_x = input.layout.rows.get(row).map_or(px(0.), |line| {
                if input.buffer.text().is_empty() {
                    px(0.)
                } else {
                    line.line
                        .x_for_index(input.buffer.caret().saturating_sub(line.range.start))
                }
            });
            let caret = Bounds::new(
                point(
                    (origin.x + caret_x).clamp(
                        viewport.left(),
                        (viewport.right() - px(1.)).max(viewport.left()),
                    ),
                    origin.y + caret_top,
                ),
                size(px(1.), height),
            );
            input.coordinates_dirty |=
                input.origin != origin || input.frame.viewport != Some(viewport);
            input.origin = origin;
            input.frame = TextAreaFrame {
                bounds: Some(Bounds::new(
                    point(
                        owner.left() - input.font_size * 0.5 - px(1.),
                        owner.top() - input.font_size * 0.25 - px(1.),
                    ),
                    size(
                        owner.size.width + input.font_size + px(2.),
                        owner.size.height + input.font_size * 0.5 + px(2.),
                    ),
                )),
                viewport: Some(viewport),
                caret: Some(caret),
                composition: Vec::new(),
                selection: Vec::new(),
                visual_lines: input.layout.rows.len(),
                visible_lines: rows.clone(),
                painted_lines: rows.len(),
                scroll,
                font_size: input.font_size,
                placeholder: input.buffer.text().is_empty(),
                disabled: input.disabled,
                focused: false,
            };
            if let Some(mark) = input.buffer.mark_range() {
                input.frame.composition = input.range_rects(mark, viewport);
            }
            let selection = input.buffer.selection();
            if !selection.is_empty() {
                input.frame.selection = input.range_rects(selection, viewport);
            }
            AreaPaint {
                viewport,
                origin,
                rows,
            }
        })
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        paint: &mut AreaPaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let input = self.input.read(cx);
        let focus = input.focus.clone();
        let focused = focus.is_focused(window);
        if focused {
            input_focus::register_input(window, self.input.downgrade(), cx);
        }
        window.handle_input(
            &focus,
            ElementInputHandler::new(paint.viewport, self.input.clone()),
            cx,
        );
        let result = window.with_content_mask(
            Some(ContentMask {
                bounds: paint.viewport,
            }),
            |window| {
                // Clone only visible rows; no hidden row or whole draft is traversed here.
                let input = self.input.read(cx);
                let lines: Vec<_> = paint
                    .rows
                    .clone()
                    .map(|i| (i, input.layout.rows[i].line.clone()))
                    .collect();
                let line_height = input.font_size * 1.5;
                if focused {
                    for bounds in &input.frame.selection {
                        window.paint_quad(fill(
                            *bounds,
                            self.style.theme.color(Token::PlayerSelection),
                        ));
                    }
                }
                for bounds in &input.frame.composition {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left(), bounds.bottom() - px(1.)),
                            size(bounds.size.width, px(1.)),
                        ),
                        self.style.theme.color(Token::TextAccent),
                    ));
                }
                let caret = input.frame.caret;
                let disabled = input.disabled;
                for (i, line) in lines {
                    line.paint(
                        point(paint.origin.x, paint.origin.y + line_height * i),
                        line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    )
                    .map_err(|error| error.to_string())?;
                }
                if focused
                    && !disabled
                    && let Some(caret) = caret
                {
                    window.paint_quad(fill(caret, self.style.theme.color(Token::PlayerCursor)));
                }
                Ok::<(), String>(())
            },
        );
        let (schedule, invalidate) = self.input.update(cx, |input, cx| {
            if let Err(error) = result {
                let message: SharedString = crate::ui_format!(
                    self.style.language,
                    "Input text could not be drawn: {error}",
                    "입력창 글자 그리기 실패: {error}"
                )
                .into();
                if input.paint_error.as_ref() != Some(&message) {
                    cx.emit(TextAreaEvent::RenderFailed(message.clone()));
                    input.paint_error = Some(message);
                }
            } else {
                input.paint_error = None;
            }
            let invalidate = input.coordinates_dirty;
            input.coordinates_dirty = false;
            input.geometry_valid = true;
            input.frame.focused = focused;
            let schedule = focused && input.pending.is_some() && !input.handoff_scheduled;
            if schedule {
                input.handoff_scheduled = true;
            }
            (schedule, invalidate)
        });
        if schedule {
            let input = self.input.clone();
            window.on_next_frame(move |window, cx| {
                let action = input.update(cx, |input, cx| input.finish_handoff(window, cx));
                if let Some(action) = action {
                    action(window, cx);
                }
            });
        }
        if focused && invalidate {
            window.invalidate_character_coordinates();
        }
    }
}

impl Render for TextArea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let line_height = self.font_size * 1.5;
        let placeholder = (self.buffer.text().is_empty() && !self.placeholder.is_empty())
            .then(|| self.placeholder.clone());
        div()
            .id("text-area")
            .when_some(placeholder, |area, words| {
                area.debug_selector(move || crate::text_selector(&words))
            })
            .track_focus(&self.focus)
            .w_full()
            .flex_shrink_0()
            .key_context(if self.buffer.composing() || self.pending.is_some() {
                "HbsTextInput HbsTextArea composing"
            } else {
                "HbsTextInput HbsTextArea"
            })
            .cursor(CursorStyle::IBeam)
            .border_1()
            .border_color(style.theme.color(if self.focus.is_focused(window) {
                Token::BorderFocused
            } else if self.disabled {
                Token::BorderDisabled
            } else {
                Token::Border
            }))
            .bg(style.theme.color(if self.disabled {
                Token::ElementDisabled
            } else {
                Token::ElementBackground
            }))
            .px(self.font_size * 0.5)
            .py(self.font_size * 0.25)
            .overflow_hidden()
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(
                        div()
                            .id("text-area-scroll")
                            .w_full()
                            .min_h(line_height * TEXT_AREA_MIN_LINES)
                            .max_h(line_height * TEXT_AREA_MAX_LINES)
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(AreaElement {
                                input: cx.entity(),
                                style,
                            }),
                    )
                    .child(self.scrollbar.element(style)),
            )
    }
}

#[cfg(test)]
#[path = "text_area_tests.rs"]
mod tests;
