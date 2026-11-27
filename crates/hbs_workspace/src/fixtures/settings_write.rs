//! The settings writes of contract 27 row a2 (S2-CG plan 4.5 `settings.rs` row a2, 8.1
//! `settings_write.rs`; `hbs_workspace.md` 27.20, 27.21). Read by the workspace tests and the
//! settings view.
//!
//! - `set_cases()`: a settings text, one `set` or `reset` of one key, and the exact bytes of
//!   the file after that write. The bytes were written by hand from the patch rules of
//!   `hbs_files.md` 21 (the value token and nothing else of its line; a new key at the end of
//!   the last line of the root table with the line break of that line; the whole line of a
//!   removed key with its own line break; a value written as a basic string with the escapes
//!   of TOML's table, a decimal integer) and the write rule of 27.20 (a reset of a key the file
//!   does not hold writes nothing). The contract change of package S2-G3b (S2-CG decisions 21
//!   item 2, `hbs_workspace.md` 27.27) added the cases of rules (a) and (b) of
//!   `hbs_files.md` 21: an insert into an empty file gives `<key> = <value>` and LF; an insert
//!   after a last line without a line break writes the document's line break (that of its
//!   first line with one, LF when none has one) first and none after the new line.
//! - `broken_cases()`: the two broken texts of `settings_cases()` with the line, the column
//!   and the excerpt text of contract 23's rule at the start of the range the parser gives
//!   (`hbs_files.md` 3.1 item 3, 16), counted by hand. Where the parser places the fault is
//!   the parser's (`toml_edit`), not a contract of `hbs_files`: these are the places it gives
//!   for these two texts.
//!
//! The paths are invented (`C:\hbs-fixture\...`). A write that sets a path makes the service
//! ask the disk about it (27.7 item 9); no case depends on that answer.
//!
//! The last five cases write setting 11 (`agent_operations_without_approval`, contract 59;
//! package AIC-S): the toggle writes the TOML booleans `true` and `false` with the same rules,
//! and `기본값으로` removes the key's line.

use std::sync::Arc;

use crate::{SettingKey, SettingValue, ThemeModeSetting};

use super::{
    SETTINGS_COMMENTS_UNKNOWN, SETTINGS_DUPLICATE_KEY, SETTINGS_FONT_OUT_OF_RANGE,
    SETTINGS_INVALID_MODE, SETTINGS_SYNTAX_ERROR,
};

/// What one write does to one key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetChange {
    /// `Settings::set(key, value)`.
    Set(SettingValue),
    /// `Settings::reset(key)`.
    Reset,
}

/// One write of one key: the file's bytes before, the call, and the file's bytes after it.
#[derive(Clone, Debug)]
pub struct SetCase {
    pub name: &'static str,
    pub before: &'static [u8],
    pub key: SettingKey,
    pub change: SetChange,
    pub after: &'static [u8],
}

/// One broken settings text with the place contract 23's excerpt gives at the start of the
/// parser's range: the line and the column (both from 1) and the text of that line.
#[derive(Clone, Debug)]
pub struct BrokenCase {
    pub name: &'static str,
    pub text: &'static [u8],
    pub line: usize,
    pub column: usize,
    pub excerpt: &'static str,
}

