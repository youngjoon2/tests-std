//! The settings surface that works in the skeleton (`hbs_workspace.md` 27.7): the tables with
//! their copy and evidence tests (S2-CG plan 4.6: `SETTING_KEYS` against `quality-rules.md` 2
//! read with `include_str!`), the font bounds against the kit's, `BrokenFile`, and
//! `Settings::new`.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_text::ByteRange;
use hbs_workspace::fixtures::snapshot_not_read;
use hbs_workspace::{
    AppFolders, BrokenFile, CONTENT_FONT_DEFAULT, FONT_PX_MAX, FONT_PX_MIN, FolderError,
    KnownFolder, PathReason, PathUse, SETTING_KEYS, SETTINGS_FILE, SETTINGS_MAX_BYTES,
    SettingFault, SettingKey, SettingState, SettingValue, Settings, SettingsEvent, SettingsFile,
    SettingsSnapshot, Stored, THEME_MODE_DEFAULT, THEME_MODE_WORDS, ThemeModeSetting,
    UI_FONT_DEFAULT, UnknownSetting, WriteRefusal,
};

use super::{copied, hashed, shared_between_threads, value};

const QUALITY_RULES: &str = include_str!("../../../../../docs/architecture/quality-rules.md");
const KIT: &str = include_str!("../../../../../docs/interfaces/hbs_ui.md");
const UX: &str = include_str!("../../../../../docs/spec/ux.md");

/// What a row of the settings table holds, as this test reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Path,
    Mode,
    Depth,
    Language,
    Px(u32),
    /// Setting 11: a TOML boolean, off when empty.
    Flag,
}

/// The settings, hand-copied from `quality-rules.md` 2: key, row, the name in the table, and
/// what the value is.
const ROWS: [(SettingKey, u8, &str, Kind); 11] = [
    (
        SettingKey::ClaudePath,
        2,
        "Claude의 실행 파일 경로",
        Kind::Path,
    ),
    (
        SettingKey::CodexNodePath,
        3,
        "Codex의 `node.exe` 경로",
        Kind::Path,
    ),
    (
        SettingKey::CodexEntryPath,
        4,
        "Codex의 진입 파일(`.js`) 경로",
        Kind::Path,
    ),
    (
        SettingKey::CopilotPath,
        5,
        "Copilot의 실행 파일 경로",
        Kind::Path,
    ),
    (SettingKey::ThemeMode, 6, "테마 모드", Kind::Mode),
    (SettingKey::UiFontSize, 7, "UI 글꼴 크기", Kind::Px(14)),
    (
        SettingKey::ContentFontSize,
        8,
        "내용 글꼴 크기",
        Kind::Px(15),
    ),
    (
        SettingKey::CodexCliPath,
        9,
        "Codex의 CLI 실행 파일 경로",
        Kind::Path,
    ),
    (SettingKey::Language, 10, "화면 언어", Kind::Language),
    (
        SettingKey::AgentOperationsWithoutApproval,
        11,
        "AI 조작을 승인 없이 진행",
        Kind::Flag,
    ),
    (SettingKey::ButtonDepth, 12, "단추 입체감", Kind::Depth),
];

/// The file keys of `quality-rules.md` 2, hand-copied: the key in backticks and the row it is
/// paired with.
const FILE_KEYS: [(&str, u8); 11] = [
    ("claude_path", 2),
    ("codex_node_path", 3),
    ("codex_entry_path", 4),
    ("copilot_path", 5),
    ("theme_mode", 6),
    ("ui_font_size", 7),
    ("content_font_size", 8),
    ("codex_cli_path", 9),
    ("language", 10),
    ("agent_operations_without_approval", 11),
    ("button_depth", 12),
];

/// The rows of the settings table of `quality-rules.md` 2: number and the other cells.
fn table_rows() -> Vec<(u8, Vec<String>)> {
    let Some(start) = QUALITY_RULES.find("## 2. 설정 (ST)") else {
        panic!("quality-rules.md has no section 2");
    };
    let section = &QUALITY_RULES[start..];
    let end = section.find("\n## 3.").unwrap_or(section.len());
    section[..end]
        .lines()
        .filter_map(|line| {
            let cells: Vec<String> = line
                .strip_prefix('|')?
                .strip_suffix('|')?
                .split('|')
                .map(|cell| cell.trim().to_owned())
                .collect();
            let number: u8 = cells.first()?.parse().ok()?;
            Some((number, cells[1..].to_vec()))
        })
        .collect()
}

#[test]
fn the_settings_types_are_comparable_values() {
    value::<SettingKey>();
    value::<ThemeModeSetting>();
    value::<SettingValue>();
    value::<SettingFault>();
    value::<SettingState>();
    value::<WriteRefusal>();
    value::<Stored>();
    value::<PathReason>();
    value::<PathUse>();
    value::<BrokenFile>();
    value::<SettingsFile>();
    value::<UnknownSetting>();
    value::<SettingsSnapshot>();
    value::<SettingsEvent>();
    value::<AppFolders>();
    value::<FolderError>();
    // The folder a failed known-folder call asked for (S2-G3b, 27.27), passed on from
    // `hbs_files`.
    copied::<KnownFolder>();
    hashed::<KnownFolder>();
    copied::<SettingKey>();
    copied::<ThemeModeSetting>();
    hashed::<SettingKey>();
    shared_between_threads::<SettingsSnapshot>();
}

