//! The UI state the app keeps between starts (contract 27 row a; S2-CG plan 4.2 "UI state",
//! 4.3 items 35 and 36, OD-18): the shell's layout text, the recent folders and the session.
//! Version 2 (package UXR-WORK, ADR 0071 decision 5) adds each open document's caret and
//! scroll, the explorer's expanded rows of each folder and the panels' column widths; a file of
//! another version, version 1 among them, is refused and kept aside as any refused file.
//! Version 3 (package UXR-W3M, ADR 0072 decision 2) adds the kept breakpoints of each project
//! folder; a version-2 file is refused and kept aside the same way.
//! One JSON file with a `version` member, decoded into typed structs that refuse unknown and
//! repeated members (plan 9, check 9).
//!
//! The store reads the file once at the start on the background executor and writes one state
//! at a time with the temporary-file and replace steps of a document save
//! (`hbs_workspace.md` 27.8), making the local `hbstudio` folder first when it is not there
//! (27.27). From contract 27 row a2 it also keeps the second causes the answers have no room
//! for (27.22, ER-4): why a refused file could not be moved aside, and the step and the
//! leftover temporary file of a failed write.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::disk::{self, io_failure};
use crate::{
    AppFolders, FolderError, IoFailure, Leftover, PROJECT_CHOICES_MAX, ProjectChoices, SaveStep,
    Target,
};

/// The name of the UI state file in the local folder (OD-16).
pub const UI_STATE_FILE: &str = "ui-state.json";
/// The largest UI state file that is read, in bytes ([ours]).
pub const UI_STATE_MAX_BYTES: usize = 1 << 20;
/// The version of the text; the `version` member holds it (2 from package UXR-WORK, 3 from
/// package UXR-W3M).
pub const UI_STATE_VERSION: u32 = 3;
/// The most recent folders kept ([ours]).
pub const RECENT_FOLDERS_MAX: usize = 10;
/// The most open documents a session keeps ([ours]).
pub const SESSION_TABS_MAX: usize = 64;
/// The most folders whose explorer expansion is kept ([ours], package UXR-WORK): as many as
/// the recent folders.
pub const EXPANSION_FOLDERS_MAX: usize = RECENT_FOLDERS_MAX;
/// The most expanded rows kept for one folder ([ours], package UXR-WORK); the explorer keeps
/// the first ones and the rest stay collapsed.
pub const EXPANDED_ROWS_MAX: usize = 512;
/// The greatest column width kept, in DIP at the default UI size ([ours], package UXR-WORK).
pub const COLUMN_WIDTH_MAX: u32 = 65_536;
/// The most project folders whose breakpoints are kept ([ours], package UXR-W3M).
pub const BREAKPOINT_FOLDERS_MAX: usize = 4;
/// The most breakpoints kept for one folder, over its files ([ours], package UXR-W3M).
pub const FOLDER_BREAKPOINTS_MAX: usize = 128;
/// The longest line text a kept breakpoint holds, in bytes ([ours], package UXR-W3M). With the
/// two bounds above the breakpoints stay well inside `UI_STATE_MAX_BYTES`.
pub const BREAKPOINT_TEXT_MAX: usize = 256;

/// The kept breakpoints of one project folder (package UXR-W3M, `ux.md` 7.2): its files by
/// their path inside the folder, each once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderBreakpoints {
    pub folder: Arc<Path>,
    pub files: Vec<FileBreakpoints>,
}

/// The kept breakpoints of one file: its path inside the folder (relative, written with `/`)
/// and its breakpoints in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileBreakpoints {
    pub path: Arc<Path>,
    pub breakpoints: Vec<crate::KeptBreakpoint>,
}

/// Where the caret and the scroll of an open document were at the last save (package UXR-WORK,
/// `ux.md` 2.1.1 「캐럿과 스크롤의 복원」): lines and the column from 1, the column in Unicode
/// scalars. Restored only when the text still has that place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentPlace {
    pub path: Arc<Path>,
    pub line: u32,
    pub column: u32,
    /// The first line the view showed.
    pub top_line: u32,
}

/// The expanded rows of the explorer for one folder (package UXR-WORK, `ux.md` 2.1.3 「펼침의
/// 저장」): the rows as the explorer names them, opaque here, at most `EXPANDED_ROWS_MAX`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeExpansion {
    pub folder: Arc<Path>,
    pub rows: Vec<String>,
}

/// The widths the person dragged a panel's columns to, in whole DIP at the default UI size, as
/// the panels' own column widths are given (package UXR-WORK, `ux.md` 1): `None` for a column
/// that keeps its first width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColumnWidths {
    /// The results panel's history column.
    pub results_history: Option<u32>,
    /// The run and debug panel's summary column.
    pub run_summary: Option<u32>,
}