/// The writes, each on its own file (27.20, the case list of 27.24).
pub fn set_cases() -> Vec<SetCase> {
    vec![
        SetCase {
            name: "set_an_integer",
            before: b"ui_font_size = 16\n",
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(18)),
            after: b"ui_font_size = 18\n",
        },
        SetCase {
            name: "set_keeps_comments_and_unknown_keys",
            before: SETTINGS_COMMENTS_UNKNOWN,
            key: SettingKey::ThemeMode,
            change: SetChange::Set(SettingValue::Mode(ThemeModeSetting::Dark)),
            after: concat!(
                "# hbstudio 설정. 주석과 모르는 키는 그대로 남는다.\n",
                "theme_mode = \"dark\" # 밝은 테마\n",
                "\n",
                "# 이 버전이 모르는 키\n",
                "buffer_font_size = 14\n",
                "ui_font_size = 16\n",
            )
            .as_bytes(),
        },
        SetCase {
            name: "set_a_path_as_a_basic_string",
            before: concat!(r"claude_path = 'C:\hbs-fixture\agents\claude.exe'", "\n").as_bytes(),
            key: SettingKey::ClaudePath,
            change: SetChange::Set(path(r"C:\hbs-fixture\에이전트 폴더\claude.exe")),
            after: concat!(
                r#"claude_path = "C:\\hbs-fixture\\에이전트 폴더\\claude.exe""#,
                "\n"
            )
            .as_bytes(),
        },
        SetCase {
            name: "set_only_the_value_token",
            before: "ui_font_size=16   # 크게\n".as_bytes(),
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(22)),
            after: "ui_font_size=22   # 크게\n".as_bytes(),
        },
        SetCase {
            name: "set_writes_an_integer_in_decimal",
            before: b"content_font_size = 0x10\n",
            key: SettingKey::ContentFontSize,
            change: SetChange::Set(SettingValue::Px(16)),
            after: b"content_font_size = 16\n",
        },
        SetCase {
            name: "set_a_value_of_the_wrong_type",
            before: b"theme_mode = 1\nui_font_size = 16\n",
            key: SettingKey::ThemeMode,
            change: SetChange::Set(SettingValue::Mode(ThemeModeSetting::System)),
            after: b"theme_mode = \"system\"\nui_font_size = 16\n",
        },
        SetCase {
            name: "set_beside_an_invalid_value",
            before: SETTINGS_INVALID_MODE,
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(17)),
            after: b"theme_mode = \"sepia\"\nui_font_size = 17\n",
        },
        SetCase {
            name: "set_with_bom_and_crlf",
            before: "\u{feff}ui_font_size = 16\r\ntheme_mode = \"light\"\r\n".as_bytes(),
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(20)),
            after: "\u{feff}ui_font_size = 20\r\ntheme_mode = \"light\"\r\n".as_bytes(),
        },
        SetCase {
            name: "set_without_a_final_line_break",
            before: b"theme_mode = \"dark\"\nui_font_size = 16",
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(12)),
            after: b"theme_mode = \"dark\"\nui_font_size = 12",
        },
        SetCase {
            name: "insert_after_the_last_line",
            before: "# 설정\ntheme_mode = \"dark\"\n".as_bytes(),
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(14)),
            after: "# 설정\ntheme_mode = \"dark\"\nui_font_size = 14\n".as_bytes(),
        },
        SetCase {
            name: "insert_after_a_comment_on_the_last_line",
            before: "theme_mode = \"dark\" # 어두운 테마\n".as_bytes(),
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(15)),
            after: "theme_mode = \"dark\" # 어두운 테마\nui_font_size = 15\n".as_bytes(),
        },
        SetCase {
            name: "insert_with_crlf",
            before: b"theme_mode = \"dark\"\r\nui_font_size = 16\r\n",
            key: SettingKey::ContentFontSize,
            change: SetChange::Set(SettingValue::Px(15)),
            after: b"theme_mode = \"dark\"\r\nui_font_size = 16\r\ncontent_font_size = 15\r\n",
        },
        SetCase {
            name: "insert_takes_the_line_break_of_the_last_line",
            before: b"theme_mode = \"dark\"\nui_font_size = 16\r\n",
            key: SettingKey::ContentFontSize,
            change: SetChange::Set(SettingValue::Px(13)),
            after: b"theme_mode = \"dark\"\nui_font_size = 16\r\ncontent_font_size = 13\r\n",
        },
        SetCase {
            name: "insert_a_path_with_hangul_and_a_space",
            before: b"ui_font_size = 16\n",
            key: SettingKey::CopilotPath,
            change: SetChange::Set(path(r"C:\hbs-fixture\도구 폴더\copilot.exe")),
            after: concat!(
                "ui_font_size = 16\n",
                r#"copilot_path = "C:\\hbs-fixture\\도구 폴더\\copilot.exe""#,
                "\n"
            )
            .as_bytes(),
        },
        SetCase {
            name: "insert_into_an_empty_file",
            before: b"",
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(14)),
            after: b"ui_font_size = 14\n",
        },
        SetCase {
            name: "insert_after_a_last_line_without_a_line_break",
            before: b"theme_mode = \"dark\"",
            key: SettingKey::UiFontSize,
            change: SetChange::Set(SettingValue::Px(14)),
            after: b"theme_mode = \"dark\"\nui_font_size = 14",
        },
        SetCase {
            name: "insert_after_a_last_line_without_a_line_break_with_crlf",
            before: b"theme_mode = \"dark\"\r\nui_font_size = 16",
            key: SettingKey::ContentFontSize,
            change: SetChange::Set(SettingValue::Px(15)),
            after: b"theme_mode = \"dark\"\r\nui_font_size = 16\r\ncontent_font_size = 15",
        },
        SetCase {
            name: "reset_a_middle_line",
            before: b"theme_mode = \"dark\"\nui_font_size = 16\ncontent_font_size = 14\n",
            key: SettingKey::UiFontSize,
            change: SetChange::Reset,
            after: b"theme_mode = \"dark\"\ncontent_font_size = 14\n",
        },
        SetCase {
            name: "reset_a_line_with_its_comment_and_crlf",
            before: "# 설정\r\ntheme_mode = \"light\" # 밝은 테마\r\nui_font_size = 16\r\n"
                .as_bytes(),
            key: SettingKey::ThemeMode,
            change: SetChange::Reset,
            after: "# 설정\r\nui_font_size = 16\r\n".as_bytes(),
        },
        SetCase {
            name: "reset_without_a_final_line_break",
            before: b"ui_font_size = 16\ntheme_mode = \"dark\"",
            key: SettingKey::UiFontSize,
            change: SetChange::Reset,
            after: b"theme_mode = \"dark\"",
        },
        SetCase {
            name: "reset_an_invalid_value",
            before: SETTINGS_FONT_OUT_OF_RANGE,
            key: SettingKey::ContentFontSize,
            change: SetChange::Reset,
            after: b"ui_font_size = 40\n",
        },
        SetCase {
            name: "reset_a_key_the_file_does_not_hold",
            before: b"theme_mode = \"dark\"\n",
            key: SettingKey::UiFontSize,
            change: SetChange::Reset,
            after: b"theme_mode = \"dark\"\n",
        },
        SetCase {
            name: "set_the_flag_keeps_comments_and_unknown_keys",
            before: concat!(
                "# AI 조작\n",
                "agent_operations_without_approval = false # 승인을 기다림\n",
                "buffer_font_size = 14\n",
                "theme_mode = \"dark\"\n",
            )
            .as_bytes(),
            key: SettingKey::AgentOperationsWithoutApproval,
            change: SetChange::Set(SettingValue::Flag(true)),
            after: concat!(
                "# AI 조작\n",
                "agent_operations_without_approval = true # 승인을 기다림\n",
                "buffer_font_size = 14\n",
                "theme_mode = \"dark\"\n",
            )
            .as_bytes(),
        },
        SetCase {
            name: "set_the_flag_off",
            before: b"ui_font_size = 16\r\nagent_operations_without_approval = true\r\n",
            key: SettingKey::AgentOperationsWithoutApproval,
            change: SetChange::Set(SettingValue::Flag(false)),
            after: b"ui_font_size = 16\r\nagent_operations_without_approval = false\r\n",
        },
        SetCase {
            name: "set_the_flag_over_a_text",
            before: b"agent_operations_without_approval = \"true\"\nui_font_size = 16\n",
            key: SettingKey::AgentOperationsWithoutApproval,
            change: SetChange::Set(SettingValue::Flag(true)),
            after: b"agent_operations_without_approval = true\nui_font_size = 16\n",
        },
        SetCase {
            name: "insert_the_flag_after_the_last_line",
            before: "# 설정\ntheme_mode = \"dark\"\n".as_bytes(),
            key: SettingKey::AgentOperationsWithoutApproval,
            change: SetChange::Set(SettingValue::Flag(true)),
            after: "# 설정\ntheme_mode = \"dark\"\nagent_operations_without_approval = true\n"
                .as_bytes(),
        },
        SetCase {
            name: "reset_the_flag",
            before: b"ui_font_size = 16\nagent_operations_without_approval = true\ntheme_mode = \"light\"\n",
            key: SettingKey::AgentOperationsWithoutApproval,
            change: SetChange::Reset,
            after: b"ui_font_size = 16\ntheme_mode = \"light\"\n",
        },
    ]
}

/// The two broken texts of `settings_cases()`, in its order, with the place and the excerpt
/// of contract 23 at the start of the parser's range (27.21).
pub fn broken_cases() -> Vec<BrokenCase> {
    vec![
        BrokenCase {
            name: "duplicate_key",
            text: SETTINGS_DUPLICATE_KEY,
            // The parser names the second `ui_font_size` (byte 18), as it names the second
            // `a` of `hbs_files.md` 3.4.
            line: 2,
            column: 1,
            excerpt: "ui_font_size = 18",
        },
        BrokenCase {
            name: "syntax_error",
            text: SETTINGS_SYNTAX_ERROR,
            // The string that is never closed: the parser names the line break that ends it
            // (byte 18), the place after `"dark`.
            line: 1,
            column: 19,
            excerpt: "theme_mode = \"dark",
        },
    ]
}

fn path(text: &str) -> SettingValue {
    SettingValue::Path(Arc::from(text))
}
