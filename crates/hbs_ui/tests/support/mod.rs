//! Windowless test means for the parts of `hbs_ui`, over the public API only (S1-CG plan
//! 4.2, 4.3). A test opens one [`Harness`] around the part it drives. The helpers wrap the
//! gpui test calls that part tests need; `cx` stays public for anything else.
//!
//! Nothing here opens a native window, reads the real clipboard or synthesizes OS input:
//! the gpui test platform carries every event. The pattern uses public API only, so a view
//! crate can copy it.
//
// Headless gpui event and frame patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{window.rs,app/test_context.rs}
// (Apache-2.0), as in the kit's in-source tests. See ../../NOTICE.md.

mod tests;

use gpui::{
    App, Bounds, ClipboardItem, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    KeyBinding, KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
    Pixels, PlatformInput, Point, ScrollDelta, ScrollEvent, ScrollSource, Size, Subscription,
    TestAppContext, TouchPhase, VisualTestContext, Window, actions, prelude::*, px, size,
};
use hbs_ui::{
    UiAppearance, UiStyle, focus_scope, install_text_input_keymap, metrics::FontSize,
    theme::ThemeMode,
};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};

actions!(hbs_ui_harness, [OuterAction]);

/// The key context of the harness root. The keys a test names are bound to
/// [`OuterAction`] in it, before the kit's key protection is installed: they stand for the
/// application's own bindings.
pub const OUTER_CONTEXT: &str = "HarnessOuter";
/// The size of the window every harness opens.
pub const WINDOW: Size<Pixels> = size(px(800.), px(600.));

/// The root view: the kit's focus scope, in the outer context, around the part.
struct Host<V> {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    part: Entity<V>,
    outer: Rc<Cell<usize>>,
}

impl<V: Render> Render for Host<V> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let outer = self.outer.clone();
        focus_scope("harness", &self.focus, style)
            .size_full()
            .key_context(OUTER_CONTEXT)
            .on_action(move |_: &OuterAction, _, _| outer.set(outer.get() + 1))
            .child(self.part.clone())
    }
}

/// One window with one part in it.
pub struct Harness<V: 'static> {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
    /// The part under test, as `build` returned it.
    pub part: Entity<V>,
    /// The appearance the part was built with; [`Harness::fonts`] and [`Harness::mode`]
    /// change it.
    pub appearance: Entity<UiAppearance>,
    host: Entity<Host<V>>,
}

impl<V: Render> Harness<V> {
    /// Binds `outer_keys` to [`OuterAction`] in [`OUTER_CONTEXT`], installs the kit's key
    /// protection after them (the caller duty of contract 3), opens a [`WINDOW`] whose root
    /// holds the part `build` returns, activates the window and draws one frame. Nothing is
    /// focused. Use one harness per test: the protection is installed once per application.
    pub fn new(
        cx: &mut TestAppContext,
        outer_keys: &[&'static str],
        build: impl FnOnce(Entity<UiAppearance>, &mut Window, &mut App) -> Entity<V>,
    ) -> Self {
        cx.update(|cx| {
            cx.bind_keys(
                outer_keys
                    .iter()
                    .map(|key| KeyBinding::new(key, OuterAction, Some(OUTER_CONTEXT))),
            );
            install_text_input_keymap(cx).unwrap();
        });
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
            let part = build(appearance.clone(), window, cx);
            Host {
                appearance,
                focus: cx.focus_handle(),
                part,
                outer: Rc::new(Cell::new(0)),
            }
        });
        let host = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let (part, appearance) = cx.update(|_, cx| {
            let host = host.read(cx);
            (host.part.clone(), host.appearance.clone())
        });
        // The test platform starts with no active window; focus events need an active one.
        cx.update(|window, _| window.activate_window());
        let mut harness = Self {
            cx,
            part,
            appearance,
            host,
        };
        harness.draw();
        harness
    }
}

