//! The status items as the window shows them (`hbstudio.md` 49.7, 49.8, 49.16 "상태 항목"):
//! the document item follows the active document tab (49.7 item 1; package S2-AG), the
//! settings item's problem and its activation, the message item's activation (the rules of
//! the notice log itself are `surface/notices.rs`, the words of the lines `surface/status.rs`).

use crate::support::korean::settings_status;
use gpui::{Modifiers, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_workspace::NavTarget;
use hbstudio::{NoticeLevel, STATUS_UNSAVED, StatusKind};

use super::{
    active_tab, active_title, document_at, document_kinds, launch, notices, open, open_project,
    overlay, press, titles,
};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// The bytes of the project's `README.md` (contract 27), which no case here writes.
const README: &[u8] = "# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes();

/// Presses the status item whose element is `selector`.
fn press_item(main: &mut WindowDriver, selector: &'static str) {
    main.draw();
    let bounds = main.cx.debug_bounds(selector).unwrap();
    main.cx.simulate_click(bounds.center(), Modifiers::none());
    main.draw();
}

/// Answers the unsaved-changes question of a tab's close with `저장 안 함` (left of `취소`).
fn dont_save(h: &AppHarness, main: &mut WindowDriver) {
    assert!(matches!(
        overlay(h),
        Some(ShellOverlay::UnsavedConfirm { .. })
    ));
    main.key("left");
    main.key("enter");
    assert_eq!(overlay(h), None);
}

/// Catches a document item that shows another open document than the active tab's (the first
/// opened, the last opened, the unsaved one: the case looks from both tabs), or that is not
/// prepared again when another tab becomes active with no document event (the shell's
/// `ctrl-pageup` and `ctrl-pagedown`, `TabEvent::Activated` alone).
#[gpui::test]
fn the_document_item_shows_the_active_tabs_document_and_follows_a_change_of_tab(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-document-item");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    // A: `README.md`, unsaved. B: `boot.hbt`, clean and active.
    open(&mut h, &scratch.project_path("README.md"));
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    open(&mut h, &scratch.project_path("tests/boot.hbt"));
    main.draw();
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), true),
            ("boot.hbt".to_owned(), false)
        ]
    );
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(document_kinds(&h), []);

    assert!(!main.key("ctrl-pageup"));
    assert_eq!(active_title(&h).as_deref(), Some("README.md"));
    assert_eq!(document_kinds(&h), [StatusKind::Unsaved]);
    assert_eq!(h.status().document[0].text, STATUS_UNSAVED);

    assert!(!main.key("ctrl-pagedown"));
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(document_kinds(&h), []);
    // The edit is A's still: the item went empty with the change of tab, not with a save.
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), true),
            ("boot.hbt".to_owned(), false)
        ]
    );
    assert_eq!(
        scratch.read(&scratch.project_path("README.md")).unwrap(),
        README
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a document item that keeps the lines of the active tab that closed, shows another
/// document than the tab that became active then (clean: nothing; unsaved: `저장 안 됨`), or
/// keeps lines when no document tab is left.
#[gpui::test]
fn closing_the_active_tab_shows_the_tab_that_becomes_active_and_no_tab_shows_nothing(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-item-close");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    // B: `boot.hbt`, clean. A: `README.md`, opened after it, unsaved and active.
    open(&mut h, &scratch.project_path("tests/boot.hbt"));
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    assert_eq!(active_title(&h).as_deref(), Some("README.md"));
    assert_eq!(document_kinds(&h), [StatusKind::Unsaved]);

    // A closes through the question with `저장 안 함`: B, clean, becomes active.
    main.key("ctrl-w");
    dont_save(&h, &mut main);
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), false)]);
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(document_kinds(&h), []);
    assert_eq!(scratch.read(&readme).unwrap(), README);

    // B, now unsaved, becomes active again when the clean tab opened after it closes.
    main.keys("y");
    assert_eq!(document_kinds(&h), [StatusKind::Unsaved]);
    open(
        &mut h,
        &scratch.project_path("tests/전원 시험/power cycle.hbt"),
    );
    main.draw();
    assert_eq!(active_title(&h).as_deref(), Some("power cycle.hbt"));
    assert_eq!(document_kinds(&h), []);
    main.key("ctrl-w");
    assert_eq!(overlay(&h), None);
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), true)]);
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(document_kinds(&h), [StatusKind::Unsaved]);

    // The last tab, unsaved, closes through the question: no document tab, nothing.
    main.key("ctrl-w");
    dont_save(&h, &mut main);
    assert!(titles(&h).is_empty());
    assert_eq!(active_tab(&h), None);
    assert_eq!(document_kinds(&h), []);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a document item that keeps the lines of the last tab, closed while its save runs,
