//! Windowless test means for the assembly, over the public API only (S2-CG plan 8.2;
//! `hbstudio.md` 49.16): scratch app folders with the project of contract 27, the assembly
//! started in a test app, a driver for any window of it, an event recorder, and readers for a
//! section and a table of a specification document. The module `tests` holds the tests of
//! these means.
//!
//! Nothing here opens a native window or synthesizes OS input: the gpui test platform carries
//! every event. No gpui source is adapted here; the calls are gpui's public test API
//! (`TestAppContext`, `VisualTestContext`), used as `crates/hbs_shell/tests/support` uses it.
//!
//! A restart is a second application: a test that restarts takes two contexts
//! (`cx_a: &mut TestAppContext, cx_b: &mut TestAppContext`) and starts a second
//! [`AppHarness`] in `cx_b` over the same [`ScratchApp`] after the first one quit. The key
//! protection of the kit is installed once per application, so one application never starts
//! the assembly twice.
//!
//! Packages S2-G7 and S2-G10 use these means and do not change them.

pub mod engine;
pub mod lease;
pub mod pipe;
mod tests;

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyWindowHandle, App, Context, Entity, EventEmitter, FocusHandle, KeyDownEvent, Keystroke,
    PlatformInput, Subscription, TestAppContext, VisualTestContext, Window,
};
use hbs_testkit::scratch_dir;
use hbs_view_source::fixtures::scenario::{scenario_product_files, scenario_project_files};
use hbs_workspace::{
    AppFolders, PackPlaceInputs, SETTINGS_FILE, UI_STATE_FILE,
    fixtures::{PROJECT_EMPTY_FOLDERS, PROJECT_FILES},
};
use hbstudio::{AppInputs, Assembly, StartError, StatusFrame};

/// A new, empty folder under `target\testkit\` (TS-12) that holds the app folders `roaming`
/// and `local` and a folder `project`. [`ScratchApp::finish`] removes it at the end of a test
/// that passed (or leaves it with a note on stderr when it cannot); a test that fails leaves it
/// for diagnosis. Two harnesses of one test (a restart) share one scratch folder.
pub struct ScratchApp {
    root: PathBuf,
    folders: AppFolders,
    project: PathBuf,
    product: PathBuf,
}

impl ScratchApp {
    /// A new scratch folder named after `name` with the three empty folders in it.
    pub fn new(name: &str) -> ScratchApp {
        let root = scratch_dir(name);
        let folder = |name: &str| {
            let path = root.join(name);
            if let Err(error) = fs::create_dir(&path) {
                panic!("creating {} failed: {error}", path.display());
            }
            path
        };
        let folders = AppFolders {
            roaming: Arc::from(folder("roaming").as_path()),
            local: Arc::from(folder("local").as_path()),
        };
        let project = folder("project");
        // Made by the first file `write_scenario` writes into it.
        let product = root.join("packs");
        ScratchApp {
            root,
            folders,
            project,
            product,
        }
    }

    /// The scratch folder that holds the others.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The app folders (`roaming` and `local` under [`ScratchApp::root`]).
    pub fn folders(&self) -> &AppFolders {
        &self.folders
    }

    /// The inputs of a start over the app folders, without pack places: the assembly makes no
    /// registry supply and no analysis (`hbstudio.md` 49.20).
    pub fn inputs(&self) -> AppInputs {
        AppInputs::new(Ok(self.folders.clone()))
    }

    /// The inputs of a start over the app folders and the scratch product place
    /// ([`ScratchApp::product_place`]; contract row c2): the assembly makes the registry
    /// supply and the analysis. The place does not exist until [`ScratchApp::write_scenario`].
    pub fn inputs_with_packs(&self) -> AppInputs {
        self.inputs()
            .with_pack_places(PackPlaceInputs::new(Arc::from(self.product.as_path())))
    }

    /// The product pack place (`packs` under [`ScratchApp::root`]); there is no such folder
    /// until [`ScratchApp::write_scenario`].
    pub fn product_place(&self) -> &Path {
        &self.product
    }

