//! Reusable, domain-independent controls and appearance values.

mod action_row;
pub use action_row::action_row;
mod appearance;
mod button;
mod fonts;
mod surface;
pub use fonts::{FontInstallError, install_fonts};
pub use surface::{ButtonDepth, ButtonKind};
pub mod clipboard;
pub mod combobox;
mod count_words;
pub use count_words::english_noun;
pub mod debug_display;
pub mod editor;
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod focus;
mod text_frame;
pub use text_frame::{TextFrame, painted_text, text_selector};
pub mod icons;
mod input_buffer;
mod input_focus;
mod input_keymap;
mod key_label;
mod label_text;
pub mod lane;
pub mod list;
pub mod menu;
pub mod metrics;
pub mod modal;
pub mod path_window;
pub mod picker;
pub mod scrollbar;
pub mod source_check;
pub mod split;
pub mod table;
pub mod tabs;
mod text_area;
mod text_input;
pub mod theme;
mod toggle;
mod tooltip;
pub mod tree;

pub use appearance::{UiAppearance, UiLanguage, UiPhrase, UiStyle};
pub use button::{Button, DERIVED_STYLES, StatusLabel, StatusTone};
pub use focus::{FocusRegion, focus_handle, focus_scope, restore_hidden_focus};
pub use input_keymap::{AREA_EDIT_KEYS, EDIT_KEYS, TEXT_AREA_CONTEXT};
pub use input_keymap::{
    KeymapReplaceError, TEXT_INPUT_COMPOSING_CONTEXT, TEXT_INPUT_CONTEXT,
    install_text_input_keymap, replace_key_bindings,
};
pub use key_label::key_label;
pub use text_area::{
    TEXT_AREA_MAX_BYTES, TEXT_AREA_MAX_LINES, TEXT_AREA_MIN_LINES, TextArea, TextAreaEvent,
    TextAreaFrame,
};
pub use text_input::{InputError, InputFrame, InputTextStyle, TextInput, TextInputEvent};
pub use toggle::{Toggle, toggle_selector};
pub use tooltip::{Tooltip, TruncatedLabel};

#[cfg(test)]
mod tests;
