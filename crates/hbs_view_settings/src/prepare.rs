//! What the settings view draws, prepared from a settings snapshot and the state of each
//! control (`hbs_view_settings.md` 49.5, 49.6, 49.8). Functions over values: the view calls
//! them when an event or an input arrives, never in its render (PF-1).
//!
//! The input check of the four appearance fields and the wording of the workspace's refusal
//! are public (`appearance_change`, `field_refusal`): the AI operation `set_setting` calls the
//! same functions as the window's fields (contract 59 3 "같은 길", plan J7; package AIC-S).

use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::picker::match_label;
use hbs_workspace::{
    ButtonDepthSetting, CONTENT_FONT_DEFAULT, FONT_PX_MAX, FONT_PX_MIN, SettingFault, SettingKey,
    SettingState, SettingValue, SettingsError, SettingsFile, SettingsSnapshot,
    SettingsWriteFailure, Stored, THEME_MODE_DEFAULT, THEME_MODE_WORDS, ThemeModeSetting,
    UI_FONT_DEFAULT, WriteRefusal,
};

use crate::frame::{
    BannerButton, BannerFrame, BannerKind, FieldFrame, ItemButton, ItemButtonFrame, ItemFrame,
    ItemLine, ItemLineKind,
};
use crate::items::{
    AppearanceSetting, SETTINGS_ITEMS, SettingsCategory, SettingsControl, SettingsItem,
};
use crate::text::{
    EMPTY_REASON, FieldRefusal, SETTINGS_CHANGED_ON_DISK, SETTINGS_DRAWN_WITH_DEFAULT,
    SETTINGS_FILE_ERROR, SETTINGS_NEXT_AGENT, SETTINGS_PENDING, SETTINGS_SIZE_LARGEST,
    SETTINGS_SIZE_SMALLEST, SETTINGS_TREATED_AS_OFF, SETTINGS_WITHOUT_APPROVAL, SETTINGS_WRITING,
    broken_text_in, excerpt_text, folder_detail_text, invalid_banner_text_in, invalid_text_in,
    no_folder_text_in, not_stored_text_in, path_use_line_in, refused_text_in, too_large_text_in,
    unavailable_in, unreadable_text_in, write_failure_text_in,
};

/// What the view holds for one item besides the snapshot: the user's text and why it was not
/// taken (49.5 "보내기", "거부").
#[derive(Clone, Debug, Default)]
pub(crate) struct ItemState {
    /// The text the user typed into the field and did not send yet, or that was refused: the
    /// field keeps it against a new snapshot while it has focus (49.5).
    pub edit: Option<SharedString>,
    /// Why the last value the user sent was not taken, with the field's text at that moment.
    /// It stays until that text changes, `기본값으로` is pressed, or the key's value changes in a
    /// new snapshot (49.5 "거부").
    pub refused: Option<(FieldRefusal, SharedString)>,
    /// The failed write of the key in full (`Settings::write_failure`), read in the handling of
    /// the snapshot whose `stored` refuses the key with that failure (`hbs_workspace.md` 27.27
    /// item 3).
    pub failure: Option<SettingsWriteFailure>,
    /// Why the field cannot show the key's value: the kit's single-line input refused it (a
    /// path with a line break in it). The control is then off with this reason, said in the
    /// window's language when the frame is prepared (review I9).
    pub unshowable: Option<hbs_ui::InputError>,
}