/// The open folder and its document tabs at the last save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionState {
    pub folder: Arc<Path>,
    /// The paths of the open documents in tab order, at most `SESSION_TABS_MAX`.
    pub open: Vec<Arc<Path>>,
    /// The active document's path, if a document tab was active.
    pub active: Option<Arc<Path>>,
    /// The last DUT profile, bench file and target of each project folder, the session's
    /// folder among them (FX-AUTH, FR-UXA-50; 27.8.1): most recent first, each folder once, at
    /// most `PROJECT_CHOICES_MAX`. The member is written only when the list is not empty, and a
    /// text without it reads as an empty list.
    pub choices: Vec<ProjectChoices>,
    /// The caret and the scroll of the open documents (package UXR-WORK), each path once, at
    /// most `SESSION_TABS_MAX`.
    pub places: Vec<DocumentPlace>,
}

/// Last acknowledged ACP choices for a provider. Identifiers and values are opaque peer text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgentChoices {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<(String, String)>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConversationChoices {
    #[serde(skip_serializing_if = "is_default")]
    pub claude: AgentChoices,
    #[serde(skip_serializing_if = "is_default")]
    pub codex: AgentChoices,
    #[serde(skip_serializing_if = "is_default")]
    pub copilot: AgentChoices,
}
fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    v == &T::default()
}
/// What the app keeps between starts. Never unsaved text ([ux 2.1.1]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiState {
    pub conversation_choices: Box<ConversationChoices>,
    /// The shell's layout text (`hbs_shell::layout_to_text`), opaque here.
    pub layout: Option<String>,
    /// A layout text the shell refused at the start, kept unchanged and written back with
    /// every save (S2-CG plan 4.3 item 36).
    pub layout_rejected: Option<String>,
    /// Most recent first, at most `RECENT_FOLDERS_MAX`, each folder once.
    pub recent_folders: Vec<Arc<Path>>,
    pub session: Option<SessionState>,
    /// The explorer's expanded rows of each folder, most recent first, each folder once, at
    /// most `EXPANSION_FOLDERS_MAX` (package UXR-WORK).
    pub expansions: Vec<TreeExpansion>,
    /// The panels' column widths (package UXR-WORK).
    pub columns: ColumnWidths,
    /// The kept breakpoints of each project folder, most recent first, each folder once, at
    /// most `BREAKPOINT_FOLDERS_MAX` (package UXR-W3M).
    pub breakpoints: Vec<FolderBreakpoints>,
}

/// Why a UI state text was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateFault {
    /// The text holds `size` bytes, more than `limit` (`UI_STATE_MAX_BYTES`).
    TooLarge { size: u64, limit: u64 },
    /// The `version` member is not the number `UI_STATE_VERSION`; `found` is its value as JSON
    /// text.
    Version { found: Arc<str> },
    /// Not one JSON object of the version-3 shape: not JSON or not UTF-8, a missing, repeated
    /// or unknown member at any level, a member of the wrong type, more folders, tabs, places,
    /// expansions or rows than the bounds, a recent folder, a place's path or an expansion's
    /// folder listed twice, a line or column of 0, a column width that is not a whole number
    /// from 1 up to `COLUMN_WIDTH_MAX`; kept breakpoints over their bounds, a breakpoint folder
    /// or a file of one folder listed twice, a file path that is not relative
    /// (`hbs_workspace.md` 「꾸러미 UXR-W3M」), a line text over `BREAKPOINT_TEXT_MAX` bytes or
    /// with a line break. `line` and `column` are where decoding stopped, as `serde_json` counts them (line from 1, column in bytes from 1).
    Malformed { line: usize, column: usize },
}

/// Why a `UiState` has no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateTextError {
    /// A path that is not Unicode text cannot be a JSON string; this is the first such path.
    PathNotUnicode(Arc<Path>),
}

/// What `UiStateStore::load` found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateLoad {
    /// The app folders are not known.
    NoFolder(FolderError),
    /// The local folder holds no UI state file.
    Missing,
    /// Boxed since version 3 (package UXR-W3M): the state outgrew the other answers.
    Loaded(Box<UiState>),
    /// The file was not taken. It was renamed to `ui-state.rejected-<n>.json` beside it
    /// (`kept_as`), or stayed where it was when the rename failed (`None`).
    Rejected {
        kept_as: Option<Arc<Path>>,
        reason: UiStateFault,
    },
    /// The file is there and could not be read.
    Unreadable(IoFailure),
}

/// Why a UI state write failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateSaveFailure {
    /// A file operation failed: the failure of the step that failed. The step and a temporary
    /// file left behind are `UiStateStore::write_failure` (ER-4, contract 27 row a2).
    Io(IoFailure),
    /// The state has no text (`ui_state_to_text`); nothing was written.
    Text(UiStateTextError),
}

