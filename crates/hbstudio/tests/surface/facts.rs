//! Values two crates hold for one fact (`hbstudio.md` 49.9; S2-CG plan 7.4 item 8). The
//! assembly applies the workspace's font settings to the kit's appearance, so the two ranges
//! and defaults must agree. The fact `COMPLETION_ITEMS_MAX == MENU_ITEMS_MAX` joins this test
//! with contract 27 row b (S2-CGb3), which brings the first of the two names.

use hbs_ui::metrics::FontSize;
use hbs_workspace::{
    CONTENT_FONT_DEFAULT, FONT_PX_MAX, FONT_PX_MIN, THEME_MODE_DEFAULT, ThemeModeSetting,
    UI_FONT_DEFAULT,
};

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
