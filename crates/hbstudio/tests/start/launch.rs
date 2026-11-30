//! The start (`hbstudio.md` 49.3, 49.16 "시작"): the window waits for the UI-state read and for
//! nothing else, the shell is drawn while the folder is scanned (PF-5), and every start
//! problem opens the window with the default layout and one notice.
//!
//! The UI-state files of these cases are hand-made data files beside this one
//! (`data/refused_layout.json`, `data/broken.json`): their `version` member is a name of
//! `tools/policy/wire-keys.txt`, which no Rust string literal outside `hbs_wire` may hold.

use gpui::TestAppContext;
use hbs_shell::{LayoutState, PreferredSize, Region, layout_from_text};
use hbs_view_explorer::{EXPLORER_NO_FOLDER, EXPLORER_SCANNING, ExplorerState};
use hbs_workspace::{FolderError, KnownFolder, ui_state_from_text};
use hbstudio::{
    AppInputs, NoticeLevel, STATUS_ITEMS, StatusKind, fixtures::part1::expected_explorer_after_open,
};

use super::{Log, explorer, launch, notices, shell};
use crate::support::{AppHarness, ScratchApp};

/// Studio sizes its two sidebars and the open Run and debug panel at the 14-DIP design font.
fn studio_default_layout() -> LayoutState {
    let mut layout = LayoutState::default();
    layout.regions[Region::Auxiliary.index()].open = false;
    layout.regions[Region::Left.index()].preferred = PreferredSize::WidthRem(270. / 14.);
    layout.regions[Region::Right.index()].preferred = PreferredSize::WidthRem(290. / 14.);
    layout.regions[Region::Bottom.index()].preferred = PreferredSize::HeightRem(250. / 14.);
    layout
}

/// `state` with no active panel ids: the shell picks the first registered panel of a region
/// for a layout that names none (`hbs_shell.md`, "창 배치 상태 값"), so the default layout a
/// window opens with names the explorer on the left. The left region names one.
fn without_panels(mut state: LayoutState) -> LayoutState {
    assert!(state.regions[Region::Left.index()].active_panel.is_some());
    for region in &mut state.regions {
        region.active_panel = None;
    }
    state
}

/// A programmatic reveal and a second move on the same line both reach the status bar.
#[gpui::test]
fn the_status_bar_tracks_line_and_unicode_column_of_the_source_caret(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("studio-status-caret");
    let path = scratch.project_path("cursor.hbt");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    scratch.write(&path, "first\n가나다\n".as_bytes());
    let mut h = launch(cx, &scratch);
    h.update(|a, cx| a.open_document(&path, hbs_workspace::NavTarget::Start, cx));
    h.settle();
    let source = h.read(|a, cx| {
        let tab = a.shell().unwrap().read(cx).active_tab().unwrap();
        a.source_view(&tab).unwrap()
    });
    let mut main = h.main_window();
    for (offset, expected) in [(6, "Ln 2, Col 1"), (9, "Ln 2, Col 2")] {
        main.update(|window, cx| {
            source
                .update(cx, |source, cx| {
                    source.reveal(
                        &hbs_workspace::NavTarget::Range {
                            range: hbs_text::ByteRange {
                                start: offset,
                                end: offset,
                            },
                            revision: None,
                        },
                        window,
                        cx,
                    )
                })
                .unwrap();
        });
        h.settle();
        main.draw();
        assert!(crate::lang::painted(&mut main, expected), "{expected}");
    }
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a window that opens before the UI-state read answered, a shell that waits for the
/// scan, an explorer that says "no folder" or "no rows" while it scans, or a start that does
/// not register the explorer panel and the three status items.
#[gpui::test]
fn the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-launch");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_project();
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    assert_eq!(h.read(|assembly, _| assembly.main_window()), None);
    assert!(h.read(|assembly, _| assembly.shell()).is_none());
    assert!(h.read(|assembly, _| assembly.explorer()).is_none());
    h.settle();
    let mut main = h.main_window();
    main.draw();
    let frame = explorer(&h);
    assert_eq!(frame.state, ExplorerState::NoFolder);
    assert_eq!(frame.message.as_deref(), Some(EXPLORER_NO_FOLDER));

    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    // No pending work runs: the scan has not ended, and the window draws.
    main.draw_now();
    let frame = explorer(&h);
    assert_eq!(frame.state, ExplorerState::Scanning);
    assert_eq!(frame.message.as_deref(), Some(EXPLORER_SCANNING));
    let shell_frame = h.cx.read(|cx| shell(&h).read(cx).frame());
    assert!(shell_frame.regions[Region::Left.index()].is_some());
    assert!(shell_frame.status.is_some());

    h.settle();
    main.draw();
    let frame = explorer(&h);
    assert_eq!(frame.state, ExplorerState::Ready);
    assert_eq!(frame.message, None);
    assert_eq!(
        *frame.rows,
        *expected_explorer_after_open(hbs_ui::UiLanguage::Korean)
    );
    assert_eq!(STATUS_ITEMS.len(), 3);
    assert!(notices(&h).is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches app folders that are not known ending the start, a second notice for the same
/// cause, a notice without the folder and the system's text, or a settings item that does not
/// say that settings cannot be used.
#[gpui::test]
fn unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable(
    cx: &mut TestAppContext,
) {
    let error = FolderError::Unavailable {
        folder: KnownFolder::RoamingAppData,
        os_code: 5,
        message: " EXAMPLE 거부\r\n".to_owned(),
    };
    let mut h = AppHarness::start(cx, AppInputs::new(Err(error))).unwrap();
    h.settle();
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            "App folder unavailable: system error 5 · Roaming AppData: EXAMPLE 거부".to_owned()
        )]
    );
    let status = h.status();
    let settings = status.settings.unwrap();
    assert_eq!(settings.kind, StatusKind::SettingsUnavailable);
    assert_eq!(
        settings.text,
        "Unavailable (settings folder unavailable: system error 5)"
    );
    assert_eq!(status.message.unwrap().kind, StatusKind::NoticeError);
    assert_eq!(
        without_panels(h.cx.read(|cx| shell(&h).read(cx).state())),
        studio_default_layout()
    );
}

