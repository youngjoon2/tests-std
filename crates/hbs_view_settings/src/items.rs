//! The three categories and the eleven items of the settings window (`ux.md` 11; S2-CG plan 7.3
//! items 1 and 2; `quality-rules.md` 2), and the four appearance settings an AI operation may
//! set (contract 59 3.2 `set_setting`, ADR 0045 B 10; package AIC-S).

use hbs_workspace::SettingKey;

/// A category of the left column (`ux.md` 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsCategory {
    /// 모양: the theme mode and the two font sizes.
    Appearance,
    /// 에이전트: the five agent paths, then setting 11 (the approval of AI operations).
    Agents,
    /// 키보드: the key editor (contract change KEY-C, `ux.md` 11 「키보드 범주」). Its rows are the
    /// key file's and the registered table's, not settings (`quality-rules.md` ST-9): no item of
    /// `SETTINGS_ITEMS` is in it.
    Keyboard,
}

/// The categories in the order of the left column, with their words in both languages
/// (`ux.md` 11; ADR 0037 A).
pub const SETTINGS_CATEGORIES: [(SettingsCategory, hbs_ui::UiPhrase); 3] = [
    (
        SettingsCategory::Appearance,
        hbs_ui::UiPhrase::new("Appearance", "모양"),
    ),
    (
        SettingsCategory::Agents,
        hbs_ui::UiPhrase::new("Agents", "에이전트"),
    ),
    (
        SettingsCategory::Keyboard,
        hbs_ui::UiPhrase::new("Keyboard", "키보드"),
    ),
];

/// The control of an item (`ux.md` 11: the kinds of Zed's settings editor, reference 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsControl {
    /// The theme mode: the kit's combo box over the three words of
    /// `hbs_workspace::THEME_MODE_WORDS`.
    Mode,
    Language,
    /// Four selectable relief styles (ADR 0053).
    Depth,
    /// A font size: a numeric text input with a minus and a plus button.
    FontSize,
    /// An agent path: a text input.
    Path,
    /// Setting 11, a TOML boolean: a toggle (`ux.md` 11: Zed's true-or-false control), the
    /// kit's `Toggle` with the item's name (package AIC-TGL).
    Toggle,
}

/// One item of the right column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsItem {
    pub key: SettingKey,
    pub category: SettingsCategory,
    pub control: SettingsControl,
    /// Korean display name from the settings screen.
    pub label: &'static str,
    english_label: &'static str,
    english_note: &'static str,
    /// Korean description. Search considers the label and description in both languages.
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

/// The description of setting 11 (`ux.md` 11, in both languages): what it changes, and what
/// it never skips (contract 59 4.2, ADR 0045 B 11 and 12).
const APPROVAL_ENGLISH_NOTE: &str = "When on, change, run and bench AI operations do not wait for approval on the conversation's card. Arming, the confirmation of every AI bench run (the arming dialog or the bench run confirmation), accepting reviewed changes and the pre-run confirmation, the person's part of the new project wizard and the person-only actions stay as they are.";
const APPROVAL_NOTE: &str = "켜면 바꿈·실행·벤치 등급의 AI 조작이 대화의 카드에서 허용을 기다리지 않는다. 무장 확인, AI 벤치 실행마다의 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 사람만의 동작은 그대로다.";

