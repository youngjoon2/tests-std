//! Windowless test means for the shell, over the public API only (S1-CG plan 4.3): a
//! harness that opens one shell window, a focusable test view for panels and document
//! tabs, an event recorder, a slot and a command that call the shell from a deferred
//! callback, and a reader for a table of a specification document.
//!
//! Nothing here opens a native window or synthesizes OS input: the gpui test platform
//! carries every event.
//
// Headless gpui event and frame patterns from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/{window.rs,app/test_context.rs}
// (Apache-2.0), as in the shell's in-source tests. See ../../NOTICE.md.

mod tests;

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Keystroke,
    Pixels, PlatformInput, SharedString, Size, Subscription, TestAppContext, VisualTestContext,
    WeakEntity, Window, div, prelude::*, px, size,
};
use hbs_shell::{
    Command, LayoutState, PreparedLayout, Rect, Registry, Shell, ShellFrame, install_keymap,
};
use hbs_ui::{
    UiAppearance, UiStyle, focus_handle, install_text_input_keymap, metrics::FontSize,
    theme::ThemeMode,
};
use std::{cell::RefCell, rc::Rc};

/// The size of the window every harness opens.
pub const WINDOW: Size<Pixels> = size(px(1280.), px(800.));
/// The one display the layout is prepared for.
pub const DISPLAY: Rect = Rect::new(0., 0., 1920., 1080.);

/// One window with one shell in it.
pub struct ShellHarness {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
    /// The shell under test.
    pub shell: Entity<Shell>,
    /// The appearance the shell and its registered views were built with.
    pub appearance: Entity<UiAppearance>,
}

impl ShellHarness {
    /// Installs the shell keymap and then the kit's key protection (the caller duty of
    /// contracts 3 and 4), prepares the layout from `saved` for [`DISPLAY`], lets
    /// `register` fill the registry, opens a [`WINDOW`] with the shell, activates it and
    /// draws. Use one harness per test: the protection is installed once per application.
    pub fn new(
        cx: &mut TestAppContext,
        saved: Option<LayoutState>,
        register: impl FnOnce(&mut Registry, &Entity<UiAppearance>),
    ) -> Self {
        cx.update(|cx| {
            install_keymap(cx);
            install_text_input_keymap(cx).unwrap();
        });
        let prepared = PreparedLayout::prepare(saved, &[DISPLAY]).unwrap();
        let mut built = None;
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| {
                let mut look = UiAppearance::defaults(window, cx);
                look.set_language(hbs_ui::UiLanguage::Korean, cx);
                look
            });
            let mut registry = Registry::default();
            register(&mut registry, &appearance);
            built = Some(appearance.clone());
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let shell = window.root(cx).unwrap();
        let appearance = built.unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        // The test platform starts with no active window; focus events need an active one.
        cx.update(|window, _| window.activate_window());
        let mut harness = Self {
            cx,
            shell,
            appearance,
        };
        harness.draw();
        harness
    }

    /// Runs pending work, lays out and paints one frame, then runs the work the frame queued.
    /// The shell measures its regions while painting, so a test that changed the layout
    /// draws twice before it reads positions.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// Reads the shell.
    pub fn read<R>(&mut self, read: impl FnOnce(&Shell, &App) -> R) -> R {
        let shell = self.shell.clone();
        self.cx.update(|_, cx| read(shell.read(cx), cx))
    }

    /// Updates the shell, for example to call one of its methods. Draws no frame.
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut Shell, &mut Window, &mut Context<Shell>) -> R,
    ) -> R {
        let shell = self.shell.clone();
        self.cx
            .update(|window, cx| shell.update(cx, |shell, cx| update(shell, window, cx)))
    }

    /// The shell's frame record of the last paint.
    pub fn frame(&mut self) -> ShellFrame {
        self.read(|shell, _| shell.frame())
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
    /// listeners first, then the text of a key nobody took to the focused input handler
    /// (the palette's query, for example). Draws a frame.
    pub fn keys(&mut self, keystrokes: &str) {
        self.cx.simulate_keystrokes(keystrokes);
        self.draw();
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

    /// Whether focus is on `handle` or inside the element that tracks it.
    pub fn contains_focus(&mut self, handle: &FocusHandle) -> bool {
        self.cx
            .update(|window, cx| handle.contains_focused(window, cx))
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

    /// The bounds, in the last frame, of the element with the debug selector `selector`.
    pub fn bounds(&mut self, selector: &'static str) -> Option<Bounds<Pixels>> {
        self.cx.debug_bounds(selector)
    }

    pub fn center_tab(&mut self, index: usize) -> hbs_ui::tabs::TabFrame {
        self.read(|shell, cx| {
            shell
                .center_strip_frame(cx)
                .tabs
                .into_iter()
                .find(|tab| tab.index == index)
                .expect("painted center tab")
        })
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

/// The shell's handle for callbacks that are registered before the shell exists: a menu
/// callback, a command's run. Fill it with [`ShellSlot::fill`] once the harness is built.
#[derive(Clone, Default)]
pub struct ShellSlot(Rc<RefCell<Option<WeakEntity<Shell>>>>);

impl ShellSlot {
    pub fn fill(&self, harness: &ShellHarness) {
        *self.0.borrow_mut() = Some(harness.shell.downgrade());
    }

    /// Updates the shell. Meant for deferred callbacks: called inside the shell's own update
    /// it panics, as gpui does for an entity that is being updated. It panics too when the
    /// slot was not filled or the shell is gone.
    pub fn update<R>(
        &self,
        cx: &mut App,
        update: impl FnOnce(&mut Shell, &mut Context<Shell>) -> R,
    ) -> R {
        let shell = self
            .0
            .borrow()
            .clone()
            .expect("the slot is filled after the harness is built");
        shell.update(cx, update).expect("the shell is alive")
    }
}

/// A command that calls a method of the shell when it runs (S1-CG plan 4.3): `act` gets the
/// shell, the window and the shell's context. The shell runs a command after its own update
/// has ended, so this works only while that holds.
pub fn shell_command(
    id: &'static str,
    title: &'static str,
    slot: &ShellSlot,
    act: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) -> Command {
    let slot = slot.clone();
    Command::new(id, title, move |_, window, cx| {
        slot.update(cx, |shell, cx| act(shell, window, cx))
    })
}

/// A focusable view for registered panels and document tabs: a box that tracks its own
/// handle (a tab stop) and shows its label.
pub struct TestView {
    pub label: SharedString,
    pub focus: FocusHandle,
}

impl TestView {
    pub fn new(label: impl Into<SharedString>, cx: &mut App) -> Entity<TestView> {
        let label = label.into();
        cx.new(|cx| TestView {
            label,
            focus: focus_handle(0, cx),
        })
    }
}

impl Render for TestView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .size_full()
            .child(self.label.clone())
    }
}

impl Focusable for TestView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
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

/// The code spans of a cell, in order: "`ctrl-w`, `ctrl-f4`" gives `ctrl-w` and `ctrl-f4`.
/// A backtick without its partner opens no span.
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
