//! The categories and the items (S2-CG plan 7.3 items 1 and 2): copy tests and evidence
//! tests against `ux.md` 11 and the table of `quality-rules.md` 2.

use super::{QUALITY, QUALITY_2, UX, UX_11, VIEW_DOC};
use crate::support::{SpecTable, code_spans, section, spec_table};
use hbs_view_settings::{
    SETTINGS_CATEGORIES, SETTINGS_ITEMS, SETTINGS_NEXT_AGENT, SettingsCategory, SettingsControl,
    settings_item,
};
use hbs_workspace::{
    CONTENT_FONT_DEFAULT, SETTING_KEYS, SettingKey, THEME_MODE_DEFAULT, THEME_MODE_WORDS,
    UI_FONT_DEFAULT,
};
use std::collections::HashSet;

const CODEX_NOTE: &str = "Codex의 node.exe, 진입 파일, CLI 가운데 하나라도 비었거나 그 자리에 없으면 Codex를 쓸 수 없다. 다른 경로로 대신하지 않는다.";
/// The description of setting 11 in both languages, hand-copied from `ux.md` 11.
const APPROVAL_NOTE: &str = "켜면 바꿈·실행·벤치 등급의 AI 조작이 대화의 카드에서 허용을 기다리지 않는다. 무장 확인, AI 벤치 실행마다의 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 사람만의 동작은 그대로다.";
const APPROVAL_ENGLISH_NOTE: &str = "When on, change, run and bench AI operations do not wait for approval on the conversation's card. Arming, the confirmation of every AI bench run (the arming dialog or the bench run confirmation), accepting reviewed changes and the pre-run confirmation, the person's part of the new project wizard and the person-only actions stay as they are.";

/// The hand-written copy of `SETTINGS_ITEMS`: key, category, control, label, note.
fn expected_items() -> [(
    SettingKey,
    SettingsCategory,
    SettingsControl,
    &'static str,
    &'static str,
); 11] {
    use SettingsCategory::{Agents, Appearance};
    use SettingsControl::{FontSize, Mode, Path, Toggle};
    [
        (
            SettingKey::Language,
            Appearance,
            SettingsControl::Language,
            "언어",
            "화면에 표시할 언어입니다. 명령줄 언어는 --lang으로 정합니다.",
        ),
        (
            SettingKey::ThemeMode,
            Appearance,
            Mode,
            "테마",
            "One Dark, One Light 또는 시스템 테마를 고릅니다.",
        ),
        (
            SettingKey::ButtonDepth,
            Appearance,
            SettingsControl::Depth,
            "단추 입체감",
            "단추와 떠 있는 면의 입체감을 정합니다.",
        ),
        (
            SettingKey::UiFontSize,
            Appearance,
            FontSize,
            "UI 글꼴 크기",
            "12~24 사이의 정수(px)입니다. 간격도 이 크기에 비례합니다.",
        ),
        (
            SettingKey::ContentFontSize,
            Appearance,
            FontSize,
            "내용 글꼴 크기",
            "12~24 사이의 정수(px)입니다.",
        ),
        (
            SettingKey::ClaudePath,
            Agents,
            Path,
            "Claude의 실행 파일 경로",
            "비었으면 Claude를 쓸 수 없다. PATH를 탐색하지 않는다.",
        ),
        (
            SettingKey::CodexNodePath,
            Agents,
            Path,
            "Codex의 node.exe 경로",
            CODEX_NOTE,
        ),
        (
            SettingKey::CodexEntryPath,
            Agents,
            Path,
            "Codex의 진입 파일(.js) 경로",
            CODEX_NOTE,
        ),
        (
            SettingKey::CodexCliPath,
            Agents,
            Path,
            "Codex의 CLI 실행 파일 경로",
            CODEX_NOTE,
        ),
        (
            SettingKey::CopilotPath,
            Agents,
            Path,
            "Copilot의 실행 파일 경로",
            "비었으면 Copilot을 쓸 수 없다. PATH를 탐색하지 않는다.",
        ),
        (
            SettingKey::AgentOperationsWithoutApproval,
            Agents,
            Toggle,
            "AI 조작을 승인 없이 진행",
            APPROVAL_NOTE,
        ),
    ]
}