/// The eleven items in the order the window shows them: the category 모양 first, then
/// 에이전트, each in the order of `ux.md` 11 (screen language, theme mode, UI font size,
/// content font size; Claude, Codex `node.exe`, entry file and CLI, Copilot, then setting 11).
pub const SETTINGS_ITEMS: [SettingsItem; 11] = [
    SettingsItem {
        key: SettingKey::Language,
        english_label: "Language",
        english_note: "Language of the screen text. The command line follows --lang.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::Language,
        label: "언어",
        note: "화면에 표시할 언어입니다. 명령줄 언어는 --lang으로 정합니다.",
    },
    SettingsItem {
        key: SettingKey::ThemeMode,
        english_label: "Theme",
        english_note: "One Dark, One Light, or follow the system.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::Mode,
        label: "테마",
        note: "One Dark, One Light 또는 시스템 테마를 고릅니다.",
    },
    SettingsItem {
        key: SettingKey::ButtonDepth,
        english_label: "Button depth",
        english_note: "How buttons and floating surfaces stand out.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::Depth,
        label: "단추 입체감",
        note: "단추와 떠 있는 면의 입체감을 정합니다.",
    },
    SettingsItem {
        key: SettingKey::UiFontSize,
        english_label: "UI font size",
        english_note: "Integer px, 12 to 24. Spacing scales with this size.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::FontSize,
        label: "UI 글꼴 크기",
        note: "12~24 사이의 정수(px)입니다. 간격도 이 크기에 비례합니다.",
    },
    SettingsItem {
        key: SettingKey::ContentFontSize,
        english_label: "Content font size",
        english_note: "Integer px, 12 to 24.",
        category: SettingsCategory::Appearance,
        control: SettingsControl::FontSize,
        label: "내용 글꼴 크기",
        note: "12~24 사이의 정수(px)입니다.",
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
    SettingsItem {
        key: SettingKey::AgentOperationsWithoutApproval,
        english_label: "Proceed with AI operations without approval",
        english_note: APPROVAL_ENGLISH_NOTE,
        category: SettingsCategory::Agents,
        control: SettingsControl::Toggle,
        label: "AI 조작을 승인 없이 진행",
        note: APPROVAL_NOTE,
    },
];

/// The item of `key` in [`SETTINGS_ITEMS`]. Every key has exactly one.
pub fn settings_item(key: SettingKey) -> &'static SettingsItem {
    let index = match key {
        SettingKey::Language => 0,
        SettingKey::ThemeMode => 1,
        SettingKey::ButtonDepth => 2,
        SettingKey::UiFontSize => 3,
        SettingKey::ContentFontSize => 4,
        SettingKey::ClaudePath => 5,
        SettingKey::CodexNodePath => 6,
        SettingKey::CodexEntryPath => 7,
        SettingKey::CodexCliPath => 8,
        SettingKey::CopilotPath => 9,
        SettingKey::AgentOperationsWithoutApproval => 10,
    };
    &SETTINGS_ITEMS[index]
}

/// One of the four appearance settings (`quality-rules.md` 2, rows 6, 7, 8 and 10): the only
/// settings an AI operation may set (contract 59 3.2 `set_setting`; ADR 0045 B 10). The agent
/// paths and setting 11 are not among them: they are the person's only (contract 59 3.6), so
/// no value of this type names them and `appearance_change` cannot be asked about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppearanceSetting {
    Language,
    ThemeMode,
    UiFontSize,
    ContentFontSize,
}

/// The appearance settings in the order of the window's category 모양.
pub const APPEARANCE_SETTINGS: [AppearanceSetting; 4] = [
    AppearanceSetting::Language,
    AppearanceSetting::ThemeMode,
    AppearanceSetting::UiFontSize,
    AppearanceSetting::ContentFontSize,
];

impl AppearanceSetting {
    /// The workspace's key of the setting.
    pub const fn key(self) -> SettingKey {
        match self {
            AppearanceSetting::Language => SettingKey::Language,
            AppearanceSetting::ThemeMode => SettingKey::ThemeMode,
            AppearanceSetting::UiFontSize => SettingKey::UiFontSize,
            AppearanceSetting::ContentFontSize => SettingKey::ContentFontSize,
        }
    }

    /// The appearance setting of `key`; `None` for an agent path and for setting 11.
    pub const fn of(key: SettingKey) -> Option<AppearanceSetting> {
        match key {
            SettingKey::Language => Some(AppearanceSetting::Language),
            SettingKey::ThemeMode => Some(AppearanceSetting::ThemeMode),
            SettingKey::UiFontSize => Some(AppearanceSetting::UiFontSize),
            SettingKey::ContentFontSize => Some(AppearanceSetting::ContentFontSize),
            SettingKey::ButtonDepth
            | SettingKey::ClaudePath
            | SettingKey::CodexNodePath
            | SettingKey::CodexEntryPath
            | SettingKey::CopilotPath
            | SettingKey::CodexCliPath
            | SettingKey::AgentOperationsWithoutApproval => None,
        }
    }

    /// The window's item of the setting.
    pub fn item(self) -> &'static SettingsItem {
        settings_item(self.key())
    }
}