/// The copy test of `SETTING_KEYS`: the keys in row order, the file keys of this contract,
/// the rows; `index` is the position and `is_path` the five path rows. Setting 11 is the last
/// (package AIC-S) and is no path.
#[test]
fn setting_keys_are_the_eleven_settings_in_row_order() {
    assert_eq!(
        SETTING_KEYS,
        [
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
        ]
    );
    for (position, (key, _, row)) in SETTING_KEYS.into_iter().enumerate() {
        assert_eq!(key.index(), position);
        assert_eq!(key.is_path(), [2, 3, 4, 5, 9].contains(&row), "{key:?}");
    }
}

/// The evidence test: the table of `quality-rules.md` 2 has rows 1 to 11, row 1 removed, and
/// each other row is the setting `SETTING_KEYS` gives that number, with a file path, the
/// three mode words, whole pixels and the defaults 16 and 15, or `true` / `false` off when
/// empty and at once (setting 11). Catches a row of the table that `SETTING_KEYS` lacks (the
/// number cell `11(계약 59)` read no row 11 before package AIC-S) and a key with another row.
#[test]
fn setting_keys_are_the_rows_of_the_quality_rules_table() {
    let rows = table_rows();
    let numbers: Vec<u8> = rows.iter().map(|(number, _)| *number).collect();
    assert_eq!(numbers, (1..=12).collect::<Vec<u8>>());
    assert_eq!(ROWS.len(), SETTING_KEYS.len());
    assert!(rows[0].1[0].starts_with("(없앰"), "{:?}", rows[0]);
    for ((key, row, name, kind), (listed, _, listed_row)) in ROWS.into_iter().zip(SETTING_KEYS) {
        assert_eq!((key, row), (listed, listed_row));
        let cells = &rows[usize::from(row) - 1].1;
        assert_eq!(cells[0], name, "row {row}");
        match kind {
            Kind::Path => assert!(cells[1].starts_with("파일 경로"), "row {row}: {cells:?}"),
            Kind::Mode => {
                let words: Vec<&str> = THEME_MODE_WORDS.iter().map(|(_, word)| *word).collect();
                let listed: Vec<&str> =
                    cells[1].split(" / ").map(|w| w.trim_matches('`')).collect();
                assert_eq!(listed, words, "row {row}");
                let default = THEME_MODE_WORDS
                    .iter()
                    .find(|(mode, _)| *mode == THEME_MODE_DEFAULT)
                    .map(|(_, word)| format!("`{word}`."));
                assert!(
                    default.is_some_and(|default| cells[2].starts_with(&default)),
                    "row {row}: {cells:?}"
                );
            }
            Kind::Depth => {
                assert_eq!(cells[1], "`flat` / `bevel` / `soft_shadow` / `gradient`");
                assert!(cells[2].starts_with("`soft_shadow`"));
                assert_eq!(cells[3], "즉시");
            }
            Kind::Language => {
                assert_eq!(cells[1], "`en` / `ko`");
                assert_eq!(cells[2], "`en`. 영어");
                assert_eq!(cells[3], "즉시");
            }
            Kind::Px(default) => {
                assert_eq!(cells[1], "정수 px", "row {row}");
                assert_eq!(cells[2], default.to_string(), "row {row}");
            }
            Kind::Flag => {
                assert_eq!(cells[1], "`true` / `false`", "row {row}");
                assert!(
                    cells[2].starts_with("`false`. 꺼짐"),
                    "row {row}: {cells:?}"
                );
                assert!(cells[3].starts_with("즉시"), "row {row}: {cells:?}");
            }
        }
    }
    assert_eq!(UI_FONT_DEFAULT, 14);
    assert_eq!(CONTENT_FONT_DEFAULT, 15);
}

/// The evidence test of the file keys: the table "파일의 키" of `quality-rules.md` 2 pairs each
/// key of `SETTING_KEYS` with its row, in its order, and holds no other key; the bullet
/// "파일의 키" of `ux.md` 11 names each key with its row. Catches a file key `SETTING_KEYS`
/// spells otherwise than the documents, or pairs with another row.
#[test]
fn the_file_keys_are_those_of_the_quality_rules_and_ux() {
    let Some(start) = QUALITY_RULES.find("| 파일의 키 | 설정(위 표의 번호) |") else {
        panic!("quality-rules.md has no table of file keys");
    };
    let listed: Vec<(String, u8)> = QUALITY_RULES[start..]
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let key = cells[1].trim_matches('`').to_owned();
            let number: String = cells[2].chars().take_while(char::is_ascii_digit).collect();
            match number.parse() {
                Ok(number) => (key, number),
                Err(error) => panic!("{line}: {error}"),
            }
        })
        .collect();
    let expected: Vec<(String, u8)> = FILE_KEYS
        .iter()
        .map(|(key, row)| ((*key).to_owned(), *row))
        .collect();
    assert_eq!(listed, expected);
    let keys: Vec<(&str, u8)> = SETTING_KEYS
        .iter()
        .map(|(_, key, row)| (*key, *row))
        .collect();
    assert_eq!(keys, FILE_KEYS);
    let Some(bullet) = UX.lines().find(|line| line.starts_with("- **파일의 키.**")) else {
        panic!("ux.md 11 has no bullet of file keys");
    };
    for (key, row) in FILE_KEYS {
        assert!(bullet.contains(&format!("{row} `{key}`")), "{row} {key}");
    }
}