/// A UI state write whose temporary-file and replace steps failed, in full (contract 27 row
/// a2, `hbs_workspace.md` 27.22): the step, the system's answer (the `IoFailure` of
/// `UiStateSaveFailure::Io`), and the temporary file that could not be removed with the cause
/// of that second failure (`None` when it was removed or never made), as a document save
/// reports them (`SaveError::Io`, 3.7 item 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiStateWriteFailure {
    pub step: SaveStep,
    pub failure: IoFailure,
    pub leftover: Option<Leftover>,
}

/// What the UI state store reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateEvent {
    /// The answer to `load`.
    Loaded(Arc<UiStateLoad>),
    /// A write ended and the file holds that state.
    Saved,
    /// A write failed; the file is as it was.
    SaveFailed(UiStateSaveFailure),
    /// Nothing is written in this process (after `NoFolder`, `Unreadable` and `Rejected`
    /// without `kept_as`): the file that is there stays.
    SaveRefused,
}

/// The UI state file of the app, as a gpui entity. It never calls `notify`.
pub struct UiStateStore {
    /// The UI state file in the local folder, or why the folders are not known.
    file: Result<PathBuf, FolderError>,
    /// The answer of the one read, once it came.
    answer: Option<Arc<UiStateLoad>>,
    /// The `load` calls that wait for that answer; more than zero while the read runs.
    loads: usize,
    /// Nothing is written in this process: the answer was `NoFolder`, `Unreadable` or
    /// `Rejected` without `kept_as` (27.8 item 5).
    refused: bool,
    /// A write runs.
    writing: bool,
    /// The newest state given while a write ran or before the answer came: written next.
    waiting: Option<UiState>,
    /// Why the file the load refused could not be moved aside (row a2).
    kept_aside_failure: Option<IoFailure>,
    /// The newest finished write, when it failed at a file operation (row a2).
    write_failure: Option<UiStateWriteFailure>,
}

impl EventEmitter<UiStateEvent> for UiStateStore {}

impl UiStateStore {
    /// A store over `folders`. It reads nothing until `load`.
    pub fn new(folders: Result<AppFolders, FolderError>, _cx: &mut Context<Self>) -> Self {
        UiStateStore {
            file: folders.map(|folders| folders.local.join(UI_STATE_FILE)),
            answer: None,
            loads: 0,
            refused: false,
            writing: false,
            waiting: None,
            kept_aside_failure: None,
            write_failure: None,
        }
    }

