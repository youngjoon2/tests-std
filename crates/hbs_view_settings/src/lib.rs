//! The settings view (contract 49; S2-CG plan 7.3; `docs/interfaces/hbs_view_settings.md`):
//! the content of the settings window over the workspace's `Settings`. A view crate (plan
//! G-8): it registers nothing and names no shell item and no other view.
//!
//! - `items`: the two categories and the eleven items, with the control of each, and the four
//!   appearance settings an AI operation may set.
//! - `keymap`: the three keys of the settings window, its two actions by id and the function
//!   that builds their bindings (contract change KEY-C).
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
mod prepare;
mod text;
mod view;

pub use frame::{
    BannerButton, BannerFrame, BannerKind, CategoryFrame, FieldFrame, ItemButton, ItemButtonFrame,
    ItemFrame, ItemLine, ItemLineKind, SettingsFrame, UnknownListFrame, UnknownRowFrame,
};
pub use items::{
    APPEARANCE_SETTINGS, AppearanceSetting, SETTINGS_CATEGORIES, SETTINGS_ITEMS, SettingsCategory,
    SettingsControl, SettingsItem, settings_item,
};
pub use keymap::{
    Close, FocusSearch, SETTINGS_ACTIONS, SETTINGS_CONTEXT, SETTINGS_SEARCH_KEYMAP, SettingsAction,
    key_binding,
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
pub use view::{SettingsServices, SettingsView, SettingsViewEvent};