/// The row number of `key` in `quality-rules.md` 2, as `SETTING_KEYS` gives it.
fn row_of(key: SettingKey) -> u8 {
    SETTING_KEYS
        .iter()
        .find(|(each, _, _)| *each == key)
        .map(|(_, _, row)| *row)
        .unwrap()
}

/// The cell of row `row` in the column `column` of the settings table, following a cell that
/// reads "N와 같다" or "N과 같다" to the same column of row N.
fn st_cell(table: &SpecTable, row: u8, column: &str) -> String {
    let at = table
        .header
        .iter()
        .position(|cell| cell == column)
        .unwrap_or_else(|| panic!("no column {column:?}"));
    let cells = table
        .rows
        .iter()
        .find(|cells| cells[0] == row.to_string())
        .unwrap_or_else(|| panic!("no row {row}"));
    let cell = &cells[at];
    let same_as = cell
        .strip_suffix("와 같다")
        .or_else(|| cell.strip_suffix("과 같다"))
        .and_then(|number| number.parse::<u8>().ok());
    match same_as {
        Some(other) => st_cell(table, other, column),
        None => cell.clone(),
    }
}

fn settings_table() -> SpecTable {
    let table = spec_table(QUALITY, QUALITY_2).unwrap();
    assert_eq!(table.header, ["#", "설정", "값", "비었을 때", "적용"]);
    table
}

#[test]
fn the_categories_equal_their_hand_written_copy_and_the_words_of_ux_11() {
    assert_eq!(
        SETTINGS_CATEGORIES.map(|(category, word)| (category, [word.english, word.korean])),
        [
            (SettingsCategory::Appearance, ["Appearance", "모양"]),
            (SettingsCategory::Agents, ["Agents", "에이전트"]),
            // Contract change KEY-C (package KEY-G2): the third category is the key editor.
            (SettingsCategory::Keyboard, ["Keyboard", "키보드"])
        ]
    );
    // ux.md is written in Korean: the Korean words are its words. The two categories of
    // settings are quoted in its list of items; the key editor's is 「키보드」 (`Keyboard`).
    let screen = section(UX, UX_11);
    for (category, word) in SETTINGS_CATEGORIES {
        let word = word.korean;
        let written = if category == SettingsCategory::Keyboard {
            format!("셋째 범주 「{word}」(`Keyboard`)")
        } else {
            format!("\"{word}\"(")
        };
        assert!(screen.contains(&written), "{word}");
    }
}

#[test]
fn the_items_equal_their_hand_written_copy() {
    let items: Vec<_> = SETTINGS_ITEMS
        .iter()
        .map(|item| (item.key, item.category, item.control, item.label, item.note))
        .collect();
    assert_eq!(items, expected_items());
}

#[test]
fn every_setting_has_one_item_with_the_control_of_its_kind() {
    let keys: HashSet<_> = SETTINGS_ITEMS.iter().map(|item| item.key).collect();
    assert_eq!(keys.len(), SETTING_KEYS.len());
    for (key, _, _) in SETTING_KEYS {
        let item = settings_item(key);
        assert_eq!(item.key, key);
        let (category, control) = match key {
            SettingKey::ButtonDepth => (SettingsCategory::Appearance, SettingsControl::Depth),
            SettingKey::Language => (SettingsCategory::Appearance, SettingsControl::Language),
            SettingKey::ThemeMode => (SettingsCategory::Appearance, SettingsControl::Mode),
            SettingKey::UiFontSize | SettingKey::ContentFontSize => {
                (SettingsCategory::Appearance, SettingsControl::FontSize)
            }
            SettingKey::AgentOperationsWithoutApproval => {
                (SettingsCategory::Agents, SettingsControl::Toggle)
            }
            _ => (SettingsCategory::Agents, SettingsControl::Path),
        };
        assert_eq!(
            (item.category, item.control),
            (category, control),
            "{key:?}"
        );
        assert_eq!(
            key.is_path(),
            item.control == SettingsControl::Path,
            "{key:?}"
        );
    }
    // The categories are contiguous, in the order of `SETTINGS_CATEGORIES`.
    let order: Vec<_> = SETTINGS_ITEMS.iter().map(|item| item.category).collect();
    let first_agent = order
        .iter()
        .position(|category| *category == SettingsCategory::Agents)
        .unwrap();
    assert!(
        order[..first_agent]
            .iter()
            .all(|category| *category == SettingsCategory::Appearance)
    );
    assert!(
        order[first_agent..]
            .iter()
            .all(|category| *category == SettingsCategory::Agents)
    );
}

