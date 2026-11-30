//! The app settings: the eleven of `quality-rules.md` 2, read from one TOML file (contract 27
//! row a; S2-CG plan 4.2 "settings", 4.3 items 29 to 33, OD-16) and written with range patches
//! (row a2; 4.3 item 34, `hbs_workspace.md` 27.20; package S2-G3b). Setting 11, the approval
//! of AI operations, is contract 59's (ADR 0045; package AIC-S).
//!
//! The service reads the file on the background executor when it is made and on `reload`
//! (`hbs_workspace.md` 27.7), with the stage-1 TOML tree of `hbs_files`, and asks the disk once
//! per read about each path a path setting holds. A file it cannot parse is broken, with the
//! excerpt of contract 23 (27.21). A write patches the selected key (both font keys for zoom) using
//! contract 23 after comparing the file with the bytes it knows, makes the roaming `hbstudio`
//! folder when it is not there, and writes with the temporary-file and replace steps of a
//! document save. Reads and writes run one at a time in call order.

use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::str::Utf8Error;
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use hbs_files::{
    Excerpt, PatchError, TomlError, TomlScalar, excerpt, parse_toml, patch_insert_key,
    patch_remove_key, patch_set_value,
};
pub use hbs_schema::language::Language;
use hbs_schema::{TreeKind, TreeValue};
use hbs_text::ByteRange;

use crate::disk::{self, io_failure};
use crate::{AppFolders, FolderError, IoFailure, Leftover, SaveStep};

/// The name of the settings file in the roaming folder (OD-16).
pub const SETTINGS_FILE: &str = "settings.toml";

/// The largest settings file that is read, in bytes. A larger one is
/// `SettingsFile::TooLarge` and is not parsed ([ours]).
pub const SETTINGS_MAX_BYTES: usize = 1 << 20;

/// One of the eleven settings, in the order of the rows of `quality-rules.md` 2 (rows 2 to 12).
/// `index` is the position in `SETTING_KEYS` and in the arrays of `SettingsSnapshot`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingKey {
    /// Row 2.
    ClaudePath = 0,
    /// Row 3.
    CodexNodePath = 1,
    /// Row 4.
    CodexEntryPath = 2,
    /// Row 5.
    CopilotPath = 3,
    /// Row 6.
    ThemeMode = 4,
    /// Row 7.
    UiFontSize = 5,
    /// Row 8.
    ContentFontSize = 6,
    /// Row 9.
    CodexCliPath = 7,
    /// Row 10. Human-facing display language.
    Language = 8,
    /// Row 11. AI operations proceed without approval (contract 59 4.2, ADR 0045): a TOML
    /// boolean; anything but `true` is off (`SettingsSnapshot::agent_operations_without_approval`).
    AgentOperationsWithoutApproval = 9,
    /// Row 12. Relief of buttons, segments and floating surfaces (ADR 0053).
    ButtonDepth = 10,
}

impl SettingKey {
    /// The position of the key in `SETTING_KEYS` and in the arrays of `SettingsSnapshot`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The key holds a file path (rows 2 to 5 and 9).
    pub const fn is_path(self) -> bool {
        matches!(
            self,
            SettingKey::ClaudePath
                | SettingKey::CodexNodePath
                | SettingKey::CodexEntryPath
                | SettingKey::CopilotPath
                | SettingKey::CodexCliPath
        )
    }
}

/// Each setting with its key in the file and its row in `quality-rules.md` 2. The file keys
/// are this contract's names ([ours]); everything else is the table's.
pub const SETTING_KEYS: [(SettingKey, &str, u8); 11] = [
    (SettingKey::ClaudePath, "claude_path", 2),
    (SettingKey::CodexNodePath, "codex_node_path", 3),
    (SettingKey::CodexEntryPath, "codex_entry_path", 4),
    (SettingKey::CopilotPath, "copilot_path", 5),
    (SettingKey::ThemeMode, "theme_mode", 6),
    (SettingKey::UiFontSize, "ui_font_size", 7),
    (SettingKey::ContentFontSize, "content_font_size", 8),
    (SettingKey::CodexCliPath, "codex_cli_path", 9),
    (SettingKey::Language, "language", 10),
    (
        SettingKey::AgentOperationsWithoutApproval,
        "agent_operations_without_approval",
        11,
    ),
    (SettingKey::ButtonDepth, "button_depth", 12),
];

/// The UI font size when the setting is unset or invalid (row 7).
pub const UI_FONT_DEFAULT: u32 = 14;
/// The content font size when the setting is unset or invalid (row 8).
pub const CONTENT_FONT_DEFAULT: u32 = 15;
/// The smallest font size accepted: the kit's `FontSize::MIN` (`hbs_ui.md`, 12 to 24).
pub const FONT_PX_MIN: u32 = 12;
/// The largest font size accepted: the kit's `FontSize::MAX`.
pub const FONT_PX_MAX: u32 = 24;

/// The theme mode setting (row 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeModeSetting {
    /// Follow the system's light or dark mode.
    System,
    Light,
    Dark,
}

/// The words of the theme mode in the file (row 6: `system` / `light` / `dark`). A word is
/// compared exactly, letter case included.
pub const THEME_MODE_WORDS: [(ThemeModeSetting, &str); 3] = [
    (ThemeModeSetting::System, "system"),
    (ThemeModeSetting::Light, "light"),
    (ThemeModeSetting::Dark, "dark"),
];

/// The theme mode when the setting is unset or invalid (row 6).
pub const THEME_MODE_DEFAULT: ThemeModeSetting = ThemeModeSetting::Dark;

/// The four button appearances in the settings file (ADR 0053).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonDepthSetting {
    Flat,
    Bevel,
    #[default]
    SoftShadow,
    Gradient,
}

impl ButtonDepthSetting {
    pub const ALL: [Self; 4] = [Self::Flat, Self::Bevel, Self::SoftShadow, Self::Gradient];

    pub const fn word(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Bevel => "bevel",
            Self::SoftShadow => "soft_shadow",
            Self::Gradient => "gradient",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|depth| depth.word() == word)
    }
}

