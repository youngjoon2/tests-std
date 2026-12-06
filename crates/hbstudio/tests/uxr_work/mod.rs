//! Package UXR-WORK (ADR 0071 decision 5, ACC-7.37): the workbench through the assembly. A
//! restarted app brings back the moved panel, the dragged column widths, each document's caret
//! and scroll and the explorer's expanded rows; a place the text no longer has is the start; the
//! maximized area is not kept; a UI state file of version 1 is refused, kept aside and said.

use std::path::Path;

use gpui::{Focusable, TestAppContext};
use hbs_shell::{AREA_MAXIMIZE, PANEL_MOVE_RIGHT, Region};
use hbs_view_source::ViewPlace;
use hbs_workspace::{NavTarget, UI_STATE_VERSION, ui_state_from_text};
use hbstudio::NoticeLevel;

use crate::start::{document_at, launch, notices, open, shell};
use crate::support::{AppHarness, ScratchApp};

const MONITOR: &str = "hbstudio.panel.monitor";
const RUN: &str = "hbstudio.panel.run";
const LONG: &str = "tests/long.hbt";

/// A test file of eighty lines, long enough to scroll.
fn long_text() -> String {
    (1..=80).map(|n| format!("# 줄 {n:02} 의 설명\n")).collect()
}

/// The caret and scroll of the view of `path`.
fn place_of(h: &AppHarness, path: &Path) -> Option<ViewPlace> {
    let id = document_at(h, path)?;
    h.read(|assembly, cx| {
        let tab = assembly.tab_of(id)?;
        assembly.source_view(&tab)?.read(cx).place(cx)
    })
}

/// The explorer's kept rows now.
fn explorer_rows(h: &AppHarness) -> Vec<String> {
    h.read(|assembly, cx| {
        assembly
            .explorer()
            .unwrap()
            .read(cx)
            .expansion_rows(hbs_workspace::EXPANDED_ROWS_MAX)
    })
}

/// The column widths the two panels have now.
fn columns(h: &AppHarness) -> (Option<u32>, Option<u32>) {
    h.read(|assembly, cx| {
        (
            assembly.results_view().unwrap().read(cx).history_width(),
            assembly.run_panel().unwrap().read(cx).summary_width(),
        )
    })
}

/// A second app over the same app folders, with the product packs: the session's folder opens.
fn relaunch(cx: &TestAppContext, scratch: &ScratchApp) -> AppHarness {
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());
    h
}

/// What the first run did: the place, the rows and the widths it left.
struct FirstRun {
    place: ViewPlace,
    rows: Vec<String>,
    columns: (Option<u32>, Option<u32>),
}