/// The copy test of the mode words and the default mode.
#[test]
fn the_mode_words_are_system_light_and_dark() {
    assert_eq!(
        THEME_MODE_WORDS,
        [
            (ThemeModeSetting::System, "system"),
            (ThemeModeSetting::Light, "light"),
            (ThemeModeSetting::Dark, "dark"),
        ]
    );
    assert_eq!(THEME_MODE_DEFAULT, ThemeModeSetting::Dark);
}

/// The font bounds are the kit's `FontSize` range and its defaults (`hbs_ui.md`, "치수와
/// 글자"), copied because this crate cannot name the kit.
#[test]
fn the_font_bounds_and_defaults_are_the_kits() {
    assert_eq!((FONT_PX_MIN, FONT_PX_MAX), (12, 24));
    assert!(KIT.contains("`FontSize::new(i32)`는 12~24 정수만 받고"));
    assert!(KIT.contains("기본은 `UI_DEFAULT=14`, `CONTENT_DEFAULT=15`다."));
    assert_eq!((UI_FONT_DEFAULT, CONTENT_FONT_DEFAULT), (14, 15));
}

/// The settings file name is the one of `ux.md` 11; the size bound is 1 MiB ([ours]).
#[test]
fn the_settings_file_is_settings_toml_of_at_most_one_mebibyte() {
    assert_eq!(SETTINGS_FILE, "settings.toml");
    assert!(UX.contains("로밍 폴더의 `settings.toml` 하나다."));
    assert_eq!(SETTINGS_MAX_BYTES, 1_048_576);
}

/// The parser's range and text are kept and given back, but never make two broken files
/// differ.
#[test]
fn a_broken_file_keeps_the_parsers_place_outside_equality() {
    let range = ByteRange { start: 18, end: 30 };
    let broken = BrokenFile::new(Some(range), "duplicate key");
    assert_eq!(broken.range(), Some(range));
    assert_eq!(broken.detail(), "duplicate key");
    let other = BrokenFile::new(None, String::from("another text"));
    assert_eq!(other.range(), None);
    assert_eq!(broken, other);
    assert_eq!(
        SettingsFile::Broken(broken.clone()),
        SettingsFile::Broken(other)
    );
    assert_ne!(SettingsFile::Broken(broken), SettingsFile::Read);
}

/// With folders the snapshot is the one before the first read (`snapshot_not_read`); without
/// them it is `NoFolder` with every value unknown and every path key unusable for a setting
/// error. The same `Arc` comes back until it changes.
#[gpui::test]
fn a_new_settings_service_has_read_nothing(cx: &mut TestAppContext) {
    let folders = AppFolders {
        roaming: Arc::from(std::path::Path::new(r"C:\hbs-fixture\roaming\hbstudio")),
        local: Arc::from(std::path::Path::new(r"C:\hbs-fixture\local\hbstudio")),
    };
    let settings = cx.new(|cx| Settings::new(Ok(folders), cx));
    let first = settings.read_with(cx, |settings, _| settings.snapshot());
    assert_eq!(*first, snapshot_not_read());
    assert!(Arc::ptr_eq(
        &first,
        &settings.read_with(cx, |settings, _| settings.snapshot())
    ));

    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 2,
        message: "EXAMPLE".to_owned(),
    };
    let without = cx.new(|cx| Settings::new(Err(error.clone()), cx));
    let snapshot = without.read_with(cx, |settings, _| settings.snapshot());
    let path_error = PathUse::Unavailable(PathReason::SettingError);
    assert_eq!(
        *snapshot,
        SettingsSnapshot {
            file: SettingsFile::NoFolder(error),
            changed_on_disk: false,
            values: std::array::from_fn(|_| SettingState::Unknown),
            stored: std::array::from_fn(|_| Stored::Yes),
            paths: [
                path_error.clone(),
                path_error.clone(),
                path_error.clone(),
                path_error.clone(),
                PathUse::NotAPathKey,
                PathUse::NotAPathKey,
                PathUse::NotAPathKey,
                path_error,
                PathUse::NotAPathKey,
                PathUse::NotAPathKey,
                PathUse::NotAPathKey,
            ],
            unknown: Arc::from([]),
        }
    );
}
