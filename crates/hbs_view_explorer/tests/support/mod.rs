//! Windowless test means for the explorer, over the public API only (`hbs_view_explorer.md`
//! 49.12; S2-CG plan 8.2): a harness that opens one window with one explorer over real
//! `Documents`, `Project` and `Navigator` entities, a window with a bare kit tree for the row
//! source, an event recorder, a scratch folder with the invented project of contract 27, a
//! wide snapshot built without the disk, and readers for a section and a table of a
//! specification document. The module `tests` holds the tests of these means.
//!
//! Nothing here opens a native window or synthesizes OS input: the gpui test platform
//! carries every event. Package S2-G5 uses these means and does not change them.

mod tests;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Keystroke,
    Pixels, PlatformInput, Render, Size, Subscription, TestAppContext, VisualTestContext, Window,
    prelude::*, px, size,
};
use hbs_testkit::scratch_dir;
use hbs_ui::{
    UiAppearance, focus_scope, install_text_input_keymap,
    tree::{Tree, TreeFrame, TreeSource},
};
use hbs_view_explorer::{
    EXPLORER_NO_ROWS, ExplorerFrame, ExplorerServices, ExplorerView, create_explorer,
};
use hbs_workspace::fixtures::{PROJECT_EMPTY_FOLDERS, PROJECT_FILES};
use hbs_workspace::{
    Documents, EntryKind, Navigator, Project, ProjectEntry, ProjectError, ProjectSnapshot,
    ProjectState, ScanLimits, ScanState,
};

/// The size of the window every harness opens: a left panel's width and a tall height.
pub const WINDOW: Size<Pixels> = size(px(400.), px(600.));
/// The tab index the harness gives the explorer: the filter field takes it, the tree the next.
pub const TAB_INDEX: isize = 10;

/// The root view: the kit's focus scope around the explorer.
struct Host {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    view: Entity<ExplorerView>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("harness", &self.focus, style)
            .size_full()
            .child(self.view.clone())
    }
}

/// One window with one explorer in it, and the model entities it was built over.
pub struct ExplorerHarness {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
    /// The explorer under test.
    pub view: Entity<ExplorerView>,
    pub appearance: Entity<UiAppearance>,
    pub documents: Entity<Documents>,
    pub project: Entity<Project>,
    pub navigator: Entity<Navigator>,
}

impl ExplorerHarness {
    /// A harness whose project scans with `ScanLimits::PRODUCT`.
    pub fn new(cx: &mut TestAppContext) -> Self {
        Self::with_limits(cx, ScanLimits::PRODUCT)
    }

