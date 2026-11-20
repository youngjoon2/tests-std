//! The app settings: the eight of `quality-rules.md` 2, read from one TOML file (contract 27
//! row a; S2-CG plan 4.2 "settings", 4.3 items 29 to 33, OD-16). Writing them is row a2.
//!
//! The value types, the tables and `Settings::new` are real. Reading the file is a skeleton
//! until package S2-G3: `reload` changes nothing, so a service whose folders are known stays
//! `SettingsFile::NotRead`.

use std::sync::Arc;

use gpui::{Context, EventEmitter};
use hbs_text::ByteRange;

use crate::{AppFolders, FolderError, IoFailure};

/// The name of the settings file in the roaming folder (OD-16).
pub const SETTINGS_FILE: &str = "settings.toml";

/// The largest settings file that is read, in bytes. A larger one is
/// `SettingsFile::TooLarge` and is not parsed ([ours]).
pub const SETTINGS_MAX_BYTES: usize = 1 << 20;

/// One of the eight settings, in the order of the rows of `quality-rules.md` 2 (rows 2 to 9).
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
pub const SETTING_KEYS: [(SettingKey, &str, u8); 8] = [
    (SettingKey::ClaudePath, "claude_path", 2),
    (SettingKey::CodexNodePath, "codex_node_path", 3),
    (SettingKey::CodexEntryPath, "codex_entry_path", 4),
    (SettingKey::CopilotPath, "copilot_path", 5),
    (SettingKey::ThemeMode, "theme_mode", 6),
    (SettingKey::UiFontSize, "ui_font_size", 7),
    (SettingKey::ContentFontSize, "content_font_size", 8),
    (SettingKey::CodexCliPath, "codex_cli_path", 9),
];

/// The UI font size when the setting is unset or invalid (row 7).
pub const UI_FONT_DEFAULT: u32 = 16;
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
pub const THEME_MODE_DEFAULT: ThemeModeSetting = ThemeModeSetting::System;

/// A value of a setting as the file gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    Mode(ThemeModeSetting),
    /// A font size in pixels, within `FONT_PX_MIN..=FONT_PX_MAX`.
    Px(u32),
    /// An absolute path, as written (escapes resolved).
    Path(Arc<str>),
}

/// Why a value in the file is not a value of its setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingFault {
    /// The value is not of the setting's TOML type (a string for paths and the mode, an
    /// integer for sizes).
    WrongType,
    /// An integer outside `min..=max`.
    OutOfRange { min: u32, max: u32 },
    /// A mode word that is not one of `THEME_MODE_WORDS`.
    UnknownWord,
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

/// Why a write of a setting did not store it (the writes are row a2).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteRefusal {
    Io(IoFailure),
    /// The file changed on disk since this service last read or wrote it; nothing was written.
    ChangedOnDisk,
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

/// A settings file the TOML parser refused (a syntax error, a key written twice).
///
/// The range and the text are the parser's (`hbs_files::TomlError::Syntax`, not part of
/// contract 16): two `BrokenFile` values are always equal, so that a snapshot compares
/// without them.
#[derive(Clone, Debug)]
pub struct BrokenFile {
    range: Option<ByteRange>,
    detail: Arc<str>,
}

impl BrokenFile {
    /// A broken file with the parser's range and text.
    pub fn new(range: Option<ByteRange>, detail: impl Into<Arc<str>>) -> BrokenFile {
        BrokenFile {
            range,
            detail: detail.into(),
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
}

impl PartialEq for BrokenFile {
    fn eq(&self, _other: &BrokenFile) -> bool {
        true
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

/// A key of the file that is not one of the eight, kept and shown as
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
    pub values: [SettingState; 8],
    pub stored: [Stored; 8],
    pub paths: [PathUse; 8],
    /// The keys that are not one of the eight, in file order.
    pub unknown: Arc<[UnknownSetting]>,
}

/// What the settings service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsEvent {
    Changed(Arc<SettingsSnapshot>),
}

/// The settings of the app, as a gpui entity. It never polls (PF-4) and never calls `notify`.
pub struct Settings {
    /// Package S2-G3 reads `SETTINGS_FILE` in the roaming folder.
    _folders: Result<AppFolders, FolderError>,
    snapshot: Arc<SettingsSnapshot>,
}

impl EventEmitter<SettingsEvent> for Settings {}

impl Settings {
    /// A service over `folders`. With folders, the snapshot is "not read yet" until the first
    /// read ends: every value `Unknown`, path keys `NotChecked`. Without folders the file can
    /// never be read: `SettingsFile::NoFolder`, every value `Unknown`, path keys
    /// `Unavailable(SettingError)`.
    pub fn new(folders: Result<AppFolders, FolderError>, _cx: &mut Context<Self>) -> Self {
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
        Settings {
            _folders: folders,
            snapshot: Arc::new(SettingsSnapshot {
                file,
                changed_on_disk: false,
                values: SETTING_KEYS.map(|_| SettingState::Unknown),
                stored: SETTING_KEYS.map(|_| Stored::Yes),
                paths,
                unknown: Arc::from([]),
            }),
        }
    }

    /// The current snapshot; the same `Arc` until it changes.
    pub fn snapshot(&self) -> Arc<SettingsSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// Reads the settings file again on the background executor.
    ///
    /// Skeleton: changes nothing and emits nothing (package S2-G3).
    pub fn reload(&mut self, _cx: &mut Context<Self>) {}
}
