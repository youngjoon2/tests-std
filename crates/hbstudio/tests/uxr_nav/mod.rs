//! Package UXR-NAV (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9; ACC-7.35) through
//! the assembly: 선언으로 가기 and its candidates, 줄로 가기, `이름:줄`, 테스트로 가기, 뒤로·앞으로, and
//! the 「찾기」 panel of 프로젝트에서 찾기 and 쓰는 곳 찾기, with their keys. No device is opened and
//! no engine runs.

use std::path::Path;

use crate::scenario::{self as editor, caret, caret_at, document_at, frame, line_of, notices};
use crate::support::{AppHarness, ScratchApp};
use gpui::TestAppContext;
use hbs_workspace::{DocumentId, NavTarget};

/// The test file: two groups of its own, a call of each kind, a role and a comment with `.*`.
const NAV: &str = "import 'lib.hbt'
uses supply main

group zeta
  wait 1 s

group power_up
  main.on

test Boot nav
  call power_up
  call lib_group
  call powr_up
  main.off
  # find .* as written
";

const LIB: &str = "group lib_group
  wait 1 s
";

fn launch(cx: &mut TestAppContext, name: &str) -> (ScratchApp, AppHarness, DocumentId) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(&scratch.project_path("tests/nav.hbt"), NAV.as_bytes());
    scratch.write(&scratch.project_path("tests/lib.hbt"), LIB.as_bytes());
    let mut h = editor::start_scenario(cx, &scratch, None);
    let id = editor::open(&mut h, &scratch, "tests/nav.hbt", NavTarget::Start);
    editor::focus_view(&mut h, id);
    h.settle();
    (scratch, h, id)
}

/// The offset of `needle` (the `n`th, from 0) in the open text of `id`, plus `inside`.
fn at(h: &AppHarness, id: DocumentId, needle: &str, n: usize, inside: usize) -> usize {
    let text = editor::text(h, id);
    match text.as_str().match_indices(needle).nth(n) {
        Some((offset, _)) => offset + inside,
        None => panic!("no {needle}"),
    }
}

/// The active document and the line (from 1) of its caret.
fn where_now(h: &AppHarness) -> (String, usize) {
    let (id, path) = h
        .read(|assembly, cx| {
            let shell = assembly.shell()?;
            let tab = shell.read(cx).active_tab()?;
            let documents = assembly.models().documents().read(cx);
            let id = documents
                .ids()
                .into_iter()
                .find(|id| assembly.tab_of(*id) == Some(tab.clone()))?;
            let path = documents.snapshot(id)?.path.clone();
            Some((id, path))
        })
        .unwrap_or_else(|| panic!("no active document"));
    let name = Path::new(&*path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let text = editor::text(h, id);
    (name, line_of(&text, caret(h, id)))
}

/// The labels of the rows of the finder that is shown, as `(label, disabled)`.
fn finder_rows(h: &AppHarness) -> Vec<(String, bool)> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        let picker = shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("no finder is shown"));
        picker
            .read(cx)
            .items()
            .iter()
            .map(|item| (item.label.to_string(), item.disabled_reason.is_some()))
            .collect()
    })
}

fn type_in_finder(h: &mut AppHarness, text: &str) {
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("no finder"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, text);
}

/// ACC-7.35, 선언으로 가기: `F12` on a call goes to its group's line in the same file and in the
/// imported file; on an unresolved call it goes nowhere and the candidates are the declared
/// groups in their order, the first not the similar name, and choosing one goes there; on a
/// role without a DUT profile it says `쓸 수 없음(DUT 프로필을 고르지 않음)`. Catches a lookup by
/// likeness, a first row chosen by likeness, a jump on an unknown name, a role resolved without
/// a profile.
#[gpui::test]
fn go_to_declaration_follows_the_binding_and_offers_the_declared_names(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = launch(cx, "uxr-nav-declaration");
    let offset = at(&h, id, "call power_up", 0, 6);
    caret_at(&mut h, id, offset);
    editor::press(&mut h, "f12");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 7));

    let offset = at(&h, id, "call lib_group", 0, 6);
    caret_at(&mut h, id, offset);
    editor::press(&mut h, "f12");
    h.settle();
    assert_eq!(where_now(&h), ("lib.hbt".to_owned(), 1));

    let nav = document_at(&h, &scratch.project_path("tests/nav.hbt"));
    h.update(|assembly, cx| {
        assembly.open_document(&scratch.project_path("tests/nav.hbt"), NavTarget::Start, cx)
    });
    h.settle();
    editor::focus_view(&mut h, nav);
    let unknown = at(&h, nav, "call powr_up", 0, 6);
    caret_at(&mut h, nav, unknown);
    editor::press(&mut h, "f12");
    h.settle();
    h.main_window().draw();
    assert_eq!(caret(&h, nav), unknown, "nothing moved");
    let rows = finder_rows(&h);
    assert_eq!(
        rows.iter()
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>()[..3],
        ["zeta", "power_up", "lib_group"]
    );
    assert_ne!(rows[0].0, "power_up");
    editor::press(&mut h, "down");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 7));

    let offset = at(&h, nav, "main.off", 0, 1);
    caret_at(&mut h, nav, offset);
    editor::press(&mut h, "f12");
    h.settle();
    let said = notices(&h);
    assert!(
        said.iter()
            .any(|(_, text)| text == "편집기: 선언으로 가기: 쓸 수 없음(DUT 프로필을 고르지 않음)"),
        "{said:?}"
    );
    drop(h);
    scratch.finish();
}