    /// Installs the kit's key protection (the caller duty of `hbs_ui.md` T058; the harness has
    /// no application keys), makes a `Documents`, a `Project` with `limits` and a `Navigator`,
    /// opens a [`WINDOW`] whose root holds the explorer `create_explorer` makes over them with
    /// [`TAB_INDEX`], activates the window and draws one frame. Nothing is focused. Use one
    /// harness per test: the protection is installed once per application.
    pub fn with_limits(cx: &mut TestAppContext, limits: ScanLimits) -> Self {
        cx.update(|cx| install_text_input_keymap(cx).unwrap());
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), limits, cx));
        let navigator = cx.new(Navigator::new);
        let services = ExplorerServices {
            project: project.clone(),
            navigator: navigator.clone(),
        };
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
            let view = create_explorer(services, appearance.clone(), TAB_INDEX, window, cx);
            Host {
                appearance,
                focus: cx.focus_handle(),
                view,
            }
        });
        let host = window.root(cx).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let (view, appearance) =
            cx.update(|_, cx| (host.read(cx).view.clone(), host.read(cx).appearance.clone()));
        view.update(&mut cx, |v, cx| v.show_folders(true, cx));
        // The test platform starts with no active window; focus events need an active one.
        cx.update(|window, _| window.activate_window());
        let mut harness = Self {
            cx,
            view,
            appearance,
            documents,
            project,
            navigator,
        };
        harness.draw();
        harness
    }

    /// Runs pending work (the background builds included), lays out and paints one frame,
    /// then runs the work the frame queued.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// The explorer's frame record now. Draws nothing.
    pub fn frame(&mut self) -> ExplorerFrame {
        let view = self.view.clone();
        self.cx.update(|_, cx| view.read(cx).frame(cx))
    }

    /// Updates the explorer, for example to call one of its methods. Draws no frame.
    pub fn update<R>(
        &mut self,
        update: impl FnOnce(&mut ExplorerView, &mut Window, &mut Context<ExplorerView>) -> R,
    ) -> R {
        let view = self.view.clone();
        self.cx
            .update(|window, cx| view.update(cx, |view, cx| update(view, window, cx)))
    }

    /// Gives the explorer `state` as if the project had reported it (`set_project_state`).
    /// Runs no pending work and draws no frame: a test that wants the built rows calls
    /// [`ExplorerHarness::draw`], and one that wants a build in flight does not.
    pub fn set_state(&mut self, state: ProjectState) {
        let state = Arc::new(state);
        self.update(|view, _, cx| view.set_project_state(state, cx));
    }

    /// Sets the filter text `text` (`set_tag_filter`). Runs no pending work, draws no frame.
    pub fn set_filter(&mut self, text: &str) {
        self.update(|view, _, cx| view.set_tag_filter(text, cx));
    }

    /// Asks the harness's project to open `root` (`Project::open_folder`), then runs pending
    /// work, so that a scan the project started has ended, and draws a frame. Returns the
    /// project's answer.
    pub fn open_folder(&mut self, root: &Path) -> Result<(), ProjectError> {
        let project = self.project.clone();
        let answer = self
            .cx
            .update(|_, cx| project.update(cx, |project, cx| project.open_folder(root, cx)));
        self.draw();
        answer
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
    /// listeners first, then the text of a key nobody took to the focused input handler (the
    /// filter field, when it has focus). Draws a frame.
    pub fn keys(&mut self, keystrokes: &str) {
        self.cx.simulate_keystrokes(keystrokes);
        self.draw();
    }

    /// The explorer's own focus handle: the tree's (`Focusable`).
    pub fn tree_focus(&mut self) -> FocusHandle {
        let view = self.view.clone();
        self.cx.update(|_, cx| view.focus_handle(cx))
    }

    /// The filter field's focus handle.
    pub fn filter_focus(&mut self) -> FocusHandle {
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.read(cx).filter_focus_handle(cx))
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

    /// Records every `E` that `entity` emits from now on, until the recorder is dropped: the
    /// navigator's `NavigatorEvent` and the explorer's `ExplorerEvent`, for example.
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

/// One window whose root is a bare kit tree, for a row source given straight to the tree.
pub struct TreeHarness {
    pub cx: VisualTestContext,
    pub tree: Entity<Tree>,
}

impl TreeHarness {
    /// A [`WINDOW`] whose root is a `Tree` with the explorer's empty label, drawn once.
    pub fn new(cx: &mut TestAppContext) -> Self {
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            Tree::new(EXPLORER_NO_ROWS, appearance, 0, cx)
        });
        let tree = window.root(cx).unwrap();
        let cx = VisualTestContext::from_window(window.into(), cx);
        let mut harness = Self { cx, tree };
        harness.draw();
        harness
    }

    /// Gives the tree `source` and draws a frame.
    pub fn set_source(&mut self, source: Rc<dyn TreeSource>) {
        let tree = self.tree.clone();
        self.cx
            .update(|_, cx| tree.update(cx, |tree, cx| tree.set_source(source, cx)));
        self.draw();
    }

    /// Runs pending work and paints one frame.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// The tree's record of its last paint.
    pub fn frame(&mut self) -> TreeFrame {
        let tree = self.tree.clone();
        self.cx.update(|_, cx| tree.read(cx).frame())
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

/// A new, empty folder under the worktree's `target\testkit\` (`hbs_testkit::scratch_dir`,
/// TS-12). [`Scratch::finish`] removes it at the end of a test that passed; a test that fails
/// leaves it for diagnosis.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    /// A new folder whose name starts with `prefix`.
    pub fn new(prefix: &str) -> Scratch {
        Scratch {
            root: scratch_dir(prefix),
        }
    }

    /// Writes `bytes` to the file at the relative `segments` under the folder, creating the
    /// folders before the last segment, and returns the file's absolute path.
    pub fn write(&self, segments: &[&str], bytes: &[u8]) -> PathBuf {
        let Some((file, folders)) = segments.split_last() else {
            panic!("Scratch::write needs at least a file name");
        };
        let folder = folders
            .iter()
            .fold(self.root.clone(), |path, segment| path.join(segment));
        if let Err(error) = fs::create_dir_all(&folder) {
            panic!("creating {} failed: {error}", folder.display());
        }
        let path = folder.join(file);
        if let Err(error) = fs::write(&path, bytes) {
            panic!("writing {} failed: {error}", path.display());
        }
        path
    }

    /// Creates the empty folder at the relative `segments` and returns its absolute path.
    pub fn folder(&self, segments: &[&str]) -> PathBuf {
        let path = segments
            .iter()
            .fold(self.root.clone(), |path, segment| path.join(segment));
        if let Err(error) = fs::create_dir_all(&path) {
            panic!("creating {} failed: {error}", path.display());
        }
        path
    }

    /// The folder itself.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Removes the folder with everything in it. Call it last in a test that passed.
    pub fn finish(self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            panic!("removing {} failed: {error}", self.root.display());
        }
    }
}