/// Why every control is off (49.5 "꺼진 컨트롤"), in no language: the first read has not
/// ended, or the file cannot be used; `None` otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileOff {
    NotRead,
    Unusable,
}
pub(crate) fn file_off(file: &SettingsFile) -> Option<FileOff> {
    match file {
        SettingsFile::NotRead => Some(FileOff::NotRead),
        SettingsFile::NoFolder(_)
        | SettingsFile::Broken(_)
        | SettingsFile::Unreadable(_)
        | SettingsFile::TooLarge { .. } => Some(FileOff::Unusable),
        SettingsFile::Missing | SettingsFile::Read => None,
    }
}
/// Why every control of the window is off now (49.5 "꺼진 컨트롤"), as `쓸 수 없음(이유)` in
/// `lang`: `쓸 수 없음(찾는 중)` before the first read ends, `쓸 수 없음(설정 파일 오류)` for a
/// file that cannot be used; `None` while the controls are on. Public: it is the availability
/// of the AI operation `set_setting`, which gives the reason the window's control shows
/// (contract 59 3 "같은 길", plan J7; package AIC-S).
pub fn controls_unavailable_in(lang: hbs_ui::UiLanguage, file: &SettingsFile) -> Option<String> {
    file_off(file).map(|off| {
        let reason = match off {
            FileOff::NotRead => lang.label("searching", SETTINGS_PENDING),
            FileOff::Unusable => lang.label("settings file error", SETTINGS_FILE_ERROR),
        };
        unavailable_in(lang, reason)
    })
}

/// The word of a theme mode in the file (`THEME_MODE_WORDS`). The match is exhaustive: the
/// enum has the three modes of the table, so a word is never missing and a fourth mode does not
/// compile. The test `every_theme_mode_has_its_own_word_of_the_table` checks the places.
pub(crate) fn mode_word(mode: ThemeModeSetting) -> SharedString {
    let place = match mode {
        ThemeModeSetting::System => 0,
        ThemeModeSetting::Light => 1,
        ThemeModeSetting::Dark => 2,
    };
    THEME_MODE_WORDS[place].1.into()
}

#[cfg(test)]
mod mode_word_tests {
    use super::*;

    #[test]
    fn every_theme_mode_has_its_own_word_of_the_table() {
        for (mode, word) in THEME_MODE_WORDS {
            assert_eq!(mode_word(mode), word);
        }
    }
}

/// The field's text for a value: the word, the number, or the path as it is. Setting 11 has
/// no field; its value is the file's word `true` or `false`.
fn value_text(value: &SettingValue) -> SharedString {
    match value {
        SettingValue::Language(language) => language.code().into(),
        SettingValue::Mode(mode) => mode_word(*mode),
        SettingValue::Depth(depth) => depth.word().into(),
        SettingValue::Px(px) => SharedString::from(px.to_string()),
        SettingValue::Path(path) => SharedString::from(path.to_string()),
        SettingValue::Flag(flag) => SharedString::from(flag.to_string()),
    }
}

/// Whether the toggle of setting 11 is on: the workspace's one meaning of the setting
/// (`SettingsSnapshot::agent_operations_without_approval`: on for the value `true` only;
/// unset, `false` and an invalid value are off, contract 59 4.2). `None` while the value is
/// not known: the toggle shows no state then, neither on nor off.
pub(crate) fn toggle_on(snapshot: &SettingsSnapshot) -> Option<bool> {
    match snapshot.values[SettingKey::AgentOperationsWithoutApproval.index()] {
        SettingState::Unknown => None,
        _ => Some(snapshot.agent_operations_without_approval()),
    }
}

/// The text the field shows for a setting's state (49.5 "칸이 보이는 것"): `None` for a value
/// that is not known (the field shows nothing), the empty text for an unset or invalid
/// value, the value's text otherwise. A sent text is compared with this one.
pub(crate) fn shown_text(state: &SettingState) -> Option<SharedString> {
    match state {
        SettingState::Unknown => None,
        SettingState::Unset | SettingState::Invalid { .. } => Some(SharedString::default()),
        SettingState::Set(value) => Some(value_text(value)),
    }
}

/// The placeholder of an empty field: the default an appearance item is drawn with
/// (`dark`, `soft_shadow`, `14`, `15`); a path item has none (49.5).
pub(crate) fn placeholder(item: &SettingsItem) -> Option<SharedString> {
    match item.key {
        SettingKey::Language => Some(hbs_workspace::Language::default().code().into()),
        SettingKey::ThemeMode => Some(mode_word(THEME_MODE_DEFAULT)),
        SettingKey::ButtonDepth => Some(ButtonDepthSetting::default().word().into()),
        SettingKey::UiFontSize => Some(SharedString::from(UI_FONT_DEFAULT.to_string())),
        SettingKey::ContentFontSize => Some(SharedString::from(CONTENT_FONT_DEFAULT.to_string())),
        SettingKey::ClaudePath
        | SettingKey::CodexNodePath
        | SettingKey::CodexEntryPath
        | SettingKey::CopilotPath
        | SettingKey::CodexCliPath
        | SettingKey::AgentOperationsWithoutApproval => None,
    }
}