impl<V: 'static> Harness<V> {
    /// Runs pending work, lays out and paints one frame, then runs the work the frame queued.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// Reads the part.
    pub fn read<R>(&mut self, read: impl FnOnce(&V, &App) -> R) -> R {
        let part = self.part.clone();
        self.cx.update(|_, cx| read(part.read(cx), cx))
    }

    /// Updates the part, for example to call one of its methods. Draws no frame.
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut V, &mut Window, &mut Context<V>) -> R,
    ) -> R {
        let part = self.part.clone();
        self.cx
            .update(|window, cx| part.update(cx, |part, cx| update(part, window, cx)))
    }

    /// Sends one keystroke as the platform does (a key-down event; the text of a printable
    /// key is not delivered) and draws a frame. Returns whether the key propagated to the
    /// end: `false` when an action or a key listener took it.
    pub fn key(&mut self, keystroke: &'static str) -> bool {
        let keystroke = Keystroke::parse(keystroke).unwrap();
        let propagated = self.cx.update(|window, cx| {
            window
                .dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke,
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                )
                .propagate
        });
        self.draw();
        propagated
    }

    /// Sends keystrokes separated by spaces through gpui's test dispatch: bindings and key
    /// listeners first, then the text of a key nobody took to the focused input handler.
    /// Draws a frame.
    pub fn keys(&mut self, keystrokes: &str) {
        self.cx.simulate_keystrokes(keystrokes);
        self.draw();
    }

    /// How many times [`OuterAction`] ran, that is, how many outer keys reached the
    /// application's binding.
    pub fn outer_actions(&mut self) -> usize {
        let host = self.host.clone();
        self.cx.update(|_, cx| host.read(cx).outer.get())
    }

    /// `replace_and_mark_text_in_range` on `target`: one composing step of an input method.
    /// Ranges are UTF-16 code units, as the platform gives them. Draws no frame, because an
    /// input method may send several calls between two frames: call [`Harness::draw`] where
    /// the test wants one.
    pub fn mark<T: EntityInputHandler>(
        &mut self,
        target: &Entity<T>,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
    ) {
        self.cx.update(|window, cx| {
            target.update(cx, |target, cx| {
                target.replace_and_mark_text_in_range(range, text, selected, window, cx)
            })
        });
    }

    /// `replace_text_in_range` on `target`: an input method's result, or typed text when
    /// nothing is composing. Draws no frame.
    pub fn commit<T: EntityInputHandler>(
        &mut self,
        target: &Entity<T>,
        range: Option<Range<usize>>,
        text: &str,
    ) {
        self.cx.update(|window, cx| {
            target.update(cx, |target, cx| {
                target.replace_text_in_range(range, text, window, cx)
            })
        });
    }

    /// `unmark_text` on `target`: the input method ends the composition and keeps its text.
    /// Draws no frame.
    pub fn unmark<T: EntityInputHandler>(&mut self, target: &Entity<T>) {
        self.cx
            .update(|window, cx| target.update(cx, |target, cx| target.unmark_text(window, cx)));
    }

    /// A left press and release at `position`, with `modifiers` (shift for a shift-click).
    /// Draws a frame.
    pub fn click(&mut self, position: Point<Pixels>, modifiers: Modifiers) {
        self.cx.simulate_click(position, modifiers);
        self.draw();
    }

    /// Two left clicks at `position`: the second press and release carry click count 2, as
    /// the platform reports a double click. Draws a frame after each click.
    pub fn double_click(&mut self, position: Point<Pixels>) {
        self.click(position, Modifiers::none());
        self.cx.simulate_event(MouseDownEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: 2,
            first_mouse: false,
        });
        self.cx.simulate_event(MouseUpEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: 2,
        });
        self.draw();
    }

    /// A left press at `from`, one move to `to` with the button held and the release at
    /// `to`, with a frame after each event (a part may register its drag listeners while it
    /// paints).
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.cx
            .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        self.draw();
        self.cx
            .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        self.draw();
        self.cx
            .simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        self.draw();
    }

    /// A wheel scroll of `delta` pixels at `position`. Draws a frame.
    pub fn wheel(&mut self, position: Point<Pixels>, delta: Point<Pixels>) {
        self.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(delta),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::default(),
        });
        self.draw();
    }

    /// Writes `text` to the test platform's clipboard.
    pub fn set_clipboard(&mut self, text: &str) {
        self.cx
            .write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    }

    /// The text on the test platform's clipboard; `None` when it holds no text.
    pub fn clipboard(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }

    /// Resizes the window and draws a frame.
    pub fn resize(&mut self, size: Size<Pixels>) {
        self.cx.simulate_resize(size);
        self.draw();
    }

    /// Sets the UI and content font sizes (12 to 24) and draws a frame.
    pub fn fonts(&mut self, ui: i32, content: i32) {
        let ui = FontSize::new(ui).unwrap();
        let content = FontSize::new(content).unwrap();
        let appearance = self.appearance.clone();
        self.cx.update(|_, cx| {
            appearance.update(cx, |appearance, cx| appearance.set_fonts(ui, content, cx))
        });
        self.draw();
    }

    /// Sets the theme mode and draws a frame.
    pub fn mode(&mut self, mode: ThemeMode) {
        let appearance = self.appearance.clone();
        self.cx
            .update(|_, cx| appearance.update(cx, |appearance, cx| appearance.set_mode(mode, cx)));
        self.draw();
    }

    /// The colours and dimensions in effect.
    pub fn style(&mut self) -> UiStyle {
        let appearance = self.appearance.clone();
        self.cx.update(|_, cx| appearance.read(cx).snapshot())
    }

    /// The window loses activation, as when the user switches to another window. Draws a
    /// frame.
    pub fn deactivate(&mut self) {
        self.cx.deactivate_window();
        self.draw();
    }

    /// The window becomes active again. Draws a frame.
    pub fn activate(&mut self) {
        self.cx.update(|window, _| window.activate_window());
        self.draw();
    }

    /// Whether the window is the active one.
    pub fn is_active(&mut self) -> bool {
        self.cx.update(|window, _| window.is_window_active())
    }

    /// Moves focus to `handle` and draws a frame.
    pub fn focus(&mut self, handle: &FocusHandle) {
        self.cx.update(|window, cx| window.focus(handle, cx));
        self.draw();
    }

    /// Whether `handle` itself has focus.
    pub fn is_focused(&mut self, handle: &FocusHandle) -> bool {
        self.cx.update(|window, _| handle.is_focused(window))
    }

    /// The handle of the harness root, outside the part.
    pub fn root_focus(&mut self) -> FocusHandle {
        let host = self.host.clone();
        self.cx.update(|_, cx| host.read(cx).focus.clone())
    }

    /// The bounds, in the last frame, of the element with the debug selector `selector`.
    pub fn bounds(&mut self, selector: &'static str) -> Option<Bounds<Pixels>> {
        self.cx.debug_bounds(selector)
    }

    /// Records every `E` that `entity` emits from now on, until the recorder is dropped.
    pub fn record<T, E>(&mut self, entity: &Entity<T>) -> Recorder<E>
    where
        T: EventEmitter<E>,
        E: Clone + 'static,
    {
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        let subscription = self.cx.update(|_, cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                sink.borrow_mut().push(event.clone())
            })
        });
        Recorder {
            events,
            _subscription: subscription,
        }
    }
}

