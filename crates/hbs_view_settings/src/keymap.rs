//! The keys of the settings window (`ux.md` 11; reference 3.2, the key table of Zed's
//! settings editor; S2-CG plan 7.3).
//!
//! The keys are application bindings with this view's own key context, like the shell's
//! (`hbs_ui.md`, T058 "키와 호출자의 등록 의무"): the kit's composition guard then covers them,
//! and the view adds no binding in its constructor or its render. Contract change KEY-C
//! (`hbs_view_settings.md` KEY-C 1): [`SETTINGS_SEARCH_KEYMAP`] is the declaration of the
//! default table, [`SETTINGS_ACTIONS`] the view's actions with their ids, and [`key_binding`]
//! builds the gpui binding of an id; the assembly's apply function registers the effective table.

use gpui::{App, KeyBinding, KeyBindingContextPredicate, actions};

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

/// The view's actions as `(id, action, title in both languages)` (`hbs_keymap.md` 12.1: both
/// free, in the context `Settings`, whose gpui context is [`SETTINGS_CONTEXT`]).
pub const SETTINGS_ACTIONS: [(&str, SettingsAction, hbs_ui::UiPhrase); 2] = [
    (
        "settings.search.focus",
        SettingsAction::FocusSearch,
        hbs_ui::UiPhrase::new("Settings: Search", "설정: 검색"),
    ),
    (
        "settings.window.close",
        SettingsAction::Close,
        hbs_ui::UiPhrase::new("Settings: Close window", "설정: 창 닫기"),
    ),
];

impl SettingsAction {
    /// The action's id (`hbs_view_settings.md` KEY-C 1).
    pub fn id(self) -> &'static str {
        match self {
            SettingsAction::FocusSearch => SETTINGS_ACTIONS[0].0,
            SettingsAction::Close => SETTINGS_ACTIONS[1].0,
        }
    }
}

/// The gpui binding of the view's action `id` for `keys` where the gpui context `predicate` is
/// active; `None` for an id that is not the view's, or keys or a predicate gpui does not read.
pub fn key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let (_, action, _) = SETTINGS_ACTIONS
        .iter()
        .find(|(listed, _, _)| *listed == id)?;
    let action: Box<dyn gpui::Action> = match action {
        SettingsAction::FocusSearch => Box::new(FocusSearch),
        SettingsAction::Close => Box::new(Close),
    };
    let context = KeyBindingContextPredicate::parse(predicate).ok()?;
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}