#[test]
fn the_items_are_in_the_order_ux_11_lists_them() {
    let screen = section(UX, UX_11);
    let line = screen
        .lines()
        .find(|line| line.contains("범주는 \"모양\"("))
        .unwrap();
    // "모양"(테마 모드, UI 글꼴 크기, 내용 글꼴 크기)
    let appearance = line
        .split_once("\"모양\"(")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(inside, _)| inside)
        .unwrap();
    let labels: Vec<_> = SETTINGS_ITEMS
        .iter()
        .filter(|item| item.category == SettingsCategory::Appearance)
        .map(|item| item.label)
        .collect();
    assert_eq!(appearance, labels.join(", "));
    // "에이전트"(경로 다섯: Claude, Codex의 `node.exe`·진입 파일·CLI, Copilot. 그 뒤에 설정 11
    // "AI 조작을 승인 없이 진행")
    let agents = line
        .split_once("\"에이전트\"(")
        .map(|(_, rest)| rest)
        .unwrap();
    let words = [
        "Claude",
        "node.exe",
        "진입 파일",
        "CLI",
        "Copilot",
        "AI 조작을 승인 없이 진행",
    ];
    let places: Vec<_> = words
        .iter()
        .map(|word| agents.find(word).unwrap())
        .collect();
    assert!(
        places.windows(2).all(|pair| pair[0] < pair[1]),
        "{places:?}"
    );
    let agent_items: Vec<_> = SETTINGS_ITEMS
        .iter()
        .filter(|item| item.category == SettingsCategory::Agents)
        .collect();
    assert_eq!(agent_items.len(), words.len());
    for (item, word) in agent_items.iter().zip(words) {
        assert!(item.label.contains(word), "{} / {word}", item.label);
    }
}

#[test]
fn the_display_names_identify_the_settings_in_quality_rules_2() {
    let table = settings_table();
    for item in SETTINGS_ITEMS {
        let name = st_cell(&table, row_of(item.key), "설정");
        let name = name.replace('`', "");
        match item.key {
            SettingKey::Language => assert_eq!((name.as_str(), item.label), ("화면 언어", "언어")),
            SettingKey::ThemeMode => assert_eq!((name.as_str(), item.label), ("테마 모드", "테마")),
            _ => assert_eq!(item.label, name, "{:?}", item.key),
        }
    }
}

#[test]
fn path_and_approval_descriptions_and_appearance_defaults_follow_quality_rules_2() {
    let table = settings_table();
    for item in SETTINGS_ITEMS {
        let row = row_of(item.key);
        let empty = st_cell(&table, row, "비었을 때");
        let applies = st_cell(&table, row, "적용");
        let key = item.key;
        if key.is_path() {
            assert!(item.note.contains("쓸 수 없다"), "{key:?}");
            assert!(empty.contains("쓸 수 없음"), "{key:?}");
            for phrase in ["PATH를 탐색하지 않는다", "다른 경로로 대신하지 않는다"]
            {
                assert_eq!(
                    item.note.contains(phrase),
                    empty.contains(phrase),
                    "{key:?}: {phrase}"
                );
            }
            // The Codex rows name rows 3, 4 and 9 together: the note names the three paths.
            if empty.contains("3·4·9") {
                for word in ["node.exe", "진입 파일", "CLI"] {
                    assert!(item.note.contains(word), "{key:?}: {word}");
                }
            }
            // Every path setting applies from the next agent started: the note of the item.
            assert!(
                SETTINGS_NEXT_AGENT.starts_with(&applies),
                "{key:?}: {applies}"
            );
            continue;
        }
        if item.control == SettingsControl::Toggle {
            // Setting 11 is off when empty, waits for the person's [허용] when off, and what
            // it never skips is listed in the column "적용": the note says each.
            assert!(empty.starts_with("`false`. 꺼짐"), "{key:?}: {empty}");
            assert!(empty.contains("[허용]을 기다린다"), "{key:?}: {empty}");
            assert!(item.note.contains("허용을 기다리지 않는다"), "{key:?}");
            for phrase in [
                "무장 확인",
                "AI 벤치 실행마다의 확인",
                "변경 검토의 수락과 실행 전 확인",
                "사람만의 동작",
            ] {
                assert!(applies.contains(phrase), "{key:?}: {phrase} in {applies}");
                assert!(item.note.contains(phrase), "{key:?}: {phrase}");
            }
            continue;
        }
        let default = match key {
            SettingKey::Language => "en".to_owned(),
            SettingKey::ButtonDepth => "soft_shadow".to_owned(),
            SettingKey::ThemeMode => {
                let (_, word) = THEME_MODE_WORDS
                    .iter()
                    .find(|(mode, _)| *mode == THEME_MODE_DEFAULT)
                    .unwrap();
                assert_eq!(code_spans(&empty).first(), Some(word));
                word.to_string()
            }
            SettingKey::UiFontSize => UI_FONT_DEFAULT.to_string(),
            SettingKey::ContentFontSize => CONTENT_FONT_DEFAULT.to_string(),
            _ => unreachable!("{key:?} is a path or the toggle"),
        };
        assert!(empty.replace('`', "").starts_with(&default), "{key:?}");
    }
}

