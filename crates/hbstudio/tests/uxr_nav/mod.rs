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

/// UXR-NAV's last item (package UXR-FIN, `ux.md` 4.9 「줄로 가기」): a press on the status bar's
/// line and column item opens the line finder as `Ctrl+G` does, and choosing a line goes there.
/// Catches an item that is only words (nothing opens), or one that runs another command.
#[gpui::test]
fn a_press_on_the_caret_item_goes_to_a_line(cx: &mut TestAppContext) {
    let (scratch, mut h, id) = launch(cx, "uxr-nav-caret-item");
    caret_at(&mut h, id, 0);
    let mut main = h.main_window();
    main.draw();
    let item = main
        .cx
        .debug_bounds("shell-status-caret")
        .unwrap_or_else(|| panic!("no caret item"));
    main.cx
        .simulate_click(item.center(), gpui::Modifiers::none());
    main.draw();
    h.settle();
    h.main_window().draw();
    type_in_finder(&mut h, "11");
    assert_eq!(finder_rows(&h), [("11줄".to_owned(), false)]);
    editor::press(&mut h, "enter");
    h.settle();
    assert_eq!(where_now(&h), ("nav.hbt".to_owned(), 11));
    drop(h);
    scratch.finish();
}

/// UXR-NAV's quick fix (package UXR-FIN, `ux.md` 4.9 「빠른 수정」): the unresolved `call powr_up`
/// offers `선언된 이름에서 고르기…`; it lists the declared groups in their order, none chosen for
/// the person; the chosen `power_up` replaces only the name, in one edit that one undo takes back.
/// Catches a fix that fills a name by likeness without asking, a list in another order, an edit
/// of more than the name's bytes, and a choice that takes two undo steps.
#[gpui::test]
fn the_quick_fix_of_an_unresolved_call_lets_the_person_choose_a_declared_name(
    cx: &mut TestAppContext,
) {
    let (scratch, mut h, id) = launch(cx, "uxr-nav-choose-declared");
    let before = editor::text(&h, id);
    let name = at(&h, id, "powr_up", 0, 0);
    let fix = editor::analysis(&h, id)
        .unwrap_or_else(|| panic!("nothing published"))
        .findings
        .iter()
        .find(|finding| {
            finding.diagnostic.range.start <= name && name < finding.diagnostic.range.end
        })
        .map(|finding| finding.fix.clone());
    assert_eq!(
        fix,
        Some(hbs_workspace::FixState::ChooseDeclared(
            hbs_text::ByteRange {
                start: name,
                end: name + "powr_up".len(),
            }
        ))
    );
    caret_at(&mut h, id, name);
    editor::run_title(&mut h, "편집기: 빠른 수정");
    let shown = editor::menu(&h, id).unwrap_or_else(|| panic!("no quick-fix menu"));
    let titles: Vec<&str> = shown.items.iter().map(|item| item.label.as_ref()).collect();
    assert_eq!(titles, ["선언된 이름에서 고르기…"]);
    assert_eq!(
        editor::text(&h, id).as_str(),
        before.as_str(),
        "nothing chosen yet"
    );
    editor::press(&mut h, "enter");
    h.settle();
    h.main_window().draw();
    let rows: Vec<String> = finder_rows(&h)
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(rows, ["zeta", "power_up", "lib_group"]);
    assert_eq!(
        editor::text(&h, id).as_str(),
        before.as_str(),
        "nothing chosen yet"
    );
    type_in_finder(&mut h, "power_up");
    editor::press(&mut h, "enter");
    h.settle();
    let fixed = editor::text(&h, id);
    assert_eq!(
        fixed.as_str(),
        before.as_str().replacen("call powr_up", "call power_up", 1)
    );
    editor::focus_view(&mut h, id);
    editor::press(&mut h, "ctrl-z");
    assert_eq!(editor::text(&h, id).as_str(), before.as_str(), "one undo");
    drop(h);
    scratch.finish();
}
