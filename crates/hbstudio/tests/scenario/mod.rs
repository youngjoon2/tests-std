//! The joined run of part 2 (`hbstudio.md` 49.26; S2-CG plan 1.2 wave 3, 10.2; package
//! S2-G10): the editor scenario of `hbs_view_source::fixtures::scenario` through the whole
//! assembly, started with the scenario's project and the std pack in a scratch product place
//! (`ScratchApp::write_scenario`, `inputs_with_packs`). The waits are `settle` and `draw`
//! (`run_until_parked`); where a step must see the window before a background result, it
//! dispatches keys without running pending work. No sleep.
//!
//! - `joined`: the two cases of `scenario_cases()`, step by step, through `open_document`, the
//!   tab's source view, the registered outline panel and the palette's commands.
//! - `window`: the main window opens on the UI-state answer, before the registry is ready.
//! - `commands`: the four commands of part 2, their titles, the union with `COMMANDS`, their
//!   reason without a document tab, and the assembly without the analysis.
//! - `panels`: `탐색` and `개요` on the left in that order; no `개요` without pack places.
//! - `notices`: the part-2 notices of the view and the outline panel's refusal, with their
//!   levels.
//!
//! The scenario covers the text layer and completion without a DUT profile (S2-CG decisions 29
//! items 2 and 4): the step that inserts a missing `uses` line moved to package S2-G11, and the
//! registry and bench layers of an app-level run are the stage-3 G contract's.

mod commands;
mod joined;
mod notices;
mod panels;
mod recorded_line;
mod window;

use std::sync::Arc;

use gpui::{AnyWindowHandle, ClipboardItem, Entity, EntityInputHandler, Focusable, Keystroke};
use hbs_shell::{LayoutState, Region, Shell, layout_to_text};
use hbs_text::{ByteRange, LineId, TextDocument};
use hbs_ui::editor::EditorMenu;
use hbs_ui::picker::Picker;
use hbs_view_source::fixtures::widget::editor_of;
use hbs_view_source::{OutlineFrame, OutlineView, SourceView, SourceViewFrame};
use hbs_workspace::{
    DocumentAnalysis, DocumentId, DocumentSnapshot, NavTarget, RegistryState, UiState,
    ui_state_to_text,
};
use hbstudio::NoticeLevel;

use crate::support::{AppHarness, ScratchApp};

/// The id of the panel `탐색` (`hbstudio.md` 49.19, S2-G7's reading 1), written by hand.
pub(crate) const EXPLORER_PANEL: &str = "hbstudio.panel.explorer";
/// The id of the panel `개요` (`hbstudio.md` 49.22 item 1), written by hand.
pub(crate) const OUTLINE_PANEL: &str = "hbstudio.panel.outline";

/// Writes a UI-state file whose layout is the shell's default with `left` as the left region's
/// active panel, as a run that showed that panel last leaves it.
pub(crate) fn write_left_panel(scratch: &ScratchApp, left: &str) {
    let mut layout = LayoutState::default();
    layout.regions[Region::Left.index()].active_panel = Some(left.to_owned());
    let state = UiState {
        conversation_choices: Default::default(),
        layout: Some(layout_to_text(&layout)),
        layout_rejected: None,
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    };
    let text = ui_state_to_text(&state).unwrap();
    scratch.write(&scratch.ui_state_file(), text.as_bytes());
}

/// Writes the scenario (and, with `left`, a layout that shows that panel on the left), starts
/// the assembly with the scratch product place, lets the window open, opens the project folder
/// and lets its scan and the registry settle.
pub(crate) fn start_scenario(
    cx: &gpui::TestAppContext,
    scratch: &ScratchApp,
    left: Option<&str>,
) -> AppHarness {
    scratch.write_scenario();
    if let Some(left) = left {
        write_left_panel(scratch, left);
    }
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());
    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    h.settle();
    h
}

/// Opens the project file `relative` with `target` as `open_document` does, lets it settle and
/// returns its document.
pub(crate) fn open(
    h: &mut AppHarness,
    scratch: &ScratchApp,
    relative: &str,
    target: NavTarget,
) -> DocumentId {
    let path = scratch.project_path(relative);
    h.update(|assembly, cx| assembly.open_document(&path, target, cx));
    h.settle();
    document_at(h, &path)
}