/// The font size in use for a font size key (49.5: the set value, the default when it is
/// unset or invalid); `None` while the value is not known or for another key.
pub(crate) fn font_in_use(key: SettingKey, state: &SettingState) -> Option<u32> {
    let default = match key {
        SettingKey::UiFontSize => UI_FONT_DEFAULT,
        SettingKey::ContentFontSize => CONTENT_FONT_DEFAULT,
        _ => return None,
    };
    match state {
        SettingState::Set(SettingValue::Px(px)) => Some(*px),
        SettingState::Unset | SettingState::Invalid { .. } => Some(default),
        SettingState::Set(_) | SettingState::Unknown => None,
    }
}

/// What a field's text, or a press, asks of the settings service: `Settings::set` with the
/// value, or `Settings::reset`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingChange {
    Set(SettingValue),
    Reset,
}

/// The input check of the field of an appearance setting (49.5 "보내기"), the one function the
/// window's field and the AI operation `set_setting` call (contract 59 3.2; plan J7): an empty
/// text resets the key; the screen language is `en` or `ko` and a mode one of the three words,
/// letter for letter; a font size is ASCII digits (a number beyond `u32` is out of range,
/// anything else is of the wrong type). A text that is not taken is refused with the reason the
/// field shows (`refused_text_in`). The workspace checks the font range when the value is sent:
/// its refusal is worded by [`field_refusal`]. An integer value is given as its decimal digits,
/// as the field holds it. The agent paths and setting 11 are no `AppearanceSetting`: this
/// function is never asked about them (contract 59 3.6).
pub fn appearance_change(
    setting: AppearanceSetting,
    text: &str,
) -> Result<SettingChange, FieldRefusal> {
    if text.is_empty() {
        return Ok(SettingChange::Reset);
    }
    match setting {
        AppearanceSetting::Language => hbs_workspace::Language::parse(text)
            .map(|l| SettingChange::Set(SettingValue::Language(l)))
            .ok_or(FieldRefusal::Invalid(SettingFault::UnknownLanguage)),
        AppearanceSetting::ThemeMode => THEME_MODE_WORDS
            .iter()
            .find(|(_, word)| *word == text)
            .map(|(mode, _)| SettingChange::Set(SettingValue::Mode(*mode)))
            .ok_or(FieldRefusal::Invalid(SettingFault::UnknownWord)),
        AppearanceSetting::UiFontSize | AppearanceSetting::ContentFontSize => {
            if !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(FieldRefusal::Invalid(SettingFault::WrongType));
            }
            text.parse::<u32>()
                .map(|px| SettingChange::Set(SettingValue::Px(px)))
                .map_err(|_| {
                    FieldRefusal::Invalid(SettingFault::OutOfRange {
                        min: FONT_PX_MIN,
                        max: FONT_PX_MAX,
                    })
                })
        }
    }
}

/// What a sent text of the field of `key` asks (49.5 "보내기"): an appearance field's text by
/// [`appearance_change`]; a path field's text resets when it is empty and is sent as it is
/// otherwise, not trimmed (the workspace refuses a path that is not absolute). Setting 11 has
/// no field and sends no text: its toggle asks [`toggle_change`].
pub(crate) fn field_change(key: SettingKey, text: &str) -> Result<SettingChange, FieldRefusal> {
    match AppearanceSetting::of(key) {
        Some(setting) => appearance_change(setting, text),
        None if text.is_empty() => Ok(SettingChange::Reset),
        None => Ok(SettingChange::Set(SettingValue::Path(Arc::from(text)))),
    }
}