    /// Reads the file on the background executor and answers `UiStateEvent::Loaded` (27.8
    /// item 4). Called once at the start. The file is read once per store: a later call gets
    /// the same answer, when it has come.
    pub fn load(&mut self, cx: &mut Context<Self>) {
        if let Some(answer) = &self.answer {
            cx.emit(UiStateEvent::Loaded(Arc::clone(answer)));
            return;
        }
        self.loads += 1;
        if self.loads > 1 {
            return;
        }
        let path = match &self.file {
            Ok(path) => path.clone(),
            Err(error) => {
                let answer = UiStateLoad::NoFolder(error.clone());
                self.finish_load(Loaded::answer(answer), cx);
                return;
            }
        };
        let reading = cx.background_spawn(async move { load_file(&path) });
        // `update` answers `None` when the store was released before the read ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let answer = reading.await;
            this.update(cx, |store, cx| store.finish_load(answer, cx))
                .ok()
        })
        .detach();
    }

    /// Writes `state` after the write that runs; a newer state replaces an older one that
    /// waits, so only the newest is written. A save before the answer of `load` waits for it.
    /// Each write answers `Saved` or `SaveFailed`; after a load that leaves the file where it
    /// is (27.8 item 5), every save answers `SaveRefused` and nothing is written.
    pub fn save(&mut self, state: UiState, cx: &mut Context<Self>) {
        if self.refused {
            cx.emit(UiStateEvent::SaveRefused);
        } else if self.answer.is_none() || self.writing {
            self.waiting = Some(state);
        } else {
            self.start_write(state, cx);
        }
    }

    /// No write runs and none waits.
    pub fn idle(&self) -> bool {
        !self.writing && self.waiting.is_none()
    }

    /// Why the file the load refused stayed where it was (ER-4: the second cause of
    /// `UiStateLoad::Rejected { kept_as: None, .. }`): what the system answered to the rename,
    /// or to the look for a free name beside it. `Some` exactly when the load answered
    /// `Rejected` without `kept_as`, from the update that emits that answer on (27.22).
    pub fn kept_aside_failure(&self) -> Option<&IoFailure> {
        self.kept_aside_failure.as_ref()
    }

    /// The newest finished write in full when it answered `SaveFailed(Io(failure))`: its step,
    /// that `failure`, and the temporary file it left behind. `Some` exactly when the newest
    /// write that ended answered so; set in the update that emits the answer, so a subscriber
    /// reads it while it handles the event (27.22).
    pub fn write_failure(&self) -> Option<&UiStateWriteFailure> {
        self.write_failure.as_ref()
    }

    fn finish_load(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let Loaded {
            answer,
            kept_aside_failure,
        } = loaded;
        self.kept_aside_failure = kept_aside_failure;
        let answer = Arc::new(answer);
        self.refused = matches!(
            *answer,
            UiStateLoad::NoFolder(_)
                | UiStateLoad::Unreadable(_)
                | UiStateLoad::Rejected { kept_as: None, .. }
        );
        self.answer = Some(Arc::clone(&answer));
        for _ in 0..std::mem::take(&mut self.loads) {
            cx.emit(UiStateEvent::Loaded(Arc::clone(&answer)));
        }
        if let Some(state) = self.waiting.take() {
            self.save(state, cx);
        }
    }

    fn start_write(&mut self, state: UiState, cx: &mut Context<Self>) {
        let Ok(target) = &self.file else {
            // No folder: the load answered `NoFolder`, so saves are refused.
            cx.emit(UiStateEvent::SaveRefused);
            return;
        };
        // Reserve a name from the same process sequence as both other writers.
        let prepared = hbs_files::prepare_save(target);
        self.writing = true;
        let writing = cx.background_spawn(async move {
            let text = ui_state_to_text(&state).map_err(WriteEnd::Text)?;
            // The local `hbstudio` folder is made here when it is not there, one level, just
            // before the temporary file (`hbs_workspace.md` 27.27).
            disk::save_app_file(prepared, text.as_bytes(), hbs_files::SaveBaseline::Replace)
                .map_err(|error| match error {
                    hbs_files::SaveFailure::Step {
                        step,
                        failure,
                        leftover,
                    } => WriteEnd::Io(UiStateWriteFailure {
                        step,
                        failure: failure.into(),
                        leftover: leftover.map(Into::into),
                    }),
                    hbs_files::SaveFailure::ChangedOnDisk { .. } => {
                        unreachable!("Replace performs no comparison")
                    }
                })
        });
        // `update` answers `None` when the store was released before the write ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let written = writing.await;
            this.update(cx, |store, cx| store.finish_write(written, cx))
                .ok()
        })
        .detach();
    }

    fn finish_write(&mut self, written: Result<(), WriteEnd>, cx: &mut Context<Self>) {
        self.writing = false;
        let event = match written {
            Ok(()) => {
                self.write_failure = None;
                UiStateEvent::Saved
            }
            Err(WriteEnd::Text(error)) => {
                self.write_failure = None;
                UiStateEvent::SaveFailed(UiStateSaveFailure::Text(error))
            }
            Err(WriteEnd::Io(failed)) => {
                let failure = failed.failure.clone();
                self.write_failure = Some(failed);
                UiStateEvent::SaveFailed(UiStateSaveFailure::Io(failure))
            }
        };
        cx.emit(event);
        if let Some(state) = self.waiting.take() {
            self.start_write(state, cx);
        }
    }
}

/// What one read of the UI state file gives: the answer, and why a refused file could not be
/// moved aside.
struct Loaded {
    answer: UiStateLoad,
    kept_aside_failure: Option<IoFailure>,
}

impl Loaded {
    /// An answer without a second cause.
    fn answer(answer: UiStateLoad) -> Loaded {
        Loaded {
            answer,
            kept_aside_failure: None,
        }
    }
}

/// How a write that did not end `Saved` ended.
enum WriteEnd {
    Text(UiStateTextError),
    Io(UiStateWriteFailure),
}

/// Reads the UI state file at `path` (27.8 item 4). A file that is not taken is renamed beside
/// it and never overwritten in place; a file over `UI_STATE_MAX_BYTES` is not read. When the
/// rename fails, the answer says so (`kept_as: None`) and the failure is kept (27.22).
fn load_file(path: &Path) -> Loaded {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Loaded::answer(UiStateLoad::Missing);
        }
        Err(error) => return Loaded::answer(UiStateLoad::Unreadable(io_failure(&error))),
    };
    let limit = UI_STATE_MAX_BYTES as u64;
    let size = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => return Loaded::answer(UiStateLoad::Unreadable(io_failure(&error))),
    };
    let reason = if size > limit {
        UiStateFault::TooLarge { size, limit }
    } else {
        let mut bytes = Vec::new();
        if let Err(error) = (&mut file).take(limit + 1).read_to_end(&mut bytes) {
            return Loaded::answer(UiStateLoad::Unreadable(io_failure(&error)));
        }
        match ui_state_from_text(&bytes) {
            Ok(state) => return Loaded::answer(UiStateLoad::Loaded(Box::new(state))),
            Err(fault) => fault,
        }
    };
    // The file is closed before it is renamed.
    drop(file);
    let (kept_as, kept_aside_failure) = match keep_aside(path) {
        Ok(kept_as) => (Some(kept_as), None),
        Err(failure) => (None, Some(failure)),
    };
    Loaded {
        answer: UiStateLoad::Rejected { kept_as, reason },
        kept_aside_failure,
    }
}

