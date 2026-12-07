//! Closing the window and the quit order (`hbstudio.md` 49.6, 49.16 "창 닫기"): one question
//! for the unsaved tabs and each answer's outcome; `모두 저장` with a save the disk or the
//! service refuses ends the pending close before any question and no answer closes the
//! window; the app quits only after the UI-state write answered, waits for a running save,
//! stops on an edit made meanwhile, and after a failed UI-state write keeps the window and
//! quits on the next close without writing.
//!
//! Several cases dispatch keys without settling (`press`) so that the state between a key and
//! the background writes it starts can be seen, and log the events of the assembly, the UI
//! state store and the documents in one order (`Log`).

use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbstudio::NoticeLevel;

use super::{
    Log, document_at, launch, notices, open, open_project, overlay, press, request_close, snapshot,
    titles,
};
use crate::support::{AppHarness, ScratchApp, WindowDriver};

const README_EDITED: &str = "x# 예제 프로젝트\n\n벤치 시험 둘.\n";

/// Answers the window-close question on screen with the answer `left` presses to the left of
/// `취소`, without settling: 1 is `저장 안 함`, 2 is `모두 저장`.
fn answer(h: &mut AppHarness, main: &mut WindowDriver, left: usize) {
    main.draw_now();
    for _ in 0..left {
        press(h, "left");
        main.draw_now();
    }
    press(h, "enter");
}

fn main_open(h: &AppHarness) -> bool {
    h.read(|assembly, _| assembly.main_window()).is_some()
}