/// A value of a setting as the file gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    Mode(ThemeModeSetting),
    Depth(ButtonDepthSetting),
    Language(Language),
    /// A font size in pixels, within `FONT_PX_MIN..=FONT_PX_MAX`.
    Px(u32),
    /// An absolute path, as written (escapes resolved).
    Path(Arc<str>),
    /// A TOML boolean: setting 11 (`true` / `false`, contract 59 4.2).
    Flag(bool),
}

/// Why a value in the file is not a value of its setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingFault {
    /// The value is not of the setting's TOML type (a string for paths and the mode, an
    /// integer for sizes, a boolean for setting 11).
    WrongType,
    /// An integer outside `min..=max`.
    OutOfRange {
        min: u32,
        max: u32,
    },
    /// A mode word that is not one of `THEME_MODE_WORDS`.
    UnknownWord,
    UnknownLanguage,
    /// A depth string outside the four declared choices.
    UnknownDepth,
    /// A path that is not absolute (an empty string too).
    NotAbsolutePath,
}

/// What the file says about one setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingState {
    /// The file was read and does not hold the key.
    Unset,
    Set(SettingValue),
    /// The file holds the key with a value that is not valid. `raw` is the value as written in
    /// the file (the bytes of its range, quotes included).
    Invalid {
        raw: Arc<str>,
        fault: SettingFault,
    },
    /// The file was not read yet, or could not be read or decoded: what the user wrote is not
    /// known. Never shown as `Unset`.
    Unknown,
}

/// One View menu zoom command. Both configured font sizes form one disk transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontZoom {
    In,
    Out,
    Reset,
}

/// Why a write of a setting did not store it (the writes are row a2, `hbs_workspace.md` 27.20).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteRefusal {
    /// A file operation failed: the failure of the step that failed; the file is as it was.
    /// The step and a temporary file left behind are `Settings::write_failure` (ER-4).
    Io(IoFailure),
    /// The file changed on disk since this service last read or wrote it; nothing was written.
    ChangedOnDisk,
    /// The range patch of contract 23 refused the edit (the key is written in a construct the
    /// patch functions do not rewrite, `hbs_files.md` 21); nothing was written. Row a2.
    Patch(PatchError),
}

/// Why `Settings::set` or `Settings::reset` refused at once; nothing changes (contract 27 row
/// a2, `hbs_workspace.md` 27.20).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SettingsError {
    /// The file cannot be used (`Broken`, `Unreadable`, `TooLarge`, `NoFolder`): nothing is
    /// written until a `reload` reads a well-formed file.
    FileNotUsable,
    /// No read of the file has ended yet (`SettingsFile::NotRead`): there are no bytes to
    /// patch.
    NotRead,
    /// The value is not a value of the setting (a font size outside the range, a path that is
    /// not absolute).
    Invalid(SettingFault),
    /// The value is of another setting's kind (a mode for a font size, a size for a path).
    WrongKind,
    /// A reload queued ahead of zoom may change both font sizes.
    ZoomReadPending,
    ReadOnly,
    InvalidAppearance,
    WriteFailed,
    ChangedOnDisk,
}

/// A settings write whose file operations failed, in full (ER-4; contract change of package
/// S2-G3b, `hbs_workspace.md` 27.27): the step, the system's answer (the `IoFailure` of
/// `WriteRefusal::Io`), and the temporary file that could not be removed with the cause of
/// that second failure (`None` when it was removed or never made), as a document save reports
/// them (`SaveError::Io`, 3.7 item 5) and as the UI state store does (`UiStateWriteFailure`).
/// Making the app folder is part of the temporary-file step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsWriteFailure {
    pub step: SaveStep,
    pub failure: IoFailure,
    pub leftover: Option<Leftover>,
}

/// Whether the shown value of a setting is the file's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stored {
    /// Nothing of this key waits to be written.
    Yes,
    /// A write of this key runs or waits.
    Writing,
    /// The last write of this key failed; the shown value is not in the file.
    No(WriteRefusal),
}

/// Why a path setting cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathReason {
    /// The setting is unset.
    Empty,
    /// No file is at the path.
    Missing,
    /// Something is at the path that is not a file (a folder).
    NotAFile,
    /// Asking about the path failed.
    Io(IoFailure),
    /// The value is invalid, or the file could not be used.
    SettingError,
}

/// Whether a path setting can be used now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathUse {
    /// The key is not a path key.
    NotAPathKey,
    /// The one question about the path has not been answered yet.
    NotChecked,
    /// A file is at the path. Whether it is the right program is not known.
    Usable,
    Unavailable(PathReason),
}

/// A settings file the TOML parser refused (a syntax error, a key written twice) or that is not
/// UTF-8.
///
/// The range and the text are the parser's (`hbs_files::TomlError::Syntax`, not part of
/// contract 16). The excerpt is contract 23's (`hbs_files::excerpt` at the start of the range,
/// `hbs_files.md` 16): line, column and the text of that line. Two `BrokenFile` values are equal
/// when their excerpts name the same line and column (both without an excerpt too); the range,
/// the parser's text and the excerpt's text are outside the comparison (contract 27 row a2,
/// `hbs_workspace.md` 27.21).
#[derive(Clone, Debug)]
pub struct BrokenFile {
    range: Option<ByteRange>,
    detail: Arc<str>,
    excerpt: Option<Excerpt>,
}

impl BrokenFile {
    /// A broken file with the parser's range and text and no excerpt: for a caller that does
    /// not hold the file's bytes.
    pub fn new(range: Option<ByteRange>, detail: impl Into<Arc<str>>) -> BrokenFile {
        BrokenFile {
            range,
            detail: detail.into(),
            excerpt: None,
        }
    }

    /// A broken file of `bytes` with the parser's range and text, and the excerpt of `bytes` at
    /// the start of the range by contract 23's rule (`hbs_files::excerpt`). No range, or a start
    /// that is no place of the text, gives no excerpt. Row a2.
    pub fn from_bytes(
        bytes: &[u8],
        range: Option<ByteRange>,
        detail: impl Into<Arc<str>>,
    ) -> BrokenFile {
        BrokenFile {
            range,
            detail: detail.into(),
            excerpt: range.and_then(|range| excerpt(bytes, range)),
        }
    }

