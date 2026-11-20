//! The status items as the window shows them (`hbstudio.md` 49.7, 49.8, 49.16 "상태 항목"):
//! the settings item's problem and its activation, the message item's activation (the rules of
//! the notice log itself are `surface/notices.rs`, the words of the lines `surface/status.rs`).

use gpui::{Modifiers, TestAppContext};
use hbs_workspace::NavTarget;
use hbstudio::{NoticeLevel, StatusKind, settings_status};

use super::{launch, notices};
use crate::support::{ScratchApp, WindowDriver};

/// Presses the status item whose element is `selector`.
fn press_item(main: &mut WindowDriver, selector: &'static str) {
    main.draw();
    let bounds = main.cx.debug_bounds(selector).unwrap();
    main.cx.simulate_click(bounds.center(), Modifiers::none());
    main.draw();
}

/// Catches a message item that shows an older notice than the newest unseen one, does not
/// count the others, or does not show the next one when it is pressed.
#[gpui::test]
fn pressing_the_message_item_marks_its_notice_seen_and_shows_the_next(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-message");
    let mut h = launch(cx, &scratch);
    for name in ["가.hbt", "나.hbt"] {
        let path = scratch.project_path(name);
        h.update(|assembly, cx| assembly.open_document(&path, NavTarget::Start, cx));
        h.settle();
    }
    let notices = notices(&h);
    assert_eq!(notices.len(), 2);
    let line = h.status().message.unwrap();
    assert_eq!(line.kind, StatusKind::NoticeError);
    assert_eq!(line.text, format!("{} 외 1건", notices[1].1));
    assert_eq!(line.tooltip, notices[1].1);

    let mut main = h.main_window();
    press_item(&mut main, "hbstudio-status-message");
    let line = h.status().message.unwrap();
    assert_eq!(line.text, notices[0].1);
    press_item(&mut main, "hbstudio-status-message");
    assert_eq!(h.status().message, None);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a refusal of the shell's query field (`ShellNotice`) that is not a notice, or that
/// is a failure rather than a warning (49.8: a refused input the user can correct).
#[gpui::test]
fn a_query_the_palette_refuses_is_a_warning_notice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-shell-notice");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-shift-p");
    let shell = super::shell(&h);
    let picker = main.update(|_, cx| shell.read(cx).palette().unwrap());
    super::type_query(&mut main, &picker, "줄\n바꿈");
    let notices = notices(&h);
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(notices[0].0, NoticeLevel::Warning);
    assert!(!notices[0].1.is_empty());
    assert_eq!(h.status().message.unwrap().kind, StatusKind::NoticeWarning);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a settings item that does not follow the settings snapshot, or whose press does
/// not open the settings window.
#[gpui::test]
fn the_settings_item_shows_the_snapshots_problem_and_its_press_opens_the_settings_window(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-settings-item");
    scratch.write(&scratch.settings_file(), b"theme_mode = \"purple\"\n");
    let mut h = launch(cx, &scratch);
    let snapshot = h.read(|assembly, cx| assembly.models().settings().read(cx).snapshot());
    let line = h.status().settings.unwrap();
    assert_eq!(line.kind, StatusKind::SettingsInvalid);
    assert_eq!(Some(line), settings_status(&snapshot));

    let mut main = h.main_window();
    assert_eq!(h.read(|assembly, _| assembly.settings_window()), None);
    press_item(&mut main, "hbstudio-status-settings");
    assert!(h.read(|assembly, _| assembly.settings_window()).is_some());
    assert_eq!(h.cx.windows().len(), 2);
    drop(main);
    drop(h);
    scratch.finish();
}