/// Catches the words of a system without the known-folder call.
#[gpui::test]
fn a_system_without_the_known_folder_call_is_named(cx: &mut TestAppContext) {
    let mut h = AppHarness::start(cx, AppInputs::new(Err(FolderError::NoCall))).unwrap();
    h.settle();
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            "App folder unavailable: the system does not provide an app folder location".to_owned()
        )]
    );
}

/// Catches a rejected UI-state file that keeps the window closed, is not a notice, is a
/// notice without the place it was moved to, or opens a layout other than the default one.
#[gpui::test]
fn a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-rejected");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.ui_state_file(), include_bytes!("data/broken.json"));
    let h = launch(cx, &scratch);
    let kept = scratch.folders().local.join("ui-state.rejected-1.json");
    let notices = notices(&h);
    assert_eq!(notices.len(), 1, "{notices:?}");
    let (level, text) = &notices[0];
    assert_eq!(*level, NoticeLevel::Error);
    assert!(text.starts_with("화면 상태 파일을 쓰지 않음: "), "{text}");
    assert!(
        text.ends_with(&format!(": {}(으)로 옮김", kept.display())),
        "{text}"
    );
    assert_eq!(
        without_panels(h.cx.read(|cx| shell(&h).read(cx).state())),
        studio_default_layout()
    );
    drop(h);
    scratch.finish();
}

/// Catches a layout text the shell refuses that ends the start, is not one notice, opens
/// another layout than the default one, or is dropped from the UI state file at the next
/// quit (`layout_rejected`, 49.10).
#[gpui::test]
fn a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-layout");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.ui_state_file(),
        include_bytes!("data/refused_layout.json"),
    );
    let mut h = launch(cx, &scratch);
    let cause = layout_from_text("not a layout")
        .unwrap_err()
        .text_in(hbs_ui::UiLanguage::Korean);
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            format!("창 배치를 되살리지 못함: {cause}")
        )]
    );
    assert_eq!(
        without_panels(h.cx.read(|cx| shell(&h).read(cx).state())),
        studio_default_layout()
    );

    let log = Log::quit_order(&mut h);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    h.settle();
    assert_eq!(log.take(), ["ui state saved", "quit"]);
    let saved = ui_state_from_text(&scratch.read(&scratch.ui_state_file()).unwrap()).unwrap();
    assert_eq!(saved.layout_rejected.as_deref(), Some("not a layout"));
    let layout = layout_from_text(saved.layout.as_deref().unwrap()).unwrap();
    assert_eq!(without_panels(layout), studio_default_layout());
    assert_eq!(h.read(|assembly, _| assembly.main_window()), None);
    drop(main);
    drop(h);
    scratch.finish();
}