    /// Writes the editor scenario of part 2 (contract row c2;
    /// `hbs_view_source::fixtures::scenario`, `hbs_view_source.md` 9.11): its project files
    /// into the project folder and the std pack into the product place.
    pub fn write_scenario(&self) {
        for file in scenario_project_files() {
            self.write(&self.project_path(file.path), file.bytes);
        }
        for file in scenario_product_files() {
            let mut path = self.product.clone();
            path.extend(file.path.split('/'));
            self.write(&path, file.bytes);
        }
    }

    /// The project files used by the joined DUT picker, registry and role-completion scenario.
    /// The pack is present in the project place, with the exact version named in the project.
    pub fn write_stage3_project(&self) {
        self.write_scenario();
        for (relative, text) in [
            (
                "hbstudio.toml",
                "schema = 1\n[pack]\nexample = '=1.0.0'\n[type]\n'example.marker' = 1\n",
            ),
            (
                ".hbstudio/packs/example/pack.toml",
                "id='example'\nversion='1.0.0'\nhost_api='^1'\nlicense='MIT'\nfiles=['pack.toml','marker.type.toml']\n[[type]]\nfile='marker.type.toml'\n",
            ),
            (
                ".hbstudio/packs/example/marker.type.toml",
                "type='example.marker@1'\nper_channel=false\nsafe='none'\n[verb.mark]\neffect='stimulate'\n[twin]\nstate={}\n[twin.verb.mark]\nset={}\n",
            ),
            (
                "duts/ecu_a.dut.toml",
                "schema=1\nname='ecu_a'\n[role.main]\ntype='supply'\n[role.marker]\ntype='example.marker'\n",
            ),
        ] {
            self.write(&self.project_path(relative), text.as_bytes());
        }
    }

    /// The project folder (`project` under [`ScratchApp::root`]); empty until
    /// [`ScratchApp::write_project`].
    pub fn project_root(&self) -> &Path {
        &self.project
    }

    /// Writes the project of contract 27 into the project folder: every file of
    /// `PROJECT_FILES` with its bytes and every folder of `PROJECT_EMPTY_FOLDERS`.
    pub fn write_project(&self) {
        for (relative, bytes) in PROJECT_FILES {
            self.write(&self.project_path(relative), bytes);
        }
        for relative in PROJECT_EMPTY_FOLDERS {
            let path = self.project_path(relative);
            if let Err(error) = fs::create_dir_all(&path) {
                panic!("creating {} failed: {error}", path.display());
            }
        }
    }

    /// The absolute path of `relative` (segments separated by `/`) in the project folder.
    pub fn project_path(&self, relative: &str) -> PathBuf {
        let mut path = self.project.clone();
        path.extend(relative.split('/'));
        path
    }

    /// The settings file of the roaming folder, whether it exists or not.
    pub fn settings_file(&self) -> PathBuf {
        self.folders.roaming.join(SETTINGS_FILE)
    }

    /// The UI-state file of the local folder, whether it exists or not.
    pub fn ui_state_file(&self) -> PathBuf {
        self.folders.local.join(UI_STATE_FILE)
    }

    /// Writes `bytes` to `path`, making its folders, replacing what is there.
    pub fn write(&self, path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            panic!("creating {} failed: {error}", parent.display());
        }
        if let Err(error) = fs::write(path, bytes) {
            panic!("writing {} failed: {error}", path.display());
        }
    }

    /// The bytes of `path`, or `None` when there is no such file.
    pub fn read(&self, path: &Path) -> Option<Vec<u8>> {
        match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("reading {} failed: {error}", path.display()),
        }
    }

    /// The names in the folder `path`, sorted; empty when there is no such folder.
    pub fn names(&self, path: &Path) -> Vec<String> {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
            Err(error) => panic!("listing {} failed: {error}", path.display()),
        };
        let mut names: Vec<String> = entries
            .map(|entry| match entry {
                Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                Err(error) => panic!("listing {} failed: {error}", path.display()),
            })
            .collect();
        names.sort();
        names
    }

    /// Removes the folder with everything in it. Call it last in a test that passed.
    ///
    /// A folder that cannot be removed (package FU-GB: a file in it still held, `os error 5` or
    /// `32`) is left where it is, under `target\testkit\`, and a line on the test's stderr names
    /// it with the cause ([`remove_or_leave`]). The test passed: its scratch folder is not what
    /// it checks, and `hbs_testkit::scratch_dir` steps past a folder that is left. There is no
    /// second try: nothing here waits for a holder to let go (no sleep, no retry).
    pub fn finish(self) {
        if let Some(note) = remove_or_leave(&self.root) {
            // The real stderr, not `eprintln!`: the test harness keeps what that prints of a
            // test that passed, and the folder left is to be seen.
            if let Err(error) = writeln!(std::io::stderr(), "{note}") {
                panic!("writing the note `{note}` to stderr failed: {error}");
            }
        }
    }
}

