//! A restart (`hbstudio.md` 49.10, 49.16 "다시 시작"): a second application over the same app
//! folders, after the first one quit, restores the folder, the tabs in their order with the
//! active one, and the layout, and no unsaved text; a file or a folder that is gone is one
//! notice each.

use gpui::TestAppContext;
use hbs_shell::Region;
use hbs_workspace::ui_state_from_text;
use hbstudio::NoticeLevel;

use super::{
    active_title, document_at, launch, notices, open, open_project, press, shell, text, titles,
};
use crate::support::{AppHarness, ScratchApp};

/// Opens the project, `README.md` and `tests/boot.hbt` in the first application, makes
/// `README.md` active again, and quits it without saving what `edit` types into it.
fn first_run(cx: &mut TestAppContext, scratch: &ScratchApp, edit: bool) -> AppHarness {
    let mut h = launch(cx, scratch);
    open_project(&mut h, scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    open(&mut h, &scratch.project_path("tests/boot.hbt"));
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    if edit {
        main.keys("x");
    }
    let shell = shell(&h);
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.set_open(Region::Right, false, window, cx)
        })
    });
    assert!(!main.simulate_close());
    if edit {
        // `저장 안 함`, chosen without drawing after it: the window goes away with the quit.
        main.draw_now();
        main.key("left");
        press(&mut h, "enter");
    }
    h.settle();
    assert_eq!(h.read(|assembly, _| assembly.main_window()), None);
    h
}

/// Catches a restart that does not open the folder, opens other tabs or in another order,
/// activates another tab, loses the layout, brings back unsaved text, or keeps the folder
/// twice in the recent folders.
#[gpui::test]
fn a_second_app_restores_the_folder_the_tabs_and_the_layout_and_no_unsaved_text(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-restart");
    let a = first_run(cx_a, &scratch, true);
    let layout = a.cx.read(|cx| shell(&a).read(cx).state());
    assert!(!layout.regions[Region::Right.index()].open);
    drop(a);

    let b = launch(cx_b, &scratch);
    let root = b.read(|assembly, cx| assembly.models().project().read(cx).state().clone());
    assert!(
        matches!(&*root, hbs_workspace::ProjectState::Ready(snapshot) if &**snapshot.root() == scratch.project_root()),
        "{root:?}"
    );
    assert_eq!(
        titles(&b),
        [
            ("README.md".to_owned(), false),
            ("boot.hbt".to_owned(), false)
        ]
    );
    assert_eq!(active_title(&b).as_deref(), Some("README.md"));
    let readme = document_at(&b, &scratch.project_path("README.md")).unwrap();
    assert_eq!(text(&b, readme), "# 예제 프로젝트\n\n벤치 시험 둘.\n");
    assert_eq!(b.cx.read(|cx| shell(&b).read(cx).state()), layout);
    assert!(notices(&b).is_empty());
    let saved = ui_state_from_text(&scratch.read(&scratch.ui_state_file()).unwrap()).unwrap();
    assert_eq!(saved.recent_folders.len(), 1);
    assert_eq!(&*saved.recent_folders[0], scratch.project_root());
    drop(b);
    scratch.finish();
}

/// Catches a file of the session that is gone being dropped without a notice, stopping the
/// restore of the others, or becoming a tab.
#[gpui::test]
fn a_session_file_that_is_gone_is_one_notice_and_the_others_open(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-restart-file");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    drop(first_run(cx_a, &scratch, false));
    let readme = scratch.project_path("README.md");
    std::fs::remove_file(&readme).unwrap();
    let b = launch(cx_b, &scratch);
    assert_eq!(titles(&b), [("boot.hbt".to_owned(), false)]);
    let notices = notices(&b);
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(notices[0].0, NoticeLevel::Error);
    assert!(
        notices[0]
            .1
            .starts_with(&format!("열지 못함: {}: ", readme.display())),
        "{notices:?}"
    );
    drop(b);
    scratch.finish();
}

/// Catches a session folder that is gone without a notice, or its files without one each.
#[gpui::test]
fn a_session_folder_that_is_gone_is_one_notice_and_each_file_one_more(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-restart-folder");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    drop(first_run(cx_a, &scratch, false));
    std::fs::remove_dir_all(scratch.project_root()).unwrap();
    let b = launch(cx_b, &scratch);
    assert!(titles(&b).is_empty());
    let mut texts: Vec<String> = notices(&b).into_iter().map(|(_, text)| text).collect();
    texts.sort();
    assert_eq!(texts.len(), 3, "{texts:?}");
    let heads = [
        format!(
            "열지 못함: {}: ",
            scratch.project_path("README.md").display()
        ),
        format!(
            "열지 못함: {}: ",
            scratch.project_path("tests/boot.hbt").display()
        ),
        format!("폴더를 열지 못함: {}: ", scratch.project_root().display()),
    ];
    for head in heads {
        assert!(
            texts.iter().filter(|text| text.starts_with(&head)).count() == 1,
            "{head} in {texts:?}"
        );
    }
    drop(b);
    scratch.finish();
}
