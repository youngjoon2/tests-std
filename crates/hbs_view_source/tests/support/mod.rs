//! Windowless test means of the source view, over the public API only (S2-CG plan 8.2;
//! `hbs_view_source.md` 8): a scratch folder, a window that holds one part, an event
//! recorder, and a harness that opens a document through the real documents service and
//! shows it in a `SourceView`.
//!
//! Nothing here opens a native window, reads the real clipboard or synthesizes OS input: the
//! gpui test platform carries every event. Files are written only under the worktree's
//! `target\testkit\` (`hbs_testkit::scratch_dir`, TS-12). Written by contract row c1;
//! contract row c2 added the input-method helpers ([`Harness::mark`], [`Harness::commit`],
//! [`Harness::unmark`], [`SourceHarness::widget`]) and the module `scenario`: the workspace
//! services of part 2 over the scratch files of the editor scenario, in a window with a source
//! view and the outline panel (`hbs_view_source.md` 9.11). The wave packages use these means
//! and do not change them. The module `tests` holds the tests of the means themselves.

pub mod scenario;
mod tests;

pub use scenario::ScenarioHarness;

use std::cell::RefCell;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, AppContext, ClipboardItem, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, Keystroke, Pixels, Size, Subscription, TestAppContext, VisualTestContext, Window,
    prelude::*, px, size,
};
use hbs_testkit::scratch_dir;
use hbs_text::{LineId, Patch};
use hbs_ui::editor::DocumentEditor;
use hbs_ui::{UiAppearance, focus_handle, focus_scope, install_text_input_keymap};
use hbs_view_source::fixtures::widget::editor_of;
use hbs_view_source::{SourceServices, SourceView, SourceViewFrame};
use hbs_workspace::fixtures::FILE_NAMES;
use hbs_workspace::{
    DocumentEvent, DocumentId, DocumentSnapshot, Documents, EditMerge, Navigator,
    SelectionSnapshot, ViewTag,
};

/// The size of the window every harness opens.
pub const WINDOW: Size<Pixels> = size(px(800.), px(600.));

/// A new, empty folder under `target\testkit\` (TS-12). [`Scratch::finish`] removes it at the
/// end of a test that passed; a test that fails leaves it for diagnosis.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    /// A new folder whose name starts with `prefix` (`hbs_testkit::scratch_dir` rules).
    pub fn new(prefix: &str) -> Scratch {
        Scratch {
            root: scratch_dir(prefix),
        }
    }

    /// The folder itself, an absolute path.
    pub fn root(&self) -> &Path {
        &self.root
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

    /// Removes the folder with everything in it. Call it last in a test that passed.
    pub fn finish(self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            panic!("removing {} failed: {error}", self.root.display());
        }
    }
}

/// The bytes of the file at `path`.
pub fn read_file(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// The root view: the kit's focus scope around the part, so that the part draws with the
/// kit's font and text colour as in the shell.
struct Host<V> {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    part: Entity<V>,
}

impl<V: Render> Render for Host<V> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("harness", &self.focus, style)
            .size_full()
            .child(self.part.clone())
    }
}

/// One window with one part in it.
pub struct Harness<V: 'static> {
    /// The window's test context, for any gpui call the helpers do not wrap.
    pub cx: VisualTestContext,
    /// The part under test, as the builder returned it.
    pub part: Entity<V>,
    /// The appearance the part was built with.
    pub appearance: Entity<UiAppearance>,
}

impl<V: Render> Harness<V> {
    /// Installs the kit's key protection (the caller duty of `hbs_ui.md` 46.13: after the
    /// application's bindings, before an editor is made; the harness binds no key of its
    /// own), opens a [`WINDOW`] whose root holds the part `build` returns, activates the
    /// window and draws one frame. Nothing is focused. Use one harness per test: the
    /// protection is installed once per application.
    pub fn new(
        cx: &mut TestAppContext,
        build: impl FnOnce(Entity<UiAppearance>, &mut Window, &mut App) -> Entity<V>,
    ) -> Self {
        if let Err(error) = cx.update(install_text_input_keymap) {
            panic!("installing the kit's key protection failed: {error}");
        }
        let window = cx.open_window(WINDOW, |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
            cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
            let part = build(appearance.clone(), window, cx);
            Host {
                appearance,
                focus: focus_handle(-1, cx),
                part,
            }
        });
        let host = match window.root(cx) {
            Ok(host) => host,
            Err(error) => panic!("the harness window has no root: {error}"),
        };
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let (part, appearance) = cx.update(|_, cx| {
            let host = host.read(cx);
            (host.part.clone(), host.appearance.clone())
        });
        // The test platform starts with no active window; focus events need an active one.
        cx.update(|window, _| window.activate_window());
        let mut harness = Harness {
            cx,
            part,
            appearance,
        };
        harness.draw();
        harness
    }
}

