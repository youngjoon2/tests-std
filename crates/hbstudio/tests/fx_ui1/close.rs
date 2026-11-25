//! The close of the main window and the session it leaves (`hbstudio.md` 49.6, 49.10).

use gpui::TestAppContext;

use crate::start::{
    Log, document_at, launch, open, open_project, press, request_close, shell, snapshot, titles,
};
use crate::support::{AppHarness, ScratchApp};

fn main_open(h: &AppHarness) -> bool {
    h.read(|assembly, _| assembly.main_window()).is_some()
}

/// FR-ALL-03 (reproduced first, judgment 96 2): catches a quit that closes the documents when
/// the UI-state write answers although an edit came while it was written. The close of a clean
/// window is confirmed at once and the write runs; `y` typed before it answers makes the tab
/// unsaved; the answer leaves the window open with the edit, and the next close asks about it.
/// Before FX-UI1 the answer quit and the edit was gone.
#[gpui::test]
fn an_edit_made_while_the_ui_state_is_written_keeps_the_window(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-close-while-writing");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = scratch.project_path("README.md");
    open(&mut h, &readme);
    let mut main = h.main_window();
    main.draw();
    let log = Log::quit_order(&mut h);
    request_close(&mut h);
    // Confirmed: the UI-state write runs in the background, nothing quit yet.
    assert!(log.take().is_empty());
    assert!(main_open(&h));
    main.draw_now();
    press(&mut h, "y");
    h.settle();
    assert_eq!(log.take(), ["ui state saved"]);
    assert!(main_open(&h));
    assert_eq!(titles(&h), [("README.md".to_owned(), true)]);
    let id = document_at(&h, &readme).unwrap();
    assert_eq!(
        snapshot(&h, id).text.as_str(),
        "y# 예제 프로젝트\n\n벤치 시험 둘.\n"
    );
    // The edit is not lost on the next close either: the question about it comes first.
    request_close(&mut h);
    h.settle();
    assert!(main_open(&h));
    assert!(matches!(
        h.cx.read(|cx| shell(&h).read(cx).overlay()),
        Some(hbs_shell::ShellOverlay::CloseWindowConfirm)
    ));
    drop(main);
    drop(h);
    scratch.finish();
}

/// FR-UXA-37: catches a session that names the file of a created document no save wrote. A new
/// document `new.hbt` closed with `저장 안 함` leaves no file, so the UI state's session holds
/// `README.md` and not `new.hbt` (the next start would fail to open it).
#[gpui::test]
fn a_new_document_closed_unsaved_is_not_in_the_session(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-new-unsaved");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    open(&mut h, &scratch.project_path("README.md"));
    let created = scratch.project_path("new.hbt");
    let choice = created.clone();
    let shell_view = shell(&h);
    h.main_window()
        .update(|window, cx| {
            shell_view.update(cx, |s, cx| {
                s.run_command(hbstudio::COMMAND_NEW_DOCUMENT, window, cx)
            })
        })
        .unwrap();
    h.settle();
    assert!(h.cx.did_prompt_for_new_path());
    h.cx.simulate_new_path_selection(move |_| Some(choice));
    h.settle();
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), false),
            ("new.hbt".to_owned(), true)
        ]
    );
    let log = Log::quit_order(&mut h);
    let mut main = h.main_window();
    assert!(!main.simulate_close());
    // `저장 안 함`, one to the left of `취소`.
    main.draw_now();
    press(&mut h, "left");
    main.draw_now();
    press(&mut h, "enter");
    h.settle();
    assert_eq!(log.take(), ["ui state saved", "quit"]);
    assert!(scratch.read(&created).is_none());
    let bytes = scratch.read(&scratch.ui_state_file()).unwrap();
    let state = hbs_workspace::ui_state_from_text(&bytes).unwrap();
    let session = state.session.expect("the session");
    let names: Vec<String> = session
        .open
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["README.md"]);
    assert!(
        session
            .active
            .is_none_or(|active| !active.ends_with("new.hbt"))
    );
    drop(main);
    drop(h);
    scratch.finish();
}
