//! The settings file and the disk (49.3 item 2, 49.6; `ux.md` 11 "디스크에서 바뀐 설정
//! 파일"): a file changed on disk after a write, its banner and `다시 읽기`, and the read when
//! the window opens.

use super::*;
use gpui::{AppContext, TestAppContext};
use hbs_view_settings::{BannerButton, BannerKind, ItemLineKind, SettingsServices, SettingsView};
use hbs_workspace::SettingKey;

use crate::support::SettingsHarness;

/// Catches a write over bytes the view did not read, a missing banner or button, a key not
/// shown as not stored, a button `다시 읽기` that does not read, and a banner that outlives the
/// read.
#[gpui::test]
fn a_file_changed_on_disk_is_not_written_until_it_is_read_again(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\n"));
    h.draw();
    enter(&mut h, SettingKey::UiFontSize, "18");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 18\n"[..])
    );
    assert_eq!(h.frame().banners, []);
    // Another writer changes the file; the view writes again.
    h.scratch().write_settings(b"ui_font_size = 20\n");
    enter(&mut h, SettingKey::UiFontSize, "19");
    h.draw();
    assert_eq!(
        h.scratch().settings_bytes().as_deref(),
        Some(&b"ui_font_size = 20\n"[..])
    );
    assert_eq!(
        h.frame().banners,
        [banner(
            BannerKind::ChangedOnDisk,
            "디스크의 설정 파일이 바뀌었습니다",
            Some(BannerButton::Reload)
        )]
    );
    assert_eq!(
        item(&mut h, SettingKey::UiFontSize).lines,
        [line(
            ItemLineKind::NotStored,
            "저장하지 못함: 디스크의 설정 파일이 바뀜"
        )]
    );
    press_banner_button(&mut h);
    h.draw();
    assert_eq!(h.frame().banners, []);
    let read = item(&mut h, SettingKey::UiFontSize);
    assert_eq!(read.field, text("20"));
    assert_eq!(read.lines, []);
    // Focus was on the banner's button, which is gone: it is on the search field.
    let search = h.view_focus();
    assert!(h.is_focused(&search));
    h.finish();
}

/// Catches a window that shows what the service read before it opened (49.3 item 2: the
/// window reads the file when it opens) and a service that polls the file.
#[gpui::test]
fn opening_the_window_reads_the_file_again(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"ui_font_size = 16\n"));
    h.draw();
    h.scratch().write_settings(b"ui_font_size = 20\n");
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("16"));
    // The assembly opens a settings window over the same service.
    let services = SettingsServices {
        settings: h.settings.clone(),
    };
    let appearance = h.appearance.clone();
    let _second =
        h.cx.update(|window, cx| cx.new(|cx| SettingsView::new(services, appearance, window, cx)));
    h.draw();
    assert_eq!(item(&mut h, SettingKey::UiFontSize).field, text("20"));
    h.finish();
}