/// Removes the folder `root` with everything in it: `None` when it is gone, else the note that
/// it is left and why (the folder, maybe with part of its content, stays).
fn remove_or_leave(root: &Path) -> Option<String> {
    fs::remove_dir_all(root).err().map(|error| {
        format!(
            "hbstudio test support: the scratch folder {} is left: removing it failed: {error}",
            root.display()
        )
    })
}

/// The assembly of one run, started in one test application (`Assembly::start`, as the
/// executable starts it).
pub struct AppHarness {
    /// The test application, for any gpui call the helpers do not wrap.
    pub cx: TestAppContext,
    /// The assembly under test.
    pub assembly: Entity<Assembly>,
    /// The real engine's lease, once [`AppHarness::keep_lease`] took it (package LOAD-3).
    _lease: Option<lease::Lease>,
    /// The test clock's pulse, once [`AppHarness::pulse`] started it (package LOAD-3).
    _pulse: Option<gpui::Task<()>>,
}

impl AppHarness {
    /// Starts the assembly over `inputs` in the application of `cx`, as the executable does.
    /// No pending work has run yet: the UI-state read has not answered, so the main window is
    /// not open; call [`AppHarness::settle`] to let it open. The start's error is returned as
    /// it came.
    pub fn start(cx: &TestAppContext, inputs: AppInputs) -> Result<AppHarness, StartError> {
        let cx = cx.clone();
        let assembly = cx.update(|cx| Assembly::start(inputs, cx))?;
        Ok(AppHarness {
            cx,
            assembly,
            _lease: None,
            _pulse: None,
        })
    }

    /// From now on, every session the station opens sends its foreground heartbeat each half
    /// second of real time, for as long as the harness lives ([`lease::Lease`]): for a test whose
    /// real engine holds a run, under gpui's test clock (package LOAD-3).
    pub fn keep_lease(&mut self) {
        let lease = lease::Lease::keep(self);
        self._lease = Some(lease);
    }

    /// From now on, for as long as the harness lives, a timer of the test clock is always due
    /// within [`lease::PULSE`]: gpui's test executor, which parks while the test waits on a child
    /// process, returns from each park within that time, so a child that answers late (its start
    /// or its exit, outside a session that sends heartbeats) is not taken for a deadlock at the
    /// executor's 15 s park limit. The bound of such a wait is the supervisor's case limit
    /// (package LOAD-3).
    pub fn pulse(&mut self) {
        let executor = self.cx.executor();
        let ticks = executor.clone();
        self._pulse = Some(executor.spawn(async move {
            loop {
                ticks.timer(lease::PULSE).await;
            }
        }));
    }

    /// Runs all pending work, background reads and writes included.
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
    }

    /// Reads the assembly.
    pub fn read<R>(&self, read: impl FnOnce(&Assembly, &App) -> R) -> R {
        let assembly = self.assembly.clone();
        self.cx.read(|cx| read(assembly.read(cx), cx))
    }

    /// Updates the assembly, for example to call `open_folder`. Runs no pending work.
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut Assembly, &mut Context<Assembly>) -> R,
    ) -> R {
        let assembly = self.assembly.clone();
        self.cx
            .update(|cx| assembly.update(cx, |assembly, cx| update(assembly, cx)))
    }

    /// What the three status items hold now.
    pub fn status(&self) -> StatusFrame {
        self.read(|assembly, _| assembly.status())
    }

    /// A driver of the main window. Panics when the window is not open.
    pub fn main_window(&mut self) -> WindowDriver {
        match self.read(|assembly, _| assembly.main_window()) {
            Some(window) => WindowDriver::new(window, &self.cx),
            None => panic!("the main window is not open"),
        }
    }

    /// A driver of the settings window. Panics when the window is not open.
    pub fn settings_window(&mut self) -> WindowDriver {
        match self.read(|assembly, _| assembly.settings_window()) {
            Some(window) => WindowDriver::new(window, &self.cx),
            None => panic!("the settings window is not open"),
        }
    }

    /// Records every `E` that `entity` emits from now on, until the recorder is dropped.
    pub fn record<T, E>(&mut self, entity: &Entity<T>) -> Recorder<E>
    where
        T: EventEmitter<E>,
        E: Clone + 'static,
    {
        record(&mut self.cx, entity)
    }
}