/// Catches a close with unsaved tabs that closes without asking, asks per tab, or a `취소`
/// that closes the window or drops the edit.
#[gpui::test]
fn closing_with_unsaved_tabs_asks_once_and_cancel_keeps_everything(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-cancel");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    open(&mut h, &scratch.project_path("tests/boot.hbt"));
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    main.draw();
    assert_eq!(overlay(&h), Some(ShellOverlay::CloseWindowConfirm));
    main.key("escape");
    assert_eq!(overlay(&h), None);
    assert!(main_open(&h));
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), false),
            ("boot.hbt".to_owned(), true)
        ]
    );
    assert!(log.take().is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a quit before the UI-state write answered (`Quit` before its result event), an
/// unsaved edit written or kept, or documents left open after the quit.
#[gpui::test]
fn dont_save_quits_only_after_the_ui_state_write_answered(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-dont-save");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 1);
    // The close is confirmed and the UI-state write runs in the background: no quit yet.
    assert!(log.take().is_empty());
    assert!(main_open(&h));
    h.settle();
    assert_eq!(log.take(), ["ui state saved", "quit"]);
    assert!(!main_open(&h));
    assert_eq!(
        scratch.read(&readme).unwrap(),
        "# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes()
    );
    assert!(scratch.read(&scratch.ui_state_file()).is_some());
    assert!(h.read(|assembly, cx| assembly.models().documents().read(cx).ids().is_empty()));
    drop(main);
    drop(h);
    scratch.finish();
}

/// Saving while the editor still owns the preedit writes the committed syllable once, by
/// the key (it passes the composing protection, FR-UXA-1) and by the command.
#[gpui::test]
fn save_includes_a_pending_hangul_syllable(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler;
    let scratch = ScratchApp::new("hbstudio-save-composition");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let path = scratch.project_path("README.md");
    let id = open(&mut h, &path);
    let editor = h.read(|assembly, cx| {
        let tab = assembly.tab_of(id).unwrap();
        let view = assembly.source_view(&tab).unwrap();
        hbs_view_source::fixtures::widget::editor_of(view.read(cx))
    });
    let mut main = h.main_window();
    main.draw();
    main.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx);
            assert!(editor.composition().is_some());
        })
    });
    main.key("ctrl-s");
    h.settle();
    assert!(main.update(|_, cx| editor.read(cx).composition().is_none()));
    assert_eq!(
        scratch.read(&path).unwrap(),
        "한# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes()
    );
    main.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.replace_and_mark_text_in_range(None, "글", Some(1..1), window, cx);
        })
    });
    let shell = super::shell(&h);
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.run_command(hbs_shell::COMMAND_TAB_SAVE, window, cx)
        })
    })
    .unwrap();
    h.settle();
    assert_eq!(
        scratch.read(&path).unwrap(),
        "한글# 예제 프로젝트\n\n벤치 시험 둘.\n".as_bytes()
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// A previous layout write and the final session write must both finish before quit.
#[gpui::test]
fn closing_during_a_prior_layout_write_waits_for_the_final_session(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-close-queued-layout");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    let log = Log::quit_order(&mut h);
    let store = h.read(|assembly, _| assembly.models().ui_state().clone());
    h.cx.update(|cx| {
        store.update(cx, |store, cx| {
            store.save(
                hbs_workspace::UiState {
                    conversation_choices: Default::default(),
                    layout: None,
                    layout_rejected: None,
                    recent_folders: Vec::new(),
                    session: None,
                    expansions: Vec::new(),
                    columns: Default::default(),
                    breakpoints: Vec::new(),
                },
                cx,
            );
            assert!(!store.idle());
        })
    });
    request_close(&mut h);
    h.settle();
    assert_eq!(log.take(), ["ui state saved", "ui state saved", "quit"]);
    let bytes = scratch.read(&scratch.ui_state_file()).unwrap();
    assert!(std::str::from_utf8(&bytes).unwrap().contains("README.md"));
    drop(h);
    scratch.finish();
}

/// Catches `모두 저장` whose saves all write but that does not quit (for example a report of a
/// save given before the tab's dirty mark was cleared), or that quits before the writes.
#[gpui::test]
fn save_all_writes_every_unsaved_tab_and_quits(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-save-all");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    let boot = scratch.project_path("tests/boot.hbt");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    open(&mut h, &boot);
    main.draw();
    main.keys("y");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 2);
    h.settle();
    assert_eq!(log.take(), ["saved", "saved", "ui state saved", "quit"]);
    assert_eq!(scratch.read(&readme).unwrap(), README_EDITED.as_bytes());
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

/// Catches `저장` of a tab's close question that does not close the tab once written, and a
/// tab closed while its save runs whose document stays open after the save.
#[gpui::test]
fn a_tab_closes_after_its_save_and_a_tab_closed_while_writing_closes_its_document_later(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-close-tab");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    // `ctrl-w` asks; `저장` (from `취소`, `tab` goes round to the first answer).
    main.key("ctrl-w");
    assert!(matches!(
        overlay(&h),
        Some(ShellOverlay::UnsavedConfirm { .. })
    ));
    main.key("tab");
    main.key("enter");
    assert!(titles(&h).is_empty());
    assert_eq!(scratch.read(&readme).unwrap(), README_EDITED.as_bytes());
    assert_eq!(document_at(&h, &readme), None);

    // A save runs when the tab closes with `저장 안 함`: the document closes when it ended.
    let boot = scratch.project_path("tests/boot.hbt");
    open(&mut h, &boot);
    main.draw();
    main.keys("y");
    press(&mut h, "ctrl-s");
    main.draw_now();
    press(&mut h, "ctrl-w");
    main.draw_now();
    press(&mut h, "left");
    main.draw_now();
    press(&mut h, "enter");
    assert!(titles(&h).is_empty());
    assert!(document_at(&h, &boot).is_some());
    h.settle();
    assert_eq!(document_at(&h, &boot), None);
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

/// Catches a save that fails after its tab was closed with `저장 안 함` while it ran and is
/// shown nowhere (no tab, no document item: the review's ui-4), a notice without the file or
/// the cause, and a document left open after it (package S2-RF-G, 49.5 item 7).
#[gpui::test]
fn a_save_that_fails_after_its_tab_closed_is_a_notice_with_the_file_and_its_cause(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-close-tab-failed");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let boot = scratch.project_path("tests/boot.hbt");
    open(&mut h, &boot);
    let mut main = h.main_window();
    main.draw();
    main.keys("y");
    // The folder goes away: the save cannot make its temporary file there.
    std::fs::remove_dir_all(scratch.project_path("tests")).unwrap();
    press(&mut h, "ctrl-s");
    main.draw_now();
    press(&mut h, "ctrl-w");
    main.draw_now();
    press(&mut h, "left");
    main.draw_now();
    press(&mut h, "enter");
    assert!(titles(&h).is_empty());
    assert!(document_at(&h, &boot).is_some());
    assert!(notices(&h).is_empty());
    h.settle();
    assert_eq!(document_at(&h, &boot), None);
    let failed: Vec<(NoticeLevel, String)> = notices(&h)
        .into_iter()
        .filter(|(_, text)| text.starts_with("저장하지 못함"))
        .collect();
    let [(level, text)] = failed.as_slice() else {
        panic!("not one notice of the failed save: {failed:?}");
    };
    assert_eq!(*level, NoticeLevel::Error);
    let head = format!("저장하지 못함: {}: 임시 파일을 쓰지 못함: ", boot.display());
    assert!(text.starts_with(&head), "{text}");
    assert!(text.len() > head.len(), "the system's cause: {text}");
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches `모두 저장` with a file changed on disk that closes the window, asks before the
/// pending close ended, or loses the edit, whichever answer the question gets.
#[gpui::test]
fn save_all_with_a_file_changed_on_disk_keeps_the_window_whatever_the_answer(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-close-changed");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    let boot = scratch.project_path("tests/boot.hbt");
    let readme_id = open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    open(&mut h, &boot);
    main.draw();
    main.keys("y");
    scratch.write(&readme, b"other program\n");
    let log = Log::quit_order(&mut h);

    // `모두 저장`, then `취소` on the question.
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 2);
    h.settle();
    main.draw();
    assert!(matches!(overlay(&h), Some(ShellOverlay::Prompt { .. })));
    assert!(main_open(&h));
    main.key("escape");
    assert_eq!(overlay(&h), None);
    assert!(main_open(&h));
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), true),
            ("boot.hbt".to_owned(), false)
        ]
    );
    assert_eq!(snapshot(&h, readme_id).text.as_str(), README_EDITED);

    // Again `모두 저장`, then `다시 읽기`: the disk's text, and the edit is one undo away.
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 2);
    h.settle();
    main.draw();
    assert!(matches!(overlay(&h), Some(ShellOverlay::Prompt { .. })));
    main.key("tab");
    main.key("enter");
    assert_eq!(overlay(&h), None);
    assert!(main_open(&h));
    let reloaded = snapshot(&h, readme_id);
    assert_eq!(reloaded.text.as_str(), "other program\n");
    assert!(reloaded.can_undo);
    let entries = log.take();
    assert!(!entries.iter().any(|entry| entry == "quit"), "{entries:?}");
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches `모두 저장` with a save refused at once (`InProgress`) that does not end the pending
/// close, is not a notice, or quits when the running save ends.
#[gpui::test]
fn save_all_with_a_save_refused_at_once_ends_the_pending_close(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-refused");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    press(&mut h, "ctrl-s");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 2);
    assert_eq!(
        notices(&h),
        [(
            NoticeLevel::Error,
            "저장하지 못함: 저장이 이미 도는 중".to_owned()
        )]
    );
    h.settle();
    assert_eq!(log.take(), ["saved"]);
    assert!(main_open(&h));
    assert_eq!(titles(&h), [("README.md".to_owned(), false)]);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a quit that cuts off a save that runs (after `저장 안 함` too), or that writes the
/// UI state before that save ended.
#[gpui::test]
fn a_running_save_is_waited_for_after_dont_save(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-running");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    press(&mut h, "ctrl-s");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 1);
    assert!(log.take().is_empty());
    h.settle();
    assert_eq!(log.take(), ["saved", "ui state saved", "quit"]);
    assert_eq!(scratch.read(&readme).unwrap(), README_EDITED.as_bytes());
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a quit that goes on although an edit was made while it waited for a save.
#[gpui::test]
fn an_edit_made_while_the_quit_waits_keeps_the_window(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-close-edited");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    main.keys("x");
    press(&mut h, "ctrl-s");
    let log = Log::quit_order(&mut h);
    assert!(!main.simulate_close());
    answer(&mut h, &mut main, 1);
    main.draw_now();
    press(&mut h, "y");
    h.settle();
    assert_eq!(log.take(), ["saved"]);
    assert!(main_open(&h));
    assert_eq!(titles(&h), [("README.md".to_owned(), true)]);
    let id = document_at(&h, &readme).unwrap();
    assert_eq!(
        snapshot(&h, id).text.as_str(),
        "xy# 예제 프로젝트\n\n벤치 시험 둘.\n"
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a failed UI-state write that closes the window, is not a notice with its step, or
/// is tried again on the next close instead of quitting.
#[gpui::test]
fn a_failed_ui_state_write_keeps_the_window_and_the_next_close_quits_without_writing(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-state-failed");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    // The local folder becomes a file: the write cannot make its temporary file there.
    let local = scratch.folders().local.to_path_buf();
    std::fs::remove_dir(&local).unwrap();
    scratch.write(&local, b"not a folder");
    let log = Log::quit_order(&mut h);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    h.settle();
    assert_eq!(log.take(), ["ui state save failed"]);
    assert!(main_open(&h));
    let (level, text) = notices(&h).pop().unwrap();
    assert_eq!(level, NoticeLevel::Error);
    assert!(
        text.starts_with("화면 상태를 저장하지 못함: 임시 파일을 쓰지 못함: "),
        "{text}"
    );
    // This close quits at once, without a write to wait for.
    request_close(&mut h);
    assert_eq!(log.take(), ["quit"]);
    assert!(!main_open(&h));
    h.settle();
    assert!(log.take().is_empty());
    drop(main);
    drop(h);
    scratch.finish();
}