/// The open document whose snapshot names `path`.
pub(crate) fn document_at(h: &AppHarness, path: &std::path::Path) -> DocumentId {
    let found = h.read(|assembly, cx| {
        let documents = assembly.models().documents().read(cx);
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| &*snapshot.path == path)
        })
    });
    match found {
        Some(id) => id,
        None => panic!("{} is not open", path.display()),
    }
}

/// The main window's handle.
pub(crate) fn main_handle(h: &AppHarness) -> AnyWindowHandle {
    h.read(|assembly, _| assembly.main_window()).unwrap()
}

/// The shell of the main window.
pub(crate) fn shell(h: &AppHarness) -> Entity<Shell> {
    h.read(|assembly, _| assembly.shell()).unwrap()
}

/// The source view of the document `id`, through its tab (the one way to it, 49.15).
pub(crate) fn view(h: &AppHarness, id: DocumentId) -> Entity<SourceView> {
    h.read(|assembly, _| {
        let tab = assembly.tab_of(id).unwrap();
        assembly.source_view(&tab).unwrap()
    })
}

/// The frame record of the view of the document `id`.
pub(crate) fn frame(h: &AppHarness, id: DocumentId) -> SourceViewFrame {
    let view = view(h, id);
    h.cx.read(|cx| view.read(cx).frame(cx))
}

/// The text the view of the document `id` holds.
pub(crate) fn text(h: &AppHarness, id: DocumentId) -> Arc<TextDocument> {
    match frame(h, id).text() {
        Some(text) => Arc::clone(text),
        None => panic!("the view shows no text"),
    }
}

/// The current snapshot of the document `id`.
pub(crate) fn snapshot(h: &AppHarness, id: DocumentId) -> Arc<DocumentSnapshot> {
    h.read(|assembly, cx| assembly.models().documents().read(cx).snapshot(id))
        .unwrap()
}

/// The analysis of the document `id` the service published last.
pub(crate) fn analysis(h: &AppHarness, id: DocumentId) -> Option<Arc<DocumentAnalysis>> {
    h.read(|assembly, cx| assembly.models().analysis().unwrap().read(cx).snapshot(id))
}

/// The registry supply's state.
pub(crate) fn registry(h: &AppHarness) -> Arc<RegistryState> {
    h.read(|assembly, cx| assembly.models().registries().unwrap().read(cx).state())
}

/// The registered outline panel's view.
pub(crate) fn outline(h: &AppHarness) -> Entity<OutlineView> {
    match h.read(|assembly, _| assembly.outline()) {
        Some(outline) => outline,
        None => panic!("no outline panel"),
    }
}

/// The registered outline panel's frame record.
pub(crate) fn outline_frame(h: &AppHarness) -> OutlineFrame {
    let outline = outline(h);
    h.cx.read(|cx| outline.read(cx).frame(cx))
}

/// The notices of the log, oldest first, with their level.
pub(crate) fn notices(h: &AppHarness) -> Vec<(NoticeLevel, String)> {
    h.read(|assembly, _| {
        assembly
            .notices()
            .notices()
            .map(|(notice, _)| (notice.level, notice.text.to_string()))
            .collect()
    })
}

/// The menu the widget of the view of `id` shows.
pub(crate) fn menu(h: &AppHarness, id: DocumentId) -> Option<EditorMenu> {
    let view = view(h, id);
    h.cx.read(|cx| editor_of(view.read(cx)).read(cx).menu().cloned())
}

/// The labels of that menu; empty without one.
pub(crate) fn menu_labels(h: &AppHarness, id: DocumentId) -> Vec<String> {
    menu(h, id).map_or_else(Vec::new, |menu| {
        menu.items
            .iter()
            .map(|item| item.label.to_string())
            .collect()
    })
}

/// Puts the caret of the view of `id` at `offset` (`reveal` of an empty range), in the main
/// window, running no pending work.
pub(crate) fn caret_at(h: &mut AppHarness, id: DocumentId, offset: usize) {
    let view = view(h, id);
    let target = NavTarget::Range {
        range: ByteRange {
            start: offset,
            end: offset,
        },
        revision: None,
    };
    let window = main_handle(h);
    let revealed = h.cx.update(|cx| {
        window.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.reveal(&target, window, cx))
        })
    });
    assert_eq!(revealed.unwrap(), Ok(()));
}