/// Renames a refused UI state file to `ui-state.rejected-<n>.json` beside it, `n` the smallest
/// positive number whose name is free, and answers the new path; the failure of the rename or
/// of the look for a free name otherwise.
fn keep_aside(path: &Path) -> Result<Arc<Path>, IoFailure> {
    for n in 1u64.. {
        let aside = path.with_file_name(format!("ui-state.rejected-{n}.json"));
        match fs::symlink_metadata(&aside) {
            Ok(_) => continue,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return fs::rename(path, &aside)
                    .map(|()| Arc::from(aside.as_path()))
                    .map_err(|error| io_failure(&error));
            }
            Err(error) => return Err(io_failure(&error)),
        }
    }
    // Every one of the 2^64 - 1 names is taken.
    Err(io_failure(&io::Error::from(ErrorKind::AlreadyExists)))
}

/// The text of `state`: one line of JSON without a final line break, members in this order:
/// `version` (2), `layout`, `layout_rejected`, `recent_folders`, `session` (`folder`, `open`,
/// `active`, `choices` when that list is not empty, FX-AUTH: `folder`, `dut`, `bench`,
/// `target`; then `places`: `path`, `line`, `column`, `top_line`), `expansions` (`folder`,
/// `rows`), `columns` (`results_history`, `run_summary`), `breakpoints` (`folder`, `files`:
/// `path` with `/` between its parts, `breakpoints`: `line`, `text`, `on`). An absent value is `null`. The state is written as given: keeping the bounds is
/// the caller's duty, and a text over them is refused when it is read.
pub fn ui_state_to_text(state: &UiState) -> Result<String, UiStateTextError> {
    let session = match &state.session {
        None => None,
        Some(session) => Some(TextSession {
            folder: text_of(&session.folder)?,
            open: session
                .open
                .iter()
                .map(|path| text_of(path))
                .collect::<Result<_, _>>()?,
            active: session.active.as_deref().map(text_of).transpose()?,
            choices: session
                .choices
                .iter()
                .map(|choice| {
                    Ok(TextChoices {
                        folder: text_of(&choice.folder)?,
                        dut: choice.dut.as_deref().map(text_of).transpose()?,
                        bench: choice.bench.as_deref().map(text_of).transpose()?,
                        target: choice.target.map(TextTarget::of),
                    })
                })
                .collect::<Result<_, _>>()?,
            places: session
                .places
                .iter()
                .map(|place| {
                    Ok(TextPlace {
                        path: text_of(&place.path)?,
                        line: place.line,
                        column: place.column,
                        top_line: place.top_line,
                    })
                })
                .collect::<Result<_, _>>()?,
        }),
    };
    let text = TextV3 {
        conversation_choices: (*state.conversation_choices).clone(),
        version: UI_STATE_VERSION,
        layout: state.layout.clone(),
        layout_rejected: state.layout_rejected.clone(),
        recent_folders: state
            .recent_folders
            .iter()
            .map(|path| text_of(path))
            .collect::<Result<_, _>>()?,
        session,
        expansions: state
            .expansions
            .iter()
            .map(|expansion| {
                Ok(TextExpansion {
                    folder: text_of(&expansion.folder)?,
                    rows: expansion.rows.clone(),
                })
            })
            .collect::<Result<_, _>>()?,
        columns: TextColumns {
            results_history: state.columns.results_history,
            run_summary: state.columns.run_summary,
        },
        breakpoints: state
            .breakpoints
            .iter()
            .map(|folder| {
                Ok(TextFolderBreakpoints {
                    folder: text_of(&folder.folder)?,
                    files: folder
                        .files
                        .iter()
                        .map(|file| {
                            Ok(TextFileBreakpoints {
                                path: project_path_of(&file.path)?,
                                breakpoints: file
                                    .breakpoints
                                    .iter()
                                    .map(|kept| TextBreakpoint {
                                        line: kept.line,
                                        text: kept.text.to_string(),
                                        on: kept.on,
                                    })
                                    .collect(),
                            })
                        })
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect::<Result<_, _>>()?,
    };
    match serde_json::to_string(&text) {
        Ok(text) => Ok(text),
        // Strings, numbers and nulls in structs with named members always serialize.
        Err(error) => panic!("the UI state text of plain values: {error}"),
    }
}

/// The `UiState` of `bytes`. First the size, then the `version` member alone (a repeated
/// `version` is refused here), then the whole text into the version-2 structs; every fault is
/// a `UiStateFault`.
pub fn ui_state_from_text(bytes: &[u8]) -> Result<UiState, UiStateFault> {
    if bytes.len() > UI_STATE_MAX_BYTES {
        return Err(UiStateFault::TooLarge {
            size: bytes.len() as u64,
            limit: UI_STATE_MAX_BYTES as u64,
        });
    }
    let probe: VersionProbe = serde_json::from_slice(bytes).map_err(|error| malformed(&error))?;
    // The number 2 written as an integer; `2.0`, `"2"`, `1` and the rest are other versions.
    if probe.version != UI_STATE_VERSION {
        return Err(UiStateFault::Version {
            found: probe.version.to_string().into(),
        });
    }
    let text: TextV3 = serde_json::from_slice(bytes).map_err(|error| malformed(&error))?;
    Ok(UiState {
        conversation_choices: Box::new(text.conversation_choices),
        layout: text.layout,
        layout_rejected: text.layout_rejected,
        recent_folders: text.recent_folders.into_iter().map(path_of).collect(),
        session: text.session.map(|session| SessionState {
            folder: path_of(session.folder),
            open: session.open.into_iter().map(path_of).collect(),
            active: session.active.map(path_of),
            choices: session
                .choices
                .into_iter()
                .map(|choice| ProjectChoices {
                    folder: path_of(choice.folder),
                    dut: choice.dut.map(path_of),
                    bench: choice.bench.map(path_of),
                    target: choice.target.map(TextTarget::target),
                })
                .collect(),
            places: session
                .places
                .into_iter()
                .map(|place| DocumentPlace {
                    path: path_of(place.path),
                    line: place.line,
                    column: place.column,
                    top_line: place.top_line,
                })
                .collect(),
        }),
        expansions: text
            .expansions
            .into_iter()
            .map(|expansion| TreeExpansion {
                folder: path_of(expansion.folder),
                rows: expansion.rows,
            })
            .collect(),
        columns: ColumnWidths {
            results_history: text.columns.results_history,
            run_summary: text.columns.run_summary,
        },
        breakpoints: text
            .breakpoints
            .into_iter()
            .map(|folder| FolderBreakpoints {
                folder: path_of(folder.folder),
                files: folder
                    .files
                    .into_iter()
                    .map(|file| FileBreakpoints {
                        path: Arc::from(file.path.split('/').collect::<PathBuf>()),
                        breakpoints: file
                            .breakpoints
                            .into_iter()
                            .map(|kept| crate::KeptBreakpoint {
                                line: kept.line,
                                text: Arc::from(kept.text),
                                on: kept.on,
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
    })
}

fn malformed(error: &serde_json::Error) -> UiStateFault {
    UiStateFault::Malformed {
        line: error.line(),
        column: error.column(),
    }
}

fn text_of(path: &Path) -> Result<String, UiStateTextError> {
    match path.to_str() {
        Some(text) => Ok(text.to_owned()),
        None => Err(UiStateTextError::PathNotUnicode(Arc::from(path))),
    }
}

fn path_of(text: String) -> Arc<Path> {
    Arc::from(PathBuf::from(text))
}

/// The first pass: only `version`, in any JSON object. Other members are skipped here and
/// checked by the second pass; a repeated `version` is refused here. Only an object is read:
/// a derived struct would also take an array (`[2]`), which is no UI state of any version.
struct VersionProbe {
    version: serde_json::Value,
}

impl<'de> Deserialize<'de> for VersionProbe {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Probe;
        impl<'de> serde::de::Visitor<'de> for Probe {
            type Value = VersionProbe;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a UI state object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<VersionProbe, A::Error> {
                let mut version = None;
                while let Some(key) = map.next_key::<String>()? {
                    if key == "version" {
                        if version.is_some() {
                            return Err(serde::de::Error::duplicate_field("version"));
                        }
                        version = Some(map.next_value::<serde_json::Value>()?);
                    } else {
                        map.next_value::<serde::de::IgnoredAny>()?;
                    }
                }
                version
                    .map(|version| VersionProbe { version })
                    .ok_or_else(|| serde::de::Error::missing_field("version"))
            }
        }
        deserializer.deserialize_map(Probe)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextV3 {
    #[serde(default, skip_serializing_if = "is_default")]
    conversation_choices: ConversationChoices,
    version: u32,
    #[serde(deserialize_with = "present")]
    layout: Option<String>,
    #[serde(deserialize_with = "present")]
    layout_rejected: Option<String>,
    #[serde(deserialize_with = "recent_folders")]
    recent_folders: Vec<String>,
    #[serde(deserialize_with = "present")]
    session: Option<TextSession>,
    /// Package UXR-WORK: written always, `[]` when nothing is kept.
    #[serde(deserialize_with = "expansions")]
    expansions: Vec<TextExpansion>,
    columns: TextColumns,
    /// Package UXR-W3M: written always, `[]` when nothing is kept.
    #[serde(deserialize_with = "breakpoint_folders")]
    breakpoints: Vec<TextFolderBreakpoints>,
}

/// One folder's kept breakpoints (package UXR-W3M).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextFolderBreakpoints {
    folder: String,
    files: Vec<TextFileBreakpoints>,
}

/// One file's kept breakpoints (package UXR-W3M).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextFileBreakpoints {
    #[serde(deserialize_with = "project_path")]
    path: String,
    breakpoints: Vec<TextBreakpoint>,
}

/// One kept breakpoint (package UXR-W3M).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextBreakpoint {
    #[serde(deserialize_with = "from_one")]
    line: u32,
    #[serde(deserialize_with = "line_text")]
    text: String,
    on: bool,
}

/// One open document's caret and scroll (package UXR-WORK).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextPlace {
    path: String,
    #[serde(deserialize_with = "from_one")]
    line: u32,
    #[serde(deserialize_with = "from_one")]
    column: u32,
    #[serde(deserialize_with = "from_one")]
    top_line: u32,
}

/// One folder's expanded rows (package UXR-WORK).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextExpansion {
    folder: String,
    #[serde(deserialize_with = "expanded_rows")]
    rows: Vec<String>,
}

/// The column widths (package UXR-WORK): every member written, `null` for a first width.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextColumns {
    #[serde(deserialize_with = "column_width")]
    results_history: Option<u32>,
    #[serde(deserialize_with = "column_width")]
    run_summary: Option<u32>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextSession {
    folder: String,
    #[serde(deserialize_with = "open_tabs")]
    open: Vec<String>,
    #[serde(deserialize_with = "present")]
    active: Option<String>,
    /// FX-AUTH (27.8.1): optional, like `conversation_choices`; an empty list is not written.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "project_choices"
    )]
    choices: Vec<TextChoices>,
    /// Package UXR-WORK: written always, `[]` when there is none.
    #[serde(deserialize_with = "document_places")]
    places: Vec<TextPlace>,
}

/// One folder's last choices: every member written, `null` when nothing was chosen.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextChoices {
    folder: String,
    #[serde(deserialize_with = "present")]
    dut: Option<String>,
    #[serde(deserialize_with = "present")]
    bench: Option<String>,
    #[serde(deserialize_with = "present")]
    target: Option<TextTarget>,
}

/// The target as the text spells it.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum TextTarget {
    Simulation,
    Bench,
}

impl TextTarget {
    fn of(target: Target) -> TextTarget {
        match target {
            Target::Simulation => TextTarget::Simulation,
            Target::Bench => TextTarget::Bench,
        }
    }

    fn target(self) -> Target {
        match self {
            TextTarget::Simulation => Target::Simulation,
            TextTarget::Bench => Target::Bench,
        }
    }
}

/// `session.choices`: at most `PROJECT_CHOICES_MAX`, no folder twice (the same `Path`).
fn project_choices<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<TextChoices>, D::Error> {
    let choices = Vec::<TextChoices>::deserialize(deserializer)?;
    if choices.len() > PROJECT_CHOICES_MAX {
        return Err(D::Error::invalid_length(
            choices.len(),
            &"at most PROJECT_CHOICES_MAX folders",
        ));
    }
    let mut seen = HashSet::new();
    if !choices
        .iter()
        .all(|choice| seen.insert(Path::new(&choice.folder)))
    {
        return Err(D::Error::custom("a folder's choices are listed twice"));
    }
    Ok(choices)
}

/// An `Option` member that must be written, `null` when absent: with `deserialize_with` the
/// derive reports a missing member instead of reading `None`.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

/// `recent_folders`: at most `RECENT_FOLDERS_MAX`, no folder twice (the same `Path`).
fn recent_folders<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let folders = Vec::<String>::deserialize(deserializer)?;
    if folders.len() > RECENT_FOLDERS_MAX {
        return Err(D::Error::invalid_length(
            folders.len(),
            &"at most RECENT_FOLDERS_MAX folders",
        ));
    }
    let mut seen = HashSet::new();
    if !folders.iter().all(|folder| seen.insert(Path::new(folder))) {
        return Err(D::Error::custom("a recent folder is listed twice"));
    }
    Ok(folders)
}

/// `session.open`: at most `SESSION_TABS_MAX` paths.
fn open_tabs<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let open = Vec::<String>::deserialize(deserializer)?;
    if open.len() > SESSION_TABS_MAX {
        return Err(D::Error::invalid_length(
            open.len(),
            &"at most SESSION_TABS_MAX paths",
        ));
    }
    Ok(open)
}

