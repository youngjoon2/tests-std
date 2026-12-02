//! Windowless test means for the settings view, over the public API only (S2-CG plan 8.2):
//! a harness that opens one settings window over a `Settings` service whose app folders are
//! scratch folders, an event recorder, and readers for a section and a table of a
//! specification document. The module `tests` holds the tests of these means.
//!
//! Nothing here opens a native window or synthesizes OS input: the gpui test platform
//! carries every event. No gpui source is adapted here; the calls are gpui's public test API
//! (`TestAppContext`, `VisualTestContext`), used as `crates/hbs_shell/tests/support` uses it.
//!
//! Package S2-G6 uses these means and does not change them.

mod tests;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    Keystroke, Pixels, PlatformInput, Size, Subscription, TestAppContext, VisualTestContext,
    Window, px, size,
};
use hbs_testkit::scratch_dir;
use hbs_ui::{UiAppearance, UiStyle, install_text_input_keymap, metrics::FontSize};
use hbs_view_settings::{SettingsFrame, SettingsServices, SettingsView};
use hbs_workspace::{AppFolders, FolderError, SETTINGS_FILE, Settings, SettingsSnapshot};

/// The size of the settings window every harness opens.
pub const WINDOW: Size<Pixels> = size(px(900.), px(640.));

/// A new, empty folder under `target\testkit\` (TS-12) that holds the two app folders
/// `roaming` and `local`. [`SettingsHarness::finish`] removes it at the end of a test that
/// passed; a test that fails leaves it for diagnosis.
pub struct ScratchFolders {
    root: PathBuf,
    folders: AppFolders,
}

impl ScratchFolders {
    /// A new scratch folder with empty `roaming` and `local` folders in it.
    pub fn new() -> ScratchFolders {
        let root = scratch_dir("settings-view");
        let folder = |name: &str| {
            let path = root.join(name);
            if let Err(error) = fs::create_dir(&path) {
                panic!("creating {} failed: {error}", path.display());
            }
            Arc::from(path.as_path())
        };
        let folders = AppFolders {
            roaming: folder("roaming"),
            local: folder("local"),
        };
        ScratchFolders { root, folders }
    }

    /// The scratch folder that holds the app folders.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The app folders (`roaming` and `local` under [`ScratchFolders::root`]).
    pub fn folders(&self) -> &AppFolders {
        &self.folders
    }

    /// The settings file of the roaming folder (`SETTINGS_FILE`), whether it exists or not.
    pub fn settings_file(&self) -> PathBuf {
        self.folders.roaming.join(SETTINGS_FILE)
    }

    /// Writes `bytes` as the settings file, replacing what is there.
    pub fn write_settings(&self, bytes: &[u8]) {
        let path = self.settings_file();
        if let Err(error) = fs::write(&path, bytes) {
            panic!("writing {} failed: {error}", path.display());
        }
    }

    /// The bytes of the settings file, or `None` when there is no such file.
    pub fn settings_bytes(&self) -> Option<Vec<u8>> {
        match fs::read(self.settings_file()) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("reading the settings file failed: {error}"),
        }
    }

    /// Removes the folder with everything in it.
    pub fn finish(self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            panic!("removing {} failed: {error}", self.root.display());
        }
    }
}

/// One settings window with one settings view in it, over one `Settings` service.
pub struct SettingsHarness {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
    /// The view under test, the window's root.
    pub view: Entity<SettingsView>,
    /// The service the view reads and asks; built before the window, as the assembly does.
    pub settings: Entity<Settings>,
    /// The settings window's appearance.
    pub appearance: Entity<UiAppearance>,
    /// The app folders, when the service has them.
    pub scratch: Option<ScratchFolders>,
}

impl SettingsHarness {
    /// Scratch app folders; when `text` is given it is written as the settings file first.
    /// Then as the assembly does: the view's keymap and then the kit's protection, the
    /// service over the folders, a [`WINDOW`] with a view over the service, the window
    /// activated, focus on the view, one frame drawn with [`SettingsHarness::draw_now`]. No
    /// pending work has run yet: the frame shows the service before its first read ended
    /// (`hbs_workspace.md` 27.7 item 2: it reads on the background executor); call
    /// [`SettingsHarness::draw`] to let it end. Use one harness per test: the protection is
    /// installed once per application.
    pub fn new(cx: &mut TestAppContext, text: Option<&[u8]>) -> SettingsHarness {
        let scratch = ScratchFolders::new();
        if let Some(text) = text {
            scratch.write_settings(text);
        }
        let folders = Ok(scratch.folders().clone());
        Self::open(cx, folders, Some(scratch))
    }