/// What a press of the toggle of setting 11 asks: the other state, written as `true` or
/// `false` (`hbs_workspace.md` 「AI 조작의 승인」: the toggle writes `true` or `false`). An
/// unset, `false` or invalid value is off, so the press turns it on; `true` turns it off.
/// `None` while the value is not known: the toggle is off then (49.5 "꺼진 컨트롤").
pub(crate) fn toggle_change(snapshot: &SettingsSnapshot) -> Option<SettingChange> {
    toggle_on(snapshot).map(|on| SettingChange::Set(SettingValue::Flag(!on)))
}

/// The workspace's refusal as the view words it (49.5 "거부"): `Invalid(f)` and
/// `FileNotUsable` as they are, any other answer with its spelling (FB-2). Public with
/// [`appearance_change`]: the AI operation `set_setting` words the refusal of its `set` as the
/// window does (plan J7).
pub fn field_refusal(error: &SettingsError) -> FieldRefusal {
    match error {
        SettingsError::Invalid(fault) => FieldRefusal::Invalid(fault.clone()),
        SettingsError::FileNotUsable => FieldRefusal::FileNotUsable,
        other => FieldRefusal::Other(SharedString::from(format!("{other:?}"))),
    }
}

/// Whether an item is shown for `query` (49.8): its label or its note in either language
/// matches by the kit's `match_label`, so a reader who searches in the other language than the
/// window's finds the item too (FR-UXA-51).
pub(crate) fn matches_query(query: &str, item: &SettingsItem) -> bool {
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
        .into_iter()
        .any(|lang| {
            match_label(query, item.label_in(lang)).is_some()
                || match_label(query, item.note_in(lang)).is_some()
        })
}

/// The indices into `SETTINGS_ITEMS` of the items the right column shows, in its order: those
/// of the chosen category, or with a query those of both categories that match it (49.5,
/// 49.8).
pub(crate) fn visible_items(category: SettingsCategory, query: &str) -> Vec<usize> {
    SETTINGS_ITEMS
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            if query.is_empty() {
                item.category == category
            } else {
                matches_query(query, item)
            }
        })
        .map(|(index, _)| index)
        .collect()
}

/// The banners of a snapshot in their order (49.6): the file's, the changed-on-disk banner,
/// the invalid values.
pub(crate) fn banners(lang: hbs_ui::UiLanguage, snapshot: &SettingsSnapshot) -> Vec<BannerFrame> {
    let mut banners = Vec::new();
    match &snapshot.file {
        SettingsFile::NotRead => banners.push(banner(
            BannerKind::NotRead,
            lang.label("Searching", SETTINGS_PENDING),
            None,
        )),
        SettingsFile::Broken(broken) => {
            // A settings file holds at most `SETTINGS_MAX_BYTES`, so its lines and columns are
            // far below `u32::MAX`: the conversion keeps every place an excerpt gives.
            let position = broken.excerpt().and_then(|excerpt| {
                Some((
                    u32::try_from(excerpt.line).ok()?,
                    u32::try_from(excerpt.column).ok()?,
                ))
            });
            let detail = broken.detail();
            banners.push(BannerFrame {
                detail: (!detail.is_empty()).then(|| SharedString::from(detail.to_owned())),
                excerpt: broken
                    .excerpt()
                    .map(|excerpt| SharedString::from(excerpt_text(excerpt))),
                ..banner(
                    BannerKind::FileNotUsable,
                    broken_text_in(lang, position),
                    Some(BannerButton::OpenFile),
                )
            });
        }
        SettingsFile::Unreadable(failure) => banners.push(banner(
            BannerKind::FileNotUsable,
            unreadable_text_in(lang, failure),
            Some(BannerButton::OpenFile),
        )),
        SettingsFile::TooLarge { size, limit } => banners.push(banner(
            BannerKind::FileNotUsable,
            too_large_text_in(lang, *size, *limit),
            Some(BannerButton::OpenFile),
        )),
        SettingsFile::NoFolder(error) => banners.push(BannerFrame {
            detail: folder_detail_text(error).map(SharedString::from),
            // No file to open: the folder is not known.
            ..banner(
                BannerKind::FileNotUsable,
                no_folder_text_in(lang, error),
                None,
            )
        }),
        SettingsFile::Missing | SettingsFile::Read => {}
    }
    if snapshot.changed_on_disk {
        banners.push(banner(
            BannerKind::ChangedOnDisk,
            lang.label(
                "The settings file changed on disk",
                SETTINGS_CHANGED_ON_DISK,
            ),
            Some(BannerButton::Reload),
        ));
    }
    let invalid: Vec<SettingKey> = SETTINGS_ITEMS
        .iter()
        .filter(|item| {
            matches!(
                snapshot.values[item.key.index()],
                SettingState::Invalid { .. }
            )
        })
        .map(|item| item.key)
        .collect();
    if !invalid.is_empty() {
        banners.push(banner(
            BannerKind::InvalidValues,
            invalid_banner_text_in(lang, &invalid),
            None,
        ));
    }
    banners
}