/// Opens the project and the long file, puts its caret on line 40, moves the monitor to the
/// right beside the run panel, drags both columns with their keys, expands `tests` in the
/// explorer, maximizes the bottom, and closes the window.
fn first_run(cx: &mut TestAppContext, scratch: &ScratchApp) -> FirstRun {
    // The scenario's project with the product packs: the run panel needs the analysis.
    let mut h = crate::scenario::start_scenario(cx, scratch, None);
    let long = scratch.project_path(LONG);
    scratch.write(&long, long_text().as_bytes());
    let id = open(&mut h, &long);
    let shell = shell(&h);
    let mut main = h.main_window();
    main.draw();
    let view = h.read(|assembly, _| {
        let tab = assembly.tab_of(id).unwrap();
        assembly.source_view(&tab).unwrap()
    });
    main.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.reveal(
                &NavTarget::Position {
                    line: 40,
                    column: Some(3),
                    expect: None,
                },
                window,
                cx,
            )
        })
        .unwrap()
    });
    main.draw();
    // The monitor beside the run panel: both shown at once (ACC-7.37).
    for panel in [RUN, MONITOR] {
        main.update(|window, cx| {
            shell.update(cx, |shell, cx| {
                shell.activate_panel(panel, true, window, cx)
            })
        })
        .unwrap();
        main.draw();
    }
    let moved = main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.run_command(PANEL_MOVE_RIGHT, window, cx)
        })
    });
    assert_eq!(moved, Ok(()));
    main.draw();
    let frame = main.update(|_, cx| shell.read(cx).frame());
    assert_eq!(
        frame.active_panels[Region::Right.index()].as_deref(),
        Some(MONITOR)
    );
    assert_eq!(
        frame.active_panels[Region::Bottom.index()].as_deref(),
        Some(RUN)
    );
    assert!(frame.regions[Region::Right.index()].is_some());
    assert!(frame.regions[Region::Bottom.index()].is_some());
    // Both columns dragged one step with the splitter's keys.
    let splits = h.read(|assembly, cx| {
        [
            assembly.results_view().unwrap().read(cx).history_split(),
            assembly.run_panel().unwrap().read(cx).summary_split(),
        ]
        .map(|split| split.focus_handle(cx))
    });
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.activate_panel(hbstudio::PANEL_RESULTS, false, window, cx)
        })
    })
    .unwrap();
    main.draw();
    main.focus(&splits[0]);
    main.key("right");
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.activate_panel(RUN, false, window, cx))
    })
    .unwrap();
    main.draw();
    main.focus(&splits[1]);
    main.key("right");
    main.draw();
    let columns = columns(&h);
    assert!(columns.0.is_some() && columns.1.is_some(), "{columns:?}");
    // The explorer's `tests` folder expanded in the folder view.
    h.update(|assembly, cx| {
        assembly
            .explorer()
            .unwrap()
            .update(cx, |view, cx| view.show_folders(true, cx))
    });
    h.settle();
    let expanded = h.update(|assembly, cx| {
        assembly
            .explorer()
            .unwrap()
            .update(cx, |view, cx| view.expand_entry(Path::new("tests"), cx))
    });
    assert!(expanded);
    h.settle();
    let rows = explorer_rows(&h);
    assert!(rows.iter().any(|row| row == "path:tests"), "{rows:?}");
    // The bottom maximized: not kept.
    let run_focus = h.read(|assembly, cx| assembly.run_panel().unwrap().focus_handle(cx));
    let mut main = h.main_window();
    main.focus(&run_focus);
    main.draw();
    let maximized = main.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.run_command(AREA_MAXIMIZE, window, cx))
    });
    assert_eq!(maximized, Ok(()));
    main.draw();
    assert_eq!(
        main.update(|_, cx| shell.read(cx).maximized_area()),
        Some(Region::Bottom)
    );
    let place = place_of(&h, &long).unwrap();
    assert_eq!((place.line, place.column), (40, 3));
    assert!(place.top_line > 1, "{place:?}");
    assert!(!main.simulate_close());
    drop(main);
    h.settle();
    assert_eq!(h.read(|assembly, _| assembly.main_window()), None);
    FirstRun {
        place,
        rows,
        columns,
    }
}

/// Catches a restart that loses the moved panel, a column width, a document's caret or scroll
/// or the explorer's expanded rows, or brings back the maximized area (ACC-7.37, acceptance 2).
#[gpui::test]
fn a_restarted_app_brings_back_the_panel_places_the_widths_the_carets_and_the_rows(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-work-restart");
    let first = first_run(cx_a, &scratch);
    let saved = ui_state_from_text(&scratch.read(&scratch.ui_state_file()).unwrap()).unwrap();
    assert_eq!(UI_STATE_VERSION, 2);
    assert_eq!(saved.columns.results_history, first.columns.0);
    let b = relaunch(cx_b, &scratch);
    let shell = shell(&b);
    let (region, maximized, frame) = b.cx.read(|cx| {
        let shell = shell.read(cx);
        (
            shell.panel_region(MONITOR),
            shell.maximized_area(),
            shell.frame(),
        )
    });
    assert_eq!(region, Some(Region::Right));
    assert_eq!(maximized, None);
    assert_eq!(
        frame.active_panels[Region::Right.index()].as_deref(),
        Some(MONITOR)
    );
    assert_eq!(columns(&b), first.columns);
    assert_eq!(explorer_rows(&b), first.rows);
    assert_eq!(place_of(&b, &scratch.project_path(LONG)), Some(first.place));
    assert!(notices(&b).is_empty(), "{:?}", notices(&b));
    drop(b);
    scratch.finish();
}

