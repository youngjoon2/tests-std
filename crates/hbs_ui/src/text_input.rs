// InputHandler and Element API patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/examples/input.rs
// and crates/gpui/src/{window.rs,app/context.rs,text_system/line.rs} (Apache-2.0),
// via task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/input.rs. See ../NOTICE.md.
// Changes: shared widget, cached shaping, events, selection, clipboard, scrolling,
// per-window handoff, T058 v2 keymap contract. No direct platform/OS API calls.
pub use crate::input_buffer::InputError;
pub(crate) use crate::input_focus::after_composition;
use crate::{
    UiAppearance, UiStyle, focus_handle,
    input_buffer::{InputBuffer, single_line},
    input_focus::{AfterComposition, CompositionInput, active_input, register_input, remove_input},
    metrics::FONT_FAMILY,
    theme::Token,
};
use gpui::{
    App, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    GlobalElementId, InspectorElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, ShapedLine, SharedString, Style,
    TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, div, fill, font, point, prelude::*,
    px, relative, size,
};
use std::{ops::Range, rc::Rc};

/// The words of a field. Every field is body size, also one that holds a value or code: chrome
/// text is not the source editor's content size (package UXR-VIS, review L1), and a field is a
/// control as tall as the buttons beside it (review L6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputTextStyle {
    Ui,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextInputEvent {
    Changed(SharedString),
    Confirmed(SharedString),
    Cancelled,
    Rejected(InputError),
    RenderFailed(SharedString),
}

/// Geometry submitted by this widget, not a screenshot or an OS-window query.
#[derive(Clone, Debug, Default)]
pub struct InputFrame {
    pub bounds: Option<Bounds<Pixels>>,
    pub viewport: Option<Bounds<Pixels>>,
    pub caret: Option<Bounds<Pixels>>,
    pub composition: Option<Bounds<Pixels>>,
    pub scroll: Pixels,
    pub font_size: Pixels,
    pub placeholder: bool,
    pub disabled: bool,
    pub focused: bool,
}