impl<V: 'static> Harness<V> {
    /// Runs pending work (foreground and background), lays out and paints one frame, then runs
    /// the work the frame queued.
    pub fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// Runs the pending foreground and background work and draws no frame: background work
    /// that a part started (a search, a file read) finishes and its result is applied.
    pub fn park(&mut self) {
        self.cx.run_until_parked();
    }

    /// Sends one keystroke as the platform does (bindings and key listeners first, then the
    /// text of a key nobody took to the focused input handler), and nothing else: no
    /// background work runs and no frame is drawn. A test sees here what the window shows
    /// before any background result arrives. Returns whether something took the key.
    pub fn press(&mut self, keystroke: &str) -> bool {
        let os = self.cx.update(|_, cx| cx.platform_info().os);
        let keystroke = match Keystroke::parse_with_os(keystroke, os) {
            Ok(keystroke) => keystroke,
            Err(error) => panic!("{keystroke:?} is not a keystroke: {error}"),
        };
        self.cx
            .update(|window, cx| window.dispatch_keystroke(keystroke, cx))
    }

    /// Sends keystrokes separated by spaces through gpui's test dispatch (each as
    /// [`Harness::press`]), runs the pending work and draws a frame.
    pub fn keys(&mut self, keystrokes: &str) {
        self.cx.simulate_keystrokes(keystrokes);
        self.draw();
    }

    /// Types `text`: each Unicode scalar is one keystroke of that character, sent as
    /// [`Harness::press`] sends it (its text reaches the focused input handler); then runs the
    /// pending work and draws a frame. No other key is sent (gpui's `simulate_input` also
    /// sends an empty keystroke before and after the text). A line break is the `enter` key,
    /// not text: use [`Harness::keys`].
    pub fn type_text(&mut self, text: &str) {
        let mut buffer = [0; 4];
        for scalar in text.chars() {
            self.press(scalar.encode_utf8(&mut buffer));
        }
        self.draw();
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

    /// Moves focus to `handle` and draws a frame.
    pub fn focus(&mut self, handle: &FocusHandle) {
        self.cx.update(|window, cx| window.focus(handle, cx));
        self.draw();
    }

    /// Whether `handle` itself has focus.
    pub fn is_focused(&mut self, handle: &FocusHandle) -> bool {
        self.cx.update(|window, _| handle.is_focused(window))
    }

    /// Writes `text` to the test platform's clipboard, as written (line breaks included).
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

    /// `replace_and_mark_text_in_range` on `target`: one composing step of an input method, as
    /// the kit's harness does it (contract row c2, S2-CG decisions 15). Ranges are UTF-16 code
    /// units, as the platform gives them. Draws no frame and runs no pending work: an input
    /// method may send several calls between two frames.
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
    /// nothing is composing. Draws no frame and runs no pending work.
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
    /// Draws no frame and runs no pending work.
    pub fn unmark<T: EntityInputHandler>(&mut self, target: &Entity<T>) {
        self.cx
            .update(|window, cx| target.update(cx, |target, cx| target.unmark_text(window, cx)));
    }

    /// Records every `E` that `entity` emits from now on, until the recorder is dropped.
    pub fn record<T, E>(&mut self, entity: &Entity<T>) -> Recorder<E>
    where
        T: EventEmitter<E>,
        E: Clone + 'static,
    {
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&events);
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

impl<V: Focusable> Harness<V> {
    /// Moves focus to the part's own focus handle and draws a frame.
    pub fn focus_part(&mut self) {
        let handle = self.read(|part, cx| part.focus_handle(cx));
        self.focus(&handle);
    }

    /// Whether the part's focus handle has focus.
    pub fn part_focused(&mut self) -> bool {
        let handle = self.read(|part, cx| part.focus_handle(cx));
        self.is_focused(&handle)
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
        self.events.take()
    }
}

/// A document opened through the real documents service and shown in a [`SourceView`] in
/// a harness window.
pub struct SourceHarness {
    /// The window with the view.
    pub ui: Harness<SourceView>,
    /// The documents service the view edits through.
    pub documents: Entity<Documents>,
    /// The navigator given to the view.
    pub navigator: Entity<Navigator>,
    /// The document the view shows.
    pub id: DocumentId,
    /// The document's file: `FILE_NAMES` (a Hangul folder, a file name with a space) under
    /// the scratch folder.
    pub path: PathBuf,
    scratch: Scratch,
}

impl SourceHarness {
    /// Writes `bytes` to a new scratch folder (name prefix `prefix`) at `FILE_NAMES`, opens
    /// the file with a new `Documents` and waits for its `Opened`, then builds a
    /// `SourceView` of it (tab index 0) in a harness window and draws. Nothing is focused:
    /// call `ui.focus_part()` before sending keys.
    pub fn open(cx: &mut TestAppContext, prefix: &str, bytes: &[u8]) -> SourceHarness {
        let scratch = Scratch::new(prefix);
        let path = scratch.write(&FILE_NAMES, bytes);
        let documents = cx.new(Documents::new);
        let navigator = cx.new(Navigator::new);
        let opened = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&opened);
        let subscription = cx.update(|cx| {
            cx.subscribe(&documents, move |_, event: &DocumentEvent, _| {
                sink.borrow_mut().push(event.clone())
            })
        });
        let request = match documents.update(cx, |documents, cx| documents.open(&path, cx)) {
            Ok(request) => request,
            Err(error) => panic!("opening {} was refused: {error:?}", path.display()),
        };
        cx.run_until_parked();
        drop(subscription);
        let id = opened.take().into_iter().find_map(|event| match event {
            DocumentEvent::Opened { request: r, id } if r == request => Some(id),
            DocumentEvent::OpenFailed {
                request: r, error, ..
            } if r == request => {
                panic!("opening {} failed: {error:?}", path.display())
            }
            _ => None,
        });
        let Some(id) = id else {
            panic!("opening {} gave no answer", path.display());
        };
        let services = SourceServices::new(documents.clone(), navigator.clone());
        let ui = Harness::new(cx, |appearance, window, cx| {
            cx.new(|cx| SourceView::new(services, id, appearance, 0, window, cx))
        });
        SourceHarness {
            ui,
            documents,
            navigator,
            id,
            path,
            scratch,
        }
    }

    /// The view's record of its last frame.
    pub fn frame(&mut self) -> SourceViewFrame {
        self.ui.read(|view, cx| view.frame(cx))
    }

    /// The view's widget, the target of the input-method helpers ([`Harness::mark`],
    /// [`Harness::commit`], [`Harness::unmark`]), through the test seam
    /// `hbs_view_source::fixtures::widget::editor_of` (contract row c2).
    pub fn widget(&mut self) -> Entity<DocumentEditor> {
        self.ui.read(|view, _| editor_of(view))
    }

    /// The service's current snapshot of the document.
    pub fn snapshot(&mut self) -> Arc<DocumentSnapshot> {
        let documents = self.documents.clone();
        let id = self.id;
        match self.ui.cx.update(|_, cx| documents.read(cx).snapshot(id)) {
            Some(snapshot) => snapshot,
            None => panic!("the documents service does not hold the document"),
        }
    }

    /// A selection from a second view of this document, published through the real navigator.
    pub fn select_from_other_view(&mut self, line: LineId) -> ViewTag {
        let document = self.id;
        let revision = self.snapshot().revision;
        let navigator = self.navigator.clone();
        self.ui.cx.update(|_, cx| {
            navigator.update(cx, |navigator, cx| {
                let by = navigator.new_tag();
                navigator.select(
                    SelectionSnapshot {
                        document,
                        revision,
                        line,
                        range: None,
                        by,
                    },
                    cx,
                );
                by
            })
        })
    }

    /// Calls the documents service, as another part of the app would.
    pub fn documents<R>(
        &mut self,
        update: impl FnOnce(&mut Documents, &mut Context<Documents>) -> R,
    ) -> R {
        let documents = self.documents.clone();
        self.ui.cx.update(|_, cx| documents.update(cx, update))
    }

    /// Edits the document from outside the view (a form edit, for example): `patches` on the
    /// current revision as a new history step. Returns the new snapshot; draws no frame.
    pub fn edit_outside(&mut self, patches: &[Patch]) -> Arc<DocumentSnapshot> {
        let id = self.id;
        let base = self.snapshot().revision;
        match self
            .documents(|documents, cx| documents.edit(id, base, patches, EditMerge::NewStep, cx))
        {
            Ok(snapshot) => snapshot,
            Err(error) => panic!("the edit from outside was refused: {error:?}"),
        }
    }

    /// Saves the document, waits for the answer and returns the bytes of the file. Panics
    /// unless the answer is `Saved` for the revision the save started with.
    pub fn save(&mut self) -> Vec<u8> {
        let id = self.id;
        let documents = self.documents.clone();
        let recorder = self.ui.record::<Documents, DocumentEvent>(&documents);
        let revision = match self.documents(|documents, cx| documents.save(id, cx)) {
            Ok(revision) => revision,
            Err(error) => panic!("the save was refused: {error:?}"),
        };
        self.ui.park();
        let answer = recorder.take().into_iter().find(|event| {
            matches!(
                event,
                DocumentEvent::Saved { id: i, .. } | DocumentEvent::SaveFailed { id: i, .. }
                    if *i == id
            )
        });
        match answer {
            Some(DocumentEvent::Saved { revision: r, .. }) if r == revision => {}
            other => panic!("the save of {revision:?} ended with {other:?}"),
        }
        read_file(&self.path)
    }

    /// The bytes of the document's file now.
    pub fn file_bytes(&self) -> Vec<u8> {
        read_file(&self.path)
    }

    /// Removes the scratch folder. Call it last in a test that passed.
    pub fn finish(self) {
        self.scratch.finish();
    }
}

