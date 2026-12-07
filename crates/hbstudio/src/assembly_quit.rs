//! The window close and the quit order (`hbstudio.md` 49.6 item 2): after the shell confirmed
//! the close, wait for the running writes, stop when an edit came meanwhile, write the UI
//! state and wait for its answer, then close the documents and the windows and quit. Every
//! wait ends on an event of the write itself; there is no timer.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use gpui::Context;
use hbs_shell::{WindowEvent, layout_to_text};
use hbs_text::Revision;
use hbs_workspace::{
    DocumentId, DocumentPlace, Documents, SESSION_TABS_MAX, SessionState, Stored, UiState,
    UiStateSaveFailure,
};

use super::{Assembly, AssemblyEvent, folder_root};
use crate::notices::NoticeLevel;
use crate::text::ui_state_save_failed_notice_in;

/// Where the quit order is.
pub(super) enum QuitStep {
    /// No confirmed close.
    Idle,
    /// A close was confirmed: waiting for the running writes. The revisions of the open
    /// documents at the confirmation tell an edit made meanwhile.
    Waiting(HashMap<DocumentId, Revision>),
    /// The UI state is being written; its answer goes on unless an edit came meanwhile. The
    /// revisions are those of `Waiting`.
    Writing(HashMap<DocumentId, Revision>),
    /// The quit ran.
    Done,
}

impl Assembly {
    /// What the shell reports about closing the window (48.6): a confirmed close starts the
    /// quit order.
    pub(super) fn window_event(&mut self, event: &WindowEvent, cx: &mut Context<Self>) {
        match event {
            WindowEvent::CloseConfirmed => self.begin_quit(cx),
            // `SafetyUnconfirmed`: the assembly gave the reason and made its notice in both
            // languages when it ended the bench close (`finish_bench_close`).
            WindowEvent::CloseRequested | WindowEvent::CloseCancelled { .. } => {}
        }
    }