pub struct TextInput {
    trailing_icon: bool,
    leading_icon: Option<crate::icons::Icon>,
    inline_number: bool,
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
    role: InputTextStyle,
    picker_query: bool,
    /// The key context of the field's element, `[plain, composing]` (`HbsTextInput` and
    /// `HbsTextInput composing` unless the kit names more, as the find bar's fields do).
    key_contexts: [&'static str; 2],
    buffer: InputBuffer,
    value: SharedString,
    value_version: Rc<()>,
    placeholder: SharedString,
    disabled: bool,
    dragging: bool,
    pending: Option<AfterComposition>,
    handoff_scheduled: bool,
    line: ShapedLine,
    shaped_text: SharedString,
    shaped_mark: Option<Range<usize>>,
    shaped_theme: crate::theme::Theme,
    shaped_disabled: bool,
    font_size: Pixels,
    geometry_valid: bool,
    coordinates_dirty: bool,
    origin: Point<Pixels>,
    frame: InputFrame,
    paint_error: Option<SharedString>,
    #[cfg(test)]
    shapes: usize,
}
impl EventEmitter<TextInputEvent> for TextInput {}
impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl CompositionInput for TextInput {
    fn input_focus(&self) -> &FocusHandle {
        &self.focus
    }

    fn blocks_composite_keys(&self) -> bool {
        TextInput::blocks_composite_keys(self)
    }

    fn request_handoff(&mut self, action: AfterComposition, cx: &mut Context<Self>) {
        TextInput::request_handoff(self, action, cx);
    }
}

impl TextInput {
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
            this.invalidate(window, cx);
        })
        .detach();
        cx.on_focus(&focus, window, |this, window, cx| {
            let input = cx.weak_entity();
            register_input(window, input, cx);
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
            remove_input(window_id, entity_id, cx);
        })
        .detach();
        let theme = appearance.read(cx).snapshot().theme;
        let mut this = Self {
            focus,
            appearance,
            role,
            picker_query: false,
            key_contexts: ["HbsTextInput", "HbsTextInput composing"],
            buffer: InputBuffer::default(),
            value: "".into(),
            value_version: Rc::new(()),
            placeholder: "".into(),
            disabled: false,
            dragging: false,
            pending: None,
            handoff_scheduled: false,
            trailing_icon: false,
            leading_icon: None,
            inline_number: false,
            line: ShapedLine::default(),
            shaped_text: "".into(),
            shaped_mark: None,
            shaped_theme: theme,
            shaped_disabled: false,
            font_size: px(0.),
            geometry_valid: false,
            coordinates_dirty: true,
            origin: point(px(0.), px(0.)),
            frame: InputFrame::default(),
            paint_error: None,
            #[cfg(test)]
            shapes: 0,
        };
        this.rebuild(window, cx);
        this
    }
    /// An icon inside the left edge of the editable field.
    pub fn with_leading_icon(mut self, icon: crate::icons::Icon) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// An editable value between step buttons, centered and borderless at rest.
    pub fn inline_number(mut self) -> Self {
        self.inline_number = true;
        self
    }

    /// The key context of the field's element, `[plain, composing]`: each holds `HbsTextInput`
    /// (and the composing one `composing`) with the names a kit part adds on the same element
    /// (the find bar's fields, package KEY-G3).
    pub(crate) fn with_key_contexts(mut self, contexts: [&'static str; 2]) -> Self {
        self.key_contexts = contexts;
        self
    }

    pub(crate) fn with_trailing_icon(mut self) -> Self {
        self.trailing_icon = true;
        self
    }

    pub(crate) fn as_picker_query(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker_query = true;
        self.rebuild(window, cx);
        self.invalidate(window, cx);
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
    pub fn frame(&self) -> &InputFrame {
        &self.frame
    }
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    // Composite controls must leave both preedit and an unfinished focus handoff
    // to the input/native path, including after a RESULTSTR cleared the preedit.
    pub(crate) fn blocks_composite_keys(&self) -> bool {
        self.buffer.composing() || self.pending.is_some()
    }

    pub(crate) fn value_version(&self) -> Rc<()> {
        self.value_version.clone()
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
        self.applied(result, window, cx)
    }
    pub fn set_placeholder(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), InputError> {
        let text = text.into();
        if let Err(error) = single_line(&text) {
            cx.emit(TextInputEvent::Rejected(error));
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
    fn applied(
        &mut self,
        result: Result<(), InputError>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Result<(), InputError> {
        match result {
            Err(error) => {
                cx.emit(TextInputEvent::Rejected(error));
                Err(error)
            }
            Ok(()) => {
                let value = self.buffer.value();
                if self.value.as_ref() != value {
                    self.value = value.into();
                    self.value_version = Rc::new(());
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                }
                self.rebuild(window, cx);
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
        if self.disabled {
            cx.stop_propagation();
            return;
        }
        if m.alt || m.platform || m.function {
            return;
        }
        if m.control {
            match key {
                "a" => self.buffer.select_all(),
                "c" | "x" => {
                    let range = self.buffer.selection();
                    if !range.is_empty() {
                        crate::clipboard::write_text(self.buffer.text()[range].to_owned(), cx);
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
                "left" | "right" | "home" | "end" => self.buffer.move_cursor(key, m.shift),
                "backspace" => self.buffer.delete(true),
                "delete" => self.buffer.delete(false),
                "enter" => {
                    if !event.is_held {
                        cx.emit(TextInputEvent::Confirmed(self.value.clone()));
                    }
                }
                "escape" => {
                    if !event.is_held {
                        cx.emit(TextInputEvent::Cancelled);
                    }
                }
                _ => return,
            }
        }
        let _ = self.applied(Ok(()), window, cx);
        cx.stop_propagation();
    }
    fn mouse_byte(&self, position: Point<Pixels>) -> usize {
        if self.buffer.text().is_empty() {
            0
        } else {
            self.line.closest_index_for_x(position.x - self.origin.x)
        }
    }
    fn place_mouse(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let byte = self.mouse_byte(position);
        let result = self.buffer.cursor(byte, extend);
        let _ = self.applied(result, window, cx);
        window.focus(&self.focus, cx);
        let input = cx.weak_entity();
        register_input(window, input, cx);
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
            let byte = self.mouse_byte(event.position);
            let result = self.buffer.cursor(byte, true);
            let _ = self.applied(result, window, cx);
        }
    }
    fn rebuild(&mut self, window: &Window, cx: &App) {
        let style = self.appearance.read(cx).snapshot();
        let font_size = px(match self.role {
            InputTextStyle::Ui if self.picker_query => style.metrics.title_size(),
            InputTextStyle::Ui => style.metrics.ui_font_size(),
        });
        let placeholder = self.buffer.text().is_empty();
        let text = if placeholder {
            self.placeholder.as_ref()
        } else {
            self.buffer.text()
        };
        let mark = self.buffer.mark_range();
        if self.shaped_text.as_ref() == text
            && self.shaped_mark == mark
            && self.font_size == font_size
            && self.shaped_theme == style.theme
            && self.shaped_disabled == self.disabled
        {
            return;
        }
        let color = style.theme.color(if self.disabled {
            Token::TextDisabled
        } else if placeholder && !self.inline_number {
            Token::TextPlaceholder
        } else {
            Token::Text
        });
        let run = TextRun {
            len: text.len(),
            font: font(FONT_FAMILY),
            color,
            ..Default::default()
        };
        let runs = if let Some(mark) = &mark {
            vec![
                TextRun {
                    len: mark.start,
                    ..run.clone()
                },
                TextRun {
                    len: mark.len(),
                    underline: Some(UnderlineStyle {
                        thickness: px(style.metrics.line()),
                        color: Some(style.theme.color(Token::TextAccent)),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - mark.end,
                    ..run
                },
            ]
        } else {
            vec![run]
        };
        self.shaped_text = text.to_owned().into();
        self.line =
            window
                .text_system()
                .shape_line(self.shaped_text.clone(), font_size, &runs, None);
        self.shaped_mark = mark;
        self.font_size = font_size;
        self.shaped_theme = style.theme;
        self.shaped_disabled = self.disabled;
        #[cfg(test)]
        {
            self.shapes += 1;
        }
    }
}

impl EntityInputHandler for TextInput {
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
                cx.emit(TextInputEvent::Rejected(error));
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
        let _ = self.applied(result, window, cx);
    }
    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            let result = if self.disabled {
                Err(InputError::Disabled)
            } else if single_line(&text).is_err() {
                Err(InputError::Multiline)
            } else if self.buffer.composing() || self.pending.is_some() {
                Err(InputError::Composing)
            } else {
                self.buffer.replace(None, &text)
            };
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
                cx.emit(TextInputEvent::Rejected(error));
                return None;
            }
        };
        if !self.geometry_valid {
            return None;
        }
        let viewport = self.frame.viewport?;
        let left = (self.origin.x + self.line.x_for_index(bytes.start))
            .clamp(viewport.left(), viewport.right());
        let right = (self.origin.x + self.line.x_for_index(bytes.end))
            .clamp(viewport.left(), viewport.right());
        Some(Bounds::from_corners(
            point(left, viewport.top()),
            point(right, viewport.bottom()),
        ))
    }
    fn selection_bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range, bounds, window, cx)
            .into_iter()
            .collect()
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

struct InputElement {
    input: Entity<TextInput>,
    style: UiStyle,
}
struct InputPaint {
    line: ShapedLine,
    caret: Bounds<Pixels>,
    selection: Option<Bounds<Pixels>>,
    origin: Point<Pixels>,
}
impl IntoElement for InputElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for InputElement {
    type RequestLayoutState = ();
    type PrepaintState = InputPaint;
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
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        // T058 local dimensions: line 1.5em; padding .25em vertical/.5em horizontal.
        style.size.height = (self.input.read(cx).font_size * 1.5).into();
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        cx: &mut App,
    ) -> InputPaint {
        self.input.update(cx, |input, _| {
            let line = input.line.clone(); // Glyph layout is shared; at most 3 decoration runs.
            let caret_x = line.x_for_index(input.buffer.caret());
            let width = (bounds.size.width - px(1.)).max(px(0.));
            let mut scroll = input.frame.scroll;
            scroll = scroll.max(caret_x - width).min(caret_x).max(px(0.));
            if let Some(mark) = input.buffer.mark_range() {
                let start = line.x_for_index(mark.start);
                let end = line.x_for_index(mark.end);
                if end - start <= width {
                    scroll = scroll.max(end - width).min(start).max(px(0.));
                }
            }
            let offset = if input.inline_number {
                ((width - line.width()) * 0.5).max(px(0.))
            } else {
                px(0.)
            };
            let origin = point(bounds.left() + offset - scroll, bounds.top());
            let range_bounds = |range: Range<usize>| {
                Bounds::from_corners(
                    point(origin.x + line.x_for_index(range.start), bounds.top()),
                    point(origin.x + line.x_for_index(range.end), bounds.bottom()),
                )
            };
            let caret = Bounds::new(
                point(origin.x + caret_x, bounds.top()),
                size(px(1.), bounds.size.height),
            );
            let selection = input.buffer.selection();
            let selection = (!selection.is_empty()).then(|| range_bounds(selection));
            input.frame = InputFrame {
                bounds: None,
                viewport: Some(bounds),
                caret: Some(caret),
                composition: input.buffer.mark_range().map(range_bounds),
                scroll,
                font_size: input.font_size,
                placeholder: input.buffer.text().is_empty(),
                disabled: input.disabled,
                focused: false,
            };
            InputPaint {
                line,
                caret,
                selection,
                origin,
            }
        })
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        paint: &mut InputPaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let input = self.input.read(cx);
        let focus = input.focus.clone();
        let focused = focus.is_focused(window);
        let disabled = input.disabled;
        // Initial focus may precede activation of on_focus subscriptions. The
        // painted handler is authoritative for that first frame as well.
        if focused {
            register_input(window, self.input.downgrade(), cx);
        }
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let result = window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if focused && let Some(selection) = paint.selection {
                window.paint_quad(fill(
                    selection,
                    self.style.theme.color(Token::PlayerSelection),
                ));
            }
            let result = paint.line.paint(
                paint.origin,
                bounds.size.height,
                TextAlign::Left,
                None,
                window,
                cx,
            );
            if focused && !disabled {
                window.paint_quad(fill(
                    paint.caret,
                    self.style.theme.color(Token::PlayerCursor),
                ));
            }
            result
        });
        let (schedule, invalidate) = self.input.update(cx, |input, cx| {
            if let Err(error) = result {
                let message: SharedString = crate::ui_format!(
                    self.style.language,
                    "Input text could not be drawn: {error}",
                    "입력창 글자 그리기 실패: {error}"
                )
                .into();
                if input.paint_error.as_ref() != Some(&message) {
                    cx.emit(TextInputEvent::RenderFailed(message.clone()));
                    input.paint_error = Some(message);
                }
            } else {
                input.paint_error = None;
            }
            let invalidate = input.coordinates_dirty || input.origin != paint.origin;
            input.coordinates_dirty = false;
            input.origin = paint.origin;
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

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        // The placeholder is drawn while the value is empty: its words carry the kit's text
        // selector, as every fixed text the kit paints.
        let placeholder = (self.buffer.text().is_empty() && !self.placeholder.is_empty())
            .then(|| self.placeholder.clone());
        let widget = div()
            .id("text-input")
            .when_some(placeholder, |input, words| {
                input.debug_selector(move || crate::text_selector(&words))
            })
            .track_focus(&self.focus)
            .w_full()
            .flex_shrink_0()
            .key_context(if self.buffer.composing() || self.pending.is_some() {
                self.key_contexts[1]
            } else {
                self.key_contexts[0]
            })
            .cursor(CursorStyle::IBeam)
            .relative()
            .when(!self.picker_query && !self.inline_number, |field| {
                field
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
            })
            .when(self.inline_number, |field| {
                field
                    .border_1()
                    .border_color(style.theme.color(if self.focus.is_focused(window) {
                        Token::BorderFocused
                    } else {
                        Token::BorderTransparent
                    }))
            })
            .when(!self.picker_query, |field| {
                // A field is a control: the height of the buttons beside it (review L6).
                field
                    .h(px(style.metrics.button_height()))
                    .flex()
                    .items_center()
            })
            .px(if self.inline_number {
                px(style.metrics.line())
            } else {
                style.metrics.gap(crate::metrics::Space::Gap)
            })
            .when_some(self.leading_icon, |field, icon| {
                field.pl(px(style.metrics.button_height())).child(
                    div()
                        .absolute()
                        .left(px(style.metrics.padding()))
                        .top_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .child(icon.draw(style.theme, Token::TextMuted, style.metrics)),
                )
            })
            .when(self.trailing_icon, |input| {
                input.pr(px(style.metrics.button_height()))
            })
            .when(self.picker_query, |query| query.py(self.font_size * 0.25))
            .overflow_hidden()
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .child(InputElement {
                input: cx.entity(),
                style,
            });
        let input = cx.entity();
        div()
            .w_full()
            .flex_shrink_0()
            .child(widget)
            .on_children_prepainted(move |children, _, cx| {
                // Borders and fractional font padding snap independently to device pixels.
                input.update(cx, |input, _| {
                    input.frame.bounds = children.first().copied()
                });
            })
    }
}

#[cfg(test)]
#[path = "text_input_tests.rs"]
mod tests;