/// Writes `fixtures::PROJECT_FILES` (each relative path split at `/`) and creates
/// `fixtures::PROJECT_EMPTY_FOLDERS` in the scratch folder, whose root is then the project's
/// folder (contract 27, S2-CG plan 8.2). A scan of it gives the entries of
/// `fixtures::snapshot_small()`, and from `hbs_workspace` row a2 on its test index.
pub fn write_project(scratch: &Scratch) {
    for (path, bytes) in PROJECT_FILES {
        let segments: Vec<&str> = path.split('/').collect();
        scratch.write(&segments, bytes);
    }
    for folder in PROJECT_EMPTY_FOLDERS {
        let segments: Vec<&str> = folder.split('/').collect();
        scratch.folder(&segments);
    }
}

/// The invented root of [`wide_snapshot`]. Nothing opens or creates it.
pub const WIDE_ROOT: &str = r"C:\hbs-fixture\넓은 폴더";

/// A snapshot built with `ProjectSnapshot::new`, without the disk (S2-CG plan 8.2): `folders`
/// folders `d00000`, `d00001`, … at depth 0, each followed by its `files` files `f00000.hbt`,
/// `f00001.hbt`, … at depth 1, in the contract order. It has `folders * (files + 1)`
/// entries: 100 folders of 499 files give the 50 000 entries of `ScanLimits::PRODUCT`.
pub fn wide_snapshot(
    folders: usize,
    files: usize,
    generation: u64,
    scan: ScanState,
) -> Arc<ProjectSnapshot> {
    let mut entries = Vec::with_capacity(folders * (files + 1));
    for folder in 0..folders {
        let name = format!("d{folder:05}");
        entries.push(ProjectEntry {
            path: Arc::from(Path::new(&name)),
            depth: 0,
            kind: EntryKind::Folder,
            issue: None,
        });
        for file in 0..files {
            let path: PathBuf = [name.clone(), format!("f{file:05}.hbt")].iter().collect();
            entries.push(ProjectEntry {
                path: Arc::from(path),
                depth: 1,
                kind: EntryKind::File,
                issue: None,
            });
        }
    }
    Arc::new(
        ProjectSnapshot::new(Arc::from(Path::new(WIDE_ROOT)), generation, entries, scan).unwrap(),
    )
}

/// The text of the section that starts at the heading line `heading` (written exactly, `#`
/// marks included), up to the next heading of the same or a higher level. Panics naming the
/// heading when it is missing, so a section that moved fails the test that reads it. The
/// caller gives the document with `include_str!`, so the compiler records it as a source of
/// the test.
pub fn section<'a>(document: &'a str, heading: &str) -> &'a str {
    let level = heading.chars().take_while(|c| *c == '#').count();
    let mut offset = 0;
    let mut start = None;
    for line in document.split_inclusive('\n') {
        let text = line.trim_end();
        let hashes = text.chars().take_while(|c| *c == '#').count();
        let is_heading = hashes > 0 && text[hashes..].starts_with(' ');
        match start {
            None if text == heading => start = Some(offset),
            Some(begin) if is_heading && hashes <= level => return &document[begin..offset],
            _ => {}
        }
        offset += line.len();
    }
    match start {
        Some(begin) => &document[begin..],
        None => panic!("no heading {heading:?}"),
    }
}

/// The first Markdown table of `section(document, heading)`, as text cells: the header and
/// the rows, the delimiter row checked and left out. Cells are trimmed. Panics naming what is
/// missing.
pub fn spec_table(document: &str, heading: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let lines: Vec<&str> = section(document, heading)
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'))
        .collect();
    let [header, delimiter, rows @ ..] = lines.as_slice() else {
        panic!("no table under {heading:?}");
    };
    let header = cells(header);
    let delimiter = cells(delimiter);
    assert!(
        delimiter.len() == header.len()
            && delimiter
                .iter()
                .all(|cell| !cell.is_empty() && cell.chars().all(|c| c == '-' || c == ':')),
        "the table under {heading:?} has no delimiter row"
    );
    let rows = rows
        .iter()
        .map(|row| {
            let row = cells(row);
            assert_eq!(row.len(), header.len(), "a row under {heading:?}: {row:?}");
            row
        })
        .collect();
    (header, rows)
}

/// The code spans of a cell, in order, exactly as written between the backticks.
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

/// The cells of one table row: split at `|` outside code spans, trimmed.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut in_code = false;
    for c in inner.chars() {
        match c {
            '`' => {
                in_code = !in_code;
                cell.push(c);
            }
            '|' if !in_code => cells.push(std::mem::take(&mut cell).trim().to_owned()),
            _ => cell.push(c),
        }
    }
    cells.push(cell.trim().to_owned());
    cells
}