    fn begin_quit(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.quit, QuitStep::Idle) {
            return;
        }
        let documents = self.models.documents.read(cx);
        let seen = documents
            .ids()
            .into_iter()
            .filter_map(|id| {
                documents
                    .snapshot(id)
                    .map(|snapshot| (id, snapshot.revision))
            })
            .collect();
        self.quit = QuitStep::Waiting(seen);
        self.close_chat(cx);
        self.check_quit(cx);
    }

    /// Goes on with the quit order when nothing is written any more (49.6 item 2.1): stops
    /// when a document has an edit it did not have at the confirmation (2.2), else writes the
    /// UI state (2.3), or, after a write of it failed, quits without writing (2.4). Called on
    /// every event of a document write and of the settings.
    pub(super) fn check_quit(&mut self, cx: &mut Context<Self>) {
        let QuitStep::Waiting(seen) = &self.quit else {
            return;
        };
        let documents = self.models.documents.read(cx);
        if matches!(
            self.models.assist.read(cx).conversation().phase,
            hbs_assist::Phase::Closing
        ) || documents.writes_running() > 0
            || !self.models.ui_state.read(cx).idle()
        {
            return;
        }
        let settings = self.models.settings.read(cx).snapshot();
        if settings
            .stored
            .iter()
            .any(|stored| matches!(stored, Stored::Writing))
        {
            return;
        }
        if edited_since(documents, seen) {
            // The window stays; the edit shows as `저장 안 됨`.
            self.quit = QuitStep::Idle;
            return;
        }
        if self.ui_state_failed {
            self.finish_quit(cx);
            return;
        }
        let seen = seen.clone();
        let state = self.ui_state_value(cx);
        self.quit = QuitStep::Writing(seen);
        self.models
            .ui_state
            .update(cx, |store, cx| store.save(state, cx));
    }

    /// `Saved` or `SaveRefused` (refused: already shown at the start): the quit goes on. An
    /// edit made while the UI state was written stops it as one made before the write does
    /// (49.6 item 2.2, FR-ALL-03); a save started meanwhile is waited for, and the UI state is
    /// written again after it.
    pub(super) fn ui_state_written(&mut self, cx: &mut Context<Self>) {
        if !self.models.ui_state.read(cx).idle() {
            return;
        }
        match std::mem::replace(&mut self.quit, QuitStep::Idle) {
            QuitStep::Writing(seen) => {
                let documents = self.models.documents.read(cx);
                if edited_since(documents, &seen) {
                    // The window stays; the edit shows as `저장 안 됨`.
                } else if documents.writes_running() > 0 {
                    self.quit = QuitStep::Waiting(seen);
                } else {
                    self.finish_quit(cx);
                }
            }
            waiting @ QuitStep::Waiting(_) => {
                self.quit = waiting;
                self.check_quit(cx);
            }
            other @ (QuitStep::Idle | QuitStep::Done) => self.quit = other,
        }
    }

    /// `SaveFailed`: the window stays and the failure is a notice with its second cause; the
    /// next confirmed close quits without writing (49.6 item 2.4).
    pub(super) fn ui_state_write_failed(
        &mut self,
        failure: &UiStateSaveFailure,
        cx: &mut Context<Self>,
    ) {
        let write = self.models.ui_state.read(cx).write_failure().cloned();
        self.translated_notice(
            NoticeLevel::Error,
            |lang| ui_state_save_failed_notice_in(lang, failure, write.as_ref()),
            cx,
        );
        if matches!(self.quit, QuitStep::Writing(_)) {
            self.quit = QuitStep::Idle;
            self.ui_state_failed = true;
        } else {
            self.check_quit(cx);
        }
    }

    /// Closes the documents, the settings window and the main window, emits `Quit` and quits.
    fn finish_quit(&mut self, cx: &mut Context<Self>) {
        self.quit = QuitStep::Done;
        self.abandon_engine(cx);
        let ids = self.models.documents.read(cx).ids();
        for id in ids {
            self.close_document(id, cx);
        }
        self.close_settings_window(cx);
        if let Some(handle) = self.main_window.take() {
            // `Err` when the window is gone already: there is nothing left to close.
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
        cx.emit(AssemblyEvent::Quit);
        cx.quit();
    }

    /// The UI state to keep (49.6 item 2.3, 49.10): the shell's layout text, the refused one,
    /// the recent folders and the session (the open folder, the document tabs' paths in strip
    /// order and the active one's, and the last choices of each project folder, 49.10.1).
    /// Never unsaved text, and never the path of a created document no save wrote: its file
    /// does not exist (FR-UXA-37).
    fn ui_state_value(&self, cx: &mut Context<Self>) -> UiState {
        let shell = self.shell.as_ref().map(|shell| shell.read(cx));
        let layout = shell.map(|shell| layout_to_text(&shell.state()));
        let tabs = shell.map(|shell| shell.tabs());
        let active = shell.and_then(|shell| shell.active_tab());
        let documents = self.models.documents.read(cx);
        let path_of = |tab| {
            self.document_of(tab)
                .filter(|id| documents.saved_text(*id).is_some())
                .and_then(|id| documents.snapshot(id))
                .map(|snapshot| Arc::clone(&snapshot.path))
        };
        let state = self.models.project.read(cx).state();
        // The last choices of each project folder (FX-AUTH, 49.10.1), kept with the session.
        let choices = self.models.context.read(cx).remembered().to_vec();
        // The open tabs with a file, in strip order, and the caret and scroll of each (package
        // UXR-WORK).
        let kept: Vec<(Arc<Path>, Option<DocumentPlace>)> = tabs
            .iter()
            .flat_map(|tabs| tabs.iter())
            .filter_map(|info| {
                let path = path_of(&info.id)?;
                let place = self
                    .source_view(&info.id)
                    .and_then(|view| view.read(cx).place(cx))
                    .map(|place| DocumentPlace {
                        path: Arc::clone(&path),
                        line: place.line,
                        column: place.column,
                        top_line: place.top_line,
                    });
                Some((path, place))
            })
            .take(SESSION_TABS_MAX)
            .collect();
        let session = folder_root(&state).map(|folder| SessionState {
            folder: Arc::clone(folder),
            open: kept.iter().map(|(path, _)| Arc::clone(path)).collect(),
            active: active.as_ref().and_then(path_of),
            choices,
            places: unique_places(kept.iter().filter_map(|(_, place)| place.clone())),
        });
        UiState {
            conversation_choices: Box::new(self.assist.choices.clone()),
            layout,
            layout_rejected: self.layout_rejected.clone(),
            recent_folders: self.recent_folders.clone(),
            session,
            expansions: self.kept_expansions(cx),
            columns: self.kept_columns(cx),
            breakpoints: self.kept_to_write(cx),
        }
    }
}

/// Whether a document has an edit it did not have when the close was confirmed: dirty at a
/// revision other than the one `seen` holds for it (49.6 item 2.2).
fn edited_since(documents: &Documents, seen: &HashMap<DocumentId, Revision>) -> bool {
    documents.ids().into_iter().any(|id| {
        documents
            .snapshot(id)
            .is_some_and(|snapshot| snapshot.dirty && seen.get(&id) != Some(&snapshot.revision))
    })
}

/// The places in their order, each path once (the first): a path open in two tabs keeps one
/// place, as the text keeps each path once.
fn unique_places(places: impl Iterator<Item = DocumentPlace>) -> Vec<DocumentPlace> {
    let mut seen = HashSet::new();
    places
        .filter(|place| seen.insert(Arc::clone(&place.path)))
        .collect()
}
