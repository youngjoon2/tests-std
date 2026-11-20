//! The UI state the app keeps between starts (contract 27 row a; S2-CG plan 4.2 "UI state",
//! 4.3 items 35 and 36, OD-18): the shell's layout text, the recent folders and the session.
//! One JSON file with a `version` member, decoded into typed structs that refuse unknown and
//! repeated members (plan 9, check 9).
//!
//! The text form (`ui_state_to_text`, `ui_state_from_text`) is real. The store is a skeleton
//! until package S2-G3: `load` and `save` do nothing and answer nothing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Context, EventEmitter};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{AppFolders, FolderError, IoFailure};

/// The name of the UI state file in the local folder (OD-16).
pub const UI_STATE_FILE: &str = "ui-state.json";
/// The largest UI state file that is read, in bytes ([ours]).
pub const UI_STATE_MAX_BYTES: usize = 1 << 20;
/// The version of the text; the `version` member holds it.
pub const UI_STATE_VERSION: u32 = 1;
/// The most recent folders kept ([ours]).
pub const RECENT_FOLDERS_MAX: usize = 10;
/// The most open documents a session keeps ([ours]).
pub const SESSION_TABS_MAX: usize = 64;

/// The open folder and its document tabs at the last save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionState {
    pub folder: Arc<Path>,
    /// The paths of the open documents in tab order, at most `SESSION_TABS_MAX`.
    pub open: Vec<Arc<Path>>,
    /// The active document's path, if a document tab was active.
    pub active: Option<Arc<Path>>,
}

/// What the app keeps between starts. Never unsaved text ([ux 2.1.1]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiState {
    /// The shell's layout text (`hbs_shell::layout_to_text`), opaque here.
    pub layout: Option<String>,
    /// A layout text the shell refused at the start, kept unchanged and written back with
    /// every save (S2-CG plan 4.3 item 36).
    pub layout_rejected: Option<String>,
    /// Most recent first, at most `RECENT_FOLDERS_MAX`, each folder once.
    pub recent_folders: Vec<Arc<Path>>,
    pub session: Option<SessionState>,
}

/// Why a UI state text was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiStateFault {
    /// The text holds `size` bytes, more than `limit` (`UI_STATE_MAX_BYTES`).
    TooLarge { size: u64, limit: u64 },
    /// The `version` member is not the number 1; `found` is its value as JSON text.
    Version { found: Arc<str> },
    /// Not one JSON object of the version-1 shape: not JSON or not UTF-8, a missing, repeated
    /// or unknown member at any level, a member of the wrong type, more folders or tabs than
    /// the bounds, a recent folder listed twice. `line` and `column` are where decoding
    /// stopped, as `serde_json` counts them (line from 1, column in bytes from 1).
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
    Loaded(UiState),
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
    Io(IoFailure),
    /// The state has no text (`ui_state_to_text`); nothing was written.
    Text(UiStateTextError),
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

/// The UI state file of the app, as a gpui entity.
pub struct UiStateStore {
    /// Package S2-G3 reads and writes `UI_STATE_FILE` in the local folder.
    _folders: Result<AppFolders, FolderError>,
}

impl EventEmitter<UiStateEvent> for UiStateStore {}

impl UiStateStore {
    /// A store over `folders`. It reads nothing until `load`.
    pub fn new(folders: Result<AppFolders, FolderError>, _cx: &mut Context<Self>) -> Self {
        UiStateStore { _folders: folders }
    }

    /// Reads the file on the background executor and answers `UiStateEvent::Loaded`. Called
    /// once at the start.
    ///
    /// Skeleton: reads nothing and answers nothing (package S2-G3).
    pub fn load(&mut self, _cx: &mut Context<Self>) {}

    /// Writes `state` after the write that runs; a newer state replaces an older one that
    /// waits. Each write answers `Saved`, `SaveFailed` or `SaveRefused`.
    ///
    /// Skeleton: writes nothing and answers nothing (package S2-G3).
    pub fn save(&mut self, _state: UiState, _cx: &mut Context<Self>) {}

    /// No write runs and none waits.
    ///
    /// Skeleton: always true, since `save` starts nothing (package S2-G3).
    pub fn idle(&self) -> bool {
        true
    }
}

/// The text of `state`: one line of JSON without a final line break, members in this order:
/// `version` (1), `layout`, `layout_rejected`, `recent_folders`, `session` (`folder`, `open`,
/// `active`). An absent value is `null`. The state is written as given: keeping the bounds is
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
        }),
    };
    let text = TextV1 {
        version: UI_STATE_VERSION,
        layout: state.layout.clone(),
        layout_rejected: state.layout_rejected.clone(),
        recent_folders: state
            .recent_folders
            .iter()
            .map(|path| text_of(path))
            .collect::<Result<_, _>>()?,
        session,
    };
    match serde_json::to_string(&text) {
        Ok(text) => Ok(text),
        // Strings, numbers and nulls in structs with named members always serialize.
        Err(error) => panic!("the UI state text of plain values: {error}"),
    }
}

/// The `UiState` of `bytes`. First the size, then the `version` member alone (a repeated
/// `version` is refused here), then the whole text into the version-1 structs; every fault is
/// a `UiStateFault`.
pub fn ui_state_from_text(bytes: &[u8]) -> Result<UiState, UiStateFault> {
    if bytes.len() > UI_STATE_MAX_BYTES {
        return Err(UiStateFault::TooLarge {
            size: bytes.len() as u64,
            limit: UI_STATE_MAX_BYTES as u64,
        });
    }
    let probe: VersionProbe = serde_json::from_slice(bytes).map_err(|error| malformed(&error))?;
    // The number 1 written as an integer; `1.0`, `"1"` and the rest are other versions.
    if probe.version != UI_STATE_VERSION {
        return Err(UiStateFault::Version {
            found: probe.version.to_string().into(),
        });
    }
    let text: TextV1 = serde_json::from_slice(bytes).map_err(|error| malformed(&error))?;
    Ok(UiState {
        layout: text.layout,
        layout_rejected: text.layout_rejected,
        recent_folders: text.recent_folders.into_iter().map(path_of).collect(),
        session: text.session.map(|session| SessionState {
            folder: path_of(session.folder),
            open: session.open.into_iter().map(path_of).collect(),
            active: session.active.map(path_of),
        }),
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
/// checked by the second pass; a repeated `version` is refused here.
#[derive(Deserialize)]
struct VersionProbe {
    version: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextV1 {
    version: u32,
    #[serde(deserialize_with = "present")]
    layout: Option<String>,
    #[serde(deserialize_with = "present")]
    layout_rejected: Option<String>,
    #[serde(deserialize_with = "recent_folders")]
    recent_folders: Vec<String>,
    #[serde(deserialize_with = "present")]
    session: Option<TextSession>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextSession {
    folder: String,
    #[serde(deserialize_with = "open_tabs")]
    open: Vec<String>,
    #[serde(deserialize_with = "present")]
    active: Option<String>,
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