/// A banner with one line and no second line or excerpt.
fn banner(
    kind: BannerKind,
    text: impl Into<SharedString>,
    button: Option<BannerButton>,
) -> BannerFrame {
    BannerFrame {
        kind,
        text: text.into(),
        detail: None,
        excerpt: None,
        button,
    }
}

/// Identical stored values already have the effective default. Invalid raw values
/// remain resettable so their owner can remove them.
pub(crate) fn equals_default(key: SettingKey, state: &SettingState) -> bool {
    match (key, state) {
        (_, SettingState::Unset) => true,
        (SettingKey::Language, SettingState::Set(SettingValue::Language(value))) => {
            *value == hbs_workspace::Language::default()
        }
        (SettingKey::ThemeMode, SettingState::Set(SettingValue::Mode(value))) => {
            *value == THEME_MODE_DEFAULT
        }
        (SettingKey::ButtonDepth, SettingState::Set(SettingValue::Depth(value))) => {
            *value == ButtonDepthSetting::default()
        }
        (SettingKey::UiFontSize, SettingState::Set(SettingValue::Px(value))) => {
            *value == UI_FONT_DEFAULT
        }
        (SettingKey::ContentFontSize, SettingState::Set(SettingValue::Px(value))) => {
            *value == CONTENT_FONT_DEFAULT
        }
        (
            SettingKey::AgentOperationsWithoutApproval,
            SettingState::Set(SettingValue::Flag(false)),
        ) => true,
        _ => false,
    }
}