/// A line or a column, from 1.
fn from_one<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let value = u32::deserialize(deserializer)?;
    if value == 0 {
        return Err(D::Error::custom("lines and columns count from 1"));
    }
    Ok(value)
}

/// `session.places`: at most `SESSION_TABS_MAX`, no path twice (the same `Path`).
fn document_places<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<TextPlace>, D::Error> {
    let places = Vec::<TextPlace>::deserialize(deserializer)?;
    if places.len() > SESSION_TABS_MAX {
        return Err(D::Error::invalid_length(
            places.len(),
            &"at most SESSION_TABS_MAX places",
        ));
    }
    let mut seen = HashSet::new();
    if !places
        .iter()
        .all(|place| seen.insert(Path::new(&place.path)))
    {
        return Err(D::Error::custom("a document's place is listed twice"));
    }
    Ok(places)
}

/// `expansions`: at most `EXPANSION_FOLDERS_MAX`, no folder twice (the same `Path`).
fn expansions<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<TextExpansion>, D::Error> {
    let expansions = Vec::<TextExpansion>::deserialize(deserializer)?;
    if expansions.len() > EXPANSION_FOLDERS_MAX {
        return Err(D::Error::invalid_length(
            expansions.len(),
            &"at most EXPANSION_FOLDERS_MAX folders",
        ));
    }
    let mut seen = HashSet::new();
    if !expansions
        .iter()
        .all(|expansion| seen.insert(Path::new(&expansion.folder)))
    {
        return Err(D::Error::custom("a folder's expansion is listed twice"));
    }
    Ok(expansions)
}

