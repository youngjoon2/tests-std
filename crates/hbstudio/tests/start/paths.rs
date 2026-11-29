//! The system path windows (`hbstudio.md` 49.11 "경로 창"): `프로젝트: 폴더 열기` asks for one
//! folder and opens it, `파일: 새 문서` asks for a new path (at the open folder) and makes an
//! unsaved document there; a window closed without a choice does nothing; a refused new
//! document is a notice. The test platform answers the windows; the real system windows are on
//! the owner's screen checklist.

use gpui::TestAppContext;
use hbs_shell::ShellError;
use hbstudio::{
    COMMAND_NEW_DOCUMENT, COMMAND_OPEN_FOLDER, NoticeLevel, StatusKind,
    fixtures::part1::expected_explorer_after_open,
};

use super::{explorer, launch, notices, open_project, shell, show_project_folders, titles};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

/// Runs the command `id` as the palette does.
fn run(h: &AppHarness, main: &mut WindowDriver, id: &str) {
    let shell = shell(h);
    let ran: Result<(), ShellError> =
        main.update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)));
    assert_eq!(ran, Ok(()));
}

/// Catches a folder window that asks for files or for several folders, a chosen folder that is
/// not opened, and a window closed without a choice that does something.
#[gpui::test]
fn the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-folder-window");
    scratch.write_project();
    let mut h = launch(cx, &scratch);
    show_project_folders(&mut h);
    let mut main = h.main_window();
    main.draw();
    run(&h, &mut main, COMMAND_OPEN_FOLDER);
    assert!(h.cx.did_prompt_for_paths());
    h.cx.simulate_path_prompt_response(|_| None);
    h.settle();
    assert!(explorer(&h).rows.is_empty());
    assert!(notices(&h).is_empty());

    run(&h, &mut main, COMMAND_OPEN_FOLDER);
    let root = scratch.project_root().to_path_buf();
    h.cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        Some(vec![root])
    });
    h.settle();
    main.draw();
    assert_eq!(*explorer(&h).rows, *expected_explorer_after_open());
    assert!(notices(&h).is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a new-path window opened elsewhere than at the open folder, a chosen path that does
/// not become an unsaved document in a tab, a file written before the first save, and a path
/// where a file is that is not a notice.
#[gpui::test]
fn the_new_path_window_makes_an_unsaved_document_in_a_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-new-document");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let mut main = h.main_window();
    main.draw();
    run(&h, &mut main, COMMAND_NEW_DOCUMENT);
    assert!(h.cx.did_prompt_for_new_path());
    let root = scratch.project_root().to_path_buf();
    let path = scratch.project_path("새 시험.hbt");
    let chosen = path.clone();
    h.cx.simulate_new_path_selection(move |directory| {
        assert_eq!(directory, root);
        Some(chosen)
    });
    h.settle();
    assert_eq!(titles(&h), [("새 시험.hbt".to_owned(), true)]);
    let kinds: Vec<StatusKind> = h.status().document.iter().map(|line| line.kind).collect();
    assert_eq!(kinds, [StatusKind::Unsaved]);
    assert_eq!(scratch.read(&path), None);
    main.draw();
    main.key("ctrl-s");
    assert_eq!(scratch.read(&path).as_deref(), Some(&b""[..]));
    assert_eq!(titles(&h), [("새 시험.hbt".to_owned(), false)]);

    let readme = scratch.project_path("README.md");
    run(&h, &mut main, COMMAND_NEW_DOCUMENT);
    let chosen = readme.clone();
    h.cx.simulate_new_path_selection(move |_| Some(chosen));
    h.settle();
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            format!(
                "만들지 못함: {}: 그 자리에 파일이나 폴더가 있음",
                readme.display()
            )
        )]
    );
    assert_eq!(titles(&h).len(), 1);
    drop(main);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn both_system_path_windows_require_the_connected_bench_warning_and_default_to_cancel(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("connected-path-warning");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snap = (*s.snapshot()).clone();
        snap.bench.connection = Some(7);
        hbs_station::fixtures::publish(s, snap, cx);
    });
    h.settle();
    let mut main = h.main_window();
    for id in [COMMAND_NEW_DOCUMENT, COMMAND_OPEN_FOLDER] {
        for accept in [false, true] {
            main.draw();
            run(&h, &mut main, id);
            h.settle();
            let spec = h.read(|a, cx| {
                a.shell()
                    .unwrap()
                    .read(cx)
                    .confirmation()
                    .unwrap()
                    .read(cx)
                    .spec()
                    .clone()
            });
            assert!(
                spec.message().contains("Ctrl+Shift+F12")
                    && spec.message().contains("쓸 수 없습니다")
            );
            assert_eq!(spec.choices()[spec.initial()].as_ref(), "취소");
            assert_eq!(spec.initial(), spec.cancel());
            assert!(!h.cx.did_prompt_for_new_path() && !h.cx.did_prompt_for_paths());
            main.draw();
            if accept {
                main.key("right");
            }
            main.key("enter");
            h.settle();
            if id == COMMAND_NEW_DOCUMENT {
                assert_eq!(h.cx.did_prompt_for_new_path(), accept);
                assert!(!h.cx.did_prompt_for_paths());
                if accept {
                    h.cx.simulate_new_path_selection(|_| None);
                }
            } else {
                assert_eq!(h.cx.did_prompt_for_paths(), accept);
                assert!(!h.cx.did_prompt_for_new_path());
                if accept {
                    h.cx.simulate_path_prompt_response(|_| None);
                }
            }
            h.settle();
        }
    }
    drop(h);
    scratch.finish();
}