    /// Where the parser placed the fault, when it said.
    pub fn range(&self) -> Option<ByteRange> {
        self.range
    }

    /// The parser's text, shown as it is. Nobody reads meaning from it.
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// The line (from 1), the column (from 1) and the text of the line at the start of the
    /// range, by contract 23's rule; `None` without one. Row a2.
    pub fn excerpt(&self) -> Option<&Excerpt> {
        self.excerpt.as_ref()
    }

    /// The line and the column of the excerpt: what the equality compares.
    fn position(&self) -> Option<(usize, usize)> {
        self.excerpt
            .as_ref()
            .map(|excerpt| (excerpt.line, excerpt.column))
    }
}

impl PartialEq for BrokenFile {
    fn eq(&self, other: &BrokenFile) -> bool {
        self.position() == other.position()
    }
}

impl Eq for BrokenFile {}

/// What became of the settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsFile {
    /// The app folders are not known.
    NoFolder(FolderError),
    /// No read has ended yet.
    NotRead,
    /// The folder holds no settings file.
    Missing,
    /// The file was read and decoded.
    Read,
    Broken(BrokenFile),
    /// The file is there and could not be read.
    Unreadable(IoFailure),
    /// The file holds `size` bytes, more than `limit` (`SETTINGS_MAX_BYTES`); not parsed.
    TooLarge {
        size: u64,
        limit: u64,
    },
}

/// A key of the file that is not one of the eleven, kept and shown as
/// `이 버전이 모르는 설정`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownSetting {
    pub key: Arc<str>,
    /// The value as written (the bytes of its range).
    pub raw: Arc<str>,
}

/// The settings as one immutable picture. The arrays are indexed by `SettingKey::index`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsSnapshot {
    pub file: SettingsFile,
    /// The file on disk differs from the bytes this service last read or wrote (row a2's
    /// writes find it).
    pub changed_on_disk: bool,
    pub values: [SettingState; SETTING_KEYS.len()],
    pub stored: [Stored; SETTING_KEYS.len()],
    pub paths: [PathUse; SETTING_KEYS.len()],
    /// The keys that are not one of the eleven, in file order.
    pub unknown: Arc<[UnknownSetting]>,
}

impl SettingsSnapshot {
    /// The effective theme; the stored state is available separately in `values`.
    pub fn theme_mode(&self) -> ThemeModeSetting {
        match self.values[SettingKey::ThemeMode.index()] {
            SettingState::Set(SettingValue::Mode(mode)) => mode,
            _ => THEME_MODE_DEFAULT,
        }
    }

    /// The effective appearance; invalid and unread values remain visible in `values`.
    pub fn button_depth(&self) -> ButtonDepthSetting {
        match self.values[SettingKey::ButtonDepth.index()] {
            SettingState::Set(SettingValue::Depth(depth)) => depth,
            _ => ButtonDepthSetting::default(),
        }
    }

    /// The appearance default from ST-6 is separate from the raw setting and its fault.
    pub fn language(&self) -> Language {
        match &self.values[SettingKey::Language.index()] {
            SettingState::Set(SettingValue::Language(language)) => *language,
            _ => Language::default(),
        }
    }

    /// Whether AI operations proceed without approval (setting 11; contract 59 4.2,
    /// `hbs_workspace.md` 「AI 조작의 승인」): `true` only while the snapshot shows the value
    /// `true`. Unset, `false`, an invalid value (its raw text and reason stay shown), a value
    /// not known (not read yet, a broken, unreadable or too large file, no folder) are all off:
    /// the setting is never guessed on. The shown value is the user's choice from the call of
    /// `Settings::set` on (27.20 item 2), as for the look settings.
    pub fn agent_operations_without_approval(&self) -> bool {
        matches!(
            self.values[SettingKey::AgentOperationsWithoutApproval.index()],
            SettingState::Set(SettingValue::Flag(true))
        )
    }
}

/// What the settings service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsEvent {
    Changed(Arc<SettingsSnapshot>),
}

/// The settings of the app, as a gpui entity. It never polls (PF-4) and never calls `notify`.
pub struct Settings {
    /// The settings file in the roaming folder, or why the folders are not known.
    file: Result<PathBuf, FolderError>,
    snapshot: Arc<SettingsSnapshot>,
    /// What the service last read from or wrote to the file: what a write compares the file
    /// with (27.20 item 4.2).
    known: Known,
    /// The reads and writes that wait, in call order. One runs at a time (27.20 item 3).
    queue: VecDeque<Job>,
    /// A read or a write runs.
    running: bool,
    reading: bool,
    read_only: bool,
    /// The token of the newest question about each key's path: an answer with another token
    /// is not placed (G-10).
    asked: [u64; SETTING_KEYS.len()],
    /// The token of the next question.
    next_token: u64,
    /// The failed write of each key whose `stored` is `No(WriteRefusal::Io(..))` (ER-4).
    write_failures: [Option<SettingsWriteFailure>; SETTING_KEYS.len()],
}

/// What the service knows of the file's bytes.
#[derive(Clone)]
enum Known {
    /// Nothing that can be written over: no read has ended yet, or the last read found a file
    /// that cannot be used.
    Unusable,
    /// The last read found no file: "no file".
    NoFile,
    /// The bytes last read or written.
    Bytes(Arc<[u8]>),
}

/// One read or one write of the file, waiting for its turn.
enum Job {
    Read,
    Write(Vec<(SettingKey, Change)>),
}

/// What a write does to its key.
#[derive(Clone)]
enum Change {
    Set(SettingValue),
    Reset,
}

impl Change {
    /// The value the snapshot shows for the key from the call on.
    fn state(&self) -> SettingState {
        match self {
            Change::Set(value) => SettingState::Set(value.clone()),
            Change::Reset => SettingState::Unset,
        }
    }
}

