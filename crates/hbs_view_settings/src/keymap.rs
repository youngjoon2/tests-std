//! The keys of the settings window (`ux.md` 11; reference 3.2, the key table of Zed's
//! settings editor; S2-CG plan 7.3).
//!
//! The keys are application bindings with this view's own key context, like the shell's
//! (`hbs_ui.md`, T058 "키와 호출자의 등록 의무"): the kit's composition guard then covers them,
//! and the view adds no binding in its constructor or its render. The assembly calls
//! [`install_keymap`] once, after the shell's bindings and before
//! `hbs_ui::install_text_input_keymap`.

use gpui::{App, KeyBinding, actions};

actions!(hbs_view_settings, [FocusSearch, Close]);

/// What a key of [`SETTINGS_SEARCH_KEYMAP`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsAction {
    /// Moves focus to the search field (action `FocusSearch`).
    FocusSearch,
    /// Asks the assembly to close the settings window (action `Close`; the view emits
    /// `SettingsViewEvent::CloseRequested`).
    Close,
}

/// The key context the view's root element carries. The bindings of
/// [`SETTINGS_SEARCH_KEYMAP`] act only inside it, so they reach nothing in the main window.
pub const SETTINGS_CONTEXT: &str = "HbsSettings";

/// The keys of the settings window, each a row of the key table of reference 3.2: `ctrl-f`
/// inside the window searches, `escape` and `ctrl-w` close the window. Adding a key is a
/// contract change. In a text field `escape` is the field's own key (the kit's input
/// protection binds it there); the view answers the field's `Cancelled` as it answers `Close`
/// (`hbs_view_settings.md` 49.9).
pub const SETTINGS_SEARCH_KEYMAP: [(&str, SettingsAction); 3] = [
    ("ctrl-f", SettingsAction::FocusSearch),
    ("escape", SettingsAction::Close),
    ("ctrl-w", SettingsAction::Close),
];

/// Binds the keys of [`SETTINGS_SEARCH_KEYMAP`] in [`SETTINGS_CONTEXT`]. Call it once, before
/// `hbs_ui::install_text_input_keymap` (the kit protects only the bindings that exist when it
/// is installed).
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys(SETTINGS_SEARCH_KEYMAP.map(|(key, action)| match action {
        SettingsAction::FocusSearch => KeyBinding::new(key, FocusSearch, Some(SETTINGS_CONTEXT)),
        SettingsAction::Close => KeyBinding::new(key, Close, Some(SETTINGS_CONTEXT)),
    }));
}