/// The events one entity emitted, in order. Events reach it when gpui flushes the effects
/// of an update, so they are there after the helper call that caused them.
pub struct Recorder<E> {
    events: Rc<RefCell<Vec<E>>>,
    _subscription: Subscription,
}

impl<E> Recorder<E> {
    /// The events received since the last call, oldest first.
    pub fn take(&self) -> Vec<E> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}

/// A Markdown table of a specification document, as text cells.
#[derive(Debug, PartialEq, Eq)]
pub struct SpecTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// The first table after the heading line `heading` (written exactly, `#` marks included)
/// and before the next heading. Cells are trimmed and `\|` becomes `|`; the delimiter row is
/// checked and left out. The error names what is missing, so a table that moved or changed
/// its shape fails the test that reads it. The caller gives the document with
/// `include_str!`, so the compiler records it as a source of the test.
pub fn spec_table(document: &str, heading: &str) -> Result<SpecTable, String> {
    let mut lines = document.lines();
    lines
        .by_ref()
        .find(|line| line.trim_end() == heading)
        .ok_or_else(|| format!("no heading {heading:?}"))?;
    let mut table = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.starts_with('#') {
            break;
        }
        if line.starts_with('|') {
            table.push(line);
        } else if !table.is_empty() {
            break;
        }
    }
    let [header, delimiter, rows @ ..] = table.as_slice() else {
        return Err(format!("no table under {heading:?}"));
    };
    let header = cells(header)?;
    let delimiter = cells(delimiter)?;
    let is_delimiter =
        |cell: &String| !cell.is_empty() && cell.chars().all(|c| c == '-' || c == ':');
    if delimiter.len() != header.len() || !delimiter.iter().all(is_delimiter) {
        return Err(format!(
            "the table under {heading:?} has no delimiter row: {delimiter:?}"
        ));
    }
    let rows = rows
        .iter()
        .map(|row| {
            let row = cells(row)?;
            if row.len() == header.len() {
                Ok(row)
            } else {
                Err(format!(
                    "a row under {heading:?} has {} cells and the header {}: {row:?}",
                    row.len(),
                    header.len()
                ))
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(SpecTable { header, rows })
}

/// The code spans of a cell, in order: "`ctrl-y`, `ctrl-shift-z`" gives `ctrl-y` and
/// `ctrl-shift-z`. A backtick without its partner opens no span.
pub fn code_spans(cell: &str) -> Vec<&str> {
    let parts: Vec<&str> = cell.split('`').collect();
    parts
        .iter()
        .skip(1)
        .step_by(2)
        .take((parts.len() - 1) / 2)
        .copied()
        .collect()
}

fn cells(line: &str) -> Result<Vec<String>, String> {
    let inner = line
        .trim()
        .strip_prefix('|')
        .ok_or_else(|| format!("not a table row: {line:?}"))?;
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cell).trim().to_owned()),
            _ => cell.push(c),
        }
    }
    if !cell.trim().is_empty() {
        cells.push(cell.trim().to_owned());
    }
    Ok(cells)
}
