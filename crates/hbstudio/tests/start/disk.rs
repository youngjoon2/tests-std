//! The changed-on-disk question (`hbstudio.md` 49.5, 49.16 "디스크에서 바뀐 파일"): the question
//! and its words (the fixture), and each answer: `다시 읽기` (the disk's text, undo brings the
//! edit back), `덮어쓰기` (the document's bytes, asked again when the file changed once more),
//! `취소` (nothing).

use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_ui::modal::ModalSpec;
use hbstudio::fixtures::part1::expected_changed_on_disk;

use super::{launch, open, open_project, overlay, shell, text, titles};
use crate::support::{AppHarness, ScratchApp};

const EDITED: &str = "x# 예제 프로젝트\n\n벤치 시험 둘.\n";

/// The question on screen.
fn question(h: &AppHarness) -> ModalSpec {
    let shell = shell(h);
    h.cx.read(|cx| {
        shell
            .read(cx)
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .clone()
    })
}

fn is_prompt(h: &AppHarness) -> bool {
    matches!(overlay(h), Some(ShellOverlay::Prompt { .. }))
}

/// Catches a refused save that asks nothing or asks with other words, a reload that keeps the
/// edit or loses it from the history, and an answer that closes the window.
#[gpui::test]
fn the_question_has_its_words_and_reload_takes_the_disk_text_that_undo_takes_back(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-disk-reload");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let boot = scratch.project_path("tests/boot.hbt");
    let id = open(&mut h, &boot);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    let edited = text(&h, id);
    scratch.write(&boot, b"other program\n");
    main.key("ctrl-s");
    assert!(is_prompt(&h));
    let expected = expected_changed_on_disk();
    let spec = question(&h);
    assert_eq!(spec.title(), expected.title);
    let message = expected
        .messages
        .iter()
        .find(|(title, _)| *title == "boot.hbt")
        .map(|(_, message)| *message)
        .unwrap();
    assert_eq!(spec.message(), message);
    assert_eq!(spec.detail(), Some(expected.detail));
    assert_eq!(
        spec.choices()
            .iter()
            .map(|choice| choice.as_ref())
            .collect::<Vec<_>>(),
        expected.choices
    );
    assert_eq!(spec.initial(), expected.initial);
    assert_eq!(spec.cancel(), expected.cancel);
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), true)]);

    // `다시 읽기`: from `취소`, `tab` goes round to the first answer.
    main.key("tab");
    main.key("enter");
    assert_eq!(overlay(&h), None);
    assert_eq!(text(&h, id), "other program\n");
    assert_eq!(titles(&h), [("boot.hbt".to_owned(), false)]);
    assert!(h.read(|assembly, _| assembly.main_window()).is_some());
    main.key("ctrl-z");
    assert_eq!(text(&h, id), edited);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches an overwrite that writes over a version the user was not shown, that does not ask
/// again, or that does not write the document's bytes.
#[gpui::test]
fn overwrite_writes_the_document_and_a_second_change_asks_again(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-disk-overwrite");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    scratch.write(&readme, b"first\n");
    main.key("ctrl-s");
    assert!(is_prompt(&h));
    scratch.write(&readme, b"second\n");
    // `덮어쓰기`: one to the left of `취소`.
    main.key("left");
    main.key("enter");
    assert!(is_prompt(&h));
    assert_eq!(scratch.read(&readme).unwrap(), b"second\n");
    main.key("left");
    main.key("enter");
    assert_eq!(overlay(&h), None);
    assert_eq!(scratch.read(&readme).unwrap(), EDITED.as_bytes());
    assert_eq!(titles(&h), [("README.md".to_owned(), false)]);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a cancel that writes, reads or clears `저장 안 됨`.
#[gpui::test]
fn cancel_does_nothing_and_the_document_stays_unsaved(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-disk-cancel");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    let id = open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    scratch.write(&readme, b"other program\n");
    main.key("ctrl-s");
    assert!(is_prompt(&h));
    main.key("escape");
    assert_eq!(overlay(&h), None);
    assert_eq!(text(&h, id), EDITED);
    assert_eq!(titles(&h), [("README.md".to_owned(), true)]);
    assert_eq!(scratch.read(&readme).unwrap(), b"other program\n");
    drop(main);
    drop(h);
    scratch.finish();
}
