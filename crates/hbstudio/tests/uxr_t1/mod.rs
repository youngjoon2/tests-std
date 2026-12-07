//! Package UXR-T1 through the assembly (`ux.md` 7.2, 4.9): Enter and a double press on a row of a
//! halt's cause or names go to the line in the source, and the place before goes to the location
//! history. A hand halt is published in the runs model; no engine runs (`fx_live` has the real
//! one).
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Focusable, TestAppContext};
use hbs_runs::{
    BindingEntry, BindingKind, BindingState, DebugState, Inspection, Known, RunInputFile,
    StopCause, StoppedBy,
};
use hbs_schema::{Digest, ScopeSeg, StepRef};
use hbs_workspace::{DocumentId, NavTarget};
use std::{path::Path, sync::Arc};

const HERE: &str = "tests/here.hbt";
const KEEP: &str = "tests/keep.hbt";
const THIRD: &str = "tests/third.hbt";
/// Each file's bytes, and their SHA-256 worked out by hand.
const KEEP_TEXT: &str = "test Keep\n  wait 1 ms\n  wait 2 ms\n  wait 3 ms\n";
const KEEP_DIGEST: &str = "sha256:ec18b27d0d668c7cc0d18053e160c0aa5cc91a2c934e6649466d37efcecba65c";
const THIRD_TEXT: &str = "group third\n  wait 5 ms\n";
const THIRD_DIGEST: &str =
    "sha256:fc3a8d86976e41538932315b4515c7b8e2e5176ff348b1b77f91998a177fdc85";