impl EventEmitter<SettingsEvent> for Settings {}

impl Settings {
    /// A service over `folders`. With folders, the first read of the file starts at once and
    /// the snapshot is "not read yet" until it ends: every value `Unknown`, path keys
    /// `NotChecked`. Without folders the file can never be read: `SettingsFile::NoFolder`,
    /// every value `Unknown`, path keys `Unavailable(SettingError)`, and nothing is read or
    /// emitted. Nothing is created.
    pub fn new(folders: Result<AppFolders, FolderError>, cx: &mut Context<Self>) -> Self {
        let (file, path_use) = match &folders {
            Ok(_) => (SettingsFile::NotRead, PathUse::NotChecked),
            Err(error) => (
                SettingsFile::NoFolder(error.clone()),
                PathUse::Unavailable(PathReason::SettingError),
            ),
        };
        let paths = SETTING_KEYS.map(|(key, _, _)| {
            if key.is_path() {
                path_use.clone()
            } else {
                PathUse::NotAPathKey
            }
        });
        let mut settings = Settings {
            file: folders.map(|folders| folders.roaming.join(SETTINGS_FILE)),
            snapshot: Arc::new(SettingsSnapshot {
                file,
                changed_on_disk: false,
                values: SETTING_KEYS.map(|_| SettingState::Unknown),
                stored: SETTING_KEYS.map(|_| Stored::Yes),
                paths,
                unknown: Arc::from([]),
            }),
            known: Known::Unusable,
            queue: VecDeque::new(),
            running: false,
            reading: false,
            read_only: false,
            asked: [0; SETTING_KEYS.len()],
            next_token: 1,
            write_failures: SETTING_KEYS.map(|_| None),
        };
        settings.reload(cx);
        settings
    }

