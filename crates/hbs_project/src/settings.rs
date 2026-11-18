//! Settings have their own lossless JSON document and serial background worker.
//! No process is executed; path availability is only a filesystem observation.
mod document;
mod service;
mod storage;
pub use service::{SettingsOperation, SettingsService};
use std::{path::PathBuf, sync::Arc};
pub use storage::known_folders;

/// ST-3: nine small settings need little space; 1 MiB permits thousands of
/// unknown entries while bounding retained bytes and JSON parsing memory.
pub const MAX_SETTINGS_BYTES: usize = 1024 * 1024;
/// The UI kit owns the range. A cross-package test compares every boundary.
pub const FONT_MIN: i32 = 12;
pub const FONT_MAX: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKey {
    Theme,
    UiFont,
    ContentFont,
    Hilbench,
    Claude,
    CodexNode,
    CodexEntry,
    Copilot,
    CodexCli,
}
impl SettingKey {
    pub const ALL: [Self; 9] = [
        Self::Theme,
        Self::UiFont,
        Self::ContentFont,
        Self::Hilbench,
        Self::Claude,
        Self::CodexNode,
        Self::CodexEntry,
        Self::Copilot,
        Self::CodexCli,
    ];
    /// Display/observation order; item indices retain the original eight keys.
    pub const PATHS: [Self; 6] = [
        Self::Hilbench,
        Self::Claude,
        Self::CodexNode,
        Self::CodexEntry,
        Self::CodexCli,
        Self::Copilot,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::UiFont => "ui_font_size",
            Self::ContentFont => "buffer_font_size",
            Self::Hilbench => "hilbench_path",
            Self::Claude => "claude_path",
            Self::CodexNode => "codex_node_path",
            Self::CodexEntry => "codex_entry_path",
            Self::Copilot => "copilot_path",
            Self::CodexCli => "codex_cli_path",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Theme => "테마 모드",
            Self::UiFont => "UI 글꼴 크기",
            Self::ContentFont => "내용 글꼴 크기",
            Self::Hilbench => "hilbench",
            Self::Claude => "Claude",
            Self::CodexNode => "Codex node.exe",
            Self::CodexEntry => "Codex 진입 파일",
            Self::Copilot => "Copilot",
            Self::CodexCli => "Codex CLI 실행 파일",
        }
    }
    pub fn is_path(self) -> bool {
        self.index() >= Self::Hilbench.index()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTheme {
    System,
    Light,
    Dark,
}
impl SettingsTheme {
    pub fn text(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    Theme(SettingsTheme),
    Font(i32),
    Path(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    Syntax,
    Utf8,
    TooLarge,
    DuplicateKey,
    TopLevel,
    InvalidValue,
    UnknownValue,
    InvalidPath,
    Io,
    NotFile,
    Location,
    Closed,
    Blocked,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsProblem {
    pub kind: ProblemKind,
    pub message: String,
    pub line: Option<usize>,
    pub excerpt: Option<String>,
}
impl SettingsProblem {
    fn new(kind: ProblemKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            line: None,
            excerpt: None,
        }
    }
    pub fn location(message: impl Into<String>) -> Self {
        Self::new(ProblemKind::Location, message)
    }
    pub fn description(&self) -> String {
        let mut text = self.message.clone();
        if let Some(line) = self.line {
            text.push_str(&format!(" · {line}줄"));
        }
        if let Some(excerpt) = &self.excerpt {
            text.push_str(&format!(" · {excerpt}"));
        }
        text
    }
}
impl std::fmt::Display for SettingsProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.description())
    }
}
impl std::error::Error for SettingsProblem {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemState {
    Loading,
    Empty,
    Value(SettingValue),
    Invalid {
        raw: Arc<str>,
        problem: SettingsProblem,
    },
    FileError(SettingsProblem),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsFileState {
    Loading,
    Missing,
    Ready,
    Broken(SettingsProblem),
    Unavailable(SettingsProblem),
    LocationUnavailable(SettingsProblem),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveState {
    Unchanged,
    Saving,
    Saved,
    NotSaved(SettingsProblem),
    ExternalChange,
    ReloadDiscarded,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathState {
    Checking,
    FilePresent {
        path: PathBuf,
        default_location: bool,
    },
    Unavailable {
        path: Option<PathBuf>,
        reason: String,
    },
}
impl PathState {
    pub fn available(&self) -> bool {
        matches!(self, Self::FilePresent { .. })
    }
}
/// Filesystem observations only: no identity, execution or adapter validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodexAvailability {
    FilesPresent,
    /// Every non-present path, in node/entry/CLI order, with its existing state.
    Unavailable {
        paths: Vec<(SettingKey, PathState)>,
    },
}
#[derive(Clone, Debug)]
pub struct UnknownSetting {
    pub key: Arc<str>,
    pub raw: Arc<str>,
}
#[derive(Clone, Debug)]
pub struct SettingsSnapshot {
    pub revision: u64,
    pub file_path: Result<PathBuf, SettingsProblem>,
    pub file: SettingsFileState,
    pub items: [ItemState; SettingKey::ALL.len()],
    pub paths: [PathState; SettingKey::PATHS.len()],
    pub unknown: Arc<[UnknownSetting]>,
    pub save: SaveState,
    pub item_save: [SaveState; SettingKey::ALL.len()],
}
impl SettingsSnapshot {
    pub fn item(&self, key: SettingKey) -> &ItemState {
        &self.items[key.index()]
    }
    pub fn path(&self, key: SettingKey) -> Option<&PathState> {
        SettingKey::PATHS
            .iter()
            .position(|candidate| *candidate == key)
            .map(|i| &self.paths[i])
    }
    /// IO-free; reflects the last read or individual path edit, not a live check.
    pub fn codex_availability(&self) -> CodexAvailability {
        let paths: Vec<_> = SettingKey::PATHS
            .into_iter()
            .zip(&self.paths)
            .filter(|(key, state)| {
                matches!(
                    key,
                    SettingKey::CodexNode | SettingKey::CodexEntry | SettingKey::CodexCli
                ) && !state.available()
            })
            .map(|(key, state)| (key, state.clone()))
            .collect();
        if paths.is_empty() {
            CodexAvailability::FilesPresent
        } else {
            CodexAvailability::Unavailable { paths }
        }
    }
    pub fn editable(&self) -> bool {
        matches!(
            self.file,
            SettingsFileState::Ready
                | SettingsFileState::Missing
                | SettingsFileState::LocationUnavailable(_)
        )
    }
    pub fn theme(&self) -> SettingsTheme {
        match self.item(SettingKey::Theme) {
            ItemState::Value(SettingValue::Theme(value)) => *value,
            _ => SettingsTheme::System,
        }
    }
    /// Explicit appearance exception (ADR 0009 M4), never path fallback.
    pub fn font(&self, key: SettingKey) -> i32 {
        match self.item(key) {
            ItemState::Value(SettingValue::Font(value)) => *value,
            _ => {
                if key == SettingKey::ContentFont {
                    15
                } else {
                    16
                }
            }
        }
    }
    fn loading(locations: &SettingsLocations) -> Self {
        Self {
            revision: 0,
            file_path: locations
                .settings_directory
                .clone()
                .map(|p| p.join("settings.json")),
            file: SettingsFileState::Loading,
            items: std::array::from_fn(|_| ItemState::Loading),
            paths: std::array::from_fn(|_| PathState::Checking),
            unknown: Arc::from([]),
            save: SaveState::Unchanged,
            item_save: std::array::from_fn(|_| SaveState::Unchanged),
        }
    }
}
/// Supply directories explicitly; tests/examples must never call known_folders.
#[derive(Clone, Debug)]
pub struct SettingsLocations {
    /// The hbstudio directory, not its parent.
    pub settings_directory: Result<PathBuf, SettingsProblem>,
    pub local_app_data: Result<PathBuf, SettingsProblem>,
}

#[derive(Clone, Debug)]
pub enum SettingsCommand {
    Reload,
    Set(SettingKey, Option<SettingValue>),
    /// Evaluated after prior queued edits, so rapid clicks cannot lose a step.
    StepFont(SettingKey, i32),
}

pub mod fixtures {
    /// Handwritten, entirely fake paths for consumers (T067 decisions 10/12).
    pub const ALL: &str = r#"{"theme":"dark","ui_font_size":17,"buffer_font_size":18,"hilbench_path":"C:\\FAKE-ONLY\\가짜 폴더\\hilbench.exe","claude_path":"C:\\FAKE-ONLY\\claude.exe","codex_node_path":"C:\\FAKE-ONLY\\node.exe","codex_entry_path":"C:\\FAKE-ONLY\\entry.js","copilot_path":"C:\\FAKE-ONLY\\copilot.exe","codex_cli_path":"C:\\FAKE-ONLY\\codex.exe"}"#;
}

#[cfg(test)]
mod tests;