/// The Korean text of the view's notices and errors and of the kit's editor errors, the
/// language of the hand-written expectations. None of them has a default language: the place
/// that shows one passes its window's (S7-LANG4).
pub trait InKorean {
    fn korean(&self) -> String;
}
impl InKorean for hbs_view_source::SourceNotice {
    fn korean(&self) -> String {
        self.text(hbs_ui::UiLanguage::Korean)
    }
}
impl InKorean for hbs_view_source::SourceViewError {
    fn korean(&self) -> String {
        self.text_in(hbs_ui::UiLanguage::Korean)
    }
}
impl InKorean for hbs_ui::editor::EditorError {
    fn korean(&self) -> String {
        self.message_in(hbs_ui::UiLanguage::Korean)
    }
}

/// The text functions of the strip, the tables and the outline in Korean, for the same reason.
pub mod korean {
    use hbs_catalog::PackState;
    use hbs_schema::Severity;
    use hbs_ui::UiLanguage::Korean;
    use hbs_ui::editor::{Mark, MenuItem};
    use hbs_view_source::{OutlineRow, StripItem};
    use hbs_workspace::{
        CheckLayer, CompletionItem, DocumentAnalysis, Finding, Freshness, ItemPack, LayerReason,
        OutlineEntry, PackNote,
    };
    use std::{path::Path, sync::Arc};