/// Catches a kept caret or scroll that is made up when the file got shorter: the view is at
/// the start, with no notice.
#[gpui::test]
fn a_kept_place_the_text_no_longer_has_is_the_start(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-work-place-gone");
    drop(first_run(cx_a, &scratch));
    let long = scratch.project_path(LONG);
    scratch.write(&long, "# 한 줄\n# 두 줄\n".as_bytes());
    let b = relaunch(cx_b, &scratch);
    assert_eq!(
        place_of(&b, &long),
        Some(ViewPlace {
            line: 1,
            column: 1,
            top_line: 1
        })
    );
    assert!(notices(&b).is_empty(), "{:?}", notices(&b));
    drop(b);
    scratch.finish();
}

/// Catches a UI state file of version 1 read with another meaning, overwritten in place, or
/// refused without a notice: it is kept aside as `ui-state.rejected-1.json`, the notice names
/// its version and where it went, and the window has the default layout (acceptance 2).
#[gpui::test]
fn a_ui_state_file_of_version_1_is_kept_aside_and_said(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-work-version-1");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let old = include_bytes!("version_1.json");
    scratch.write(&scratch.ui_state_file(), old);
    let h = launch(cx, &scratch);
    let aside = scratch
        .ui_state_file()
        .with_file_name("ui-state.rejected-1.json");
    assert_eq!(scratch.read(&aside).as_deref(), Some(&old[..]));
    assert_eq!(scratch.read(&scratch.ui_state_file()), None);
    let notices = notices(&h);
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(notices[0].0, NoticeLevel::Error);
    assert_eq!(
        notices[0].1,
        format!(
            "화면 상태 파일을 쓰지 않음: 모르는 판 1: 옮긴 자리 {}",
            aside.display()
        )
    );
    let shell = shell(&h);
    let state = h.cx.read(|cx| shell.read(cx).state());
    assert!(state.places.is_empty());
    assert!(!state.regions[Region::Bottom.index()].open);
    drop(h);
    scratch.finish();
}

/// A Korean app over the scenario's project with the long file open and active.
fn with_long_file(
    cx: &mut TestAppContext,
    name: &str,
) -> (ScratchApp, AppHarness, hbs_workspace::DocumentId) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = crate::scenario::start_scenario(cx, &scratch, None);
    let long = scratch.project_path(LONG);
    scratch.write(&long, long_text().as_bytes());
    let id = open(&mut h, &long);
    (scratch, h, id)
}

/// The main window loses and gets back the activation, and the work that follows runs.
fn reactivate(h: &mut AppHarness) {
    let mut main = h.main_window();
    main.cx.deactivate_window();
    main.update(|window, _| window.activate_window());
    drop(main);
    h.settle();
}

/// Runs the registered command `id` in the main window and lets it answer.
fn command(h: &mut AppHarness, id: &str) {
    let shell = shell(h);
    let mut main = h.main_window();
    let ran =
        main.update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)));
    assert_eq!(ran, Ok(()), "{id}");
    drop(main);
    h.settle();
}

/// Catches an outside change found by reading again on its own, an edit or the undo history
/// lost, a change not said (the notice, the document item), a read outside the window's
/// activation (a timer), and a mark that stays when the disk agrees again (ACC-7.37,
/// acceptance 3).
#[gpui::test]
fn an_outside_change_is_said_when_the_window_becomes_active_and_nothing_is_read_again(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h, id) = with_long_file(cx, "uxr-work-activation");
    let long = scratch.project_path(LONG);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    drop(main);
    h.settle();
    let edited = crate::start::text(&h, id);
    assert!(edited.starts_with('x'), "{edited:?}");
    scratch.write(&long, "# 바깥에서 고친 글\n".as_bytes());
    // No activation yet: nothing is known.
    h.settle();
    assert!(notices(&h).is_empty(), "{:?}", notices(&h));
    reactivate(&mut h);
    let said = notices(&h);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].0, NoticeLevel::Warning);
    assert_eq!(
        said[0].1,
        format!("디스크의 파일이 바뀜: {}", long.display())
    );
    // The text, the edit and its undo are those of before.
    assert_eq!(crate::start::text(&h, id), edited);
    assert!(crate::start::snapshot(&h, id).dirty);
    assert!(
        crate::start::document_kinds(&h).contains(&hbstudio::StatusKind::ChangedOnDisk),
        "{:?}",
        crate::start::document_kinds(&h)
    );
    // The file back as the document read it, without an activation: still marked.
    scratch.write(&long, long_text().as_bytes());
    h.settle();
    assert!(crate::start::document_kinds(&h).contains(&hbstudio::StatusKind::ChangedOnDisk));
    // The next activation finds it the same: the mark goes, no new notice.
    reactivate(&mut h);
    assert!(!crate::start::document_kinds(&h).contains(&hbstudio::StatusKind::ChangedOnDisk));
    assert_eq!(notices(&h).len(), 1);
    h.update(|assembly, cx| {
        assembly
            .models()
            .documents()
            .update(cx, |documents, cx| documents.undo(id, cx))
            .unwrap();
    });
    h.settle();
    assert_eq!(crate::start::text(&h, id), long_text());
    drop(h);
    scratch.finish();
}

