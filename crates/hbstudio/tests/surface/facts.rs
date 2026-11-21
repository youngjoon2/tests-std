//! Values two crates hold for one fact (`hbstudio.md` 49.9, 49.24; S2-CG plan 7.4 item 8).
//! The assembly applies the workspace's font settings to the kit's appearance, so the two
//! ranges and defaults must agree; and the source view gives the kit's menu the completion
//! list of contract 25, so the list's bound and the menu's bound must be one (contract row c2,
//! S2-CG decisions 13).

use hbs_ui::editor::MENU_ITEMS_MAX;
use hbs_ui::metrics::FontSize;
use hbs_workspace::{
    COMPLETION_ITEMS_MAX, CONTENT_FONT_DEFAULT, FONT_PX_MAX, FONT_PX_MIN, THEME_MODE_DEFAULT,
    ThemeModeSetting, UI_FONT_DEFAULT,
};

/// Catches a completion list longer than the kit's menu takes (`set_menu` would refuse it with
/// `TooManyItems`), or a menu bound that cuts the list again.
#[test]
fn the_completion_bound_is_the_menus() {
    assert_eq!(COMPLETION_ITEMS_MAX, MENU_ITEMS_MAX);
}

/// Catches a font range or a default that one crate changes and the other does not: a size
/// the settings accept that the kit refuses, or a default drawn differently by the two.
#[test]
fn the_settings_font_range_and_defaults_are_the_kits() {
    assert_eq!(u32::from(FontSize::MIN.value()), FONT_PX_MIN);
    assert_eq!(u32::from(FontSize::MAX.value()), FONT_PX_MAX);
    assert_eq!(u32::from(FontSize::UI_DEFAULT.value()), UI_FONT_DEFAULT);
    assert_eq!(
        u32::from(FontSize::CONTENT_DEFAULT.value()),
        CONTENT_FONT_DEFAULT
    );
    for px in FONT_PX_MIN..=FONT_PX_MAX {
        let size = FontSize::new(i32::try_from(px).unwrap()).unwrap();
        assert_eq!(u32::from(size.value()), px);
    }
    assert!(FontSize::new(i32::try_from(FONT_PX_MIN).unwrap() - 1).is_err());
    assert!(FontSize::new(i32::try_from(FONT_PX_MAX).unwrap() + 1).is_err());
    assert_eq!(THEME_MODE_DEFAULT, ThemeModeSetting::System);
}