/// until that save ends: no document event comes in between (the document closes after the
/// save) and no other tab becomes active, so only the close itself can empty the item.
#[gpui::test]
fn the_last_tab_closed_while_its_save_runs_empties_the_item_at_once(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-item-saving");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let boot = scratch.project_path("tests/boot.hbt");
    open(&mut h, &boot);
    let mut main = h.main_window();
    main.draw();
    main.keys("y");
    // Keys without settling: the save runs in the background until `settle`.
    press(&mut h, "ctrl-s");
    assert_eq!(
        document_kinds(&h),
        [StatusKind::Unsaved, StatusKind::Saving]
    );
    main.draw_now();
    press(&mut h, "ctrl-w");
    main.draw_now();
    assert!(matches!(
        overlay(&h),
        Some(ShellOverlay::UnsavedConfirm { .. })
    ));
    press(&mut h, "left");
    main.draw_now();
    press(&mut h, "enter");
    assert!(titles(&h).is_empty());
    assert!(document_at(&h, &boot).is_some());
    assert_eq!(document_kinds(&h), []);
    h.settle();
    assert_eq!(document_at(&h, &boot), None);
    assert_eq!(document_kinds(&h), []);
    assert!(
        scratch
            .read(&boot)
            .unwrap()
            .starts_with(b"yuses supply main\n")
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a message item that shows an older notice than the newest unseen one or does not
/// count the others; and (package UXR-FLOW, `ux.md` 1 「알림 목록」) a press that does not open the
/// notice list with every notice, newest first, that leaves the item showing notices the list
/// showed, or a `보기: 알림 목록` that cannot open the list again once all were seen.
#[gpui::test]
fn pressing_the_message_item_opens_the_notice_list_and_marks_all_seen(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-message");
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'
",
    );
    let mut h = launch(cx, &scratch);
    for name in ["가.hbt", "나.hbt", "다.hbt"] {
        let path = scratch.project_path(name);
        h.update(|assembly, cx| assembly.open_document(&path, NavTarget::Start, cx));
        h.settle();
    }
    let notices = notices(&h);
    assert_eq!(notices.len(), 3);
    let line = h.status().message.unwrap();
    assert_eq!(line.kind, StatusKind::NoticeError);
    assert_eq!(line.text, format!("{} 외 2건", notices[2].1));
    // The counts are in the tooltip too and are drawn uncut beside the text (FR-UXA-39).
    assert_eq!(line.tooltip, format!("{} 외 2건", notices[2].1));
    assert_eq!(line.tail.as_deref(), Some(" 외 2건"));

    let mut main = h.main_window();
    press_item(&mut main, "hbstudio-status-message");
    let list = h
        .read(|assembly, _| assembly.notice_list())
        .expect("the list");
    let shown: Vec<String> = main.update(|_, cx| {
        list.read(cx)
            .rows()
            .iter()
            .map(|row| row.text.to_string())
            .collect()
    });
    assert_eq!(
        shown,
        vec![
            notices[2].1.clone(),
            notices[1].1.clone(),
            notices[0].1.clone()
        ]
    );
    assert_eq!(
        main.update(|_, cx| list.read(cx).head_in(hbs_ui::UiLanguage::Korean)),
        "알림 3건 · 기록 상한 100건"
    );
    assert_eq!(h.status().message, None, "every notice was seen");
    main.key("escape");
    assert_eq!(h.read(|assembly, _| assembly.notice_list()), None);
    assert_eq!(overlay(&h), None);
    // The command opens the list again with the same notices.
    let shell = super::shell(&h);
    let ran = main
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.view.notices", w, cx)));
    assert_eq!(ran, Ok(()));
    h.settle();
    main.draw();
    let again = h
        .read(|assembly, _| assembly.notice_list())
        .expect("the list again");
    assert_eq!(main.update(|_, cx| again.read(cx).rows().len()), 3);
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
    scratch.write(
        &scratch.settings_file(),
        b"language = 'ko'\ntheme_mode = \"purple\"\n",
    );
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
