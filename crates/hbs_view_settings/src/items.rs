//! The two categories and the nine items of the settings window (`ux.md` 11; S2-CG plan 7.3
//! items 1 and 2; `quality-rules.md` 2).

use hbs_workspace::SettingKey;

/// A category of the left column (`ux.md` 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsCategory {
    /// 모양: the theme mode and the two font sizes.
    Appearance,
    /// 에이전트: the five agent paths.
    Agents,
}

/// The categories in the order of the left column, with their words in both languages
/// (`ux.md` 11; ADR 0037 A).
pub const SETTINGS_CATEGORIES: [(SettingsCategory, hbs_ui::UiPhrase); 2] = [
    (
        SettingsCategory::Appearance,
        hbs_ui::UiPhrase::new("Appearance", "모양"),
    ),
    (
        SettingsCategory::Agents,
        hbs_ui::UiPhrase::new("Agents", "에이전트"),
    ),
];

/// The control of an item (`ux.md` 11: the kinds of Zed's settings editor, reference 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsControl {
    /// The theme mode: the kit's combo box over the three words of
    /// `hbs_workspace::THEME_MODE_WORDS`.
    Mode,
    Language,
    /// A font size: a numeric text input with a minus and a plus button.
    FontSize,
    /// An agent path: a text input.
    Path,
}

/// One item of the right column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsItem {
    pub key: SettingKey,
    pub category: SettingsCategory,
    pub control: SettingsControl,
    /// The item's name: the setting's name in the table of `quality-rules.md` 2, without its
    /// code marks.
    pub label: &'static str,
    english_label: &'static str,
    english_note: &'static str,
    /// The item's description: what holds when the setting is empty, after the column
    /// "비었을 때" of that table ([ours] wording). The search compares it with the query as it
    /// compares the label.
    pub note: &'static str,
}

impl SettingsItem {
    pub fn label_in(&self, language: hbs_ui::UiLanguage) -> &'static str {
        language.label(self.english_label, self.label)
    }
    /// The item's name in both languages.
    pub const fn name(&self) -> hbs_ui::UiPhrase {
        hbs_ui::UiPhrase::new(self.english_label, self.label)
    }
    pub fn note_in(&self, language: hbs_ui::UiLanguage) -> &'static str {
        language.label(self.english_note, self.note)
    }
}
const CODEX_ENGLISH_NOTE: &str = "Codex requires the configured node.exe, entry file and CLI executable. Each path must point to an existing file.";
const CODEX_NOTE: &str = "Codex의 node.exe, 진입 파일, CLI 가운데 하나라도 비었거나 그 자리에 없으면 Codex를 쓸 수 없다. 다른 경로로 대신하지 않는다.";

/// The nine items in the order the window shows them: the category 모양 first, then
/// 에이전트, each in the order of `ux.md` 11 (theme mode, UI font size, content font size;
/// Claude, Codex `node.exe`, entry file and CLI, Copilot).
pub const SETTINGS_ITEMS: [SettingsItem; 9] = [
    SettingsItem {
        key: SettingKey::Language,
        english_label: "Language",
        english_note: "Defaults to en (English).",
        category: SettingsCategory::Appearance,
        control: SettingsControl::Language,
        label: "화면 언어",
        note: "비었으면 en. 영어로 표시한다.",
    },
    SettingsItem {
        key: SettingKey::ThemeMode,
        english_label: "Theme mode",
        english_note: "Defaults to system and follows the operating system appearance.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::Mode,
        label: "테마 모드",
        note: "비었으면 system: OS의 밝기 모드를 따른다.",
    },
    SettingsItem {
        key: SettingKey::UiFontSize,
        english_label: "UI font size",
        english_note: "Defaults to 16. Spacing scales with this size.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::FontSize,
        label: "UI 글꼴 크기",
        note: "비었으면 16. 간격도 이 크기에 비례한다.",
    },
    SettingsItem {
        key: SettingKey::ContentFontSize,
        english_label: "Content font size",
        english_note: "Defaults to 15.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::FontSize,
        label: "내용 글꼴 크기",
        note: "비었으면 15.",
    },
    SettingsItem {
        key: SettingKey::ClaudePath,
        english_label: "Claude executable path",
        english_note: "Claude is unavailable if this path is empty. Studio does not search PATH.",
        category: SettingsCategory::Agents,
        control: SettingsControl::Path,
        label: "Claude의 실행 파일 경로",
        note: "비었으면 Claude를 쓸 수 없다. PATH를 탐색하지 않는다.",
    },
    SettingsItem {
        key: SettingKey::CodexNodePath,
        english_label: "Codex node.exe path",
        english_note: CODEX_ENGLISH_NOTE,
        category: SettingsCategory::Agents,
        control: SettingsControl::Path,
        label: "Codex의 node.exe 경로",
        note: CODEX_NOTE,
    },
    SettingsItem {
        key: SettingKey::CodexEntryPath,
        english_label: "Codex entry file (.js) path",
        english_note: CODEX_ENGLISH_NOTE,
        category: SettingsCategory::Agents,
        control: SettingsControl::Path,
        label: "Codex의 진입 파일(.js) 경로",
        note: CODEX_NOTE,
    },
    SettingsItem {
        key: SettingKey::CodexCliPath,
        english_label: "Codex CLI executable path",
        english_note: CODEX_ENGLISH_NOTE,
        category: SettingsCategory::Agents,
        control: SettingsControl::Path,
        label: "Codex의 CLI 실행 파일 경로",
        note: CODEX_NOTE,
    },
    SettingsItem {
        key: SettingKey::CopilotPath,
        english_label: "Copilot executable path",
        english_note: "Copilot is unavailable if this path is empty. Studio does not search PATH.",
        category: SettingsCategory::Agents,
        control: SettingsControl::Path,
        label: "Copilot의 실행 파일 경로",
        note: "비었으면 Copilot을 쓸 수 없다. PATH를 탐색하지 않는다.",
    },
];

/// The item of `key` in [`SETTINGS_ITEMS`]. Every key has exactly one.
pub fn settings_item(key: SettingKey) -> &'static SettingsItem {
    let index = match key {
        SettingKey::Language => 0,
        SettingKey::ThemeMode => 1,
        SettingKey::UiFontSize => 2,
        SettingKey::ContentFontSize => 3,
        SettingKey::ClaudePath => 4,
        SettingKey::CodexNodePath => 5,
        SettingKey::CodexEntryPath => 6,
        SettingKey::CodexCliPath => 7,
        SettingKey::CopilotPath => 8,
    };
    &SETTINGS_ITEMS[index]
}