    /// The current snapshot; the same `Arc` until it changes.
    pub fn snapshot(&self) -> Arc<SettingsSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// Reads the settings file again on the background executor (27.7 item 2) after the reads
    /// and writes called before it (27.20 item 3). The end of the read emits `Changed`; calls
    /// made while a read waits or runs, with no write called between them, merge into one more
    /// read. Without folders nothing is read.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if self.file.is_err() {
            return;
        }
        if !matches!(self.queue.back(), Some(Job::Read)) {
            self.queue.push_back(Job::Read);
        }
        self.next(cx);
    }

    /// Sets `key` to `value` in the file: the snapshot shows the value at once with
    /// `stored[key] = Writing`, and one write on the background executor changes exactly the
    /// bytes of that key (contract 23's range patches) after comparing the file with the bytes
    /// this service last read or wrote (`hbs_workspace.md` 27.20).
    ///
    /// Refused at once, in this order, with nothing changed and no event: a value of another
    /// kind (`WrongKind`), a value that is not one of the setting (`Invalid`), no read ended yet
    /// (`NotRead`), a file that cannot be used (`FileNotUsable`). A path key's new path is
    /// asked about once.
    pub fn set(
        &mut self,
        key: SettingKey,
        value: SettingValue,
        cx: &mut Context<Self>,
    ) -> Result<(), SettingsError> {
        refuse_kind(key, &value)?;
        refuse_value(&value)?;
        self.refuse_file()?;
        self.accept(vec![(key, Change::Set(value))], cx);
        Ok(())
    }

    /// Removes `key` from the file, so that the setting is unset: the line of that key goes
    /// with one line break, by the same write as `set` (27.20). A key the file does not hold
    /// is not written. Refused at once as `set` is for the file.
    pub fn reset(&mut self, key: SettingKey, cx: &mut Context<Self>) -> Result<(), SettingsError> {
        self.refuse_file()?;
        self.accept(vec![(key, Change::Reset)], cx);
        Ok(())
    }

    /// Availability uses the same snapshot as the command. The write still compares the
    /// actual file on the worker before replacing it.
    pub fn zoom_available(&self, change: FontZoom) -> Result<(), SettingsError> {
        self.zoom_changes(change).map(|_| ())
    }

    pub fn zoom(&mut self, change: FontZoom, cx: &mut Context<Self>) -> Result<(), SettingsError> {
        let changes = self.zoom_changes(change)?;
        self.accept(Vec::from(changes), cx);
        Ok(())
    }

    fn zoom_changes(&self, change: FontZoom) -> Result<[(SettingKey, Change); 2], SettingsError> {
        use SettingKey::{ButtonDepth, ContentFontSize, Language, ThemeMode, UiFontSize};
        self.refuse_file()?;
        if self.reading || self.queue.iter().any(|job| matches!(job, Job::Read)) {
            return Err(SettingsError::ZoomReadPending);
        }
        if self.snapshot.changed_on_disk {
            return Err(SettingsError::ChangedOnDisk);
        }
        if self.read_only {
            return Err(SettingsError::ReadOnly);
        }
        if self
            .snapshot
            .stored
            .iter()
            .any(|s| matches!(s, Stored::No(_)))
        {
            return Err(SettingsError::WriteFailed);
        }
        if [
            UiFontSize,
            ContentFontSize,
            ThemeMode,
            Language,
            ButtonDepth,
        ]
        .iter()
        .any(|key| {
            matches!(
                self.snapshot.values[key.index()],
                SettingState::Invalid { .. }
            )
        }) {
            return Err(SettingsError::InvalidAppearance);
        }
        let adjust = |key: SettingKey, default| {
            if change == FontZoom::Reset {
                return Ok((key, Change::Reset));
            }
            let size = match self.snapshot.values[key.index()] {
                SettingState::Set(SettingValue::Px(size)) => size,
                SettingState::Unset => default,
                _ => return Err(SettingsError::InvalidAppearance),
            };
            let value = SettingValue::Px(if change == FontZoom::In {
                size + 1
            } else {
                size - 1
            });
            refuse_value(&value)?;
            Ok((key, Change::Set(value)))
        };
        Ok([
            adjust(UiFontSize, UI_FONT_DEFAULT)?,
            adjust(ContentFontSize, CONTENT_FONT_DEFAULT)?,
        ])
    }

    /// The failed write of `key` in full (ER-4; `hbs_workspace.md` 27.27): the step that
    /// failed, the system's answer, and the temporary file the write left behind. `Some`
    /// exactly when `snapshot().stored[key]` is `Stored::No(WriteRefusal::Io(failure))`, with
    /// that `failure`; set in the update that emits that snapshot, so a subscriber reads it
    /// while it handles the event.
    pub fn write_failure(&self, key: SettingKey) -> Option<&SettingsWriteFailure> {
        self.write_failures[key.index()].as_ref()
    }

    /// `NotRead` before the first read ends, `FileNotUsable` for a file that cannot be used
    /// (27.20 item 1).
    fn refuse_file(&self) -> Result<(), SettingsError> {
        match &self.snapshot.file {
            SettingsFile::NotRead => Err(SettingsError::NotRead),
            SettingsFile::Missing | SettingsFile::Read => Ok(()),
            SettingsFile::NoFolder(_)
            | SettingsFile::Broken(_)
            | SettingsFile::Unreadable(_)
            | SettingsFile::TooLarge { .. } => Err(SettingsError::FileNotUsable),
        }
    }

    /// Takes a write: the snapshot shows its value with `Writing` at once (one `Changed`), a
    /// path key's path is asked about, and the write waits for its turn (27.20 items 2, 3).
    fn accept(&mut self, changes: Vec<(SettingKey, Change)>, cx: &mut Context<Self>) {
        let mut next = (*self.snapshot).clone();
        let mut questions = Vec::new();
        for (key, change) in &changes {
            let index = key.index();
            next.values[index] = change.state();
            next.stored[index] = Stored::Writing;
            self.write_failures[index] = None;
            if key.is_path() {
                let token = self.new_token();
                self.asked[index] = token;
                next.paths[index] = match change {
                    Change::Set(SettingValue::Path(path)) => {
                        questions.push((token, *key, Arc::clone(path)));
                        PathUse::NotChecked
                    }
                    _ => PathUse::Unavailable(PathReason::Empty),
                };
            }
        }
        self.snapshot = Arc::new(next);
        cx.emit(SettingsEvent::Changed(Arc::clone(&self.snapshot)));
        for (token, key, path) in questions {
            self.ask(token, vec![(key, path)], cx);
        }
        self.queue.push_back(Job::Write(changes));
        self.next(cx);
    }

    /// Starts the job whose turn it is, when none runs.
    fn next(&mut self, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        let Some(job) = self.queue.pop_front() else {
            return;
        };
        self.running = true;
        match job {
            Job::Read => self.start_read(cx),
            Job::Write(changes) => self.start_write(changes, cx),
        }
    }

    fn new_token(&mut self) -> u64 {
        let token = self.next_token;
        self.next_token += 1;
        token
    }

    fn start_read(&mut self, cx: &mut Context<Self>) {
        // `reload` queues a read only with folders.
        let Ok(path) = &self.file else {
            self.running = false;
            return;
        };
        let path = path.clone();
        self.reading = true;
        // The answers of the questions asked before this read are not placed (G-10): the read
        // asks about what it finds.
        let token = self.new_token();
        self.asked = [token; SETTING_KEYS.len()];
        let reading = cx.background_spawn(async move { read_settings(&path) });
        // `update` answers `None` when the service was released before the read ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let read = reading.await;
            this.update(cx, |settings, cx| settings.finish_read(read, cx))
                .ok()
        })
        .detach();
    }

    /// Places a read: the file's values, every key stored, the file as it is on disk (27.7
    /// item 10). A write that waits behind the read keeps showing its value with `Writing`.
    /// The read asks about the paths it shows, unless another read follows at once.
    fn finish_read(&mut self, read: FileRead, cx: &mut Context<Self>) {
        self.running = false;
        self.reading = false;
        self.read_only = read.read_only;
        self.known = read.known;
        self.write_failures = SETTING_KEYS.map(|_| None);
        let mut values = read.values;
        let mut stored = SETTING_KEYS.map(|_| Stored::Yes);
        for job in &self.queue {
            if let Job::Write(changes) = job {
                for (key, change) in changes {
                    values[key.index()] = change.state();
                    stored[key.index()] = Stored::Writing;
                }
            }
        }
        let token = self.new_token();
        self.asked = [token; SETTING_KEYS.len()];
        let mut questions = Vec::new();
        let paths = SETTING_KEYS.map(|(key, _, _)| {
            if !key.is_path() {
                return PathUse::NotAPathKey;
            }
            match &values[key.index()] {
                SettingState::Set(SettingValue::Path(path)) => {
                    questions.push((key, Arc::clone(path)));
                    PathUse::NotChecked
                }
                SettingState::Unset => PathUse::Unavailable(PathReason::Empty),
                // An invalid value, or a file that could not be used.
                _ => PathUse::Unavailable(PathReason::SettingError),
            }
        });
        self.snapshot = Arc::new(SettingsSnapshot {
            file: read.file,
            changed_on_disk: false,
            values,
            stored,
            paths,
            unknown: read.unknown,
        });
        cx.emit(SettingsEvent::Changed(Arc::clone(&self.snapshot)));
        // A read that follows at once asks itself (the calls merged).
        if !matches!(self.queue.front(), Some(Job::Read)) && !questions.is_empty() {
            self.ask(token, questions, cx);
        }
        self.next(cx);
    }

    /// Asks the disk once about each path (27.7 item 9): one `std::fs::metadata` each, on the
    /// background executor, no polling, nothing started. The answers come with `token`.
    fn ask(&mut self, token: u64, questions: Vec<(SettingKey, Arc<str>)>, cx: &mut Context<Self>) {
        let asking = cx.background_spawn(async move {
            questions
                .into_iter()
                .map(|(key, path)| (key, path_use(Path::new(&*path))))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| -> Option<()> {
            let answers = asking.await;
            this.update(cx, |settings, cx| settings.finish_paths(token, answers, cx))
                .ok()
        })
        .detach();
    }

    /// Places the answers asked with `token` for the keys whose newest question it still is
    /// (G-10): one `Changed` when any is placed.
    fn finish_paths(
        &mut self,
        token: u64,
        answers: Vec<(SettingKey, PathUse)>,
        cx: &mut Context<Self>,
    ) {
        let mut paths = self.snapshot.paths.clone();
        let mut placed = false;
        for (key, answer) in answers {
            if self.asked[key.index()] == token {
                paths[key.index()] = answer;
                placed = true;
            }
        }
        if !placed {
            return;
        }
        self.snapshot = Arc::new(SettingsSnapshot {
            paths,
            ..(*self.snapshot).clone()
        });
        cx.emit(SettingsEvent::Changed(Arc::clone(&self.snapshot)));
    }

    /// Starts a transaction on the background executor against the bytes known now.
    fn start_write(&mut self, changes: Vec<(SettingKey, Change)>, cx: &mut Context<Self>) {
        // `set` and `reset` refuse without folders (`FileNotUsable`).
        let Ok(target) = &self.file else {
            self.running = false;
            return;
        };
        let target = target.clone();
        // Reserve the name before dispatch, from the shared per-process sequence.
        let prepared = hbs_files::prepare_save(&target);
        let keys = changes.iter().map(|(key, _)| *key).collect::<Vec<_>>();
        let job = WriteJob {
            target,
            prepared,
            known: self.known.clone(),
            changed_on_disk: self.snapshot.changed_on_disk,
            changes,
        };
        let writing = cx.background_spawn(async move { write_setting(job) });
        // `update` answers `None` when the service was released before the write ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let end = writing.await;
            this.update(cx, |settings, cx| settings.finish_write(&keys, end, cx))
                .ok()
        })
        .detach();
    }

    /// Places the end of a write of `key` (27.20 items 4 and 5) and emits `Changed` once. The
    /// shown value stays the one the user chose. A key with another write waiting stays
    /// `Writing`. A file the compare found changed on disk refuses this write and every write
    /// that waits before the next read, and sets `changed_on_disk`; nothing is written until a
    /// read.
    fn finish_write(&mut self, keys: &[SettingKey], end: WriteEnd, cx: &mut Context<Self>) {
        self.running = false;
        let mut next = (*self.snapshot).clone();
        let mut detail = None;
        let stored = match end {
            WriteEnd::Written(bytes) => {
                self.known = Known::Bytes(bytes);
                Stored::Yes
            }
            WriteEnd::Nothing => Stored::Yes,
            WriteEnd::ReadFirst => Stored::No(WriteRefusal::ChangedOnDisk),
            WriteEnd::Patch(error) => Stored::No(WriteRefusal::Patch(error)),
            WriteEnd::Io(failed) => {
                let stored = Stored::No(WriteRefusal::Io(failed.failure.clone()));
                detail = Some(failed);
                stored
            }
            WriteEnd::ChangedOnDisk => {
                next.changed_on_disk = true;
                while matches!(self.queue.front(), Some(Job::Write(_))) {
                    if let Some(Job::Write(changes)) = self.queue.pop_front() {
                        for (key, _) in changes {
                            next.stored[key.index()] = Stored::No(WriteRefusal::ChangedOnDisk);
                            self.write_failures[key.index()] = None;
                        }
                    }
                }
                Stored::No(WriteRefusal::ChangedOnDisk)
            }
        };
        for key in keys {
            let index = key.index();
            let waits = self.queue.iter().any(|job| {
                matches!(job, Job::Write(changes)
                if changes.iter().any(|(other, _)| other == key))
            });
            next.stored[index] = if waits {
                Stored::Writing
            } else {
                stored.clone()
            };
            self.write_failures[index] = if waits { None } else { detail.clone() };
        }
        self.snapshot = Arc::new(next);
        cx.emit(SettingsEvent::Changed(Arc::clone(&self.snapshot)));
        self.next(cx);
    }
}