/// Where the caret of the view of `id` is.
pub(crate) fn caret(h: &AppHarness, id: DocumentId) -> usize {
    frame(h, id).selection().head
}

/// Moves focus to the view of `id` and draws.
pub(crate) fn focus_view(h: &mut AppHarness, id: DocumentId) {
    let view = view(h, id);
    let mut main = h.main_window();
    let handle = main.update(|_, cx| view.focus_handle(cx));
    main.focus(&handle);
}

/// Sends one keystroke to the main window as the platform does (bindings first, then the text
/// of a key nobody took to the focused input handler) and runs no pending work.
pub(crate) fn press(h: &mut AppHarness, keystroke: &str) {
    let window = main_handle(h);
    let os = h.cx.update(|cx| cx.platform_info().os);
    let parsed = match Keystroke::parse_with_os(keystroke, os) {
        Ok(parsed) => parsed,
        Err(error) => panic!("{keystroke:?} is not a keystroke: {error}"),
    };
    h.cx.dispatch_keystroke(window, parsed);
}

/// Types `typed` one Unicode scalar at a time, each as one keystroke, running no pending work.
pub(crate) fn type_scalars(h: &mut AppHarness, typed: &str) {
    let mut buffer = [0; 4];
    for scalar in typed.chars() {
        press(h, scalar.encode_utf8(&mut buffer));
    }
}

/// Puts `text` on the test platform's clipboard.
pub(crate) fn set_clipboard(h: &AppHarness, text: &str) {
    h.cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
}

/// Opens the palette, types `title` into its query field as typed text does, and draws: the
/// palette lists the commands that match, the best first. Returns the palette's picker.
pub(crate) fn palette_query(h: &mut AppHarness, title: &str) -> Entity<Picker> {
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-shift-p");
    let shell = shell(h);
    let picker = main.update(|_, cx| shell.read(cx).palette().unwrap());
    let input = main.update(|_, cx| picker.read(cx).input());
    main.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, title, window, cx)
        })
    });
    main.draw();
    picker
}

/// Runs the palette's command `title` as a user does: the palette, the title, `enter`. The
/// `enter` runs no pending work, so a step can see the window before a background result.
pub(crate) fn run_title(h: &mut AppHarness, title: &str) {
    palette_query(h, title);
    press(h, "enter");
}

/// The 1-based line `number` of `text`.
fn line(text: &TextDocument, number: usize) -> &hbs_text::Line {
    match text.lines().get(number.wrapping_sub(1)) {
        Some(line) => line,
        None => panic!("the text has no line {number}"),
    }
}

/// The id of the 1-based line `number` of `text`.
pub(crate) fn line_id(text: &TextDocument, number: usize) -> LineId {
    line(text, number).id
}

/// Where the content of the 1-based line `number` of `text` starts.
pub(crate) fn line_start(text: &TextDocument, number: usize) -> usize {
    line(text, number).content.start
}

/// Where the content of the 1-based line `number` of `text` ends.
pub(crate) fn line_end(text: &TextDocument, number: usize) -> usize {
    line(text, number).content.end
}

/// The content of the 1-based line `number` of `text`.
pub(crate) fn line_text(text: &TextDocument, number: usize) -> &str {
    match text.text(line(text, number).content) {
        Some(content) => content,
        None => panic!("line {number} has no readable content"),
    }
}

/// The 1-based number of the line `id` of `text`.
pub(crate) fn line_number(text: &TextDocument, id: LineId) -> usize {
    match text.line(id) {
        Some(line) => line.number,
        None => panic!("the text has no line {id:?}"),
    }
}

/// The 1-based number of the line that holds the byte `offset` of `text`.
pub(crate) fn line_of(text: &TextDocument, offset: usize) -> usize {
    match text
        .lines()
        .iter()
        .find(|line| line.range.start <= offset && offset < line.range.end)
    {
        Some(line) => line.number,
        None => panic!("no line of the text holds byte {offset}"),
    }
}