/// Catches `파일: 디스크에서 다시 읽기` reading without the question, or running while the disk
/// holds the document's bytes; its `다시 읽기` answer reads the file (`ux.md` 4.7).
#[gpui::test]
fn reload_from_disk_asks_and_says_when_the_disk_is_the_same(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = with_long_file(cx, "uxr-work-reload");
    let long = scratch.project_path(LONG);
    command(&mut h, "hbstudio.file.reload");
    let said = notices(&h);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        said[0].1,
        "파일: 디스크에서 다시 읽기: 쓸 수 없음(디스크의 파일이 같음)"
    );
    assert_eq!(crate::start::overlay(&h), None);
    scratch.write(&long, "# 바깥에서 고친 글\n".as_bytes());
    command(&mut h, "hbstudio.file.reload");
    assert!(
        matches!(
            crate::start::overlay(&h),
            Some(hbs_shell::ShellOverlay::Prompt { .. })
        ),
        "{:?}",
        crate::start::overlay(&h)
    );
    // Still the text it read until an answer.
    assert_eq!(crate::start::text(&h, id), long_text());
    let mut main = h.main_window();
    main.key("left");
    main.key("left");
    main.key("enter");
    drop(main);
    h.settle();
    assert_eq!(crate::start::text(&h, id), "# 바깥에서 고친 글\n");
    drop(h);
    scratch.finish();
}

/// Catches `탭: 닫은 탭 다시 열기` bringing back unsaved text, losing the caret, opening a file
/// that is open again, or running with no closed tab (`ux.md` 2.1.1).
#[gpui::test]
fn a_closed_tab_reopens_from_its_file_with_its_caret_and_no_unsaved_text(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = with_long_file(cx, "uxr-work-reopen");
    let long = scratch.project_path(LONG);
    let shell = shell(&h);
    let tab = h.read(|assembly, _| assembly.tab_of(id)).unwrap();
    let view = h.read(|assembly, _| assembly.source_view(&tab)).unwrap();
    let mut main = h.main_window();
    main.draw();
    main.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.reveal(
                &NavTarget::Position {
                    line: 40,
                    column: Some(3),
                    expect: None,
                },
                window,
                cx,
            )
        })
        .unwrap()
    });
    main.draw();
    main.keys("z");
    main.update(|window, cx| shell.update(cx, |shell, cx| shell.discard_tab(&tab, window, cx)))
        .unwrap();
    drop(main);
    h.settle();
    assert_eq!(document_at(&h, &long), None);
    command(&mut h, "hbstudio.tab.reopen_closed");
    let reopened = document_at(&h, &long).unwrap();
    assert_eq!(crate::start::text(&h, reopened), long_text());
    // The caret where the close left it: after the typed letter, which is not there.
    let place = place_of(&h, &long).unwrap();
    assert_eq!((place.line, place.column), (40, 4));
    // Nothing more to reopen: the command says so.
    let reason = h.read(|_, cx| {
        shell
            .read(cx)
            .command_refusal("hbstudio.tab.reopen_closed", hbs_ui::UiLanguage::Korean, cx)
    });
    assert_eq!(reason.as_deref(), Some("닫은 탭 없음"));
    drop(h);
    scratch.finish();
}