/// `expansions[].rows`: at most `EXPANDED_ROWS_MAX`.
fn expanded_rows<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let rows = Vec::<String>::deserialize(deserializer)?;
    if rows.len() > EXPANDED_ROWS_MAX {
        return Err(D::Error::invalid_length(
            rows.len(),
            &"at most EXPANDED_ROWS_MAX rows",
        ));
    }
    Ok(rows)
}

/// A column width: `null`, or a whole number from 1 up to `COLUMN_WIDTH_MAX`. Written always:
/// with `deserialize_with` a missing member is refused.
fn column_width<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    let width = Option::<u32>::deserialize(deserializer)?;
    if width.is_some_and(|width| width == 0 || width > COLUMN_WIDTH_MAX) {
        return Err(D::Error::custom(
            "a column width is from 1 to COLUMN_WIDTH_MAX",
        ));
    }
    Ok(width)
}

/// A file's path inside its folder as the text writes it: its parts joined with `/` (package
/// UXR-W3M). A part that is not Unicode text cannot be written.
fn project_path_of(path: &Path) -> Result<String, UiStateTextError> {
    path.components()
        .map(|part| part.as_os_str().to_str())
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
        .ok_or_else(|| UiStateTextError::PathNotUnicode(Arc::from(path)))
}

/// `breakpoints[].files[].path`: relative parts joined with `/`, none empty, `.` or `..`, no
/// drive or root, no `\` (package UXR-W3M).
fn project_path<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let path = String::deserialize(deserializer)?;
    let relative = path
        .split('/')
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':']));
    if !relative {
        return Err(D::Error::custom(
            "a breakpoint file is a relative project path",
        ));
    }
    Ok(path)
}

