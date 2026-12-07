//! The settings view (contract 49; S2-CG plan 7.3; `docs/interfaces/hbs_view_settings.md`):
//! the content of the settings window over the workspace's `Settings`. A view crate (plan
//! G-8): it registers nothing and names no shell item and no other view.
//!
//! - `items`: the two categories and the eleven items, with the control of each, and the four
//!   appearance settings an AI operation may set.
//! - `keymap`: the three keys of the settings window, its two actions by id and the function
//!   that builds their bindings (contract change KEY-C).
//! - `keys`: the key editor's model (contract change KEY-C, package KEY-G2): its rows, filters,
//!   commands and the judgment of a recorded key.
//! - `text`: the fixed strings and the pure functions that word a state.
//! - `frame`: the record of what the last render drew.
//! - `prepare`: what the view draws, prepared from a snapshot and the state of each control,
//!   and the input check of the appearance fields that the AI operation `set_setting` calls
//!   too (contract 59 3.2; package AIC-S).
//! - `view`: the view entity, its services and its events.
//!
//! The view draws the workspace's settings snapshot and asks the workspace to change it. It
//! never applies appearance itself and never writes the settings file.

mod frame;
mod items;
mod keymap;
mod keys;
mod prepare;
mod text;
mod view;

pub use frame::{
    BannerButton, BannerFrame, BannerKind, CategoryFrame, FieldFrame, ItemButton, ItemButtonFrame,
    ItemFrame, ItemLine, ItemLineKind, KeyBannerFrame, KeyBannerKind, KeyButton, KeyButtonFrame,
    KeyEditorFrame, KeyRowFrame, RecorderFocus, RecorderFrame, SettingsFrame, UnknownListFrame,
    UnknownRowFrame,
};
pub use items::{
    APPEARANCE_SETTINGS, AppearanceSetting, SETTINGS_CATEGORIES, SETTINGS_ITEMS, SettingsCategory,
    SettingsControl, SettingsItem, settings_item,
};
pub use keymap::{
    Close, FocusSearch, SETTINGS_ACTIONS, SETTINGS_CONTEXT, SETTINGS_SEARCH_KEYMAP, SettingsAction,
    key_binding,
};
pub use keys::{
    CommandUse, KEY_COMMANDS, KeyCommand, KeyEditorInput, KeyFilter, KeyRow, KeyRowKind, KeyRows,
    KeyState, RecordTarget, Verdict, Words, command_use, edit_block, filtered, in_language,
    key_error_why, key_file_problem_in, key_not_stored_in, key_rows, key_write_failed_in,
    leaves_no_key, reason_words, row_places, row_still_there, source_word, stroke_text, verdict,
    whole_row_words, write_error_in,
};
pub use prepare::{SettingChange, appearance_change, controls_unavailable_in, field_refusal};
pub use text::{
    FieldRefusal, SETTINGS_CHANGED_ON_DISK, SETTINGS_DRAWN_WITH_DEFAULT, SETTINGS_FILE_ERROR,
    SETTINGS_NEXT_AGENT, SETTINGS_NO_MATCH, SETTINGS_OPEN_FILE, SETTINGS_PENDING, SETTINGS_RELOAD,
    SETTINGS_RESET, SETTINGS_SEARCH_PLACEHOLDER, SETTINGS_SIZE_LARGEST, SETTINGS_SIZE_SMALLEST,
    SETTINGS_STEP_DOWN, SETTINGS_STEP_UP, SETTINGS_TREATED_AS_OFF, SETTINGS_UNKNOWN_HEADING,
    SETTINGS_WITHOUT_APPROVAL, SETTINGS_WRITING, broken_text_in, fault_text_in, field_failure_text,
    invalid_banner_text_in, invalid_text_in, no_folder_reason_in, no_folder_text_in,
    not_stored_text_in, path_reason_text_in, path_use_line_in, refusal_text_in, refused_text_in,
    too_large_text_in, unavailable_in, unknown_row_text, unreadable_text_in,
};
pub use view::{SETTINGS_BROWSE, SettingsServices, SettingsView, SettingsViewEvent};

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_settings_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // field widths of the settings rows
                "LANGUAGE_CODE_INSET_REM",
                "FONT_SIZE_FIELD_REM",
                "LANGUAGE_FIELD_WIDTH",
                "PATH_FIELD_MIN_REM",
                "PATH_ACTIONS_MIN_REM",
                // the category column's width
                "LEFT_COLUMN_WIDTH",
                // the key recorder's width
                "RECORDER_WIDTH_REM",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