    pub fn completion_menu_item(item: &CompletionItem) -> MenuItem {
        hbs_view_source::completion_menu_item_in(Korean, item)
    }
    pub fn count_text(severity: Severity, count: usize) -> String {
        hbs_view_source::count_text_in(Korean, severity, count)
    }
    pub fn finding_mark(finding: &Finding) -> Mark {
        hbs_view_source::finding_mark_in(Korean, finding)
    }
    pub fn item_note(pack: &ItemPack) -> Option<String> {
        hbs_view_source::item_note_in(Korean, pack)
    }
    pub fn layer_name(layer: CheckLayer) -> &'static str {
        hbs_view_source::layer_name_in(Korean, layer)
    }
    pub fn layer_reason_text(reason: &LayerReason) -> String {
        hbs_view_source::layer_reason_text_in(Korean, reason)
    }
    pub fn outline_rows(outline: &[OutlineEntry]) -> Vec<OutlineRow> {
        hbs_view_source::outline_rows_in(Korean, outline)
    }
    pub fn pack_note_text(note: &PackNote) -> Option<String> {
        hbs_view_source::pack_note_text_in(Korean, note)
    }
    pub fn pack_state_word(state: PackState) -> Option<&'static str> {
        hbs_view_source::pack_state_word_in(Korean, state)
    }
    pub fn quick_fix_menu_item(kind: &str) -> MenuItem {
        hbs_view_source::quick_fix_menu_item_in(Korean, kind)
    }
    pub fn quick_fix_title(kind: &str) -> &str {
        hbs_view_source::quick_fix_title_in(Korean, kind)
    }
    pub fn severity_label(severity: Severity) -> &'static str {
        hbs_view_source::severity_label_in(Korean, severity)
    }
    pub fn stale_text(layer: CheckLayer) -> String {
        hbs_view_source::stale_text_in(Korean, layer)
    }
    pub fn strip_items(
        analysis: Option<&DocumentAnalysis>,
        freshness: [Freshness; 3],
        unsaved: &[Arc<Path>],
    ) -> Vec<StripItem> {
        hbs_view_source::strip_items_in(Korean, analysis, freshness, unsaved)
    }
    pub fn unavailable_text(layer: CheckLayer, reason: &LayerReason) -> String {
        hbs_view_source::unavailable_text_in(Korean, layer, reason)
    }
    pub fn unsaved_inputs_text(paths: &[Arc<Path>]) -> Option<String> {
        hbs_view_source::unsaved_inputs_text_in(Korean, paths)
    }
}