fn step(digest: &str, line: u32) -> StepRef {
    StepRef {
        input: Digest::new(digest).unwrap(),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

/// The hand halt at a failure of line 3 of `keep.hbt`, with a name of line 2 of `third.hbt`.
fn halt(scratch: &ScratchApp) -> hbs_runs::RunsSnapshot {
    let file = |path: &str, digest: &str| RunInputFile {
        path: Arc::from(scratch.project_path(path)),
        digest: Digest::new(digest).unwrap(),
    };
    let mut snapshot = hbs_runs::fixtures::paused_debug(false);
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    let request = Arc::make_mut(&mut run.request);
    request.file = file(KEEP, KEEP_DIGEST);
    request.inputs = Arc::from([request.file.clone(), file(THIRD, THIRD_DIGEST)]);
    let debug = Arc::make_mut(run.debug.as_mut().unwrap());
    debug.state = Known::Known(DebugState::AtFailure);
    // The halt's own place is not revealed here: only the rows move the source.
    debug.step = None;
    debug.inspection = Some(Inspection {
        held: vec![],
        held_omitted: 0,
        targets: vec![],
        targets_omitted: 0,
        observers: vec![],
        observers_omitted: 0,
        bindings: Some((
            vec![BindingEntry {
                kind: Known::Known(BindingKind::Let),
                name: "level".into(),
                step: step(THIRD_DIGEST, 2),
                state: Known::Known(BindingState::Empty),
                value: None,
                origin: None,
                computed_from: None,
                not_known: false,
                why: None,
            }],
            0,
        )),
        stopped_by: Some(StoppedBy {
            cause: Known::Known(StopCause::Error),
            step: Some(step(KEEP_DIGEST, 3)),
            verdicts: vec![],
            verdicts_omitted: 0,
        }),
    });
    snapshot
}

/// Presses the row `row` of the halt's rows in the run panel `count` times.
fn press_row(h: &mut AppHarness, row: usize, count: usize) {
    let mut main = h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(format!("inspect-row-{row}").into_boxed_str());
    let bounds = main.cx.debug_bounds(selector).expect("a drawn row");
    let position = gpui::point(bounds.left() + gpui::px(30.), bounds.center().y);
    main.cx.simulate_event(gpui::MouseDownEvent {
        position,
        modifiers: gpui::Modifiers::none(),
        button: gpui::MouseButton::Left,
        click_count: count,
        first_mouse: false,
    });
    main.cx.simulate_event(gpui::MouseUpEvent {
        position,
        modifiers: gpui::Modifiers::none(),
        button: gpui::MouseButton::Left,
        click_count: count,
    });
    drop(main);
    h.settle();
}

fn active(h: &AppHarness) -> DocumentId {
    let shell = editor::shell(h);
    h.read(|a, cx| {
        let tab = shell.read(cx).active_tab()?;
        let documents = a.models().documents().read(cx).ids();
        documents
            .into_iter()
            .find(|id| a.tab_of(*id).as_ref() == Some(&tab))
    })
    .expect("an active document")
}

/// The file name of the active document tab and the 1-based line of its caret.
fn place(h: &AppHarness) -> (String, usize) {
    let doc = active(h);
    let path = editor::snapshot(h, doc).path.clone();
    let text = editor::text(h, doc);
    let caret = editor::caret(h, doc);
    let line = text
        .lines()
        .iter()
        .filter(|line| line.range.start <= caret)
        .count();
    (name(&path), line)
}

fn name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

fn back(h: &mut AppHarness) {
    editor::run_title(h, "보기: 뒤로");
    h.settle();
}

fn said(h: &AppHarness) -> Vec<String> {
    editor::notices(h)
        .into_iter()
        .map(|(_, text)| text)
        .collect()
}

/// Acceptance 2. From the cause's row Enter and a double press open the run's file at its line
/// and give the source the focus, and 뒤로 goes back to the line the caret was on. In the document
/// edited since, the line is gone to where it stands now; a line the edit took away, and a file
/// that is no longer there, are said and the source does not move. Catches a jump that keeps no
/// place, a jump by the old line number, a nearer line, and a failure in silence.
#[gpui::test]
fn a_halts_row_goes_to_its_line_and_back(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-t1-go");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.project_path(HERE), KEEP_TEXT.as_bytes());
    scratch.write(&scratch.project_path(KEEP), KEEP_TEXT.as_bytes());
    scratch.write(&scratch.project_path(THIRD), THIRD_TEXT.as_bytes());
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let here = editor::open(&mut h, &scratch, HERE, NavTarget::Start);
    let text = editor::text(&h, here);
    editor::caret_at(&mut h, here, editor::line_start(&text, 4));
    assert_eq!(place(&h), ("here.hbt".into(), 4));
    let runs = h.read(|a, _| a.models().runs().unwrap().clone());
    let snapshot = halt(&scratch);
    runs.update(&mut h.cx, |r, cx| {
        hbs_runs::fixtures::publish(r, snapshot, cx)
    });
    h.settle();
    editor::run_title(&mut h, "실행: 실행·디버그 보기");
    h.settle();
    // A press selects; Enter goes; 뒤로 comes back.
    press_row(&mut h, 0, 1);
    assert_eq!(place(&h), ("here.hbt".into(), 4));
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(place(&h), ("keep.hbt".into(), 3));
    let keep = active(&h);
    let focus = editor::view(&h, keep);
    let focus = h.cx.read(|cx| focus.read(cx).focus_handle(cx));
    assert!(h.main_window().is_focused(&focus));
    back(&mut h);
    assert_eq!(place(&h), ("here.hbt".into(), 4));
    press_row(&mut h, 0, 2);
    assert_eq!(place(&h), ("keep.hbt".into(), 3));
    // A line above the run's: the line is one lower now.
    editor::caret_at(&mut h, keep, 0);
    editor::press(&mut h, "enter");
    h.settle();
    press_row(&mut h, 0, 2);
    assert_eq!(place(&h), ("keep.hbt".into(), 4));
    // The line itself is gone.
    let text = editor::text(&h, keep);
    for _ in 0..text.lines()[3].content.end - text.lines()[3].content.start {
        editor::press(&mut h, "delete");
    }
    h.settle();
    editor::caret_at(&mut h, keep, 0);
    let before = said(&h).len();
    press_row(&mut h, 0, 2);
    assert_eq!(said(&h)[before..], ["keep.hbt · 3줄 · 사라짐"]);
    assert_eq!(place(&h), ("keep.hbt".into(), 1));
    // The name's file is no longer there.
    std::fs::remove_file(scratch.project_path(THIRD)).unwrap();
    let before = said(&h).len();
    press_row(&mut h, 1, 2);
    let notices = said(&h);
    assert_eq!(notices.len(), before + 1, "{notices:?}");
    assert!(
        notices[before].starts_with("third.hbt · 2줄 · 열지 못함: "),
        "{notices:?}"
    );
    assert_eq!(place(&h), ("keep.hbt".into(), 1));
    drop(h);
    scratch.finish();
}
