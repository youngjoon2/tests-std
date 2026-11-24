//! What a frame costs (49.3 item 5, PF-1): the view prepares what it draws when an event or
//! an input arrives, and a frame only draws it.

use super::*;
use gpui::TestAppContext;
use hbs_view_settings::{BannerKind, ItemLineKind, SettingsFrame};
use hbs_workspace::fixtures::SETTINGS_INVALID_MODE;

use crate::support::SettingsHarness;

/// The address of the text of the invalid-values banner and of the mode's invalid line: texts
/// the view words when it prepares, so a new preparation gives new texts.
fn worded(frame: &SettingsFrame) -> (*const u8, *const u8) {
    let banner = frame
        .banners
        .iter()
        .find(|banner| banner.kind == BannerKind::InvalidValues)
        .unwrap();
    let line = frame
        .items
        .iter()
        .find(|item| item.key == hbs_workspace::SettingKey::ThemeMode)
        .unwrap()
        .lines
        .iter()
        .find(|line| line.kind == ItemLineKind::Invalid)
        .unwrap();
    (banner.text.as_ptr(), line.text.as_ptr())
}

/// Catches a render that words, sorts or builds again what it draws: two frames over the same
/// snapshot and the same inputs draw the very same texts. An input prepares anew.
#[gpui::test]
fn frames_over_the_same_snapshot_do_not_prepare_again(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(SETTINGS_INVALID_MODE));
    h.draw();
    let first = h.frame();
    h.draw();
    h.draw_now();
    let second = h.frame();
    assert_eq!(first, second);
    assert_eq!(worded(&first), worded(&second));
    // The search changes and changes back: the view prepared twice.
    let search = h.view_focus();
    h.focus(&search);
    put(&mut h, "테마");
    put(&mut h, "");
    let third = h.frame();
    assert_eq!(first, third);
    assert_ne!(worded(&first).0, worded(&third).0);
    h.finish();
}
