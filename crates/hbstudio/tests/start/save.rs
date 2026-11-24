//! Saving (`hbstudio.md` 49.4 item 5, 49.5, 49.7 item 1, 49.16 "저장"): typing marks the tab and
//! the document item, `ctrl-s` shows `저장 중` and then neither, the bytes on disk, a failed
//! save, a save refused at once.

use crate::support::korean::save_error_text;
use gpui::TestAppContext;
use hbstudio::{NoticeLevel, STATUS_SAVING, STATUS_UNSAVED, StatusKind};

use super::{document_kinds, launch, notices, open, open_project, press, snapshot, titles};
use crate::support::ScratchApp;

/// Catches a typed edit that does not mark the tab or the document item, a save that does not
/// show `저장 중` while it runs or still shows something when it ended, and bytes on disk that
/// are not the document's.
#[gpui::test]
fn typing_marks_the_tab_and_the_item_and_ctrl_s_shows_saving_then_writes_the_bytes(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-save");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    assert!(h.status().document.is_empty());
    main.keys("x");
    assert_eq!(titles(&h), [("README.md".to_owned(), true)]);
    assert_eq!(document_kinds(&h), [StatusKind::Unsaved]);
    assert_eq!(h.status().document[0].text, STATUS_UNSAVED);

    press(&mut h, "ctrl-s");
    assert_eq!(
        document_kinds(&h),
        [StatusKind::Unsaved, StatusKind::Saving]
    );
    assert_eq!(h.status().document[1].text, STATUS_SAVING);
    h.settle();
    assert!(h.status().document.is_empty());
    assert_eq!(titles(&h), [("README.md".to_owned(), false)]);
    assert_eq!(
        scratch.read(&readme).unwrap(),
        "x# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes()
    );
    assert!(notices(&h).is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a failed save that clears `저장 안 됨`, hides its cause, or shows another cause than
/// the snapshot's.
#[gpui::test]
fn a_failed_save_keeps_unsaved_and_shows_its_cause(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-save-failed");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let boot = scratch.project_path("tests/boot.hbt");
    let id = open(&mut h, &boot);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    // The folder goes away: the save cannot make its temporary file there.
    std::fs::remove_dir_all(scratch.project_path("tests")).unwrap();
    main.key("ctrl-s");
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), true)]);
    assert_eq!(
        document_kinds(&h),
        [StatusKind::Unsaved, StatusKind::SaveFailed]
    );
    let error = snapshot(&h, id).save_error.clone().unwrap();
    let line = h.status().document[1].clone();
    assert_eq!(line.text, save_error_text(&error));
    assert_eq!(line.tooltip, save_error_text(&error));
    assert!(line.text.starts_with("저장하지 못함: "), "{}", line.text);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a save refused at once (`InProgress`) that is not a notice, or that touches the
/// save that runs.
#[gpui::test]
fn a_save_refused_at_once_is_a_notice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-save-refused");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    press(&mut h, "ctrl-s");
    press(&mut h, "ctrl-s");
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            "저장하지 못함: 저장이 이미 도는 중".to_owned()
        )]
    );
    h.settle();
    assert_eq!(titles(&h), [("README.md".to_owned(), false)]);
    assert_eq!(
        scratch.read(&readme).unwrap(),
        "x# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes()
    );
    drop(main);
    drop(h);
    scratch.finish();
}