/// Catches a name or a description of setting 11 that is not the one of `ux.md` 11 and
/// `hbs_view_settings.md` (「설정 11」): the description in both languages is the pair of code
/// spans of `ux.md` 11, the name in both languages is the contract's.
#[test]
fn the_toggle_of_setting_11_has_the_words_of_ux_11() {
    use hbs_ui::UiLanguage::{English, Korean};
    let item = settings_item(SettingKey::AgentOperationsWithoutApproval);
    assert_eq!(item.note_in(Korean), APPROVAL_NOTE);
    assert_eq!(item.note_in(English), APPROVAL_ENGLISH_NOTE);
    assert_eq!(item.label_in(Korean), "AI 조작을 승인 없이 진행");
    assert_eq!(
        item.label_in(English),
        "Proceed with AI operations without approval"
    );
    let screen = section(UX, UX_11);
    assert!(
        screen.contains(&format!(
            "설명 `{APPROVAL_NOTE}` / `{APPROVAL_ENGLISH_NOTE}`"
        )),
        "the description of ux.md 11"
    );
    assert!(VIEW_DOC.contains(
        "항목의 이름 `AI 조작을 승인 없이 진행` / `Proceed with AI operations without approval`"
    ));
}

/// Catches an input type of the AI's `set_setting` that takes an agent path or setting 11
/// (contract 59 3.6: the person's only) or misses an appearance setting: the four appearance
/// settings are exactly the items of the category 모양, each its own key, and no other key has
/// one.
#[test]
fn the_ai_setting_contract_exposes_only_its_four_appearance_settings() {
    use hbs_view_settings::{APPEARANCE_SETTINGS, AppearanceSetting};
    let appearance: Vec<SettingKey> = SETTINGS_ITEMS
        .iter()
        .filter(|item| item.category == SettingsCategory::Appearance)
        .map(|item| item.key)
        .collect();
    let keys: Vec<SettingKey> = APPEARANCE_SETTINGS.iter().map(|s| s.key()).collect();
    assert_eq!(
        appearance,
        [
            SettingKey::Language,
            SettingKey::ThemeMode,
            SettingKey::ButtonDepth,
            SettingKey::UiFontSize,
            SettingKey::ContentFontSize
        ]
    );
    assert_eq!(
        keys,
        [
            SettingKey::Language,
            SettingKey::ThemeMode,
            SettingKey::UiFontSize,
            SettingKey::ContentFontSize
        ]
    );
    for (key, _, _) in SETTING_KEYS {
        let of = AppearanceSetting::of(key);
        assert_eq!(of.map(AppearanceSetting::key), of.and(Some(key)), "{key:?}");
        assert_eq!(of.is_some(), keys.contains(&key), "{key:?}");
    }
    assert_eq!(
        AppearanceSetting::of(SettingKey::AgentOperationsWithoutApproval),
        None
    );
    for setting in APPEARANCE_SETTINGS {
        assert_eq!(setting.item().key, setting.key());
    }
}