/// The record of one item (49.5): what its field holds (`text` is the field's text now), why
/// its control and its buttons are off, and its lines in the order of `ItemLineKind`.
pub(crate) fn item_frame(
    lang: hbs_ui::UiLanguage,
    item: &SettingsItem,
    snapshot: &SettingsSnapshot,
    state: &ItemState,
    text: &str,
) -> ItemFrame {
    let index = item.key.index();
    let value = &snapshot.values[index];
    let off = controls_unavailable_in(lang, &snapshot.file).map(SharedString::from);
    let field = if item.control == SettingsControl::Toggle {
        match toggle_on(snapshot) {
            Some(on) => FieldFrame::Toggle {
                on,
                text: SharedString::from(item.label_in(lang)),
            },
            None => FieldFrame::Hidden,
        }
    } else if matches!(item.control, SettingsControl::Depth | SettingsControl::Mode)
        && let SettingState::Set(value) = value
    {
        FieldFrame::Text(value_text(value))
    } else if !text.is_empty() {
        FieldFrame::Text(SharedString::from(text.to_owned()))
    } else if matches!(value, SettingState::Unknown) {
        FieldFrame::Hidden
    } else {
        FieldFrame::Empty {
            placeholder: placeholder(item),
        }
    };
    let disabled = off.clone().or_else(|| {
        state.unshowable.map(|error| {
            SharedString::from(unavailable_in(lang, &error.unavailable_reason_in(lang)))
        })
    });
    let button = |button, reason: Option<&str>| ItemButtonFrame {
        button,
        disabled: off
            .clone()
            .or_else(|| reason.map(|reason| SharedString::from(unavailable_in(lang, reason)))),
    };
    let mut buttons = Vec::new();
    if item.control == SettingsControl::FontSize {
        let in_use = font_in_use(item.key, value);
        buttons.push(button(
            ItemButton::StepDown,
            (in_use == Some(FONT_PX_MIN))
                .then_some(lang.label("minimum size", SETTINGS_SIZE_SMALLEST)),
        ));
        buttons.push(button(
            ItemButton::StepUp,
            (in_use == Some(FONT_PX_MAX))
                .then_some(lang.label("maximum size", SETTINGS_SIZE_LARGEST)),
        ));
    }
    buttons.push(button(
        ItemButton::Reset,
        if matches!(value, SettingState::Unset) {
            Some(lang.label("empty", EMPTY_REASON))
        } else if equals_default(item.key, value) {
            Some(lang.label("already at default", "이미 기본값임"))
        } else {
            None
        },
    ));
    let mut lines = Vec::new();
    if let SettingState::Invalid { raw, fault } = value {
        lines.push(ItemLine::new(
            ItemLineKind::Invalid,
            invalid_text_in(lang, raw, fault),
        ));
        match item.control {
            SettingsControl::Path => {}
            SettingsControl::Toggle => lines.push(ItemLine::new(
                ItemLineKind::TreatedAsOff,
                lang.label("Treated as off", SETTINGS_TREATED_AS_OFF),
            )),
            SettingsControl::Mode
            | SettingsControl::Language
            | SettingsControl::Depth
            | SettingsControl::FontSize => lines.push(ItemLine::new(
                ItemLineKind::DrawnWithDefault,
                lang.label("Using default for display", SETTINGS_DRAWN_WITH_DEFAULT),
            )),
        }
    }
    if item.control == SettingsControl::Toggle && toggle_on(snapshot) == Some(true) {
        lines.push(ItemLine::new(
            ItemLineKind::WithoutApproval,
            lang.label(
                "AI operations · Proceeding without approval (setting 11)",
                SETTINGS_WITHOUT_APPROVAL,
            ),
        ));
    }
    if let Some((refusal, _)) = &state.refused {
        lines.push(ItemLine::new(
            ItemLineKind::Refused,
            refused_text_in(lang, refusal),
        ));
    }
    match &snapshot.stored[index] {
        Stored::Yes => {}
        Stored::Writing => lines.push(ItemLine::new(
            ItemLineKind::Writing,
            lang.label("Saving", SETTINGS_WRITING),
        )),
        Stored::No(refusal) => {
            let text = match (refusal, &state.failure) {
                (WriteRefusal::Io(failure), Some(full)) if full.failure == *failure => {
                    write_failure_text_in(lang, full)
                }
                _ => not_stored_text_in(lang, refusal),
            };
            lines.push(ItemLine::new(ItemLineKind::NotStored, text));
        }
    }
    if item.control == SettingsControl::Path {
        if let Some(line) = path_use_line_in(lang, &snapshot.paths[index]) {
            lines.push(line);
        }
        lines.push(ItemLine::new(
            ItemLineKind::NextAgent,
            lang.label("Applies to the next agent session", SETTINGS_NEXT_AGENT),
        ));
    }
    ItemFrame {
        key: item.key,
        control: item.control,
        field,
        disabled,
        buttons,
        lines,
    }
}

#[cfg(test)]
mod search_language_tests {
    use super::*;
    use crate::items::SETTINGS_ITEMS;
    use hbs_workspace::SettingKey;

    fn keys(query: &str) -> Vec<SettingKey> {
        visible_items(SettingsCategory::Appearance, query)
            .into_iter()
            .map(|index| SETTINGS_ITEMS[index].key)
            .collect()
    }

    /// FR-UXA-51: catches a search that matches the window's language only. `언어` and
    /// `Language` both find the language item, whatever the window's language. Before FX-UI1b
    /// each query found nothing in the other language's window.
    #[test]
    fn a_query_in_either_language_finds_the_item() {
        assert_eq!(keys("언어"), [SettingKey::Language]);
        // The English description of setting 11 holds the letters of the query in order (the
        // kit's scattered match): the search shows it too (49.8; package AIC-S).
        assert_eq!(
            keys("Language"),
            [
                SettingKey::Language,
                SettingKey::AgentOperationsWithoutApproval
            ]
        );
    }
}