/// `WrongKind` for a value of another setting's kind (27.20 item 1.1).
fn refuse_kind(key: SettingKey, value: &SettingValue) -> Result<(), SettingsError> {
    let fits = match value {
        SettingValue::Language(_) => key == SettingKey::Language,
        SettingValue::Mode(_) => key == SettingKey::ThemeMode,
        SettingValue::Depth(_) => key == SettingKey::ButtonDepth,
        SettingValue::Px(_) => matches!(key, SettingKey::UiFontSize | SettingKey::ContentFontSize),
        SettingValue::Path(_) => key.is_path(),
        SettingValue::Flag(_) => key == SettingKey::AgentOperationsWithoutApproval,
    };
    if fits {
        Ok(())
    } else {
        Err(SettingsError::WrongKind)
    }
}

/// `Invalid` for a value that is not one of its setting, by the rules of the read (27.20 item
/// 1.2, 27.7 item 7).
fn refuse_value(value: &SettingValue) -> Result<(), SettingsError> {
    match value {
        SettingValue::Px(px) if !(FONT_PX_MIN..=FONT_PX_MAX).contains(px) => {
            Err(SettingsError::Invalid(SettingFault::OutOfRange {
                min: FONT_PX_MIN,
                max: FONT_PX_MAX,
            }))
        }
        SettingValue::Path(path) if !Path::new(&**path).is_absolute() => {
            Err(SettingsError::Invalid(SettingFault::NotAbsolutePath))
        }
        SettingValue::Language(_)
        | SettingValue::Mode(_)
        | SettingValue::Depth(_)
        | SettingValue::Px(_)
        | SettingValue::Path(_)
        | SettingValue::Flag(_) => Ok(()),
    }
}

/// One write, owned so that it can move to the background executor.
struct WriteJob {
    target: PathBuf,
    prepared: Result<hbs_files::SaveTarget, hbs_files::SaveFailure>,
    known: Known,
    changed_on_disk: bool,
    changes: Vec<(SettingKey, Change)>,
}

