//! Settings texts and the snapshot each read gives (contract 27 row a; S2-CG plan 4.5
//! `settings.rs`). Read by the workspace tests, the settings view and the assembly.
//!
//! Each text is LF-only TOML. The expected snapshot is the one the first `Changed` event after
//! a read of that text carries: path keys whose value is set are `NotChecked` (the question
//! about the path comes after the read), `stored` is `Yes` everywhere, `changed_on_disk` is
//! false. The arrays are in the order of `SETTING_KEYS`: Claude, Codex `node.exe`, Codex entry
//! file, Copilot, theme mode, UI font size, content font size, Codex CLI, language, the approval of AI
//! operations (setting 11), and button depth (setting 12).
//!
//! The paths are invented (`C:\hbs-fixture\...`). A read makes the service ask the disk about
//! each set path (`hbs_workspace.md` 27.7 item 9); these snapshots are the ones before that
//! answer, so they do not depend on the disk, and no test pins the answer for these paths.
//!
//! A broken text's `BrokenFile` here carries no excerpt (`BrokenFile::new`). From contract 27
//! row a2 the equality of `BrokenFile` compares the line and the column of its excerpt
//! (27.21), so a read snapshot of these texts equals the expected one once its `file` is set
//! aside; the excerpts are `broken_cases()` of `settings_write.rs`.

use std::sync::Arc;

use crate::{
    BrokenFile, PathReason, PathUse, SettingFault, SettingState, SettingValue, SettingsFile,
    SettingsSnapshot, Stored, ThemeModeSetting, UnknownSetting,
};

/// All eleven keys with valid values, in the order of `SETTING_KEYS`.
pub const SETTINGS_ALL_KEYS: &[u8] = concat!(
    r"claude_path = 'C:\hbs-fixture\agents\claude.exe'",
    "\n",
    r"codex_node_path = 'C:\hbs-fixture\agents\node.exe'",
    "\n",
    r"codex_entry_path = 'C:\hbs-fixture\agents\codex\bin\codex.js'",
    "\n",
    r"copilot_path = 'C:\hbs-fixture\agents\copilot.exe'",
    "\n",
    "theme_mode = \"dark\"\n",
    "ui_font_size = 18\n",
    "content_font_size = 14\n",
    r"codex_cli_path = 'C:\hbs-fixture\agents\codex.exe'",
    "\n",
    "language = \"ko\"\n",
    "agent_operations_without_approval = true\n",
    "button_depth = \"bevel\"\n",
)
.as_bytes();

/// Two keys among comments (a comment line with Hangul, a comment after a value, an empty
/// line) and a key that is not one of the eleven (`buffer_font_size`, a Zed setting).
pub const SETTINGS_COMMENTS_UNKNOWN: &[u8] = concat!(
    "# hbstudio 설정. 주석과 모르는 키는 그대로 남는다.\n",
    "theme_mode = \"light\" # 밝은 테마\n",
    "\n",
    "# 이 버전이 모르는 키\n",
    "buffer_font_size = 14\n",
    "ui_font_size = 16\n",
)
.as_bytes();

/// A mode word that is not one of the three, beside a valid font size.
pub const SETTINGS_INVALID_MODE: &[u8] =
    concat!("theme_mode = \"sepia\"\n", "ui_font_size = 16\n").as_bytes();

/// Both font sizes outside 12 to 24, one above and one below.
pub const SETTINGS_FONT_OUT_OF_RANGE: &[u8] =
    concat!("ui_font_size = 40\n", "content_font_size = 11\n").as_bytes();

/// Values of the wrong TOML type (an integer mode, a string size, a float size, a boolean
/// path) and a relative path.
pub const SETTINGS_WRONG_TYPES: &[u8] = concat!(
    "theme_mode = 1\n",
    "ui_font_size = \"16\"\n",
    "content_font_size = 15.5\n",
    r"claude_path = 'agents\claude.exe'",
    "\n",
    "copilot_path = true\n",
)
.as_bytes();

/// A key written twice (FB-9): the file is broken.
pub const SETTINGS_DUPLICATE_KEY: &[u8] =
    concat!("ui_font_size = 16\n", "ui_font_size = 18\n").as_bytes();

/// A string that is never closed: the file is broken.
pub const SETTINGS_SYNTAX_ERROR: &[u8] =
    concat!("theme_mode = \"dark\n", "ui_font_size = 16\n").as_bytes();

/// One settings text and the snapshot a read of it gives.
#[derive(Clone, Debug)]
pub struct SettingsCase {
    pub name: &'static str,
    pub text: &'static [u8],
    pub expected: SettingsSnapshot,
}

