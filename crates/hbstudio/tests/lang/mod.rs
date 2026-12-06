//! The screen text in both languages through the assembly (S7-LANG2, S7-LANG3, ACC-7.5, UI-14):
//! every place of the package's table is drawn in a window of the assembled app and its painted
//! text is read in English (the default) and in Korean, and the open overlays follow a change of
//! the language without being opened again.
//!
//! Painted text is read through the kit's text selectors (`hbs_ui::text_selector`): an
//! element with that selector was painted in the last frame (`debug_bounds`).
//!
//! - `source`: the subview buttons, the find bar, the tab strip and the editor's completion
//!   menu and mark strip.
//! - `finder`: the file finder and the two pickers of the workspace.
//! - `windows`: the settings window's make-safe button and combo box, the welcome tab's folder
//!   windows and the center's layout restore error.
//! - `commands`: the palette's reasons of the debug commands, the verdict row's way to the
//!   source, the pack confirmation, the five buttons that name an operation, and the kit's
//!   fixed words against the declared pairs.
//! - `panels`: S7-LANG3's places that the assembly reaches: the outline panel's state line, the
//!   problems panel's labels and the diagram's timeline marks.
//! - `switch`: review I9: a message made at an event follows a language change (the pack
//!   manager's message line, the idle limit's notice, the message item and the notice list).
//! - `sweep`: every panel, subview, menu, overlay, dialog and settings category of the app,
//!   started in each language, read through the platform's text system (ACC-7.25, UXR-L2).

mod commands;
mod finder;
mod panels;
mod source;
mod sweep;
mod switch;
mod windows;

use std::time::Duration;

use gpui::{Bounds, Modifiers, Pixels};
use hbs_workspace::{Language, SettingKey, SettingValue};

use crate::support::{AppHarness, WindowDriver};

/// The two languages, English (the default) first, each with the language of the kit.
pub(crate) const LANGUAGES: [(Language, hbs_ui::UiLanguage); 2] = [
    (Language::English, hbs_ui::UiLanguage::English),
    (Language::Korean, hbs_ui::UiLanguage::Korean),
];

/// Sets the screen language through the settings service, as the settings window does, and
/// lets the windows follow.
pub(crate) fn set_language(h: &mut AppHarness, language: Language) {
    let settings = h.read(|assembly, _| assembly.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |settings, cx| {
            settings
                .set(SettingKey::Language, SettingValue::Language(language), cx)
                .unwrap()
        })
    });
    h.settle();
}

/// The bounds of the painted text `text` in the last frame of `window`.
pub(crate) fn painted_at(window: &mut WindowDriver, text: &str) -> Option<Bounds<Pixels>> {
    let selector: &'static str = Box::leak(hbs_ui::text_selector(text).into_boxed_str());
    window.cx.debug_bounds(selector)
}

/// Whether the text `text` was painted in the last frame of `window`.
pub(crate) fn painted(window: &mut WindowDriver, text: &str) -> bool {
    painted_at(window, text).is_some()
}

/// Asserts that every text of `shown` was painted in the last frame of `window` and no text
/// of `hidden` was.
#[track_caller]
pub(crate) fn assert_painted(window: &mut WindowDriver, shown: &[&str], hidden: &[&str]) {
    for text in shown {
        assert!(painted(window, text), "{text:?} is not painted");
    }
    for text in hidden {
        assert!(!painted(window, text), "{text:?} is painted");
    }
}

/// Moves the pointer onto the element with the debug selector `selector`, waits out the
/// tooltip delay and draws: the tooltip of that element is painted in the last frame.
#[track_caller]
pub(crate) fn hover(window: &mut WindowDriver, selector: &'static str) {
    let bounds = window
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not painted"));
    hover_at(window, bounds);
}

/// [`hover`] onto `bounds`.
pub(crate) fn hover_at(window: &mut WindowDriver, bounds: Bounds<Pixels>) {
    window
        .cx
        .simulate_mouse_move(bounds.center(), None, Modifiers::none());
    window.draw();
    window.cx.executor().advance_clock(Duration::from_secs(1));
    window.draw();
}