/// One window of the test application: the main window, the settings window, or any window a
/// test opened.
pub struct WindowDriver {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
}

impl WindowDriver {
    /// A driver of `window`; activates it (the test platform starts with no active window and
    /// focus events need an active one) and draws no frame.
    pub fn new(window: AnyWindowHandle, cx: &TestAppContext) -> WindowDriver {
        let mut cx = VisualTestContext::from_window(window, cx);
        cx.update(|window, _| window.activate_window());
        WindowDriver { cx }
    }

    /// Runs pending work, lays out and paints one frame, then runs the work the frame queued.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.draw_now();
        self.cx.run_until_parked();
    }

    /// Lays out and paints one frame without running pending work first or after.
    pub fn draw_now(&mut self) {
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    /// Calls `update` with the window and the application. Draws no frame.
    pub fn update<R>(&mut self, update: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        self.cx.update(update)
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

    /// The close button or the system close as the platform sends it: asks the window's
    /// should-close callback and returns its answer, `false` when the window has none. The
    /// test platform does not close the window either way: the app closes it
    /// (`Window::remove_window`), as the shell's flow does (`hbs_shell.md` 48.17).
    pub fn simulate_close(&mut self) -> bool {
        self.cx.simulate_close()
    }
}

/// Records every `E` that `entity` emits from now on in the application of `cx`.
pub fn record<T, E>(cx: &mut TestAppContext, entity: &Entity<T>) -> Recorder<E>
where
    T: EventEmitter<E>,
    E: Clone + 'static,
{
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let subscription = cx.update(|cx| {
        cx.subscribe(entity, move |_, event: &E, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    Recorder {
        events,
        _subscription: subscription,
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

/// The first table in `text` (a section, or a whole document) whose header row starts with
/// the cells `header` (exactly). Cells are trimmed and `\|` becomes `|`; the delimiter row is
/// checked and left out. The error names what is missing, so a table that moved or changed
/// its shape fails the test that reads it.
pub fn spec_table(text: &str, header: &[&str]) -> Result<SpecTable, String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let start = lines
        .iter()
        .position(|line| {
            line.starts_with('|') && {
                let cells = cells(line);
                cells.len() >= header.len()
                    && cells.iter().zip(header).all(|(cell, want)| cell == want)
            }
        })
        .ok_or_else(|| format!("no table with the header {header:?}"))?;
    let table: Vec<&str> = lines[start..]
        .iter()
        .take_while(|line| line.starts_with('|'))
        .copied()
        .collect();
    let [head, delimiter, rows @ ..] = table.as_slice() else {
        return Err(format!("the table {header:?} has no delimiter row"));
    };
    let head = cells(head);
    let delimiter = cells(delimiter);
    let is_delimiter =
        |cell: &String| !cell.is_empty() && cell.chars().all(|c| c == '-' || c == ':');
    if delimiter.len() != head.len() || !delimiter.iter().all(is_delimiter) {
        return Err(format!(
            "the table {header:?} has no delimiter row: {delimiter:?}"
        ));
    }
    let rows = rows
        .iter()
        .map(|row| {
            let row = cells(row);
            if row.len() == head.len() {
                Ok(row)
            } else {
                Err(format!(
                    "a row of the table {header:?} has {} cells and the header {}: {row:?}",
                    row.len(),
                    head.len()
                ))
            }
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(SpecTable { header: head, rows })
}

/// The code spans of a text, in order: "`escape`, `ctrl-w`" gives `escape` and `ctrl-w`. A
/// backtick without its partner opens no span.
pub fn code_spans(text: &str) -> Vec<&str> {
    let parts: Vec<&str> = text.split('`').collect();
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

/// The assembly's text functions in Korean, the language of the hand-written expectations
/// of the tests that read them. None of them has a default language: the assembly passes its
/// window's (S7-LANG4), and these tests name theirs.
pub mod korean {
    use hbs_shell::ShellError;
    use hbs_ui::UiLanguage::Korean;
    use hbs_workspace::{
        CreateError, CreateFailure, DocumentSnapshot, FolderError, IoFailure, OpenError,
        ProjectError, SaveError, SettingsSnapshot, UiStateFault, UiStateLoad, UiStateSaveFailure,
    };
    use hbstudio::StatusLine;
    use std::fmt::Debug;
    use std::path::Path;

    const MODEL: hbs_workspace::Language = hbs_workspace::Language::Korean;

    pub fn changed_on_disk_message(title: &str) -> String {
        hbstudio::changed_on_disk_message_in(Korean, title)
    }
    pub fn open_failed_text(path: &Path, error: &OpenError) -> String {
        hbstudio::open_failed_text_in(Korean, path, error)
    }
    pub fn reload_failed_text(path: &Path, error: &OpenError) -> String {
        hbstudio::reload_failed_text_in(Korean, path, error)
    }
    pub fn create_failed_text(path: &Path, failure: &CreateFailure) -> String {
        hbstudio::create_failed_text_in(Korean, path, failure)
    }
    pub fn create_refused_text(path: &Path, error: &CreateError) -> String {
        hbstudio::create_refused_text_in(Korean, path, error)
    }
    pub fn save_error_text(error: &SaveError) -> String {
        hbstudio::save_error_text_in(Korean, error)
    }
    pub fn closed_save_failed_text(path: &Path, error: &SaveError) -> String {
        hbstudio::closed_save_failed_text_in(Korean, path, error)
    }
    pub fn folder_refused_text(path: &Path, error: &ProjectError) -> String {
        hbstudio::folder_refused_text_in(Korean, path, error)
    }
    pub fn folder_failed_text(path: &Path, failure: &IoFailure) -> String {
        hbstudio::folder_failed_text_in(Korean, path, failure)
    }
    pub fn app_folders_text(error: &FolderError) -> String {
        hbstudio::app_folders_text_in(Korean, error)
    }
    pub fn ui_state_fault_text(fault: &UiStateFault) -> String {
        hbstudio::ui_state_fault_text_in(Korean, fault)
    }
    pub fn ui_state_load_text(load: &UiStateLoad) -> Option<String> {
        hbstudio::ui_state_load_text_in(Korean, load)
    }
    pub fn ui_state_save_failed_text(failure: &UiStateSaveFailure) -> String {
        hbstudio::ui_state_save_failed_text_in(Korean, failure)
    }
    pub fn layout_rejected_text(cause: &str) -> String {
        hbstudio::layout_rejected_text_in(Korean, cause)
    }
    pub fn menu_refused_text(label: &str, error: &ShellError) -> String {
        hbstudio::menu_refused_text_in(Korean, label, error)
    }
    pub fn io_text(failure: &IoFailure) -> String {
        hbstudio::system_text_in(MODEL, failure)
    }
    pub fn open_error_text(error: &OpenError) -> String {
        hbstudio::open_error_text_in(MODEL, error)
    }
    pub fn save_cause_text(error: &SaveError) -> String {
        hbstudio::save_cause_text_in(MODEL, error)
    }
    pub fn unknown_text(value: &impl Debug) -> String {
        hbstudio::unknown_text_in(MODEL, value)
    }
    pub fn document_status(snapshot: Option<&DocumentSnapshot>) -> Vec<StatusLine> {
        hbstudio::document_status_in(Korean, snapshot)
    }
    pub fn settings_status(snapshot: &SettingsSnapshot) -> Option<StatusLine> {
        hbstudio::settings_status_in(Korean, snapshot)
    }
    pub fn more_text(more: usize) -> String {
        hbstudio::more_text_in(Korean, more)
    }
    pub fn quick_fix_title(kind: &str) -> &str {
        hbs_view_source::quick_fix_title_in(Korean, kind)
    }
}