/// `breakpoints[].files[].breakpoints[].text`: one line's text, at most `BREAKPOINT_TEXT_MAX`
/// bytes, without a line break.
fn line_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.len() > BREAKPOINT_TEXT_MAX || text.contains(['\n', '\r']) {
        return Err(D::Error::custom(
            "a breakpoint's line text is one line of at most BREAKPOINT_TEXT_MAX bytes",
        ));
    }
    Ok(text)
}

/// `breakpoints`: at most `BREAKPOINT_FOLDERS_MAX` folders, no folder twice, in each folder no
/// file twice and at most `FOLDER_BREAKPOINTS_MAX` breakpoints over its files (package UXR-W3M).
fn breakpoint_folders<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<TextFolderBreakpoints>, D::Error> {
    let folders = Vec::<TextFolderBreakpoints>::deserialize(deserializer)?;
    if folders.len() > BREAKPOINT_FOLDERS_MAX {
        return Err(D::Error::invalid_length(
            folders.len(),
            &"at most BREAKPOINT_FOLDERS_MAX folders",
        ));
    }
    let mut seen = HashSet::new();
    for folder in &folders {
        if !seen.insert(Path::new(&folder.folder)) {
            return Err(D::Error::custom("a folder's breakpoints are listed twice"));
        }
        let count: usize = folder.files.iter().map(|file| file.breakpoints.len()).sum();
        if count > FOLDER_BREAKPOINTS_MAX {
            return Err(D::Error::invalid_length(
                count,
                &"at most FOLDER_BREAKPOINTS_MAX breakpoints in a folder",
            ));
        }
        let mut files = HashSet::new();
        if !folder.files.iter().all(|file| files.insert(&file.path)) {
            return Err(D::Error::custom("a file's breakpoints are listed twice"));
        }
    }
    Ok(folders)
}
