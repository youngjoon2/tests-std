//! The case list of `hbstudio.md` 49.16 (S2-CG plan 1.2 wave 2, the assembly start;
//! package S2-G7), on the windowless test platform over scratch app folders and the project
//! of contract 27. The waits are `settle` (`run_until_parked`); where an order matters that
//! `run_until_parked` alone would not show, a case dispatches keys without settling and
//! records the events of several entities in one log.
//!
//! - `launch`: the window waits for the UI-state read only; the shell is drawn while the
//!   folder is scanned; start problems are notices in a window of the default layout.
//! - `documents`: the explorer's rows, a file row's `enter`, one tab per document, a file that
//!   does not open.
//! - `save`: typing, `ctrl-s`, the written bytes, a failed save, a save refused at once.
//! - `disk`: the changed-on-disk question and its answers.
//! - `close`: closing the window with unsaved tabs, the quit order.
//! - `paths`: the system path windows of `폴더 열기` and `새 문서`, answered by the test
//!   platform.
//! - `restart`: a second application over the same app folders.
//! - `status`: the three items, the document item following the active tab (the rules of the
//!   notice log are `surface/notices.rs`).
//! - `commands`: the registered commands, their reasons, the menu.
//! - `settings`: the settings window, `설정 파일 열기`, the look of the windows.
//!
//! Row c1's stage stub (the stage variant of `StartError`, `hbstudio.md` 49.17) is gone:
//! package S2-G7 removed it, and every case here starts the assembly for real (S2-CG
//! decisions 9).

mod close;
mod commands;
mod disk;
mod documents;
mod launch;
mod paths;
mod restart;
mod save;
mod settings;
mod status;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyWindowHandle, Entity, EntityInputHandler, Focusable, Keystroke, Subscription, TestAppContext,
};
use hbs_shell::{Shell, ShellOverlay, TabId, TabInfo};
use hbs_ui::picker::Picker;
use hbs_view_explorer::ExplorerFrame;
use hbs_view_source::SourceViewFrame;
use hbs_workspace::{DocumentEvent, DocumentId, DocumentSnapshot, NavTarget, UiStateEvent};
use hbstudio::{AssemblyEvent, NoticeLevel, StatusKind};

use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// Starts the assembly over the scratch app folders and lets the UI-state read answer: the
/// main window is open.
pub(crate) fn launch(cx: &TestAppContext, scratch: &ScratchApp) -> AppHarness {
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());
    h
}

/// The main window's handle.
pub(crate) fn main_handle(h: &AppHarness) -> AnyWindowHandle {
    h.read(|assembly, _| assembly.main_window()).unwrap()
}

/// The shell of the main window.
pub(crate) fn shell(h: &AppHarness) -> Entity<Shell> {
    h.read(|assembly, _| assembly.shell()).unwrap()
}

/// The open document tabs, in strip order.
pub(crate) fn tabs(h: &AppHarness) -> Vec<TabInfo> {
    let shell = shell(h);
    h.cx.read(|cx| shell.read(cx).tabs().to_vec())
}

/// The titles of the open document tabs and whether each is dirty.
pub(crate) fn titles(h: &AppHarness) -> Vec<(String, bool)> {
    tabs(h)
        .into_iter()
        .map(|tab| (tab.title.to_string(), tab.dirty))
        .collect()
}

/// The active document tab.
pub(crate) fn active_tab(h: &AppHarness) -> Option<TabId> {
    let shell = shell(h);
    h.cx.read(|cx| shell.read(cx).active_tab())
}

/// The title of the active document tab.
pub(crate) fn active_title(h: &AppHarness) -> Option<String> {
    let active = active_tab(h)?;
    tabs(h)
        .into_iter()
        .find(|tab| tab.id == active)
        .map(|tab| tab.title.to_string())
}

/// The kinds of the document item's lines.
pub(crate) fn document_kinds(h: &AppHarness) -> Vec<StatusKind> {
    h.status().document.iter().map(|line| line.kind).collect()
}

/// The shell's overlay.
pub(crate) fn overlay(h: &AppHarness) -> Option<ShellOverlay> {
    let shell = shell(h);
    h.cx.read(|cx| shell.read(cx).overlay())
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

/// The explorer's frame record.
pub(crate) fn explorer(h: &AppHarness) -> ExplorerFrame {
    h.read(|assembly, cx| assembly.explorer().unwrap().read(cx).frame(cx))
}

/// Switches to the folder listing for cases that check its rows or open a non-script file.
pub(crate) fn show_project_folders(h: &mut AppHarness) {
    let view = h.read(|assembly, _| assembly.explorer().unwrap());
    h.cx.update(|cx| view.update(cx, |view, cx| view.show_folders(true, cx)));
    h.settle();
}

/// Writes the project of contract 27, opens its folder and lets the scan end.
pub(crate) fn open_project(h: &mut AppHarness, scratch: &ScratchApp) {
    scratch.write_project();
    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    h.settle();
}

/// Opens `path` as `open_document` does and lets it answer; the id of its document.
pub(crate) fn open(h: &mut AppHarness, path: &Path) -> DocumentId {
    h.update(|assembly, cx| assembly.open_document(path, NavTarget::Start, cx));
    h.settle();
    document_at(h, path).unwrap()
}

/// The open document whose snapshot names `path`, as it was given.
pub(crate) fn document_at(h: &AppHarness, path: &Path) -> Option<DocumentId> {
    h.read(|assembly, cx| {
        let documents = assembly.models().documents().read(cx);
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| &*snapshot.path == path)
        })
    })
}

