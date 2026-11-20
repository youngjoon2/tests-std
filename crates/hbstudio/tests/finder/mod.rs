//! The file finder joined (`hbstudio.md` 49.12, 49.16 "파일 찾기"; S2-CG plan 1.2 wave 2, the
//! cell "파일 찾기가 폴더의 파일을 연다"): `ctrl-p` opens it over the folder's files, typed text
//! filters and ranks by the shell's rule, `enter` opens the file in a tab and focuses its view,
//! an open file's tab is made active, `escape` gives focus back, `찾는 중` while the folder is
//! scanned, the bound's last row, and no folder: the command is off with its reason. The
//! shell's own part is `hbs_shell`'s module `finder`.

use gpui::{Entity, Focusable, Keystroke, TestAppContext};
use hbs_shell::{FILE_FINDER, FINDER_RESULTS_MAX, OneLine, ShellError, ShellOverlay};
use hbs_ui::picker::{PICKER_MAX_ROWS, Picker, PickerContent};
use hbstudio::UNAVAILABLE_NO_FOLDER;

use crate::start::{
    active_title, document_at, launch, main_handle, open_project, overlay, shell, titles,
    type_query, view_focused,
};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// The finder's picker.
fn picker(h: &AppHarness) -> Entity<Picker> {
    h.cx.read(|cx| shell(h).read(cx).finder().unwrap())
}

/// Opens the finder with `ctrl-p`, types `query` and chooses with `enter`.
fn find(h: &AppHarness, main: &mut WindowDriver, query: &str) {
    main.draw();
    main.key("ctrl-p");
    assert!(matches!(overlay(h), Some(ShellOverlay::Finder { .. })));
    if !query.is_empty() {
        let picker = picker(h);
        type_query(main, &picker, query);
    }
    main.key("enter");
    main.draw();
}

/// Catches a finder that does not open on `ctrl-p`, does not rank by the shell's rule (a name
/// match before a folder match), does not open the chosen file in a tab with focus on its
/// view, or opens a second tab for a file that is open.
#[gpui::test]
fn ctrl_p_finds_opens_and_activates_the_folders_files(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-finder-open");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let mut main = h.main_window();

    find(&h, &mut main, "boot");
    assert_eq!(overlay(&h), None);
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), false)]);
    let boot = document_at(&h, &scratch.project_path("tests/boot.hbt")).unwrap();
    assert!(view_focused(&mut h, &mut main, boot));

    // `전원` matches no name; it matches the folder of `power cycle.hbt` only.
    find(&h, &mut main, "전원");
    assert_eq!(active_title(&h).as_deref(), Some("power cycle.hbt"));

    // `re` matches `README.md` at the name's head and `power cycle.hbt` only scattered.
    find(&h, &mut main, "re");
    assert_eq!(active_title(&h).as_deref(), Some("README.md"));
    assert_eq!(tabs_len(&h), 3);

    // A file that is open: its tab, no second one.
    find(&h, &mut main, "boot");
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));
    assert_eq!(tabs_len(&h), 3);
    assert!(view_focused(&mut h, &mut main, boot));
    drop(main);
    drop(h);
    scratch.finish();
}

fn tabs_len(h: &AppHarness) -> usize {
    titles(h).len()
}

/// Catches an `escape` that leaves focus in the closed finder, or opens something.
#[gpui::test]
fn escape_closes_the_finder_and_focus_goes_back(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-finder-escape");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let mut main = h.main_window();
    main.draw();
    let tree = h.read(|assembly, cx| assembly.explorer().unwrap().focus_handle(cx));
    main.focus(&tree);
    main.key("ctrl-p");
    assert!(matches!(overlay(&h), Some(ShellOverlay::Finder { .. })));
    assert!(!main.is_focused(&tree));
    main.key("escape");
    assert_eq!(overlay(&h), None);
    assert!(main.is_focused(&tree));
    assert!(titles(&h).is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a finder that says "no match" or shows an old list while the folder is scanned,
/// or that is not given the list when the scan ends.
#[gpui::test]
fn while_the_folder_is_scanned_the_finder_says_searching_then_lists(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-finder-pending");
    scratch.write_project();
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    main.draw_now();
    let window = main_handle(&h);
    h.cx.dispatch_keystroke(window, Keystroke::parse("ctrl-p").unwrap());
    main.draw_now();
    let picker = picker(&h);
    assert_eq!(
        h.cx.read(|cx| picker.read(cx).frame().content),
        PickerContent::Searching
    );
    h.settle();
    main.draw();
    assert_eq!(
        h.cx.read(|cx| picker.read(cx).frame().content),
        PickerContent::Items
    );
    assert_eq!(h.cx.read(|cx| picker.read(cx).frame().rows.len()), 3);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a finder that lists more than `FINDER_RESULTS_MAX` files as rows that can be
/// chosen: the last choosable row is the bound's.
#[gpui::test]
fn more_files_than_the_bound_stop_at_the_bound(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-finder-bound");
    for index in 0..FINDER_RESULTS_MAX + 3 {
        scratch.write(&scratch.project_path(&format!("many/f{index:03}.hbt")), b"");
    }
    let mut h = launch(cx, &scratch);
    let root = scratch.project_root().to_path_buf();
    h.update(|assembly, cx| assembly.open_folder(&root, cx))
        .unwrap();
    h.settle();
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-p");
    let picker = picker(&h);
    for _ in 0..FINDER_RESULTS_MAX / (PICKER_MAX_ROWS - 1) + 2 {
        main.key("pagedown");
    }
    assert_eq!(
        h.cx.read(|cx| picker.read(cx).active_index()),
        Some(FINDER_RESULTS_MAX - 1)
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a file finder that can be opened with no folder, or whose refusal does not say
/// why.
#[gpui::test]
fn with_no_folder_the_finder_command_is_off_with_its_reason(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-finder-no-folder");
    let mut h = launch(cx, &scratch);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-p");
    assert_eq!(overlay(&h), None);
    let shell = shell(&h);
    let ran = main.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.run_command(FILE_FINDER, window, cx))
    });
    assert_eq!(
        ran,
        Err(ShellError::Unavailable {
            id: FILE_FINDER.into(),
            reason: OneLine::new(UNAVAILABLE_NO_FOLDER).unwrap(),
        })
    );
    drop(main);
    drop(h);
    scratch.finish();
}