    /// As [`SettingsHarness::new`], over a service whose app folders are not known.
    pub fn without_folders(cx: &mut TestAppContext, error: FolderError) -> SettingsHarness {
        Self::open(cx, Err(error), None)
    }

    fn open(
        cx: &mut TestAppContext,
        folders: Result<AppFolders, FolderError>,
        scratch: Option<ScratchFolders>,
    ) -> SettingsHarness {
        cx.update(|cx| {
            bind_settings_keys(cx);
            install_text_input_keymap(cx).unwrap();
        });
        let settings = cx.update(|cx| cx.new(|cx| Settings::new(folders, cx)));
        let services = SettingsServices {
            settings: settings.clone(),
        };
        let mut built = None;
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| {
                let mut appearance = UiAppearance::defaults(window, cx);
                appearance.set_language(hbs_ui::UiLanguage::Korean, cx);
                appearance
            });
            built = Some(appearance.clone());
            SettingsView::new(services, appearance, window, cx)
        });
        let view = window.root(cx).unwrap();
        let appearance = built.unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        // The test platform starts with no active window; focus events need an active one.
        cx.update(|window, _| window.activate_window());
        let mut harness = SettingsHarness {
            cx,
            view,
            settings,
            appearance,
            scratch,
        };
        let handle = harness.view_focus();
        harness.cx.update(|window, cx| window.focus(&handle, cx));
        harness.draw_now();
        harness
    }

    /// Runs pending work (background reads included), lays out and paints one frame, then
    /// runs the work the frame queued.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.draw_now();
        self.cx.run_until_parked();
    }

    /// Lays out and paints one frame without running pending work first or after: what is
    /// drawn is the state before any background work ends.
    pub fn draw_now(&mut self) {
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    /// Reads the view.
    pub fn read<R>(&mut self, read: impl FnOnce(&SettingsView, &App) -> R) -> R {
        let view = self.view.clone();
        self.cx.update(|_, cx| read(view.read(cx), cx))
    }

    /// Updates the view. Draws no frame.
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut SettingsView, &mut Window, &mut Context<SettingsView>) -> R,
    ) -> R {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.update(cx, |view, cx| update(view, window, cx)))
    }

    /// Updates the settings service (for example to `reload`). Draws no frame.
    pub fn update_settings<R>(
        &mut self,
        update: impl FnOnce(&mut Settings, &mut Context<Settings>) -> R,
    ) -> R {
        let settings = self.settings.clone();
        self.cx
            .update(|_, cx| settings.update(cx, |settings, cx| update(settings, cx)))
    }

    /// The view's frame record of the last render.
    pub fn frame(&mut self) -> SettingsFrame {
        self.read(|view, cx| view.frame(cx))
    }

    /// The service's current snapshot.
    pub fn snapshot(&mut self) -> Arc<SettingsSnapshot> {
        let settings = self.settings.clone();
        self.cx.update(|_, cx| settings.read(cx).snapshot())
    }

    /// The view's focus handle.
    pub fn view_focus(&mut self) -> FocusHandle {
        self.read(|view, cx| view.focus_handle(cx))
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

    /// Sets the UI and content font sizes (12 to 24) of the window and draws a frame.
    pub fn fonts(&mut self, ui: i32, content: i32) {
        let ui = FontSize::new(ui).unwrap();
        let content = FontSize::new(content).unwrap();
        let appearance = self.appearance.clone();
        self.cx.update(|_, cx| {
            appearance.update(cx, |appearance, cx| appearance.set_fonts(ui, content, cx))
        });
        self.draw();
    }

    /// The colours and dimensions in effect in the window.
    pub fn style(&mut self) -> UiStyle {
        let appearance = self.appearance.clone();
        self.cx.update(|_, cx| appearance.read(cx).snapshot())
    }

    /// The app folders; panics for a harness built without them.
    pub fn scratch(&self) -> &ScratchFolders {
        match &self.scratch {
            Some(scratch) => scratch,
            None => panic!("this harness has no app folders"),
        }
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

    /// Removes the scratch folders. Call it last in a test that passed.
    pub fn finish(self) {
        if let Some(scratch) = self.scratch {
            scratch.finish();
        }
    }
}

/// The events one entity emitted, in order. Events reach it when gpui flushes the effects of
/// an update, so they are there after the helper call that caused them.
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

/// The text of `document` from the heading line `heading` (written exactly, `#` marks
/// included) to the next heading of the same or a higher level. Panics when the heading is
/// missing, so a test that reads a section that moved fails.
pub fn section<'a>(document: &'a str, heading: &str) -> &'a str {
    let Some(start) = document
        .match_indices(heading)
        .map(|(at, _)| at)
        .find(|&at| {
            (at == 0 || document[..at].ends_with('\n'))
                && document[at + heading.len()..].starts_with(['\r', '\n'])
        })
    else {
        panic!("no heading line {heading:?}");
    };
    let level = heading.chars().take_while(|c| *c == '#').count();
    let body = &document[start + heading.len()..];
    let end = body
        .match_indices("\n#")
        .find(|(at, _)| {
            let marks = body[at + 1..].chars().take_while(|c| *c == '#').count();
            marks > 0 && marks <= level
        })
        .map_or(body.len(), |(at, _)| at);
    &body[..end]
}