/// The current snapshot of the document `id`.
pub(crate) fn snapshot(h: &AppHarness, id: DocumentId) -> Arc<DocumentSnapshot> {
    h.read(|assembly, cx| assembly.models().documents().read(cx).snapshot(id))
        .unwrap()
}

/// The text of the document `id`.
pub(crate) fn text(h: &AppHarness, id: DocumentId) -> String {
    snapshot(h, id).text.as_str().to_owned()
}

/// The frame record of the view of the document `id`, through its tab.
pub(crate) fn view_frame(h: &AppHarness, id: DocumentId) -> SourceViewFrame {
    h.read(|assembly, cx| {
        let tab = assembly.tab_of(id).unwrap();
        assembly.source_view(&tab).unwrap().read(cx).frame(cx)
    })
}

/// Whether the view of the document `id` has focus in the main window.
pub(crate) fn view_focused(h: &mut AppHarness, main: &mut WindowDriver, id: DocumentId) -> bool {
    let view = h.read(|assembly, _| {
        let tab = assembly.tab_of(id).unwrap();
        assembly.source_view(&tab).unwrap()
    });
    let handle = main.update(|_, cx| view.focus_handle(cx));
    main.update(|window, cx| handle.contains_focused(window, cx))
}

/// Sends one keystroke to the main window and runs no pending work: background reads and
/// writes do not run, so the state between the key and their answers can be seen.
pub(crate) fn press(h: &mut AppHarness, keystroke: &'static str) {
    let window = main_handle(h);
    h.cx.dispatch_keystroke(window, Keystroke::parse(keystroke).unwrap());
}

/// Asks the shell to close the main window, as its close button does (the should-close
/// callback runs this flow, `hbs_shell.md` 48.6 item 1), and runs no pending work. For a close
/// that may quit at once: the test platform's `simulate_close` touches the window after the
/// callback, and a window the quit removed is gone by then.
pub(crate) fn request_close(h: &mut AppHarness) {
    let window = main_handle(h);
    let shell = shell(h);
    let requested = h.cx.update(|cx| {
        window.update(cx, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.request_close_window(window, cx))
        })
    });
    assert_eq!(requested.unwrap(), Ok(()));
}

/// Gives the query field of `picker` the text `text` through its input handler, as typed
/// text does, and draws.
pub(crate) fn type_query(main: &mut WindowDriver, picker: &Entity<Picker>, text: &str) {
    let input = main.update(|_, cx| picker.read(cx).input());
    main.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, text, window, cx)
        })
    });
    main.draw();
}

/// One log for the events of several entities, in the order they were delivered.
pub(crate) struct Log {
    entries: Rc<RefCell<Vec<String>>>,
    _subscriptions: Vec<Subscription>,
}

impl Log {
    /// Logs the assembly's `Quit` and `WindowFailed`, the UI state store's answers and the
    /// documents' saves.
    pub(crate) fn quit_order(h: &mut AppHarness) -> Log {
        let entries = Rc::new(RefCell::new(Vec::new()));
        let assembly = h.assembly.clone();
        let (documents, ui_state) = h.read(|assembly, _| {
            (
                assembly.models().documents().clone(),
                assembly.models().ui_state().clone(),
            )
        });
        let sinks = [entries.clone(), entries.clone(), entries.clone()];
        let [quit_sink, store_sink, save_sink] = sinks;
        let subscriptions = h.cx.update(|cx| {
            vec![
                cx.subscribe(&assembly, move |_, event: &AssemblyEvent, _| {
                    quit_sink.borrow_mut().push(match event {
                        AssemblyEvent::Quit => "quit".to_owned(),
                        AssemblyEvent::WindowFailed(error) => format!("window failed: {error:?}"),
                    })
                }),
                cx.subscribe(&ui_state, move |_, event: &UiStateEvent, _| {
                    store_sink.borrow_mut().push(match event {
                        UiStateEvent::Loaded(_) => "ui state loaded".to_owned(),
                        UiStateEvent::Saved => "ui state saved".to_owned(),
                        UiStateEvent::SaveFailed(_) => "ui state save failed".to_owned(),
                        UiStateEvent::SaveRefused => "ui state save refused".to_owned(),
                    })
                }),
                cx.subscribe(&documents, move |_, event: &DocumentEvent, _| match event {
                    DocumentEvent::Saved { .. } => save_sink.borrow_mut().push("saved".to_owned()),
                    DocumentEvent::SaveFailed { .. } => {
                        save_sink.borrow_mut().push("save failed".to_owned())
                    }
                    _ => {}
                }),
            ]
        });
        Log {
            entries,
            _subscriptions: subscriptions,
        }
    }

    /// The entries since the last call, oldest first.
    pub(crate) fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.entries.borrow_mut())
    }
}
