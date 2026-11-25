//! The structure editor dialog: its operations' reasons in the availability's form
//! (FR-UXA-26), [다음] on a list field (FR-UXA-21), and an editor asked for while the
//! analysis runs (FR-ALL-25).

use gpui::{Entity, TestAppContext};
use hbs_view_command::AuthorDialog;
use hbs_workspace::{DocumentId, NavTarget};

use crate::scenario::{
    caret_at, focus_view, notices, open, press, run_title, shell, start_scenario, type_scalars,
};
use crate::support::{AppHarness, ScratchApp};

const FILE: &str = "tests/author.hbt";
const TEXT: &str = "uses supply main\n";

fn key(h: &mut AppHarness, keystroke: &str) {
    h.main_window().draw();
    press(h, keystroke);
    h.settle();
}

fn dialog(h: &AppHarness) -> Entity<AuthorDialog> {
    match h.read(|a, _| a.author_dialog()) {
        Some(dialog) => dialog,
        None => panic!("no structure editor"),
    }
}

/// The highlighted row of the dialog's list, by its label.
fn active(h: &AppHarness) -> Option<String> {
    let dialog = dialog(h);
    h.cx.read(|cx| {
        let d = dialog.read(cx);
        let index = d.picker()?.read(cx).active_index()?;
        d.offered().nth(index).map(str::to_owned)
    })
}

/// Moves the highlight of the dialog's list to `label` with the arrow keys, and no more.
fn highlight(h: &mut AppHarness, label: &str) {
    let rows: Vec<String> =
        h.cx.read(|cx| dialog(h).read(cx).offered().map(str::to_owned).collect());
    let Some(target) = rows.iter().position(|row| row == label) else {
        panic!("no {label} in {rows:?}");
    };
    for _ in 0..=rows.len() {
        let at = active(h)
            .as_ref()
            .and_then(|now| rows.iter().position(|row| row == now));
        match at {
            Some(at) if at == target => return,
            Some(at) if at > target => key(h, "up"),
            _ => key(h, "down"),
        }
    }
    panic!("could not reach {label}: {:?} in {rows:?}", active(h));
}

fn choose(h: &mut AppHarness, label: &str) {
    highlight(h, label);
    key(h, "enter");
}

fn open_dialog(h: &mut AppHarness, id: DocumentId, at: usize) {
    focus_view(h, id);
    caret_at(h, id, at);
    run_title(h, "시나리오: 구조 편집");
    h.settle();
    assert!(h.read(|a, _| a.author_dialog()).is_some());
}

/// FR-UXA-26: catches an operation that needs a line drawn with a bare reason while the
/// declarations' rows say `쓸 수 없음(…)`. Opened below the last line, every operation but
/// the first says `쓸 수 없음(선택한 줄 없음)` (before FX-UI1b: `선택한 줄 없음`).
#[gpui::test]
fn the_operations_without_a_line_say_so_in_the_availability_form(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-author-no-line");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(FILE), TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, FILE, NavTarget::Start);
    open_dialog(&mut h, id, TEXT.len());
    let reasons: Vec<Option<String>> = h.cx.read(|cx| {
        let picker = dialog(&h).read(cx).picker();
        let Some(picker) = picker else {
            panic!("the operation list");
        };
        picker
            .read(cx)
            .items()
            .iter()
            .map(|item| item.disabled_reason.as_ref().map(|r| r.to_string()))
            .collect()
    });
    assert!(reasons.len() > 1, "{reasons:?}");
    assert_eq!(reasons[0], None);
    for reason in &reasons[1..] {
        assert_eq!(reason.as_deref(), Some("쓸 수 없음(선택한 줄 없음)"));
    }
    drop(h);
    scratch.finish();
}

/// FR-UXA-21: catches [다음] on a list field that ignores the highlighted item. `supply` is
/// highlighted with the arrow keys in the type list, then [다음] is pressed: the dialog goes on
/// to the name field without an error (before FX-UI1b: `값을 입력하세요`).
#[gpui::test]
fn next_on_a_list_field_takes_the_highlighted_item(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-author-next");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(FILE), TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, FILE, NavTarget::Start);
    open_dialog(&mut h, id, 0);
    choose(&mut h, "파일에 추가");
    choose(&mut h, "uses");
    highlight(&mut h, "supply");
    // Tab from the list is [다음]; Enter presses it.
    key(&mut h, "tab");
    key(&mut h, "enter");
    let (error, on_list) = h.cx.read(|cx| {
        let d = dialog(&h).read(cx);
        (d.error().map(str::to_owned), d.picker().is_some())
    });
    assert_eq!(error, None);
    assert!(!on_list, "still on a list after [다음]");
    drop(h);
    scratch.finish();
}

/// FR-ALL-25: catches a structure editor asked for while the analysis runs that never opens.
/// The text is changed and the command run with no pending work done: the notice is
/// `찾는 중` and no editor is open; when the analysis is published the editor opens by itself
/// (before FX-UI1b the request ended there).
#[gpui::test]
fn an_editor_asked_for_during_the_analysis_opens_when_it_is_done(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1b-author-waits");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(FILE), TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, FILE, NavTarget::Start);
    focus_view(&mut h, id);
    caret_at(&mut h, id, TEXT.len());
    type_scalars(&mut h, "#");
    let shell = shell(&h);
    let ran = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.scenario.author", w, cx)));
    assert!(ran.is_ok(), "{ran:?}");
    assert!(h.read(|a, _| a.author_dialog()).is_none());
    assert!(
        notices(&h).iter().any(|(_, line)| line == "찾는 중"),
        "{:?}",
        notices(&h)
    );
    h.settle();
    assert!(h.read(|a, _| a.author_dialog()).is_some());
    drop(h);
    scratch.finish();
}