/// ACC-7.35, 줄로 가기, `이름:줄`, 뒤로와 앞으로: `Ctrl+G` refuses a line the text does not have and
/// goes to `{줄}:{칸}`; the file finder opens `lib.hbt:2` at its line 2; `Alt+Left` and
/// `Alt+Right` take back the places left, in order. Catches a line cut to the last one, the
/// `:2` matched as part of the name, a history that loses or reorders a place.
#[gpui::test]
fn go_to_line_name_and_line_and_the_location_history(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = launch(cx, "uxr-nav-line");
    caret_at(&mut h, id, 0);
    editor::press(&mut h, "ctrl-g");
    h.settle();
    h.main_window().draw();
    type_in_finder(&mut h, "99");
    assert_eq!(finder_rows(&h), [("99".to_owned(), true)]);
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(
        where_now(&h),
        ("nav.hbt".to_owned(), 1),
        "a refused place goes nowhere"
    );
    type_in_finder(&mut h, "");
    let shell = editor::shell(&h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("no finder"))
    });
    let input = h.cx.read(|cx| picker.read(cx).input());
    h.main_window()
        .update(|window, cx| input.update(cx, |input, cx| input.set_value("11:3", window, cx)))
        .unwrap_or_else(|error| panic!("{error:?}"));
    h.main_window().draw();
    assert_eq!(finder_rows(&h), [("11줄, 3칸".to_owned(), false)]);
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 11));
    let text = editor::text(&h, id);
    assert_eq!(caret(&h, id), editor::line_start(&text, 11) + 2);

    editor::press(&mut h, "ctrl-p");
    h.settle();
    h.main_window().draw();
    type_in_finder(&mut h, "lib.hbt:2");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(where_now(&h), ("lib.hbt".to_owned(), 2));

    editor::press(&mut h, "alt-left");
    h.settle();
    assert_eq!(
        where_now(&h),
        ("nav.hbt".to_owned(), 11),
        "{:?}",
        notices(&h)
    );
    editor::press(&mut h, "alt-left");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 1));
    editor::press(&mut h, "alt-right");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 11));
    editor::press(&mut h, "alt-right");
    h.settle();
    assert_eq!(where_now(&h), ("lib.hbt".to_owned(), 2));
    // Nothing more forward: the key says why.
    editor::press(&mut h, "alt-right");
    h.settle();
    let said = notices(&h);
    assert!(
        said.iter()
            .any(|(_, text)| text == "보기: 앞으로: 쓸 수 없음(앞으로 갈 자리 없음)"),
        "{said:?}"
    );
    drop(h);
    scratch.finish();
}

/// ACC-7.35, the 「찾기」 panel: `Ctrl+Shift+F` shows it with the focus in its field, `.*` is
/// found as written in the comment line only, and choosing the line goes there; `Shift+Alt+F12`
/// on `lib_group` lists the call line only (not the `group` line). `Ctrl+T` lists the test and
/// goes to it. Catches a query read as a pattern, a declaration listed as a use, a result row
/// that goes nowhere.
#[gpui::test]
fn the_search_panel_finds_text_and_references_and_go_to_test(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = launch(cx, "uxr-nav-search");
    editor::press(&mut h, "ctrl-shift-f");
    h.settle();
    let panel = h
        .read(|assembly, _| assembly.search_panel())
        .unwrap_or_else(|| panic!("no search panel"));
    let focused = h
        .main_window()
        .update(|window, cx| panel.read(cx).query_focus(cx).is_focused(window));
    assert!(focused, "the field has the focus");
    h.main_window().update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.set_query(".*", window, cx);
            panel.find(cx);
        })
    });
    h.settle();
    let found = h.cx.read(|cx| panel.read(cx).frame(cx));
    let lines: Vec<_> = found
        .rows
        .iter()
        .filter(|(depth, ..)| *depth == 1)
        .collect();
    assert_eq!(lines.len(), 1, "{found:?}");
    assert_eq!(lines[0].1.as_ref(), "# find .* as written");
    let ids = h.cx.read(|cx| panel.read(cx).row_ids());
    h.cx.update(|cx| panel.update(cx, |panel, cx| panel.activate(&ids[1], cx)));
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 15));

    editor::focus_view(&mut h, id);
    let offset = at(&h, id, "call lib_group", 0, 6);
    caret_at(&mut h, id, offset);
    editor::press(&mut h, "shift-alt-f12");
    h.settle();
    let found = h.cx.read(|cx| panel.read(cx).frame(cx));
    assert_eq!(
        found
            .head
            .as_deref()
            .map(|head| head.starts_with("쓰는 곳 · lib_group")),
        Some(true),
        "{found:?}"
    );
    let lines: Vec<_> = found
        .rows
        .iter()
        .filter(|(depth, ..)| *depth == 1)
        .map(|(_, label, _)| label.to_string())
        .collect();
    assert_eq!(lines, ["call lib_group"]);

    editor::focus_view(&mut h, id);
    editor::press(&mut h, "ctrl-t");
    h.settle();
    h.main_window().draw();
    type_in_finder(&mut h, "Boot nav");
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 10));
    let _ = frame(&h, id);
    drop(h);
    scratch.finish();
}
