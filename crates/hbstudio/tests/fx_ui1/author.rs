//! The structure editor dialog (ADR 0037 B, `ux.md` 5.1) by keyboard only: its Tab order on a
//! list screen (FR-UXA-6), the choice made before when a list comes back and the field an error
//! returns to (FR-UXA-7), the focus after it closes (FR-UXA-8), and its error in the window's
//! language (FR-UXA-10).

use gpui::{Entity, Focusable, TestAppContext};
use hbs_view_command::AuthorDialog;
use hbs_workspace::{DocumentId, NavTarget};

use super::has_hangul;
use crate::scenario::{caret_at, focus_view, open, press, run_title, start_scenario, view};
use crate::support::{AppHarness, ScratchApp};

const FILE: &str = "tests/author.hbt";
const TEXT: &str = "uses supply main\n";
const EDIT_STRUCTURE: &str = "시나리오: 구조 편집";

fn key(h: &mut AppHarness, keystroke: &str) {
    h.main_window().draw();
    press(h, keystroke);
    h.settle();
}

fn dialog(h: &AppHarness) -> Entity<AuthorDialog> {
    h.read(|a, _| a.author_dialog())
        .expect("the structure editor")
}

/// The row of the dialog's list that is highlighted, by its label.
fn active(h: &AppHarness) -> Option<String> {
    let dialog = dialog(h);
    h.cx.read(|cx| {
        let d = dialog.read(cx);
        let index = d.picker()?.read(cx).active_index()?;
        d.offered().nth(index).map(str::to_owned)
    })
}

/// Moves the highlight of the dialog's list to `label` with the arrow keys and presses Enter.
fn choose(h: &mut AppHarness, label: &str) {
    let rows: Vec<String> =
        h.cx.read(|cx| dialog(h).read(cx).offered().map(str::to_owned).collect());
    let target = rows
        .iter()
        .position(|row| row == label)
        .unwrap_or_else(|| panic!("no {label} in {rows:?}"));
    for _ in 0..=rows.len() {
        let now = active(h);
        let at = now
            .as_ref()
            .and_then(|now| rows.iter().position(|row| row == now));
        match at {
            Some(at) if at == target => {
                key(h, "enter");
                return;
            }
            Some(at) if at > target => key(h, "up"),
            _ => key(h, "down"),
        }
    }
    panic!("could not reach {label}: {:?} in {rows:?}", active(h));
}

fn focused(h: &mut AppHarness, handle: &gpui::FocusHandle) -> bool {
    h.main_window().is_focused(handle)
}

fn open_dialog(h: &mut AppHarness, id: DocumentId, at: usize) {
    focus_view(h, id);
    caret_at(h, id, at);
    run_title(h, EDIT_STRUCTURE);
    h.settle();
    assert!(h.read(|a, _| a.author_dialog()).is_some());
}

fn input_focus(h: &AppHarness) -> Option<gpui::FocusHandle> {
    let dialog = dialog(h);
    h.cx.read(|cx| dialog.read(cx).picker().map(|p| p.focus_handle(cx)))
}

/// FR-UXA-8: catches a dialog that took focus while it was made, so the layer remembered the
/// dialog itself as the place to go back to. Opened from the source editor and closed with
/// Escape, focus is in the editor again and a typed letter goes into the text. Before FX-UI1
/// focus stayed on the closed dialog's handle.
#[gpui::test]
fn focus_goes_back_to_the_editor_when_the_dialog_closes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-author-focus");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(FILE), TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, FILE, NavTarget::Start);
    open_dialog(&mut h, id, 0);
    let picker = input_focus(&h).expect("the operation list");
    assert!(focused(&mut h, &picker));
    key(&mut h, "escape");
    assert!(h.read(|a, _| a.author_dialog()).is_none());
    let source = view(&h, id);
    let handle = h.cx.read(|cx| source.focus_handle(cx));
    let mut main = h.main_window();
    assert!(main.update(|window, cx| handle.contains_focused(window, cx)));
    main.keys("z");
    h.settle();
    let typed = h.read(|a, cx| {
        a.models()
            .documents()
            .read(cx)
            .snapshot(id)
            .unwrap()
            .text
            .as_str()
            .to_owned()
    });
    assert_eq!(typed, format!("z{TEXT}"));
    drop(main);
    drop(h);
    scratch.finish();
}

/// FR-UXA-6 and FR-UXA-7: catches a list screen that takes Tab, a list that comes back with
/// its first row highlighted instead of the choice made, and an error that sends the user to
/// the first field. On the operation list Tab reaches [취소] and Shift+Tab the list again. For
/// `uses`, the type list's choice `relay` is highlighted again after [이전] (reached by Tab from
/// the name field). A second role `main` is refused when the edit is prepared, and the dialog
/// comes back to the name field, where the value is, with the reason; in English after the
/// language changes (FR-UXA-10).
#[gpui::test]
fn the_dialog_keeps_its_tab_order_choices_and_the_field_of_an_error(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui1-author-keys");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path(FILE), TEXT.as_bytes());
    let mut h = start_scenario(cx, &scratch, None);
    let id = open(&mut h, &scratch, FILE, NavTarget::Start);
    open_dialog(&mut h, id, 0);
    let [next, back, cancel] = h.cx.read(|cx| dialog(&h).read(cx).buttons());
    let list = input_focus(&h).expect("the operation list");
    key(&mut h, "tab");
    assert!(focused(&mut h, &cancel), "Tab from the operation list");
    key(&mut h, "shift-tab");
    assert!(focused(&mut h, &list), "Shift+Tab back to the list");
    choose(&mut h, "파일에 추가");
    choose(&mut h, "uses");
    // The type list: Tab goes on to the buttons of a field screen.
    let types = input_focus(&h).expect("the type list");
    key(&mut h, "tab");
    assert!(focused(&mut h, &next), "Tab from the type list");
    key(&mut h, "shift-tab");
    assert!(focused(&mut h, &types));
    choose(&mut h, "relay");
    // The name field; Tab to [다음], Tab to [이전], Enter.
    assert!(h.cx.read(|cx| dialog(&h).read(cx).picker().is_none()));
    key(&mut h, "tab");
    assert!(focused(&mut h, &next));
    key(&mut h, "tab");
    assert!(focused(&mut h, &back));
    key(&mut h, "enter");
    assert_eq!(active(&h).as_deref(), Some("relay"));
    choose(&mut h, "supply");
    crate::scenario::set_clipboard(&h, "main");
    key(&mut h, "ctrl-v");
    key(&mut h, "enter");
    let (error, on_list) = h.cx.read(|cx| {
        let d = dialog(&h).read(cx);
        (d.error().map(str::to_owned), d.picker().is_some())
    });
    let error = error.expect("the second role is refused");
    assert!(!on_list, "the error went back to the type list: {error}");
    assert!(has_hangul(&error), "{error}");
    let settings = h.read(|a, _| a.models().settings().clone());
    settings
        .update(&mut h.cx, |s, cx| {
            s.set(
                hbs_workspace::SettingKey::Language,
                hbs_workspace::SettingValue::Language(hbs_workspace::Language::English),
                cx,
            )
        })
        .unwrap();
    h.settle();
    let english =
        h.cx.read(|cx| dialog(&h).read(cx).error().map(str::to_owned));
    let english = english.expect("the error stays");
    assert!(!has_hangul(&english), "{english}");
    assert_ne!(english, error);
    drop(h);
    scratch.finish();
}