/// A Markdown table of a specification document, as text cells.
#[derive(Debug, PartialEq, Eq)]
pub struct SpecTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// The first table after the heading line `heading` (written exactly) and before the next
/// heading. Cells are trimmed and `\|` becomes `|`; the delimiter row is checked and left out.
/// The error names what is missing, so a table that moved or changed its shape fails the
/// test that reads it.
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
    let header = cells(header);
    let delimiter = cells(delimiter);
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
            let row = cells(row);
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

/// The code spans of a cell, in order: "`escape`, `ctrl-w`" gives `escape` and `ctrl-w`. A
/// backtick without its partner opens no span.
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

/// The cells of one table line, trimmed, `\|` read as `|`.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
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
    cells
}

/// The text functions in Korean, the language of the hand-written tables and of the
/// document's table that the tests read. The crate has no default language: each place it
/// draws passes its window's (S7-LANG4), and these name theirs.
pub mod korean {
    use hbs_ui::UiLanguage::Korean;
    use hbs_view_settings::{FieldRefusal, ItemLine};
    use hbs_workspace::{
        FolderError, IoFailure, PathReason, PathUse, SettingFault, SettingKey, WriteRefusal,
    };

    pub fn unavailable(reason: &str) -> String {
        hbs_view_settings::unavailable_in(Korean, reason)
    }
    pub fn fault_text(fault: &SettingFault) -> String {
        hbs_view_settings::fault_text_in(Korean, fault)
    }
    pub fn invalid_text(raw: &str, fault: &SettingFault) -> String {
        hbs_view_settings::invalid_text_in(Korean, raw, fault)
    }
    pub fn refused_text(refusal: &FieldRefusal) -> String {
        hbs_view_settings::refused_text_in(Korean, refusal)
    }
    pub fn path_reason_text(reason: &PathReason) -> String {
        hbs_view_settings::path_reason_text_in(Korean, reason)
    }
    pub fn path_use_line(path: &PathUse) -> Option<ItemLine> {
        hbs_view_settings::path_use_line_in(Korean, path)
    }
    pub fn refusal_text(refusal: &WriteRefusal) -> String {
        hbs_view_settings::refusal_text_in(Korean, refusal)
    }
    pub fn not_stored_text(refusal: &WriteRefusal) -> String {
        hbs_view_settings::not_stored_text_in(Korean, refusal)
    }
    pub fn broken_text(position: Option<(u32, u32)>) -> String {
        hbs_view_settings::broken_text_in(Korean, position)
    }
    pub fn unreadable_text(failure: &IoFailure) -> String {
        hbs_view_settings::unreadable_text_in(Korean, failure)
    }
    pub fn too_large_text(size: u64, limit: u64) -> String {
        hbs_view_settings::too_large_text_in(Korean, size, limit)
    }
    pub fn no_folder_text(error: &FolderError) -> String {
        hbs_view_settings::no_folder_text_in(Korean, error)
    }
    pub fn invalid_banner_text(keys: &[SettingKey]) -> String {
        hbs_view_settings::invalid_banner_text_in(Korean, keys)
    }
}

/// Binds the rows of `SETTINGS_SEARCH_KEYMAP` in `SETTINGS_CONTEXT`, each built by the view's
/// `key_binding` as the assembly's apply function builds the default table (contract change
/// KEY-C).
pub fn bind_settings_keys(cx: &mut gpui::App) {
    let bindings: Vec<gpui::KeyBinding> = hbs_view_settings::SETTINGS_SEARCH_KEYMAP
        .iter()
        .map(|(key, action)| {
            hbs_view_settings::key_binding(
                action.id(),
                key,
                hbs_view_settings::SETTINGS_CONTEXT,
                cx,
            )
            .unwrap()
        })
        .collect();
    cx.bind_keys(bindings);
}
