//! A settings file that cannot be used (49.5 "꺼진 컨트롤", 49.6; `ux.md` 11 "쓸 수 없는
//! 파일"): a file another handle locked, a file over the size limit, app folders that are not
//! known. The broken texts are in `files`.

use super::*;
use gpui::TestAppContext;
use hbs_view_settings::{BannerButton, BannerFrame, BannerKind, SettingsView, SettingsViewEvent};
use hbs_workspace::{FolderError, KnownFolder, SETTINGS_MAX_BYTES, SettingsFile};

use crate::support::SettingsHarness;

/// Catches values shown from a file that could not be read, a control left on, a banner
/// without the system's text, and a button `설정 파일 열기` that is missing or asks nothing.
#[gpui::test]
fn a_file_another_handle_locked_is_not_usable(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::new(cx, Some(b"theme_mode = \"dark\"\n"));
    let locked = lock_file(&h.scratch().settings_file());
    h.draw();
    let SettingsFile::Unreadable(failure) = h.snapshot().file.clone() else {
        panic!("not unreadable: {:?}", h.snapshot().file);
    };
    assert!(!failure.message.is_empty());
    assert_eq!(
        h.frame().banners,
        [banner(
            BannerKind::FileNotUsable,
            &format!(
                "설정 파일을 읽지 못함: 운영체제 원문: {}",
                failure.message.trim()
            ),
            Some(BannerButton::OpenFile),
        )]
    );
    assert_eq!(all_items(&mut h), unusable_items());
    let view = h.view.clone();
    let events = h.record::<SettingsView, SettingsViewEvent>(&view);
    press_banner_button(&mut h);
    assert_eq!(events.take(), [SettingsViewEvent::OpenFileRequested]);
    drop(locked);
    h.finish();
}

/// Catches a file over the limit that is parsed or shown, and a banner without its size and
/// limit.
#[gpui::test]
fn a_file_over_the_size_limit_is_not_usable(cx: &mut TestAppContext) {
    let mut text = vec![b'#'; SETTINGS_MAX_BYTES];
    text.push(b'\n');
    assert_eq!(text.len(), 1_048_577);
    let mut h = SettingsHarness::new(cx, Some(&text));
    h.draw();
    assert!(matches!(h.snapshot().file, SettingsFile::TooLarge { .. }));
    assert_eq!(
        h.frame().banners,
        [banner(
            BannerKind::FileNotUsable,
            "설정 파일이 너무 큼: 1048577바이트, 한도 1048576바이트",
            Some(BannerButton::OpenFile),
        )]
    );
    assert_eq!(all_items(&mut h), unusable_items());
    h.finish();
}

/// The banner of app folders that are not known, and the items: nothing to open.
fn assert_no_folder(h: &mut SettingsHarness, text: &str, detail: Option<&str>) {
    h.draw();
    assert!(matches!(h.snapshot().file, SettingsFile::NoFolder(_)));
    assert_eq!(
        h.frame().banners,
        [BannerFrame {
            detail: detail.map(|detail| detail.to_owned().into()),
            ..banner(BannerKind::FileNotUsable, text, None)
        }]
    );
    assert_eq!(all_items(h), unusable_items());
}

/// Catches a banner that leaves out the folder asked for or the system's text (S2-CG
/// decisions 22), and a button to open a file whose folder is not known.
#[gpui::test]
fn roaming_app_folders_that_are_not_known_name_the_folder_and_the_system_text(
    cx: &mut TestAppContext,
) {
    let mut h = SettingsHarness::without_folders(
        cx,
        FolderError::Unavailable {
            folder: KnownFolder::RoamingAppData,
            os_code: -2147024894,
            message: "EXAMPLE 시스템의 글".to_owned(),
        },
    );
    assert_no_folder(
        &mut h,
        "설정 폴더를 알 수 없음: 시스템 오류 -2147024894",
        Some("Roaming AppData: EXAMPLE 시스템의 글"),
    );
    h.finish();
}

/// Catches the local folder named as the roaming one.
#[gpui::test]
fn local_app_folders_that_are_not_known_name_the_local_folder(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::without_folders(
        cx,
        FolderError::Unavailable {
            folder: KnownFolder::LocalAppData,
            os_code: 3,
            message: "EXAMPLE".to_owned(),
        },
    );
    assert_no_folder(
        &mut h,
        "설정 폴더를 알 수 없음: 시스템 오류 3",
        Some("Local AppData: EXAMPLE"),
    );
    h.finish();
}

/// Catches a system without the known-folder call shown with the fixed phrase of an unknown
/// value instead of its words (S2-CG decisions 22).
#[gpui::test]
fn a_system_without_the_known_folder_call_says_so(cx: &mut TestAppContext) {
    let mut h = SettingsHarness::without_folders(cx, FolderError::NoCall);
    assert_no_folder(
        &mut h,
        "설정 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음",
        None,
    );
    h.finish();
}