/// How a write ended.
enum WriteEnd {
    /// The file holds these bytes now.
    Written(Arc<[u8]>),
    /// A reset of a key the file does not hold: nothing to write, nothing written.
    Nothing,
    /// The compare found a file that is not the one the service knows; nothing written.
    ChangedOnDisk,
    /// A read must come first: the file changed on disk and was not read since, or the last
    /// read found a file that cannot be used. Nothing read or written.
    ReadFirst,
    /// The range patch refused the edit; nothing written.
    Patch(PatchError),
    /// A file operation failed; the file is as it was.
    Io(SettingsWriteFailure),
}

/// One settings transaction (27.20 item 4, ADR 0054): read the file and compare it with the known bytes,
/// make the range patch of contract 23 from those bytes, make the app folder when it is not
/// there, and write the patched bytes with the temporary-file and replace steps of a document
/// save.
///
/// Once the file changed on disk nothing is written before a read (`ux.md` 11), nor after a
/// read that found a file that cannot be used: the bytes the call was made against are gone,
/// so the write is refused as changed on disk without reading the file.
fn write_setting(job: WriteJob) -> WriteEnd {
    let known = match &job.known {
        Known::NoFile => None,
        Known::Bytes(bytes) => Some(&**bytes),
        Known::Unusable => return WriteEnd::ReadFirst,
    };
    if job.changed_on_disk {
        return WriteEnd::ReadFirst;
    }
    let bytes = match compare(&job.target, known) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return WriteEnd::ChangedOnDisk,
        Err(failure) => {
            return WriteEnd::Io(SettingsWriteFailure {
                step: SaveStep::Compare,
                failure,
                leftover: None,
            });
        }
    };
    let mut after = bytes;
    let mut patched = false;
    for (key, change) in &job.changes {
        let name = SETTING_KEYS[key.index()].1;
        let tree = match parse_toml(&after) {
            Ok(tree) => tree,
            Err(error) => unreachable!("known or patched settings must parse: {error:?}"),
        };
        let patch = match (change, tree.root.get(name)) {
            (Change::Set(value), Some(_)) => {
                patch_set_value(&after, &tree, &[name], &scalar(value))
            }
            (Change::Set(value), None) => {
                patch_insert_key(&after, &tree, &[], name, &scalar(value))
            }
            (Change::Reset, Some(_)) => patch_remove_key(&after, &tree, &[name]),
            (Change::Reset, None) => continue,
        };
        match patch {
            Ok(patch) => {
                after.splice(patch.range.start..patch.range.end, patch.text.bytes());
                patched = true;
            }
            Err(error) => return WriteEnd::Patch(error),
        }
    }
    if !patched {
        return WriteEnd::Nothing;
    }
    let baseline = match known {
        Some(bytes) => hbs_files::SaveBaseline::Unchanged {
            bytes,
            missing: hbs_files::MissingFile::Refuse,
        },
        None => hbs_files::SaveBaseline::Absent,
    };
    match disk::save_app_file(job.prepared, &after, baseline) {
        Ok(()) => WriteEnd::Written(after.into()),
        Err(hbs_files::SaveFailure::ChangedOnDisk { .. }) => WriteEnd::ChangedOnDisk,
        Err(hbs_files::SaveFailure::Step {
            step,
            failure,
            leftover,
        }) => WriteEnd::Io(SettingsWriteFailure {
            step,
            failure: failure.into(),
            leftover: leftover.map(Into::into),
        }),
    }
}

/// The bytes of the file at `target` when they are the `known` ones (`None` known: no file),
/// `Ok(None)` when they are not. At most one byte more than the known bytes is read, which is
/// enough to see that the file differs.
fn compare(target: &Path, known: Option<&[u8]>) -> Result<Option<Vec<u8>>, IoFailure> {
    let mut file = match File::open(target) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(known.is_none().then(Vec::new));
        }
        Err(error) => return Err(io_failure(&error)),
    };
    // A file is there where the service knew of none: an empty one too.
    let Some(known) = known else {
        return Ok(None);
    };
    let mut bytes = Vec::with_capacity(known.len());
    (&mut file)
        .take(known.len() as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_failure(&error))?;
    Ok((bytes == known).then_some(bytes))
}

/// The token of a value in the file (27.20 item 4.3): the mode's word and the path as a
/// string, the font size as an integer, setting 11 as `true` or `false`.
fn scalar(value: &SettingValue) -> TomlScalar {
    match value {
        SettingValue::Language(language) => TomlScalar::Text(language.code().into()),
        SettingValue::Mode(mode) => {
            match THEME_MODE_WORDS.iter().find(|(listed, _)| listed == mode) {
                Some((_, word)) => TomlScalar::Text((*word).to_owned()),
                None => unreachable!("THEME_MODE_WORDS names every mode"),
            }
        }
        SettingValue::Depth(depth) => TomlScalar::Text(depth.word().into()),
        SettingValue::Px(px) => TomlScalar::Integer(i128::from(*px)),
        SettingValue::Path(path) => TomlScalar::Text(path.to_string()),
        SettingValue::Flag(flag) => TomlScalar::Bool(*flag),
    }
}

/// What one read of the settings file found, with what a later write compares the file with.
struct FileRead {
    read_only: bool,
    file: SettingsFile,
    known: Known,
    values: [SettingState; SETTING_KEYS.len()],
    unknown: Arc<[UnknownSetting]>,
}

impl FileRead {
    /// A file that cannot be used (27.7 item 5): what the user wrote is not known, and nothing
    /// is written over it.
    fn unusable(file: SettingsFile) -> FileRead {
        FileRead {
            read_only: false,
            file,
            known: Known::Unusable,
            values: SETTING_KEYS.map(|_| SettingState::Unknown),
            unknown: Arc::from([]),
        }
    }
}