/// The seven texts above with their snapshots, in the order the constants are declared.
pub fn settings_cases() -> Vec<SettingsCase> {
    vec![
        SettingsCase {
            name: "all_keys",
            text: SETTINGS_ALL_KEYS,
            expected: read(
                [
                    path(r"C:\hbs-fixture\agents\claude.exe"),
                    path(r"C:\hbs-fixture\agents\node.exe"),
                    path(r"C:\hbs-fixture\agents\codex\bin\codex.js"),
                    path(r"C:\hbs-fixture\agents\copilot.exe"),
                    SettingState::Set(SettingValue::Mode(ThemeModeSetting::Dark)),
                    SettingState::Set(SettingValue::Px(18)),
                    SettingState::Set(SettingValue::Px(14)),
                    path(r"C:\hbs-fixture\agents\codex.exe"),
                    SettingState::Set(SettingValue::Language(crate::Language::Korean)),
                    SettingState::Set(SettingValue::Flag(true)),
                    SettingState::Set(SettingValue::Depth(crate::ButtonDepthSetting::Bevel)),
                ],
                [
                    PathUse::NotChecked,
                    PathUse::NotChecked,
                    PathUse::NotChecked,
                    PathUse::NotChecked,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::NotChecked,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                ],
                &[],
            ),
        },
        SettingsCase {
            name: "comments_unknown",
            text: SETTINGS_COMMENTS_UNKNOWN,
            expected: read(
                [
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Set(SettingValue::Mode(ThemeModeSetting::Light)),
                    SettingState::Set(SettingValue::Px(16)),
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                ],
                EMPTY_PATHS,
                &[("buffer_font_size", "14")],
            ),
        },
        SettingsCase {
            name: "invalid_mode",
            text: SETTINGS_INVALID_MODE,
            expected: read(
                [
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    invalid("\"sepia\"", SettingFault::UnknownWord),
                    SettingState::Set(SettingValue::Px(16)),
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                ],
                EMPTY_PATHS,
                &[],
            ),
        },
        SettingsCase {
            name: "font_out_of_range",
            text: SETTINGS_FONT_OUT_OF_RANGE,
            expected: read(
                [
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    invalid("40", FONT_RANGE),
                    invalid("11", FONT_RANGE),
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                ],
                EMPTY_PATHS,
                &[],
            ),
        },
        SettingsCase {
            name: "wrong_types",
            text: SETTINGS_WRONG_TYPES,
            expected: read(
                [
                    invalid(r"'agents\claude.exe'", SettingFault::NotAbsolutePath),
                    SettingState::Unset,
                    SettingState::Unset,
                    invalid("true", SettingFault::WrongType),
                    invalid("1", SettingFault::WrongType),
                    invalid("\"16\"", SettingFault::WrongType),
                    invalid("15.5", SettingFault::WrongType),
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                    SettingState::Unset,
                ],
                [
                    PathUse::Unavailable(PathReason::SettingError),
                    PathUse::Unavailable(PathReason::Empty),
                    PathUse::Unavailable(PathReason::Empty),
                    PathUse::Unavailable(PathReason::SettingError),
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::Unavailable(PathReason::Empty),
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                    PathUse::NotAPathKey,
                ],
                &[],
            ),
        },
        SettingsCase {
            name: "duplicate_key",
            text: SETTINGS_DUPLICATE_KEY,
            expected: broken(),
        },
        SettingsCase {
            name: "syntax_error",
            text: SETTINGS_SYNTAX_ERROR,
            expected: broken(),
        },
    ]
}

/// The snapshot of a service whose folders are known, before its first read ends: every value
/// `Unknown`, path keys `NotChecked`.
pub fn snapshot_not_read() -> SettingsSnapshot {
    SettingsSnapshot {
        file: SettingsFile::NotRead,
        changed_on_disk: false,
        values: [
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
        ],
        stored: ALL_STORED,
        paths: [
            PathUse::NotChecked,
            PathUse::NotChecked,
            PathUse::NotChecked,
            PathUse::NotChecked,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::NotChecked,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
        ],
        unknown: Arc::from([]),
    }
}

/// The range of both font sizes.
const FONT_RANGE: SettingFault = SettingFault::OutOfRange { min: 12, max: 24 };

const ALL_STORED: [Stored; 11] = [
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
    Stored::Yes,
];

/// The path uses of a text that sets no path key.
const EMPTY_PATHS: [PathUse; 11] = [
    PathUse::Unavailable(PathReason::Empty),
    PathUse::Unavailable(PathReason::Empty),
    PathUse::Unavailable(PathReason::Empty),
    PathUse::Unavailable(PathReason::Empty),
    PathUse::NotAPathKey,
    PathUse::NotAPathKey,
    PathUse::NotAPathKey,
    PathUse::Unavailable(PathReason::Empty),
    PathUse::NotAPathKey,
    PathUse::NotAPathKey,
    PathUse::NotAPathKey,
];

fn path(text: &str) -> SettingState {
    SettingState::Set(SettingValue::Path(Arc::from(text)))
}

fn invalid(raw: &str, fault: SettingFault) -> SettingState {
    SettingState::Invalid {
        raw: Arc::from(raw),
        fault,
    }
}

/// A file that was read and decoded.
fn read(
    values: [SettingState; 11],
    paths: [PathUse; 11],
    unknown: &[(&str, &str)],
) -> SettingsSnapshot {
    SettingsSnapshot {
        file: SettingsFile::Read,
        changed_on_disk: false,
        values,
        stored: ALL_STORED,
        paths,
        unknown: unknown
            .iter()
            .map(|&(key, raw)| UnknownSetting {
                key: Arc::from(key),
                raw: Arc::from(raw),
            })
            .collect(),
    }
}

/// A broken file: every value `Unknown`, path keys `Unavailable(SettingError)`, no unknown
/// key. Its `BrokenFile` has no excerpt; the excerpt of a read one is `broken_cases()` (27.21).
fn broken() -> SettingsSnapshot {
    SettingsSnapshot {
        file: SettingsFile::Broken(BrokenFile::new(None, "")),
        changed_on_disk: false,
        values: [
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
            SettingState::Unknown,
        ],
        stored: ALL_STORED,
        paths: [
            PathUse::Unavailable(PathReason::SettingError),
            PathUse::Unavailable(PathReason::SettingError),
            PathUse::Unavailable(PathReason::SettingError),
            PathUse::Unavailable(PathReason::SettingError),
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::Unavailable(PathReason::SettingError),
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
            PathUse::NotAPathKey,
        ],
        unknown: Arc::from([]),
    }
}