/// Reads and decodes the settings file at `path` (27.7 item 4). The size is checked before a
/// byte is read, and the read takes at most one byte more than the limit.
fn read_settings(path: &Path) -> FileRead {
    let unreadable =
        |error: &io::Error| FileRead::unusable(SettingsFile::Unreadable(io_failure(error)));
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return FileRead {
                read_only: false,
                file: SettingsFile::Missing,
                known: Known::NoFile,
                values: SETTING_KEYS.map(|_| SettingState::Unset),
                unknown: Arc::from([]),
            };
        }
        Err(error) => return unreadable(&error),
    };
    let limit = SETTINGS_MAX_BYTES as u64;
    let too_large = |size| FileRead::unusable(SettingsFile::TooLarge { size, limit });
    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => return unreadable(&error),
    };
    let size = metadata.len();
    if size > limit {
        return too_large(size);
    }
    let mut bytes = Vec::new();
    if let Err(error) = (&mut file).take(limit + 1).read_to_end(&mut bytes) {
        return unreadable(&error);
    }
    let read = bytes.len() as u64;
    if read > limit {
        // The file grew while it was read; its size now is at least what was read.
        return match file.metadata() {
            Ok(metadata) => too_large(metadata.len().max(read)),
            Err(error) => unreadable(&error),
        };
    }
    let mut read = decode(&bytes);
    read.read_only = metadata.permissions().readonly();
    read
}

/// The values of a settings text (27.7 items 4, 7, 8): broken when it is not UTF-8 or the
/// stage-1 TOML parser refuses it, else each root key of `SETTING_KEYS` decoded and the other
/// root keys kept in file order.
fn decode(bytes: &[u8]) -> FileRead {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => return FileRead::unusable(SettingsFile::Broken(not_utf8(bytes, &error))),
    };
    let tree = match parse_toml(text.as_bytes()) {
        Ok(tree) => tree,
        // The excerpt of contract 23 at the start of the parser's range (27.21).
        Err(TomlError::Syntax { range, detail, .. }) => {
            return FileRead::unusable(SettingsFile::Broken(BrokenFile::from_bytes(
                bytes, range, detail,
            )));
        }
        // `parse_toml` answers this only for bytes that are not UTF-8 (`hbs_files.md` 3.1).
        Err(TomlError::InvalidUtf8 { valid_up_to }) => {
            unreachable!("parse_toml refused UTF-8 text as not UTF-8 at {valid_up_to}")
        }
    };
    let mut values = SETTING_KEYS.map(|_| SettingState::Unset);
    let mut unknown = Vec::new();
    for entry in &tree.root.entries {
        match SETTING_KEYS
            .iter()
            .find(|(_, file_key, _)| *file_key == entry.key)
        {
            Some((key, _, _)) => values[key.index()] = decode_value(*key, &entry.value, text),
            None => unknown.push(UnknownSetting {
                key: Arc::from(entry.key.as_str()),
                raw: raw(text, entry.value.range),
            }),
        }
    }
    FileRead {
        read_only: false,
        file: SettingsFile::Read,
        known: Known::Bytes(Arc::from(bytes)),
        values,
        unknown: unknown.into(),
    }
}

/// The table of 27.7 item 7 for one key's value.
fn decode_value(key: SettingKey, value: &TreeValue, text: &str) -> SettingState {
    let invalid = |fault| SettingState::Invalid {
        raw: raw(text, value.range),
        fault,
    };
    match (key, &value.kind) {
        (SettingKey::Language, TreeKind::Text(word)) => match Language::parse(word) {
            Some(language) => SettingState::Set(SettingValue::Language(language)),
            None => invalid(SettingFault::UnknownLanguage),
        },
        (SettingKey::ButtonDepth, TreeKind::Text(word)) => match ButtonDepthSetting::parse(word) {
            Some(depth) => SettingState::Set(SettingValue::Depth(depth)),
            None => invalid(SettingFault::UnknownDepth),
        },
        (SettingKey::ThemeMode, TreeKind::Text(word)) => match THEME_MODE_WORDS
            .iter()
            .find(|(_, listed)| *listed == word.as_str())
        {
            Some((mode, _)) => SettingState::Set(SettingValue::Mode(*mode)),
            None => invalid(SettingFault::UnknownWord),
        },
        (SettingKey::UiFontSize | SettingKey::ContentFontSize, TreeKind::Integer(size)) => {
            match u32::try_from(*size) {
                Ok(px) if (FONT_PX_MIN..=FONT_PX_MAX).contains(&px) => {
                    SettingState::Set(SettingValue::Px(px))
                }
                _ => invalid(SettingFault::OutOfRange {
                    min: FONT_PX_MIN,
                    max: FONT_PX_MAX,
                }),
            }
        }
        // Setting 11 takes a TOML boolean only: the text `"true"` and an integer are of the
        // wrong type (contract 59 4.2).
        (SettingKey::AgentOperationsWithoutApproval, TreeKind::Bool(flag)) => {
            SettingState::Set(SettingValue::Flag(*flag))
        }
        (key, TreeKind::Text(path)) if key.is_path() => {
            if Path::new(path).is_absolute() {
                SettingState::Set(SettingValue::Path(Arc::from(path.as_str())))
            } else {
                invalid(SettingFault::NotAbsolutePath)
            }
        }
        _ => invalid(SettingFault::WrongType),
    }
}

/// The value as written: the bytes of the range the tree gave (quotes included).
fn raw(text: &str, range: ByteRange) -> Arc<str> {
    Arc::from(&text[range.start..range.end])
}

/// A settings file that is not UTF-8: the bytes from the first one that is not, and the text
/// of the UTF-8 decoder (`std::str::Utf8Error`), shown as it is.
fn not_utf8(bytes: &[u8], error: &Utf8Error) -> BrokenFile {
    let start = error.valid_up_to();
    let end = error.error_len().map_or(bytes.len(), |len| start + len);
    BrokenFile::from_bytes(bytes, Some(ByteRange { start, end }), error.to_string())
}

/// The one question about a path setting's value (27.7 item 9).
fn path_use(path: &Path) -> PathUse {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => PathUse::Usable,
        Ok(_) => PathUse::Unavailable(PathReason::NotAFile),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            PathUse::Unavailable(PathReason::Missing)
        }
        Err(error) => PathUse::Unavailable(PathReason::Io(io_failure(&error))),
    }
}
